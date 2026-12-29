//! Icon next to the clock. It keeps Obriva reachable while its window is
//! hidden and shows the reminders as Windows notifications.

use iced::futures::channel::mpsc;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrayEvent {
    /// The icon is in place: hiding the window is safe from now on.
    Ready,
    Open,
    Quit,
}

/// Creates the icon and reports what happens to it. Where there is no tray
/// the stream ends at once and `Ready` never arrives.
pub fn events() -> mpsc::UnboundedReceiver<TrayEvent> {
    let (sender, receiver) = mpsc::unbounded();
    #[cfg(windows)]
    windows_impl::start(sender);
    #[cfg(not(windows))]
    drop(sender);
    receiver
}

/// Text of the context menu, in the current language.
pub fn set_labels(open: &str, quit: &str) {
    #[cfg(windows)]
    windows_impl::set_labels(open, quit);
    #[cfg(not(windows))]
    let _ = (open, quit);
}

/// Shows a notification. It may wait for the shell, so it must not run in
/// `update()`.
pub fn notify(title: &str, detail: &str) {
    #[cfg(windows)]
    windows_impl::notify(title, detail);
    #[cfg(not(windows))]
    let _ = (title, detail);
}

/// Takes the icon away before the process ends; otherwise it would stay until
/// the pointer passes over it.
pub fn remove() {
    #[cfg(windows)]
    windows_impl::remove();
}

/// Asks an Obriva that is already running to show its window.
#[cfg(windows)]
pub fn ask_running_instance_to_open() -> bool {
    windows_impl::ask_running_instance_to_open()
}

#[cfg(windows)]
pub use windows_impl::{CLASS as WINDOW_CLASS, ask_to_quit};

/// Copies `text` into a fixed UTF-16 buffer, cut between characters and always
/// ending in zero.
#[cfg(any(windows, test))]
fn copy_utf16(text: &str, buffer: &mut [u16]) {
    buffer.fill(0);
    let mut used = 0;
    for character in text.chars() {
        let end = used + character.len_utf16();
        if end >= buffer.len() {
            break;
        }
        character.encode_utf16(&mut buffer[used..end]);
        used = end;
    }
}

#[cfg(windows)]
mod windows_impl {
    use std::cell::RefCell;
    use std::sync::Mutex;
    use std::sync::atomic::{AtomicIsize, AtomicU32, Ordering};

    use iced::futures::channel::mpsc::UnboundedSender;
    use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, WPARAM};
    use windows::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows::Win32::UI::Shell::{
        NIF_ICON, NIF_INFO, NIF_MESSAGE, NIF_TIP, NIIF_LARGE_ICON, NIIF_USER, NIM_ADD, NIM_DELETE,
        NIM_MODIFY, NIN_BALLOONUSERCLICK, NOTIFYICONDATAW, Shell_NotifyIconW,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        AllowSetForegroundWindow, AppendMenuW, CreatePopupMenu, CreateWindowExW, DefWindowProcW,
        DestroyMenu, DispatchMessageW, FindWindowW, GetCursorPos, GetMessageW,
        GetWindowThreadProcessId, HICON, IDI_APPLICATION, LoadIconW, MF_STRING, MSG, PostMessageW,
        RegisterClassW, RegisterWindowMessageW, SetForegroundWindow, TPM_NONOTIFY, TPM_RETURNCMD,
        TPM_RIGHTBUTTON, TrackPopupMenu, WINDOW_EX_STYLE, WINDOW_STYLE, WM_APP, WM_LBUTTONUP,
        WM_NULL, WM_RBUTTONUP, WNDCLASSW,
    };
    use windows::core::{HSTRING, PCWSTR, w};

    use super::{TrayEvent, copy_utf16};

    pub const CLASS: PCWSTR = w!("ObrivaTray");
    const ICON_ID: u32 = 1;
    /// Sent by the shell when something happens to the icon.
    const WM_TRAY: u32 = WM_APP + 1;
    /// Sent by a second Obriva before it leaves.
    const WM_OPEN: u32 = WM_APP + 2;
    /// Sent by `--uninstall`.
    const WM_LEAVE: u32 = WM_APP + 3;
    const COMMAND_OPEN: usize = 1;
    const COMMAND_QUIT: usize = 2;

    /// Hidden window that owns the icon; 0 while there is none.
    static WINDOW: AtomicIsize = AtomicIsize::new(0);
    /// Broadcast when Explorer restarts and every icon is gone.
    static TASKBAR_CREATED: AtomicU32 = AtomicU32::new(0);
    static LABELS: Mutex<(String, String)> = Mutex::new((String::new(), String::new()));

    thread_local! {
        /// Only the thread of the hidden window uses it.
        static SENDER: RefCell<Option<UnboundedSender<TrayEvent>>> = const { RefCell::new(None) };
    }

    pub fn set_labels(open: &str, quit: &str) {
        *LABELS.lock().unwrap_or_else(|error| error.into_inner()) =
            (open.to_owned(), quit.to_owned());
    }

    pub fn start(sender: UnboundedSender<TrayEvent>) {
        // Without the thread there is no icon, and closing simply quits.
        let _ = std::thread::Builder::new()
            .name("obriva-tray".to_owned())
            .spawn(move || run(sender));
    }

    fn run(sender: UnboundedSender<TrayEvent>) {
        SENDER.with(|slot| *slot.borrow_mut() = Some(sender));
        // SAFETY: the class name and the window procedure live as long as the
        // process, and the window is only used from this thread, except for
        // posting messages and naming its icon, which any thread may do.
        unsafe {
            TASKBAR_CREATED.store(
                RegisterWindowMessageW(w!("TaskbarCreated")),
                Ordering::Relaxed,
            );
            let Ok(module) = GetModuleHandleW(None) else {
                return;
            };
            let class = WNDCLASSW {
                lpfnWndProc: Some(window_procedure),
                hInstance: module.into(),
                lpszClassName: CLASS,
                ..Default::default()
            };
            if RegisterClassW(&class) == 0 {
                return;
            }
            // Top-level but never shown: message-only windows do not receive
            // the `TaskbarCreated` broadcast.
            let Ok(window) = CreateWindowExW(
                WINDOW_EX_STYLE::default(),
                CLASS,
                CLASS,
                WINDOW_STYLE::default(),
                0,
                0,
                0,
                0,
                None,
                None,
                Some(module.into()),
                None,
            ) else {
                return;
            };
            WINDOW.store(window.0 as isize, Ordering::Release);
            add_icon(window);

            let mut message = MSG::default();
            // 0 means quit and -1 an error; both end the loop.
            while GetMessageW(&mut message, None, 0, 0).0 > 0 {
                DispatchMessageW(&message);
            }
        }
    }

    fn send(event: TrayEvent) {
        SENDER.with(|slot| {
            if let Some(sender) = slot.borrow().as_ref() {
                let _ = sender.unbounded_send(event);
            }
        });
    }

    fn icon_data(window: HWND) -> NOTIFYICONDATAW {
        NOTIFYICONDATAW {
            cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32,
            hWnd: window,
            uID: ICON_ID,
            ..Default::default()
        }
    }

    /// Icon embedded in the executable by `build.rs`.
    fn app_icon() -> HICON {
        // SAFETY: the module is this process; 1 is an integer resource id, not
        // a pointer that gets read.
        unsafe {
            GetModuleHandleW(None)
                .and_then(|module| {
                    LoadIconW(
                        Some(module.into()),
                        PCWSTR(std::ptr::without_provenance(1usize)),
                    )
                })
                .or_else(|_| LoadIconW(None, IDI_APPLICATION))
                .unwrap_or_default()
        }
    }

    fn add_icon(window: HWND) {
        let mut data = icon_data(window);
        data.uFlags = NIF_ICON | NIF_MESSAGE | NIF_TIP;
        data.uCallbackMessage = WM_TRAY;
        data.hIcon = app_icon();
        copy_utf16("Obriva", &mut data.szTip);
        // SAFETY: `data` is complete and outlives the call.
        if unsafe { Shell_NotifyIconW(NIM_ADD, &data) }.as_bool() {
            send(TrayEvent::Ready);
        }
    }

    fn current_window() -> Option<HWND> {
        let raw = WINDOW.load(Ordering::Acquire);
        (raw != 0).then_some(HWND(raw as *mut core::ffi::c_void))
    }

    pub fn notify(title: &str, detail: &str) {
        let Some(window) = current_window() else {
            return;
        };
        let mut data = icon_data(window);
        data.uFlags = NIF_INFO;
        data.dwInfoFlags = NIIF_USER | NIIF_LARGE_ICON;
        copy_utf16(title, &mut data.szInfoTitle);
        copy_utf16(detail, &mut data.szInfo);
        // SAFETY: `data` is complete and outlives the call.
        unsafe {
            let _ = Shell_NotifyIconW(NIM_MODIFY, &data);
        }
    }

    pub fn remove() {
        if let Some(window) = current_window() {
            // SAFETY: `data` is complete and outlives the call.
            unsafe {
                let _ = Shell_NotifyIconW(NIM_DELETE, &icon_data(window));
            }
        }
    }

    pub fn ask_running_instance_to_open() -> bool {
        // SAFETY: the class name is a static string.
        match unsafe { FindWindowW(CLASS, None) } {
            Ok(window) => post_to_instance(window, WM_OPEN),
            Err(_) => false,
        }
    }

    /// Same as choosing Quit in the menu of the icon that `window` owns, so
    /// unsaved changes are still asked about.
    pub fn ask_to_quit(window: HWND) -> bool {
        post_to_instance(window, WM_LEAVE)
    }

    fn post_to_instance(window: HWND, message: u32) -> bool {
        // SAFETY: these calls accept any handle and fail if it is stale.
        unsafe {
            let mut pid = 0u32;
            GetWindowThreadProcessId(window, Some(&mut pid));
            // This process was just started by the user, so it may hand over
            // the right to come to the front.
            let _ = AllowSetForegroundWindow(pid);
            PostMessageW(Some(window), message, WPARAM(0), LPARAM(0)).is_ok()
        }
    }

    unsafe extern "system" fn window_procedure(
        window: HWND,
        message: u32,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> LRESULT {
        match message {
            WM_TRAY => {
                match lparam.0 as u32 {
                    WM_LBUTTONUP | NIN_BALLOONUSERCLICK => send(TrayEvent::Open),
                    WM_RBUTTONUP => show_menu(window),
                    _ => {}
                }
                LRESULT(0)
            }
            WM_OPEN => {
                send(TrayEvent::Open);
                LRESULT(0)
            }
            WM_LEAVE => {
                send(TrayEvent::Quit);
                LRESULT(0)
            }
            _ if message != 0 && message == TASKBAR_CREATED.load(Ordering::Relaxed) => {
                add_icon(window);
                LRESULT(0)
            }
            // SAFETY: the arguments are the ones Windows just passed in.
            _ => unsafe { DefWindowProcW(window, message, wparam, lparam) },
        }
    }

    fn show_menu(window: HWND) {
        let (open, quit) = LABELS
            .lock()
            .unwrap_or_else(|error| error.into_inner())
            .clone();
        // SAFETY: the menu is created, used and destroyed here, on the thread
        // that owns the window.
        let command = unsafe {
            let Ok(menu) = CreatePopupMenu() else {
                return;
            };
            let _ = AppendMenuW(menu, MF_STRING, COMMAND_OPEN, &HSTRING::from(open));
            let _ = AppendMenuW(menu, MF_STRING, COMMAND_QUIT, &HSTRING::from(quit));
            let mut point = POINT::default();
            let _ = GetCursorPos(&mut point);
            // Without this the menu would not close when clicking elsewhere.
            let _ = SetForegroundWindow(window);
            let command = TrackPopupMenu(
                menu,
                TPM_RETURNCMD | TPM_NONOTIFY | TPM_RIGHTBUTTON,
                point.x,
                point.y,
                None,
                window,
                None,
            );
            let _ = PostMessageW(Some(window), WM_NULL, WPARAM(0), LPARAM(0));
            let _ = DestroyMenu(menu);
            command.0 as usize
        };
        match command {
            COMMAND_OPEN => send(TrayEvent::Open),
            COMMAND_QUIT => send(TrayEvent::Quit),
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn long_text_is_cut_between_characters_and_ends_in_zero() {
        let mut buffer = [7u16; 6];
        copy_utf16("Café", &mut buffer);
        assert_eq!(String::from_utf16_lossy(&buffer), "Café\0\0");

        // The emoji takes two units and does not fit before the final zero.
        copy_utf16("abcd😀", &mut buffer);
        assert_eq!(String::from_utf16_lossy(&buffer), "abcd\0\0");
    }
}
