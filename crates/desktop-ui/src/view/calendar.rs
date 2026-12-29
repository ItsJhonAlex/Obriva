use iced::widget::text::Wrapping;
use iced::widget::{button, column, container, rich_text, row, space, span};
use iced::{Color, Element, Fill, Font, Length, border};
use taskflow_core::{
    CalendarCell, CalendarCita, CalendarTask, ProyectoId, Tarea, Workspace, collect_tags,
};
use taskflow_ui::calendar::CalendarState;
use taskflow_ui::layout::{CalendarLayout, DAY_PANEL_WIDTH, Viewport};
use taskflow_ui::ring::RING_STROKE;

use super::agenda::{
    QuickAdd, cita_row, cita_tint, completed_toggle, keeps_visible, project_meta, quick_add_form,
    quick_add_projects,
};
use super::components::{
    Due, Meta, TaskRow, bar, caption, dot, edit_action, hairline, icon_button, label, outline,
    page_title, scroll, section_title, strong, task_meta, task_row,
};
use crate::message::Message;
use crate::motion::Motion;
use crate::theme::*;

/// Height of a day in the compact month.
const COMPACT_CELL_HEIGHT: f32 = 56.0;
/// Items a compact day shows as dots before summing up the rest.
const COMPACT_DOTS: usize = 4;
/// Below this width the header buttons move under the month name.
const HEADER_ROW_WIDTH: f32 = 520.0;
/// Below this width the quick-add controls move under the field.
const QUICK_ADD_ROW_WIDTH: f32 = 560.0;

#[derive(Clone, Copy)]
pub struct CalendarPanel<'a> {
    pub workspace: &'a Workspace,
    pub motion: &'a Motion,
    pub viewport: Viewport,
    pub state: &'a CalendarState,
    pub filter: &'a taskflow_core::TaskFilter,
    pub search_input_id: &'static str,
    pub quick_input_id: &'static str,
    pub today: &'a str,
    pub active_project: Option<ProyectoId>,
}

impl CalendarPanel<'_> {
    /// Completed tasks stay until their ring closes, even when hidden.
    fn keeps(&self, tarea: &Tarea) -> bool {
        keeps_visible(
            self.workspace,
            self.motion,
            tarea,
            self.state.show_completed(),
        ) && self.filter.matches(tarea, self.today)
    }
}

pub(super) fn calendar_view<'a>(panel: CalendarPanel<'a>) -> Element<'a, Message> {
    let cells = panel.state.visible_month().grid_cells();
    let layout = panel.viewport.calendar(cells.len() / 7);
    let month = month_grid(&cells, layout, panel);

    let body: Element<'a, Message> = match layout {
        CalendarLayout::Side { .. } => row![
            month,
            hairline(true),
            container(scroll(day_panel(panel, false)).height(Fill))
                .width(Length::Fixed(scaled(DAY_PANEL_WIDTH))),
        ]
        .spacing(20)
        .height(Fill)
        .into(),
        CalendarLayout::Stacked => {
            let single_row = panel.viewport.fits(QUICK_ADD_ROW_WIDTH);
            scroll(column![month, day_panel(panel, single_row)].spacing(20))
                .height(Fill)
                .into()
        }
    };

    let tags = {
        let items = panel.workspace.calendar_tasks();
        let tareas: Vec<&Tarea> = items.iter().map(|item| item.tarea).collect();
        collect_tags(&tareas)
    };
    column![
        calendar_header(panel),
        super::search::filter_bar(panel.filter, panel.search_input_id, tags, panel.viewport),
        body,
    ]
    .spacing(16)
    .width(Fill)
    .height(Fill)
    .into()
}

fn calendar_header<'a>(panel: CalendarPanel<'a>) -> Element<'a, Message> {
    let s = strings();
    let month = panel.state.visible_month();
    let title = page_title(s.calendar_month_title(month.year, month.month)).width(Fill);
    let controls = row![
        completed_toggle(
            panel.state.show_completed(),
            Message::ToggleCalendarCompleted
        ),
        icon_button("‹", text_color(), Message::CalendarPrevMonth),
        outline(s.today(), Message::CalendarGoToday),
        icon_button("›", text_color(), Message::CalendarNextMonth),
    ]
    .spacing(6)
    .align_y(iced::Center);

    if panel.viewport.fits(HEADER_ROW_WIDTH) {
        row![title, controls]
            .spacing(12)
            .align_y(iced::Center)
            .into()
    } else {
        column![title, controls].spacing(10).into()
    }
}

// --- Month ---------------------------------------------------------------

fn month_grid<'a>(
    cells: &[CalendarCell],
    layout: CalendarLayout,
    panel: CalendarPanel<'a>,
) -> Element<'a, Message> {
    let month = panel.state.visible_month();
    let tasks = panel
        .workspace
        .calendar_tasks_for_month(month, true, |tarea| panel.keeps(tarea));
    let citas = panel
        .workspace
        .calendar_citas_for_month(month, |cita| cita.matches_query(&panel.filter.query));

    let mut weekdays = row([]).width(Fill);
    for (index, name) in strings().calendar_weekdays().into_iter().enumerate() {
        let ink = if index >= 5 { subtle() } else { muted() };
        weekdays = weekdays.push(container(label(name, META, ink)).center_x(Fill));
    }

    // Weeks share the height of the window, or keep a fixed one when the
    // whole page scrolls.
    let (week_height, grid_height) = match layout {
        CalendarLayout::Side { .. } => (Fill, Fill),
        CalendarLayout::Stacked => (Length::Fixed(scaled(COMPACT_CELL_HEIGHT)), Length::Shrink),
    };
    let mut grid = column![container(weekdays).padding(iced::Padding::ZERO.bottom(6))]
        .width(Fill)
        .height(grid_height);
    for week in cells.chunks(7) {
        let mut days = row([]).width(Fill).height(week_height);
        for (index, cell) in week.iter().enumerate() {
            if index > 0 {
                days = days.push(hairline(true));
            }
            let day = Day {
                cell,
                citas: citas.get(&cell.date).map(Vec::as_slice).unwrap_or(&[]),
                tasks: tasks.get(&cell.date).map(Vec::as_slice).unwrap_or(&[]),
            };
            days = days.push(day_cell(day, layout, panel));
        }
        grid = grid.push(hairline(false)).push(days);
    }
    grid.into()
}

/// One day of the month with what happens on it.
struct Day<'a, 'b> {
    cell: &'b CalendarCell,
    citas: &'b [CalendarCita<'a>],
    tasks: &'b [CalendarTask<'a>],
}

impl Day<'_, '_> {
    fn total(&self) -> usize {
        self.citas.len() + self.tasks.len()
    }
}

/// Day number. Today is the one inside the ring.
fn day_number<'a>(day: &Day<'_, '_>, today: &str) -> Element<'a, Message> {
    let cell = day.cell;
    let is_today = cell.date == today;
    let overdue = cell.date.as_str() < today && day.tasks.iter().any(|task| !task.completed);
    let ink = if overdue {
        danger()
    } else if cell.in_month {
        text_color()
    } else {
        subtle()
    };
    let number = cell.day.to_string();
    let number = if is_today {
        strong(number, META, ink)
    } else {
        label(number, META, ink)
    };
    let size = scaled(24.0);
    container(number.line_height(1.0))
        .center(Length::Fixed(size))
        .style(move |_| container::Style {
            border: border::rounded(size / 2.0)
                .color(if is_today {
                    accent_mark()
                } else {
                    Color::TRANSPARENT
                })
                .width(RING_STROKE),
            ..container::Style::default()
        })
        .into()
}

fn day_cell<'a>(
    day: Day<'a, '_>,
    layout: CalendarLayout,
    panel: CalendarPanel<'a>,
) -> Element<'a, Message> {
    let number = day_number(&day, panel.today);
    let content: Element<'a, Message> = match layout {
        CalendarLayout::Side { previews } => {
            let hidden = day.total().saturating_sub(previews);
            let more = (hidden > 0).then(|| label(format!("+{hidden}"), MICRO, muted()));
            let mut list = column![
                row![number, space().width(Fill)]
                    .push(more)
                    .align_y(iced::Center)
            ]
            .spacing(2)
            .width(Fill);
            let citas = day.citas.iter().map(cita_preview);
            let tasks = day.tasks.iter().map(task_preview);
            for preview in citas.chain(tasks).take(previews) {
                list = list.push(preview);
            }
            list.into()
        }
        CalendarLayout::Stacked => column![number, day_dots(&day)]
            .spacing(4)
            .width(Fill)
            .align_x(iced::Center)
            .into(),
    };

    let is_selected = day.cell.date == panel.state.selected_date();
    let resting = if is_selected {
        selected_bg()
    } else {
        Color::TRANSPARENT
    };
    container(
        button(container(content).width(Fill).height(Fill).clip(true))
            .width(Fill)
            .height(Fill)
            .padding(3)
            .on_press(Message::SelectCalendarDate(day.cell.date.clone()))
            .style(move |_, status| ghost_button(resting, RADIUS_CONTROL - 2.0, status)),
    )
    .width(Fill)
    .height(Fill)
    .padding(2)
    .into()
}

/// One item of a day: a colour bar and as much of the title as fits.
fn preview_line<'a>(
    tint: Color,
    time: Option<String>,
    title: String,
    done: bool,
) -> Element<'a, Message> {
    let ink = if done { muted() } else { text_color() };
    let mut spans = Vec::with_capacity(2);
    if let Some(time) = time {
        spans.push(span::<(), Font>(format!("{time} ")).color(muted()));
    }
    spans.push(span(title).strikethrough(done).color(ink));
    let text = rich_text(spans)
        .font(font())
        .size(scaled(MICRO))
        .wrapping(Wrapping::None);
    row![
        bar(tint, scaled(11.0)),
        container(text).width(Fill).clip(true),
    ]
    .spacing(4)
    .align_y(iced::Center)
    .into()
}

fn task_preview<'a>(task: &CalendarTask<'_>) -> Element<'a, Message> {
    let title = match task.project_icon {
        Some(icon) => format!("{icon} {}", task.tarea.title()),
        None => task.tarea.title().to_owned(),
    };
    preview_line(
        accent_swatch(task.project_color),
        None,
        title,
        task.completed,
    )
}

fn cita_preview<'a>(item: &CalendarCita<'_>) -> Element<'a, Message> {
    preview_line(
        cita_tint(item.cita, item.project_color),
        Some(item.cita.start_time().to_string()),
        item.cita.title().to_owned(),
        false,
    )
}

/// Compact version of the previews: one dot per item.
fn day_dots<'a>(day: &Day<'_, '_>) -> Element<'a, Message> {
    let citas = day
        .citas
        .iter()
        .map(|item| cita_tint(item.cita, item.project_color));
    let tasks = day.tasks.iter().map(|task| {
        let tint = accent_swatch(task.project_color);
        if task.completed {
            faded(tint, 0.4)
        } else {
            tint
        }
    });
    let total = day.total();
    let shown = if total > COMPACT_DOTS {
        COMPACT_DOTS - 1
    } else {
        total
    };
    let mut dots = row([]).spacing(3).align_y(iced::Center);
    for tint in citas.chain(tasks).take(shown) {
        dots = dots.push(dot(tint, scaled(5.0)));
    }
    if total > shown {
        dots = dots.push(label(format!("+{}", total - shown), MICRO, muted()).line_height(1.0));
    }
    dots.into()
}

// --- Selected day --------------------------------------------------------

fn day_panel<'a>(panel: CalendarPanel<'a>, single_row: bool) -> Element<'a, Message> {
    let s = strings();
    let selected = panel.state.selected_date();
    let citas = panel
        .workspace
        .calendar_citas_for_date(selected, |cita| cita.matches_query(&panel.filter.query));
    let tasks = panel
        .workspace
        .calendar_tasks_for_date(selected, true, |tarea| panel.keeps(tarea));

    let summary = if citas.is_empty() {
        s.calendar_task_count(tasks.len())
    } else {
        format!(
            "{} · {}",
            s.appointment_count(citas.len()),
            s.calendar_task_count(tasks.len())
        )
    };
    let new_cita = (!panel.workspace.entornos().is_empty()).then(|| {
        outline(
            s.new_appointment(),
            Message::OpenNewCita(selected.to_owned()),
        )
    });
    let mut section = column![
        section_title(s.calendar_day_heading(selected)),
        row![caption(summary).width(Fill)]
            .push(new_cita)
            .spacing(8)
            .align_y(iced::Center),
    ]
    .spacing(12)
    .width(Fill);

    let empty = citas.is_empty() && tasks.is_empty();
    if !citas.is_empty() {
        let mut list = column([]).spacing(2).width(Fill);
        for item in citas {
            let overlap = item
                .overlaps
                .then(|| Meta::new(s.appointment_overlap_badge()).colored(danger()));
            let project = item.project_name.zip(item.project_color);
            list = list.push(cita_row(item.cita, &item.date, project, overlap));
        }
        section = section.push(list);
    }

    section = section.push(quick_add(panel, single_row));

    if empty {
        section = section.push(caption(if panel.filter.is_active() {
            s.no_matching_tasks()
        } else {
            s.calendar_empty_day()
        }));
    }
    let mut list = column([]).spacing(2).width(Fill);
    for task in tasks {
        list = list.push(calendar_row(task, panel));
    }
    section.push(list).into()
}

fn quick_add<'a>(panel: CalendarPanel<'a>, single_row: bool) -> Element<'a, Message> {
    let s = strings();
    let projects = quick_add_projects(panel.workspace);
    let ids: Vec<ProyectoId> = projects.iter().map(|(id, _)| *id).collect();
    quick_add_form(QuickAdd {
        target: panel.state.quick_add_target(panel.active_project, &ids),
        projects,
        placeholder: s.calendar_quick_add_placeholder(),
        draft: panel.state.quick_add_draft(),
        input_id: panel.quick_input_id,
        error: panel.state.quick_add_error(),
        action: s.calendar_quick_add(),
        single_row,
        on_input: Message::CalendarQuickTitleChanged,
        on_project: Message::SetCalendarQuickProject,
        on_submit: Message::CalendarQuickAdd,
    })
}

fn calendar_row<'a>(item: CalendarTask<'a>, panel: CalendarPanel<'a>) -> Element<'a, Message> {
    let id = item.tarea.id();
    let mut meta = vec![project_meta(
        item.project_name,
        item.project_icon,
        item.project_color,
        Message::OpenCalendarProject(item.project_id, item.tarea.board()),
    )];
    // The panel title already says the date.
    meta.extend(task_meta(item.tarea, panel.today, Due::Hidden));
    task_row(TaskRow {
        tarea: item.tarea,
        completed: item.completed,
        // Here the keyboard moves through the days.
        highlighted: false,
        motion: panel.motion,
        on_toggle: Message::ToggleCalendarTask(id),
        meta,
        trailing: None,
        actions: vec![edit_action(id)],
    })
}
