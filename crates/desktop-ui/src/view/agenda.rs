use iced::widget::{button, column, container, row};
use iced::{Color, Element, Fill, Length};
use taskflow_core::{
    AccentColor, AgendaBucket, AgendaCita, AgendaCounts, AgendaGroup, AgendaItem, AgendaScope,
    Cita, ProyectoId, Tarea, TareaId, Workspace, collect_tags,
};
use taskflow_ui::agenda::{AgendaState, RescheduleTarget, quick_reschedule_for};
use taskflow_ui::layout::{READING_WIDTH, Viewport};

use super::components::{
    Choice, Due, Meta, TaskRow, bar, caption, edit_action, empty_state, error_text, field,
    icon_button, label, linked_title, meta_line, outline, page_title, pick, primary, quiet, scroll,
    segmented, strong, task_meta, task_row, with_hover_actions,
};
use crate::app::AGENDA_LIST_ID;
use crate::message::Message;
use crate::motion::Motion;
use crate::theme::*;

/// Below this width the scopes collapse into a drop-down.
const SCOPE_ROW_WIDTH: f32 = 660.0;
/// Below this width the quick-add controls move under the field.
const QUICK_ADD_ROW_WIDTH: f32 = 560.0;
/// Longest project name shown in the quick-add list.
const PROJECT_NAME_CHARS: usize = 32;
/// Hour column shared by every appointment row.
const HOUR_COLUMN: f32 = 48.0;

#[derive(Clone, Copy)]
pub struct AgendaPanel<'a> {
    pub workspace: &'a Workspace,
    pub motion: &'a Motion,
    pub viewport: Viewport,
    pub state: &'a AgendaState,
    pub filter: &'a taskflow_core::TaskFilter,
    pub search_input_id: &'static str,
    pub quick_input_id: &'static str,
    pub today: &'a str,
    pub active_project: Option<ProyectoId>,
    /// Task the keyboard is on.
    pub highlighted: Option<TareaId>,
}

impl<'a> AgendaPanel<'a> {
    /// What the list shows, in order. The keyboard moves through the same.
    pub(crate) fn groups(self) -> Vec<AgendaGroup<'a>> {
        let show_completed = self.state.show_completed();
        // Completed tasks stay until their ring closes, even when hidden.
        self.workspace.agenda_groups_with_citas(
            self.today,
            self.state.scope(),
            true,
            |tarea| {
                keeps_visible(self.workspace, self.motion, tarea, show_completed)
                    && self.filter.matches(tarea, self.today)
            },
            |cita| cita.matches_query(&self.filter.query),
        )
    }
}

pub(super) fn agenda_view<'a>(panel: AgendaPanel<'a>) -> Element<'a, Message> {
    let s = strings();
    let groups = panel.groups();

    let list: Element<'a, Message> = if groups.is_empty() {
        empty_state(
            if panel.filter.is_active() {
                s.no_matching_tasks()
            } else {
                s.agenda_empty()
            },
            None,
        )
    } else {
        let mut list = column([]).spacing(20).width(Fill);
        for group in groups {
            list = list.push(agenda_group(group, panel));
        }
        list.into()
    };

    container(
        column![
            agenda_header(panel),
            quick_add(panel),
            scope_bar(panel),
            super::search::filter_bar(
                panel.filter,
                panel.search_input_id,
                agenda_tags(panel.workspace, panel.today),
                panel.viewport,
            ),
            scroll(list).id(AGENDA_LIST_ID).height(Fill),
        ]
        .spacing(16)
        .width(Fill)
        .height(Fill),
    )
    .max_width(scaled(READING_WIDTH))
    .into()
}

/// Whether a task belongs in a view that may be hiding completed ones.
pub(super) fn keeps_visible(
    workspace: &Workspace,
    motion: &Motion,
    tarea: &Tarea,
    show_completed: bool,
) -> bool {
    show_completed || !workspace.is_tarea_completed(tarea) || motion.is_completing(tarea.id())
}

fn agenda_tags(workspace: &Workspace, today: &str) -> Vec<String> {
    let items = workspace.agenda_items(today);
    let tareas: Vec<&Tarea> = items.iter().map(|item| item.tarea).collect();
    collect_tags(&tareas)
}

fn agenda_header<'a>(panel: AgendaPanel<'a>) -> Element<'a, Message> {
    let s = strings();
    let new_cita = (!panel.workspace.entornos().is_empty()).then(|| {
        outline(
            s.new_appointment(),
            Message::OpenNewCita(panel.today.to_owned()),
        )
    });
    row![
        column![
            page_title(s.calendar_day_heading(panel.today)),
            summary(panel.workspace.agenda_counts(panel.today)),
        ]
        .spacing(4)
        .width(Fill),
    ]
    .push(new_cita)
    .spacing(12)
    .align_y(iced::Center)
    .into()
}

/// Counts in one sentence, without the ones that are zero.
fn summary<'a>(counts: AgendaCounts) -> Element<'a, Message> {
    let s = strings();
    let mut items = Vec::new();
    if counts.overdue > 0 {
        items.push(Meta::new(s.summary_overdue(counts.overdue)).colored(danger()));
    }
    if counts.today > 0 {
        items.push(Meta::new(s.summary_today(counts.today)));
    }
    if counts.citas_today > 0 {
        items.push(Meta::new(s.summary_citas_today(counts.citas_today)));
    }
    if counts.upcoming > 0 {
        items.push(Meta::new(s.summary_upcoming(counts.upcoming)));
    }
    if counts.unscheduled > 0 {
        items.push(Meta::new(s.summary_unscheduled(counts.unscheduled)));
    }
    if items.is_empty() {
        items.push(Meta::new(s.summary_clear()));
    }
    meta_line(items)
}

fn scope_bar<'a>(panel: AgendaPanel<'a>) -> Element<'a, Message> {
    let s = strings();
    let current = panel.state.scope();
    let scopes = if panel.viewport.fits(SCOPE_ROW_WIDTH) {
        segmented(AgendaScope::ALL.into_iter().map(|scope| {
            (
                s.agenda_scope(scope),
                scope == current,
                Message::SetAgendaScope(scope),
            )
        }))
    } else {
        pick(
            AgendaScope::ALL
                .into_iter()
                .map(|scope| Choice::new(scope, s.agenda_scope(scope)))
                .collect(),
            Some(current),
            "",
            false,
            Message::SetAgendaScope,
        )
    };
    row![
        scopes,
        completed_toggle(panel.state.show_completed(), Message::ToggleAgendaCompleted),
    ]
    .spacing(8)
    .align_y(iced::Center)
    .into()
}

/// Shows or hides completed tasks in Agenda and Calendar.
pub(super) fn completed_toggle<'a>(shown: bool, message: Message) -> Element<'a, Message> {
    let s = strings();
    let name = if shown {
        s.agenda_hide_completed()
    } else {
        s.agenda_show_completed()
    };
    quiet(name, muted(), message).into()
}

// --- Quick add -----------------------------------------------------------

/// Projects that can receive a quick task, named with their space when there
/// is more than one.
pub(crate) fn quick_add_projects(workspace: &Workspace) -> Vec<(ProyectoId, String)> {
    let multi_space = workspace.entornos().len() > 1;
    workspace
        .proyectos()
        .iter()
        .filter(|project| !project.is_archived())
        .map(|project| {
            let space = workspace
                .entorno(project.entorno_id())
                .filter(|_| multi_space);
            let mut name = match space {
                Some(space) => format!("{} / {}", space.name(), project.name()),
                None => project.name().to_owned(),
            };
            if name.chars().count() > PROJECT_NAME_CHARS {
                name = name.chars().take(PROJECT_NAME_CHARS - 1).collect();
                name.push('…');
            }
            (project.id(), name)
        })
        .collect()
}

/// One-line task creation used by Agenda and Calendar.
pub(super) struct QuickAdd<'a> {
    pub projects: Vec<(ProyectoId, String)>,
    pub target: Option<ProyectoId>,
    pub placeholder: &'static str,
    pub draft: &'a str,
    pub input_id: &'static str,
    pub error: Option<&'a str>,
    pub action: &'static str,
    pub single_row: bool,
    pub on_input: fn(String) -> Message,
    pub on_project: fn(ProyectoId) -> Message,
    pub on_submit: Message,
}

pub(super) fn quick_add_form<'a>(form: QuickAdd<'a>) -> Element<'a, Message> {
    if form.projects.is_empty() {
        return caption(strings().agenda_no_projects()).into();
    }
    let input = field(form.placeholder, form.draft)
        .id(form.input_id)
        .on_input(form.on_input)
        .on_submit(form.on_submit.clone());
    let projects = pick(
        form.projects
            .into_iter()
            .map(|(id, name)| Choice::new(id, name))
            .collect(),
        form.target,
        strings().agenda_add_to(),
        false,
        form.on_project,
    );
    let submit = primary(form.action, form.on_submit);

    let content: Element<'a, Message> = if form.single_row {
        row![input, projects, submit]
            .spacing(6)
            .align_y(iced::Center)
            .into()
    } else {
        column![
            input,
            row![container(projects).width(Fill).clip(true), submit]
                .spacing(6)
                .align_y(iced::Center)
        ]
        .spacing(6)
        .into()
    };
    match form.error {
        Some(error) => column![content, error_text(error)].spacing(6).into(),
        None => content,
    }
}

fn quick_add<'a>(panel: AgendaPanel<'a>) -> Element<'a, Message> {
    let s = strings();
    let projects = quick_add_projects(panel.workspace);
    let ids: Vec<ProyectoId> = projects.iter().map(|(id, _)| *id).collect();
    quick_add_form(QuickAdd {
        target: panel.state.quick_add_target(panel.active_project, &ids),
        projects,
        placeholder: s.agenda_quick_add_placeholder(),
        draft: panel.state.quick_title(),
        input_id: panel.quick_input_id,
        error: panel.state.quick_error(),
        action: s.agenda_quick_add(),
        single_row: panel.viewport.fits(QUICK_ADD_ROW_WIDTH),
        on_input: Message::AgendaQuickTitleChanged,
        on_project: Message::SetAgendaQuickProject,
        on_submit: Message::AgendaQuickAdd,
    })
}

// --- Groups --------------------------------------------------------------

fn agenda_group<'a>(group: AgendaGroup<'a>, panel: AgendaPanel<'a>) -> Element<'a, Message> {
    let bucket = group.bucket;
    let overdue = bucket == AgendaBucket::Overdue;
    let collapsed = panel.state.is_collapsed(bucket);
    let count = group.citas.len() + group.items.len();
    let ink = if overdue { danger() } else { text_color() };

    let header = button(
        row![
            label(if collapsed { "▸" } else { "▾" }, META, muted()),
            strong(strings().agenda_bucket(bucket), BODY, ink),
            caption(count.to_string()),
        ]
        .spacing(8)
        .align_y(iced::Center),
    )
    .padding([4, 8])
    .on_press(Message::ToggleAgendaGroup(bucket))
    .style(|_, status| ghost_button(Color::TRANSPARENT, RADIUS_CONTROL, status));

    let mut section = column![header].spacing(2).width(Fill);
    if !collapsed {
        for cita in group.citas {
            section = section.push(agenda_cita_row(cita, panel.today));
        }
        for item in group.items {
            section = section.push(agenda_row(item, panel));
        }
    }
    // One red line is enough to say "overdue"; the rows stay calm. The other
    // groups keep its space so that every row starts at the same place.
    let line = if overdue {
        danger()
    } else {
        Color::TRANSPARENT
    };
    row![bar(line, Fill), section]
        .spacing(6)
        .height(Length::Shrink)
        .into()
}

/// Project name with its colour. Pressing it opens the project.
pub(super) fn project_meta<'a>(
    name: &'a str,
    icon: Option<&'a str>,
    color: AccentColor,
    message: Message,
) -> Meta<'a> {
    let text = match icon {
        Some(icon) => format!("{icon} {name}"),
        None => name.to_owned(),
    };
    Meta::new(text).marked(accent_swatch(color)).linked(message)
}

fn agenda_row<'a>(item: AgendaItem<'a>, panel: AgendaPanel<'a>) -> Element<'a, Message> {
    let s = strings();
    let id = item.tarea.id();
    let mut meta = vec![project_meta(
        item.project_name,
        item.project_icon,
        item.project_color,
        Message::OpenAgendaProject(item.project_id, item.tarea.board()),
    )];
    let due = match item.bucket {
        // The header of these groups already says the date.
        AgendaBucket::Today | AgendaBucket::Tomorrow => Due::Hidden,
        _ => Due::of(item.completed),
    };
    meta.extend(task_meta(item.tarea, panel.today, due));

    let reschedule = quick_reschedule_for(item.bucket, item.completed).map(|target| {
        let name = match target {
            RescheduleTarget::Today => s.today(),
            RescheduleTarget::Tomorrow => s.tomorrow(),
        };
        (
            format!("→ {name}"),
            Message::RescheduleAgendaTask(id, target),
        )
    });
    let mut trailing = None;
    let mut actions = Vec::new();
    match reschedule {
        // Moving overdue work to today is the point of that list, so the
        // button does not wait for the pointer.
        Some((name, message)) if item.bucket == AgendaBucket::Overdue => {
            trailing = Some(outline(name, message).padding([4, 10]).into());
        }
        Some((name, message)) => {
            actions.push(quiet(name, text_color(), message).padding([4, 8]).into());
            actions.push(edit_action(id));
        }
        None => actions.push(edit_action(id)),
    }

    task_row(TaskRow {
        tarea: item.tarea,
        completed: item.completed,
        highlighted: panel.highlighted == Some(id),
        motion: panel.motion,
        on_toggle: Message::ToggleAgendaTask(id),
        meta,
        trailing,
        actions,
    })
}

/// Colour of an appointment: its own, else the one of its project.
pub(super) fn cita_tint(cita: &Cita, project_color: Option<AccentColor>) -> Color {
    let own = Some(cita.color()).filter(|color| !color.is_default());
    accent_swatch(own.or(project_color).unwrap_or(cita.color()))
}

/// Appointment row used by Agenda and Calendar: hours, colour bar, details.
/// `date` is the repetition that the row stands for and `lead` goes before the
/// location and the project.
pub(super) fn cita_row<'a>(
    cita: &'a Cita,
    date: &str,
    project: Option<(&'a str, AccentColor)>,
    lead: Option<Meta<'a>>,
) -> Element<'a, Message> {
    let id = cita.id();
    let edit = Message::OpenEditCita(id, date.to_owned());
    let mut meta: Vec<Meta<'a>> = lead.into_iter().collect();
    let recurrence = cita.schedule().recurrence;
    if recurrence.is_recurring() {
        meta.push(Meta::new(format!("↻ {}", strings().recurrence(recurrence))));
    }
    if !cita.location().is_empty() {
        meta.push(Meta::new(cita.location()));
    }
    if let Some((name, color)) = project {
        meta.push(Meta::new(name).marked(accent_swatch(color)));
    }
    let mut details = column![linked_title(cita.title(), false, BODY, edit.clone())]
        .spacing(3)
        .width(Fill);
    if !meta.is_empty() {
        details = details.push(meta_line(meta));
    }

    let hours = column![
        strong(cita.start_time().to_string(), CONTROL, text_color()),
        label(cita.end_time().to_string(), META, subtle()),
    ]
    .width(Length::Fixed(scaled(HOUR_COLUMN)));
    let tint = cita_tint(cita, project.map(|(_, color)| color));
    let base = container(
        row![hours, bar(tint, scaled(32.0)), details]
            .spacing(10)
            .align_y(iced::Center),
    )
    .width(Fill)
    .padding([6, 11]);

    with_hover_actions(
        base,
        vec![
            icon_button("✎", muted(), edit).into(),
            icon_button(
                "×",
                danger(),
                Message::DeleteCitaDirect(id, date.to_owned()),
            )
            .into(),
        ],
        false,
    )
}

fn agenda_cita_row<'a>(item: AgendaCita<'a>, today: &str) -> Element<'a, Message> {
    let date = matches!(item.bucket, AgendaBucket::ThisWeek | AgendaBucket::Later)
        .then(|| Meta::new(strings().short_date(&item.date, today)));
    let project = item.project_name.zip(item.project_color);
    cita_row(item.cita, &item.date, project, date)
}
