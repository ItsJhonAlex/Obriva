use iced::event::{self, Event};
use iced::keyboard;
use iced::mouse;
use iced::window;
use iced::{Element, Point, Subscription, Task};
use taskflow_core::{EntornoId, KanbanColumn, ProyectoId, TareaId, Workspace};
use taskflow_store::{default_db_path, load, save, UiPrefs};
use taskflow_ui::kanban_drag::KanbanDrag;
use taskflow_ui::menu::{entorno_item_menu_origin, kanban_item_menu_origin, ContextMenu};
use taskflow_ui::shortcuts::Shortcut;
use taskflow_ui::sidebar::Sidebar;

use crate::message::Message;
use crate::persist::{
    should_write, sidebar_position_from_key, snapshot, PersistSnapshot,
};
use crate::view;

pub const ENTORNO_NAME_ID: &str = "entorno-name";
pub const ENTORNO_RENAME_ID: &str = "entorno-rename";
pub const PROYECTO_NAME_ID: &str = "proyecto-name";
pub const PROYECTO_RENAME_ID: &str = "proyecto-rename";
pub const TAREA_TITLE_ID: &str = "tarea-title";
pub const TAREA_RENAME_ID: &str = "tarea-rename";

#[derive(Debug, Clone, Copy)]
pub struct EntornoItemMenu {
    pub id: EntornoId,
    pub x: f32,
    pub y: f32,
}

#[derive(Debug, Clone, Copy)]
pub struct ProyectoItemMenu {
    pub id: ProyectoId,
    pub x: f32,
    pub y: f32,
}

#[derive(Debug, Clone, Copy)]
pub struct TareaItemMenu {
    pub id: TareaId,
    pub x: f32,
    pub y: f32,
}

pub struct TaskflowApp {
    pub(crate) sidebar: Sidebar,
    pub(crate) cursor: Point,
    pub(crate) menu: Option<ContextMenu>,
    pub(crate) workspace: Workspace,
    pub(crate) selected_entorno: Option<EntornoId>,
    pub(crate) entorno_name_draft: String,
    pub(crate) entorno_error: Option<String>,
    pub(crate) entorno_menu_open: bool,
    pub(crate) creating_entorno: bool,
    pub(crate) entorno_item_menu: Option<EntornoItemMenu>,
    pub(crate) editing_entorno: Option<EntornoId>,
    pub(crate) entorno_rename_draft: String,
    pub(crate) entorno_rename_error: Option<String>,
    pub(crate) selected_proyecto: Option<ProyectoId>,
    pub(crate) creating_proyecto: bool,
    pub(crate) proyecto_name_draft: String,
    pub(crate) proyecto_error: Option<String>,
    pub(crate) proyecto_item_menu: Option<ProyectoItemMenu>,
    pub(crate) editing_proyecto: Option<ProyectoId>,
    pub(crate) proyecto_rename_draft: String,
    pub(crate) proyecto_rename_error: Option<String>,
    pub(crate) creating_tarea: bool,
    pub(crate) creating_kanban_column: Option<KanbanColumn>,
    pub(crate) tarea_title_draft: String,
    pub(crate) tarea_error: Option<String>,
    pub(crate) tarea_item_menu: Option<TareaItemMenu>,
    pub(crate) editing_tarea: Option<TareaId>,
    pub(crate) tarea_rename_draft: String,
    pub(crate) tarea_rename_error: Option<String>,
    pub(crate) persist_error: Option<String>,
    pub(crate) confirming_delete_entorno: Option<EntornoId>,
    pub(crate) kanban_drag: KanbanDrag,
    last_persisted: PersistSnapshot,
}

impl Default for TaskflowApp {
    fn default() -> Self {
        Self::from_storage()
    }
}

impl TaskflowApp {
    fn from_storage() -> Self {
        let path = default_db_path();
        match load(&path) {
            Ok(loaded) => Self::from_loaded(loaded.workspace, loaded.prefs, None),
            Err(error) => {
                let backup = path.with_extension("db.corrupt");
                let _ = std::fs::rename(&path, backup);
                Self::from_loaded(Workspace::new(), UiPrefs::default(), Some(error.message()))
            }
        }
    }

    fn from_loaded(
        workspace: Workspace,
        prefs: UiPrefs,
        persist_error: Option<&str>,
    ) -> Self {
        let selected_entorno = prefs
            .selected_entorno
            .filter(|id| workspace.entorno(*id).is_some());
        let selected_proyecto = prefs.selected_proyecto.filter(|id| {
            workspace.proyecto(*id).is_some_and(|proyecto| {
                selected_entorno == Some(proyecto.entorno_id())
            })
        });
        let sidebar = Sidebar::restore(
            sidebar_position_from_key(&prefs.sidebar_position),
            prefs.sidebar_expanded,
            prefs.sidebar_size,
        );
        let last_persisted = snapshot(
            &workspace,
            selected_entorno,
            selected_proyecto,
            &sidebar,
        );

        Self {
            sidebar,
            cursor: Point::ORIGIN,
            menu: None,
            workspace,
            selected_entorno,
            entorno_name_draft: String::new(),
            entorno_error: None,
            entorno_menu_open: false,
            creating_entorno: false,
            entorno_item_menu: None,
            editing_entorno: None,
            entorno_rename_draft: String::new(),
            entorno_rename_error: None,
            selected_proyecto,
            creating_proyecto: false,
            proyecto_name_draft: String::new(),
            proyecto_error: None,
            proyecto_item_menu: None,
            editing_proyecto: None,
            proyecto_rename_draft: String::new(),
            proyecto_rename_error: None,
            creating_tarea: false,
            creating_kanban_column: None,
            tarea_title_draft: String::new(),
            tarea_error: None,
            tarea_item_menu: None,
            editing_tarea: None,
            tarea_rename_draft: String::new(),
            tarea_rename_error: None,
            persist_error: persist_error.map(str::to_owned),
            confirming_delete_entorno: None,
            kanban_drag: KanbanDrag::default(),
            last_persisted,
        }
    }

    fn persist_snapshot(&self) -> PersistSnapshot {
        snapshot(
            &self.workspace,
            self.selected_entorno,
            self.selected_proyecto,
            &self.sidebar,
        )
    }

    fn persist(&mut self) {
        let current = self.persist_snapshot();
        if let Err(error) = save(&default_db_path(), &current.workspace, &current.prefs) {
            self.persist_error = Some(error.message().to_owned());
            return;
        }
        self.last_persisted = current;
    }

    pub fn title(&self) -> String {
        String::from("TaskFlow")
    }

    pub fn update(&mut self, message: Message) -> Task<Message> {
        let live_cursor_move = matches!(message, Message::CursorMoved { .. });
        let task = self.handle_message(message);
        let current = self.persist_snapshot();
        if should_write(live_cursor_move, &current, &self.last_persisted) {
            self.persist();
        }
        task
    }

    pub fn view(&self) -> Element<'_, Message> {
        view::layout::main_layout(
            &self.sidebar,
            self.menu.as_ref(),
            view::layout::EntornoPanel {
                entornos: self.workspace.entornos(),
                selected: self.selected_entorno,
                draft_name: &self.entorno_name_draft,
                error: self.entorno_error.as_deref(),
                menu_open: self.entorno_menu_open,
                creating: self.creating_entorno,
                editing: self.editing_entorno,
                edit_draft: &self.entorno_rename_draft,
                edit_error: self.entorno_rename_error.as_deref(),
                rename_input_id: ENTORNO_RENAME_ID,
                name_input_id: ENTORNO_NAME_ID,
                confirm_delete: self.confirming_delete_entorno.and_then(|id| {
                    self.workspace.entorno(id).map(|entorno| {
                        (entorno.name(), self.workspace.proyectos_of(id).len())
                    })
                }),
            },
            view::layout::ProjectPanel {
                proyectos: self.workspace.proyectos(),
                selected_entorno: self.selected_entorno,
                selected: self.selected_proyecto,
                draft_name: &self.proyecto_name_draft,
                error: self.proyecto_error.as_deref(),
                creating: self.creating_proyecto,
                name_input_id: PROYECTO_NAME_ID,
                editing: self.editing_proyecto,
                edit_draft: &self.proyecto_rename_draft,
                edit_error: self.proyecto_rename_error.as_deref(),
                rename_input_id: PROYECTO_RENAME_ID,
            },
            view::layout::TaskPanel {
                tareas: self.workspace.tareas(),
                selected_proyecto: self.selected_proyecto,
                board: self.selected_board(),
                draft_title: &self.tarea_title_draft,
                error: self.tarea_error.as_deref(),
                creating: self.creating_tarea,
                creating_column: self.creating_kanban_column,
                title_input_id: TAREA_TITLE_ID,
                editing: self.editing_tarea,
                edit_draft: &self.tarea_rename_draft,
                edit_error: self.tarea_rename_error.as_deref(),
                rename_input_id: TAREA_RENAME_ID,
                dragging: self.kanban_drag.dragged(),
                hover_column: self.kanban_drag.hovered(),
                cursor: self.cursor,
            },
            view::layout::OverlayMenus {
                entorno_item: self.entorno_item_menu.map(|menu| {
                    entorno_item_menu_origin(
                        menu.x,
                        menu.y,
                        self.sidebar.window_width,
                        self.sidebar.window_height,
                    )
                }),
                proyecto_item: self.proyecto_item_menu.map(|menu| {
                    entorno_item_menu_origin(
                        menu.x,
                        menu.y,
                        self.sidebar.window_width,
                        self.sidebar.window_height,
                    )
                }),
                tarea_item: self.tarea_item_menu.map(|menu| {
                    let kanban = self
                        .workspace
                        .tarea(menu.id)
                        .is_some_and(|tarea| tarea.board() == taskflow_core::TaskBoard::Kanban);
                    if kanban {
                        kanban_item_menu_origin(
                            menu.x,
                            menu.y,
                            self.sidebar.window_width,
                            self.sidebar.window_height,
                        )
                    } else {
                        entorno_item_menu_origin(
                            menu.x,
                            menu.y,
                            self.sidebar.window_width,
                            self.sidebar.window_height,
                        )
                    }
                }),
                tarea_kanban_column: self.tarea_item_menu.and_then(|menu| {
                    self.workspace.tarea(menu.id).and_then(|tarea| tarea.column())
                }),
            },
            self.persist_error.as_deref(),
        )
    }

    pub fn subscription(&self) -> Subscription<Message> {
        let resize = window::resize_events().map(|(_id, size)| Message::WindowResized {
            width: size.width,
            height: size.height,
        });

        Subscription::batch([resize, event::listen_with(on_runtime_event)])
    }
}

fn on_runtime_event(
    event: Event,
    _status: event::Status,
    _window: window::Id,
) -> Option<Message> {
    match event {
        Event::Mouse(mouse::Event::CursorMoved { position }) => Some(Message::CursorMoved {
            x: position.x,
            y: position.y,
        }),
        Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) => {
            Some(Message::PointerReleased)
        }
        Event::Keyboard(keyboard::Event::KeyPressed {
            key,
            physical_key,
            modifiers,
            repeat,
            ..
        }) => match crate::shortcuts::from_key_press(&key, physical_key, modifiers, repeat)? {
            Shortcut::ToggleSidebar => Some(Message::ToggleSidebar),
            Shortcut::SetSidebarPosition(position) => Some(Message::SetSidebarPosition(position)),
            Shortcut::CloseMenu => Some(Message::CloseOverlays),
        },
        _ => None,
    }
}
