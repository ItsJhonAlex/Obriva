//! Tools that create, edit, move and delete. Each one receives a copy of the
//! workspace that is thrown away if it fails, so it can stop at any point.

use serde_json::{Value, json};
use taskflow_core::{
    AccentColor, Cita, CitaDetails, CitaSchedule, KanbanColumn, KanbanColumnId,
    MAX_REMINDER_MINUTES, Priority, Recurrence, SubtareaId, Tarea, TareaDetails, TareaId,
    TaskBoard, Workspace,
};

use crate::error::{OpError, invalid, not_found};
use crate::query::{
    appointment_json, cards_of, column_json, find_appointment, find_column, find_project,
    find_space, find_task, project_json, space_json, task_json,
};
use crate::request::*;

pub(crate) fn create_space(ws: &mut Workspace, r: &CreateSpace) -> Result<Value, OpError> {
    let id = ws.create_entorno(&r.name)?;
    let color = r.color.map_or(AccentColor::Default, Into::into);
    ws.set_entorno_appearance(id, color, r.icon.clone())?;
    space_result(ws, id.get())
}

pub(crate) fn update_space(ws: &mut Workspace, r: &UpdateSpace) -> Result<Value, OpError> {
    let space = find_space(ws, r.space_id)?;
    let id = space.id();
    let color = r.color.map_or(space.color(), Into::into);
    let icon = match &r.icon {
        Some(icon) => icon.clone(),
        None => space.icon().map(str::to_owned),
    };
    if let Some(name) = &r.name {
        ws.rename_entorno(id, name)?;
    }
    ws.set_entorno_appearance(id, color, icon)?;
    space_result(ws, r.space_id)
}

fn space_result(ws: &Workspace, id: u64) -> Result<Value, OpError> {
    Ok(json!({ "space": space_json(find_space(ws, id)?) }))
}

/// Only after `confirm::space`.
pub(crate) fn delete_space(ws: &mut Workspace, r: &DeleteSpace) -> Result<Value, OpError> {
    let space = find_space(ws, r.space_id)?;
    let (id, name) = (space.id(), space.name().to_owned());
    ws.delete_entorno(id)?;
    Ok(deleted("space", r.space_id, &name))
}

fn deleted(kind: &str, id: u64, title: &str) -> Value {
    json!({ "deleted": { "type": kind, "id": id, "title": title } })
}

pub(crate) fn create_project(ws: &mut Workspace, r: &CreateProject) -> Result<Value, OpError> {
    let space = find_space(ws, r.space_id)?.id();
    let id = ws.create_proyecto(space, &r.name)?;
    if let Some(board) = r.board {
        ws.set_proyecto_board(id, board.into())?;
    }
    let color = r.color.map_or(AccentColor::Default, Into::into);
    ws.set_proyecto_appearance(id, color, r.icon.clone())?;
    project_result(ws, id.get())
}

pub(crate) fn update_project(ws: &mut Workspace, r: &UpdateProject) -> Result<Value, OpError> {
    let project = find_project(ws, r.project_id)?;
    let id = project.id();
    let color = r.color.map_or(project.color(), Into::into);
    let icon = match &r.icon {
        Some(icon) => icon.clone(),
        None => project.icon().map(str::to_owned),
    };
    if let Some(name) = &r.name {
        ws.rename_proyecto(id, name)?;
    }
    if let Some(board) = r.board {
        ws.set_proyecto_board(id, board.into())?;
    }
    if let Some(archived) = r.archived {
        ws.set_proyecto_archived(id, archived)?;
    }
    ws.set_proyecto_appearance(id, color, icon)?;
    project_result(ws, r.project_id)
}

fn project_result(ws: &Workspace, id: u64) -> Result<Value, OpError> {
    Ok(json!({ "project": project_json(ws, find_project(ws, id)?) }))
}

/// Only after `confirm::project`.
pub(crate) fn delete_project(ws: &mut Workspace, r: &DeleteProject) -> Result<Value, OpError> {
    let project = find_project(ws, r.project_id)?;
    let (id, name) = (project.id(), project.name().to_owned());
    ws.delete_proyecto(id)?;
    Ok(deleted("project", r.project_id, &name))
}

pub(crate) fn create_column(ws: &mut Workspace, r: &CreateColumn) -> Result<Value, OpError> {
    let project = find_project(ws, r.project_id)?.id();
    let id = ws.add_kanban_column(project, &r.name, r.done.unwrap_or(false))?;
    ws.set_kanban_column_limit(id, r.limit)?;
    if let Some(position) = r.position {
        place_column(ws, id, position)?;
    }
    column_result(ws, id.get())
}

pub(crate) fn update_column(
    ws: &mut Workspace,
    r: &UpdateColumn,
    today: &str,
) -> Result<Value, OpError> {
    let column = find_column(ws, r.column_id)?;
    let (id, was_done) = (column.id(), column.is_done());
    if let Some(name) = &r.name {
        ws.rename_kanban_column(id, name)?;
    }
    if let Some(done) = r.done.filter(|done| *done != was_done) {
        ws.set_kanban_column_done_on(id, done, today)?;
    }
    if let Some(limit) = r.limit {
        ws.set_kanban_column_limit(id, limit)?;
    }
    if let Some(position) = r.position {
        place_column(ws, id, position)?;
    }
    column_result(ws, r.column_id)
}

/// The domain stops at the last place, so a position past the end is that one.
fn place_column(ws: &mut Workspace, id: KanbanColumnId, position: u32) -> Result<(), OpError> {
    let current = find_column(ws, id.get())?.position();
    let wanted = (position as usize).min(ws.kanban_columns().len());
    ws.move_kanban_column(id, wanted as isize - current as isize)?;
    Ok(())
}

fn column_result(ws: &Workspace, id: u64) -> Result<Value, OpError> {
    let column = find_column(ws, id)?;
    let mut value = column_json(ws, column);
    value["project_id"] = json!(column.proyecto_id().get());
    Ok(json!({ "column": value }))
}

pub(crate) fn delete_column(ws: &mut Workspace, r: &DeleteColumn) -> Result<Value, OpError> {
    let column = find_column(ws, r.column_id)?;
    let (id, name) = (column.id(), column.name().to_owned());
    let moved: Vec<TareaId> = cards_of(ws, id).map(Tarea::id).collect();
    ws.delete_kanban_column(id)?;
    let moved_to = moved
        .first()
        .and_then(|task| ws.tarea(*task)?.column_id())
        .and_then(|column| ws.kanban_column(column))
        .map(|column| json!({ "id": column.id().get(), "name": column.name() }));
    let mut value = deleted("column", r.column_id, &name);
    value["moved_tasks"] = json!(moved.len());
    value["moved_to"] = json!(moved_to);
    Ok(value)
}

pub(crate) fn create_task(ws: &mut Workspace, r: &CreateTask) -> Result<Value, OpError> {
    let project = find_project(ws, r.project_id)?;
    let (project_id, board) = (project.id(), project.board());
    let id = match (board, r.column_id) {
        (TaskBoard::Checklist, None) => ws.create_tarea(project_id, &r.title)?,
        (TaskBoard::Kanban, None) => {
            ws.create_kanban_tarea(project_id, &r.title, KanbanColumn::Todo)?
        }
        // The card would be on a board the project does not show.
        (TaskBoard::Checklist, Some(_)) => {
            return Err(invalid(
                "This project shows a checklist, which has no columns. Leave out column_id.",
            ));
        }
        (TaskBoard::Kanban, Some(column)) => {
            let column = column_of(ws, column, r.project_id)?;
            ws.create_kanban_tarea_in_column(project_id, &r.title, column)?
        }
    };
    let details = TareaDetails {
        title: r.title.clone(),
        priority: r.priority.map_or(Priority::None, Into::into),
        due_date: r.due_date.clone(),
        notes: r.notes.clone().unwrap_or_default(),
        tags: r.tags.clone().unwrap_or_default(),
        recurrence: match &r.recurrence {
            Some(text) => parse_recurrence(text)?,
            None => Recurrence::None,
        },
    };
    ws.update_tarea(id, details)?;
    for title in r.subtasks.iter().flatten() {
        ws.create_subtarea(id, title)?;
    }
    task_result(ws, id.get())
}

/// A column of `project`, with a clear error when it is from another one.
fn column_of(ws: &Workspace, column: u64, project: u64) -> Result<KanbanColumnId, OpError> {
    let column = find_column(ws, column)?;
    let owner = column.proyecto_id().get();
    if owner == project {
        Ok(column.id())
    } else {
        Err(invalid(format!(
            "Column {} belongs to project {owner}, not to project {project}.",
            column.id().get()
        )))
    }
}

fn task_result(ws: &Workspace, id: u64) -> Result<Value, OpError> {
    Ok(json!({ "task": task_json(ws, find_task(ws, id)?) }))
}

pub(crate) fn update_task(ws: &mut Workspace, r: &UpdateTask) -> Result<Value, OpError> {
    let task = find_task(ws, r.task_id)?;
    let id = task.id();
    let current = TareaDetails {
        title: task.title().to_owned(),
        priority: task.priority(),
        due_date: task.due_date().map(str::to_owned),
        notes: task.notes().to_owned(),
        tags: task.tags().to_vec(),
        recurrence: task.recurrence(),
    };
    let mut details = current.clone();
    if let Some(title) = &r.title {
        details.title.clone_from(title);
    }
    if let Some(priority) = r.priority {
        details.priority = priority.into();
    }
    if let Some(due_date) = &r.due_date {
        details.due_date.clone_from(due_date);
    }
    if let Some(notes) = &r.notes {
        details.notes = notes.clone().unwrap_or_default();
    }
    if let Some(tags) = &r.tags {
        details.tags = tags.clone().unwrap_or_default();
    }
    if let Some(recurrence) = &r.recurrence {
        details.recurrence = match recurrence {
            Some(text) => parse_recurrence(text)?,
            None => Recurrence::None,
        };
    }
    if details != current {
        ws.update_tarea(id, details)?;
    }
    if let Some(archived) = r.archived {
        ws.set_tarea_archived(id, archived)?;
    }
    task_result(ws, r.task_id)
}

pub(crate) fn complete_task(
    ws: &mut Workspace,
    r: &CompleteTask,
    today: &str,
) -> Result<Value, OpError> {
    let task = find_task(ws, r.task_id)?;
    let id = task.id();
    let wanted = r.completed.unwrap_or(true);
    if task.is_archived() && !wanted {
        return Err(archived_error());
    }
    let mut next = None;
    if ws.is_tarea_completed(task) != wanted {
        next = ws.toggle_tarea_completion_on(id, today)?;
    }
    if ws.is_tarea_completed(find_task(ws, r.task_id)?) != wanted {
        return Err(invalid(if wanted {
            "This project has no column for completed cards. Mark one as done with update_column."
        } else {
            "Every column of this project is for completed cards. Create an open one first."
        }));
    }
    let mut value = task_result(ws, r.task_id)?;
    // The next repetition, when the task was a recurring one.
    if let Some(next) = next.and_then(|id| ws.tarea(id)) {
        value["next_task"] = task_json(ws, next);
    }
    Ok(value)
}

fn archived_error() -> OpError {
    invalid("The task is archived. Restore it first: call update_task with archived false.")
}

pub(crate) fn move_task(ws: &mut Workspace, r: &MoveTask, today: &str) -> Result<Value, OpError> {
    let task = find_task(ws, r.task_id)?;
    let id = task.id();
    if task.is_archived() {
        return Err(archived_error());
    }
    if r.project_id.is_none() && r.column_id.is_none() && r.position.is_none() {
        return Err(invalid("Send project_id, column_id or position."));
    }
    let project = r.project_id.unwrap_or(task.proyecto_id().get());
    let column = r
        .column_id
        .map(|column| column_of(ws, column, project))
        .transpose()?;

    let mut next = None;
    ws.move_tarea_to_proyecto_on(id, find_project(ws, project)?.id(), today)?;
    if let Some(column) = column {
        next = ws.move_kanban_tarea_to_column_on(id, column, today)?;
    }
    if let Some(position) = r.position {
        place_task(ws, id, position as usize, today)?;
    }
    let mut value = task_result(ws, r.task_id)?;
    if let Some(next) = next.and_then(|id| ws.tarea(id)) {
        value["next_task"] = task_json(ws, next);
    }
    Ok(value)
}

/// Within its column or checklist. A position past the end is the last one.
fn place_task(
    ws: &mut Workspace,
    id: TareaId,
    position: usize,
    today: &str,
) -> Result<(), OpError> {
    let task = find_task(ws, id.get())?;
    if let Some(column) = task.column_id() {
        ws.move_kanban_tarea_to_index_on(id, column, position, today)?;
        return Ok(());
    }
    let siblings = ws.tareas_of_board(task.proyecto_id(), task.board());
    let current = siblings.iter().position(|other| other.id() == id);
    if let Some(current) = current {
        let wanted = position.min(siblings.len() - 1);
        ws.move_tarea_order(id, wanted as isize - current as isize)?;
    }
    Ok(())
}

pub(crate) fn delete_task(ws: &mut Workspace, r: &DeleteTask) -> Result<Value, OpError> {
    let task = find_task(ws, r.task_id)?;
    let (id, title) = (task.id(), task.title().to_owned());
    ws.delete_tarea(id)?;
    Ok(deleted("task", r.task_id, &title))
}

pub(crate) fn add_subtask(ws: &mut Workspace, r: &AddSubtask) -> Result<Value, OpError> {
    let task = find_task(ws, r.task_id)?.id();
    ws.create_subtarea(task, &r.title)?;
    task_result(ws, r.task_id)
}

/// The subtask with its title and whether it is done.
fn find_subtask(ws: &Workspace, task: u64, id: u64) -> Result<(String, bool), OpError> {
    find_task(ws, task)?
        .subtareas()
        .iter()
        .find(|sub| sub.id().get() == id)
        .map(|sub| (sub.title().to_owned(), sub.done()))
        .ok_or_else(|| not_found("subtask", id))
}

pub(crate) fn update_subtask(ws: &mut Workspace, r: &UpdateSubtask) -> Result<Value, OpError> {
    let (_, was_done) = find_subtask(ws, r.task_id, r.subtask_id)?;
    let (task, id) = (TareaId::new(r.task_id), SubtareaId::new(r.subtask_id));
    if let Some(title) = &r.title {
        ws.rename_subtarea(task, id, title)?;
    }
    if r.done.is_some_and(|done| done != was_done) {
        ws.toggle_subtarea(task, id)?;
    }
    task_result(ws, r.task_id)
}

pub(crate) fn delete_subtask(ws: &mut Workspace, r: &DeleteSubtask) -> Result<Value, OpError> {
    let (title, _) = find_subtask(ws, r.task_id, r.subtask_id)?;
    ws.delete_subtarea(TareaId::new(r.task_id), SubtareaId::new(r.subtask_id))?;
    Ok(deleted("subtask", r.subtask_id, &title))
}

pub(crate) fn create_appointment(
    ws: &mut Workspace,
    r: &CreateAppointment,
) -> Result<Value, OpError> {
    let project = r.project_id.map(|id| find_project(ws, id)).transpose()?;
    let space = match (r.space_id, project) {
        (Some(id), _) => find_space(ws, id)?.id(),
        (None, Some(project)) => project.entorno_id(),
        (None, None) => return Err(invalid("Send space_id or project_id.")),
    };
    let details = CitaDetails {
        entorno_id: space,
        proyecto_id: project.map(|project| project.id()),
        title: r.title.clone(),
        date: r.date.clone(),
        start_time: r.start_time.clone(),
        end_time: r.end_time.clone(),
        location: r.location.clone().unwrap_or_default(),
        notes: r.notes.clone().unwrap_or_default(),
        color: r.color.map_or(AccentColor::Default, Into::into),
        schedule: CitaSchedule {
            recurrence: match &r.recurrence {
                Some(text) => parse_recurrence(text)?,
                None => Recurrence::None,
            },
            until: r.until.as_deref().map(|until| until.trim().to_owned()),
            reminder: r.reminder_minutes,
        },
    };
    check_schedule(&details.schedule, r.until.is_some())?;
    let id = ws.add_cita(details)?;
    appointment_result(ws, id.get())
}

/// The domain drops or shortens these; the assistant should know instead.
fn check_schedule(schedule: &CitaSchedule, until_sent: bool) -> Result<(), OpError> {
    if until_sent && schedule.until.is_some() && !schedule.recurrence.is_recurring() {
        return Err(invalid(
            "until only applies to an appointment that repeats. Send recurrence too.",
        ));
    }
    if schedule
        .reminder
        .is_some_and(|minutes| minutes > MAX_REMINDER_MINUTES)
    {
        return Err(invalid(format!(
            "reminder_minutes can be at most {MAX_REMINDER_MINUTES}, one week."
        )));
    }
    Ok(())
}

fn appointment_result(ws: &Workspace, id: u64) -> Result<Value, OpError> {
    let cita = find_appointment(ws, id)?;
    Ok(json!({ "appointment": appointment_json(ws, cita, cita.date()) }))
}

/// Which dates of an appointment an operation is about.
enum Scope<'a> {
    Whole,
    One(&'a str),
}

fn scope_of<'a>(
    cita: &Cita,
    occurrence: Option<&'a str>,
    series: Option<bool>,
) -> Result<Scope<'a>, OpError> {
    match (occurrence.map(str::trim), series.unwrap_or(false)) {
        (Some(_), true) => Err(invalid("Send occurrence or series, not both.")),
        (Some(date), false) if !cita.occurs_on(date) => Err(invalid(format!(
            "This appointment does not take place on {date:?}. Call list_appointments to see its \
             dates."
        ))),
        (Some(date), false) if cita.is_recurring() => Ok(Scope::One(date)),
        (None, false) if cita.is_recurring() => Err(invalid(
            "This appointment repeats. Send occurrence with one date, or series true for all of \
             them. Ask the user if it is not clear.",
        )),
        _ => Ok(Scope::Whole),
    }
}

pub(crate) fn update_appointment(
    ws: &mut Workspace,
    r: &UpdateAppointment,
) -> Result<Value, OpError> {
    let cita = find_appointment(ws, r.appointment_id)?;
    let (id, first_date) = (cita.id(), cita.date().to_owned());
    let scope = scope_of(cita, r.occurrence.as_deref(), r.series)?;
    let mut details = CitaDetails {
        entorno_id: cita.entorno_id(),
        proyecto_id: cita.proyecto_id(),
        title: cita.title().to_owned(),
        date: first_date.clone(),
        start_time: cita.start_time().format(),
        end_time: cita.end_time().format(),
        location: cita.location().to_owned(),
        notes: cita.notes().to_owned(),
        color: cita.color(),
        schedule: cita.schedule().clone(),
    };
    if let Scope::One(date) = scope {
        if r.recurrence.is_some() || r.until.is_some() {
            return Err(invalid(
                "recurrence and until belong to the whole series. Send series true instead of \
                 occurrence.",
            ));
        }
        details.date = date.to_owned();
        details.schedule.recurrence = Recurrence::None;
        details.schedule.until = None;
    }
    edit_details(ws, &mut details, r)?;

    match scope {
        Scope::Whole => {
            ws.update_cita_series(id, &first_date, details)?;
            appointment_result(ws, r.appointment_id)
        }
        Scope::One(date) => {
            let detached = ws.detach_cita_occurrence(id, date, details)?;
            let mut value = appointment_result(ws, detached.get())?;
            value["separated_from"] = json!(r.appointment_id);
            Ok(value)
        }
    }
}

fn edit_details(
    ws: &Workspace,
    details: &mut CitaDetails,
    r: &UpdateAppointment,
) -> Result<(), OpError> {
    if let Some(project) = r.project_id {
        let project = project.map(|id| find_project(ws, id)).transpose()?;
        details.proyecto_id = project.map(|project| project.id());
        if let Some(project) = project {
            details.entorno_id = project.entorno_id();
        }
    }
    // After the project: if both are sent and disagree, the domain says so.
    if let Some(space) = r.space_id {
        details.entorno_id = find_space(ws, space)?.id();
    }
    if let Some(title) = &r.title {
        details.title.clone_from(title);
    }
    if let Some(date) = &r.date {
        details.date = date.trim().to_owned();
    }
    if let Some(time) = &r.start_time {
        details.start_time.clone_from(time);
    }
    if let Some(time) = &r.end_time {
        details.end_time.clone_from(time);
    }
    if let Some(location) = &r.location {
        details.location = location.clone().unwrap_or_default();
    }
    if let Some(notes) = &r.notes {
        details.notes = notes.clone().unwrap_or_default();
    }
    if let Some(color) = r.color {
        details.color = color.into();
    }
    if let Some(recurrence) = &r.recurrence {
        details.schedule.recurrence = match recurrence {
            Some(text) => parse_recurrence(text)?,
            None => Recurrence::None,
        };
    }
    if let Some(until) = &r.until {
        details.schedule.until = until.as_deref().map(|until| until.trim().to_owned());
    }
    if let Some(reminder) = r.reminder_minutes {
        details.schedule.reminder = reminder;
    }
    check_schedule(&details.schedule, r.until.is_some())
}

pub(crate) fn delete_appointment(
    ws: &mut Workspace,
    r: &DeleteAppointment,
) -> Result<Value, OpError> {
    let cita = find_appointment(ws, r.appointment_id)?;
    let (id, title) = (cita.id(), cita.title().to_owned());
    let mut value = deleted("appointment", r.appointment_id, &title);
    match scope_of(cita, r.occurrence.as_deref(), r.series)? {
        Scope::Whole => ws.delete_cita(id)?,
        Scope::One(date) => {
            ws.exclude_cita_occurrence(id, date)?;
            value["deleted"]["date"] = json!(date);
        }
    }
    Ok(value)
}
