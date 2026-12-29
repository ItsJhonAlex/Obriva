use crate::navigation::Direction;
use crate::sidebar::SidebarPosition;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shortcut {
    ToggleSidebar,
    SetSidebarPosition(SidebarPosition),
    CloseMenu,
    /// Filter the tasks of the current view.
    FocusSearch,
    /// Global search and commands.
    OpenPalette,
    /// Create a task from any view.
    OpenCapture,
    OpenAgenda,
    OpenSettings,
    OpenCalendar,
    Undo,
    Redo,
    /// Move the keyboard highlight.
    Navigate(Direction),
    /// Open the highlighted item.
    ActivateItem,
    /// Complete or reopen the highlighted task.
    ToggleItem,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShortcutKey {
    Escape,
    Enter,
    Space,
    KeyB,
    KeyF,
    KeyK,
    KeyN,
    KeyT,
    KeyC,
    KeyZ,
    KeyY,
    Comma,
    ArrowLeft,
    ArrowRight,
    ArrowUp,
    ArrowDown,
    Other,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ShortcutModifiers {
    pub control: bool,
    pub alt: bool,
    pub shift: bool,
}

impl ShortcutModifiers {
    const NONE: Self = Self {
        control: false,
        alt: false,
        shift: false,
    };
    const CTRL: Self = Self {
        control: true,
        ..Self::NONE
    };
    const CTRL_SHIFT: Self = Self {
        shift: true,
        ..Self::CTRL
    };
    const CTRL_ALT: Self = Self {
        alt: true,
        ..Self::CTRL
    };
}

/// What a key press asks for. `repeat` is true while a key is held down, and
/// `captured` when a focused text field already used the key.
pub fn from_key_press(
    key: ShortcutKey,
    modifiers: ShortcutModifiers,
    repeat: bool,
    captured: bool,
) -> Option<Shortcut> {
    // Keys without modifiers belong to the text field being typed in, except
    // for the ones it has no use for.
    if modifiers == ShortcutModifiers::NONE && !captured {
        let direction = match key {
            ShortcutKey::ArrowUp => Some(Direction::Up),
            ShortcutKey::ArrowDown => Some(Direction::Down),
            ShortcutKey::ArrowLeft => Some(Direction::Left),
            ShortcutKey::ArrowRight => Some(Direction::Right),
            _ => None,
        };
        // The only shortcut that makes sense while a key is held down.
        if let Some(direction) = direction {
            return Some(Shortcut::Navigate(direction));
        }
    }
    if repeat {
        return None;
    }
    if key == ShortcutKey::Escape {
        return Some(Shortcut::CloseMenu);
    }

    match modifiers {
        ShortcutModifiers::NONE if !captured => match key {
            ShortcutKey::Enter => Some(Shortcut::ActivateItem),
            ShortcutKey::Space => Some(Shortcut::ToggleItem),
            _ => None,
        },
        ShortcutModifiers::CTRL => match key {
            ShortcutKey::KeyB => Some(Shortcut::ToggleSidebar),
            ShortcutKey::KeyF => Some(Shortcut::FocusSearch),
            ShortcutKey::KeyK => Some(Shortcut::OpenPalette),
            ShortcutKey::KeyN => Some(Shortcut::OpenCapture),
            ShortcutKey::Comma => Some(Shortcut::OpenSettings),
            ShortcutKey::KeyZ => Some(Shortcut::Undo),
            ShortcutKey::KeyY => Some(Shortcut::Redo),
            _ => None,
        },
        ShortcutModifiers::CTRL_SHIFT => match key {
            ShortcutKey::KeyC => Some(Shortcut::OpenCalendar),
            ShortcutKey::KeyT => Some(Shortcut::OpenAgenda),
            ShortcutKey::KeyZ => Some(Shortcut::Redo),
            _ => None,
        },
        ShortcutModifiers::CTRL_ALT => {
            let position = match key {
                ShortcutKey::ArrowLeft => SidebarPosition::Left,
                ShortcutKey::ArrowRight => SidebarPosition::Right,
                ShortcutKey::ArrowUp => SidebarPosition::Top,
                ShortcutKey::ArrowDown => SidebarPosition::Bottom,
                _ => return None,
            };
            Some(Shortcut::SetSidebarPosition(position))
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NONE: ShortcutModifiers = ShortcutModifiers::NONE;
    const CTRL: ShortcutModifiers = ShortcutModifiers::CTRL;
    const CTRL_SHIFT: ShortcutModifiers = ShortcutModifiers::CTRL_SHIFT;
    const CTRL_ALT: ShortcutModifiers = ShortcutModifiers::CTRL_ALT;
    const ALL: ShortcutModifiers = ShortcutModifiers {
        control: true,
        alt: true,
        shift: true,
    };
    const SHIFT: ShortcutModifiers = ShortcutModifiers {
        control: false,
        alt: false,
        shift: true,
    };

    const KEYS: [ShortcutKey; 16] = [
        ShortcutKey::Enter,
        ShortcutKey::Space,
        ShortcutKey::KeyB,
        ShortcutKey::KeyF,
        ShortcutKey::KeyK,
        ShortcutKey::KeyN,
        ShortcutKey::KeyT,
        ShortcutKey::KeyC,
        ShortcutKey::KeyZ,
        ShortcutKey::KeyY,
        ShortcutKey::Comma,
        ShortcutKey::ArrowLeft,
        ShortcutKey::ArrowRight,
        ShortcutKey::ArrowUp,
        ShortcutKey::ArrowDown,
        ShortcutKey::Other,
    ];

    fn press(key: ShortcutKey, modifiers: ShortcutModifiers) -> Option<Shortcut> {
        from_key_press(key, modifiers, false, false)
    }

    /// Every combination that does something, and nothing else does.
    #[test]
    fn each_combination_has_one_meaning() {
        let expected = [
            (NONE, ShortcutKey::Enter, Shortcut::ActivateItem),
            (NONE, ShortcutKey::Space, Shortcut::ToggleItem),
            (
                NONE,
                ShortcutKey::ArrowLeft,
                Shortcut::Navigate(Direction::Left),
            ),
            (
                NONE,
                ShortcutKey::ArrowRight,
                Shortcut::Navigate(Direction::Right),
            ),
            (
                NONE,
                ShortcutKey::ArrowUp,
                Shortcut::Navigate(Direction::Up),
            ),
            (
                NONE,
                ShortcutKey::ArrowDown,
                Shortcut::Navigate(Direction::Down),
            ),
            (CTRL, ShortcutKey::KeyB, Shortcut::ToggleSidebar),
            (CTRL, ShortcutKey::KeyF, Shortcut::FocusSearch),
            (CTRL, ShortcutKey::KeyK, Shortcut::OpenPalette),
            (CTRL, ShortcutKey::KeyN, Shortcut::OpenCapture),
            (CTRL, ShortcutKey::Comma, Shortcut::OpenSettings),
            (CTRL, ShortcutKey::KeyZ, Shortcut::Undo),
            (CTRL, ShortcutKey::KeyY, Shortcut::Redo),
            (CTRL_SHIFT, ShortcutKey::KeyZ, Shortcut::Redo),
            (CTRL_SHIFT, ShortcutKey::KeyC, Shortcut::OpenCalendar),
            (CTRL_SHIFT, ShortcutKey::KeyT, Shortcut::OpenAgenda),
            (
                CTRL_ALT,
                ShortcutKey::ArrowLeft,
                Shortcut::SetSidebarPosition(SidebarPosition::Left),
            ),
            (
                CTRL_ALT,
                ShortcutKey::ArrowRight,
                Shortcut::SetSidebarPosition(SidebarPosition::Right),
            ),
            (
                CTRL_ALT,
                ShortcutKey::ArrowUp,
                Shortcut::SetSidebarPosition(SidebarPosition::Top),
            ),
            (
                CTRL_ALT,
                ShortcutKey::ArrowDown,
                Shortcut::SetSidebarPosition(SidebarPosition::Bottom),
            ),
        ];
        for modifiers in [NONE, SHIFT, CTRL, CTRL_SHIFT, CTRL_ALT, ALL] {
            for key in KEYS {
                let meaning = expected
                    .iter()
                    .find(|(m, k, _)| *m == modifiers && *k == key)
                    .map(|(_, _, shortcut)| *shortcut);
                assert_eq!(press(key, modifiers), meaning, "{modifiers:?} {key:?}");
            }
        }
    }

    #[test]
    fn escape_always_closes() {
        assert_eq!(press(ShortcutKey::Escape, NONE), Some(Shortcut::CloseMenu));
        assert_eq!(
            from_key_press(ShortcutKey::Escape, NONE, false, true),
            Some(Shortcut::CloseMenu)
        );
    }

    #[test]
    fn a_text_field_keeps_the_keys_it_used() {
        for key in [
            ShortcutKey::Enter,
            ShortcutKey::Space,
            ShortcutKey::ArrowLeft,
            ShortcutKey::ArrowDown,
        ] {
            assert_eq!(from_key_press(key, NONE, false, true), None);
        }
        assert_eq!(
            from_key_press(ShortcutKey::KeyK, CTRL, false, true),
            Some(Shortcut::OpenPalette)
        );
    }

    #[test]
    fn only_arrows_repeat_while_held_down() {
        assert_eq!(
            from_key_press(ShortcutKey::ArrowDown, NONE, true, false),
            Some(Shortcut::Navigate(Direction::Down))
        );
        for (key, modifiers) in [
            (ShortcutKey::Escape, NONE),
            (ShortcutKey::Space, NONE),
            (ShortcutKey::KeyB, CTRL),
            (ShortcutKey::ArrowLeft, CTRL_ALT),
        ] {
            assert_eq!(from_key_press(key, modifiers, true, false), None);
        }
    }
}
