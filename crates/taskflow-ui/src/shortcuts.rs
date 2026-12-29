use crate::sidebar::SidebarPosition;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shortcut {
    ToggleSidebar,
    SetSidebarPosition(SidebarPosition),
    CloseMenu,
    FocusSearch,
    OpenAgenda,
    OpenSettings,
    OpenCalendar,
    Undo,
    Redo,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShortcutKey {
    Escape,
    KeyB,
    KeyF,
    KeyK,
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

pub fn from_key_press(
    key: ShortcutKey,
    modifiers: ShortcutModifiers,
    repeat: bool,
) -> Option<Shortcut> {
    if repeat {
        return None;
    }

    if key == ShortcutKey::Escape {
        return Some(Shortcut::CloseMenu);
    }

    if modifiers.control && !modifiers.alt && !modifiers.shift {
        match key {
            ShortcutKey::KeyB => return Some(Shortcut::ToggleSidebar),
            ShortcutKey::KeyF | ShortcutKey::KeyK => return Some(Shortcut::FocusSearch),
            ShortcutKey::Comma => return Some(Shortcut::OpenSettings),
            _ => {}
        }
    }

    // Ctrl+Z undoes the last workspace change.
    if modifiers.control && !modifiers.shift && !modifiers.alt && key == ShortcutKey::KeyZ {
        return Some(Shortcut::Undo);
    }

    // Ctrl+Y or Ctrl+Shift+Z redoes the last undone change.
    if modifiers.control && !modifiers.alt && key == ShortcutKey::KeyY && !modifiers.shift {
        return Some(Shortcut::Redo);
    }
    if modifiers.control && modifiers.shift && !modifiers.alt && key == ShortcutKey::KeyZ {
        return Some(Shortcut::Redo);
    }

    // Ctrl+Shift+C opens or toggles the monthly Calendar view.
    if modifiers.control && modifiers.shift && !modifiers.alt && key == ShortcutKey::KeyC {
        return Some(Shortcut::OpenCalendar);
    }

    // Ctrl+Shift+T opens the Today / Agenda view.
    if modifiers.control && modifiers.shift && !modifiers.alt && key == ShortcutKey::KeyT {
        return Some(Shortcut::OpenAgenda);
    }

    if modifiers.control && modifiers.alt {
        return match key {
            ShortcutKey::ArrowLeft => Some(Shortcut::SetSidebarPosition(SidebarPosition::Left)),
            ShortcutKey::ArrowRight => Some(Shortcut::SetSidebarPosition(SidebarPosition::Right)),
            ShortcutKey::ArrowUp => Some(Shortcut::SetSidebarPosition(SidebarPosition::Top)),
            ShortcutKey::ArrowDown => Some(Shortcut::SetSidebarPosition(SidebarPosition::Bottom)),
            _ => None,
        };
    }

    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn press(key: ShortcutKey, modifiers: ShortcutModifiers) -> Option<Shortcut> {
        from_key_press(key, modifiers, false)
    }

    #[test]
    fn ctrl_b_toggles_the_sidebar() {
        assert_eq!(
            press(
                ShortcutKey::KeyB,
                ShortcutModifiers {
                    control: true,
                    ..ShortcutModifiers::default()
                }
            ),
            Some(Shortcut::ToggleSidebar)
        );
    }

    #[test]
    fn ctrl_k_and_ctrl_f_focus_search() {
        let ctrl = ShortcutModifiers {
            control: true,
            ..ShortcutModifiers::default()
        };
        assert_eq!(press(ShortcutKey::KeyK, ctrl), Some(Shortcut::FocusSearch));
        assert_eq!(press(ShortcutKey::KeyF, ctrl), Some(Shortcut::FocusSearch));
    }

    #[test]
    fn ctrl_alt_arrows_move_the_sidebar() {
        let modifiers = ShortcutModifiers {
            control: true,
            alt: true,
            shift: false,
        };

        assert_eq!(
            press(ShortcutKey::ArrowLeft, modifiers),
            Some(Shortcut::SetSidebarPosition(SidebarPosition::Left))
        );
        assert_eq!(
            press(ShortcutKey::ArrowRight, modifiers),
            Some(Shortcut::SetSidebarPosition(SidebarPosition::Right))
        );
        assert_eq!(
            press(ShortcutKey::ArrowUp, modifiers),
            Some(Shortcut::SetSidebarPosition(SidebarPosition::Top))
        );
        assert_eq!(
            press(ShortcutKey::ArrowDown, modifiers),
            Some(Shortcut::SetSidebarPosition(SidebarPosition::Bottom))
        );
    }

    #[test]
    fn ctrl_shift_t_opens_the_agenda() {
        let ctrl_shift = ShortcutModifiers {
            control: true,
            shift: true,
            alt: false,
        };
        assert_eq!(
            press(ShortcutKey::KeyT, ctrl_shift),
            Some(Shortcut::OpenAgenda)
        );
        assert_eq!(press(ShortcutKey::KeyT, ShortcutModifiers::default()), None);
        let ctrl = ShortcutModifiers {
            control: true,
            ..ShortcutModifiers::default()
        };
        assert_eq!(press(ShortcutKey::KeyT, ctrl), None);
        assert_eq!(press(ShortcutKey::KeyK, ctrl_shift), None);
    }

    #[test]
    fn ctrl_comma_opens_settings_without_collisions() {
        let ctrl = ShortcutModifiers {
            control: true,
            ..ShortcutModifiers::default()
        };
        assert_eq!(
            press(ShortcutKey::Comma, ctrl),
            Some(Shortcut::OpenSettings)
        );
        assert_eq!(
            press(ShortcutKey::Comma, ShortcutModifiers::default()),
            None
        );
        let ctrl_shift = ShortcutModifiers {
            control: true,
            shift: true,
            alt: false,
        };
        assert_eq!(press(ShortcutKey::Comma, ctrl_shift), None);
        assert_eq!(
            press(ShortcutKey::KeyT, ctrl_shift),
            Some(Shortcut::OpenAgenda)
        );
        assert_eq!(press(ShortcutKey::KeyK, ctrl), Some(Shortcut::FocusSearch));
    }

    #[test]
    fn ctrl_shift_c_opens_the_calendar_without_collisions() {
        let ctrl_shift = ShortcutModifiers {
            control: true,
            shift: true,
            alt: false,
        };
        let ctrl = ShortcutModifiers {
            control: true,
            ..ShortcutModifiers::default()
        };
        assert_eq!(
            press(ShortcutKey::KeyC, ctrl_shift),
            Some(Shortcut::OpenCalendar)
        );
        assert_eq!(press(ShortcutKey::KeyC, ctrl), None);
        assert_eq!(press(ShortcutKey::KeyC, ShortcutModifiers::default()), None);
        assert_eq!(
            press(
                ShortcutKey::KeyC,
                ShortcutModifiers {
                    control: true,
                    shift: true,
                    alt: true,
                }
            ),
            None
        );
        assert_eq!(
            press(ShortcutKey::KeyT, ctrl_shift),
            Some(Shortcut::OpenAgenda)
        );
        assert_eq!(
            press(ShortcutKey::Comma, ctrl),
            Some(Shortcut::OpenSettings)
        );
        assert_eq!(
            press(ShortcutKey::KeyB, ctrl),
            Some(Shortcut::ToggleSidebar)
        );
        assert_eq!(press(ShortcutKey::KeyK, ctrl), Some(Shortcut::FocusSearch));
        assert_eq!(press(ShortcutKey::KeyF, ctrl), Some(Shortcut::FocusSearch));
    }

    #[test]
    fn ctrl_z_undoes_and_ctrl_y_or_ctrl_shift_z_redoes() {
        let ctrl = ShortcutModifiers {
            control: true,
            ..ShortcutModifiers::default()
        };
        let ctrl_shift = ShortcutModifiers {
            control: true,
            shift: true,
            alt: false,
        };
        assert_eq!(press(ShortcutKey::KeyZ, ctrl), Some(Shortcut::Undo));
        assert_eq!(press(ShortcutKey::KeyY, ctrl), Some(Shortcut::Redo));
        assert_eq!(press(ShortcutKey::KeyZ, ctrl_shift), Some(Shortcut::Redo));

        // No collisions with plain keys, Shift alone, or Ctrl+Alt combinations.
        assert_eq!(press(ShortcutKey::KeyZ, ShortcutModifiers::default()), None);
        assert_eq!(press(ShortcutKey::KeyY, ShortcutModifiers::default()), None);
        assert_eq!(
            press(
                ShortcutKey::KeyZ,
                ShortcutModifiers {
                    shift: true,
                    ..ShortcutModifiers::default()
                }
            ),
            None
        );
        let ctrl_alt = ShortcutModifiers {
            control: true,
            alt: true,
            shift: false,
        };
        assert_eq!(press(ShortcutKey::KeyZ, ctrl_alt), None);
        assert_eq!(press(ShortcutKey::KeyY, ctrl_alt), None);
        assert_eq!(press(ShortcutKey::KeyY, ctrl_shift), None);
        assert_eq!(
            press(
                ShortcutKey::KeyZ,
                ShortcutModifiers {
                    control: true,
                    shift: true,
                    alt: true,
                }
            ),
            None
        );

        // Existing shortcuts keep working.
        assert_eq!(
            press(ShortcutKey::KeyB, ctrl),
            Some(Shortcut::ToggleSidebar)
        );
        assert_eq!(press(ShortcutKey::KeyK, ctrl), Some(Shortcut::FocusSearch));
        assert_eq!(
            press(ShortcutKey::Comma, ctrl),
            Some(Shortcut::OpenSettings)
        );
        assert_eq!(
            press(ShortcutKey::KeyT, ctrl_shift),
            Some(Shortcut::OpenAgenda)
        );
        assert_eq!(
            press(ShortcutKey::KeyC, ctrl_shift),
            Some(Shortcut::OpenCalendar)
        );
    }

    #[test]
    fn escape_closes_the_menu() {
        assert_eq!(
            from_key_press(ShortcutKey::Escape, ShortcutModifiers::default(), false),
            Some(Shortcut::CloseMenu)
        );
    }

    #[test]
    fn ignores_repeats_and_unrelated_keys() {
        assert_eq!(
            from_key_press(
                ShortcutKey::KeyB,
                ShortcutModifiers {
                    control: true,
                    ..ShortcutModifiers::default()
                },
                true,
            ),
            None
        );
        assert_eq!(press(ShortcutKey::KeyB, ShortcutModifiers::default()), None);
    }
}
