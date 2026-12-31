use iced::Task;
use iced::widget::operation;
use taskflow_ui::palette::{Palette, PaletteMode};

use crate::app::{
    AGENDA_QUICK_ADD_ID, CALENDAR_QUICK_ADD_ID, CITA_EDITOR_DATE_ID, CITA_EDITOR_END_ID,
    CITA_EDITOR_LOCATION_ID, CITA_EDITOR_START_ID, CITA_EDITOR_TITLE_ID, ENTORNO_NAME_ID,
    ENTORNO_RENAME_ID, IMPORT_PATH_ID, KANBAN_COLUMN_RENAME_ID, NEW_KANBAN_COLUMN_ID,
    PROYECTO_NAME_ID, PROYECTO_RENAME_ID, SEARCH_INPUT_ID, TAREA_RENAME_ID, TAREA_TITLE_ID,
    TASK_EDITOR_SUBTASK_ID, TASK_EDITOR_TAG_ID, TASK_EDITOR_TITLE_ID, TaskflowApp,
};
use crate::message::Message;

/// Text inputs that can hold keyboard focus. If any of them is focused,
/// Ctrl+Z / Ctrl+Y are left alone so typing is never replaced by a workspace
/// undo or redo.
const TEXT_INPUT_IDS: [&str; 20] = [
    ENTORNO_NAME_ID,
    ENTORNO_RENAME_ID,
    PROYECTO_NAME_ID,
    PROYECTO_RENAME_ID,
    TAREA_TITLE_ID,
    TAREA_RENAME_ID,
    SEARCH_INPUT_ID,
    TASK_EDITOR_TITLE_ID,
    TASK_EDITOR_TAG_ID,
    TASK_EDITOR_SUBTASK_ID,
    AGENDA_QUICK_ADD_ID,
    CALENDAR_QUICK_ADD_ID,
    NEW_KANBAN_COLUMN_ID,
    KANBAN_COLUMN_RENAME_ID,
    IMPORT_PATH_ID,
    CITA_EDITOR_TITLE_ID,
    CITA_EDITOR_DATE_ID,
    CITA_EDITOR_START_ID,
    CITA_EDITOR_END_ID,
    CITA_EDITOR_LOCATION_ID,
];

impl TaskflowApp {
    pub(crate) fn handle_history_message(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::UndoShortcut | Message::RedoShortcut => {
                let redo = matches!(message, Message::RedoShortcut);
                if self.text_editing_active() {
                    return Task::none();
                }
                if redo && !self.history.can_redo() || !redo && !self.history.can_undo() {
                    return Task::none();
                }
                let checks = TEXT_INPUT_IDS
                    .into_iter()
                    .map(operation::is_focused)
                    .collect::<Vec<_>>();
                Task::batch(checks)
                    .collect()
                    .map(move |focused| Message::HistoryFocusChecked {
                        redo,
                        text_focused: focused.into_iter().any(|focused| focused),
                    })
            }
            Message::HistoryFocusChecked { redo, text_focused } => {
                if text_focused || self.text_editing_active() {
                    return Task::none();
                }
                if redo {
                    self.redo_workspace();
                } else {
                    self.undo_workspace();
                }
                Task::none()
            }
            Message::Undo => {
                self.undo_workspace();
                Task::none()
            }
            Message::Redo => {
                self.redo_workspace();
                Task::none()
            }
            _ => Task::none(),
        }
    }

    /// True while an inline editor, create form or the task editor is open.
    pub(crate) fn text_editing_active(&self) -> bool {
        self.creating_entorno
            || self.editing_entorno.is_some()
            || self.creating_proyecto
            || self.editing_proyecto.is_some()
            || self.creating_tarea
            || self.editing_tarea.is_some()
            || self.adding_kanban_column
            || self.editing_kanban_column.is_some()
            || self.task_editor.is_some()
            || self.cita_editor.is_some()
            || self.palette.is_some()
            || self.capture.is_some()
    }

    pub(crate) fn undo_workspace(&mut self) {
        let current = self.workspace.clone();
        if let Some(previous) = self.history.undo(current) {
            self.workspace = previous;
            self.reconcile_after_workspace_restore();
        }
    }

    pub(crate) fn redo_workspace(&mut self) {
        let current = self.workspace.clone();
        if let Some(next) = self.history.redo(current) {
            self.workspace = next;
            self.reconcile_after_workspace_restore();
        }
    }

    /// Drops selections, menus and editors that point at items missing from
    /// the restored workspace. Persistence then saves it like any other change.
    pub(crate) fn reconcile_after_workspace_restore(&mut self) {
        if self
            .selected_entorno
            .is_some_and(|id| self.workspace.entorno(id).is_none())
        {
            self.selected_entorno = None;
        }
        if self.selected_entorno.is_none() {
            self.selected_proyecto = None;
        }
        self.sync_selected_proyecto();
        self.drop_missing_items();
        // Its rows and its project come from the workspace that was replaced.
        self.palette = None;
        self.backup_restore_confirm = None;
    }

    /// Like [`Self::reconcile_after_workspace_restore`], for a change the user
    /// did not make: whatever is still valid stays open.
    pub(crate) fn reconcile_after_remote_change(&mut self) {
        if self
            .selected_entorno
            .is_some_and(|id| self.workspace.entorno(id).is_none())
        {
            self.selected_entorno = self.workspace.entornos().first().map(|e| e.id());
            self.cancel_proyecto_create();
        }
        if self
            .selected_proyecto
            .is_some_and(|id| self.workspace.proyecto(id).is_none())
        {
            self.selected_proyecto = None;
            // Agenda and Calendar span every project, so their filter stays.
            if !self.agenda.is_open() && !self.calendar.is_open() {
                self.task_filter.clear();
            }
            self.cancel_kanban_column_add();
            self.cancel_tarea_create();
        }
        self.drop_missing_items();
        if let Some(PaletteMode::MoveTarea(id)) = self.palette.as_ref().map(Palette::mode)
            && self.workspace.tarea(id).is_none()
        {
            self.palette = None;
        }
    }

    fn drop_missing_items(&mut self) {
        if self
            .entorno_item_menu
            .is_some_and(|menu| self.workspace.entorno(menu.id).is_none())
        {
            self.entorno_item_menu = None;
        }
        if self
            .confirming_delete_entorno
            .is_some_and(|id| self.workspace.entorno(id).is_none())
        {
            self.confirming_delete_entorno = None;
        }
        if self
            .editing_entorno
            .is_some_and(|id| self.workspace.entorno(id).is_none())
        {
            self.cancel_entorno_edit();
        }
        if self
            .proyecto_item_menu
            .is_some_and(|menu| self.workspace.proyecto(menu.id).is_none())
        {
            self.proyecto_item_menu = None;
        }
        if self
            .confirming_delete_proyecto
            .is_some_and(|id| self.workspace.proyecto(id).is_none())
        {
            self.confirming_delete_proyecto = None;
        }
        if self
            .editing_proyecto
            .is_some_and(|id| self.workspace.proyecto(id).is_none())
        {
            self.editing_proyecto = None;
            self.proyecto_rename_draft.clear();
            self.proyecto_rename_error = None;
        }
        if self
            .tarea_item_menu
            .is_some_and(|menu| self.workspace.tarea(menu.id).is_none())
        {
            self.tarea_item_menu = None;
        }
        if self
            .editing_tarea
            .is_some_and(|id| self.workspace.tarea(id).is_none())
        {
            self.editing_tarea = None;
            self.tarea_rename_draft.clear();
            self.tarea_rename_error = None;
        }
        if self
            .kanban_column_menu
            .is_some_and(|menu| self.workspace.kanban_column(menu.id).is_none())
        {
            self.kanban_column_menu = None;
        }
        if self
            .editing_kanban_column
            .is_some_and(|id| self.workspace.kanban_column(id).is_none())
        {
            self.editing_kanban_column = None;
            self.kanban_column_rename_draft.clear();
            self.kanban_column_rename_error = None;
        }
        if self
            .creating_kanban_column
            .is_some_and(|id| self.workspace.kanban_column(id).is_none())
        {
            self.creating_kanban_column = None;
        }
        if self
            .task_editor
            .as_ref()
            .is_some_and(|editor| self.workspace.tarea(editor.id).is_none())
        {
            self.task_editor = None;
        }
        if self
            .task_detail
            .is_some_and(|id| self.workspace.tarea(id).is_none())
        {
            self.task_detail = None;
        }
        if self
            .confirming_delete_cita
            .as_ref()
            .is_some_and(|(id, _)| self.workspace.cita(*id).is_none())
        {
            self.confirming_delete_cita = None;
        }
        if self
            .nav_tarea
            .is_some_and(|id| self.workspace.tarea(id).is_none())
        {
            self.nav_tarea = None;
        }
        if self.showing_archived != self.selected_proyecto {
            self.showing_archived = None;
        }
        if let Some(capture) = self.capture.as_mut()
            && capture
                .proyecto
                .is_some_and(|id| self.workspace.proyecto(id).is_none())
        {
            capture.proyecto = None;
        }
        if let Some(editor) = self.cita_editor.as_mut() {
            let missing_cita = editor
                .editing_id
                .is_some_and(|id| self.workspace.cita(id).is_none());
            let missing_entorno = self.workspace.entorno(editor.entorno_id).is_none();
            if missing_cita || missing_entorno {
                self.cita_editor = None;
            } else if editor
                .proyecto_id
                .is_some_and(|pid| self.workspace.proyecto(pid).is_none())
            {
                editor.proyecto_id = None;
            }
        }
        if self.cita_editor.is_none() {
            self.confirming_save_cita = false;
        }
        if self.task_editor.is_none() && self.cita_editor.is_none() && self.capture.is_none() {
            self.confirming_discard = None;
        }
        if self
            .kanban_drag
            .dragged()
            .is_some_and(|id| self.workspace.tarea(id).is_none())
        {
            self.kanban_drag.cancel();
        }
        if self
            .agenda
            .quick_project()
            .is_some_and(|id| self.workspace.proyecto(id).is_none())
        {
            self.agenda.set_quick_project(None);
        }
        if self
            .calendar
            .quick_add_project()
            .is_some_and(|id| self.workspace.proyecto(id).is_none())
        {
            self.calendar.set_quick_add_project(None);
        }
    }
}
