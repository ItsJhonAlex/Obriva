use iced::Task;

use crate::app::{ENTORNO_NAME_ID, ENTORNO_RENAME_ID, EntornoItemMenu, TaskflowApp};
use crate::message::Message;

impl TaskflowApp {
    pub(crate) fn handle_entorno_message(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::EntornoNameChanged(name) => {
                self.entorno_name_draft = name;
                self.entorno_error = None;
            }
            Message::CreateEntorno => match self.workspace.create_entorno(&self.entorno_name_draft)
            {
                Ok(id) => {
                    self.selected_entorno = Some(id);
                    self.selected_proyecto = None;
                    self.cancel_proyecto_create();
                    self.cancel_proyecto_edit();
                    self.proyecto_item_menu = None;
                    self.close_tarea_overlays();
                    self.entorno_name_draft.clear();
                    self.entorno_error = None;
                    self.creating_entorno = false;
                    self.entorno_menu_open = false;
                    self.cancel_entorno_edit();
                }
                Err(error) => {
                    self.entorno_error = Some(
                        crate::theme::strings()
                            .create_entorno_error(error)
                            .to_owned(),
                    );
                    self.creating_entorno = true;
                    self.entorno_menu_open = true;
                }
            },
            Message::SelectEntorno(id) => {
                if self.editing_entorno == Some(id) {
                    return Task::none();
                }
                if self.workspace.entorno(id).is_some() {
                    self.selected_entorno = Some(id);
                    if self.agenda.is_open() {
                        self.task_filter.clear();
                    }
                    self.agenda.close();
                    self.sync_selected_proyecto();
                    self.cancel_proyecto_create();
                    self.cancel_proyecto_edit();
                    self.proyecto_item_menu = None;
                    self.close_tarea_overlays();
                    self.close_entorno_overlays();
                }
            }
            Message::ToggleEntornoMenu => {
                self.menu = None;
                self.close_proyecto_overlays();
                self.close_tarea_overlays();
                self.entorno_menu_open = !self.entorno_menu_open;
                if !self.entorno_menu_open {
                    self.close_entorno_overlays();
                }
            }
            Message::StartCreateEntorno => {
                self.menu = None;
                self.close_proyecto_overlays();
                self.close_tarea_overlays();
                self.entorno_menu_open = true;
                self.creating_entorno = true;
                self.entorno_error = None;
                self.entorno_item_menu = None;
                self.confirming_delete_entorno = None;
                self.cancel_entorno_edit();
                return iced::widget::operation::focus(ENTORNO_NAME_ID);
            }
            Message::CloseEntornoMenu => {
                if self.entorno_item_menu.is_some() {
                    self.entorno_item_menu = None;
                } else {
                    self.close_entorno_overlays();
                }
            }
            Message::OpenEntornoItemMenu(id) => {
                if self.workspace.entorno(id).is_some() {
                    self.menu = None;
                    self.close_proyecto_overlays();
                    self.close_tarea_overlays();
                    self.entorno_menu_open = true;
                    self.entorno_item_menu = Some(EntornoItemMenu {
                        id,
                        x: self.cursor.x,
                        y: self.cursor.y,
                    });
                }
            }
            Message::StartEditEntorno => {
                if let Some(menu) = self.entorno_item_menu
                    && let Some(entorno) = self.workspace.entorno(menu.id)
                {
                    self.editing_entorno = Some(menu.id);
                    self.entorno_rename_draft = entorno.name().to_owned();
                    self.entorno_rename_error = None;
                    self.creating_entorno = false;
                    self.entorno_error = None;
                    self.entorno_item_menu = None;
                    self.entorno_menu_open = true;
                    return iced::widget::operation::focus(ENTORNO_RENAME_ID);
                }
            }
            Message::EntornoRenameChanged(name) => {
                self.entorno_rename_draft = name;
                self.entorno_rename_error = None;
            }
            Message::SaveEntornoRename => {
                if let Some(id) = self.editing_entorno {
                    match self
                        .workspace
                        .rename_entorno(id, &self.entorno_rename_draft)
                    {
                        Ok(()) => self.cancel_entorno_edit(),
                        Err(error) => {
                            self.entorno_rename_error = Some(
                                crate::theme::strings()
                                    .create_entorno_error(error)
                                    .to_owned(),
                            );
                        }
                    }
                }
            }
            Message::DeleteEntorno => {
                if let Some(menu) = self.entorno_item_menu
                    && self.workspace.entorno(menu.id).is_some()
                {
                    self.confirming_delete_entorno = Some(menu.id);
                }
                self.entorno_item_menu = None;
            }
            Message::ConfirmDeleteEntorno => {
                if let Some(id) = self.confirming_delete_entorno {
                    if self.workspace.delete_entorno(id).is_ok()
                        && self.selected_entorno == Some(id)
                    {
                        self.selected_entorno = self
                            .workspace
                            .entornos()
                            .first()
                            .map(|entorno| entorno.id());
                        self.cancel_proyecto_create();
                        self.cancel_proyecto_edit();
                        self.proyecto_item_menu = None;
                        self.close_tarea_overlays();
                    }
                    self.sync_selected_proyecto();
                    if self.editing_entorno == Some(id) {
                        self.cancel_entorno_edit();
                    }
                }
                self.confirming_delete_entorno = None;
                self.entorno_item_menu = None;
            }
            Message::CancelDeleteEntorno => {
                self.confirming_delete_entorno = None;
            }
            _ => {}
        }

        Task::none()
    }
}
