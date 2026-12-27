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

pub fn apply_to_window(look: &Look) {
    let requested = resolve_material(look);
    let _fallback = fallback_material(requested);

    #[cfg(target_os = "windows")]
    windows_impl::apply(look);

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

#[cfg(target_os = "windows")]
mod windows_impl {
    use super::{AppliedMaterial, fallback_material, resolve_material};
    use crate::look::{Look, LookTheme};
    use windows::Win32::Foundation::HWND;
    use windows::Win32::Graphics::Dwm::{
        DWM_SYSTEMBACKDROP_TYPE, DWMSBT_MAINWINDOW, DWMSBT_NONE, DWMSBT_TABBEDWINDOW,
        DWMSBT_TRANSIENTWINDOW, DWMWA_SYSTEMBACKDROP_TYPE, DWMWA_USE_IMMERSIVE_DARK_MODE,
        DwmSetWindowAttribute,
    };
    use windows::Win32::UI::WindowsAndMessaging::{FindWindowW, GetForegroundWindow};

    pub fn apply(look: &Look) {
        let Some(hwnd) = find_hwnd() else {
            return;
        };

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

    fn find_hwnd() -> Option<HWND> {
        unsafe {
            let foreground = GetForegroundWindow();
            if !foreground.0.is_null() {
                return Some(foreground);
            }
            FindWindowW(None, windows::core::w!("Obriva")).ok()
        }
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
}
