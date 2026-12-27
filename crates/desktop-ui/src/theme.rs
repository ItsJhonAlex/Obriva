use iced::widget::{button, container};
use iced::{Background, Border, Color, Element};

use crate::message::Message;

pub const SELECTED_BG: Color = Color::from_rgb(0.22, 0.32, 0.48);
pub const DANGER: Color = Color::from_rgb(0.93, 0.45, 0.45);
pub const SIDEBAR_BG: Color = Color::from_rgb(0.12, 0.13, 0.16);
pub const CONTENT_BG: Color = Color::from_rgb(0.16, 0.17, 0.20);
pub const DIVIDER_BG: Color = Color::from_rgb(0.28, 0.30, 0.36);
pub const DIVIDER_ACTIVE: Color = Color::from_rgb(0.45, 0.62, 0.95);
pub const MENU_BG: Color = Color::from_rgb(0.14, 0.15, 0.18);
pub const MENU_HOVER: Color = Color::from_rgb(0.22, 0.24, 0.30);
pub const MENU_BORDER: Color = Color::from_rgb(0.32, 0.34, 0.40);
pub const TEXT: Color = Color::from_rgb(0.92, 0.93, 0.95);
pub const MUTED: Color = Color::from_rgb(0.68, 0.70, 0.76);

pub fn menu_surface<'a>(
    content: impl Into<Element<'a, Message>>,
    width: f32,
) -> Element<'a, Message> {
    iced::widget::opaque(
        container(content)
            .width(iced::Length::Fixed(width))
            .padding(6)
            .style(|_| container::Style {
                background: Some(MENU_BG.into()),
                text_color: Some(TEXT),
                border: Border {
                    color: MENU_BORDER,
                    width: 1.0,
                    radius: 8.0.into(),
                },
                ..container::Style::default()
            }),
    )
}

pub fn menu_button_style(background: Color, status: button::Status) -> button::Style {
    let background = match status {
        button::Status::Hovered | button::Status::Pressed => MENU_HOVER,
        _ => background,
    };

    button::Style {
        background: Some(Background::Color(background)),
        text_color: TEXT,
        border: Border {
            color: Color::TRANSPARENT,
            width: 0.0,
            radius: 6.0.into(),
        },
        shadow: iced::Shadow::default(),
        snap: true,
    }
}
