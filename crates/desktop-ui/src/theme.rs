use std::cell::RefCell;

use iced::widget::{button, container};
use iced::{Background, Border, Color, Element};

use taskflow_core::{AccentColor, DueStatus, Priority};

use crate::look::{Look, LookTheme, Palette};
use crate::message::Message;

thread_local! {
    static LOOK: RefCell<Look> = RefCell::new(Look::defaults());
}

pub fn install(look: Look) {
    LOOK.with(|current| *current.borrow_mut() = look);
}

pub fn current() -> Look {
    LOOK.with(|current| current.borrow().clone())
}

pub fn palette() -> Palette {
    current().colors
}

pub fn scaled(size: f32) -> f32 {
    current().scaled(size)
}

pub fn text_color() -> Color {
    palette().text
}

pub fn muted() -> Color {
    palette().text_secondary
}

pub fn danger() -> Color {
    palette().danger
}

pub fn sidebar_bg() -> Color {
    opaque_enough(palette().sidebar, palette().window)
}

pub fn content_bg() -> Color {
    opaque_enough(palette().content, palette().window)
}

pub fn divider_bg() -> Color {
    palette().divider
}

pub fn divider_active() -> Color {
    palette().accent
}

pub fn menu_bg() -> Color {
    palette().card
}

pub fn menu_hover() -> Color {
    blend_over(palette().card, palette().hover)
}

pub fn menu_border() -> Color {
    palette().border
}

pub fn selected_bg() -> Color {
    blend_over(palette().card, palette().selection)
}

fn opaque_enough(color: Color, fallback: Color) -> Color {
    if color.a < 0.08 {
        Color { a: 1.0, ..fallback }
    } else {
        color
    }
}

fn blend_over(base: Color, overlay: Color) -> Color {
    let alpha = overlay.a;
    Color {
        r: overlay.r * alpha + base.r * (1.0 - alpha),
        g: overlay.g * alpha + base.g * (1.0 - alpha),
        b: overlay.b * alpha + base.b * (1.0 - alpha),
        a: 1.0,
    }
}

pub fn menu_surface<'a>(
    content: impl Into<Element<'a, Message>>,
    width: f32,
) -> Element<'a, Message> {
    iced::widget::opaque(
        container(content)
            .width(iced::Length::Fixed(width))
            .padding(6)
            .style(|_| container::Style {
                background: Some(menu_bg().into()),
                text_color: Some(text_color()),
                border: Border {
                    color: menu_border(),
                    width: 1.0,
                    radius: 8.0.into(),
                },
                ..container::Style::default()
            }),
    )
}

pub fn menu_button_style(background: Color, status: button::Status) -> button::Style {
    let background = match status {
        button::Status::Hovered | button::Status::Pressed => menu_hover(),
        _ => background,
    };

    button::Style {
        background: Some(Background::Color(background)),
        text_color: text_color(),
        border: Border {
            color: Color::TRANSPARENT,
            width: 0.0,
            radius: 6.0.into(),
        },
        shadow: iced::Shadow::default(),
        snap: true,
    }
}

pub fn strings() -> crate::i18n::Strings {
    crate::i18n::Strings::new(current().language)
}
pub fn accent_color() -> Color {
    palette().accent
}

pub fn accent_text() -> Color {
    palette().accent_text
}

pub fn priority_color(priority: Priority) -> Color {
    let light = current().theme == LookTheme::Light;
    match priority {
        Priority::None => muted(),
        Priority::Low => {
            if light {
                Color::from_rgb8(0x2B, 0x6C, 0xB0)
            } else {
                Color::from_rgb8(0x63, 0xB3, 0xED)
            }
        }
        Priority::Medium => {
            if light {
                Color::from_rgb8(0xB7, 0x79, 0x1F)
            } else {
                Color::from_rgb8(0xF6, 0xAD, 0x55)
            }
        }
        Priority::High => {
            if light {
                Color::from_rgb8(0xC0, 0x56, 0x21)
            } else {
                Color::from_rgb8(0xFB, 0x92, 0x3C)
            }
        }
        Priority::Urgent => danger(),
    }
}

pub fn due_color(status: DueStatus) -> Color {
    match status {
        DueStatus::Overdue => danger(),
        DueStatus::Today => accent_color(),
        DueStatus::Upcoming | DueStatus::None => muted(),
    }
}

pub fn tinted_bg(tint: Color) -> Color {
    let alpha = if current().theme == LookTheme::Light {
        0.13
    } else {
        0.20
    };
    blend_over(menu_bg(), Color { a: alpha, ..tint })
}

pub fn primary_button_style(status: button::Status) -> button::Style {
    let accent = accent_color();
    let bg = match status {
        button::Status::Hovered | button::Status::Pressed => {
            blend_over(accent, Color { r: 1.0, g: 1.0, b: 1.0, a: 0.12 })
        }
        _ => accent,
    };
    button::Style {
        background: Some(Background::Color(bg)),
        text_color: accent_text(),
        border: Border {
            color: Color::TRANSPARENT,
            width: 0.0,
            radius: 6.0.into(),
        },
        shadow: iced::Shadow::default(),
        snap: true,
    }
}

pub fn pill_button_style(selected: bool, tint: Option<Color>, status: button::Status) -> button::Style {
    let base = if selected {
        tint.map(tinted_bg).unwrap_or_else(selected_bg)
    } else {
        Color::TRANSPARENT
    };
    let background = match status {
        button::Status::Hovered | button::Status::Pressed => menu_hover(),
        _ => base,
    };
    let border_color = if selected {
        tint.unwrap_or_else(accent_color)
    } else {
        menu_border()
    };
    button::Style {
        background: Some(Background::Color(background)),
        text_color: if selected {
            tint.unwrap_or_else(text_color)
        } else {
            muted()
        },
        border: Border {
            color: border_color,
            width: 1.0,
            radius: 12.0.into(),
        },
        shadow: iced::Shadow::default(),
        snap: true,
    }
}

pub fn accent_swatch(color: AccentColor) -> Color {
    match color {
        AccentColor::Default => accent_color(),
        AccentColor::Blue => Color::from_rgb8(0x3B, 0x82, 0xF6),
        AccentColor::Indigo => Color::from_rgb8(0x63, 0x66, 0xF1),
        AccentColor::Purple => Color::from_rgb8(0x93, 0x33, 0xEA),
        AccentColor::Pink => Color::from_rgb8(0xEC, 0x48, 0x99),
        AccentColor::Red => Color::from_rgb8(0xEF, 0x44, 0x44),
        AccentColor::Orange => Color::from_rgb8(0xF9, 0x73, 0x16),
        AccentColor::Amber => Color::from_rgb8(0xD9, 0x77, 0x06),
        AccentColor::Green => Color::from_rgb8(0x16, 0xA3, 0x4A),
        AccentColor::Teal => Color::from_rgb8(0x0D, 0x94, 0x88),
    }
}

pub fn color_dot<'a>(color: Color, size: f32) -> Element<'a, Message> {
    container(iced::widget::space())
        .width(iced::Length::Fixed(size))
        .height(iced::Length::Fixed(size))
        .style(move |_| container::Style {
            background: Some(Background::Color(color)),
            border: Border {
                color: Color::TRANSPARENT,
                width: 0.0,
                radius: (size / 2.0).into(),
            },
            ..container::Style::default()
        })
        .into()
}
