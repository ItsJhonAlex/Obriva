//! Errors an assistant can read. They are in English, like the tool names, and
//! say what to do next.

use serde::{Deserialize, Serialize};
use taskflow_core::{
    ArchiveTareaError, CitaError, CreateEntornoError, CreateProyectoError, CreateTareaError,
    DeleteEntornoError, DeleteProyectoError, DeleteTareaError, KanbanColumnError, MoveTareaError,
    SubtareaError, ToggleTareaError, UpdateTareaError,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ErrorCode {
    NotFound,
    Invalid,
    /// The confirmation code does not match what would be deleted now.
    ConfirmationRejected,
    /// The user has not allowed assistants in Settings.
    AccessOff,
    /// Obriva is using its data and cannot be reached.
    AppBusy,
    /// The data could not be read. Nothing was changed.
    DataUnavailable,
    /// The backup that precedes a deletion failed. Nothing was deleted.
    BackupFailed,
    SaveFailed,
    /// The user is working on that item in Obriva. Nothing was changed.
    BeingEdited,
    /// A change was sent to the open app and no answer came back.
    OutcomeUnknown,
    /// The open app and the server are different versions.
    ProtocolMismatch,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OpError {
    pub code: ErrorCode,
    pub message: String,
}

impl OpError {
    pub fn new(code: ErrorCode, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
        }
    }

    pub fn access_off() -> Self {
        Self::new(
            ErrorCode::AccessOff,
            "Obriva does not allow assistants yet. Ask the user to turn it on in the \
             Settings of Obriva.",
        )
    }

    pub fn backup_failed() -> Self {
        Self::new(
            ErrorCode::BackupFailed,
            "Nothing was deleted, because the backup that Obriva makes first \
             failed. Ask the user to check the disk and the backups folder.",
        )
    }

    pub fn save_failed() -> Self {
        Self::new(
            ErrorCode::SaveFailed,
            "The change could not be saved, so everything is as it was. Ask the user to check \
             the disk and try again.",
        )
    }

    /// `what` is the kind of item, such as "task".
    pub fn being_edited(what: &str) -> Self {
        Self::new(
            ErrorCode::BeingEdited,
            format!(
                "The user is working on that {what} in Obriva, so nothing was changed. Ask the \
                 user to finish or close it and try again."
            ),
        )
    }
}

impl std::fmt::Display for OpError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for OpError {}

pub(crate) fn invalid(message: impl Into<String>) -> OpError {
    OpError::new(ErrorCode::Invalid, message)
}

pub(crate) fn not_found(kind: &str, id: u64) -> OpError {
    let hint = match kind {
        "space" | "project" | "column" => "Call get_overview to see the current ids.",
        "task" => "Call list_tasks or search to find it.",
        "subtask" => "Call get_task to see the subtasks of the task.",
        _ => "Call list_appointments or search to find it.",
    };
    OpError {
        code: ErrorCode::NotFound,
        message: format!("There is no {kind} with id {id}. {hint}"),
    }
}

/// The ids are checked before reaching the domain, so this is a fallback.
fn gone(what: &str) -> OpError {
    OpError {
        code: ErrorCode::NotFound,
        message: format!("That {what} no longer exists."),
    }
}

impl From<CreateEntornoError> for OpError {
    fn from(error: CreateEntornoError) -> Self {
        match error {
            CreateEntornoError::EmptyName => invalid("The space name cannot be empty."),
            CreateEntornoError::DuplicateName => {
                invalid("There is already a space with that name.")
            }
            CreateEntornoError::NotFound => gone("space"),
        }
    }
}

impl From<DeleteEntornoError> for OpError {
    fn from(error: DeleteEntornoError) -> Self {
        match error {
            DeleteEntornoError::NotFound => gone("space"),
        }
    }
}

impl From<CreateProyectoError> for OpError {
    fn from(error: CreateProyectoError) -> Self {
        match error {
            CreateProyectoError::EmptyName => invalid("The project name cannot be empty."),
            CreateProyectoError::DuplicateName => {
                invalid("There is already a project with that name in this space.")
            }
            CreateProyectoError::EntornoNotFound => gone("space"),
            CreateProyectoError::NotFound => gone("project"),
        }
    }
}

impl From<DeleteProyectoError> for OpError {
    fn from(error: DeleteProyectoError) -> Self {
        match error {
            DeleteProyectoError::NotFound => gone("project"),
        }
    }
}

impl From<KanbanColumnError> for OpError {
    fn from(error: KanbanColumnError) -> Self {
        match error {
            KanbanColumnError::EmptyName => invalid("The column name cannot be empty."),
            KanbanColumnError::DuplicateName => {
                invalid("There is already a column with that name in this project.")
            }
            KanbanColumnError::ProyectoNotFound => gone("project"),
            KanbanColumnError::NotFound => gone("column"),
            KanbanColumnError::LastColumn => {
                invalid("A project needs at least one column, so its last one cannot be deleted.")
            }
        }
    }
}

impl From<CreateTareaError> for OpError {
    fn from(error: CreateTareaError) -> Self {
        match error {
            CreateTareaError::EmptyTitle => invalid("The task title cannot be empty."),
            CreateTareaError::ProyectoNotFound => gone("project"),
            CreateTareaError::NotFound => gone("task"),
        }
    }
}

impl From<UpdateTareaError> for OpError {
    fn from(error: UpdateTareaError) -> Self {
        match error {
            UpdateTareaError::EmptyTitle => invalid("The task title cannot be empty."),
            UpdateTareaError::InvalidDueDate => {
                invalid("due_date must be a real date written as YYYY-MM-DD.")
            }
            UpdateTareaError::NotFound => gone("task"),
        }
    }
}

impl From<DeleteTareaError> for OpError {
    fn from(error: DeleteTareaError) -> Self {
        match error {
            DeleteTareaError::NotFound => gone("task"),
        }
    }
}

impl From<ToggleTareaError> for OpError {
    fn from(error: ToggleTareaError) -> Self {
        match error {
            ToggleTareaError::NotFound => gone("task"),
            ToggleTareaError::WrongBoard => invalid("That task is not in a checklist."),
        }
    }
}

impl From<ArchiveTareaError> for OpError {
    fn from(error: ArchiveTareaError) -> Self {
        match error {
            ArchiveTareaError::NotFound => gone("task"),
            ArchiveTareaError::NotCompleted => {
                invalid("Only completed tasks can be archived. Call complete_task first.")
            }
        }
    }
}

impl From<MoveTareaError> for OpError {
    fn from(error: MoveTareaError) -> Self {
        match error {
            MoveTareaError::NotFound => gone("task"),
            MoveTareaError::WrongBoard => {
                invalid("That task is in a checklist, which has no columns. Leave out column_id.")
            }
            MoveTareaError::Archived => invalid(
                "The task is archived. Restore it first: call update_task with archived false.",
            ),
        }
    }
}

impl From<SubtareaError> for OpError {
    fn from(error: SubtareaError) -> Self {
        match error {
            SubtareaError::EmptyTitle => invalid("The subtask title cannot be empty."),
            SubtareaError::TareaNotFound => gone("task"),
            SubtareaError::NotFound => gone("subtask"),
        }
    }
}

impl From<CitaError> for OpError {
    fn from(error: CitaError) -> Self {
        match error {
            CitaError::EmptyTitle => invalid("The appointment title cannot be empty."),
            CitaError::InvalidDate => invalid("date must be a real date written as YYYY-MM-DD."),
            CitaError::InvalidStartTime => {
                invalid("start_time must be written as HH:MM, from 00:00 to 23:59.")
            }
            CitaError::InvalidEndTime => {
                invalid("end_time must be written as HH:MM, from 00:00 to 23:59.")
            }
            CitaError::EndBeforeOrEqualStart => invalid(
                "end_time must be later than start_time. An appointment cannot cross midnight.",
            ),
            CitaError::EntornoNotFound => gone("space"),
            CitaError::ProyectoNotFound => gone("project"),
            CitaError::ProyectoEntornoMismatch => invalid(
                "The project belongs to another space. Send a project_id of that space, or null.",
            ),
            CitaError::InvalidUntil => {
                invalid("until must be a date written as YYYY-MM-DD, not earlier than date.")
            }
            CitaError::NotFound => gone("appointment"),
        }
    }
}
