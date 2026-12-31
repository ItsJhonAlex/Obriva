//! What an assistant can do with a workspace, written once for the running app
//! and for the MCP server that works on the database while the app is closed.
//!
//! Nothing here touches the disk or the screen. [`execute`] never changes the
//! workspace it receives: it returns the changed copy only when every part of
//! the operation succeeded.

mod change;
mod confirm;
mod error;
mod query;
mod request;
mod target;
#[cfg(test)]
mod tests;

pub use error::{ErrorCode, OpError};
pub use request::*;
pub use target::Target;

use serde_json::Value;
use taskflow_core::Workspace;

#[derive(Debug, Clone, PartialEq)]
pub enum Outcome {
    /// Nothing to save: a query, a deletion that still needs its confirmation,
    /// or a change that was already in place.
    Answer(Value),
    Changed {
        workspace: Box<Workspace>,
        result: Value,
    },
}

/// Runs `operation` as of `today` (`YYYY-MM-DD`).
///
/// When it returns [`Outcome::Changed`] for an operation that
/// [deletes](Operation::deletes), back up the previous workspace before saving
/// the new one.
pub fn execute(ws: &Workspace, operation: &Operation, today: &str) -> Result<Outcome, OpError> {
    use Operation as Op;

    match operation {
        Op::GetOverview => Ok(Outcome::Answer(query::overview(ws, today))),
        Op::ListTasks(r) => query::tasks(ws, r, today).map(Outcome::Answer),
        Op::GetTask(r) => query::task(ws, r).map(Outcome::Answer),
        Op::ListAppointments(r) => query::appointments(ws, r, today).map(Outcome::Answer),
        Op::Search(r) => query::search(ws, r).map(Outcome::Answer),

        Op::CreateSpace(r) => change(ws, |ws| change::create_space(ws, r)),
        Op::UpdateSpace(r) => change(ws, |ws| change::update_space(ws, r)),
        Op::DeleteSpace(r) => match confirm::space(ws, r)? {
            Some(summary) => Ok(Outcome::Answer(summary)),
            None => change(ws, |ws| change::delete_space(ws, r)),
        },
        Op::CreateProject(r) => change(ws, |ws| change::create_project(ws, r)),
        Op::UpdateProject(r) => change(ws, |ws| change::update_project(ws, r)),
        Op::DeleteProject(r) => match confirm::project(ws, r)? {
            Some(summary) => Ok(Outcome::Answer(summary)),
            None => change(ws, |ws| change::delete_project(ws, r)),
        },
        Op::CreateColumn(r) => change(ws, |ws| change::create_column(ws, r)),
        Op::UpdateColumn(r) => change(ws, |ws| change::update_column(ws, r, today)),
        Op::DeleteColumn(r) => change(ws, |ws| change::delete_column(ws, r)),

        Op::CreateTask(r) => change(ws, |ws| change::create_task(ws, r)),
        Op::UpdateTask(r) => change(ws, |ws| change::update_task(ws, r)),
        Op::CompleteTask(r) => change(ws, |ws| change::complete_task(ws, r, today)),
        Op::MoveTask(r) => change(ws, |ws| change::move_task(ws, r, today)),
        Op::DeleteTask(r) => change(ws, |ws| change::delete_task(ws, r)),
        Op::AddSubtask(r) => change(ws, |ws| change::add_subtask(ws, r)),
        Op::UpdateSubtask(r) => change(ws, |ws| change::update_subtask(ws, r)),
        Op::DeleteSubtask(r) => change(ws, |ws| change::delete_subtask(ws, r)),

        Op::CreateAppointment(r) => change(ws, |ws| change::create_appointment(ws, r)),
        Op::UpdateAppointment(r) => change(ws, |ws| change::update_appointment(ws, r)),
        Op::DeleteAppointment(r) => change(ws, |ws| change::delete_appointment(ws, r)),
    }
}

/// Adds to the summary of a space deletion the appointments that could not be
/// read, which the workspace does not know about.
pub fn warn_about_unreadable_appointments(
    operation: &Operation,
    answer: &mut Value,
    unreadable: usize,
) {
    if matches!(operation, Operation::DeleteSpace(_))
        && unreadable > 0
        && let Some(answer) = answer.as_object_mut()
    {
        answer.insert(
            "unreadable_appointments".to_owned(),
            serde_json::json!({
                "count_in_all_spaces": unreadable,
                "message": "Obriva cannot read these appointments, so they are not listed \
                            here and the backup will not include them. Those of this space \
                            would be lost too. Tell the user.",
            }),
        );
    }
}

/// Works on a copy, so an operation that fails halfway leaves nothing behind.
fn change(
    ws: &Workspace,
    apply: impl FnOnce(&mut Workspace) -> Result<Value, OpError>,
) -> Result<Outcome, OpError> {
    let mut next = ws.clone();
    let result = apply(&mut next)?;
    Ok(if next == *ws {
        Outcome::Answer(result)
    } else {
        Outcome::Changed {
            workspace: Box::new(next),
            result,
        }
    })
}
