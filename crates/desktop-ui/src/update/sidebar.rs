use iced::{Point, Task};
use taskflow_core::TaskBoard;
use taskflow_ui::menu::ContextMenu;

use crate::app::TaskflowApp;
use crate::message::Message;

impl TaskflowApp {
    pub(crate) fn handle_sidebar_message(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::ToggleSidebar => {
                self.sidebar.toggle();
                self.close_overlays();
            }
            Message::SetSidebarPosition(position) => {
                self.sidebar.set_position(position);
                self.close_overlays();
            }
            Message::StartSidebarResize => {
                self.close_overlays();
                self.sidebar.start_drag();
            }
            Message::CursorMoved { x, y } => {
                self.cursor = Point::new(x, y);
                self.sidebar.drag_to(x, y);
                if let Some((id, start)) = self.kanban_press {
                    let dx = x - start.x;
                    let dy = y - start.y;
                    if dx * dx + dy * dy >= 16.0 {
                        self.kanban_press = None;
                        let _ = self.handle_message(Message::StartKanbanDrag(id));
                    }
                }
            }
            Message::PointerReleased => {
                self.sidebar.stop_drag();
                if let Some((id, _)) = self.kanban_press.take() {
                    self.open_task_detail(id);
                    return Task::none();
                }
                if let Some((id, column, index)) = self.kanban_drag.finish() {
                    let column_of = |workspace: &taskflow_core::Workspace| {
                        workspace.tarea(id).and_then(|tarea| tarea.column_id())
                    };
                    let origin = column_of(&self.workspace);
                    let slot = if self.task_filter.is_active() {
                        None
                    } else {
                        index
                    };
                    let _ = match slot {
                        Some(index) => self.workspace.move_kanban_tarea_to_index_on(
                            id,
                            column,
                            index,
                            &self.today,
                        ),
                        None => {
                            self.workspace
                                .move_kanban_tarea_to_column_on(id, column, &self.today)
                        }
                    };
                    // A plain click also starts and ends a drag; only a card
                    // that changed column has to settle.
                    if column_of(&self.workspace) != origin {
                        self.motion.settle(id, std::time::Instant::now());
                    }
                }
            }
            Message::WindowResized { width, height } => {
                self.sidebar.set_window_size(width, height);
                if let Some(menu) = self.menu {
                    self.menu = Some(ContextMenu::open_at(
                        menu.x,
                        menu.y,
                        self.sidebar.window_width,
                        self.sidebar.window_height,
                    ));
                    if let Some(opened) = self.menu.as_mut() {
                        opened.lado_open = menu.lado_open;
                    }
                }
            }
            Message::OpenSidebarMenu => {
                self.close_entorno_overlays();
                self.close_proyecto_overlays();
                self.close_tarea_overlays();
                self.menu = Some(ContextMenu::open_at(
                    self.cursor.x,
                    self.cursor.y,
                    self.sidebar.window_width,
                    self.sidebar.window_height,
                ));
            }
            Message::OpenLadoSubmenu => {
                if let Some(menu) = self.menu.as_mut() {
                    menu.lado_open = true;
                }
            }
            Message::CloseSidebarMenu => self.menu = None,
            _ => {}
        }

        Task::none()
    }

    pub(crate) fn tarea_belongs_to_selected_proyecto(&self, id: taskflow_core::TareaId) -> bool {
        self.workspace
            .tarea(id)
            .is_some_and(|tarea| self.selected_proyecto == Some(tarea.proyecto_id()))
    }

    pub(crate) fn selected_board(&self) -> TaskBoard {
        self.selected_proyecto
            .and_then(|id| self.workspace.proyecto(id))
            .map(|proyecto| proyecto.board())
            .unwrap_or(TaskBoard::Checklist)
    }
}
