//! Design tokens and widget styles. Everything here is derived from the active
//! [`Look`] once, when it is installed, and then read as a cheap copy.

use std::cell::{Cell, RefCell};
use std::sync::Mutex;

use iced::font::Weight;
use iced::widget::{button, container, pick_list, scrollable, text_editor, text_input};
use iced::{Background, Border, Color, Font, Shadow, Vector, border, overlay};

use taskflow_core::{AccentColor, DueStatus, Priority};

use crate::i18n::Language;
use crate::look::{Look, LookTheme, Palette, ensure_contrast, flatten, readable_on};

/// Type scale at 100 % text size.
pub const TITLE: f32 = 26.0;
pub const SECTION: f32 = 18.0;
pub const BODY: f32 = 14.0;
pub const CONTROL: f32 = 13.0;
pub const META: f32 = 12.0;
/// Only for Calendar cells.
pub const MICRO: f32 = 11.0;

/// Corner radii. Nested shapes subtract the padding between them.
pub const RADIUS_CHIP: f32 = 4.0;
pub const RADIUS_CONTROL: f32 = 8.0;
pub const RADIUS_MENU: f32 = 12.0;
pub const RADIUS_PANEL: f32 = 16.0;

/// Minimum contrast for text and for coloured marks.
const TEXT_CONTRAST: f32 = 4.5;
const MARK_CONTRAST: f32 = 3.0;

/// Used when no host provides a font. Naming it keeps weights consistent
/// instead of depending on the renderer's generic sans-serif.
#[cfg(windows)]
const FALLBACK_FONT: Font = Font::with_name("Segoe UI");
#[cfg(not(windows))]
const FALLBACK_FONT: Font = Font::DEFAULT;

/// Values derived from the active look.
#[derive(Clone, Copy)]
struct Tokens {
    theme: LookTheme,
    language: Language,
    scale: f32,
    translucent: bool,
    palette: Palette,
    window: Color,
    sidebar: Color,
    content: Color,
    card: Color,
    accent_ink: Color,
    danger_ink: Color,
    font: Font,
}

impl Tokens {
    fn of(look: &Look) -> Self {
        let palette = look.colors;
        let content = look.solid_content();
        let card = look.solid_card();
        // Text sits both on the content and on cards: satisfy the harder one.
        let ink = |color: Color| {
            let on_content = ensure_contrast(color, palette.text, content, TEXT_CONTRAST);
            ensure_contrast(on_content, palette.text, card, TEXT_CONTRAST)
        };
        Self {
            theme: look.theme,
            language: look.language,
            scale: look.text_scale(),
            translucent: look.is_translucent(),
            palette,
            window: look.solid_window(),
            sidebar: look.solid_sidebar(),
            content,
            card,
            accent_ink: ink(palette.accent),
            danger_ink: ink(palette.danger),
            font: font_of(look),
        }
    }
}

thread_local! {
    static LOOK: RefCell<Look> = RefCell::new(Look::defaults());
    static TOKENS: Cell<Tokens> = Cell::new(Tokens::of(&Look::defaults()));
}

pub fn install(look: Look) {
    TOKENS.with(|tokens| tokens.set(Tokens::of(&look)));
    LOOK.with(|current| *current.borrow_mut() = look);
}

pub fn current() -> Look {
    LOOK.with(|current| current.borrow().clone())
}

fn tokens() -> Tokens {
    TOKENS.with(Cell::get)
}

/// Font requested by a look. iced needs a `'static` family name, so each
/// distinct name is leaked once and reused when the host switches back to it.
pub fn font_of(look: &Look) -> Font {
    static NAMES: Mutex<Vec<&'static str>> = Mutex::new(Vec::new());

    let Some(name) = look.font.as_deref() else {
        return FALLBACK_FONT;
    };
    let mut names = NAMES.lock().unwrap_or_else(|error| error.into_inner());
    let interned = names
        .iter()
        .copied()
        .find(|known| *known == name)
        .unwrap_or_else(|| {
            let leaked: &'static str = Box::leak(name.to_owned().into_boxed_str());
            names.push(leaked);
            leaked
        });
    Font::with_name(interned)
}

pub fn font() -> Font {
    tokens().font
}

pub fn font_strong() -> Font {
    Font {
        weight: Weight::Semibold,
        ..tokens().font
    }
}

/// Font of the interface glyphs. Without it Windows may draw some of them,
/// such as the gear, as colour emoji that ignore the theme.
pub fn font_symbols() -> Font {
    if cfg!(windows) {
        Font::with_name("Segoe UI Symbol")
    } else {
        font()
    }
}

/// Icon font that ships with Windows 10 and 11.
pub fn font_icons() -> Font {
    if cfg!(windows) {
        Font::with_name("Segoe MDL2 Assets")
    } else {
        font()
    }
}

pub fn strings() -> crate::i18n::Strings {
    crate::i18n::Strings::new(tokens().language)
}

pub fn text_scale() -> f32 {
    tokens().scale
}

pub fn scaled(size: f32) -> f32 {
    size * tokens().scale
}

// --- Colours -------------------------------------------------------------

pub fn text_color() -> Color {
    tokens().palette.text
}

pub fn muted() -> Color {
    tokens().palette.text_secondary
}

pub fn subtle() -> Color {
    tokens().palette.text_tertiary
}

/// Danger as text: readable on content and cards.
pub fn danger() -> Color {
    tokens().danger_ink
}

/// Accent as a surface or a mark.
pub fn accent_color() -> Color {
    tokens().palette.accent
}

pub fn accent_text() -> Color {
    tokens().palette.accent_text
}

/// Accent as text: moved toward the text colour until it is readable.
pub fn accent_ink() -> Color {
    tokens().accent_ink
}

/// Accent for thin strokes such as rings and bars.
pub fn accent_mark() -> Color {
    mark(accent_color())
}

/// Ink for a glyph drawn on top of [`accent_mark`].
pub fn on_accent_mark() -> Color {
    let mark = accent_mark();
    if mark.into_rgba8() == accent_color().into_rgba8() {
        accent_text()
    } else {
        readable_on(mark)
    }
}

/// Background behind the whole window. Keeps the host alpha when a Windows
/// material has to show through.
pub fn window_bg() -> Color {
    let tokens = tokens();
    if tokens.translucent {
        tokens.palette.window
    } else {
        tokens.window
    }
}

/// Painted once on top of [`window_bg`].
pub fn sidebar_bg() -> Color {
    let tokens = tokens();
    if tokens.translucent {
        tokens.palette.sidebar
    } else {
        tokens.sidebar
    }
}

/// Painted once on top of [`window_bg`].
pub fn content_bg() -> Color {
    let tokens = tokens();
    if tokens.translucent {
        tokens.palette.content
    } else {
        tokens.content
    }
}

pub fn card_bg() -> Color {
    tokens().card
}

/// Sunken surface that holds cards.
pub fn well_bg() -> Color {
    match tokens().theme {
        LookTheme::Light => Color::from_rgba(0.0, 0.0, 0.0, 0.045),
        LookTheme::Dark => Color::from_rgba(0.0, 0.0, 0.0, 0.22),
        LookTheme::Black => Color::from_rgba(1.0, 1.0, 1.0, 0.045),
    }
}

pub fn divider_bg() -> Color {
    tokens().palette.divider
}

pub fn border_color() -> Color {
    tokens().palette.border
}

pub fn hover_bg() -> Color {
    tokens().palette.hover
}

pub fn selected_bg() -> Color {
    tokens().palette.selection
}

/// Dim layer behind dialogs. `visibility` goes from 0 to 1 while it appears.
pub fn scrim(visibility: f32) -> Color {
    let alpha = if tokens().theme == LookTheme::Light {
        0.40
    } else {
        0.55
    };
    Color::from_rgba(0.0, 0.0, 0.0, alpha * visibility.clamp(0.0, 1.0))
}

pub fn faded(color: Color, alpha: f32) -> Color {
    Color {
        a: color.a * alpha,
        ..color
    }
}

/// Opaque mix of `tint` over the card colour.
pub fn tinted_card(tint: Color, amount: f32) -> Color {
    flatten(card_bg(), Color { a: amount, ..tint })
}

/// Keeps a coloured mark visible on the current theme.
fn mark(color: Color) -> Color {
    let tokens = tokens();
    ensure_contrast(color, tokens.palette.text, tokens.card, MARK_CONTRAST)
}

/// Colour of the priority mark. Never used for text.
pub fn priority_color(priority: Priority) -> Color {
    let light = tokens().theme == LookTheme::Light;
    let pick = |on_light: (u8, u8, u8), on_dark: (u8, u8, u8)| {
        let (r, g, b) = if light { on_light } else { on_dark };
        Color::from_rgb8(r, g, b)
    };
    match priority {
        Priority::None => subtle(),
        Priority::Low => pick((0x2B, 0x6C, 0xB0), (0x63, 0xB3, 0xED)),
        Priority::Medium => pick((0xB7, 0x79, 0x1F), (0xF6, 0xAD, 0x55)),
        Priority::High => pick((0xC0, 0x56, 0x21), (0xFB, 0x92, 0x3C)),
        Priority::Urgent => danger(),
    }
}

/// Colour of a due date inside a meta line: only overdue stands out.
pub fn due_color(status: DueStatus) -> Color {
    match status {
        DueStatus::Overdue => danger(),
        DueStatus::Today => text_color(),
        DueStatus::Upcoming | DueStatus::None => muted(),
    }
}

/// Colour of a project, space or appointment mark. Never used for text.
pub fn accent_swatch(color: AccentColor) -> Color {
    let base = match color {
        AccentColor::Default => return accent_mark(),
        AccentColor::Blue => Color::from_rgb8(0x3B, 0x82, 0xF6),
        AccentColor::Indigo => Color::from_rgb8(0x63, 0x66, 0xF1),
        AccentColor::Purple => Color::from_rgb8(0x93, 0x33, 0xEA),
        AccentColor::Pink => Color::from_rgb8(0xEC, 0x48, 0x99),
        AccentColor::Red => Color::from_rgb8(0xEF, 0x44, 0x44),
        AccentColor::Orange => Color::from_rgb8(0xF9, 0x73, 0x16),
        AccentColor::Amber => Color::from_rgb8(0xD9, 0x77, 0x06),
        AccentColor::Green => Color::from_rgb8(0x16, 0xA3, 0x4A),
        AccentColor::Teal => Color::from_rgb8(0x0D, 0x94, 0x88),
    };
    mark(base)
}

// --- Elevation -----------------------------------------------------------

fn shadow(y: f32, blur: f32, alpha: f32) -> Shadow {
    Shadow {
        color: Color::from_rgba(0.0, 0.0, 0.0, alpha),
        offset: Vector::new(0.0, y),
        blur_radius: blur,
    }
}

/// Dark themes separate surfaces with a border because shadows barely show.
fn elevated(background: Color, radius: f32, light: Shadow, dark: Shadow) -> container::Style {
    let theme = tokens().theme;
    container::Style {
        background: Some(background.into()),
        text_color: Some(text_color()),
        border: Border {
            color: if theme == LookTheme::Light {
                Color::TRANSPARENT
            } else {
                border_color()
            },
            width: if theme == LookTheme::Light { 0.0 } else { 1.0 },
            radius: radius.into(),
        },
        shadow: if theme == LookTheme::Light {
            light
        } else {
            dark
        },
        ..container::Style::default()
    }
}

/// Resting card.
pub fn card_style(background: Color) -> container::Style {
    elevated(
        background,
        RADIUS_CONTROL,
        shadow(1.0, 3.0, 0.10),
        Shadow::default(),
    )
}

/// Card that groups related settings. It keeps a border in every theme,
/// because shadows get cut inside scroll areas.
pub fn group_style() -> container::Style {
    container::Style {
        background: Some(card_bg().into()),
        text_color: Some(text_color()),
        border: border::rounded(RADIUS_MENU)
            .color(border_color())
            .width(1.0),
        ..container::Style::default()
    }
}

/// Card outlined and lightly washed with the accent.
pub fn accent_card_style() -> container::Style {
    let wash = iced::gradient::Linear::new(iced::Radians(2.4))
        .add_stop(0.0, tinted_card(accent_color(), 0.14))
        .add_stop(1.0, tinted_card(accent_color(), 0.03));
    container::Style {
        background: Some(wash.into()),
        text_color: Some(text_color()),
        border: border::rounded(RADIUS_MENU)
            .color(faded(accent_mark(), 0.55))
            .width(1.0),
        ..container::Style::default()
    }
}

/// Menus and the dragged card.
pub fn floating_style(radius: f32) -> container::Style {
    elevated(
        card_bg(),
        radius,
        shadow(8.0, 24.0, 0.18),
        shadow(8.0, 24.0, 0.38),
    )
}

/// Small group of buttons that appears over a hovered row.
pub fn floating_toolbar_style() -> container::Style {
    let mut style = card_style(tinted_card(text_color(), 0.04));
    style.border = Border {
        color: border_color(),
        width: 1.0,
        radius: RADIUS_CONTROL.into(),
    };
    style
}

pub fn dialog_style() -> container::Style {
    elevated(
        card_bg(),
        RADIUS_PANEL,
        shadow(16.0, 48.0, 0.24),
        shadow(16.0, 48.0, 0.50),
    )
}

/// Borderless sunken panel.
pub fn well_style(radius: f32) -> container::Style {
    container::Style {
        background: Some(well_bg().into()),
        border: border::rounded(radius),
        ..container::Style::default()
    }
}

/// Flat rounded surface of any colour.
pub fn fill_style(background: Color, radius: f32) -> container::Style {
    container::Style {
        background: Some(background.into()),
        border: border::rounded(radius),
        ..container::Style::default()
    }
}

// --- Widget styles -------------------------------------------------------

fn button_style(background: Color, text: Color, radius: f32) -> button::Style {
    button::Style {
        background: Some(Background::Color(background)),
        text_color: text,
        border: border::rounded(radius),
        ..button::Style::default()
    }
}

/// Button without a resting surface. `resting` is what it shows when idle.
pub fn ghost_button(resting: Color, radius: f32, status: button::Status) -> button::Style {
    let background = match status {
        button::Status::Hovered => {
            if resting.a > 0.0 {
                resting
            } else {
                hover_bg()
            }
        }
        button::Status::Pressed => tokens().palette.pressed,
        button::Status::Active | button::Status::Disabled => resting,
    };
    button_style(background, text_color(), radius)
}

/// Secondary action.
pub fn outline_button(status: button::Status) -> button::Style {
    let mut style = ghost_button(Color::TRANSPARENT, RADIUS_CONTROL, status);
    style.border = Border {
        color: border_color(),
        width: 1.0,
        radius: RADIUS_CONTROL.into(),
    };
    if status == button::Status::Disabled {
        style.text_color = faded(muted(), 0.6);
    }
    style
}

fn filled_button(fill: Color, ink: Color, status: button::Status) -> button::Style {
    let amount = match status {
        button::Status::Hovered => 0.10,
        button::Status::Pressed => 0.18,
        button::Status::Active | button::Status::Disabled => 0.0,
    };
    let background = flatten(fill, Color { a: amount, ..ink });
    button_style(background, ink, RADIUS_CONTROL)
}

pub fn primary_button(status: button::Status) -> button::Style {
    filled_button(accent_color(), accent_text(), status)
}

/// Highlighted action that does not compete with the primary one.
pub fn accent_button(status: button::Status) -> button::Style {
    let amount = match status {
        button::Status::Hovered => 0.28,
        button::Status::Pressed => 0.36,
        button::Status::Active | button::Status::Disabled => 0.20,
    };
    let mut style = button_style(
        tinted_card(accent_color(), amount),
        text_color(),
        RADIUS_CONTROL,
    );
    style.border = style.border.color(accent_mark()).width(1.0);
    style
}

pub fn danger_button(status: button::Status) -> button::Style {
    let fill = tokens().palette.danger;
    filled_button(fill, readable_on(fill), status)
}

/// One option of a segmented control.
pub fn segment_button(selected: bool, status: button::Status) -> button::Style {
    if !selected {
        let mut style = ghost_button(Color::TRANSPARENT, RADIUS_CONTROL - 2.0, status);
        style.text_color = muted();
        return style;
    }
    let raised = card_style(match tokens().theme {
        LookTheme::Light => card_bg(),
        // A plain card would vanish inside the dark well.
        LookTheme::Dark | LookTheme::Black => tinted_card(text_color(), 0.10),
    });
    button::Style {
        background: raised.background,
        text_color: text_color(),
        border: border::rounded(RADIUS_CONTROL - 2.0),
        shadow: raised.shadow,
        ..button::Style::default()
    }
}

/// Selectable option with a visible outline, e.g. icons and colours.
pub fn option_button(selected: bool, status: button::Status) -> button::Style {
    let mut style = ghost_button(
        if selected {
            selected_bg()
        } else {
            Color::TRANSPARENT
        },
        RADIUS_CONTROL,
        status,
    );
    style.border = Border {
        color: if selected {
            accent_mark()
        } else {
            border_color()
        },
        width: if selected { 1.5 } else { 1.0 },
        radius: RADIUS_CONTROL.into(),
    };
    style
}

fn field_border(focused: bool, hovered: bool) -> Border {
    Border {
        color: if focused {
            accent_mark()
        } else if hovered {
            faded(muted(), 0.6)
        } else {
            border_color()
        },
        width: if focused { 1.5 } else { 1.0 },
        radius: RADIUS_CONTROL.into(),
    }
}

/// Selected text keeps its own colour, so the highlight stays translucent.
fn text_selection() -> Color {
    faded(
        Color {
            a: 1.0,
            ..accent_color()
        },
        0.30,
    )
}

pub fn input_style(_: &iced::Theme, status: text_input::Status) -> text_input::Style {
    text_input::Style {
        background: card_bg().into(),
        border: field_border(
            matches!(status, text_input::Status::Focused { .. }),
            status == text_input::Status::Hovered,
        ),
        icon: muted(),
        placeholder: subtle(),
        value: text_color(),
        selection: text_selection(),
    }
}

pub fn editor_style(_: &iced::Theme, status: text_editor::Status) -> text_editor::Style {
    text_editor::Style {
        background: card_bg().into(),
        border: field_border(
            matches!(status, text_editor::Status::Focused { .. }),
            status == text_editor::Status::Hovered,
        ),
        placeholder: subtle(),
        value: text_color(),
        selection: text_selection(),
    }
}

/// `active` marks a filter that is narrowing the list.
pub fn pick_style(active: bool, status: pick_list::Status) -> pick_list::Style {
    let opened = matches!(status, pick_list::Status::Opened { .. });
    pick_list::Style {
        text_color: text_color(),
        placeholder_color: muted(),
        handle_color: muted(),
        background: if active { selected_bg() } else { card_bg() }.into(),
        border: field_border(opened || active, status == pick_list::Status::Hovered),
    }
}

pub fn pick_menu_style(_: &iced::Theme) -> overlay::menu::Style {
    let surface = floating_style(RADIUS_CONTROL);
    overlay::menu::Style {
        background: card_bg().into(),
        border: Border {
            color: border_color(),
            width: 1.0,
            radius: RADIUS_CONTROL.into(),
        },
        text_color: text_color(),
        selected_text_color: text_color(),
        selected_background: selected_bg().into(),
        shadow: surface.shadow,
    }
}

pub fn scroll_style(theme: &iced::Theme, status: scrollable::Status) -> scrollable::Style {
    let alpha = match status {
        scrollable::Status::Active { .. } => 0.35,
        scrollable::Status::Hovered { .. } => 0.60,
        scrollable::Status::Dragged { .. } => 0.85,
    };
    let mut style = scrollable::default(theme, status);
    for rail in [&mut style.vertical_rail, &mut style.horizontal_rail] {
        rail.background = None;
        rail.border = Border::default();
        rail.scroller.background = faded(subtle(), alpha).into();
        rail.scroller.border = border::rounded(3.0);
    }
    style.gap = None;
    style
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::look::parse_look_json;

    fn with_look(look: Look, check: impl FnOnce()) {
        let previous = current();
        install(look);
        check();
        install(previous);
    }

    const TRANSLUCENT: &str = r##"{
      "theme": "dark",
      "accent": "#29F7FF",
      "font": "Segoe UI Variable Text",
      "material": "mica",
      "colors": {
        "window": "#20202066",
        "sidebar": "#00000000",
        "content": "#14141473",
        "card": "#2C2C2C",
        "text": "#FFFFFFF0",
        "accent": "#29F7FF"
      }
    }"##;

    #[test]
    fn host_translucency_reaches_the_window_and_solid_looks_stay_opaque() {
        with_look(parse_look_json(TRANSLUCENT), || {
            assert!(window_bg().a < 1.0);
            assert_eq!(sidebar_bg().a, 0.0);
            assert!(content_bg().a < 1.0);
            assert_eq!(card_bg().a, 1.0, "cards and menus stay readable");
        });
        let solid = TRANSLUCENT.replace("mica", "solid");
        with_look(parse_look_json(&solid), || {
            for surface in [window_bg(), sidebar_bg(), content_bg(), card_bg()] {
                assert_eq!(surface.a, 1.0);
            }
        });
    }

    #[test]
    fn accent_ink_is_readable_for_any_host_accent() {
        for (theme, accent) in [
            ("light", "#29F7FF"),
            ("light", "#FFE066"),
            ("dark", "#0B2E6B"),
            ("black", "#1A1A2E"),
        ] {
            let look = parse_look_json(&format!(
                r##"{{ "theme": "{theme}", "accent": "{accent}" }}"##
            ));
            let surfaces = [look.solid_content(), look.solid_card()];
            with_look(look, || {
                for surface in surfaces {
                    let ratio = accent_ink().relative_contrast(surface);
                    assert!(ratio >= TEXT_CONTRAST, "{theme} {accent} {ratio}");
                }
            });
        }
    }

    #[test]
    fn marks_are_visible_in_every_theme() {
        for theme in [LookTheme::Light, LookTheme::Dark, LookTheme::Black] {
            with_look(Look::standalone(theme, Language::En), || {
                for color in AccentColor::ALL {
                    let ratio = accent_swatch(color).relative_contrast(card_bg());
                    assert!(ratio >= MARK_CONTRAST, "{theme:?} {color:?} {ratio}");
                }
                for priority in Priority::ALL {
                    let ratio = priority_color(priority).relative_contrast(card_bg());
                    assert!(ratio >= MARK_CONTRAST, "{theme:?} {priority:?} {ratio}");
                }
            });
        }
    }

    #[test]
    fn fonts_follow_the_look_and_reuse_names() {
        let look = parse_look_json(r#"{ "font": "Obriva Test Sans" }"#);
        let first = font_of(&look);
        let again = font_of(&look.clone());
        assert_eq!(first, again);
        let (iced::font::Family::Name(a), iced::font::Family::Name(b)) =
            (first.family, again.family)
        else {
            panic!("expected named fonts");
        };
        assert!(std::ptr::eq(a, b), "the name must be leaked only once");

        with_look(look, || {
            assert_eq!(font(), first);
            assert_eq!(font_strong().family, first.family);
            assert_eq!(font_strong().weight, Weight::Semibold);
        });
    }
}
