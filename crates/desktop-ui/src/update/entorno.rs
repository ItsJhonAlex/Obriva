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
            Message::EntornoColorChanged(color) => {
                self.entorno_color_draft = color;
            }
            Message::EntornoIconChanged(icon) => {
                self.entorno_icon_draft = icon;
            }
            Message::CreateEntorno => match self.workspace.create_entorno(&self.entorno_name_draft)
            {
                Ok(id) => {
                    let _ = self.workspace.set_entorno_appearance(
                        id,
                        self.entorno_color_draft,
                        self.entorno_icon_draft.clone(),
                    );
                    self.selected_entorno = Some(id);
                    self.selected_proyecto = None;
                    self.cancel_proyecto_create();
                    self.cancel_proyecto_edit();
                    self.proyecto_item_menu = None;
                    self.close_tarea_overlays();
                    self.entorno_name_draft.clear();
                    self.entorno_color_draft = taskflow_core::AccentColor::Default;
                    self.entorno_icon_draft = None;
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
                    self.calendar.close();
                    self.settings_open = false;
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
                    self.entorno_edit_color = entorno.color();
                    self.entorno_edit_icon = entorno.icon().map(str::to_owned);
                    self.entorno_rename_error = None;
                    self.creating_entorno = false;
                    self.entorno_error = None;
                    self.entorno_item_menu = None;
                    self.entorno_menu_open = false;
                    return iced::widget::operation::focus(ENTORNO_RENAME_ID);
                }
            }
            Message::EntornoRenameChanged(name) => {
                self.entorno_rename_draft = name;
                self.entorno_rename_error = None;
            }
            Message::EntornoEditColorChanged(color) => {
                self.entorno_edit_color = color;
            }
            Message::EntornoEditIconChanged(icon) => {
                self.entorno_edit_icon = icon;
            }
            Message::SaveEntornoRename => {
                if let Some(id) = self.editing_entorno {
                    match self
                        .workspace
                        .rename_entorno(id, &self.entorno_rename_draft)
                    {
                        Ok(()) => {
                            let _ = self.workspace.set_entorno_appearance(
                                id,
                                self.entorno_edit_color,
                                self.entorno_edit_icon.clone(),
                            );
                            self.cancel_entorno_edit();
                        }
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
            Message::CancelEditEntorno => {
                self.cancel_entorno_edit();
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
