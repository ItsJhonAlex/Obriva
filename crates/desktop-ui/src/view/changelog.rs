//! Dialog with the notes of one or more releases.

use iced::widget::text::Span;
use iced::widget::{column, container, rich_text, row, space, span};
use iced::{Element, Fill, Font, Padding};
use taskflow_ui::changelog::{Group, Note, Release, Shown};

use super::components::{caption, dot, hairline, primary, scroll, section_title, strong};
use super::dialogs::DialogFrame;
use crate::app::CHANGELOG_LIST_ID;
use crate::message::Message;
use crate::theme::*;

const WIDTH: f32 = 560.0;
const LIST_HEIGHT: f32 = 440.0;

pub(super) fn changelog_dialog<'a>(frame: DialogFrame<'a>, shown: Shown) -> Element<'a, Message> {
    let s = strings();
    let releases: Vec<&'static Release> = shown.releases(s.changelog()).collect();

    let mut header = row![section_title(s.changelog_title()).width(Fill)]
        .spacing(12)
        .align_y(iced::Center);
    // With a single release its version goes next to the title.
    let several = releases.len() > 1;
    if let [only] = releases.as_slice() {
        header = header.push(caption(format!(
            "{} {}",
            s.settings_version(),
            only.version
        )));
    }

    let mut list = column![].spacing(20).width(Fill);
    for (index, release) in releases.into_iter().enumerate() {
        if index > 0 {
            list = list.push(hairline(false));
        }
        let mut body = column![].spacing(16).width(Fill);
        if several {
            body = body.push(strong(
                format!("{} {}", s.settings_version(), release.version),
                BODY + 2.0,
                text_color(),
            ));
        }
        for group in &release.groups {
            body = body.push(group_view(group));
        }
        list = list.push(body);
    }

    let height = scaled(LIST_HEIGHT).min(frame.body_max_height());
    frame.present(
        WIDTH,
        Message::CloseChangelog,
        column![
            header,
            container(scroll(list).id(CHANGELOG_LIST_ID)).max_height(height),
            row![
                space().width(Fill),
                primary(s.changelog_close(), Message::CloseChangelog)
            ],
        ]
        .spacing(16),
    )
}

fn group_view<'a>(group: &'static Group) -> Element<'a, Message> {
    let mut content = column![].spacing(10).width(Fill);
    if !group.title.is_empty() {
        content = content.push(strong(group.title.as_str(), CONTROL, accent_ink()));
    }
    for note in &group.notes {
        content = content.push(note_view(note));
    }
    content.into()
}

fn note_view<'a>(note: &'static Note) -> Element<'a, Message> {
    let mut spans: Vec<Span<'a, (), Font>> = Vec::with_capacity(3);
    if let Some(lead) = &note.lead {
        spans.push(span(lead.as_str()).font(font_strong()).color(text_color()));
        spans.push(span(" "));
    }
    spans.push(span(note.text.as_str()).color(muted()));

    let size = scaled(6.0);
    // Centred on the first line.
    let offset = ((scaled(BODY) * 1.3 - size) / 2.0).max(0.0);
    row![
        container(dot(accent_mark(), size)).padding(Padding::ZERO.top(offset)),
        rich_text(spans).font(font()).size(scaled(BODY)).width(Fill),
    ]
    .spacing(10)
    .into()
}
