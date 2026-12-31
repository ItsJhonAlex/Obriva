//! Lets `--uninstall` ask the servers that run from the same executable to
//! finish and exit, so that the file is free.

use std::time::Duration;

use futures::channel::oneshot;

/// Completes when this executable is about to be uninstalled. It never
/// completes if that cannot be watched.
pub(crate) fn listen() -> oneshot::Receiver<()> {
    let (sender, receiver) = oneshot::channel();
    #[cfg(windows)]
    if let Some(name) = windows_impl::own_name() {
        let _ = windows_impl::watch(&name, move || {
            let _ = sender.send(());
            // The event lives while this thread holds it, which is how the
            // uninstaller knows that the process is still running.
            loop {
                std::thread::park();
            }
        });
    }
    #[cfg(not(windows))]
    drop(sender);
    receiver
}

/// Asks every server started from this executable to exit and waits for them.
/// Returns false if one is still running after `patience`.
pub fn stop_servers(patience: Duration) -> bool {
    #[cfg(windows)]
    {
        windows_impl::own_name().is_none_or(|name| windows_impl::stop(&name, patience))
    }
    #[cfg(not(windows))]
    {
        let _ = patience;
        true
    }
}

#[cfg(windows)]
mod windows_impl {
    use std::io;
    use std::path::Path;
    use std::time::{Duration, Instant};

    use windows::Win32::Foundation::{HANDLE, WAIT_OBJECT_0};
    use windows::Win32::System::Threading::{
        CreateEventW, EVENT_MODIFY_STATE, INFINITE, OpenEventW, SetEvent, WaitForSingleObject,
    };
    use windows::core::{HSTRING, Owned};

    const POLL: Duration = Duration::from_millis(50);

    pub(super) fn own_name() -> Option<String> {
        let path = std::env::current_exe().ok()?;
        Some(name(&path.canonicalize().unwrap_or(path)))
    }

    /// One name for each executable, so another copy is left alone.
    pub(super) fn name(executable: &Path) -> String {
        let path = executable.to_string_lossy().to_lowercase();
        // FNV-1a, which gives the same result in every build.
        let hash = path.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |hash, byte| {
            (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
        });
        format!(r"Local\obriva-mcp-leave-{hash:016x}")
    }

    /// Calls `on_leave` from another thread once [`stop`] asks for it. That
    /// thread holds the event until `on_leave` returns.
    pub(super) fn watch(name: &str, on_leave: impl FnOnce() + Send + 'static) -> io::Result<()> {
        let name = HSTRING::from(name);
        // Manual reset: every server of this executable shares the event.
        // SAFETY: `name` outlives the call.
        let event = unsafe { CreateEventW(None, true, false, &name)? };
        // A raw handle cannot cross threads.
        let event = event.0 as usize;
        std::thread::Builder::new()
            .name("obriva-leave".to_owned())
            .spawn(move || {
                // SAFETY: the handle was created above and only this thread
                // uses and closes it.
                let event = unsafe { Owned::new(HANDLE(event as *mut _)) };
                // SAFETY: `event` is open.
                if unsafe { WaitForSingleObject(*event, INFINITE) } == WAIT_OBJECT_0 {
                    on_leave();
                }
            })?;
        Ok(())
    }

    fn open(name: &HSTRING) -> Option<Owned<HANDLE>> {
        // SAFETY: `name` outlives the call and `Owned` closes the new handle.
        unsafe {
            Some(Owned::new(
                OpenEventW(EVENT_MODIFY_STATE, false, name).ok()?,
            ))
        }
    }

    pub(super) fn stop(name: &str, patience: Duration) -> bool {
        let name = HSTRING::from(name);
        let Some(event) = open(&name) else {
            return true;
        };
        // SAFETY: `event` is open.
        if unsafe { SetEvent(*event) }.is_err() {
            return false;
        }
        // Windows removes the event when the last server lets go of it.
        drop(event);
        let started = Instant::now();
        while open(&name).is_some() {
            if started.elapsed() >= patience {
                return false;
            }
            std::thread::sleep(POLL);
        }
        true
    }
}

#[cfg(all(test, windows))]
mod tests {
    use std::path::Path;
    use std::sync::mpsc;

    use super::windows_impl::{name, stop, watch};
    use super::*;

    fn unique(test: &str) -> String {
        name(Path::new(&format!(
            r"C:\obriva-test\{test}-{}\obriva.exe",
            std::process::id()
        )))
    }

    #[test]
    fn each_executable_has_its_own_event() {
        let one = name(Path::new(r"C:\Apps\Obriva\obriva.exe"));
        assert_eq!(one, name(Path::new(r"c:\apps\obriva\OBRIVA.exe")));
        assert_ne!(one, name(Path::new(r"C:\Dev\obriva.exe")));
        assert!(windows_impl::own_name().is_some());
    }

    #[test]
    fn stopping_waits_for_every_server_of_that_executable() {
        let (mine, other) = (unique("mine"), unique("other"));
        assert!(stop(&mine, Duration::ZERO), "no server is running");

        let (left, gone) = mpsc::channel();
        for _ in 0..2 {
            let left = left.clone();
            watch(&mine, move || {
                std::thread::sleep(Duration::from_millis(150));
                left.send(()).unwrap();
            })
            .unwrap();
        }
        let (touched, untouched) = mpsc::channel();
        watch(&other, move || touched.send(()).unwrap()).unwrap();

        assert!(stop(&mine, Duration::from_secs(10)));
        assert_eq!(gone.try_iter().count(), 2);
        assert!(untouched.try_recv().is_err());
        assert!(stop(&other, Duration::from_secs(10)));
    }

    #[test]
    fn a_server_that_does_not_leave_is_reported() {
        let slow = unique("slow");
        let (release, held) = mpsc::channel::<()>();
        watch(&slow, move || {
            let _ = held.recv();
        })
        .unwrap();
        assert!(!stop(&slow, Duration::from_millis(100)));
        drop(release);
        assert!(stop(&slow, Duration::from_secs(10)));
    }
}
