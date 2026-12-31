//! The named pipe that carries the channel on Windows.

use std::ffi::c_void;
use std::io;
use std::os::windows::io::AsRawHandle;
use std::path::Path;
use std::time::Duration;

use futures::channel::mpsc;
use futures::stream::{self, Stream, StreamExt};
use serde_json::Value;
use taskflow_ops::Operation;
use tokio::net::windows::named_pipe::{ClientOptions, NamedPipeServer, ServerOptions};
use windows::Win32::Foundation::{ERROR_PIPE_BUSY, HANDLE, HLOCAL, LocalFree};
use windows::Win32::Security::Authorization::{
    ConvertSidToStringSidW, ConvertStringSecurityDescriptorToSecurityDescriptorW, GetSecurityInfo,
    SDDL_REVISION_1, SE_KERNEL_OBJECT,
};
use windows::Win32::Security::{
    GetTokenInformation, OWNER_SECURITY_INFORMATION, PSECURITY_DESCRIPTOR, PSID,
    SECURITY_ATTRIBUTES, TOKEN_QUERY, TOKEN_USER, TokenUser,
};
use windows::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};
use windows::core::{HSTRING, Owned, PWSTR};

use super::{ChannelError, Incoming, wire};

/// Before trying again to open the pipe, for example while the one that was
/// just closed is still going away.
const REOPEN_DELAY: Duration = Duration::from_millis(500);
/// Another assistant is being attended. Stays below the patience of `route`.
const BUSY_ATTEMPTS: u32 = 20;
const BUSY_DELAY: Duration = Duration::from_millis(50);

/// One name for each user and data folder.
fn name(root: &Path, user: &str) -> String {
    let path = std::path::absolute(root).unwrap_or_else(|_| root.to_path_buf());
    let path = path.to_string_lossy().replace('/', "\\").to_lowercase();
    // FNV-1a, which gives the same result in every build.
    let hash = path
        .trim_end_matches('\\')
        .bytes()
        .fold(0xcbf2_9ce4_8422_2325_u64, |hash, byte| {
            (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
        });
    format!(r"\\.\pipe\obriva-{user}-{hash:016x}")
}

pub(super) fn serve(root: &Path) -> impl Stream<Item = Incoming> + Send + 'static + use<> {
    let root = root.to_path_buf();
    let (sender, receiver) = mpsc::unbounded();
    let listener = stream::once(listen(root, sender)).filter_map(|()| async { None });
    stream::select(receiver, listener).boxed()
}

async fn listen(root: std::path::PathBuf, sender: mpsc::UnboundedSender<Incoming>) {
    let Ok(user) = current_user() else {
        return;
    };
    let name = name(&root, &user);
    loop {
        if let Ok(mut waiting) = open(&name, &user, true) {
            loop {
                let connected = waiting.connect().await.is_ok();
                // Opened before the other one closes, so the name stays ours.
                let Ok(next) = open(&name, &user, false) else {
                    break;
                };
                let connection = std::mem::replace(&mut waiting, next);
                if connected {
                    wire::attend(connection, wire::SERVER, |incoming| {
                        sender.unbounded_send(incoming).is_ok()
                    })
                    .await;
                } else {
                    // A client that left early, or a failure that would repeat.
                    drop(connection);
                    tokio::time::sleep(BUSY_DELAY).await;
                }
                if sender.is_closed() {
                    return;
                }
            }
        }
        tokio::time::sleep(REOPEN_DELAY).await;
    }
}

/// A pipe that only `user` can open, and only from this computer. The first
/// instance fails if the name is taken.
fn open(name: &str, user: &str, first: bool) -> io::Result<NamedPipeServer> {
    // The owner is explicit because an elevated process would otherwise give
    // it to the Administrators group. Windows' default permissions let other
    // users read.
    let rules = HSTRING::from(format!("O:{user}D:P(A;;GA;;;{user})"));
    let mut descriptor = PSECURITY_DESCRIPTOR::default();
    // SAFETY: `rules` and `descriptor` outlive the call. Windows allocates the
    // descriptor, which `_descriptor` frees after the pipe is created.
    let _descriptor = unsafe {
        ConvertStringSecurityDescriptorToSecurityDescriptorW(
            &rules,
            SDDL_REVISION_1,
            &mut descriptor,
            None,
        )?;
        Local(descriptor.0)
    };
    let mut attributes = SECURITY_ATTRIBUTES {
        nLength: size_of::<SECURITY_ATTRIBUTES>() as u32,
        lpSecurityDescriptor: descriptor.0,
        bInheritHandle: false.into(),
    };
    // SAFETY: `attributes` is a valid SECURITY_ATTRIBUTES and, like its
    // descriptor, lives until the call returns.
    unsafe {
        ServerOptions::new()
            .first_pipe_instance(first)
            .reject_remote_clients(true)
            .create_with_security_attributes_raw(name, (&raw mut attributes).cast())
    }
}

pub(super) async fn request(root: &Path, operation: &Operation) -> Result<Value, ChannelError> {
    let user = current_user().map_err(|_| ChannelError::Unavailable)?;
    let name = name(root, &user);
    let mut attempts = 0;
    let pipe = loop {
        match ClientOptions::new().open(&name) {
            Ok(pipe) => break pipe,
            Err(error)
                if error.raw_os_error() == Some(ERROR_PIPE_BUSY.0 as i32)
                    && attempts < BUSY_ATTEMPTS =>
            {
                attempts += 1;
                tokio::time::sleep(BUSY_DELAY).await;
            }
            Err(_) => return Err(ChannelError::Unavailable),
        }
    };
    // Anyone can take a name first. Only this user can own a pipe as this user.
    if !owner_of(HANDLE(pipe.as_raw_handle())).is_ok_and(|owner| owner == user) {
        return Err(ChannelError::Unavailable);
    }
    let frame = wire::encode_request(operation)?;
    wire::exchange(pipe, &frame, wire::CLIENT).await
}

/// Memory that Windows allocated and that has to be freed with `LocalFree`.
struct Local(*mut c_void);

impl Drop for Local {
    fn drop(&mut self) {
        // SAFETY: the pointer came from a Windows call that documents
        // `LocalFree`, and it is freed only here.
        unsafe { LocalFree(Some(HLOCAL(self.0))) };
    }
}

/// Takes the text that a Windows call allocated.
///
/// # Safety
/// `text` must be a valid string allocated for `LocalFree`.
unsafe fn take_text(text: PWSTR) -> io::Result<String> {
    let _memory = Local(text.0.cast());
    // SAFETY: guaranteed by the caller.
    Ok(unsafe { text.to_string() }.map_err(windows::core::Error::from)?)
}

/// SID of the user running this process, such as `S-1-5-21-...`.
fn current_user() -> io::Result<String> {
    // SAFETY: every pointer refers to a local that outlives its call. The
    // buffer is aligned for TOKEN_USER and has at least the size Windows asked
    // for, and the SID points inside it.
    unsafe {
        let mut token = HANDLE::default();
        OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token)?;
        let token = Owned::new(token);
        let mut size = 0u32;
        // Fails by design: it only reports the size.
        let _ = GetTokenInformation(*token, TokenUser, None, 0, &mut size);
        let mut buffer = vec![0u64; (size as usize).div_ceil(size_of::<u64>()).max(1)];
        GetTokenInformation(
            *token,
            TokenUser,
            Some(buffer.as_mut_ptr().cast()),
            size,
            &mut size,
        )?;
        let user = &*buffer.as_ptr().cast::<TOKEN_USER>();
        let mut text = PWSTR::null();
        ConvertSidToStringSidW(user.User.Sid, &mut text)?;
        take_text(text)
    }
}

/// SID of the owner of a pipe, written like [`current_user`].
fn owner_of(pipe: HANDLE) -> io::Result<String> {
    // SAFETY: the handle belongs to a pipe that the caller holds. The SID
    // points inside the descriptor, which is freed afterwards.
    unsafe {
        let mut owner = PSID::default();
        let mut descriptor = PSECURITY_DESCRIPTOR::default();
        GetSecurityInfo(
            pipe,
            SE_KERNEL_OBJECT,
            OWNER_SECURITY_INFORMATION,
            Some(&mut owner),
            None,
            None,
            None,
            Some(&mut descriptor),
        )
        .ok()?;
        let _descriptor = Local(descriptor.0);
        let mut text = PWSTR::null();
        ConvertSidToStringSidW(owner, &mut text)?;
        take_text(text)
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use serde_json::json;
    use windows::Win32::Security::Authorization::ConvertSecurityDescriptorToStringSecurityDescriptorW;
    use windows::Win32::Security::DACL_SECURITY_INFORMATION;

    use super::*;

    fn permissions_of(pipe: HANDLE) -> String {
        // SAFETY: as in `owner_of`.
        unsafe {
            let mut descriptor = PSECURITY_DESCRIPTOR::default();
            GetSecurityInfo(
                pipe,
                SE_KERNEL_OBJECT,
                DACL_SECURITY_INFORMATION,
                None,
                None,
                None,
                None,
                Some(&mut descriptor),
            )
            .ok()
            .unwrap();
            let _descriptor = Local(descriptor.0);
            let mut text = PWSTR::null();
            ConvertSecurityDescriptorToStringSecurityDescriptorW(
                descriptor,
                SDDL_REVISION_1,
                DACL_SECURITY_INFORMATION,
                &mut text,
                None,
            )
            .unwrap();
            take_text(text).unwrap()
        }
    }

    fn root(name: &str) -> PathBuf {
        std::env::temp_dir().join(format!("obriva-pipe-{name}-{}", std::process::id()))
    }

    fn block_on<T>(future: impl Future<Output = T>) -> T {
        tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap()
            .block_on(future)
    }

    #[test]
    fn each_folder_has_its_own_name() {
        let one = name(Path::new(r"C:\Users\Ana\AppData"), "S-1");
        assert_eq!(one, name(Path::new(r"c:/users/ana/appdata/"), "S-1"));
        assert_ne!(one, name(Path::new(r"C:\Temp"), "S-1"));
    }

    #[test]
    fn only_the_current_user_has_access_and_only_one_app_listens() {
        block_on(async {
            let user = current_user().unwrap();
            assert!(user.starts_with("S-1-"), "{user}");
            let name = name(&root("access"), &user);
            let pipe = open(&name, &user, true).unwrap();

            let handle = HANDLE(pipe.as_raw_handle());
            let rules = permissions_of(handle);
            assert!(rules.starts_with("D:P(A;;"), "{rules}");
            assert!(rules.ends_with(&format!(";;;{user})")), "{rules}");
            assert_eq!(rules.matches('(').count(), 1, "{rules}");
            assert_eq!(owner_of(handle).unwrap(), user);

            assert!(open(&name, &user, true).is_err());
        });
    }

    #[test]
    fn requests_reach_the_app_until_it_stops_listening() {
        block_on(async {
            let root = root("trip");
            let ask = || request(&root, &Operation::GetOverview);
            assert_eq!(ask().await, Err(ChannelError::Unavailable));

            let mut requests = serve(&root);
            let app = tokio::spawn(async move {
                let mut count = 0;
                while let Some(incoming) = requests.next().await {
                    count += 1;
                    incoming.reply.send(Ok(json!({ "count": count })));
                }
            });
            tokio::task::yield_now().await;
            assert_eq!(ask().await, Ok(json!({ "count": 1 })));
            assert_eq!(ask().await, Ok(json!({ "count": 2 })));
            assert_eq!(
                request(&self::root("other"), &Operation::GetOverview).await,
                Err(ChannelError::Unavailable)
            );

            app.abort();
            let _ = app.await;
            assert_eq!(ask().await, Err(ChannelError::Unavailable));
        });
    }
}
