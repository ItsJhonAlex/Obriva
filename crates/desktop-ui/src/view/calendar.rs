use iced::widget::{
    button, checkbox, column, container, mouse_area, rich_text, row, scrollable, space, span, text,
    text_input,
};
use iced::{Border, Color, Element, Fill, Length};
use taskflow_core::{
    AccentColor, CalendarTask, DueStatus, Priority, Proyecto, Workspace, collect_tags,
};
use taskflow_ui::calendar::CalendarState;

use super::search::progress_bar;
use crate::message::Message;
use crate::theme::*;

const PREVIEW_CHIPS: usize = 3;

#[derive(Clone, Copy)]
pub struct CalendarPanel<'a> {
    pub workspace: &'a Workspace,
    pub state: &'a CalendarState,
    pub filter: &'a taskflow_core::TaskFilter,
    pub search_input_id: &'static str,
    pub quick_input_id: &'static str,
    pub today: &'a str,
    pub active_project: Option<taskflow_core::ProyectoId>,
}

pub(super) fn calendar_view<'a>(panel: CalendarPanel<'a>) -> Element<'a, Message> {
    let month = panel.state.visible_month();
    let by_day = panel.workspace.calendar_tasks_for_month(
        month,
        panel.state.show_completed(),
        |tarea| panel.filter.matches(tarea, panel.today),
    );

    let mut grid = column![weekday_header()].spacing(4).width(Fill);
    let cells = month.grid_cells();
    for week in cells.chunks(7) {
        let mut week_row = row([]).spacing(4).width(Fill);
        for cell in week {
            let tasks = by_day.get(&cell.date).map(Vec::as_slice).unwrap_or(&[]);
            week_row = week_row.push(day_cell(cell, tasks, panel));
        }
        grid = grid.push(week_row);
    }

    let tags = {
        let items = panel.workspace.calendar_tasks();
        let tareas: Vec<&taskflow_core::Tarea> = items.iter().map(|item| item.tarea).collect();
        collect_tags(&tareas)
    };

    column![
        calendar_header(panel),
        super::search::filter_bar(panel.filter, panel.search_input_id, tags),
        scrollable(
            column![grid, day_panel(panel)]
                .spacing(12)
                .width(Fill)
        )
        .height(Fill)
        .width(Fill),
    ]
    .spacing(10)
    .width(Fill)
    .height(Fill)
    .into()
}

fn calendar_header<'a>(panel: CalendarPanel<'a>) -> Element<'a, Message> {
    let month = panel.state.visible_month();
    let show_completed = panel.state.show_completed();
    let nav = |label: &'static str, message: Message| {
        button(text(label).size(scaled(14.0)).color(text_color()))
            .padding([3, 10])
            .on_press(message)
            .style(|_, status| menu_button_style(menu_bg(), status))
    };
    row![
        text(strings().calendar_month_title(month.year, month.month))
            .size(scaled(22.0))
            .color(text_color()),
        space().width(Fill),
        nav("‹", Message::CalendarPrevMonth),
        button(text(strings().today()).size(scaled(12.5)).color(text_color()))
            .padding([4, 10])
            .on_press(Message::CalendarGoToday)
            .style(|_, status| menu_button_style(menu_bg(), status)),
        nav("›", Message::CalendarNextMonth),
        button(
            text(if show_completed {
                strings().agenda_hide_completed()
            } else {
                strings().agenda_show_completed()
            })
            .size(scaled(11.5)),
        )
        .padding([4, 8])
        .on_press(Message::ToggleCalendarCompleted)
        .style(move |_, status| pill_button_style(show_completed, None, status)),
    ]
    .spacing(6)
    .align_y(iced::Center)
    .width(Fill)
    .into()
}

fn weekday_header<'a>() -> Element<'a, Message> {
    let mut header = row([]).spacing(4).width(Fill);
    for (index, label) in strings().calendar_weekdays().into_iter().enumerate() {
        let color = if index >= 5 { muted() } else { text_color() };
        header = header.push(
            container(text(label).size(scaled(11.5)).color(color))
                .width(Fill)
                .align_x(iced::Center),
        );
    }
    header.into()
}

fn day_cell<'a>(
    cell: &taskflow_core::CalendarCell,
    tasks: &[CalendarTask<'a>],
    panel: CalendarPanel<'a>,
) -> Element<'a, Message> {
    let is_today = cell.date == panel.today;
    let is_selected = cell.date == panel.state.selected_date();
    let overdue = cell.date.as_str() < panel.today && tasks.iter().any(|task| !task.completed);

    let day_color = if is_today {
        accent_text()
    } else if !cell.in_month {
        muted()
    } else if overdue {
        danger()
    } else {
        text_color()
    };
    let day_label = container(text(cell.day.to_string()).size(scaled(12.0)).color(day_color))
        .padding([1, 6])
        .style(move |_| container::Style {
            background: if is_today {
                Some(accent_color().into())
            } else {
                None
            },
            border: Border {
                color: if is_today {
                    accent_color()
                } else {
                    Color::TRANSPARENT
                },
                width: 1.0,
                radius: 9.0.into(),
            },
            ..container::Style::default()
        });

    let mut content = column![row![day_label].width(Fill)].spacing(2).width(Fill);
    for task in tasks.iter().take(PREVIEW_CHIPS) {
        content = content.push(preview_chip(task));
    }
    if tasks.len() > PREVIEW_CHIPS {
        content = content.push(
            text(format!("+{}", tasks.len() - PREVIEW_CHIPS))
                .size(scaled(10.5))
                .color(muted()),
        );
    }

    let background = if is_selected {
        selected_bg()
    } else if overdue {
        tinted_bg(danger())
    } else if cell.in_month {
        menu_bg()
    } else {
        content_bg()
    };
    let border_color = if is_selected {
        accent_color()
    } else if overdue {
        danger()
    } else {
        menu_border()
    };

    button(content)
        .width(Fill)
        .height(Length::Fixed(scaled(92.0)))
        .padding(5)
        .on_press(Message::SelectCalendarDate(cell.date.clone()))
        .style(move |_, status| {
            let mut style = menu_button_style(background, status);
            style.border = Border {
                color: border_color,
                width: if is_selected { 2.0 } else { 1.0 },
                radius: 6.0.into(),
            };
            style
        })
        .into()
}

fn preview_chip<'a>(task: &CalendarTask<'a>) -> Element<'a, Message> {
    let tint = accent_swatch(task.project_color);
    let title = task.tarea.title();
    let short: String = if title.chars().count() > 16 {
        let mut s: String = title.chars().take(15).collect();
        s.push('…');
        s
    } else {
        title.to_owned()
    };
    let label = match task.project_icon {
        Some(icon) => format!("{icon} {short}"),
        None => short,
    };
    let color = if task.completed { muted() } else { text_color() };
    container(
        row![
            container(space())
                .width(Length::Fixed(3.0))
                .height(Length::Fixed(scaled(10.0)))
                .style(move |_| container::Style {
                    background: Some(tint.into()),
                    border: Border {
                        radius: 2.0.into(),
                        ..Border::default()
                    },
                    ..container::Style::default()
                }),
            rich_text![span::<(), iced::Font>(label).strikethrough(task.completed).color(color)]
                .size(scaled(10.5)),
        ]
        .spacing(4)
        .align_y(iced::Center),
    )
    .width(Fill)
    .padding([1, 3])
    .style(move |_| container::Style {
        background: Some(tinted_bg(tint).into()),
        border: Border {
            radius: 4.0.into(),
            ..Border::default()
        },
        ..container::Style::default()
    })
    .into()
}

fn day_panel<'a>(panel: CalendarPanel<'a>) -> Element<'a, Message> {
    let selected = panel.state.selected_date();
    let tasks = panel.workspace.calendar_tasks_for_date(
        selected,
        panel.state.show_completed(),
        |tarea| panel.filter.matches(tarea, panel.today),
    );

    let mut section = column![
        row![
            text(strings().calendar_day_heading(selected))
                .size(scaled(16.0))
                .color(text_color()),
            space().width(Fill),
            text(strings().calendar_task_count(tasks.len()))
                .size(scaled(12.0))
                .color(muted()),
        ]
        .align_y(iced::Center)
        .width(Fill),
        quick_add(panel),
    ]
    .spacing(8)
    .width(Fill);

    if tasks.is_empty() {
        let message = if panel.filter.is_active() {
            strings().no_matching_tasks()
        } else {
            strings().calendar_empty_day()
        };
        section = section.push(text(message).size(scaled(13.0)).color(muted()));
    } else {
        for task in tasks {
            section = section.push(task_row(task, panel.today));
        }
    }

    container(section)
        .width(Fill)
        .padding(10)
        .style(|_| container::Style {
            background: Some(menu_bg().into()),
            border: Border {
                color: menu_border(),
                width: 1.0,
                radius: 8.0.into(),
            },
            ..container::Style::default()
        })
        .into()
}

fn quick_add<'a>(panel: CalendarPanel<'a>) -> Element<'a, Message> {
    let projects: Vec<&'a Proyecto> = panel
        .workspace
        .proyectos()
        .iter()
        .filter(|project| !project.is_archived())
        .collect();
    let ids: Vec<_> = projects.iter().map(|p| p.id()).collect();
    let target = panel.state.quick_add_target(panel.active_project, &ids);

    let mut form = column![
        row![
            text_input(
                strings().calendar_quick_add_placeholder(),
                panel.state.quick_add_draft()
            )
            .id(panel.quick_input_id)
            .on_input(Message::CalendarQuickTitleChanged)
            .on_submit(Message::CalendarQuickAdd)
            .padding([6, 10])
            .size(scaled(13.0))
            .width(Fill),
            button(
                text(strings().calendar_quick_add())
                    .size(scaled(12.5))
                    .color(accent_text())
            )
            .padding([6, 12])
            .on_press(Message::CalendarQuickAdd)
            .style(|_, status| primary_button_style(status)),
        ]
        .spacing(8)
        .align_y(iced::Center)
        .width(Fill),
    ]
    .spacing(6)
    .width(Fill);

    if projects.is_empty() {
        form = form.push(
            text(strings().agenda_no_projects())
                .size(scaled(12.0))
                .color(muted()),
        );
    } else {
        let mut picker: Vec<Element<'a, Message>> = vec![
            text(strings().agenda_add_to())
                .size(scaled(11.5))
                .color(muted())
                .into(),
        ];
        let multi_space = panel.workspace.entornos().len() > 1;
        for project in projects {
            let selected = target == Some(project.id());
            let label = if multi_space {
                let space_name = panel
                    .workspace
                    .entorno(project.entorno_id())
                    .map(|e| e.name())
                    .unwrap_or("");
                format!("{space_name} / {}", project.name())
            } else {
                project.name().to_owned()
            };
            let tint = if project.color().is_default() {
                accent_color()
            } else {
                accent_swatch(project.color())
            };
            picker.push(
                button(text(label).size(scaled(11.5)))
                    .padding([3, 8])
                    .on_press(Message::SetCalendarQuickProject(project.id()))
                    .style(move |_, status| pill_button_style(selected, Some(tint), status))
                    .into(),
            );
        }
        form = form.push(row(picker).spacing(5).align_y(iced::Center).wrap());
    }

    if let Some(error) = panel.state.quick_add_error() {
        form = form.push(text(error).size(scaled(12.0)).color(danger()));
    }
    form.into()
}

fn task_row<'a>(item: CalendarTask<'a>, today: &'a str) -> Element<'a, Message> {
    let tarea = item.tarea;
    let id = tarea.id();
    let title_color = if item.completed {
        muted()
    } else {
        text_color()
    };

    let title = mouse_area(
        rich_text![
            span::<(), iced::Font>(tarea.title())
                .strikethrough(item.completed)
                .color(title_color)
        ]
        .size(scaled(14.0)),
    )
    .on_press(Message::OpenTaskEditor(id))
    .interaction(iced::mouse::Interaction::Pointer);

    let mut badges: Vec<Element<'a, Message>> = Vec::new();
    let project_tint = accent_swatch(item.project_color);
    let project_label = match item.project_icon {
        Some(icon) => format!("{icon} {}", item.project_name),
        None => item.project_name.to_owned(),
    };
    badges.push(
        button(text(project_label).size(scaled(11.0)).color(project_tint))
            .padding([2, 6])
            .on_press(Message::OpenCalendarProject(item.project_id))
            .style(move |_, status| pill_button_style(false, Some(project_tint), status))
            .into(),
    );
    if tarea.priority() != Priority::None {
        let color = priority_color(tarea.priority());
        badges.push(chip(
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
        badges.push(chip(due.to_owned(), color, bg));
    }
    for tag in tarea.tags() {
        badges.push(chip(format!("#{tag}"), muted(), None));
    }
    if let Some((done, total)) = tarea.subtask_progress() {
        let color = if done == total {
            accent_swatch(AccentColor::Green)
        } else {
            accent_color()
        };
        badges.push(chip(
            format!("✓ {done}/{total}"),
            color,
            Some(tinted_bg(color)),
        ));
    }

    let mut content = column![title, row(badges).spacing(5).wrap()]
        .spacing(4)
        .width(Fill);
    if let Some((done, total)) = tarea.subtask_progress() {
        content = content.push(
            container(progress_bar(done, total, 4.0)).width(Length::Fixed(140.0)),
        );
    }

    let completion: Element<'a, Message> = checkbox(item.completed)
        .on_toggle(move |_| Message::ToggleCalendarTask(id))
        .into();

    container(
        row![completion, content]
            .spacing(10)
            .align_y(iced::Center),
    )
    .width(Fill)
    .padding([6, 8])
    .style(|_| container::Style {
        background: Some(content_bg().into()),
        border: Border {
            color: menu_border(),
            width: 1.0,
            radius: 6.0.into(),
        },
        ..container::Style::default()
    })
    .into()
}

fn chip<'a>(label: String, fg: Color, bg: Option<Color>) -> Element<'a, Message> {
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
