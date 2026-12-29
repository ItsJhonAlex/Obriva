use crate::look::{Look, LookTheme, Material};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppliedMaterial {
    Mica,
    MicaAlt,
    Acrylic,
    Solid,
    Glass,
}

pub fn resolve_material(look: &Look) -> AppliedMaterial {
    if look.theme == LookTheme::Black {
        return AppliedMaterial::Solid;
    }

    match look.material {
        Material::Solid => AppliedMaterial::Solid,
        Material::Mica => AppliedMaterial::Mica,
        Material::MicaAlt => AppliedMaterial::MicaAlt,
        Material::Acrylic => AppliedMaterial::Acrylic,
        Material::Glass => AppliedMaterial::Glass,
    }
}

pub fn fallback_material(requested: AppliedMaterial) -> AppliedMaterial {
    match requested {
        AppliedMaterial::Glass | AppliedMaterial::Mica | AppliedMaterial::MicaAlt => {
            AppliedMaterial::Acrylic
        }
        AppliedMaterial::Acrylic => AppliedMaterial::Solid,
        AppliedMaterial::Solid => AppliedMaterial::Solid,
    }
}

/// True only when `window_pid` is a live process id that matches this process.
#[cfg(any(test, target_os = "windows"))]
pub fn process_owns_window(window_pid: u32, current_pid: u32) -> bool {
    window_pid != 0 && current_pid != 0 && window_pid == current_pid
}

/// Keep a native handle only when it is non-null and owned by this process.
#[cfg(any(test, target_os = "windows"))]
pub fn accept_owned_hwnd(hwnd: isize, window_pid: u32, current_pid: u32) -> Option<isize> {
    if hwnd == 0 || !process_owns_window(window_pid, current_pid) {
        None
    } else {
        Some(hwnd)
    }
}

/// Read Obriva's Win32 `HWND` from the iced window handle.
pub fn hwnd_from_iced_window(window: &dyn iced::window::Window) -> Option<isize> {
    use iced::window::raw_window_handle::{HasWindowHandle, RawWindowHandle};

    let handle = HasWindowHandle::window_handle(window).ok()?;
    match handle.as_raw() {
        RawWindowHandle::Win32(handle) => Some(handle.hwnd.get()),
        _ => None,
    }
}

/// Apply look material to a native handle after confirming this process owns it.
pub fn apply_to_native_hwnd(look: &Look, hwnd: isize) {
    let requested = resolve_material(look);
    let _fallback = fallback_material(requested);

    #[cfg(target_os = "windows")]
    windows_impl::apply_native(look, hwnd);

    #[cfg(not(target_os = "windows"))]
    {
        let _ = (look, hwnd);
    }
}

/// Fallback when iced has not given a handle yet: find a top-level window
/// titled Obriva that belongs to this process.
pub fn apply_to_window(look: &Look) {
    let requested = resolve_material(look);
    let _fallback = fallback_material(requested);

    #[cfg(target_os = "windows")]
    windows_impl::apply_own_window(look);

    #[cfg(not(target_os = "windows"))]
    {
        let _ = look;
    }
}

pub fn system_prefers_dark() -> bool {
    #[cfg(target_os = "windows")]
    {
        windows_impl::system_prefers_dark()
    }

    #[cfg(not(target_os = "windows"))]
    {
        std::env::var("OBRIVA_SYSTEM_THEME")
            .ok()
            .map(|value| value.eq_ignore_ascii_case("dark") || value.eq_ignore_ascii_case("black"))
            .unwrap_or(true)
    }
}

/// True when the user turned off "Animation effects" in Windows. If the
/// preference cannot be read, the short animations stay on.
pub fn system_reduces_motion() -> bool {
    #[cfg(target_os = "windows")]
    {
        windows_impl::system_reduces_motion()
    }

    #[cfg(not(target_os = "windows"))]
    {
        false
    }
}

#[cfg(target_os = "windows")]
mod windows_impl {
    use super::{AppliedMaterial, accept_owned_hwnd, fallback_material, resolve_material};
    use crate::look::{Look, LookTheme};
    use windows::Win32::Foundation::HWND;
    use windows::Win32::Graphics::Dwm::{
        DWM_SYSTEMBACKDROP_TYPE, DWMSBT_MAINWINDOW, DWMSBT_NONE, DWMSBT_TABBEDWINDOW,
        DWMSBT_TRANSIENTWINDOW, DWMWA_SYSTEMBACKDROP_TYPE, DWMWA_USE_IMMERSIVE_DARK_MODE,
        DwmSetWindowAttribute,
    };
    use windows::Win32::System::Threading::GetCurrentProcessId;
    use windows::Win32::UI::WindowsAndMessaging::{FindWindowW, GetWindowThreadProcessId};

    pub fn apply_native(look: &Look, raw_hwnd: isize) {
        let Some(hwnd) = owned_hwnd(raw_hwnd) else {
            return;
        };
        apply(look, hwnd);
    }

    pub fn apply_own_window(look: &Look) {
        let Some(hwnd) = find_own_hwnd() else {
            return;
        };
        apply(look, hwnd);
    }

    fn apply(look: &Look, hwnd: HWND) {
        if owned_hwnd(hwnd.0 as isize).is_none() {
            return;
        }

        let dark = look.theme != LookTheme::Light;
        let dark_flag: i32 = i32::from(dark);
        unsafe {
            let _ = DwmSetWindowAttribute(
                hwnd,
                DWMWA_USE_IMMERSIVE_DARK_MODE,
                std::ptr::from_ref(&dark_flag).cast(),
                std::mem::size_of_val(&dark_flag) as u32,
            );
        }

        let mut material = resolve_material(look);
        loop {
            if set_backdrop(hwnd, material) {
                break;
            }
            let next = fallback_material(material);
            if next == material {
                break;
            }
            material = next;
        }
    }

    fn set_backdrop(hwnd: HWND, material: AppliedMaterial) -> bool {
        let backdrop = match material {
            AppliedMaterial::Solid => DWMSBT_NONE,
            AppliedMaterial::Mica => DWMSBT_MAINWINDOW,
            AppliedMaterial::MicaAlt => DWMSBT_TABBEDWINDOW,
            AppliedMaterial::Acrylic | AppliedMaterial::Glass => DWMSBT_TRANSIENTWINDOW,
        };
        set_backdrop_value(hwnd, backdrop)
    }

    fn set_backdrop_value(hwnd: HWND, backdrop: DWM_SYSTEMBACKDROP_TYPE) -> bool {
        unsafe {
            DwmSetWindowAttribute(
                hwnd,
                DWMWA_SYSTEMBACKDROP_TYPE,
                std::ptr::from_ref(&backdrop).cast(),
                std::mem::size_of_val(&backdrop) as u32,
            )
            .is_ok()
        }
    }

    fn find_own_hwnd() -> Option<HWND> {
        let hwnd = unsafe { FindWindowW(None, windows::core::w!("Obriva")).ok()? };
        owned_hwnd(hwnd.0 as isize)
    }

    fn owned_hwnd(raw_hwnd: isize) -> Option<HWND> {
        if raw_hwnd == 0 {
            return None;
        }

        let hwnd = HWND(raw_hwnd as *mut core::ffi::c_void);
        let mut window_pid = 0u32;
        unsafe {
            GetWindowThreadProcessId(hwnd, Some(&mut window_pid));
        }
        accept_owned_hwnd(raw_hwnd, window_pid, unsafe { GetCurrentProcessId() })?;
        Some(hwnd)
    }

    pub fn system_prefers_dark() -> bool {
        use windows::Win32::System::Registry::{HKEY_CURRENT_USER, RRF_RT_REG_DWORD, RegGetValueW};

        let mut data: u32 = 1;
        let mut size = std::mem::size_of_val(&data) as u32;
        let status = unsafe {
            RegGetValueW(
                HKEY_CURRENT_USER,
                windows::core::w!(
                    "Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize"
                ),
                windows::core::w!("AppsUseLightTheme"),
                RRF_RT_REG_DWORD,
                None,
                Some(std::ptr::from_mut(&mut data).cast()),
                Some(&mut size),
            )
        };
        if status.is_err() {
            return true;
        }
        data == 0
    }

    pub fn system_reduces_motion() -> bool {
        use windows::Win32::UI::WindowsAndMessaging::{
            SPI_GETCLIENTAREAANIMATION, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS, SystemParametersInfoW,
        };
        use windows::core::BOOL;

        let mut enabled = BOOL(1);
        // SAFETY: SPI_GETCLIENTAREAANIMATION writes one BOOL into `enabled`,
        // which outlives the call.
        let read = unsafe {
            SystemParametersInfoW(
                SPI_GETCLIENTAREAANIMATION,
                0,
                Some(std::ptr::from_mut(&mut enabled).cast()),
                SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
            )
        };
        read.is_ok() && !enabled.as_bool()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::look::{LookTheme, parse_look_json};

    #[test]
    fn black_theme_forces_solid_material() {
        let look = parse_look_json(r#"{ "theme": "black", "material": "glass" }"#);
        assert_eq!(look.theme, LookTheme::Black);
        assert_eq!(resolve_material(&look), AppliedMaterial::Solid);
    }

    #[test]
    fn glass_falls_back_to_acrylic_then_solid() {
        assert_eq!(
            fallback_material(AppliedMaterial::Glass),
            AppliedMaterial::Acrylic
        );
        assert_eq!(
            fallback_material(AppliedMaterial::Acrylic),
            AppliedMaterial::Solid
        );
    }

    #[test]
    fn owned_window_requires_matching_nonzero_process_id() {
        assert!(process_owns_window(42, 42));
        assert!(!process_owns_window(7, 42));
        assert!(!process_owns_window(0, 42));
        assert!(!process_owns_window(42, 0));
    }

    #[test]
    fn accepts_hwnd_only_when_this_process_owns_it() {
        assert_eq!(accept_owned_hwnd(0x1234, 10, 10), Some(0x1234));
        assert_eq!(accept_owned_hwnd(0x1234, 11, 10), None);
        assert_eq!(accept_owned_hwnd(0, 10, 10), None);
        assert_eq!(accept_owned_hwnd(0x1234, 0, 10), None);
    }

    #[test]
    fn material_targeting_does_not_query_the_foreground_window() {
        let source = include_str!("material.rs");
        let forbidden = concat!("Get", "Foreground", "Window");
        assert!(
            !source.contains(forbidden),
            "dark mode and backdrop must target Obriva's own HWND"
        );
    }
}
