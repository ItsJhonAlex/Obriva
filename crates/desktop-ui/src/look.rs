use std::fs;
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

#[derive(Debug, Clone, PartialEq)]
pub struct Look {
    pub version: u32,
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
        Self::for_theme(LookTheme::Dark, Language::En)
    }

    pub fn for_theme(theme: LookTheme, language: Language) -> Self {
        let colors = default_palette(theme);
        Self {
            version: 1,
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

    pub fn scaled(&self, size: f32) -> f32 {
        size * self.text_scale()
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
    look_from_file(file, fallback_language, system_dark, None, None)
}

pub fn load_look(path: Option<&Path>, cli: &CliArgs, system_dark: bool) -> Look {
    let fallback_language = cli
        .lang
        .as_deref()
        .map(Language::resolve)
        .unwrap_or(Language::En);
    let fallback_theme = cli.theme.as_deref();

    let Some(path) = path else {
        return look_from_file(
            LookFile::default(),
            fallback_language,
            system_dark,
            fallback_theme,
            cli.lang.as_deref(),
        );
    };

    match fs::read_to_string(path) {
        Ok(raw) => {
            let file = serde_json::from_str::<LookFile>(&raw).unwrap_or_default();
            look_from_file(
                file,
                fallback_language,
                system_dark,
                fallback_theme,
                cli.lang.as_deref(),
            )
        }
        Err(_) => look_from_file(
            LookFile::default(),
            fallback_language,
            system_dark,
            fallback_theme,
            cli.lang.as_deref(),
        ),
    }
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

    let mut look = Look::for_theme(theme, language);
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

    if let Some(accent) = file.accent.as_deref().and_then(parse_color) {
        look.accent = accent;
        look.colors.accent = accent;
    }

    if let Some(colors) = file.colors {
        apply_colors(&mut look.colors, &colors);
        if colors.accent.is_none() {
            look.colors.accent = look.accent;
        } else {
            look.accent = look.colors.accent;
        }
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

pub fn map_theme(theme: LookTheme) -> iced::Theme {
    match theme {
        LookTheme::Light => iced::Theme::Light,
        LookTheme::Dark | LookTheme::Black => iced::Theme::Dark,
    }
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
        assert_eq!(map_theme(look.theme), iced::Theme::Dark);
        assert_eq!(map_theme(LookTheme::Light), iced::Theme::Light);
    }

    #[test]
    fn scales_typography_from_text_percent() {
        let look = parse_look_json(r#"{ "text_percent": 125 }"#);
        assert!((look.scaled(16.0) - 20.0).abs() < f32::EPSILON);
        assert!((Look::defaults().scaled(16.0) - 16.0).abs() < f32::EPSILON);
    }

    #[test]
    fn cli_theme_and_lang_apply_when_look_file_is_absent() {
        let cli = CliArgs {
            theme: Some("light".to_owned()),
            lang: Some("es".to_owned()),
            uninstall: false,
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
