use iced::Task;

use crate::app::TaskflowApp;
use crate::message::Message;

impl TaskflowApp {
    pub(crate) fn handle_overlay_message(&mut self, message: Message) -> Task<Message> {
        if !matches!(message, Message::CloseOverlays) {
            return Task::none();
        }

        if self.confirming_delete_cita.is_some() {
            self.confirming_delete_cita = None;
        } else if self.confirming_delete_entorno.is_some() {
            self.confirming_delete_entorno = None;
        } else if self.task_editor.is_some() {
            self.task_editor = None;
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
        self.cita_editor = None;
        self.confirming_delete_cita = None;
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
