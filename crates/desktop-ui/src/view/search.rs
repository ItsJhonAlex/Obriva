use iced::widget::{button, column, container, row, text, text_input};
use iced::{Border, Color, Element, Fill, Length};
use taskflow_core::{AccentColor, DueFilter, DueStatus, Priority, Tarea};

use super::panels::TaskPanel;
use crate::message::Message;
use crate::theme::*;

pub(super) fn search_filter_bar<'a>(tareas: TaskPanel<'a>) -> Element<'a, Message> {
    filter_bar(
        tareas.filter,
        tareas.search_input_id,
        tareas.available_tags(),
    )
}

pub(super) fn filter_bar<'a>(
    filter: &'a taskflow_core::TaskFilter,
    search_input_id: &'static str,
    tags: Vec<String>,
) -> Element<'a, Message> {
    let active = filter.is_active();

    let mut search_row = row![
        text_input(strings().search_placeholder(), &filter.query)
            .id(search_input_id)
            .on_input(Message::SearchQueryChanged)
            .padding([6, 10])
            .size(scaled(13.0))
            .width(Fill),
    ]
    .spacing(8)
    .align_y(iced::Center)
    .width(Fill);

    if active {
        search_row = search_row.push(
            button(
                text(strings().clear_filters())
                    .size(scaled(12.0))
                    .color(text_color()),
            )
            .padding([6, 10])
            .on_press(Message::ClearTaskFilters)
            .style(|_, status| menu_button_style(menu_bg(), status)),
        );
    }

    // Priority filter pills
    let mut priority_pills: Vec<Element<'a, Message>> = Vec::new();
    let priorities = [
        None,
        Some(Priority::Urgent),
        Some(Priority::High),
        Some(Priority::Medium),
        Some(Priority::Low),
    ];
    for option in priorities {
        let selected = filter.priority == option;
        let label = match option {
            None => strings().all(),
            Some(p) => strings().priority(p),
        };
        let tint = option.map(priority_color);
        priority_pills.push(
            button(text(label).size(scaled(11.5)))
                .padding([3, 8])
                .on_press(Message::SetFilterPriority(option))
                .style(move |_, status| pill_button_style(selected, tint, status))
                .into(),
        );
    }

    // Due date filter pills
    let mut due_pills: Vec<Element<'a, Message>> = Vec::new();
    let due_options = [
        DueFilter::All,
        DueFilter::Overdue,
        DueFilter::Today,
        DueFilter::Upcoming,
        DueFilter::HasDueDate,
    ];
    for option in due_options {
        let selected = filter.due == option;
        let tint = match option {
            DueFilter::Overdue => Some(danger()),
            DueFilter::Today => Some(accent_color()),
            _ => None,
        };
        due_pills.push(
            button(text(strings().due_filter(option)).size(scaled(11.5)))
                .padding([3, 8])
                .on_press(Message::SetFilterDue(option))
                .style(move |_, status| pill_button_style(selected, tint, status))
                .into(),
        );
    }

    let mut bar = column![
        search_row,
        row(priority_pills).spacing(5).wrap(),
        row(due_pills).spacing(5).wrap(),
    ]
    .spacing(6)
    .width(Fill);

    if !tags.is_empty() {
        let mut tag_pills: Vec<Element<'a, Message>> = Vec::new();
        for tag in tags {
            let selected = filter
                .tag
                .as_deref()
                .is_some_and(|current| current.to_lowercase() == tag.to_lowercase());
            let next_tag = if selected { None } else { Some(tag.clone()) };
            tag_pills.push(
                button(text(format!("#{tag}")).size(scaled(11.5)))
                    .padding([3, 8])
                    .on_press(Message::SetFilterTag(next_tag))
                    .style(move |_, status| {
                        pill_button_style(selected, Some(accent_color()), status)
                    })
                    .into(),
            );
        }
        bar = bar.push(row(tag_pills).spacing(5).wrap());
    }

    bar.into()
}

pub(super) fn task_badges<'a>(tarea: &'a Tarea, today: &'a str) -> Option<Element<'a, Message>> {
    let mut badges: Vec<Element<'a, Message>> = Vec::new();

    if tarea.priority() != Priority::None {
        let color = priority_color(tarea.priority());
        badges.push(badge_chip(
            strings().priority(tarea.priority()).to_owned(),
            color,
            Some(tinted_bg(color)),
        ));
    }

    if let Some(due) = tarea.due_date() {
        let status = tarea.due_status(today);
        let color = due_color(status);
        let bg = match status {
            DueStatus::Overdue | DueStatus::Today => Some(tinted_bg(color)),
            _ => None,
        };
        let label = match status {
            DueStatus::Overdue => format!("{} · {due}", strings().due_status_short(status)),
            DueStatus::Today => strings().due_status_short(status).to_owned(),
            _ => due.to_owned(),
        };
        badges.push(badge_chip(label, color, bg));
    }

    if tarea.recurrence().is_recurring() {
        let color = accent_color();
        badges.push(badge_chip(
            format!("↻ {}", strings().recurrence(tarea.recurrence())),
            color,
            Some(tinted_bg(color)),
        ));
    }

    for tag in tarea.tags() {
        badges.push(badge_chip(format!("#{tag}"), muted(), None));
    }

    if let Some((done, total)) = tarea.subtask_progress() {
        let complete = done == total;
        let color = if complete {
            accent_swatch(AccentColor::Green)
        } else {
            accent_color()
        };
        badges.push(badge_chip(
            format!("✓ {done}/{total}"),
            color,
            Some(tinted_bg(color)),
        ));
    }

    if !tarea.notes().is_empty() {
        badges.push(badge_chip(
            format!("≡ {}", strings().has_notes_badge()),
            muted(),
            None,
        ));
    }

    if badges.is_empty() {
        None
    } else {
        Some(row(badges).spacing(5).wrap().into())
    }
}

fn badge_chip<'a>(label: String, fg: Color, bg: Option<Color>) -> Element<'a, Message> {
    let border_color = bg.map(|_| fg).unwrap_or_else(menu_border);
    let background = bg.unwrap_or_else(menu_bg);
    container(text(label).size(scaled(11.0)).color(fg))
        .padding([2, 6])
        .style(move |_| container::Style {
            background: Some(background.into()),
            border: Border {
                color: border_color,
                width: 1.0,
                radius: 10.0.into(),
            },
            ..container::Style::default()
        })
        .into()
}

/// Slim horizontal progress bar for subtask completion.
pub(super) fn progress_bar<'a>(
    done: usize,
    total: usize,
    height: f32,
) -> Element<'a, Message> {
    let total = total.max(1);
    let done = done.min(total);
    let complete = done == total;
    let fill_color = if complete {
        accent_swatch(AccentColor::Green)
    } else {
        accent_color()
    };
    let track_color = menu_border();
    let radius = height / 2.0;

    let mut bar = row([]).width(Fill).height(Length::Fixed(height));
    if done > 0 {
        let done_portion = done.min(u16::MAX as usize) as u16;
        bar = bar.push(
            container(iced::widget::space())
                .width(Length::FillPortion(done_portion))
                .height(Fill)
                .style(move |_| container::Style {
                    background: Some(fill_color.into()),
                    border: Border {
                        color: Color::TRANSPARENT,
                        width: 0.0,
                        radius: radius.into(),
                    },
                    ..container::Style::default()
                }),
        );
    }
    let remaining = total.saturating_sub(done);
    if remaining > 0 {
        let rem_portion = remaining.min(u16::MAX as usize) as u16;
        bar = bar.push(
            container(iced::widget::space())
                .width(Length::FillPortion(rem_portion))
                .height(Fill),
        );
    }

    container(bar)
        .width(Fill)
        .height(Length::Fixed(height))
        .style(move |_| container::Style {
            background: Some(track_color.into()),
            border: Border {
                color: Color::TRANSPARENT,
                width: 0.0,
                radius: radius.into(),
            },
            ..container::Style::default()
        })
        .into()
}
