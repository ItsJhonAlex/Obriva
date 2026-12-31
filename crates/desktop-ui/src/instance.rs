//! Only one Obriva may use the data folder. A second launch brings the open
//! window to the front instead of starting another copy.

use std::time::Duration;

use taskflow_store::{InstanceLock, InstanceLockError, acquire_instance_lock, data_root};

use crate::i18n::Strings;

/// A window that was just closed can hold the lock for a moment longer.
const ATTEMPTS: u32 = 10;
const RETRY_DELAY: Duration = Duration::from_millis(100);

pub enum Claim {
    /// Keep the lock alive until the app ends.
    Owned(InstanceLock),
    /// Locking does not work here (for example, on some network folders).
    /// Obriva still starts, as it did before the lock existed.
    Unavailable,
    AlreadyRunning,
}

pub fn claim(strings: Strings) -> Claim {
    for attempt in 0..ATTEMPTS {
        if attempt > 0 {
            std::thread::sleep(RETRY_DELAY);
        }
        match acquire_instance_lock(&data_root()) {
            Ok(lock) => return Claim::Owned(lock),
            Err(InstanceLockError::Io) => return Claim::Unavailable,
            Err(InstanceLockError::AlreadyRunning) => {
                if focus_open_window() {
                    return Claim::AlreadyRunning;
                }
            }
        }
    }
    report_already_running(strings);
    Claim::AlreadyRunning
}

/// Before an uninstall: asks the MCP servers and the Obriva running from this
/// same executable to quit and waits for them. rustyfiles gives `--uninstall`
/// 120 seconds and then stops whatever is left, which would lose unsaved edits.
pub fn close_running_copy() {
    #[cfg(windows)]
    {
        let started = std::time::Instant::now();
        // First, so that a change they sent to the app can still finish.
        mcp_server::stop_servers(Duration::from_secs(15));
        windows_impl::close_running_copy(
            Duration::from_secs(105).saturating_sub(started.elapsed()),
        );
    }
}

/// The window may be hidden, so its tray icon is asked first.
#[cfg(windows)]
fn focus_open_window() -> bool {
    crate::tray::ask_running_instance_to_open() || windows_impl::focus_open_window()
}

#[cfg(not(windows))]
fn focus_open_window() -> bool {
    false
}

#[cfg(windows)]
fn report_already_running(strings: Strings) {
    use windows::Win32::UI::WindowsAndMessaging::{MB_ICONINFORMATION, MB_OK, MessageBoxW};
    use windows::core::HSTRING;

    // SAFETY: both strings outlive the call, which blocks until it is closed.
    unsafe {
        MessageBoxW(
            None,
            &HSTRING::from(strings.already_running()),
            &HSTRING::from(strings.app_name()),
            MB_OK | MB_ICONINFORMATION,
        );
    }
}

#[cfg(not(windows))]
fn report_already_running(strings: Strings) {
    eprintln!("{}", strings.already_running());
}

#[cfg(windows)]
mod windows_impl {
    use std::ffi::OsString;
    use std::os::windows::ffi::OsStringExt;
    use std::path::PathBuf;
    use std::time::Duration;

    use windows::Win32::Foundation::{HANDLE, HWND};
    use windows::Win32::System::Threading::{
        OpenProcess, PROCESS_ACCESS_RIGHTS, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION,
        PROCESS_SYNCHRONIZE, QueryFullProcessImageNameW, WaitForSingleObject,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        FindWindowExW, GetWindowThreadProcessId, IsIconic, IsWindowVisible, SW_RESTORE,
        SetForegroundWindow, ShowWindow,
    };
    use windows::core::{Owned, PWSTR};

    pub fn focus_open_window() -> bool {
        let Some(hwnd) = find_open_window() else {
            return false;
        };
        // SAFETY: these calls accept any handle and fail if it is stale.
        unsafe {
            if IsIconic(hwnd).as_bool() {
                let _ = ShowWindow(hwnd, SW_RESTORE);
            }
            // Windows may refuse and flash the taskbar button instead. The
            // window exists either way, so there is nothing else to report.
            let _ = SetForegroundWindow(hwnd);
        }
        true
    }

    /// The title alone is not enough: Explorer uses the same one for the
    /// `Obriva` data folder.
    fn find_open_window() -> Option<HWND> {
        let own_name = std::env::current_exe().ok()?.file_name()?.to_owned();
        let mut previous = None;
        loop {
            // SAFETY: the title is a static string and `previous` came from
            // this same call; a stale handle only ends the search.
            let hwnd =
                unsafe { FindWindowExW(None, previous, None, windows::core::w!("Obriva")).ok()? };
            // SAFETY: accepts any handle.
            let visible = unsafe { IsWindowVisible(hwnd).as_bool() };
            if visible
                && process_path(hwnd)
                    .and_then(|path| path.file_name().map(|name| name.to_owned()))
                    .is_some_and(|name| name.eq_ignore_ascii_case(&own_name))
            {
                return Some(hwnd);
            }
            previous = Some(hwnd);
        }
    }

    /// Another copy, in a different folder, is not being uninstalled.
    pub fn close_running_copy(patience: Duration) {
        let Some(own_path) = std::env::current_exe()
            .ok()
            .and_then(|path| path.canonicalize().ok())
        else {
            return;
        };
        let mut previous = None;
        loop {
            // SAFETY: the class is a static string and `previous` came from
            // this same call; a stale handle only ends the search.
            let Ok(hwnd) =
                (unsafe { FindWindowExW(None, previous, crate::tray::WINDOW_CLASS, None) })
            else {
                return;
            };
            previous = Some(hwnd);
            let Some(process) = open_process(
                hwnd,
                PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_SYNCHRONIZE,
            ) else {
                continue;
            };
            let same_file = image_path(*process)
                .and_then(|path| path.canonicalize().ok())
                .is_some_and(|path| path == own_path);
            if same_file {
                if crate::tray::ask_to_quit(hwnd) {
                    // SAFETY: the handle stays open until `process` is dropped.
                    unsafe { WaitForSingleObject(*process, patience.as_millis() as u32) };
                }
                // The instance lock allows only one.
                return;
            }
        }
    }

    fn process_path(hwnd: HWND) -> Option<PathBuf> {
        image_path(*open_process(hwnd, PROCESS_QUERY_LIMITED_INFORMATION)?)
    }

    fn open_process(hwnd: HWND, rights: PROCESS_ACCESS_RIGHTS) -> Option<Owned<HANDLE>> {
        let mut pid = 0u32;
        // SAFETY: `pid` outlives the call and `Owned` closes the new handle.
        unsafe {
            GetWindowThreadProcessId(hwnd, Some(&mut pid));
            Some(Owned::new(OpenProcess(rights, false, pid).ok()?))
        }
    }

    fn image_path(process: HANDLE) -> Option<PathBuf> {
        let mut buffer = [0u16; 1024];
        let mut length = buffer.len() as u32;
        // SAFETY: `buffer` and `length` outlive the call, and `length` is the
        // capacity of `buffer`.
        unsafe {
            QueryFullProcessImageNameW(
                process,
                PROCESS_NAME_WIN32,
                PWSTR(buffer.as_mut_ptr()),
                &mut length,
            )
            .ok()?;
        }
        Some(OsString::from_wide(&buffer[..length as usize]).into())
    }
}
