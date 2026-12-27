use iced::event::{self, Event};
use iced::keyboard;
use iced::mouse;
use iced::widget::text_editor;
use iced::window;
use iced::{Element, Point, Subscription, Task};
use taskflow_core::{
    AccentColor, EntornoId, KanbanColumnId, Priority, ProyectoId, TareaId, TaskFilter, Workspace,
    today_iso,
};
use taskflow_store::{UiPrefs, default_db_path, load, save};
use taskflow_ui::agenda::AgendaState;
use taskflow_ui::calendar::CalendarState;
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
pub const TASK_EDITOR_SUBTASK_ID: &str = "task-editor-subtask";
pub const AGENDA_QUICK_ADD_ID: &str = "agenda-quick-add";
pub const CALENDAR_QUICK_ADD_ID: &str = "calendar-quick-add";
pub const NEW_KANBAN_COLUMN_ID: &str = "new-kanban-column";
pub const KANBAN_COLUMN_RENAME_ID: &str = "kanban-column-rename";

pub struct TaskEditor {
    pub id: TareaId,
    pub title: String,
    pub priority: Priority,
    pub due_date: String,
    pub notes: text_editor::Content,
    pub tags: Vec<String>,
    pub tag_input: String,
    pub subtask_input: String,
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

#[derive(Debug, Clone, Copy)]
pub struct KanbanColumnMenu {
    pub id: KanbanColumnId,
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
    pub(crate) entorno_color_draft: AccentColor,
    pub(crate) entorno_icon_draft: Option<String>,
    pub(crate) entorno_error: Option<String>,
    pub(crate) entorno_menu_open: bool,
    pub(crate) creating_entorno: bool,
    pub(crate) entorno_item_menu: Option<EntornoItemMenu>,
    pub(crate) editing_entorno: Option<EntornoId>,
    pub(crate) entorno_rename_draft: String,
    pub(crate) entorno_edit_color: AccentColor,
    pub(crate) entorno_edit_icon: Option<String>,
    pub(crate) entorno_rename_error: Option<String>,
    pub(crate) selected_proyecto: Option<ProyectoId>,
    pub(crate) creating_proyecto: bool,
    pub(crate) proyecto_name_draft: String,
    pub(crate) proyecto_color_draft: AccentColor,
    pub(crate) proyecto_icon_draft: Option<String>,
    pub(crate) proyecto_error: Option<String>,
    pub(crate) proyecto_item_menu: Option<ProyectoItemMenu>,
    pub(crate) editing_proyecto: Option<ProyectoId>,
    pub(crate) proyecto_rename_draft: String,
    pub(crate) proyecto_edit_color: AccentColor,
    pub(crate) proyecto_edit_icon: Option<String>,
    pub(crate) proyecto_rename_error: Option<String>,
    pub(crate) creating_tarea: bool,
    pub(crate) creating_kanban_column: Option<KanbanColumnId>,
    pub(crate) adding_kanban_column: bool,
    pub(crate) new_column_name_draft: String,
    pub(crate) new_column_is_done: bool,
    pub(crate) kanban_column_error: Option<String>,
    pub(crate) kanban_column_menu: Option<KanbanColumnMenu>,
    pub(crate) editing_kanban_column: Option<KanbanColumnId>,
    pub(crate) kanban_column_rename_draft: String,
    pub(crate) kanban_column_rename_error: Option<String>,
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
    pub(crate) calendar: CalendarState,
    pub(crate) settings: crate::settings::AppSettings,
    pub(crate) settings_open: bool,
    pub(crate) settings_notice: Option<crate::view::settings::SettingsNotice>,
    pub(crate) look_file_active: bool,
    pub(crate) db_path_label: String,
    pub(crate) persist_error: Option<String>,
    pub(crate) confirming_delete_entorno: Option<EntornoId>,
    pub(crate) kanban_drag: KanbanDrag,
    last_persisted: PersistSnapshot,
    pub(crate) look: Look,
    look_path: Option<std::path::PathBuf>,
    pub(crate) base_look: Look,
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
        let settings =
            crate::settings::load_settings(&crate::settings::settings_path(&default_db_path()));
        let look_file_active = look_path.as_deref().is_some_and(|path| path.is_file());
        let base_look = look;
        let look = crate::settings::apply_settings_to_look(base_look.clone(), &settings);
        theme::install(look.clone());
        let stamp = look_path.as_deref().and_then(look_stamp);
        let mut app = Self::from_storage();
        app.settings = settings;
        app.look_file_active = look_file_active;
        app.base_look = base_look;
        app.apply_startup_settings();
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
            entorno_color_draft: AccentColor::Default,
            entorno_icon_draft: None,
            entorno_error: None,
            entorno_menu_open: false,
            creating_entorno: false,
            entorno_item_menu: None,
            editing_entorno: None,
            entorno_rename_draft: String::new(),
            entorno_edit_color: AccentColor::Default,
            entorno_edit_icon: None,
            entorno_rename_error: None,
            selected_proyecto,
            creating_proyecto: false,
            proyecto_name_draft: String::new(),
            proyecto_color_draft: AccentColor::Default,
            proyecto_icon_draft: None,
            proyecto_error: None,
            proyecto_item_menu: None,
            editing_proyecto: None,
            proyecto_rename_draft: String::new(),
            proyecto_edit_color: AccentColor::Default,
            proyecto_edit_icon: None,
            proyecto_rename_error: None,
            creating_tarea: false,
            creating_kanban_column: None,
            adding_kanban_column: false,
            new_column_name_draft: String::new(),
            new_column_is_done: false,
            kanban_column_error: None,
            kanban_column_menu: None,
            editing_kanban_column: None,
            kanban_column_rename_draft: String::new(),
            kanban_column_rename_error: None,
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
            calendar: CalendarState::default(),
            settings: crate::settings::AppSettings::default(),
            settings_open: false,
            settings_notice: None,
            look_file_active: false,
            db_path_label: default_db_path().display().to_string(),
            persist_error: persist_error.map(str::to_owned),
            confirming_delete_entorno: None,
            kanban_drag: KanbanDrag::default(),
            last_persisted,
            look: theme::current(),
            look_path: None,
            base_look: theme::current(),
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

    /// Applies the startup view and the Agenda completed-tasks default from Settings.
    pub(crate) fn apply_startup_settings(&mut self) {
        if self.settings.startup_view.opens_agenda() {
            self.agenda.open();
        }
        if self.settings.startup_view.opens_calendar() {
            let today = self.today.clone();
            self.calendar.open(&today);
        }
        if self.settings.agenda_show_completed && !self.agenda.show_completed() {
            self.agenda.toggle_show_completed();
        }
    }

    pub(crate) fn apply_look(&mut self, look: Look) -> Task<Message> {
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
        self.look_file_active = path.is_file();
        self.base_look = look;
        self.reapply_look()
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
                draft_color: self.entorno_color_draft,
                draft_icon: self.entorno_icon_draft.as_deref(),
                error: self.entorno_error.as_deref(),
                menu_open: self.entorno_menu_open,
                creating: self.creating_entorno,
                editing: self.editing_entorno,
                edit_draft: &self.entorno_rename_draft,
                edit_color: self.entorno_edit_color,
                edit_icon: self.entorno_edit_icon.as_deref(),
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
                draft_color: self.proyecto_color_draft,
                draft_icon: self.proyecto_icon_draft.as_deref(),
                error: self.proyecto_error.as_deref(),
                creating: self.creating_proyecto,
                name_input_id: PROYECTO_NAME_ID,
                editing: self.editing_proyecto,
                edit_draft: &self.proyecto_rename_draft,
                edit_color: self.proyecto_edit_color,
                edit_icon: self.proyecto_edit_icon.as_deref(),
                edit_error: self.proyecto_rename_error.as_deref(),
                rename_input_id: PROYECTO_RENAME_ID,
            },
            view::layout::TaskPanel {
                tareas: self.workspace.tareas(),
                kanban_columns: self.workspace.kanban_columns(),
                selected_proyecto: self.selected_proyecto,
                board: self.selected_board(),
                draft_title: &self.tarea_title_draft,
                error: self.tarea_error.as_deref(),
                creating: self.creating_tarea,
                creating_column: self.creating_kanban_column,
                adding_column: self.adding_kanban_column,
                new_column_name: &self.new_column_name_draft,
                new_column_is_done: self.new_column_is_done,
                column_error: self.kanban_column_error.as_deref(),
                new_column_input_id: NEW_KANBAN_COLUMN_ID,
                editing_column: self.editing_kanban_column,
                column_rename_draft: &self.kanban_column_rename_draft,
                column_rename_error: self.kanban_column_rename_error.as_deref(),
                column_rename_input_id: KANBAN_COLUMN_RENAME_ID,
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
                settings_open: self.settings_open,
                settings: view::settings::SettingsPanel {
                    settings: &self.settings,
                    look_active: self.look_file_active,
                    stats: crate::settings::workspace_stats(&self.workspace),
                    db_path: &self.db_path_label,
                    notice: self.settings_notice.as_ref(),
                },
                calendar: view::calendar::CalendarPanel {
                    workspace: &self.workspace,
                    state: &self.calendar,
                    filter: &self.task_filter,
                    search_input_id: SEARCH_INPUT_ID,
                    quick_input_id: CALENDAR_QUICK_ADD_ID,
                    today: &self.today,
                    active_project: self.selected_proyecto,
                },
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
                        .and_then(|tarea| tarea.column_id())
                }),
                kanban_column_menu: self.kanban_column_menu.map(|menu| {
                    let (x, y) = kanban_item_menu_origin(
                        menu.x,
                        menu.y,
                        self.sidebar.window_width,
                        self.sidebar.window_height,
                    );
                    (menu.id, x, y)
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
            Shortcut::OpenSettings => Some(Message::OpenSettings),
            Shortcut::OpenCalendar => Some(Message::OpenCalendar),
        },
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::message::Message;
    use crate::settings::{AppSettings, StartupView};

    fn test_app() -> TaskflowApp {
        TaskflowApp::from_loaded(Workspace::new(), UiPrefs::default(), None)
    }

    #[test]
    fn startup_view_setting_opens_agenda_or_keeps_last_project() {
        let mut app = test_app();
        app.apply_startup_settings();
        assert!(!app.agenda.is_open());

        let mut app = test_app();
        app.settings = AppSettings {
            startup_view: StartupView::Agenda,
            ..AppSettings::default()
        };
        app.apply_startup_settings();
        assert!(app.agenda.is_open());
        assert!(!app.settings_open);
    }

    #[test]
    fn agenda_completed_default_is_applied_on_startup() {
        let mut app = test_app();
        app.apply_startup_settings();
        assert!(!app.agenda.show_completed());

        let mut app = test_app();
        app.settings.agenda_show_completed = true;
        app.apply_startup_settings();
        assert!(app.agenda.show_completed());
    }

    #[test]
    fn default_priority_is_applied_to_new_tasks() {
        let mut app = test_app();
        let entorno = app.workspace.create_entorno("Personal").unwrap();
        let proyecto = app.workspace.create_proyecto(entorno, "Obriva").unwrap();

        let plain = app.workspace.create_tarea(proyecto, "Plain").unwrap();
        app.apply_default_priority(plain);
        assert_eq!(
            app.workspace.tarea(plain).unwrap().priority(),
            Priority::None
        );

        app.settings.default_priority = Priority::Urgent;
        let urgent = app.workspace.create_tarea(proyecto, "Urgent").unwrap();
        app.apply_default_priority(urgent);
        assert_eq!(
            app.workspace.tarea(urgent).unwrap().priority(),
            Priority::Urgent
        );
    }

    #[test]
    fn default_board_is_applied_to_new_projects() {
        let mut app = test_app();
        let entorno = app.workspace.create_entorno("Personal").unwrap();
        app.selected_entorno = Some(entorno);
        app.settings.default_board = taskflow_core::TaskBoard::Kanban;
        app.settings_open = true;
        app.proyecto_name_draft = "Board".to_owned();
        let _ = app.update(Message::CreateProyecto);
        let proyecto = app
            .workspace
            .proyectos()
            .iter()
            .find(|proyecto| proyecto.entorno_id() == entorno && proyecto.name() == "Board")
            .expect("project created");
        assert_eq!(proyecto.board(), taskflow_core::TaskBoard::Kanban);
        assert!(!app.settings_open);
    }

    #[test]
    fn settings_open_and_close_cleanly() {
        let mut app = test_app();
        let _ = app.update(Message::OpenSettings);
        assert!(app.settings_open);

        let _ = app.update(Message::CloseOverlays);
        assert!(!app.settings_open);

        let _ = app.update(Message::OpenSettings);
        let _ = app.update(Message::OpenAgenda);
        assert!(!app.settings_open);
        assert!(app.agenda.is_open());
    }
}
