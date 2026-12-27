use iced::Task;

use crate::app::{PROYECTO_NAME_ID, PROYECTO_RENAME_ID, ProyectoItemMenu, TaskflowApp};
use crate::message::Message;

impl TaskflowApp {
    pub(crate) fn handle_proyecto_message(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::StartCreateProyecto => {
                if self.selected_entorno.is_some() && !self.creating_proyecto {
                    self.close_overlays();
                    self.creating_proyecto = true;
                    self.proyecto_error = None;
                }
                if self.creating_proyecto {
                    return iced::widget::operation::focus(PROYECTO_NAME_ID);
                }
            }
            Message::ProyectoNameChanged(name) => {
                self.proyecto_name_draft = name;
                self.proyecto_error = None;
            }
            Message::ProyectoColorChanged(color) => {
                self.proyecto_color_draft = color;
            }
            Message::ProyectoIconChanged(icon) => {
                self.proyecto_icon_draft = icon;
            }
            Message::CreateProyecto => {
                let Some(entorno_id) = self.selected_entorno else {
                    self.proyecto_error = Some(
                        crate::theme::strings()
                            .select_entorno_for_proyecto()
                            .to_owned(),
                    );
                    return Task::none();
                };

                match self
                    .workspace
                    .create_proyecto(entorno_id, &self.proyecto_name_draft)
                {
                    Ok(id) => {
                        let _ = self.workspace.set_proyecto_appearance(
                            id,
                            self.proyecto_color_draft,
                            self.proyecto_icon_draft.clone(),
                        );
                        if self.settings.default_board != taskflow_core::TaskBoard::Checklist {
                            let _ = self
                                .workspace
                                .set_proyecto_board(id, self.settings.default_board);
                        }
                        self.selected_proyecto = Some(id);
                        self.settings_open = false;
                        self.agenda.close();
                        self.calendar.close();
                        self.cancel_proyecto_create();
                        self.close_tarea_overlays();
                    }
                    Err(error) => {
                        self.proyecto_error = Some(
                            crate::theme::strings()
                                .create_proyecto_error(error)
                                .to_owned(),
                        );
                        self.creating_proyecto = true;
                    }
                }
            }
            Message::SelectProyecto(id) => {
                if self.editing_proyecto == Some(id) {
                    return Task::none();
                }
                if let Some(proyecto) = self.workspace.proyecto(id)
                    && self.selected_entorno == Some(proyecto.entorno_id())
                {
                    if self.selected_proyecto != Some(id) || self.agenda.is_open() {
                        self.task_filter.clear();
                    }
                    self.agenda.close();
                    self.calendar.close();
                    self.settings_open = false;
                    self.selected_proyecto = Some(id);
                    self.cancel_proyecto_create();
                    self.cancel_proyecto_edit();
                    self.proyecto_item_menu = None;
                    self.close_tarea_overlays();
                }
            }
            Message::OpenProyectoItemMenu(id) => {
                if self.workspace.proyecto(id).is_some() {
                    self.menu = None;
                    self.close_entorno_overlays();
                    self.close_tarea_overlays();
                    self.cancel_proyecto_create();
                    self.cancel_proyecto_edit();
                    self.proyecto_item_menu = Some(ProyectoItemMenu {
                        id,
                        x: self.cursor.x,
                        y: self.cursor.y,
                    });
                }
            }
            Message::CloseProyectoItemMenu => self.proyecto_item_menu = None,
            Message::StartEditProyecto => {
                if let Some(menu) = self.proyecto_item_menu
                    && let Some(proyecto) = self.workspace.proyecto(menu.id)
                {
                    self.editing_proyecto = Some(menu.id);
                    self.proyecto_rename_draft = proyecto.name().to_owned();
                    self.proyecto_edit_color = proyecto.color();
                    self.proyecto_edit_icon = proyecto.icon().map(str::to_owned);
                    self.proyecto_rename_error = None;
                    self.proyecto_item_menu = None;
                    self.cancel_proyecto_create();
                    return iced::widget::operation::focus(PROYECTO_RENAME_ID);
                }
            }
            Message::StartEditActiveProyecto => {
                if let Some(id) = self.selected_proyecto
                    && let Some(proyecto) = self.workspace.proyecto(id)
                {
                    let name = proyecto.name().to_owned();
                    let color = proyecto.color();
                    let icon = proyecto.icon().map(str::to_owned);
                    self.close_overlays();
                    self.editing_proyecto = Some(id);
                    self.proyecto_rename_draft = name;
                    self.proyecto_edit_color = color;
                    self.proyecto_edit_icon = icon;
                    self.proyecto_rename_error = None;
                    return iced::widget::operation::focus(PROYECTO_RENAME_ID);
                }
            }
            Message::ProyectoRenameChanged(name) => {
                self.proyecto_rename_draft = name;
                self.proyecto_rename_error = None;
            }
            Message::ProyectoEditColorChanged(color) => {
                self.proyecto_edit_color = color;
            }
            Message::ProyectoEditIconChanged(icon) => {
                self.proyecto_edit_icon = icon;
            }
            Message::SaveProyectoRename => {
                if let Some(id) = self.editing_proyecto {
                    match self
                        .workspace
                        .rename_proyecto(id, &self.proyecto_rename_draft)
                    {
                        Ok(()) => {
                            let _ = self.workspace.set_proyecto_appearance(
                                id,
                                self.proyecto_edit_color,
                                self.proyecto_edit_icon.clone(),
                            );
                            self.cancel_proyecto_edit();
                        }
                        Err(error) => {
                            self.proyecto_rename_error = Some(
                                crate::theme::strings()
                                    .create_proyecto_error(error)
                                    .to_owned(),
                            );
                        }
                    }
                }
            }
            Message::CancelEditProyecto => {
                self.cancel_proyecto_edit();
            }
            Message::DeleteProyecto => {
                if let Some(menu) = self.proyecto_item_menu {
                    if self.workspace.delete_proyecto(menu.id).is_ok()
                        && self.selected_proyecto == Some(menu.id)
                    {
                        self.selected_proyecto = None;
                        self.close_tarea_overlays();
                    }
                    if self.editing_proyecto == Some(menu.id) {
                        self.cancel_proyecto_edit();
                    }
                }
                self.proyecto_item_menu = None;
            }
            _ => {}
        }

        Task::none()
    }
}
