//! Deleting a space or a project takes two calls: the first one says what would
//! be lost and gives a code, the second one needs that code.
//!
//! The code comes from the content itself, so it is not stored anywhere and
//! stops working when something in that content changes. It is not a secret: it
//! makes the assistant see the summary, not ask the user.

use serde_json::{Value, json};
use taskflow_core::{Cita, Tarea, Workspace};

use crate::error::{ErrorCode, OpError};
use crate::query::{find_project, find_space};
use crate::request::{DeleteProject, DeleteSpace};

/// The counts are always complete; the titles are only a sample.
const TITLES_SHOWN: usize = 50;

/// `Some(summary)` when the code is missing, `None` when it is right.
pub(crate) fn space(ws: &Workspace, r: &DeleteSpace) -> Result<Option<Value>, OpError> {
    let space = find_space(ws, r.space_id)?;
    let projects = ws.proyectos_of(space.id());
    let columns: Vec<_> = projects
        .iter()
        .flat_map(|project| ws.kanban_columns_of(project.id()))
        .collect();
    let tasks: Vec<_> = projects
        .iter()
        .flat_map(|project| ws.tareas_of(project.id()))
        .collect();
    let appointments = ws.citas_of_entorno(space.id());

    let code = code_of(&format!(
        "{:?}",
        (space, &projects, &columns, &tasks, &appointments)
    ));
    check(r.confirmation.as_deref(), &code, || {
        let names = projects.iter().map(|project| project.name());
        json!({
            "type": "space",
            "id": space.id().get(),
            "name": space.name(),
            "projects": titles(names),
            "tasks": task_titles(ws, &tasks),
            "appointments": appointment_titles(&appointments),
        })
    })
}

/// `Some(summary)` when the code is missing, `None` when it is right.
pub(crate) fn project(ws: &Workspace, r: &DeleteProject) -> Result<Option<Value>, OpError> {
    let project = find_project(ws, r.project_id)?;
    let columns = ws.kanban_columns_of(project.id());
    let tasks = ws.tareas_of(project.id());
    let appointments: Vec<_> = ws
        .citas()
        .iter()
        .filter(|cita| cita.proyecto_id() == Some(project.id()))
        .collect();

    let code = code_of(&format!("{:?}", (project, &columns, &tasks, &appointments)));
    check(r.confirmation.as_deref(), &code, || {
        json!({
            "type": "project",
            "id": project.id().get(),
            "name": project.name(),
            "tasks": task_titles(ws, &tasks),
            "appointments_kept_without_project": appointment_titles(&appointments),
        })
    })
}

fn check(
    given: Option<&str>,
    code: &str,
    summary: impl FnOnce() -> Value,
) -> Result<Option<Value>, OpError> {
    match given.map(str::trim) {
        Some(given) if given == code => Ok(None),
        Some(_) => Err(OpError {
            code: ErrorCode::ConfirmationRejected,
            message: "The confirmation code is wrong, or something changed since it was given. \
                      Nothing was deleted. Call the tool again without confirmation to see what \
                      would be lost now."
                .to_owned(),
        }),
        None => Ok(Some(json!({
            "confirmation_required": true,
            "message": "Nothing was deleted yet. Tell the user what would be lost and ask before \
                        continuing. To delete it, call the tool again with this confirmation.",
            "confirmation": code,
            "would_delete": summary(),
        }))),
    }
}

fn titles<'a>(all: impl ExactSizeIterator<Item = &'a str>) -> Value {
    let count = all.len();
    let shown: Vec<&str> = all.take(TITLES_SHOWN).collect();
    json!({ "count": count, "titles": shown })
}

/// Open tasks go first: losing them matters more.
fn task_titles(ws: &Workspace, tasks: &[&Tarea]) -> Value {
    let (completed, mut ordered): (Vec<&Tarea>, Vec<&Tarea>) =
        tasks.iter().partition(|task| ws.is_tarea_completed(task));
    let open = ordered.len();
    ordered.extend(completed);
    let mut value = titles(ordered.iter().map(|task| task.title()));
    value["open"] = json!(open);
    value
}

fn appointment_titles(appointments: &[&Cita]) -> Value {
    titles(appointments.iter().map(|cita| cita.title()))
}

/// FNV-1a. Unlike the hasher of the standard library, it gives the same result
/// in every build.
fn code_of(content: &str) -> String {
    let hash = content
        .bytes()
        .fold(0xcbf2_9ce4_8422_2325_u64, |hash, byte| {
            (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
        });
    format!("{hash:016x}")
}
