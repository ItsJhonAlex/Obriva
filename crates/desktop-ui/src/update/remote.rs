//! Requests that an assistant sends through `obriva --mcp` while the app is
//! open.

use iced::{Subscription, Task};
use mcp_server::channel::{self, Incoming};
use taskflow_core::{Workspace, today_iso};
use taskflow_ops::{ErrorCode, OpError, Operation, Outcome, Target};
use taskflow_store::{local_timestamp, write_pre_delete_backup};
use taskflow_ui::in_use::InUse;
use taskflow_ui::palette::PaletteMode;

use crate::app::TaskflowApp;
use crate::message::Message;
use crate::settings::data_dir;

/// Backups written for one deletion while the user keeps changing things.
const BACKUP_ATTEMPTS: u32 = 3;

#[derive(Default)]
pub(crate) struct RemoteState {
    /// Deletion waiting for its backup.
    pending: Option<PendingDeletion>,
    last_id: u64,
}

struct PendingDeletion {
    id: u64,
    incoming: Incoming,
    /// What the backup holds.
    saved: Workspace,
    attempts: u32,
}

impl TaskflowApp {
    /// Listens to assistants only while the user allows them.
    pub(crate) fn remote_subscription(&self) -> Subscription<Message> {
        if self.settings.mcp_access {
            Subscription::run(|| channel::serve(&taskflow_store::data_root())).map(Message::Remote)
        } else {
            Subscription::none()
        }
    }

    pub(crate) fn handle_remote_message(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Remote(incoming) => self.attend_remote(incoming, None),
            Message::RemoteBackedUp { id, ok } => {
                let Some(pending) = self.remote.pending.take_if(|pending| pending.id == id) else {
                    return Task::none();
                };
                if !ok {
                    pending.incoming.reply.send(Err(OpError::backup_failed()));
                    return Task::none();
                }
                // Checked again: the user may have changed something meanwhile.
                let task =
                    self.attend_remote(pending.incoming, Some((pending.saved, pending.attempts)));
                if self.settings_open {
                    return Task::batch([task, self.refresh_backups()]);
                }
                task
            }
            _ => Task::none(),
        }
    }

    /// `backup` is the workspace already backed up for this deletion and how
    /// many backups were written for it.
    fn attend_remote(
        &mut self,
        incoming: Incoming,
        backup: Option<(Workspace, u32)>,
    ) -> Task<Message> {
        if !incoming.reply.is_waiting() {
            return Task::none();
        }
        let (workspace, result) = match self.prepare_remote(&incoming.operation) {
            Ok(Outcome::Changed { workspace, result }) => (workspace, result),
            Ok(Outcome::Answer(answer)) => {
                incoming.reply.send(Ok(answer));
                return Task::none();
            }
            Err(error) => {
                incoming.reply.send(Err(error));
                return Task::none();
            }
        };

        if incoming.operation.deletes() && self.persist_enabled {
            let attempts = match backup {
                Some((saved, _)) if saved == self.workspace => None,
                Some((_, attempts)) => Some(attempts),
                None => Some(0),
            };
            if let Some(attempts) = attempts {
                return self.back_up_before_remote(incoming, attempts);
            }
        }

        let answer = if self.apply_remote_change(*workspace) {
            Ok(result)
        } else {
            Err(OpError::save_failed())
        };
        incoming.reply.send(answer);
        Task::none()
    }

    fn prepare_remote(&self, operation: &Operation) -> Result<Outcome, OpError> {
        if !self.settings.mcp_access {
            return Err(OpError::access_off());
        }
        if self.load_failed() {
            return Err(OpError::new(
                ErrorCode::DataUnavailable,
                "Obriva could not load its data when it started, so nothing was read or \
                 changed. Ask the user to look at the error shown in Obriva.",
            ));
        }
        match taskflow_ops::execute(&self.workspace, operation, &today_iso())? {
            Outcome::Answer(mut answer) => {
                taskflow_ops::warn_about_unreadable_appointments(
                    operation,
                    &mut answer,
                    self.unreadable_citas,
                );
                Ok(Outcome::Answer(answer))
            }
            Outcome::Changed { workspace, result } => {
                match self
                    .in_use()
                    .conflict(operation, &self.workspace, &workspace)
                {
                    Some(target) => Err(OpError::being_edited(target.kind())),
                    None => Ok(Outcome::Changed { workspace, result }),
                }
            }
        }
    }

    fn back_up_before_remote(&mut self, incoming: Incoming, attempts: u32) -> Task<Message> {
        let Some(dir) = self.db_path.as_deref().map(data_dir) else {
            incoming.reply.send(Err(OpError::backup_failed()));
            return Task::none();
        };
        if attempts >= BACKUP_ATTEMPTS || self.remote.pending.is_some() {
            incoming.reply.send(Err(busy()));
            return Task::none();
        }
        self.remote.last_id += 1;
        let id = self.remote.last_id;
        let workspace = self.workspace.clone();
        self.remote.pending = Some(PendingDeletion {
            id,
            incoming,
            saved: workspace.clone(),
            attempts: attempts + 1,
        });
        Task::perform(
            async move { write_pre_delete_backup(&dir, &workspace, &local_timestamp()).is_ok() },
            move |ok| Message::RemoteBackedUp { id, ok },
        )
    }

    /// What the user has open or half written.
    fn in_use(&self) -> InUse {
        let mut in_use = InUse::default();
        let edited = [
            self.task_editor.as_ref().map(|e| Target::Task(e.id)),
            self.editing_tarea.map(Target::Task),
            self.kanban_drag.dragged().map(Target::Task),
            self.cita_editor
                .as_ref()
                .and_then(|e| e.editing_id)
                .map(Target::Appointment),
            self.editing_entorno.map(Target::Space),
            self.editing_proyecto.map(Target::Project),
            self.editing_kanban_column.map(Target::Column),
            match self.palette.as_ref().map(|palette| palette.mode()) {
                Some(PaletteMode::MoveTarea(id)) => Some(Target::Task(id)),
                _ => None,
            },
            // The user is deciding about these.
            self.confirming_delete_entorno.map(Target::Space),
            self.confirming_delete_proyecto.map(Target::Project),
            self.confirming_delete_cita
                .as_ref()
                .map(|(id, _)| Target::Appointment(*id)),
        ];
        for target in edited.into_iter().flatten() {
            in_use.edit(target);
        }

        let containers = [
            self.cita_editor
                .as_ref()
                .map(|e| Target::Space(e.entorno_id)),
            self.cita_editor
                .as_ref()
                .and_then(|e| e.proyecto_id)
                .map(Target::Project),
            self.capture
                .as_ref()
                .and_then(|capture| capture.proyecto)
                .map(Target::Project),
            self.selected_entorno
                .filter(|_| self.creating_proyecto)
                .map(Target::Space),
            self.creating_kanban_column.map(Target::Column),
            self.kanban_drag.hovered().map(Target::Column),
            self.task_detail.map(Target::Task),
        ];
        for target in containers.into_iter().flatten() {
            in_use.keep(target);
        }

        let on_board = self.creating_tarea
            || self.adding_kanban_column
            || self.editing_kanban_column.is_some()
            || self.editing_tarea.is_some()
            || self.kanban_drag.dragged().is_some();
        if on_board && let Some(project) = self.selected_proyecto {
            in_use.keep_board(project);
        }
        in_use
    }
}

fn busy() -> OpError {
    OpError::new(
        ErrorCode::AppBusy,
        "Obriva is busy with other changes, so nothing was deleted. Try again in a moment.",
    )
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use serde_json::{Value, json};
    use taskflow_core::{EntornoId, ProyectoId, TareaId};

    use super::*;

    /// Space 1, project 1 and tasks 1 and 2, with the project on screen.
    fn app() -> TaskflowApp {
        let mut app = TaskflowApp::without_storage(None);
        app.settings.mcp_access = true;
        let space = app.workspace.create_entorno("Work").unwrap();
        let project = app.workspace.create_proyecto(space, "Home").unwrap();
        app.workspace.create_tarea(project, "Milk").unwrap();
        app.workspace.create_tarea(project, "Bread").unwrap();
        app.selected_entorno = Some(space);
        app.selected_proyecto = Some(project);
        app
    }

    type Answer = channel::Answer;

    fn incoming(tool: &str, arguments: Value) -> (Incoming, impl FnOnce() -> Answer) {
        // Unit tools such as get_overview take no `arguments` field.
        let mut body = json!({ "tool": tool });
        if arguments
            .as_object()
            .is_some_and(|fields| !fields.is_empty())
        {
            body["arguments"] = arguments;
        }
        let operation = serde_json::from_value(body).unwrap();
        let (incoming, mut receiver) = Incoming::new(operation);
        (incoming, move || {
            receiver.try_recv().unwrap().expect("an answer")
        })
    }

    fn call(app: &mut TaskflowApp, tool: &str, arguments: Value) -> Answer {
        let (incoming, answer) = incoming(tool, arguments);
        let _ = app.update(Message::Remote(incoming));
        answer()
    }

    fn error(app: &mut TaskflowApp, tool: &str, arguments: Value) -> ErrorCode {
        call(app, tool, arguments).unwrap_err().code
    }

    fn temp_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("obriva-remote-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn listens_only_while_access_is_on() {
        let mut app = app();
        assert_eq!(app.remote_subscription().units(), 1);
        app.settings.mcp_access = false;
        assert_eq!(app.remote_subscription().units(), 0);
        assert_eq!(
            error(&mut app, "get_overview", json!({})),
            ErrorCode::AccessOff
        );
    }

    #[test]
    fn a_change_is_one_undo_step() {
        let mut app = app();
        let before = app.workspace.clone();
        call(&mut app, "get_overview", json!({})).unwrap();
        assert!(!app.history.can_undo());

        call(
            &mut app,
            "create_task",
            json!({ "project_id": 1, "title": "Eggs", "subtasks": ["Buy"] }),
        )
        .unwrap();
        assert_eq!(app.workspace.tareas().len(), 3);
        assert_eq!(app.history.undo_len(), 1);

        let _ = app.update(Message::Undo);
        assert_eq!(app.workspace, before);
    }

    #[test]
    fn what_is_being_edited_is_left_alone() {
        let mut app = app();
        let _ = app.update(Message::OpenTaskEditor(TareaId::new(1)));
        let _ = app.update(Message::TaskEditorTitleChanged("Oat milk".to_owned()));
        let rename = |id: u64| json!({ "task_id": id, "title": "Other" });

        assert_eq!(
            error(&mut app, "update_task", rename(1)),
            ErrorCode::BeingEdited
        );
        let pending = call(&mut app, "delete_project", json!({ "project_id": 1 })).unwrap();
        assert_eq!(
            error(
                &mut app,
                "delete_project",
                json!({ "project_id": 1, "confirmation": pending["confirmation"] })
            ),
            ErrorCode::BeingEdited
        );

        call(&mut app, "update_task", rename(2)).unwrap();
        assert_eq!(app.task_editor.as_ref().unwrap().title, "Oat milk");

        app.task_editor = None;
        app.editing_proyecto = Some(ProyectoId::new(1));
        assert_eq!(
            error(
                &mut app,
                "update_project",
                json!({ "project_id": 1, "name": "Flat" })
            ),
            ErrorCode::BeingEdited
        );
    }

    #[test]
    fn unrelated_editors_stay_open_without_a_selected_project() {
        let mut app = app();
        app.selected_proyecto = None;
        let _ = app.update(Message::OpenAgenda);
        let _ = app.update(Message::OpenTaskEditor(TareaId::new(1)));
        let _ = app.update(Message::TaskEditorTitleChanged("Oat milk".to_owned()));
        call(&mut app, "create_space", json!({ "name": "Club" })).unwrap();
        assert_eq!(app.task_editor.as_ref().unwrap().title, "Oat milk");

        app.task_editor = None;
        let _ = app.update(Message::OpenPalette);
        call(&mut app, "create_space", json!({ "name": "Gym" })).unwrap();
        assert!(app.palette.is_some());
        // persist_enabled stays false, so the change never reaches a file.
        assert!(app.db_path.is_none());
    }

    #[test]
    fn deleting_the_selected_space_moves_the_selection() {
        let mut app = app();
        call(&mut app, "create_space", json!({ "name": "Club" })).unwrap();
        let pending = call(&mut app, "delete_space", json!({ "space_id": 1 })).unwrap();
        call(
            &mut app,
            "delete_space",
            json!({ "space_id": 1, "confirmation": pending["confirmation"] }),
        )
        .unwrap();
        assert_eq!(app.selected_entorno, Some(EntornoId::new(2)));
        assert_eq!(app.selected_proyecto, None);
    }

    #[test]
    fn nothing_is_served_or_written_after_a_failed_load() {
        let dir = temp_dir("load");
        let mut app = TaskflowApp::without_storage(Some("load failed"));
        app.db_path = Some(dir.join("obriva.db"));
        app.settings.mcp_access = true;

        assert_eq!(
            error(&mut app, "get_overview", json!({})),
            ErrorCode::DataUnavailable
        );
        assert_eq!(
            error(&mut app, "create_space", json!({ "name": "Work" })),
            ErrorCode::DataUnavailable
        );
        assert!(app.workspace.entornos().is_empty());
        assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 0);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn answers_after_saving_and_drops_a_change_that_cannot_be_saved() {
        let dir = temp_dir("save");
        let mut app = app();
        app.persist_enabled = true;
        app.db_path = Some(dir.join("obriva.db"));
        call(&mut app, "complete_task", json!({ "task_id": 1 })).unwrap();
        let saved = taskflow_store::load(&dir.join("obriva.db")).unwrap();
        assert_eq!(saved.workspace, app.workspace);

        app.db_path = Some(dir.join("obriva.db").join("impossible.db"));
        let before = app.workspace.clone();
        assert_eq!(
            error(&mut app, "complete_task", json!({ "task_id": 2 })),
            ErrorCode::SaveFailed
        );
        assert_eq!(app.workspace, before);
        assert_eq!(app.history.undo_len(), 1);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_deletion_waits_for_its_backup() {
        let dir = temp_dir("backup");
        let mut app = app();
        app.persist_enabled = true;
        app.db_path = Some(dir.join("obriva.db"));
        let milk = TareaId::new(1);

        let (request, answer) = incoming("delete_task", json!({ "task_id": 1 }));
        assert_eq!(app.update(Message::Remote(request)).units(), 1);
        assert!(app.workspace.tarea(milk).is_some());
        let _ = app.update(Message::RemoteBackedUp { id: 1, ok: false });
        assert_eq!(answer().unwrap_err().code, ErrorCode::BackupFailed);
        assert!(app.workspace.tarea(milk).is_some());

        // The data changed while the backup was written: another one is due.
        let (request, answer) = incoming("delete_task", json!({ "task_id": 1 }));
        let _ = app.update(Message::Remote(request));
        let _ = app.update(Message::ToggleTarea(TareaId::new(2)));
        let again = app.update(Message::RemoteBackedUp { id: 2, ok: true });
        assert_eq!(again.units(), 1);
        assert!(app.workspace.tarea(milk).is_some());
        let _ = app.update(Message::RemoteBackedUp { id: 3, ok: true });
        answer().unwrap();
        assert!(app.workspace.tarea(milk).is_none());

        // The user opened the task meanwhile.
        let (request, answer) = incoming("delete_task", json!({ "task_id": 2 }));
        let _ = app.update(Message::Remote(request));
        let _ = app.update(Message::OpenTaskEditor(TareaId::new(2)));
        let _ = app.update(Message::RemoteBackedUp { id: 4, ok: true });
        assert_eq!(answer().unwrap_err().code, ErrorCode::BeingEdited);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
