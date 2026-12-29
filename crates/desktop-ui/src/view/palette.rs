//! Command palette: one field and the rows that match it.

use iced::widget::text::Wrapping;
use iced::widget::{button, column, container, row};
use iced::{Color, Element, Fill};

use super::components::{caption, field, label, scroll};
use super::dialogs::DialogFrame;
use crate::app::{PALETTE_INPUT_ID, PALETTE_LIST_ID};
use crate::message::Message;
use crate::theme::*;
use crate::update::PaletteRow;

const LIST_HEIGHT: f32 = 340.0;
/// The end of a row never takes more than this from its title.
const DETAIL_WIDTH: f32 = 250.0;

pub struct PalettePanel<'a> {
    pub placeholder: String,
    pub query: &'a str,
    pub rows: Vec<PaletteRow>,
    pub selected: Option<usize>,
}

pub(super) fn palette_dialog<'a>(
    frame: DialogFrame<'a>,
    panel: PalettePanel<'a>,
) -> Element<'a, Message> {
    let input = field(&panel.placeholder, panel.query)
        .id(PALETTE_INPUT_ID)
        .size(scaled(BODY))
        .on_input(Message::PaletteQueryChanged)
        .on_submit(Message::PaletteRun(None));

    let list: Element<'a, Message> = if panel.rows.is_empty() {
        container(caption(strings().palette_no_results()))
            .padding([8, 10])
            .into()
    } else {
        let selected = panel.selected;
        let rows = panel
            .rows
            .into_iter()
            .enumerate()
            .map(|(index, row)| palette_row(index, row, selected == Some(index)));
        column(rows).spacing(2).width(Fill).into()
    };

    // A fixed height keeps the field in place while the rows change.
    let height = scaled(LIST_HEIGHT).min(frame.body_max_height());
    frame.present(
        560.0,
        Message::CloseOverlays,
        column![input, scroll(list).id(PALETTE_LIST_ID).height(height)].spacing(12),
    )
}

fn palette_row<'a>(index: usize, item: PaletteRow, selected: bool) -> Element<'a, Message> {
    let ink = if item.faded { muted() } else { text_color() };
    let title = label(item.title, CONTROL, ink).wrapping(Wrapping::None);
    let detail = label(item.detail, META, muted()).wrapping(Wrapping::None);
    let resting = if selected {
        selected_bg()
    } else {
        Color::TRANSPARENT
    };
    button(
        row![
            container(title).width(Fill).clip(true),
            container(detail).max_width(scaled(DETAIL_WIDTH)).clip(true),
        ]
        .spacing(12)
        .align_y(iced::Center),
    )
    .width(Fill)
    .padding([7, 10])
    .on_press(Message::PaletteRun(Some(index)))
    .style(move |_, status| ghost_button(resting, RADIUS_CONTROL, status))
    .into()
}
