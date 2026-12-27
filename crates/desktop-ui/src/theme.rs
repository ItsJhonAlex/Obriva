use std::cell::RefCell;

use iced::widget::{button, container};
use iced::{Background, Border, Color, Element};

use crate::look::{Look, Palette};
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
