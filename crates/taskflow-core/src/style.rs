/// Curated accent colors for spaces (`Entorno`) and projects (`Proyecto`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum AccentColor {
    #[default]
    Default,
    Blue,
    Indigo,
    Purple,
    Pink,
    Red,
    Orange,
    Amber,
    Green,
    Teal,
}

impl AccentColor {
    pub const ALL: [Self; 10] = [
        Self::Default,
        Self::Blue,
        Self::Indigo,
        Self::Purple,
        Self::Pink,
        Self::Red,
        Self::Orange,
        Self::Amber,
        Self::Green,
        Self::Teal,
    ];

    pub fn is_default(self) -> bool {
        self == Self::Default
    }

    pub fn as_key(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Blue => "blue",
            Self::Indigo => "indigo",
            Self::Purple => "purple",
            Self::Pink => "pink",
            Self::Red => "red",
            Self::Orange => "orange",
            Self::Amber => "amber",
            Self::Green => "green",
            Self::Teal => "teal",
        }
    }

    pub fn from_key(value: &str) -> Self {
        match value.trim().to_ascii_lowercase().as_str() {
            "blue" => Self::Blue,
            "indigo" => Self::Indigo,
            "purple" => Self::Purple,
            "pink" => Self::Pink,
            "red" => Self::Red,
            "orange" => Self::Orange,
            "amber" => Self::Amber,
            "green" => Self::Green,
            "teal" => Self::Teal,
            _ => Self::Default,
        }
    }
}

/// Curated BMP symbols that render cleanly across Windows fonts in `iced`.
pub const PRESET_ICONS: &[&str] = &[
    "★", "◆", "●", "▲", "✦", "♥", "⚡", "⚙", "✎", "✓", "⚑", "☀",
];

/// Normalizes an optional icon/badge string: trims whitespace, returns `None`
/// if empty, and limits to at most 4 Unicode scalar values.
pub fn normalize_icon(raw: Option<&str>) -> Option<String> {
    let trimmed = raw?.trim();
    if trimmed.is_empty() {
        return None;
    }
    let truncated: String = trimmed.chars().take(4).collect();
    if truncated.is_empty() {
        None
    } else {
        Some(truncated)
    }
}
