use iced::Task;
use taskflow_core::TaskBoard;

use crate::app::{TAREA_RENAME_ID, TAREA_TITLE_ID, TareaItemMenu, TaskflowApp};
use crate::message::Message;

impl TaskflowApp {
    pub(crate) fn handle_tarea_message(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::StartKanbanDrag(id) => {
                if self
                    .workspace
                    .tarea(id)
                    .is_some_and(|tarea| tarea.board() == TaskBoard::Kanban)
                    && self.tarea_belongs_to_selected_proyecto(id)
                {
                    self.close_overlays();
                    self.kanban_drag.start(id);
                }
            }
            Message::HoverKanbanColumn(column) => self.kanban_drag.hover(Some(column)),
            Message::LeaveKanbanColumn(column) => self.kanban_drag.leave(column),
            Message::SelectTaskBoard(board) => {
                if let Some(proyecto_id) = self.selected_proyecto {
                    let _ = self.workspace.set_proyecto_board(proyecto_id, board);
                    self.close_tarea_overlays();
                }
            }
            Message::StartCreateTarea => {
                if self.selected_proyecto.is_some() && !self.creating_tarea {
                    self.close_overlays();
                    self.creating_tarea = true;
                    self.creating_kanban_column = None;
                    self.tarea_error = None;
                }
                if self.creating_tarea {
                    return iced::widget::operation::focus(TAREA_TITLE_ID);
                }
            }
            Message::StartCreateKanbanTarea(column) => {
                if self.selected_proyecto.is_some() {
                    self.close_overlays();
                    self.creating_tarea = true;
                    self.creating_kanban_column = Some(column);
                    self.tarea_error = None;
                    return iced::widget::operation::focus(TAREA_TITLE_ID);
                }
            }
            Message::TareaTitleChanged(title) => {
                self.tarea_title_draft = title;
                self.tarea_error = None;
            }
            Message::CreateTarea => {
                let Some(proyecto_id) = self.selected_proyecto else {
                    self.tarea_error = Some(
                        crate::theme::strings()
                            .select_proyecto_for_tarea()
                            .to_owned(),
                    );
                    return Task::none();
                };

                let created = if let Some(column) = self.creating_kanban_column {
                    self.workspace
                        .create_kanban_tarea(proyecto_id, &self.tarea_title_draft, column)
                } else {
                    self.workspace
                        .create_tarea(proyecto_id, &self.tarea_title_draft)
                };

                match created {
                    Ok(_) => self.cancel_tarea_create(),
                    Err(error) => {
                        self.tarea_error =
                            Some(crate::theme::strings().create_tarea_error(error).to_owned());
                        self.creating_tarea = true;
                    }
                }
            }
            Message::ToggleTarea(id) => {
                if self.tarea_belongs_to_selected_proyecto(id) {
                    let _ = self.workspace.toggle_tarea(id);
                    self.tarea_item_menu = None;
                }
            }
            Message::OpenTareaItemMenu(id) => {
                if self.tarea_belongs_to_selected_proyecto(id) {
                    self.menu = None;
                    self.close_entorno_overlays();
                    self.close_proyecto_overlays();
                    self.cancel_tarea_create();
                    self.cancel_tarea_edit();
                    self.tarea_item_menu = Some(TareaItemMenu {
                        id,
                        x: self.cursor.x,
                        y: self.cursor.y,
                    });
                }
            }
            Message::CloseTareaItemMenu => self.tarea_item_menu = None,
            Message::StartEditTarea => {
                if let Some(menu) = self.tarea_item_menu
                    && let Some(tarea) = self.workspace.tarea(menu.id)
                {
                    self.editing_tarea = Some(menu.id);
                    self.tarea_rename_draft = tarea.title().to_owned();
                    self.tarea_rename_error = None;
                    self.tarea_item_menu = None;
                    self.cancel_tarea_create();
                    return iced::widget::operation::focus(TAREA_RENAME_ID);
                }
            }
            Message::TareaRenameChanged(title) => {
                self.tarea_rename_draft = title;
                self.tarea_rename_error = None;
            }
            Message::SaveTareaRename => {
                if let Some(id) = self.editing_tarea {
                    match self.workspace.rename_tarea(id, &self.tarea_rename_draft) {
                        Ok(()) => self.cancel_tarea_edit(),
                        Err(error) => {
                            self.tarea_rename_error =
                                Some(crate::theme::strings().create_tarea_error(error).to_owned());
                        }
                    }
                }
            }
            Message::MoveKanbanTarea(column) => {
                if let Some(menu) = self.tarea_item_menu {
                    let _ = self.workspace.move_kanban_tarea(menu.id, column);
                }
                self.tarea_item_menu = None;
            }
            Message::DeleteTarea => {
                if let Some(menu) = self.tarea_item_menu {
                    let _ = self.workspace.delete_tarea(menu.id);
                    if self.editing_tarea == Some(menu.id) {
                        self.cancel_tarea_edit();
                    }
                }
                self.tarea_item_menu = None;
            }
            _ => {}
        }

        Task::none()
    }
}
