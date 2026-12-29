use iced::Element;
use iced::widget::{column, row};
use taskflow_core::{DueFilter, Priority};
use taskflow_ui::layout::Viewport;

use super::components::{Choice, field, pick, quiet};
use super::panels::TaskPanel;
use crate::message::Message;
use crate::theme::*;

/// Below this width the search field gets its own row.
const SINGLE_ROW_WIDTH: f32 = 640.0;

pub(super) fn search_filter_bar<'a>(tareas: TaskPanel<'a>) -> Element<'a, Message> {
    filter_bar(
        tareas.filter,
        tareas.search_input_id,
        tareas.available_tags(),
        tareas.viewport,
    )
}

/// Search plus one drop-down per filter. A filter that is narrowing the list
/// keeps the accent outline.
pub(super) fn filter_bar<'a>(
    filter: &'a taskflow_core::TaskFilter,
    search_input_id: &'static str,
    tags: Vec<String>,
    viewport: Viewport,
) -> Element<'a, Message> {
    let s = strings();
    let search = field(s.search_placeholder(), &filter.query)
        .id(search_input_id)
        .on_input(Message::SearchQueryChanged);

    let mut filters = row![
        priority_filter(filter.priority),
        pick(
            [
                DueFilter::All,
                DueFilter::Overdue,
                DueFilter::Today,
                DueFilter::Upcoming,
                DueFilter::HasDueDate,
            ]
            .map(|due| Choice::new(due, s.due_filter(due)))
            .to_vec(),
            Some(filter.due),
            "",
            filter.due != DueFilter::All,
            Message::SetFilterDue,
        ),
    ]
    .spacing(6)
    .align_y(iced::Center);
    if !tags.is_empty() || filter.tag.is_some() {
        filters = filters.push(tag_filter(filter.tag.as_deref(), tags));
    }
    if filter.is_active() {
        filters = filters.push(quiet(
            s.clear_filters(),
            accent_ink(),
            Message::ClearTaskFilters,
        ));
    }

    if viewport.fits(SINGLE_ROW_WIDTH) {
        row![search, filters]
            .spacing(6)
            .align_y(iced::Center)
            .into()
    } else {
        column![search, filters.wrap().vertical_spacing(6)]
            .spacing(6)
            .into()
    }
}

fn priority_filter<'a>(current: Option<Priority>) -> Element<'a, Message> {
    let s = strings();
    let mut options = vec![Choice::new(None, s.any_priority())];
    options.extend(
        Priority::ALL
            .into_iter()
            .rev()
            .filter(|priority| *priority != Priority::None)
            .map(|priority| Choice::new(Some(priority), s.priority(priority))),
    );
    pick(
        options,
        Some(current),
        "",
        current.is_some(),
        Message::SetFilterPriority,
    )
}

fn tag_filter<'a>(current: Option<&str>, mut tags: Vec<String>) -> Element<'a, Message> {
    // Filters are shared between views, so the active tag may not exist here.
    // List it anyway: otherwise nothing would explain the empty view.
    let selected = current.map(|current| {
        tags.iter()
            .find(|tag| tag.to_lowercase() == current.to_lowercase())
            .cloned()
            .unwrap_or_else(|| {
                tags.push(current.to_owned());
                current.to_owned()
            })
    });
    let mut options = vec![Choice::new(None, strings().any_tag())];
    options.extend(tags.into_iter().map(|tag| {
        let name = format!("#{tag}");
        Choice::new(Some(tag), name)
    }));
    let active = selected.is_some();
    pick(options, Some(selected), "", active, Message::SetFilterTag)
}
