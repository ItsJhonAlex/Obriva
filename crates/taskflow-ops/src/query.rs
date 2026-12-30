//! Read-only tools, and the JSON that describes each kind of item.

use std::cmp::Reverse;

use serde_json::{Value, json};
use taskflow_core::{
    Cita, CitaId, DueStatus, Entorno, EntornoId, KanbanColumnDef, KanbanColumnId, Proyecto,
    ProyectoId, SearchTarget, Tarea, TareaId, TaskFilter, Workspace, add_days, is_valid_iso_date,
    normalize_tags, parse_iso_date, weekday_from_ymd,
};

use crate::error::{OpError, invalid, not_found};
use crate::request::{Due, GetTask, ListAppointments, ListTasks, Search, TaskStatus};

const DEFAULT_LIMIT: u32 = 100;
const MAX_LIMIT: u32 = 500;
const MAX_DAYS: i64 = 366;
/// Same order as `weekday_from_ymd`.
const WEEKDAYS: [&str; 7] = [
    "Monday",
    "Tuesday",
    "Wednesday",
    "Thursday",
    "Friday",
    "Saturday",
    "Sunday",
];

fn limit_of(limit: Option<u32>) -> usize {
    limit.unwrap_or(DEFAULT_LIMIT).clamp(1, MAX_LIMIT) as usize
}

pub(crate) fn find_space(ws: &Workspace, id: u64) -> Result<&Entorno, OpError> {
    ws.entorno(EntornoId::new(id))
        .ok_or_else(|| not_found("space", id))
}

pub(crate) fn find_project(ws: &Workspace, id: u64) -> Result<&Proyecto, OpError> {
    ws.proyecto(ProyectoId::new(id))
        .ok_or_else(|| not_found("project", id))
}

pub(crate) fn find_column(ws: &Workspace, id: u64) -> Result<&KanbanColumnDef, OpError> {
    ws.kanban_column(KanbanColumnId::new(id))
        .ok_or_else(|| not_found("column", id))
}

pub(crate) fn find_task(ws: &Workspace, id: u64) -> Result<&Tarea, OpError> {
    ws.tarea(TareaId::new(id))
        .ok_or_else(|| not_found("task", id))
}

pub(crate) fn find_appointment(ws: &Workspace, id: u64) -> Result<&Cita, OpError> {
    ws.cita(CitaId::new(id))
        .ok_or_else(|| not_found("appointment", id))
}

/// Every card of a column, archived ones included.
pub(crate) fn cards_of(ws: &Workspace, id: KanbanColumnId) -> impl Iterator<Item = &Tarea> {
    ws.tareas()
        .iter()
        .filter(move |tarea| tarea.column_id() == Some(id))
}

pub(crate) fn space_json(space: &Entorno) -> Value {
    json!({
        "id": space.id().get(),
        "name": space.name(),
        "color": space.color().as_key(),
        "icon": space.icon(),
    })
}

pub(crate) fn project_json(ws: &Workspace, project: &Proyecto) -> Value {
    let tasks = ws.tareas_of(project.id());
    let completed = tasks
        .iter()
        .filter(|tarea| ws.is_tarea_completed(tarea))
        .count();
    let columns: Vec<Value> = ws
        .kanban_columns_of(project.id())
        .into_iter()
        .map(|column| column_json(ws, column))
        .collect();
    json!({
        "id": project.id().get(),
        "space_id": project.entorno_id().get(),
        "name": project.name(),
        "board": project.board().as_key(),
        "color": project.color().as_key(),
        "icon": project.icon(),
        "archived": project.is_archived(),
        "open_tasks": tasks.len() - completed,
        "completed_tasks": completed,
        "columns": columns,
    })
}

pub(crate) fn column_json(ws: &Workspace, column: &KanbanColumnDef) -> Value {
    let cards = cards_of(ws, column.id()).filter(|tarea| !tarea.is_archived());
    json!({
        "id": column.id().get(),
        "name": column.name(),
        "position": column.position(),
        "done": column.is_done(),
        "limit": column.limit(),
        "tasks": cards.count(),
    })
}

/// What a list shows of a task.
fn task_row(ws: &Workspace, task: &Tarea) -> Value {
    let column = task.column_id().and_then(|id| ws.kanban_column(id));
    json!({
        "id": task.id().get(),
        "title": task.title(),
        "project_id": task.proyecto_id().get(),
        "project": ws.proyecto(task.proyecto_id()).map(Proyecto::name),
        "board": task.board().as_key(),
        "column_id": column.map(|column| column.id().get()),
        "column": column.map(KanbanColumnDef::name),
        "completed": ws.is_tarea_completed(task),
        "due_date": task.due_date(),
        "priority": task.priority().as_key(),
        "tags": task.tags(),
        "recurrence": task.recurrence().key(),
        "has_notes": !task.notes().is_empty(),
        "subtasks_done": task.subtask_progress().map_or(0, |(done, _)| done),
        "subtasks_total": task.subtareas().len(),
        "archived": task.is_archived(),
    })
}

pub(crate) fn task_json(ws: &Workspace, task: &Tarea) -> Value {
    let subtasks: Vec<Value> = task
        .subtareas()
        .iter()
        .map(|sub| json!({ "id": sub.id().get(), "title": sub.title(), "done": sub.done() }))
        .collect();
    let mut value = task_row(ws, task);
    value["notes"] = json!(task.notes());
    value["subtasks"] = json!(subtasks);
    value["completed_on"] = json!(task.completed_on());
    value
}

/// An appointment as it takes place on `date`.
pub(crate) fn appointment_json(ws: &Workspace, cita: &Cita, date: &str) -> Value {
    json!({
        "id": cita.id().get(),
        "title": cita.title(),
        "date": date,
        "start_time": cita.start_time().format(),
        "end_time": cita.end_time().format(),
        "space_id": cita.entorno_id().get(),
        "space": ws.entorno(cita.entorno_id()).map(Entorno::name),
        "project_id": cita.proyecto_id().map(ProyectoId::get),
        "project": cita.proyecto_id().and_then(|id| ws.proyecto(id)).map(Proyecto::name),
        "location": cita.location(),
        "notes": cita.notes(),
        "color": cita.color().as_key(),
        "recurrence": cita.recurrence().key(),
        "until": cita.until(),
        "reminder_minutes": cita.reminder(),
    })
}

pub(crate) fn overview(ws: &Workspace, today: &str) -> Value {
    let spaces: Vec<Value> = ws
        .entornos()
        .iter()
        .map(|space| {
            let projects: Vec<Value> = ws
                .proyectos_of(space.id())
                .into_iter()
                .map(|project| project_json(ws, project))
                .collect();
            let mut value = space_json(space);
            value["appointments"] = json!(ws.citas_of_entorno(space.id()).len());
            value["projects"] = json!(projects);
            value
        })
        .collect();
    let completed = ws
        .tareas()
        .iter()
        .filter(|tarea| ws.is_tarea_completed(tarea))
        .count();
    let weekday = parse_iso_date(today)
        .map(|(year, month, day)| WEEKDAYS[weekday_from_ymd(year, month, day) as usize % 7]);
    json!({
        "today": today,
        "weekday": weekday,
        "totals": {
            "spaces": ws.entornos().len(),
            "projects": ws.proyectos().len(),
            "open_tasks": ws.tareas().len() - completed,
            "completed_tasks": completed,
            "appointments": ws.citas().len(),
        },
        "spaces": spaces,
    })
}

pub(crate) fn tasks(ws: &Workspace, r: &ListTasks, today: &str) -> Result<Value, OpError> {
    let space = r.space_id.map(|id| find_space(ws, id)).transpose()?;
    let project = r.project_id.map(|id| find_project(ws, id)).transpose()?;
    let column = r.column_id.map(|id| find_column(ws, id)).transpose()?;
    let archived = r.archived.unwrap_or(false);
    // Only completed tasks can be archived, so "open" would find nothing.
    let status = r.status.unwrap_or(if archived {
        TaskStatus::All
    } else {
        TaskStatus::Open
    });
    let filter = TaskFilter {
        priority: r.priority.map(Into::into),
        // Accepts "#work" too.
        tag: normalize_tags(r.tag.as_slice()).into_iter().next(),
        ..TaskFilter::default()
    };
    let one_board = project.is_some() || column.is_some();

    let mut found: Vec<&Tarea> = ws
        .tareas()
        .iter()
        .filter(|task| {
            let Some(owner) = ws.proyecto(task.proyecto_id()) else {
                return false;
            };
            // Naming an archived project is asking for its tasks.
            let hidden = task.is_archived() || (owner.is_archived() && !one_board);
            let completed = ws.is_tarea_completed(task);
            hidden == archived
                && space.is_none_or(|space| owner.entorno_id() == space.id())
                && project.is_none_or(|project| owner.id() == project.id())
                && column.is_none_or(|column| task.column_id() == Some(column.id()))
                && match status {
                    TaskStatus::Open => !completed,
                    TaskStatus::Completed => completed,
                    TaskStatus::All => true,
                }
                && r.due.is_none_or(|due| is_due(task, due, today))
                && filter.matches(task, today)
        })
        .collect();
    // On one board the order is the one the user sees.
    if !one_board {
        found.sort_by_key(|task| {
            (
                ws.is_tarea_completed(task),
                task.due_date().is_none(),
                task.due_date().map(str::to_owned),
                Reverse(task.priority()),
            )
        });
    }

    let rows: Vec<Value> = found
        .iter()
        .take(limit_of(r.limit))
        .map(|task| task_row(ws, task))
        .collect();
    Ok(json!({ "total": found.len(), "returned": rows.len(), "tasks": rows }))
}

fn is_due(task: &Tarea, due: Due, today: &str) -> bool {
    let status = task.due_status(today);
    match due {
        Due::Overdue => status == DueStatus::Overdue,
        Due::Today => status == DueStatus::Today,
        Due::Upcoming => status == DueStatus::Upcoming,
        Due::Scheduled => status != DueStatus::None,
        Due::Unscheduled => status == DueStatus::None,
    }
}

pub(crate) fn task(ws: &Workspace, r: &GetTask) -> Result<Value, OpError> {
    let task = find_task(ws, r.task_id)?;
    Ok(json!({ "task": task_json(ws, task) }))
}

pub(crate) fn appointments(
    ws: &Workspace,
    r: &ListAppointments,
    today: &str,
) -> Result<Value, OpError> {
    let space = r.space_id.map(|id| find_space(ws, id)).transpose()?;
    let project = r.project_id.map(|id| find_project(ws, id)).transpose()?;
    let from = r.from.as_deref().map_or(today, str::trim);
    if !is_valid_iso_date(from) {
        return Err(invalid("from must be a real date written as YYYY-MM-DD."));
    }
    let to = match r.to.as_deref() {
        Some(to) => to.trim().to_owned(),
        None => add_days(from, 6).unwrap_or_else(|| from.to_owned()),
    };
    if !is_valid_iso_date(&to) || to.as_str() < from {
        return Err(invalid(
            "to must be a real date written as YYYY-MM-DD, not earlier than from.",
        ));
    }
    if add_days(from, MAX_DAYS).is_some_and(|last| to > last) {
        return Err(invalid(
            "The range is longer than a year. Ask for a shorter one.",
        ));
    }

    let mut found: Vec<(String, &Cita)> = ws
        .citas()
        .iter()
        .filter(|cita| {
            space.is_none_or(|space| cita.entorno_id() == space.id())
                && project.is_none_or(|project| cita.proyecto_id() == Some(project.id()))
        })
        .flat_map(|cita| {
            cita.occurrences_between(from, &to)
                .into_iter()
                .map(move |date| (date, cita))
        })
        .collect();
    found.sort_by(|(a_date, a), (b_date, b)| {
        (a_date, a.start_time(), a.end_time(), a.id()).cmp(&(
            b_date,
            b.start_time(),
            b.end_time(),
            b.id(),
        ))
    });

    let rows: Vec<Value> = found
        .iter()
        .take(limit_of(r.limit))
        .map(|(date, cita)| appointment_json(ws, cita, date))
        .collect();
    Ok(json!({
        "from": from,
        "to": to,
        "total": found.len(),
        "returned": rows.len(),
        "appointments": rows,
    }))
}

pub(crate) fn search(ws: &Workspace, r: &Search) -> Result<Value, OpError> {
    if r.query.trim().is_empty() {
        return Err(invalid("query cannot be empty."));
    }
    let hits = ws.search(&r.query, usize::MAX);
    let rows: Vec<Value> = hits
        .iter()
        .take(limit_of(r.limit))
        .map(|hit| {
            let (kind, id) = match hit.target {
                SearchTarget::Entorno(id) => ("space", id.get()),
                SearchTarget::Proyecto(id) => ("project", id.get()),
                SearchTarget::Tarea(id) => ("task", id.get()),
                SearchTarget::Cita(id) => ("appointment", id.get()),
            };
            json!({
                "type": kind,
                "id": id,
                "title": hit.title,
                "in": hit.context,
                "date": hit.date,
                "completed": hit.completed,
                "archived": hit.archived,
            })
        })
        .collect();
    Ok(json!({ "total": hits.len(), "returned": rows.len(), "results": rows }))
}
