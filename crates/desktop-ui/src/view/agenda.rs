use iced::widget::{
    button, checkbox, column, container, mouse_area, rich_text, row, scrollable, space, span, text,
    text_input,
};
use iced::{Border, Color, Element, Fill, Length};
use taskflow_core::{
    AccentColor, AgendaBucket, AgendaCita, AgendaCounts, AgendaGroup, AgendaScope, DueStatus,
    Priority, Proyecto, Tarea, Workspace, collect_tags,
};
use taskflow_ui::agenda::{AgendaState, RescheduleTarget, quick_reschedule_for};

use super::search::progress_bar;
use crate::message::Message;
use crate::theme::*;

#[derive(Clone, Copy)]
pub struct AgendaPanel<'a> {
    pub workspace: &'a Workspace,
    pub state: &'a AgendaState,
    pub filter: &'a taskflow_core::TaskFilter,
    pub search_input_id: &'static str,
    pub quick_input_id: &'static str,
    pub today: &'a str,
    pub active_project: Option<taskflow_core::ProyectoId>,
}

pub(super) fn agenda_view<'a>(panel: AgendaPanel<'a>) -> Element<'a, Message> {
    let counts = panel.workspace.agenda_counts(panel.today);
    let groups = panel.workspace.agenda_groups_with_citas(
        panel.today,
        panel.state.scope(),
        panel.state.show_completed(),
        |tarea| panel.filter.matches(tarea, panel.today),
        |cita| cita.matches_query(&panel.filter.query),
    );

    let mut body = column![
        agenda_header(panel.today, counts, !panel.workspace.entornos().is_empty()),
        quick_add(panel),
        scope_bar(panel.state),
        search_filter_bar_for_agenda(panel),
    ]
    .spacing(10)
    .width(Fill)
    .height(Fill);

    let list: Element<'a, Message> = if groups.is_empty() {
        let message = if panel.filter.is_active() {
            strings().no_matching_tasks()
        } else {
            strings().agenda_empty()
        };
        text(message).size(scaled(14.0)).color(muted()).into()
    } else {
        let mut list = column([]).spacing(12).width(Fill);
        for group in groups {
            list = list.push(agenda_group(group, panel));
        }
        list.into()
    };

    body = body.push(scrollable(list).height(Fill).width(Fill));
    body.into()
}

fn search_filter_bar_for_agenda<'a>(panel: AgendaPanel<'a>) -> Element<'a, Message> {
    // Same search & filter bar as the project boards, with tags from every project.
    let tags = agenda_tags(panel.workspace, panel.today);
    super::search::filter_bar(panel.filter, panel.search_input_id, tags)
}

fn agenda_tags(workspace: &Workspace, today: &str) -> Vec<String> {
    let items = workspace.agenda_items(today);
    let tareas: Vec<&Tarea> = items.iter().map(|item| item.tarea).collect();
    collect_tags(&tareas)
}

fn agenda_header<'a>(
    today: &'a str,
    counts: AgendaCounts,
    has_spaces: bool,
) -> Element<'a, Message> {
    let mut top = row![
        text(strings().agenda_title())
            .size(scaled(22.0))
            .color(text_color()),
        space().width(Fill),
        text(today).size(scaled(13.0)).color(muted()),
    ]
    .spacing(8)
    .align_y(iced::Center)
    .width(Fill);
    if has_spaces {
        top = top.push(
            button(
                text(strings().new_appointment())
                    .size(scaled(12.0))
                    .color(accent_text()),
            )
            .padding([5, 10])
            .on_press(Message::OpenNewCita(today.to_owned()))
            .style(|_, status| primary_button_style(status)),
        );
    }

    column![
        top,
        row![
            summary_chip(strings().agenda_overdue(), counts.overdue, danger()),
            summary_chip(strings().today(), counts.today, accent_color()),
            summary_chip(
                strings().agenda_citas_today(),
                counts.citas_today,
                accent_swatch(AccentColor::Teal),
            ),
            summary_chip(strings().agenda_upcoming(), counts.upcoming, muted()),
            summary_chip(strings().agenda_unscheduled(), counts.unscheduled, muted()),
        ]
        .spacing(6)
        .wrap(),
    ]
    .spacing(8)
    .width(Fill)
    .into()
}

fn summary_chip<'a>(label: &'static str, count: usize, tint: Color) -> Element<'a, Message> {
    container(
        text(format!("{label} · {count}"))
            .size(scaled(11.5))
            .color(if count > 0 { tint } else { muted() }),
    )
    .padding([3, 8])
    .style(move |_| container::Style {
        background: Some(
            if count > 0 {
                tinted_bg(tint)
            } else {
                menu_bg()
            }
            .into(),
        ),
        border: Border {
            color: menu_border(),
            width: 1.0,
            radius: 10.0.into(),
        },
        ..container::Style::default()
    })
    .into()
}

fn scope_bar(state: &AgendaState) -> Element<'static, Message> {
    let mut pills: Vec<Element<'static, Message>> = Vec::new();
    for scope in AgendaScope::ALL {
        let selected = state.scope() == scope;
        pills.push(
            button(text(strings().agenda_scope(scope)).size(scaled(11.5)))
                .padding([3, 8])
                .on_press(Message::SetAgendaScope(scope))
                .style(move |_, status| pill_button_style(selected, Some(accent_color()), status))
                .into(),
        );
    }
    let show_completed = state.show_completed();
    pills.push(
        button(
            text(if show_completed {
                strings().agenda_hide_completed()
            } else {
                strings().agenda_show_completed()
            })
            .size(scaled(11.5)),
        )
        .padding([3, 8])
        .on_press(Message::ToggleAgendaCompleted)
        .style(move |_, status| pill_button_style(show_completed, None, status))
        .into(),
    );
    row(pills).spacing(5).wrap().into()
}

fn quick_add<'a>(panel: AgendaPanel<'a>) -> Element<'a, Message> {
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
                strings().agenda_quick_add_placeholder(),
                panel.state.quick_title()
            )
            .id(panel.quick_input_id)
            .on_input(Message::AgendaQuickTitleChanged)
            .on_submit(Message::AgendaQuickAdd)
            .padding([6, 10])
            .size(scaled(13.0))
            .width(Fill),
            button(
                text(strings().agenda_quick_add())
                    .size(scaled(12.5))
                    .color(accent_text())
            )
            .padding([6, 12])
            .on_press(Message::AgendaQuickAdd)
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
            picker.push(
                button(text(label).size(scaled(11.5)))
                    .padding([3, 8])
                    .on_press(Message::SetAgendaQuickProject(project.id()))
                    .style(move |_, status| {
                        pill_button_style(selected, Some(accent_color()), status)
                    })
                    .into(),
            );
        }
        form = form.push(row(picker).spacing(5).align_y(iced::Center).wrap());
    }

    if let Some(error) = panel.state.quick_error() {
        form = form.push(text(error).size(scaled(12.0)).color(danger()));
    }
    form.into()
}

fn agenda_group<'a>(group: AgendaGroup<'a>, panel: AgendaPanel<'a>) -> Element<'a, Message> {
    let bucket = group.bucket;
    let collapsed = panel.state.is_collapsed(bucket);
    let accent = bucket_color(bucket);
    let arrow = if collapsed { "▸" } else { "▾" };

    let header = button(
        row![
            text(arrow).size(scaled(12.0)).color(accent),
            text(strings().agenda_bucket(bucket))
                .size(scaled(13.0))
                .color(accent),
            text((group.citas.len() + group.items.len()).to_string())
                .size(scaled(11.5))
                .color(muted()),
        ]
        .spacing(6)
        .align_y(iced::Center),
    )
    .padding([4, 6])
    .on_press(Message::ToggleAgendaGroup(bucket))
    .style(|_, status| menu_button_style(Color::TRANSPARENT, status));

    let mut section = column![header].spacing(4).width(Fill);
    if !collapsed {
        for cita in group.citas {
            section = section.push(agenda_cita_row(cita));
        }
        for item in group.items {
            section = section.push(agenda_row(item, panel.today));
        }
    }

    if bucket == AgendaBucket::Overdue {
        container(section)
            .width(Fill)
            .padding(6)
            .style(move |_| container::Style {
                background: Some(tinted_bg(danger()).into()),
                border: Border {
                    color: danger(),
                    width: 1.0,
                    radius: 8.0.into(),
                },
                ..container::Style::default()
            })
            .into()
    } else {
        container(section).width(Fill).into()
    }
}

fn bucket_color(bucket: AgendaBucket) -> Color {
    match bucket {
        AgendaBucket::Overdue => danger(),
        AgendaBucket::Today => accent_color(),
        _ => text_color(),
    }
}

fn agenda_row<'a>(item: taskflow_core::AgendaItem<'a>, today: &'a str) -> Element<'a, Message> {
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
        button(
            text(project_label)
                .size(scaled(11.0))
                .color(project_tint),
        )
        .padding([2, 6])
        .on_press(Message::OpenAgendaProject(item.project_id))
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
    if tarea.recurrence().is_recurring() {
        let color = accent_color();
        badges.push(chip(
            format!("↻ {}", strings().recurrence(tarea.recurrence())),
            color,
            Some(tinted_bg(color)),
        ));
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
            container(progress_bar(done, total, 4.0)).width(iced::Length::Fixed(140.0)),
        );
    }

    let mut actions = row![].spacing(4).align_y(iced::Center);
    if let Some(target) = quick_reschedule_for(item.bucket, item.completed) {
        let label = match target {
            RescheduleTarget::Today => strings().today(),
            RescheduleTarget::Tomorrow => strings().tomorrow(),
        };
        actions = actions.push(
            button(
                row![
                    text("→").size(scaled(11.0)).color(muted()),
                    text(label).size(scaled(11.5)).color(text_color()),
                ]
                .spacing(4),
            )
            .padding([3, 7])
            .on_press(Message::RescheduleAgendaTask(id, target))
            .style(|_, status| menu_button_style(content_bg(), status)),
        );
    }
    actions = actions.push(
        button(text(strings().edit()).size(scaled(11.5)).color(muted()))
            .padding([3, 7])
            .on_press(Message::OpenTaskEditor(id))
            .style(|_, status| menu_button_style(Color::TRANSPARENT, status)),
    );

    let completion: Element<'a, Message> = checkbox(item.completed)
        .on_toggle(move |_| Message::ToggleAgendaTask(id))
        .into();

    container(
        row![completion, content, actions]
            .spacing(10)
            .align_y(iced::Center),
    )
    .width(Fill)
    .padding([6, 8])
    .style(|_| container::Style {
        background: Some(menu_bg().into()),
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
    let background = bg.unwrap_or_else(content_bg);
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

fn agenda_cita_row<'a>(item: AgendaCita<'a>) -> Element<'a, Message> {
    let cita = item.cita;
    let id = cita.id();
    let tint = if cita.color().is_default() {
        item.project_color
            .filter(|c| !c.is_default())
            .map(accent_swatch)
            .unwrap_or_else(accent_color)
    } else {
        accent_swatch(cita.color())
    };

    let title = mouse_area(
        text(cita.title()).size(scaled(14.0)).color(text_color()),
    )
    .on_press(Message::OpenEditCita(id))
    .interaction(iced::mouse::Interaction::Pointer);

    let mut badges: Vec<Element<'a, Message>> = vec![
        container(text(cita.time_range()).size(scaled(11.0)).color(tint))
            .padding([2, 6])
            .style(move |_| container::Style {
                background: Some(tinted_bg(tint).into()),
                border: Border {
                    color: tint,
                    width: 1.0,
                    radius: 5.0.into(),
                },
                ..container::Style::default()
            })
            .into(),
    ];

    if matches!(item.bucket, AgendaBucket::ThisWeek | AgendaBucket::Later) {
        badges.push(chip(cita.date().to_owned(), muted(), None));
    }

    if !cita.location().is_empty() {
        badges.push(chip(cita.location().to_owned(), muted(), None));
    }

    if let Some(project_name) = item.project_name {
        let proj_tint = item
            .project_color
            .map(accent_swatch)
            .unwrap_or_else(muted);
        badges.push(chip(
            project_name.to_owned(),
            proj_tint,
            Some(tinted_bg(proj_tint)),
        ));
    }

    let bar = container(space())
        .width(Length::Fixed(4.0))
        .height(Length::Fixed(scaled(30.0)))
        .style(move |_| container::Style {
            background: Some(tint.into()),
            border: Border {
                radius: 2.0.into(),
                ..Border::default()
            },
            ..container::Style::default()
        });

    container(
        row![
            bar,
            column![title, row(badges).spacing(5).align_y(iced::Center).wrap()]
                .spacing(4)
                .width(Fill),
            button(text("✎").size(scaled(12.5)).color(muted()))
                .padding([3, 7])
                .on_press(Message::OpenEditCita(id))
                .style(|_, status| menu_button_style(Color::TRANSPARENT, status)),
            button(text("×").size(scaled(14.0)).color(danger()))
                .padding([2, 7])
                .on_press(Message::DeleteCitaDirect(id))
                .style(|_, status| menu_button_style(Color::TRANSPARENT, status)),
        ]
        .spacing(8)
        .align_y(iced::Center)
        .width(Fill),
    )
    .width(Fill)
    .padding([6, 8])
    .style(|_| container::Style {
        background: Some(menu_bg().into()),
        border: Border {
            color: menu_border(),
            width: 1.0,
            radius: 6.0.into(),
        },
        ..container::Style::default()
    })
    .into()
}
