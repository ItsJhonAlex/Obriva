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

    use windows::Win32::Foundation::HWND;
    use windows::Win32::System::Threading::{
        OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION,
        QueryFullProcessImageNameW,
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

    fn process_path(hwnd: HWND) -> Option<PathBuf> {
        let mut pid = 0u32;
        let mut buffer = [0u16; 1024];
        let mut length = buffer.len() as u32;
        // SAFETY: `pid`, `buffer` and `length` outlive the calls, `length` is
        // the capacity of `buffer`, and `Owned` closes the process handle.
        unsafe {
            GetWindowThreadProcessId(hwnd, Some(&mut pid));
            let process =
                Owned::new(OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?);
            QueryFullProcessImageNameW(
                *process,
                PROCESS_NAME_WIN32,
                PWSTR(buffer.as_mut_ptr()),
                &mut length,
            )
            .ok()?;
        }
        Some(OsString::from_wide(&buffer[..length as usize]).into())
    }
}
