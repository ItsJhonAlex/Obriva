use iced::Task;

use crate::app::{
    CAPTURE_TITLE_ID, CITA_EDITOR_TITLE_ID, Capture, CitaEditor, TASK_EDITOR_TITLE_ID, TaskEditor,
    TaskflowApp,
};
use crate::message::Message;

impl TaskflowApp {
    pub(crate) fn handle_overlay_message(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::CloseOverlays => self.close_top_overlay(),
            Message::ConfirmDiscardChanges => {
                let Some(next) = self.confirming_discard.take() else {
                    return Task::none();
                };
                self.task_editor = None;
                self.cita_editor = None;
                self.capture = None;
                self.handle_message(next)
            }
            Message::CancelDiscardChanges => self.keep_editing(),
            _ => Task::none(),
        }
    }

    /// Whether `message` would close an editor that has unsaved changes.
    pub(crate) fn would_discard_changes(&self, message: &Message) -> bool {
        matches!(
            message,
            Message::CloseTaskEditor
                | Message::CloseCitaEditor
                | Message::CloseCapture
                | Message::OpenCapture
                | Message::OpenPalette
                | Message::QuitApp
                | Message::OpenAgenda
                | Message::OpenCalendar
                | Message::OpenSettings
                | Message::ToggleSidebar
                | Message::SetSidebarPosition(_)
        ) && (self
            .task_editor
            .as_ref()
            .is_some_and(TaskEditor::has_changes)
            || self
                .cita_editor
                .as_ref()
                .is_some_and(CitaEditor::has_changes)
            || self.capture.as_ref().is_some_and(Capture::has_changes))
    }

    /// Back to the editor, which was hidden behind the question.
    fn keep_editing(&mut self) -> Task<Message> {
        self.confirming_discard = None;
        if self.task_editor.is_some() {
            iced::widget::operation::focus(TASK_EDITOR_TITLE_ID)
        } else if self.cita_editor.is_some() {
            iced::widget::operation::focus(CITA_EDITOR_TITLE_ID)
        } else if self.capture.is_some() {
            iced::widget::operation::focus(CAPTURE_TITLE_ID)
        } else {
            Task::none()
        }
    }

    /// Esc: closes one thing at a time, whatever is on top first.
    fn close_top_overlay(&mut self) -> Task<Message> {
        if self.confirming_discard.is_some() {
            return self.keep_editing();
        } else if self.confirming_delete_cita.is_some() {
            self.confirming_delete_cita = None;
        } else if self.confirming_delete_entorno.is_some() {
            self.confirming_delete_entorno = None;
        } else if self.confirming_delete_proyecto.is_some() {
            self.confirming_delete_proyecto = None;
        } else if self.confirming_save_cita {
            self.confirming_save_cita = false;
        } else if self.picker.is_some() {
            self.picker = None;
        } else if self.palette.is_some() {
            self.palette = None;
        } else if self.capture.is_some() {
            return self.handle_message(Message::CloseCapture);
        } else if self.task_editor.is_some() {
            return self.handle_message(Message::CloseTaskEditor);
        } else if self.task_detail.is_some() {
            self.task_detail = None;
        } else if self.cita_editor.is_some() {
            return self.handle_message(Message::CloseCitaEditor);
        } else if self.kanban_column_menu.is_some() {
            self.kanban_column_menu = None;
        } else if self.editing_kanban_column.is_some() {
            self.cancel_kanban_column_rename();
        } else if self.adding_kanban_column {
            self.cancel_kanban_column_add();
        } else if self.tarea_item_menu.is_some() {
            self.tarea_item_menu = None;
        } else if self.editing_tarea.is_some() {
            self.cancel_tarea_edit();
        } else if self.creating_tarea {
            self.cancel_tarea_create();
        } else if self.proyecto_item_menu.is_some() {
            self.proyecto_item_menu = None;
        } else if self.editing_proyecto.is_some() {
            self.cancel_proyecto_edit();
        } else if self.entorno_item_menu.is_some() {
            self.entorno_item_menu = None;
        } else if self.editing_entorno.is_some() {
            self.cancel_entorno_edit();
        } else if self.creating_proyecto {
            self.cancel_proyecto_create();
        } else if self.menu.is_some()
            || self.entorno_menu_open
            || self.kanban_drag.dragged().is_some()
        {
            self.close_overlays();
        } else if self.nav_tarea.is_some() {
            self.nav_tarea = None;
        } else if self.archived_list_open() {
            self.showing_archived = None;
        } else if self.task_filter.is_active() {
            self.task_filter.clear();
        } else if self.settings_open {
            self.settings_open = false;
            self.settings_notice = None;
        } else {
            self.close_overlays();
        }

        Task::none()
    }

    pub(crate) fn close_overlays(&mut self) {
        self.menu = None;
        self.kanban_drag.cancel();
        self.kanban_press = None;
        self.close_entorno_overlays();
        self.close_proyecto_overlays();
        self.close_tarea_overlays();
    }

    pub(crate) fn cancel_proyecto_create(&mut self) {
        self.creating_proyecto = false;
        self.proyecto_name_draft.clear();
        self.proyecto_color_draft = taskflow_core::AccentColor::Default;
        self.proyecto_icon_draft = None;
        self.proyecto_error = None;
    }

    pub(crate) fn sync_selected_proyecto(&mut self) {
        let belongs = self.selected_proyecto.is_some_and(|id| {
            self.workspace
                .proyecto(id)
                .is_some_and(|proyecto| self.selected_entorno == Some(proyecto.entorno_id()))
        });
        if !belongs {
            self.selected_proyecto = None;
            self.task_filter.clear();
            self.close_tarea_overlays();
        }
    }

    pub(crate) fn close_entorno_overlays(&mut self) {
        self.entorno_menu_open = false;
        self.creating_entorno = false;
        self.entorno_error = None;
        self.entorno_item_menu = None;
        self.confirming_delete_entorno = None;
        self.cancel_entorno_edit();
    }

    pub(crate) fn cancel_entorno_edit(&mut self) {
        self.editing_entorno = None;
        self.entorno_rename_draft.clear();
        self.entorno_edit_color = taskflow_core::AccentColor::Default;
        self.entorno_edit_icon = None;
        self.entorno_rename_error = None;
    }

    pub(crate) fn close_proyecto_overlays(&mut self) {
        self.proyecto_item_menu = None;
        self.confirming_delete_proyecto = None;
        self.cancel_proyecto_create();
        self.cancel_proyecto_edit();
    }

    pub(crate) fn cancel_proyecto_edit(&mut self) {
        self.editing_proyecto = None;
        self.proyecto_rename_draft.clear();
        self.proyecto_edit_color = taskflow_core::AccentColor::Default;
        self.proyecto_edit_icon = None;
        self.proyecto_rename_error = None;
    }

    pub(crate) fn close_tarea_overlays(&mut self) {
        self.tarea_item_menu = None;
        self.task_editor = None;
        self.task_detail = None;
        self.cita_editor = None;
        self.palette = None;
        self.capture = None;
        self.picker = None;
        self.confirming_discard = None;
        self.confirming_delete_cita = None;
        self.confirming_save_cita = false;
        self.kanban_column_menu = None;
        self.cancel_kanban_column_add();
        self.cancel_kanban_column_rename();
        self.cancel_tarea_create();
        self.cancel_tarea_edit();
    }

    pub(crate) fn cancel_kanban_column_add(&mut self) {
        self.adding_kanban_column = false;
        self.new_column_name_draft.clear();
        self.new_column_is_done = false;
        self.kanban_column_error = None;
    }

    pub(crate) fn cancel_kanban_column_rename(&mut self) {
        self.editing_kanban_column = None;
        self.kanban_column_rename_draft.clear();
        self.kanban_column_rename_error = None;
    }

    pub(crate) fn cancel_tarea_create(&mut self) {
        self.creating_tarea = false;
        self.creating_kanban_column = None;
        self.tarea_title_draft.clear();
        self.tarea_error = None;
    }

    pub(crate) fn cancel_tarea_edit(&mut self) {
        self.editing_tarea = None;
        self.tarea_rename_draft.clear();
        self.tarea_rename_error = None;
    }
}
