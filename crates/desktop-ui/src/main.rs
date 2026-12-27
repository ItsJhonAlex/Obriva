mod kanban_drag;
mod menu;
mod shortcuts;
mod sidebar;
mod view;

use iced::event::{self, Event};
use iced::keyboard;
use iced::mouse;
use iced::window;
use iced::{Element, Point, Subscription, Task};
use kanban_drag::KanbanDrag;
use menu::{entorno_item_menu_origin, kanban_item_menu_origin, ContextMenu};
use shortcuts::Shortcut;
use sidebar::Sidebar;
use taskflow_core::{
    default_db_path, load, save, EntornoId, KanbanColumn, ProyectoId, TareaId, TaskBoard, UiPrefs,
    Workspace,
};

const ENTORNO_NAME_ID: &str = "entorno-name";
const ENTORNO_RENAME_ID: &str = "entorno-rename";
const PROYECTO_NAME_ID: &str = "proyecto-name";
const PROYECTO_RENAME_ID: &str = "proyecto-rename";
const TAREA_TITLE_ID: &str = "tarea-title";
const TAREA_RENAME_ID: &str = "tarea-rename";

#[derive(Debug, Clone, Copy)]
struct EntornoItemMenu {
    id: EntornoId,
    x: f32,
    y: f32,
}

#[derive(Debug, Clone, Copy)]
struct ProyectoItemMenu {
    id: ProyectoId,
    x: f32,
    y: f32,
}

#[derive(Debug, Clone, Copy)]
struct TareaItemMenu {
    id: TareaId,
    x: f32,
    y: f32,
}

#[derive(Debug, Clone)]
enum Message {
    ToggleSidebar,
    SetSidebarPosition(sidebar::SidebarPosition),
    StartSidebarResize,
    CursorMoved { x: f32, y: f32 },
    PointerReleased,
    WindowResized { width: f32, height: f32 },
    StartKanbanDrag(TareaId),
    HoverKanbanColumn(KanbanColumn),
    LeaveKanbanColumn(KanbanColumn),
    OpenSidebarMenu,
    OpenLadoSubmenu,
    CloseSidebarMenu,
    EntornoNameChanged(String),
    CreateEntorno,
    SelectEntorno(EntornoId),
    ToggleEntornoMenu,
    StartCreateEntorno,
    CloseEntornoMenu,
    CloseOverlays,
    OpenEntornoItemMenu(EntornoId),
    StartEditEntorno,
    EntornoRenameChanged(String),
    SaveEntornoRename,
    DeleteEntorno,
    ConfirmDeleteEntorno,
    CancelDeleteEntorno,
    StartCreateProyecto,
    ProyectoNameChanged(String),
    CreateProyecto,
    SelectProyecto(ProyectoId),
    OpenProyectoItemMenu(ProyectoId),
    CloseProyectoItemMenu,
    StartEditProyecto,
    ProyectoRenameChanged(String),
    SaveProyectoRename,
    DeleteProyecto,
    SelectTaskBoard(TaskBoard),
    StartCreateTarea,
    StartCreateKanbanTarea(KanbanColumn),
    TareaTitleChanged(String),
    CreateTarea,
    ToggleTarea(TareaId),
    OpenTareaItemMenu(TareaId),
    CloseTareaItemMenu,
    StartEditTarea,
    TareaRenameChanged(String),
    SaveTareaRename,
    MoveKanbanTarea(KanbanColumn),
    DeleteTarea,
}

struct TaskflowApp {
    sidebar: Sidebar,
    cursor: Point,
    menu: Option<ContextMenu>,
    workspace: Workspace,
    selected_entorno: Option<EntornoId>,
    entorno_name_draft: String,
    entorno_error: Option<String>,
    entorno_menu_open: bool,
    creating_entorno: bool,
    entorno_item_menu: Option<EntornoItemMenu>,
    editing_entorno: Option<EntornoId>,
    entorno_rename_draft: String,
    entorno_rename_error: Option<String>,
    selected_proyecto: Option<ProyectoId>,
    creating_proyecto: bool,
    proyecto_name_draft: String,
    proyecto_error: Option<String>,
    proyecto_item_menu: Option<ProyectoItemMenu>,
    editing_proyecto: Option<ProyectoId>,
    proyecto_rename_draft: String,
    proyecto_rename_error: Option<String>,
    creating_tarea: bool,
    creating_kanban_column: Option<KanbanColumn>,
    tarea_title_draft: String,
    tarea_error: Option<String>,
    tarea_item_menu: Option<TareaItemMenu>,
    editing_tarea: Option<TareaId>,
    tarea_rename_draft: String,
    tarea_rename_error: Option<String>,
    persist_error: Option<String>,
    confirming_delete_entorno: Option<EntornoId>,
    kanban_drag: KanbanDrag,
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

        Self {
            sidebar: Sidebar::restore(
                sidebar_position_from_key(&prefs.sidebar_position),
                prefs.sidebar_expanded,
                prefs.sidebar_size,
            ),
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
        }
    }

    fn persist(&mut self) {
        let prefs = UiPrefs {
            selected_entorno: self.selected_entorno,
            selected_proyecto: self.selected_proyecto,
            sidebar_position: sidebar_position_key(self.sidebar.position).to_owned(),
            sidebar_expanded: self.sidebar.expanded,
            sidebar_size: self.sidebar.stored_size(),
        };
        if let Err(error) = save(&default_db_path(), &self.workspace, &prefs) {
            self.persist_error = Some(error.message().to_owned());
        }
    }
}

fn sidebar_position_key(position: sidebar::SidebarPosition) -> &'static str {
    match position {
        sidebar::SidebarPosition::Left => "Left",
        sidebar::SidebarPosition::Right => "Right",
        sidebar::SidebarPosition::Top => "Top",
        sidebar::SidebarPosition::Bottom => "Bottom",
    }
}

fn sidebar_position_from_key(value: &str) -> sidebar::SidebarPosition {
    match value {
        "Right" => sidebar::SidebarPosition::Right,
        "Top" => sidebar::SidebarPosition::Top,
        "Bottom" => sidebar::SidebarPosition::Bottom,
        _ => sidebar::SidebarPosition::Left,
    }
}

impl TaskflowApp {
    fn title(&self) -> String {
        String::from("TaskFlow")
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        let should_persist = !matches!(
            message,
            Message::CursorMoved { .. }
                | Message::StartKanbanDrag(_)
                | Message::HoverKanbanColumn(_)
                | Message::LeaveKanbanColumn(_)
        );
        let task = self.handle_message(message);
        if should_persist {
            self.persist();
        }
        task
    }

    fn handle_message(&mut self, message: Message) -> Task<Message> {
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
            }
            Message::PointerReleased => {
                self.sidebar.stop_drag();
                if let Some((id, column)) = self.kanban_drag.finish() {
                    let _ = self.workspace.move_kanban_tarea(id, column);
                }
            }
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
                    self.entorno_error = Some(error.message().to_owned());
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
            Message::CloseOverlays => {
                if self.confirming_delete_entorno.is_some() {
                    self.confirming_delete_entorno = None;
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
                } else {
                    self.close_overlays();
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
                    match self.workspace.rename_entorno(id, &self.entorno_rename_draft) {
                        Ok(()) => self.cancel_entorno_edit(),
                        Err(error) => {
                            self.entorno_rename_error = Some(error.message().to_owned());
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
                        self.selected_entorno =
                            self.workspace.entornos().first().map(|entorno| entorno.id());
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
            Message::CreateProyecto => {
                let Some(entorno_id) = self.selected_entorno else {
                    self.proyecto_error = Some("Selecciona un entorno para crear un proyecto.".to_owned());
                    return Task::none();
                };

                match self
                    .workspace
                    .create_proyecto(entorno_id, &self.proyecto_name_draft)
                {
                    Ok(id) => {
                        self.selected_proyecto = Some(id);
                        self.cancel_proyecto_create();
                        self.close_tarea_overlays();
                    }
                    Err(error) => {
                        self.proyecto_error = Some(error.message().to_owned());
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
                    self.proyecto_rename_error = None;
                    self.proyecto_item_menu = None;
                    self.cancel_proyecto_create();
                    return iced::widget::operation::focus(PROYECTO_RENAME_ID);
                }
            }
            Message::ProyectoRenameChanged(name) => {
                self.proyecto_rename_draft = name;
                self.proyecto_rename_error = None;
            }
            Message::SaveProyectoRename => {
                if let Some(id) = self.editing_proyecto {
                    match self.workspace.rename_proyecto(id, &self.proyecto_rename_draft) {
                        Ok(()) => self.cancel_proyecto_edit(),
                        Err(error) => {
                            self.proyecto_rename_error = Some(error.message().to_owned());
                        }
                    }
                }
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
                    self.tarea_error =
                        Some("Selecciona un proyecto para crear una tarea.".to_owned());
                    return Task::none();
                };

                let created = if let Some(column) = self.creating_kanban_column {
                    self.workspace.create_kanban_tarea(
                        proyecto_id,
                        &self.tarea_title_draft,
                        column,
                    )
                } else {
                    self.workspace
                        .create_tarea(proyecto_id, &self.tarea_title_draft)
                };

                match created {
                    Ok(_) => self.cancel_tarea_create(),
                    Err(error) => {
                        self.tarea_error = Some(error.message().to_owned());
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
                            self.tarea_rename_error = Some(error.message().to_owned());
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
        }

        Task::none()
    }

    fn close_overlays(&mut self) {
        self.menu = None;
        self.kanban_drag.cancel();
        self.close_entorno_overlays();
        self.close_proyecto_overlays();
        self.close_tarea_overlays();
    }

    fn cancel_proyecto_create(&mut self) {
        self.creating_proyecto = false;
        self.proyecto_name_draft.clear();
        self.proyecto_error = None;
    }

    fn sync_selected_proyecto(&mut self) {
        let belongs = self.selected_proyecto.is_some_and(|id| {
            self.workspace.proyecto(id).is_some_and(|proyecto| {
                self.selected_entorno == Some(proyecto.entorno_id())
            })
        });
        if !belongs {
            self.selected_proyecto = None;
            self.close_tarea_overlays();
        }
    }

    fn tarea_belongs_to_selected_proyecto(&self, id: TareaId) -> bool {
        self.workspace.tarea(id).is_some_and(|tarea| {
            self.selected_proyecto == Some(tarea.proyecto_id())
        })
    }

    fn close_entorno_overlays(&mut self) {
        self.entorno_menu_open = false;
        self.creating_entorno = false;
        self.entorno_error = None;
        self.entorno_item_menu = None;
        self.confirming_delete_entorno = None;
        self.cancel_entorno_edit();
    }

    fn cancel_entorno_edit(&mut self) {
        self.editing_entorno = None;
        self.entorno_rename_draft.clear();
        self.entorno_rename_error = None;
    }

    fn close_proyecto_overlays(&mut self) {
        self.proyecto_item_menu = None;
        self.cancel_proyecto_create();
        self.cancel_proyecto_edit();
    }

    fn cancel_proyecto_edit(&mut self) {
        self.editing_proyecto = None;
        self.proyecto_rename_draft.clear();
        self.proyecto_rename_error = None;
    }

    fn close_tarea_overlays(&mut self) {
        self.tarea_item_menu = None;
        self.cancel_tarea_create();
        self.cancel_tarea_edit();
    }

    fn cancel_tarea_create(&mut self) {
        self.creating_tarea = false;
        self.creating_kanban_column = None;
        self.tarea_title_draft.clear();
        self.tarea_error = None;
    }

    fn cancel_tarea_edit(&mut self) {
        self.editing_tarea = None;
        self.tarea_rename_draft.clear();
        self.tarea_rename_error = None;
    }

    fn view(&self) -> Element<'_, Message> {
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
                board: self
                    .selected_proyecto
                    .and_then(|id| self.workspace.proyecto(id))
                    .map(|proyecto| proyecto.board())
                    .unwrap_or(TaskBoard::Checklist),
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
                        .is_some_and(|tarea| tarea.board() == TaskBoard::Kanban);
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

    fn subscription(&self) -> Subscription<Message> {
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
        }) => match shortcuts::from_key_press(&key, physical_key, modifiers, repeat)? {
            Shortcut::ToggleSidebar => Some(Message::ToggleSidebar),
            Shortcut::SetSidebarPosition(position) => Some(Message::SetSidebarPosition(position)),
            Shortcut::CloseMenu => Some(Message::CloseOverlays),
        },
        _ => None,
    }
}

pub fn main() -> iced::Result {
    iced::application(TaskflowApp::default, TaskflowApp::update, TaskflowApp::view)
        .title(TaskflowApp::title)
        .subscription(TaskflowApp::subscription)
        .window_size((1024.0, 680.0))
        .run()
}
