use iced::event::{self, Event};
use iced::keyboard;
use iced::mouse;
use iced::widget::text_editor;
use iced::window;
use iced::{Element, Point, Subscription, Task};
use taskflow_core::{
    EntornoId, KanbanColumn, Priority, ProyectoId, TareaId, TaskFilter, Workspace, today_iso,
};
use taskflow_store::{UiPrefs, default_db_path, load, save};
use taskflow_ui::agenda::AgendaState;
use taskflow_ui::kanban_drag::KanbanDrag;
use taskflow_ui::menu::{ContextMenu, entorno_item_menu_origin, kanban_item_menu_origin};
use taskflow_ui::shortcuts::Shortcut;
use taskflow_ui::sidebar::Sidebar;

use crate::cli::CliArgs;
use crate::look::{Look, load_look, look_json_path, look_stamp};
use crate::material::system_prefers_dark;
use crate::message::Message;
use crate::persist::{PersistSnapshot, should_write, sidebar_position_from_key, snapshot};
use crate::theme;
use crate::view;

pub const ENTORNO_NAME_ID: &str = "entorno-name";
pub const ENTORNO_RENAME_ID: &str = "entorno-rename";
pub const PROYECTO_NAME_ID: &str = "proyecto-name";
pub const PROYECTO_RENAME_ID: &str = "proyecto-rename";
pub const TAREA_TITLE_ID: &str = "tarea-title";
pub const TAREA_RENAME_ID: &str = "tarea-rename";
pub const SEARCH_INPUT_ID: &str = "task-search";
pub const TASK_EDITOR_TITLE_ID: &str = "task-editor-title";
pub const TASK_EDITOR_TAG_ID: &str = "task-editor-tag";
pub const AGENDA_QUICK_ADD_ID: &str = "agenda-quick-add";

pub struct TaskEditor {
    pub id: TareaId,
    pub title: String,
    pub priority: Priority,
    pub due_date: String,
    pub notes: text_editor::Content,
    pub tags: Vec<String>,
    pub tag_input: String,
    pub error: Option<String>,
}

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
    pub(crate) task_filter: TaskFilter,
    pub(crate) task_editor: Option<TaskEditor>,
    pub(crate) today: String,
    pub(crate) agenda: AgendaState,
    pub(crate) persist_error: Option<String>,
    pub(crate) confirming_delete_entorno: Option<EntornoId>,
    pub(crate) kanban_drag: KanbanDrag,
    last_persisted: PersistSnapshot,
    pub(crate) look: Look,
    look_path: Option<std::path::PathBuf>,
    look_stamp: Option<(std::time::SystemTime, u64)>,
    cli: CliArgs,
}

impl Default for TaskflowApp {
    fn default() -> Self {
        Self::boot(CliArgs::default())
    }
}

impl TaskflowApp {
    pub fn boot(cli: CliArgs) -> Self {
        let look_path = look_json_path();
        let look = load_look(look_path.as_deref(), &cli, system_prefers_dark());
        Self::boot_prepared(cli, look, look_path)
    }

    pub fn boot_prepared(cli: CliArgs, look: Look, look_path: Option<std::path::PathBuf>) -> Self {
        theme::install(look.clone());
        let stamp = look_path.as_deref().and_then(look_stamp);
        let mut app = Self::from_storage();
        app.look = look;
        app.look_path = look_path;
        app.look_stamp = stamp;
        app.cli = cli;
        app
    }

    fn from_storage() -> Self {
        let path = default_db_path();
        match load(&path) {
            Ok(loaded) => Self::from_loaded(loaded.workspace, loaded.prefs, None),
            Err(_) => {
                let backup = path.with_extension("db.corrupt");
                let _ = std::fs::rename(&path, backup);
                Self::from_loaded(
                    Workspace::new(),
                    UiPrefs::default(),
                    Some(theme::strings().persist_load_failed()),
                )
            }
        }
    }

    fn from_loaded(workspace: Workspace, prefs: UiPrefs, persist_error: Option<&str>) -> Self {
        let selected_entorno = prefs
            .selected_entorno
            .filter(|id| workspace.entorno(*id).is_some());
        let selected_proyecto = prefs.selected_proyecto.filter(|id| {
            workspace
                .proyecto(*id)
                .is_some_and(|proyecto| selected_entorno == Some(proyecto.entorno_id()))
        });
        let sidebar = Sidebar::restore(
            sidebar_position_from_key(&prefs.sidebar_position),
            prefs.sidebar_expanded,
            prefs.sidebar_size,
        );
        let last_persisted = snapshot(&workspace, selected_entorno, selected_proyecto, &sidebar);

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
            task_filter: TaskFilter::default(),
            task_editor: None,
            today: today_iso(),
            agenda: AgendaState::default(),
            persist_error: persist_error.map(str::to_owned),
            confirming_delete_entorno: None,
            kanban_drag: KanbanDrag::default(),
            last_persisted,
            look: theme::current(),
            look_path: None,
            look_stamp: None,
            cli: CliArgs::default(),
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
        if save(&default_db_path(), &current.workspace, &current.prefs).is_err() {
            self.persist_error = Some(theme::strings().persist_save_failed().to_owned());
            return;
        }
        self.last_persisted = current;
    }

    pub fn title(&self) -> String {
        String::from("Obriva")
    }

    pub fn iced_theme(&self) -> iced::Theme {
        crate::look::map_theme(self.look.theme)
    }

    fn apply_look(&mut self, look: Look) -> Task<Message> {
        theme::install(look.clone());
        self.look = look;
        apply_material(&self.look)
    }

    pub(crate) fn reload_look_if_changed(&mut self) -> Task<Message> {
        let current_day = today_iso();
        if self.today != current_day {
            self.today = current_day;
        }
        let Some(path) = self.look_path.clone() else {
            return Task::none();
        };
        let stamp = look_stamp(&path);
        if stamp == self.look_stamp {
            return Task::none();
        }
        self.look_stamp = stamp;
        let look = load_look(Some(&path), &self.cli, system_prefers_dark());
        self.apply_look(look)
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
                    self.workspace
                        .entorno(id)
                        .map(|entorno| (entorno.name(), self.workspace.proyectos_of(id).len()))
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
                filter: &self.task_filter,
                search_input_id: SEARCH_INPUT_ID,
                today: &self.today,
                task_editor: self.task_editor.as_ref(),
                editor_title_input_id: TASK_EDITOR_TITLE_ID,
                editor_tag_input_id: TASK_EDITOR_TAG_ID,
                agenda: view::agenda::AgendaPanel {
                    workspace: &self.workspace,
                    state: &self.agenda,
                    filter: &self.task_filter,
                    search_input_id: SEARCH_INPUT_ID,
                    quick_input_id: AGENDA_QUICK_ADD_ID,
                    today: &self.today,
                    active_project: self.selected_proyecto,
                },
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
                    self.workspace
                        .tarea(menu.id)
                        .and_then(|tarea| tarea.column())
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

        let look =
            iced::time::every(std::time::Duration::from_millis(400)).map(|_| Message::LookTick);
        let opened = window::open_events().map(|_| Message::WindowReady);

        Subscription::batch([resize, event::listen_with(on_runtime_event), look, opened])
    }
}

pub(crate) fn apply_material(look: &Look) -> Task<Message> {
    let look = look.clone();
    window::oldest().then(move |id| match id {
        Some(id) => {
            let look = look.clone();
            window::run(id, crate::material::hwnd_from_iced_window).then(move |hwnd| {
                match hwnd {
                    Some(hwnd) => crate::material::apply_to_native_hwnd(&look, hwnd),
                    None => crate::material::apply_to_window(&look),
                }
                Task::none()
            })
        }
        None => {
            crate::material::apply_to_window(&look);
            Task::none()
        }
    })
}

fn on_runtime_event(event: Event, _status: event::Status, _window: window::Id) -> Option<Message> {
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
            Shortcut::FocusSearch => Some(Message::FocusSearch),
            Shortcut::OpenAgenda => Some(Message::OpenAgenda),
        },
        _ => None,
    }
}
