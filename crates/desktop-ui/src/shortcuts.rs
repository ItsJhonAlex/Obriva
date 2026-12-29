use iced::keyboard::key::{Code, Named, Physical};
use iced::keyboard::{self, Key};
use taskflow_ui::shortcuts::{
    Shortcut, ShortcutKey, ShortcutModifiers, from_key_press as map_shortcut,
};

/// `captured` is true when a focused text field already used the key.
pub fn from_key_press(
    key: &Key,
    physical_key: Physical,
    modifiers: keyboard::Modifiers,
    repeat: bool,
    captured: bool,
) -> Option<Shortcut> {
    map_shortcut(
        shortcut_key(key, physical_key),
        ShortcutModifiers {
            control: modifiers.control(),
            alt: modifiers.alt(),
            shift: modifiers.shift(),
        },
        repeat,
        captured,
    )
}

fn shortcut_key(key: &Key, physical_key: Physical) -> ShortcutKey {
    if matches!(key, Key::Named(Named::Escape)) {
        return ShortcutKey::Escape;
    }

    let Physical::Code(code) = physical_key else {
        return ShortcutKey::Other;
    };

    match code {
        Code::Enter | Code::NumpadEnter => ShortcutKey::Enter,
        Code::Space => ShortcutKey::Space,
        Code::KeyB => ShortcutKey::KeyB,
        Code::KeyF => ShortcutKey::KeyF,
        Code::KeyK => ShortcutKey::KeyK,
        Code::KeyN => ShortcutKey::KeyN,
        Code::KeyT => ShortcutKey::KeyT,
        Code::KeyC => ShortcutKey::KeyC,
        Code::KeyZ => ShortcutKey::KeyZ,
        Code::KeyY => ShortcutKey::KeyY,
        Code::Comma => ShortcutKey::Comma,
        Code::ArrowLeft => ShortcutKey::ArrowLeft,
        Code::ArrowRight => ShortcutKey::ArrowRight,
        Code::ArrowUp => ShortcutKey::ArrowUp,
        Code::ArrowDown => ShortcutKey::ArrowDown,
        _ => ShortcutKey::Other,
    }
}
