use iced::keyboard::key::{Code, Named, Physical};
use iced::keyboard::{self, Key};

use crate::sidebar::SidebarPosition;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shortcut {
    ToggleSidebar,
    SetSidebarPosition(SidebarPosition),
    CloseMenu,
}

pub fn from_key_press(
    key: &Key,
    physical_key: Physical,
    modifiers: keyboard::Modifiers,
    repeat: bool,
) -> Option<Shortcut> {
    if repeat {
        return None;
    }

    if matches!(key, Key::Named(Named::Escape)) {
        return Some(Shortcut::CloseMenu);
    }

    let Physical::Code(code) = physical_key else {
        return None;
    };

    if modifiers.control() && !modifiers.alt() && !modifiers.shift() && code == Code::KeyB {
        return Some(Shortcut::ToggleSidebar);
    }

    if modifiers.control() && modifiers.alt() {
        return match code {
            Code::ArrowLeft => Some(Shortcut::SetSidebarPosition(SidebarPosition::Left)),
            Code::ArrowRight => Some(Shortcut::SetSidebarPosition(SidebarPosition::Right)),
            Code::ArrowUp => Some(Shortcut::SetSidebarPosition(SidebarPosition::Top)),
            Code::ArrowDown => Some(Shortcut::SetSidebarPosition(SidebarPosition::Bottom)),
            _ => None,
        };
    }

    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use iced::keyboard::Key;

    fn press(code: Code, modifiers: keyboard::Modifiers) -> Option<Shortcut> {
        from_key_press(&Key::Unidentified, Physical::Code(code), modifiers, false)
    }

    #[test]
    fn ctrl_b_toggles_the_sidebar() {
        assert_eq!(
            press(Code::KeyB, keyboard::Modifiers::CTRL),
            Some(Shortcut::ToggleSidebar)
        );
    }

    #[test]
    fn ctrl_alt_arrows_move_the_sidebar() {
        let modifiers = keyboard::Modifiers::CTRL | keyboard::Modifiers::ALT;

        assert_eq!(
            press(Code::ArrowLeft, modifiers),
            Some(Shortcut::SetSidebarPosition(SidebarPosition::Left))
        );
        assert_eq!(
            press(Code::ArrowRight, modifiers),
            Some(Shortcut::SetSidebarPosition(SidebarPosition::Right))
        );
        assert_eq!(
            press(Code::ArrowUp, modifiers),
            Some(Shortcut::SetSidebarPosition(SidebarPosition::Top))
        );
        assert_eq!(
            press(Code::ArrowDown, modifiers),
            Some(Shortcut::SetSidebarPosition(SidebarPosition::Bottom))
        );
    }

    #[test]
    fn escape_closes_the_menu() {
        assert_eq!(
            from_key_press(
                &Key::Named(Named::Escape),
                Physical::Code(Code::Escape),
                keyboard::Modifiers::NONE,
                false,
            ),
            Some(Shortcut::CloseMenu)
        );
    }

    #[test]
    fn ignores_repeats_and_unrelated_keys() {
        assert_eq!(
            from_key_press(
                &Key::Unidentified,
                Physical::Code(Code::KeyB),
                keyboard::Modifiers::CTRL,
                true,
            ),
            None
        );
        assert_eq!(press(Code::KeyB, keyboard::Modifiers::NONE), None);
    }
}
