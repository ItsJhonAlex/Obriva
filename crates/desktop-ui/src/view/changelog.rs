//! Dialog with the notes of one or more releases.

use iced::widget::text::Span;
use iced::widget::{button, column, container, rich_text, row, space, span};
use iced::{Color, Element, Fill, Font, Padding};
use taskflow_ui::changelog::{Group, Note, Release, Shown};

use super::components::{
    Icon, accent_action, caption, dot, error_text, hairline, icon, label, logo, outline,
    outline_action, primary, scroll, section_title, strong,
};
use super::dialogs::DialogFrame;
use crate::app::CHANGELOG_LIST_ID;
use crate::links::{ProjectLink, repository_label};
use crate::message::Message;
use crate::theme::*;

const WIDTH: f32 = 560.0;
const LIST_HEIGHT: f32 = 360.0;
/// Room taken by the support section, with some to spare.
const SUPPORT_HEIGHT: f32 = 200.0;
/// With less than this left for the notes, the support section scrolls with
/// them.
const MIN_LIST_HEIGHT: f32 = 160.0;

#[derive(Debug, Clone, Copy)]
pub struct ChangelogPanel {
    pub shown: Shown,
    pub link_failed: bool,
    /// Whether to offer keeping the notes from opening after later updates.
    pub can_silence: bool,
}

pub(super) fn changelog_dialog<'a>(
    frame: DialogFrame<'a>,
    panel: ChangelogPanel,
) -> Element<'a, Message> {
    let ChangelogPanel {
        shown,
        link_failed,
        can_silence,
    } = panel;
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

    let support = support_view(link_failed);
    let left = frame.body_max_height() - scaled(SUPPORT_HEIGHT);
    let (height, pinned) = if left >= scaled(MIN_LIST_HEIGHT) {
        (scaled(LIST_HEIGHT).min(left), Some(support))
    } else {
        list = list.push(support);
        (frame.body_max_height(), None)
    };
    frame.present(
        WIDTH,
        Message::CloseChangelog,
        column![
            header,
            container(scroll(list).id(CHANGELOG_LIST_ID)).max_height(height),
        ]
        .push(pinned)
        .push(
            row![space().width(Fill)]
                .push(
                    can_silence.then(|| outline(s.changelog_silence(), Message::SilenceChangelog)),
                )
                .push(primary(s.changelog_close(), Message::CloseChangelog))
                .spacing(8)
                .align_y(iced::Center),
        )
        .spacing(16),
    )
}

/// Where the project lives and how to help it.
pub(super) fn support_view<'a>(link_failed: bool) -> Element<'a, Message> {
    let s = strings();
    let repository = button(
        row![
            label(repository_label(), META, accent_ink()),
            icon(Icon::External, MICRO).color(accent_ink()),
        ]
        .spacing(6)
        .align_y(iced::Center),
    )
    .padding(0)
    .on_press(Message::OpenProjectLink(ProjectLink::Repository))
    .style(|_, _| ghost_button(Color::TRANSPARENT, 0.0, button::Status::Active));
    let heading = row![
        logo(44.0),
        column![
            strong(s.support_title(), BODY + 1.0, text_color()),
            repository
        ]
        .spacing(3)
        .width(Fill),
    ]
    .spacing(12)
    .align_y(iced::Center);
    let open = |glyph, text, link| outline_action(glyph, text, Message::OpenProjectLink(link));
    let actions = row![
        accent_action(
            Icon::Star,
            s.support_star(),
            Message::OpenProjectLink(ProjectLink::Repository)
        ),
        open(Icon::Feedback, s.support_feedback(), ProjectLink::NewIssue),
        open(Icon::Code, s.support_contribute(), ProjectLink::Contribute),
    ]
    .spacing(8)
    .wrap()
    .vertical_spacing(8);

    container(
        column![
            heading,
            label(s.support_detail(), CONTROL, muted()),
            actions
        ]
        .push(link_failed.then(|| error_text(s.support_link_failed())))
        .spacing(12),
    )
    .width(Fill)
    .padding(16)
    .style(|_| accent_card_style())
    .into()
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
