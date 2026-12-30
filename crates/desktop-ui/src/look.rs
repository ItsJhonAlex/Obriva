use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use iced::Color;
use serde::Deserialize;

use crate::cli::CliArgs;
use crate::i18n::Language;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LookTheme {
    Light,
    Dark,
    Black,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThemeSetting {
    System,
    Light,
    Dark,
    Black,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Material {
    Mica,
    MicaAlt,
    Acrylic,
    Solid,
    Glass,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GlassParams {
    pub frost: u8,
    pub tint: u8,
    pub refraction: u8,
    pub saturation: u8,
    pub surface: u8,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Palette {
    pub window: Color,
    pub sidebar: Color,
    pub content: Color,
    pub card: Color,
    pub text: Color,
    pub text_secondary: Color,
    pub text_tertiary: Color,
    pub border: Color,
    pub divider: Color,
    pub accent: Color,
    pub accent_text: Color,
    pub hover: Color,
    pub pressed: Color,
    pub selection: Color,
    pub danger: Color,
}

/// Where the colours come from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LookSource {
    /// A host wrote `look.json`: its colours always win.
    Host,
    /// No `look.json`: Obriva uses its own petroleum palette.
    Standalone,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Look {
    pub version: u32,
    pub source: LookSource,
    pub theme: LookTheme,
    pub theme_setting: ThemeSetting,
    pub language: Language,
    pub accent: Color,
    pub font: Option<String>,
    pub text_percent: u16,
    pub material: Material,
    pub glass: Option<GlassParams>,
    pub colors: Palette,
}

impl Look {
    pub fn defaults() -> Self {
        Self::standalone(LookTheme::Dark, Language::En)
    }

    /// Neutral fallback used to complete a host `look.json`.
    pub fn for_theme(theme: LookTheme, language: Language) -> Self {
        Self::with_palette(theme, language, LookSource::Host, default_palette(theme))
    }

    /// Obriva's own identity, used when no host provides a `look.json`.
    pub fn standalone(theme: LookTheme, language: Language) -> Self {
        Self::with_palette(
            theme,
            language,
            LookSource::Standalone,
            petroleum_palette(theme),
        )
    }

    /// Switches to `theme` keeping what the source owns: the host accent, or
    /// the full petroleum palette. Typography and material never change here.
    pub fn switched_to(&self, theme: LookTheme) -> Self {
        let mut switched = match self.source {
            LookSource::Standalone => Self::standalone(theme, self.language),
            LookSource::Host => {
                let mut look = Self::for_theme(theme, self.language);
                look.accent = self.accent;
                look.colors.accent = self.accent;
                look.colors.accent_text = readable_on(self.accent);
                look
            }
        };
        switched.version = self.version;
        switched.theme_setting = self.theme_setting;
        switched.font = self.font.clone();
        switched.text_percent = self.text_percent;
        switched.material = self.material;
        switched.glass = self.glass;
        switched
    }

    fn with_palette(
        theme: LookTheme,
        language: Language,
        source: LookSource,
        colors: Palette,
    ) -> Self {
        Self {
            version: 1,
            source,
            theme,
            theme_setting: match theme {
                LookTheme::Light => ThemeSetting::Light,
                LookTheme::Dark => ThemeSetting::Dark,
                LookTheme::Black => ThemeSetting::Black,
            },
            language,
            accent: colors.accent,
            font: None,
            text_percent: 100,
            material: Material::Solid,
            glass: None,
            colors,
        }
    }

    pub fn text_scale(&self) -> f32 {
        f32::from(self.text_percent.max(1)) / 100.0
    }
}

#[derive(Debug, Default, Deserialize)]
struct LookFile {
    version: Option<u32>,
    theme: Option<String>,
    theme_setting: Option<String>,
    language: Option<String>,
    accent: Option<String>,
    font: Option<String>,
    text_percent: Option<u16>,
    material: Option<String>,
    glass: Option<GlassFile>,
    colors: Option<ColorsFile>,
}

#[derive(Debug, Default, Deserialize)]
struct GlassFile {
    frost: Option<u8>,
    tint: Option<u8>,
    refraction: Option<u8>,
    saturation: Option<u8>,
    surface: Option<u8>,
}

#[derive(Debug, Default, Deserialize)]
struct ColorsFile {
    window: Option<String>,
    sidebar: Option<String>,
    content: Option<String>,
    card: Option<String>,
    text: Option<String>,
    text_secondary: Option<String>,
    text_tertiary: Option<String>,
    border: Option<String>,
    divider: Option<String>,
    accent: Option<String>,
    accent_text: Option<String>,
    hover: Option<String>,
    pressed: Option<String>,
    selection: Option<String>,
    danger: Option<String>,
}

#[cfg(test)]
pub fn parse_look_json(raw: &str) -> Look {
    parse_look_json_with(raw, Language::En, false)
}

#[cfg(test)]
pub fn parse_look_json_with(raw: &str, fallback_language: Language, system_dark: bool) -> Look {
    let file = serde_json::from_str::<LookFile>(raw).unwrap_or_default();
    look_from_file(
        file,
        LookSource::Host,
        fallback_language,
        system_dark,
        None,
        None,
    )
}

pub fn load_look(path: Option<&Path>, cli: &CliArgs, system_dark: bool) -> Look {
    let fallback_language = cli
        .lang
        .as_deref()
        .map(Language::resolve)
        .unwrap_or(Language::En);
    let fallback_theme = cli.theme.as_deref();

    // Only a file that does not exist means "no host". A locked, empty or
    // half-written file still belongs to a host, so Obriva must not flash its
    // own brand colours over it.
    let (file, source) = match path.map(fs::read_to_string) {
        None => (LookFile::default(), LookSource::Standalone),
        Some(Ok(raw)) => (
            serde_json::from_str::<LookFile>(&raw).unwrap_or_default(),
            LookSource::Host,
        ),
        Some(Err(error)) if error.kind() == ErrorKind::NotFound => {
            (LookFile::default(), LookSource::Standalone)
        }
        Some(Err(_)) => (LookFile::default(), LookSource::Host),
    };

    look_from_file(
        file,
        source,
        fallback_language,
        system_dark,
        fallback_theme,
        cli.lang.as_deref(),
    )
}

pub fn look_json_path() -> Option<PathBuf> {
    if let Some(path) = std::env::var_os("RUSTYFILES_LOOK") {
        let path = PathBuf::from(path);
        if !path.as_os_str().is_empty() {
            return Some(path);
        }
    }

    let exe = std::env::current_exe().ok()?;
    let dir = exe.parent()?;
    Some(dir.join("..").join("..").join("look.json"))
}

pub fn look_stamp(path: &Path) -> Option<(SystemTime, u64)> {
    let metadata = fs::metadata(path).ok()?;
    Some((metadata.modified().ok()?, metadata.len()))
}

/// Result of checking `look.json` off the UI update thread.
#[derive(Debug, Clone, PartialEq)]
pub enum LookCheck {
    Unchanged,
    Changed {
        stamp: Option<(SystemTime, u64)>,
        look: Box<Look>,
        file_active: bool,
    },
}

fn look_from_file(
    file: LookFile,
    source: LookSource,
    fallback_language: Language,
    system_dark: bool,
    cli_theme: Option<&str>,
    cli_lang: Option<&str>,
) -> Look {
    let theme_setting = file
        .theme_setting
        .as_deref()
        .and_then(parse_theme_setting)
        .or_else(|| cli_theme.and_then(parse_theme_setting))
        .unwrap_or(ThemeSetting::System);

    let theme = file
        .theme
        .as_deref()
        .and_then(parse_look_theme)
        .unwrap_or_else(|| resolve_theme(theme_setting, cli_theme, system_dark));

    let language = file
        .language
        .as_deref()
        .map(Language::resolve)
        .or_else(|| cli_lang.map(Language::resolve))
        .unwrap_or(fallback_language);

    let mut look = match source {
        LookSource::Host => Look::for_theme(theme, language),
        LookSource::Standalone => Look::standalone(theme, language),
    };
    look.version = file.version.unwrap_or(1);
    look.theme_setting = theme_setting;
    look.font = file.font.filter(|font| !font.trim().is_empty());
    look.text_percent = file.text_percent.unwrap_or(100).clamp(50, 200);
    look.material = if theme == LookTheme::Black {
        Material::Solid
    } else {
        file.material
            .as_deref()
            .and_then(parse_material)
            .unwrap_or(Material::Solid)
    };
    look.glass = file.glass.map(|glass| GlassParams {
        frost: glass.frost.unwrap_or(50),
        tint: glass.tint.unwrap_or(50),
        refraction: glass.refraction.unwrap_or(50),
        saturation: glass.saturation.unwrap_or(50),
        surface: glass.surface.unwrap_or(50),
    });

    let mut host_accent = false;
    let mut host_accent_text = false;
    if let Some(accent) = file.accent.as_deref().and_then(parse_color) {
        look.accent = accent;
        look.colors.accent = accent;
        host_accent = true;
    }

    if let Some(colors) = file.colors {
        apply_colors(&mut look.colors, &colors);
        host_accent_text = colors
            .accent_text
            .as_deref()
            .and_then(parse_color)
            .is_some();
        if colors.accent.is_none() {
            look.colors.accent = look.accent;
        } else {
            look.accent = look.colors.accent;
            host_accent = true;
        }
    }

    // A host accent without its text colour would inherit one chosen for a
    // different accent, so pick whichever of black or white reads better.
    if host_accent && !host_accent_text {
        look.colors.accent_text = readable_on(look.accent);
    }

    if theme == LookTheme::Black {
        look.colors.window = Color::BLACK;
        look.colors.sidebar = Color::BLACK;
        look.colors.content = Color::BLACK;
        look.material = Material::Solid;
    }

    look
}

fn resolve_theme(setting: ThemeSetting, cli_theme: Option<&str>, system_dark: bool) -> LookTheme {
    match setting {
        ThemeSetting::Light => LookTheme::Light,
        ThemeSetting::Dark => LookTheme::Dark,
        ThemeSetting::Black => LookTheme::Black,
        ThemeSetting::System => match cli_theme.and_then(parse_theme_setting) {
            Some(ThemeSetting::Light) => LookTheme::Light,
            Some(ThemeSetting::Dark) => LookTheme::Dark,
            Some(ThemeSetting::Black) => LookTheme::Black,
            Some(ThemeSetting::System) | None => {
                if system_dark {
                    LookTheme::Dark
                } else {
                    LookTheme::Light
                }
            }
        },
    }
}

fn apply_colors(palette: &mut Palette, colors: &ColorsFile) {
    set_color(&mut palette.window, colors.window.as_deref());
    set_color(&mut palette.sidebar, colors.sidebar.as_deref());
    set_color(&mut palette.content, colors.content.as_deref());
    set_color(&mut palette.card, colors.card.as_deref());
    set_color(&mut palette.text, colors.text.as_deref());
    set_color(
        &mut palette.text_secondary,
        colors.text_secondary.as_deref(),
    );
    set_color(&mut palette.text_tertiary, colors.text_tertiary.as_deref());
    set_color(&mut palette.border, colors.border.as_deref());
    set_color(&mut palette.divider, colors.divider.as_deref());
    set_color(&mut palette.accent, colors.accent.as_deref());
    set_color(&mut palette.accent_text, colors.accent_text.as_deref());
    set_color(&mut palette.hover, colors.hover.as_deref());
    set_color(&mut palette.pressed, colors.pressed.as_deref());
    set_color(&mut palette.selection, colors.selection.as_deref());
    set_color(&mut palette.danger, colors.danger.as_deref());
}

fn set_color(target: &mut Color, value: Option<&str>) {
    if let Some(color) = value.and_then(parse_color) {
        *target = color;
    }
}

pub fn parse_color(value: &str) -> Option<Color> {
    let hex = value.trim().strip_prefix('#')?;
    match hex.len() {
        6 => {
            let rgb = u32::from_str_radix(hex, 16).ok()?;
            Some(Color::from_rgb8(
                ((rgb >> 16) & 0xff) as u8,
                ((rgb >> 8) & 0xff) as u8,
                (rgb & 0xff) as u8,
            ))
        }
        8 => {
            let rgba = u32::from_str_radix(hex, 16).ok()?;
            Some(Color::from_rgba8(
                ((rgba >> 24) & 0xff) as u8,
                ((rgba >> 16) & 0xff) as u8,
                ((rgba >> 8) & 0xff) as u8,
                (rgba & 0xff) as f32 / 255.0,
            ))
        }
        _ => None,
    }
}

fn parse_look_theme(value: &str) -> Option<LookTheme> {
    match value.trim().to_ascii_lowercase().as_str() {
        "light" => Some(LookTheme::Light),
        "dark" => Some(LookTheme::Dark),
        "black" => Some(LookTheme::Black),
        _ => None,
    }
}

fn parse_theme_setting(value: &str) -> Option<ThemeSetting> {
    match value.trim().to_ascii_lowercase().as_str() {
        "system" => Some(ThemeSetting::System),
        "light" => Some(ThemeSetting::Light),
        "dark" => Some(ThemeSetting::Dark),
        "black" => Some(ThemeSetting::Black),
        _ => None,
    }
}

fn parse_material(value: &str) -> Option<Material> {
    match value.trim().to_ascii_lowercase().as_str() {
        "mica" => Some(Material::Mica),
        "mica_alt" | "mica-alt" => Some(Material::MicaAlt),
        "acrylic" => Some(Material::Acrylic),
        "solid" => Some(Material::Solid),
        "glass" => Some(Material::Glass),
        _ => None,
    }
}

pub fn default_palette(theme: LookTheme) -> Palette {
    match theme {
        LookTheme::Light => Palette {
            window: Color::from_rgb8(0xf3, 0xf3, 0xf3),
            sidebar: Color::from_rgb8(0xee, 0xee, 0xee),
            content: Color::from_rgb8(0xf9, 0xf9, 0xf9),
            card: Color::from_rgb8(0xff, 0xff, 0xff),
            text: Color::from_rgb8(0x1a, 0x1a, 0x1a),
            text_secondary: Color::from_rgb8(0x5c, 0x5c, 0x5c),
            text_tertiary: Color::from_rgb8(0x8a, 0x8a, 0x8a),
            border: Color::from_rgba8(0x00, 0x00, 0x00, 0.12),
            divider: Color::from_rgba8(0x00, 0x00, 0x00, 0.10),
            accent: Color::from_rgb8(0x00, 0x67, 0xc0),
            accent_text: Color::from_rgb8(0xff, 0xff, 0xff),
            hover: Color::from_rgba8(0x00, 0x00, 0x00, 0.06),
            pressed: Color::from_rgba8(0x00, 0x00, 0x00, 0.10),
            selection: Color::from_rgba8(0x00, 0x67, 0xc0, 0.18),
            danger: Color::from_rgb8(0xc4, 0x2b, 0x1c),
        },
        LookTheme::Dark => Palette {
            window: Color::from_rgb8(0x20, 0x20, 0x20),
            sidebar: Color::from_rgb8(0x1c, 0x1c, 0x1c),
            content: Color::from_rgb8(0x27, 0x27, 0x27),
            card: Color::from_rgb8(0x2c, 0x2c, 0x2c),
            text: Color::from_rgb8(0xf3, 0xf3, 0xf3),
            text_secondary: Color::from_rgb8(0xc8, 0xc8, 0xc8),
            text_tertiary: Color::from_rgb8(0x9a, 0x9a, 0x9a),
            border: Color::from_rgba8(0xff, 0xff, 0xff, 0.08),
            divider: Color::from_rgba8(0xff, 0xff, 0xff, 0.07),
            accent: Color::from_rgb8(0x29, 0xf7, 0xff),
            accent_text: Color::from_rgba8(0x00, 0x00, 0x00, 0.90),
            hover: Color::from_rgba8(0xff, 0xff, 0xff, 0.06),
            pressed: Color::from_rgba8(0xff, 0xff, 0xff, 0.10),
            selection: Color::from_rgba8(0xff, 0xff, 0xff, 0.09),
            danger: Color::from_rgb8(0xff, 0x99, 0xa4),
        },
        LookTheme::Black => Palette {
            window: Color::BLACK,
            sidebar: Color::BLACK,
            content: Color::BLACK,
            card: Color::from_rgb8(0x0a, 0x0a, 0x0a),
            text: Color::from_rgb8(0xf5, 0xf5, 0xf5),
            text_secondary: Color::from_rgb8(0xb8, 0xb8, 0xb8),
            text_tertiary: Color::from_rgb8(0x8a, 0x8a, 0x8a),
            border: Color::from_rgba8(0xff, 0xff, 0xff, 0.10),
            divider: Color::from_rgba8(0xff, 0xff, 0xff, 0.08),
            accent: Color::from_rgb8(0x29, 0xf7, 0xff),
            accent_text: Color::from_rgb8(0x00, 0x00, 0x00),
            hover: Color::from_rgba8(0xff, 0xff, 0xff, 0.08),
            pressed: Color::from_rgba8(0xff, 0xff, 0xff, 0.12),
            selection: Color::from_rgba8(0xff, 0xff, 0xff, 0.10),
            danger: Color::from_rgb8(0xff, 0x99, 0xa4),
        },
    }
}

/// Obriva's own palette: neutrals tinted with petroleum and one teal accent.
pub fn petroleum_palette(theme: LookTheme) -> Palette {
    match theme {
        LookTheme::Light => Palette {
            window: Color::from_rgb8(0xed, 0xf2, 0xf1),
            sidebar: Color::from_rgb8(0xe5, 0xeb, 0xea),
            content: Color::from_rgb8(0xf6, 0xf9, 0xf8),
            card: Color::from_rgb8(0xff, 0xff, 0xff),
            text: Color::from_rgb8(0x14, 0x21, 0x1f),
            text_secondary: Color::from_rgb8(0x4a, 0x5b, 0x5a),
            text_tertiary: Color::from_rgb8(0x5a, 0x6a, 0x69),
            border: Color::from_rgba8(0x14, 0x21, 0x1f, 0.16),
            divider: Color::from_rgba8(0x14, 0x21, 0x1f, 0.10),
            accent: Color::from_rgb8(0x0a, 0x6a, 0x70),
            accent_text: Color::from_rgb8(0xff, 0xff, 0xff),
            hover: Color::from_rgba8(0x14, 0x21, 0x1f, 0.05),
            pressed: Color::from_rgba8(0x14, 0x21, 0x1f, 0.09),
            selection: Color::from_rgba8(0x0a, 0x6a, 0x70, 0.12),
            danger: Color::from_rgb8(0xb3, 0x37, 0x2b),
        },
        LookTheme::Dark => Palette {
            window: Color::from_rgb8(0x11, 0x19, 0x1c),
            sidebar: Color::from_rgb8(0x0e, 0x15, 0x18),
            content: Color::from_rgb8(0x15, 0x1f, 0x22),
            card: Color::from_rgb8(0x1d, 0x29, 0x2c),
            text: Color::from_rgb8(0xe8, 0xef, 0xee),
            text_secondary: Color::from_rgb8(0xa8, 0xb7, 0xb6),
            text_tertiary: Color::from_rgb8(0x8a, 0x9a, 0x97),
            border: Color::from_rgba8(0xe8, 0xef, 0xee, 0.11),
            divider: Color::from_rgba8(0xe8, 0xef, 0xee, 0.08),
            accent: Color::from_rgb8(0x5c, 0xe6, 0xdc),
            accent_text: Color::from_rgb8(0x06, 0x21, 0x1f),
            hover: Color::from_rgba8(0xe8, 0xef, 0xee, 0.06),
            pressed: Color::from_rgba8(0xe8, 0xef, 0xee, 0.10),
            selection: Color::from_rgba8(0x5c, 0xe6, 0xdc, 0.12),
            danger: Color::from_rgb8(0xff, 0x9a, 0x8f),
        },
        LookTheme::Black => Palette {
            window: Color::BLACK,
            sidebar: Color::BLACK,
            content: Color::BLACK,
            card: Color::from_rgb8(0x0b, 0x10, 0x11),
            text: Color::from_rgb8(0xee, 0xf3, 0xf2),
            text_secondary: Color::from_rgb8(0xaa, 0xb7, 0xb5),
            text_tertiary: Color::from_rgb8(0x82, 0x92, 0x8f),
            border: Color::from_rgba8(0xee, 0xf3, 0xf2, 0.16),
            divider: Color::from_rgba8(0xee, 0xf3, 0xf2, 0.11),
            accent: Color::from_rgb8(0x5c, 0xe6, 0xdc),
            accent_text: Color::from_rgb8(0x06, 0x21, 0x1f),
            hover: Color::from_rgba8(0xee, 0xf3, 0xf2, 0.08),
            pressed: Color::from_rgba8(0xee, 0xf3, 0xf2, 0.13),
            selection: Color::from_rgba8(0x5c, 0xe6, 0xdc, 0.15),
            danger: Color::from_rgb8(0xff, 0x9a, 0x8f),
        },
    }
}

/// Paints `overlay` on top of an opaque `base`.
pub fn flatten(base: Color, overlay: Color) -> Color {
    let alpha = overlay.a;
    Color {
        r: overlay.r * alpha + base.r * (1.0 - alpha),
        g: overlay.g * alpha + base.g * (1.0 - alpha),
        b: overlay.b * alpha + base.b * (1.0 - alpha),
        a: 1.0,
    }
}

/// Black or white, whichever contrasts more with `background`.
pub fn readable_on(background: Color) -> Color {
    let background = flatten(Color::BLACK, background);
    if background.relative_contrast(Color::WHITE) >= background.relative_contrast(Color::BLACK) {
        Color::WHITE
    } else {
        Color::BLACK
    }
}

/// Moves `color` toward `ink` only as far as needed to reach `minimum`
/// contrast against an opaque `background`.
pub fn ensure_contrast(color: Color, ink: Color, background: Color, minimum: f32) -> Color {
    const STEPS: u8 = 20;
    let color = flatten(background, color);
    let ink = flatten(background, ink);
    for step in 0..=STEPS {
        let mixed = flatten(
            color,
            Color {
                a: f32::from(step) / f32::from(STEPS),
                ..ink
            },
        );
        if mixed.relative_contrast(background) >= minimum {
            return mixed;
        }
    }
    ink
}

/// Opaque colour behind everything when the window is not translucent.
fn window_base(theme: LookTheme) -> Color {
    match theme {
        LookTheme::Light => Color::WHITE,
        LookTheme::Dark => Color::from_rgb8(0x20, 0x20, 0x20),
        LookTheme::Black => Color::BLACK,
    }
}

impl Look {
    /// True when the Windows material must show through Obriva's surfaces.
    pub fn is_translucent(&self) -> bool {
        self.theme != LookTheme::Black
            && self.material != Material::Solid
            && self.colors.window.a < 1.0
    }

    /// Opaque equivalent of the window background.
    pub fn solid_window(&self) -> Color {
        flatten(window_base(self.theme), self.colors.window)
    }

    /// Opaque equivalent of the content background.
    pub fn solid_content(&self) -> Color {
        flatten(self.solid_window(), self.colors.content)
    }

    /// Opaque equivalent of the sidebar background.
    pub fn solid_sidebar(&self) -> Color {
        flatten(self.solid_window(), self.colors.sidebar)
    }

    /// Opaque card colour.
    pub fn solid_card(&self) -> Color {
        flatten(self.solid_content(), self.colors.card)
    }
}

/// Theme for iced's built-in widgets, derived from the active look so that
/// nothing falls back to iced's own blue.
pub fn iced_theme(look: &Look) -> iced::Theme {
    let background = look.solid_window();
    iced::Theme::custom(
        "Obriva",
        iced::theme::Palette {
            background,
            text: flatten(background, look.colors.text),
            primary: flatten(background, look.colors.accent),
            success: flatten(background, look.colors.accent),
            warning: Color::from_rgb8(0xd9, 0x77, 0x06),
            danger: flatten(background, look.colors.danger),
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::CliArgs;

    const SAMPLE: &str = r##"{
      "version": 1,
      "theme": "dark",
      "theme_setting": "system",
      "language": "en",
      "accent": "#29F7FF",
      "font": "Segoe UI Variable Text",
      "text_percent": 125,
      "material": "glass",
      "glass": { "frost": 50, "tint": 40, "refraction": 30, "saturation": 20, "surface": 10 },
      "colors": {
        "window": "#20202066",
        "sidebar": "#00000000",
        "content": "#14141473",
        "card": "#2C2C2C",
        "text": "#FFFFFFF0",
        "text_secondary": "#FFFFFFB3",
        "text_tertiary": "#FFFFFF75",
        "border": "#FFFFFF14",
        "divider": "#FFFFFF12",
        "accent": "#29F7FF",
        "accent_text": "#000000E6",
        "hover": "#FFFFFF0F",
        "pressed": "#FFFFFF1A",
        "selection": "#FFFFFF16",
        "danger": "#FF99A4"
      }
    }"##;

    #[test]
    fn parses_a_complete_look_file() {
        let look = parse_look_json(SAMPLE);

        assert_eq!(look.theme, LookTheme::Dark);
        assert_eq!(look.theme_setting, ThemeSetting::System);
        assert_eq!(look.language, Language::En);
        assert_eq!(look.font.as_deref(), Some("Segoe UI Variable Text"));
        assert_eq!(look.text_percent, 125);
        assert_eq!(look.material, Material::Glass);
        assert_eq!(look.glass.unwrap().frost, 50);
        assert_eq!(look.colors.card, Color::from_rgb8(0x2c, 0x2c, 0x2c));
        assert!((look.colors.window.a - (0x66 as f32 / 255.0)).abs() < 0.01);
    }

    #[test]
    fn missing_or_invalid_look_uses_defaults() {
        let missing = parse_look_json("");
        let invalid = parse_look_json("{not json");
        let partial = parse_look_json(r#"{ "theme": "light" }"#);

        assert_eq!(missing.theme, LookTheme::Light);
        assert_eq!(invalid.language, Language::En);
        assert_eq!(partial.theme, LookTheme::Light);
        assert_eq!(partial.text_percent, 100);
        assert_eq!(partial.material, Material::Solid);
    }

    #[test]
    fn maps_black_theme_to_oled_palette_and_solid_material() {
        let look = parse_look_json(r#"{ "theme": "black", "material": "mica" }"#);

        assert_eq!(look.theme, LookTheme::Black);
        assert_eq!(look.material, Material::Solid);
        assert_eq!(look.colors.window, Color::BLACK);
        assert!(!look.is_translucent());
        assert_eq!(iced_theme(&look).palette().background, Color::BLACK);
    }

    #[test]
    fn iced_theme_follows_the_host_accent() {
        let look = parse_look_json(r##"{ "theme": "light", "accent": "#C2185B" }"##);
        let palette = iced_theme(&look).palette();
        assert_eq!(palette.primary, Color::from_rgb8(0xc2, 0x18, 0x5b));
        assert_eq!(palette.background, look.solid_window());

        let translucent = iced_theme(&parse_look_json(SAMPLE)).palette();
        assert_eq!(translucent.background.a, 1.0);
        assert_eq!(translucent.text.a, 1.0);
    }

    #[test]
    fn petroleum_is_used_only_without_a_look_file() {
        let dir = std::env::temp_dir().join(format!("obriva-look-source-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("look.json");
        let cli = CliArgs::default();

        let absent = load_look(Some(&path), &cli, true);
        assert_eq!(absent.source, LookSource::Standalone);
        assert_eq!(absent.colors, petroleum_palette(LookTheme::Dark));
        assert_eq!(load_look(None, &cli, false).source, LookSource::Standalone);

        for raw in ["", "{not json", "{}"] {
            fs::write(&path, raw).unwrap();
            let host = load_look(Some(&path), &cli, true);
            assert_eq!(host.source, LookSource::Host, "{raw:?}");
            assert_eq!(host.colors, default_palette(LookTheme::Dark), "{raw:?}");
        }
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn host_accent_without_text_colour_gets_a_readable_one() {
        let dark_accent = parse_look_json(r##"{ "theme": "dark", "accent": "#0B2E6B" }"##);
        assert_eq!(dark_accent.colors.accent_text, Color::WHITE);

        let light_accent = parse_look_json(r##"{ "theme": "light", "accent": "#FFE066" }"##);
        assert_eq!(light_accent.colors.accent_text, Color::BLACK);

        let explicit = parse_look_json(SAMPLE);
        assert!((explicit.colors.accent_text.a - 0.90).abs() < 0.01);
    }

    #[test]
    fn switching_theme_keeps_the_host_accent_or_the_petroleum_palette() {
        let host = parse_look_json(SAMPLE);
        let light = host.switched_to(LookTheme::Light);
        assert_eq!(light.colors.accent, host.accent);
        assert_eq!(light.colors.accent_text, Color::BLACK);
        assert_eq!(light.font, host.font);
        assert_eq!(light.text_percent, host.text_percent);
        assert_eq!(light.material, host.material);

        let own = Look::standalone(LookTheme::Dark, Language::Es).switched_to(LookTheme::Light);
        assert_eq!(own.source, LookSource::Standalone);
        assert_eq!(own.colors, petroleum_palette(LookTheme::Light));
        assert_eq!(own.language, Language::Es);
    }

    #[test]
    fn petroleum_text_is_readable_on_every_surface() {
        for theme in [LookTheme::Light, LookTheme::Dark, LookTheme::Black] {
            let look = Look::standalone(theme, Language::En);
            let colors = look.colors;
            for surface in [
                look.solid_window(),
                look.solid_sidebar(),
                look.solid_content(),
                look.solid_card(),
            ] {
                assert!(colors.text.relative_contrast(surface) >= 7.0, "{theme:?}");
                for ink in [
                    colors.text_secondary,
                    colors.text_tertiary,
                    colors.accent,
                    colors.danger,
                ] {
                    let ratio = ink.relative_contrast(surface);
                    assert!(ratio >= 4.5, "{theme:?} {ink:?} {ratio}");
                }
            }
            assert!(colors.accent_text.relative_contrast(colors.accent) >= 4.5);
        }
    }

    #[test]
    fn ensure_contrast_only_moves_unreadable_colours() {
        let ink = Color::from_rgb8(0x14, 0x21, 0x1f);
        let readable = Color::from_rgb8(0x0a, 0x6a, 0x70);
        assert_eq!(
            ensure_contrast(readable, ink, Color::WHITE, 4.5).into_rgba8(),
            readable.into_rgba8()
        );

        let cyan = Color::from_rgb8(0x29, 0xf7, 0xff);
        let fixed = ensure_contrast(cyan, ink, Color::WHITE, 4.5);
        assert!(cyan.relative_contrast(Color::WHITE) < 4.5);
        assert!(fixed.relative_contrast(Color::WHITE) >= 4.5);
        assert!(fixed.b > fixed.r, "keeps the hue of the accent");
    }

    #[test]
    fn translucency_needs_a_material_and_a_translucent_window() {
        assert!(parse_look_json(SAMPLE).is_translucent());
        assert!(!parse_look_json(r#"{ "material": "mica" }"#).is_translucent());
        assert!(!parse_look_json(r##"{ "colors": { "window": "#20202066" } }"##).is_translucent());
    }

    #[test]
    fn scales_typography_from_text_percent() {
        let look = parse_look_json(r#"{ "text_percent": 125 }"#);
        assert!((look.text_scale() - 1.25).abs() < f32::EPSILON);
        assert!((Look::defaults().text_scale() - 1.0).abs() < f32::EPSILON);
    }

    #[test]
    fn cli_theme_and_lang_apply_when_look_file_is_absent() {
        let cli = CliArgs {
            theme: Some("light".to_owned()),
            lang: Some("es".to_owned()),
            ..CliArgs::default()
        };
        let look = load_look(None, &cli, true);

        assert_eq!(look.theme, LookTheme::Light);
        assert_eq!(look.language, Language::Es);
    }

    #[test]
    fn unknown_language_in_look_falls_back_to_english() {
        let look = parse_look_json(r#"{ "language": "tr" }"#);
        assert_eq!(look.language, Language::En);
    }

    #[test]
    fn system_theme_follows_the_os_when_look_is_missing() {
        let dark = load_look(None, &CliArgs::default(), true);
        let light = load_look(None, &CliArgs::default(), false);
        assert_eq!(dark.theme, LookTheme::Dark);
        assert_eq!(light.theme, LookTheme::Light);
    }
}
