use iced::event::{self, Event};
use iced::keyboard;
use iced::mouse;
use iced::widget::text_editor;
use iced::window;
use iced::{Element, Point, Subscription, Task};
use taskflow_core::{
    AccentColor, CitaDetails, CitaId, CitaSchedule, EntornoId, KanbanColumnId, Priority,
    ProyectoId, Recurrence, TareaDetails, TareaId, TaskFilter, Workspace, today_iso,
};
use taskflow_store::{UiPrefs, default_db_path, load, save};
use taskflow_ui::agenda::AgendaState;
use taskflow_ui::calendar::CalendarState;
use taskflow_ui::kanban_drag::KanbanDrag;
use taskflow_ui::layout::Viewport;
use taskflow_ui::menu::{ContextMenu, entorno_item_menu_origin, proyecto_item_menu_origin};
use taskflow_ui::palette::{Palette, PaletteMode};
use taskflow_ui::picker::Picker;
use taskflow_ui::shortcuts::Shortcut;
use taskflow_ui::sidebar::Sidebar;

use crate::cli::CliArgs;
use crate::look::{Look, LookCheck, load_look, look_json_path, look_stamp};
use crate::material::system_prefers_dark;
use crate::message::Message;
use crate::motion::Motion;
use crate::persist::{PersistSnapshot, should_write, sidebar_position_from_key, snapshot};
use crate::theme;
use crate::update::{ChangelogState, KanbanScroll};
use crate::view;

/// How often due reminders are looked for.
const REMINDER_INTERVAL: std::time::Duration = std::time::Duration::from_secs(20);

pub const PALETTE_INPUT_ID: &str = "palette-input";
pub const PALETTE_LIST_ID: &str = "palette-list";
pub const CHANGELOG_LIST_ID: &str = "changelog-list";
pub const CAPTURE_TITLE_ID: &str = "capture-title";
pub const TASK_LIST_ID: &str = "task-list";
pub const AGENDA_LIST_ID: &str = "agenda-list";
pub const KANBAN_BOARD_ID: &str = "kanban-board";

/// Scroll area of the column at `index`.
pub fn kanban_column_scroll_id(index: usize) -> String {
    format!("kanban-column-{index}")
}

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
pub const SETTINGS_PAGE_ID: &str = "settings-page";
pub const IMPORT_PATH_ID: &str = "settings-import-path";
pub const CITA_EDITOR_TITLE_ID: &str = "cita-editor-title";
pub const CITA_EDITOR_DATE_ID: &str = "cita-editor-date";
pub const CITA_EDITOR_START_ID: &str = "cita-editor-start";
pub const CITA_EDITOR_END_ID: &str = "cita-editor-end";
pub const CITA_EDITOR_LOCATION_ID: &str = "cita-editor-location";

pub struct TaskEditor {
    pub id: TareaId,
    pub title: String,
    pub priority: Priority,
    pub due_date: String,
    pub recurrence: Recurrence,
    pub notes: text_editor::Content,
    pub tags: Vec<String>,
    pub tag_input: String,
    pub subtask_input: String,
    pub error: Option<String>,
    /// `details()` when the editor opened.
    initial: TareaDetails,
}

impl TaskEditor {
    pub fn new(id: TareaId, details: TareaDetails) -> Self {
        let mut editor = Self {
            id,
            title: details.title.clone(),
            priority: details.priority,
            due_date: details.due_date.clone().unwrap_or_default(),
            recurrence: details.recurrence,
            notes: text_editor::Content::with_text(&details.notes),
            tags: details.tags.clone(),
            tag_input: String::new(),
            subtask_input: String::new(),
            error: None,
            initial: details,
        };
        // The text widget may normalize line endings.
        editor.initial = editor.details();
        editor
    }

    /// What Save writes, including a tag that was typed but not added.
    pub fn details(&self) -> TareaDetails {
        let mut tags = self.tags.clone();
        tags.extend(
            self.tag_input
                .split(',')
                .map(str::trim)
                .filter(|part| !part.is_empty())
                .map(str::to_owned),
        );
        TareaDetails {
            title: self.title.clone(),
            priority: self.priority,
            due_date: (!self.due_date.trim().is_empty()).then(|| self.due_date.clone()),
            notes: self.notes.text(),
            tags,
            recurrence: self.recurrence,
        }
    }

    /// Subtasks are saved as they change, except for the one being typed.
    pub fn has_changes(&self) -> bool {
        !self.subtask_input.trim().is_empty() || self.details() != self.initial
    }
}

pub struct CitaEditor {
    pub editing_id: Option<CitaId>,
    pub entorno_id: EntornoId,
    pub proyecto_id: Option<ProyectoId>,
    pub title: String,
    pub date: String,
    pub start_time: String,
    pub end_time: String,
    pub location: String,
    pub notes: text_editor::Content,
    pub color: AccentColor,
    pub recurrence: Recurrence,
    pub until: String,
    pub reminder: Option<u16>,
    pub error: Option<String>,
    /// `details()` when the editor opened.
    initial: CitaDetails,
}

impl CitaEditor {
    pub fn new(editing_id: Option<CitaId>, details: CitaDetails) -> Self {
        let mut editor = Self {
            editing_id,
            entorno_id: details.entorno_id,
            proyecto_id: details.proyecto_id,
            title: details.title.clone(),
            date: details.date.clone(),
            start_time: details.start_time.clone(),
            end_time: details.end_time.clone(),
            location: details.location.clone(),
            notes: text_editor::Content::with_text(&details.notes),
            color: details.color,
            recurrence: details.schedule.recurrence,
            until: details.schedule.until.clone().unwrap_or_default(),
            reminder: details.schedule.reminder,
            error: None,
            initial: details,
        };
        // The text widget may normalize line endings.
        editor.initial = editor.details();
        editor
    }

    /// What Save writes.
    pub fn details(&self) -> CitaDetails {
        CitaDetails {
            entorno_id: self.entorno_id,
            proyecto_id: self.proyecto_id,
            title: self.title.clone(),
            date: self.date.clone(),
            start_time: self.start_time.clone(),
            end_time: self.end_time.clone(),
            location: self.location.clone(),
            notes: self.notes.text().trim_end().to_owned(),
            color: self.color,
            schedule: CitaSchedule {
                recurrence: self.recurrence,
                until: (self.recurrence.is_recurring() && !self.until.trim().is_empty())
                    .then(|| self.until.trim().to_owned()),
                reminder: self.reminder,
            },
        }
    }

    pub fn has_changes(&self) -> bool {
        self.details() != self.initial
    }

    /// Date of the repetition that was opened.
    pub fn occurrence(&self) -> &str {
        &self.initial.date
    }

    /// Whether saving has to ask which dates change. A new way of repeating
    /// only makes sense for the whole series.
    pub fn edits_one_of_a_series(&self) -> bool {
        let before = &self.initial.schedule;
        let after = self.details().schedule;
        self.editing_id.is_some()
            && before.recurrence.is_recurring()
            && before.recurrence == after.recurrence
            && before.until == after.until
    }
}

/// Quick capture of a task from any view.
pub struct Capture {
    pub title: String,
    pub proyecto: Option<ProyectoId>,
    pub due_date: String,
    pub error: Option<String>,
}

impl Capture {
    pub fn has_changes(&self) -> bool {
        !self.title.trim().is_empty()
    }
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Dialog {
    Changelog,
    DiscardChanges,
    DeleteEntorno,
    DeleteProyecto,
    DeleteCita,
    SaveCita,
    Palette,
    Capture,
    EditEntorno,
    EditProyecto,
    Tarea,
    TareaDetail,
    Cita,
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
    pub(crate) archived_projects_expanded: bool,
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
    /// Task shown in the read-only detail, if any.
    pub(crate) task_detail: Option<TareaId>,
    pub(crate) cita_editor: Option<CitaEditor>,
    pub(crate) today: String,
    pub(crate) agenda: AgendaState,
    pub(crate) calendar: CalendarState,
    pub(crate) settings: crate::settings::AppSettings,
    pub(crate) settings_writer: crate::settings::SettingsWriter,
    pub(crate) settings_open: bool,
    pub(crate) settings_category: taskflow_ui::settings::Category,
    pub(crate) settings_notice: Option<crate::view::settings::SettingsNotice>,
    pub(crate) history: taskflow_ui::history::History<Workspace>,
    pub(crate) backups: Vec<crate::settings::BackupEntry>,
    pub(crate) backup_restore_confirm: Option<std::path::PathBuf>,
    pub(crate) import_path_draft: String,
    pub(crate) look_file_active: bool,
    pub(crate) db_path_label: String,
    pub(crate) persist_error: Option<String>,
    pub(crate) daily_backup_error: Option<String>,
    pub(crate) unreadable_citas: usize,
    /// What was asked for while an editor had unsaved changes. It runs once
    /// the user agrees to discard them.
    pub(crate) confirming_discard: Option<Message>,
    pub(crate) confirming_delete_entorno: Option<EntornoId>,
    pub(crate) confirming_delete_proyecto: Option<ProyectoId>,
    /// Appointment and the date it was opened on.
    pub(crate) confirming_delete_cita: Option<(CitaId, String)>,
    /// Asking whether the changes are for one date or the whole series.
    pub(crate) confirming_save_cita: bool,
    pub(crate) palette: Option<Palette>,
    pub(crate) capture: Option<Capture>,
    pub(crate) picker: Option<Picker>,
    /// Task highlighted with the keyboard.
    pub(crate) nav_tarea: Option<TareaId>,
    /// Project whose archived tasks replace its board.
    pub(crate) showing_archived: Option<ProyectoId>,
    pub(crate) kanban_scroll: KanbanScroll,
    /// The icon is next to the clock, so the window can be hidden.
    pub(crate) tray_ready: bool,
    pub(crate) tray_hint_shown: bool,
    /// Day of the last reminder of due tasks.
    pub(crate) task_reminder_date: Option<String>,
    /// Minute up to which appointment reminders were delivered.
    pub(crate) last_reminder_check: Option<i64>,
    pub(crate) kanban_drag: KanbanDrag,
    /// Card pressed and not yet moved far enough to drag.
    pub(crate) kanban_press: Option<(TareaId, iced::Point)>,
    pub(crate) remote: crate::update::RemoteState,
    pub(crate) changelog: ChangelogState,
    pub(crate) motion: Motion,
    last_persisted: PersistSnapshot,
    pub(crate) persist_enabled: bool,
    pub(crate) db_path: Option<std::path::PathBuf>,
    pub(crate) look: Look,
    /// Derived from `look` each time it is applied.
    widget_theme: iced::Theme,
    look_path: Option<std::path::PathBuf>,
    pub(crate) base_look: Look,
    look_stamp: Option<(std::time::SystemTime, u64)>,
    look_check_in_flight: bool,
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
        let db_path = default_db_path();
        let settings_path = crate::settings::settings_path(&db_path);
        let settings = crate::settings::load_settings(&settings_path);
        // The database only exists once something was saved.
        let used_before = db_path.exists() || settings_path.exists();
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
        if crate::settings::settings_can_be_updated(&settings_path) {
            app.check_for_update(used_before);
        }
        app.widget_theme = crate::look::iced_theme(&look);
        set_tray_labels();
        app.look = look;
        app.look_path = look_path;
        app.look_stamp = stamp;
        app.cli = cli;
        app
    }

    fn from_storage() -> Self {
        let path = default_db_path();
        match load(&path) {
            Ok(loaded) => {
                let mut app = Self::from_loaded(loaded.workspace, loaded.prefs, None);
                app.unreadable_citas = loaded.unreadable_citas;
                app
            }
            Err(error) => {
                let mut app = Self::from_loaded(
                    Workspace::new(),
                    UiPrefs::default(),
                    Some(theme::strings().persist_load_error(error)),
                );
                app.persist_enabled = false;
                app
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
        let mut last_persisted =
            snapshot(&workspace, selected_entorno, selected_proyecto, &sidebar);
        last_persisted.prefs.task_reminder_date = prefs.task_reminder_date.clone();
        last_persisted.prefs.last_reminder_check = prefs.last_reminder_check;
        last_persisted.prefs.tray_hint_shown = prefs.tray_hint_shown;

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
            archived_projects_expanded: false,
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
            task_detail: None,
            cita_editor: None,
            today: today_iso(),
            agenda: AgendaState::default(),
            calendar: CalendarState::default(),
            settings: crate::settings::AppSettings::default(),
            settings_writer: crate::settings::SettingsWriter::default(),
            settings_open: false,
            settings_category: taskflow_ui::settings::Category::default(),
            settings_notice: None,
            history: taskflow_ui::history::History::new(),
            backups: Vec::new(),
            backup_restore_confirm: None,
            import_path_draft: String::new(),
            look_file_active: false,
            db_path_label: default_db_path().display().to_string(),
            persist_error: persist_error.map(str::to_owned),
            daily_backup_error: None,
            unreadable_citas: 0,
            confirming_discard: None,
            confirming_delete_entorno: None,
            confirming_delete_proyecto: None,
            confirming_delete_cita: None,
            confirming_save_cita: false,
            palette: None,
            capture: None,
            picker: None,
            nav_tarea: None,
            showing_archived: None,
            kanban_scroll: KanbanScroll::default(),
            tray_ready: false,
            tray_hint_shown: prefs.tray_hint_shown,
            task_reminder_date: prefs.task_reminder_date,
            last_reminder_check: prefs.last_reminder_check,
            kanban_drag: KanbanDrag::default(),
            kanban_press: None,
            remote: crate::update::RemoteState::default(),
            changelog: ChangelogState::default(),
            motion: Motion::default(),
            last_persisted,
            persist_enabled: true,
            db_path: Some(default_db_path()),
            look: theme::current(),
            widget_theme: crate::look::iced_theme(&theme::current()),
            look_path: None,
            base_look: theme::current(),
            look_stamp: None,
            look_check_in_flight: false,
            cli: CliArgs::default(),
        }
    }

    fn persist_snapshot(&self) -> PersistSnapshot {
        let mut current = snapshot(
            &self.workspace,
            self.selected_entorno,
            self.selected_proyecto,
            &self.sidebar,
        );
        current.prefs.task_reminder_date = self.task_reminder_date.clone();
        current.prefs.last_reminder_check = self.last_reminder_check;
        current.prefs.tray_hint_shown = self.tray_hint_shown;
        current
    }

    fn persist(&mut self) {
        if !self.persist_enabled {
            return;
        }
        let Some(path) = self.db_path.clone() else {
            return;
        };
        let current = self.persist_snapshot();
        if let Err(error) = save(&path, &current.workspace, &current.prefs) {
            self.persist_error = Some(theme::strings().persist_save_error(error).to_owned());
            return;
        }
        self.persist_error = None;
        self.last_persisted = current;
    }

    /// Whether the data could not be loaded at startup. The workspace on
    /// screen is then not the user's.
    pub(crate) fn load_failed(&self) -> bool {
        !self.persist_enabled && self.persist_error.is_some()
    }

    /// Applies and saves a change from an assistant as one undo step, like
    /// `update_workspace`. Unlike it, a change that cannot be saved is not
    /// applied, because the assistant is told that it failed.
    pub(crate) fn apply_remote_change(&mut self, next: Workspace) -> bool {
        if self.persist_enabled
            && let Some(path) = self.db_path.clone()
        {
            let mut current = self.persist_snapshot();
            current.workspace = next.clone();
            if save(&path, &current.workspace, &current.prefs).is_err() {
                return false;
            }
            self.persist_error = None;
            self.last_persisted = current;
        }
        let before = std::mem::replace(&mut self.workspace, next);
        self.reconcile_after_remote_change();
        if self.task_editor.is_none() && self.cita_editor.is_none() && self.capture.is_none() {
            self.picker = None;
        }
        self.animate_completions(&before);
        self.history.record(before);
        // Only the selection can differ now. If this fails, the next update
        // tries again and startup ignores a selection that no longer exists.
        if should_write(false, &self.persist_snapshot(), &self.last_persisted) {
            self.persist();
        }
        true
    }

    pub fn title(&self) -> String {
        String::from("Obriva")
    }

    pub fn iced_theme(&self) -> iced::Theme {
        self.widget_theme.clone()
    }

    /// Background of the whole window. It keeps the host alpha so that the
    /// Windows material can show through.
    pub fn window_style(&self, _theme: &iced::Theme) -> iced::theme::Style {
        iced::theme::Style {
            background_color: theme::window_bg(),
            text_color: theme::text_color(),
        }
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
        self.widget_theme = crate::look::iced_theme(&look);
        set_tray_labels();
        self.look = look;
        apply_material(&self.look)
    }

    pub(crate) fn reload_look_if_changed(&mut self) -> Task<Message> {
        let current_day = today_iso();
        let mut daily_backup = Task::none();
        if self.today != current_day {
            self.today = current_day;
            daily_backup = self.start_daily_backup();
        }
        let Some(path) = self.look_path.clone() else {
            return daily_backup;
        };
        if self.look_check_in_flight {
            return daily_backup;
        }
        self.look_check_in_flight = true;
        let previous = self.look_stamp;
        let cli = self.cli.clone();
        let system_dark = system_prefers_dark();
        let look_check = Task::perform(
            async move {
                let stamp = look_stamp(&path);
                if stamp == previous {
                    return LookCheck::Unchanged;
                }
                LookCheck::Changed {
                    stamp,
                    look: Box::new(load_look(Some(&path), &cli, system_dark)),
                    file_active: path.is_file(),
                }
            },
            Message::LookChecked,
        );
        Task::batch([daily_backup, look_check])
    }

    pub(crate) fn apply_look_check(&mut self, check: LookCheck) -> Task<Message> {
        self.look_check_in_flight = false;
        match check {
            LookCheck::Unchanged => Task::none(),
            LookCheck::Changed {
                stamp,
                look,
                file_active,
            } => {
                self.look_stamp = stamp;
                self.look_file_active = file_active;
                self.base_look = *look;
                self.reapply_look()
            }
        }
    }

    /// Which dialog is open, so `update` can tell when a new one appears.
    pub(crate) fn open_dialog(&self) -> Option<Dialog> {
        if self.changelog.shown.is_some() {
            Some(Dialog::Changelog)
        } else if self.confirming_discard.is_some() {
            Some(Dialog::DiscardChanges)
        } else if self.confirming_delete_entorno.is_some() {
            Some(Dialog::DeleteEntorno)
        } else if self.confirming_delete_proyecto.is_some() {
            Some(Dialog::DeleteProyecto)
        } else if self.confirming_delete_cita.is_some() {
            Some(Dialog::DeleteCita)
        } else if self.confirming_save_cita {
            Some(Dialog::SaveCita)
        } else if self.palette.is_some() {
            Some(Dialog::Palette)
        } else if self.capture.is_some() {
            Some(Dialog::Capture)
        } else if self.editing_entorno.is_some() {
            Some(Dialog::EditEntorno)
        } else if self.editing_proyecto.is_some() {
            Some(Dialog::EditProyecto)
        } else if self.task_editor.is_some() {
            Some(Dialog::Tarea)
        } else if self.task_detail.is_some() {
            Some(Dialog::TareaDetail)
        } else if self.cita_editor.is_some() {
            Some(Dialog::Cita)
        } else {
            None
        }
    }

    /// Starts the ring animation of every task that `message` completed.
    fn animate_completions(&mut self, before: &Workspace) {
        let now = std::time::Instant::now();
        for tarea in self.workspace.tareas() {
            let was_open = before
                .tarea(tarea.id())
                .is_some_and(|previous| !before.is_tarea_completed(previous));
            if was_open && self.workspace.is_tarea_completed(tarea) {
                self.motion.complete(tarea.id(), now);
            }
        }
    }

    pub fn update(&mut self, message: Message) -> Task<Message> {
        // None of these can change the workspace, and they arrive many times
        // per second: skip the snapshots below. Requests from assistants
        // record and save their own changes before answering.
        if matches!(
            message,
            Message::CursorMoved { .. }
                | Message::Frame(_)
                | Message::KanbanViewport(_, _)
                | Message::Remote(_)
                | Message::RemoteBackedUp { .. }
        ) {
            return self.handle_message(message);
        }
        let dialog_before = self.open_dialog();
        let task = self.update_workspace(message);
        let dialog = self.open_dialog();
        if dialog.is_some() && dialog != dialog_before {
            self.motion.open_dialog(std::time::Instant::now());
        }
        task
    }

    fn update_workspace(&mut self, message: Message) -> Task<Message> {
        // Restoring a backup can complete many tasks at once; that is not
        // something the user did to a ring.
        let restores_backup = matches!(message, Message::BackupImported { .. });
        // Snapshot before dispatching so every mutation (spaces, projects,
        // tasks, subtasks, Kanban columns, Agenda, Calendar, imports) lands in
        // the undo history. Undo / redo themselves move between snapshots.
        let history_navigation = matches!(
            message,
            Message::Undo | Message::Redo | Message::HistoryFocusChecked { .. }
        );
        // Messages that change nothing that is saved.
        let changes_nothing = matches!(
            message,
            Message::LookTick
                | Message::LookChecked(_)
                | Message::WindowResized { .. }
                | Message::HoverKanbanColumn(_)
                | Message::HoverKanbanSlot { .. }
                | Message::LeaveKanbanColumn(_)
                | Message::WindowReady
                | Message::BackupsListed(_)
                | Message::SettingsSaved(_)
                | Message::BackupCreated(_)
                | Message::DailyBackupFinished(_)
                | Message::DataFolderOpened(_)
        );
        let before = (!history_navigation && !changes_nothing).then(|| self.workspace.clone());
        let task = self.handle_message(message);
        if self.task_editor.is_none() && self.cita_editor.is_none() && self.capture.is_none() {
            self.picker = None;
        }
        if let Some(before) = before
            && self.workspace != before
        {
            if !restores_backup {
                self.animate_completions(&before);
            }
            self.history.record(before);
        }
        if changes_nothing {
            return task;
        }
        let current = self.persist_snapshot();
        if should_write(false, &current, &self.last_persisted) {
            self.persist();
        } else if self.persist_enabled {
            // For example, the change that failed to save was undone.
            self.persist_error = None;
        }
        task
    }

    fn viewport(&self) -> Viewport {
        let (width, height) = self.sidebar.content_size();
        Viewport::of_panel(width, height, theme::text_scale())
    }

    pub(crate) fn agenda_panel(&self) -> view::agenda::AgendaPanel<'_> {
        view::agenda::AgendaPanel {
            workspace: &self.workspace,
            motion: &self.motion,
            viewport: self.viewport(),
            state: &self.agenda,
            filter: &self.task_filter,
            search_input_id: SEARCH_INPUT_ID,
            quick_input_id: AGENDA_QUICK_ADD_ID,
            today: &self.today,
            active_project: self.selected_proyecto,
            highlighted: self.nav_tarea,
        }
    }

    pub(crate) fn task_panel(&self) -> view::layout::TaskPanel<'_> {
        let viewport = self.viewport();
        view::layout::TaskPanel {
            tareas: self.workspace.tareas(),
            kanban_columns: self.workspace.kanban_columns(),
            selected_proyecto: self.selected_proyecto,
            board: self.selected_board(),
            showing_archived: self.archived_list_open(),
            highlighted: self.nav_tarea,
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
            hover_index: self.kanban_drag.insert_index(),
            cursor: self.cursor,
            motion: &self.motion,
            viewport,
            filter: &self.task_filter,
            search_input_id: SEARCH_INPUT_ID,
            today: &self.today,
            task_editor: self.task_editor.as_ref(),
            task_detail: self.task_detail,
            editor_title_input_id: TASK_EDITOR_TITLE_ID,
            editor_tag_input_id: TASK_EDITOR_TAG_ID,
            cita_editor: self.cita_editor.as_ref(),
            cita_title_input_id: CITA_EDITOR_TITLE_ID,
            cita_date_input_id: CITA_EDITOR_DATE_ID,
            cita_start_input_id: CITA_EDITOR_START_ID,
            cita_end_input_id: CITA_EDITOR_END_ID,
            cita_location_input_id: CITA_EDITOR_LOCATION_ID,
            capture: self.capture.as_ref(),
            picker: self.picker,
            confirm_discard: self.confirming_discard.is_some(),
            confirm_save_cita: self.confirming_save_cita,
            confirm_delete_cita: self
                .confirming_delete_cita
                .as_ref()
                .and_then(|(id, date)| self.workspace.cita(*id).map(|cita| (cita, date.as_str()))),
            settings_open: self.settings_open,
            settings: view::settings::SettingsPanel {
                settings: &self.settings,
                category: self.settings_category,
                today: &self.today,
                link_failed: self.changelog.link_failed && self.changelog.shown.is_none(),
                viewport,
                look_active: self.look_file_active,
                stats: crate::settings::workspace_stats(&self.workspace),
                unreadable_citas: self.unreadable_citas,
                db_path: &self.db_path_label,
                notice: self.settings_notice.as_ref(),
                backups: &self.backups,
                restore_confirm: self.backup_restore_confirm.as_deref(),
                import_path: &self.import_path_draft,
                can_undo: self.history.can_undo(),
                can_redo: self.history.can_redo(),
            },
            calendar: view::calendar::CalendarPanel {
                workspace: &self.workspace,
                motion: &self.motion,
                viewport,
                state: &self.calendar,
                filter: &self.task_filter,
                search_input_id: SEARCH_INPUT_ID,
                quick_input_id: CALENDAR_QUICK_ADD_ID,
                today: &self.today,
                active_project: self.selected_proyecto,
            },
            agenda: self.agenda_panel(),
        }
    }

    fn palette_panel(&self) -> Option<view::palette::PalettePanel<'_>> {
        let palette = self.palette.as_ref()?;
        let s = theme::strings();
        let placeholder = match palette.mode() {
            PaletteMode::Search => s.palette_placeholder().to_owned(),
            PaletteMode::MoveTarea(id) => {
                s.move_task_placeholder(self.workspace.tarea(id).map_or("", |tarea| tarea.title()))
            }
        };
        let rows = self.palette_rows();
        Some(view::palette::PalettePanel {
            placeholder,
            query: palette.query(),
            selected: palette.selected(rows.len()),
            rows,
        })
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
                archived_expanded: self.archived_projects_expanded,
                confirm_delete: self.confirming_delete_proyecto.and_then(|id| {
                    self.workspace
                        .proyecto(id)
                        .map(|proyecto| (proyecto.name(), self.workspace.tareas_of(id).len()))
                }),
            },
            self.task_panel(),
            view::layout::OverlayMenus {
                changelog: self.changelog.panel(),
                palette: self.palette_panel(),
                entorno_item: self.entorno_item_menu.map(|menu| {
                    entorno_item_menu_origin(
                        menu.x,
                        menu.y,
                        self.sidebar.window_width,
                        self.sidebar.window_height,
                    )
                }),
                proyecto_menu_id: self.proyecto_item_menu.map(|menu| menu.id),
                proyecto_archived: self
                    .proyecto_item_menu
                    .and_then(|menu| self.workspace.proyecto(menu.id))
                    .is_some_and(|proyecto| proyecto.is_archived()),
                proyecto_item: self.proyecto_item_menu.map(|menu| {
                    proyecto_item_menu_origin(
                        menu.x,
                        menu.y,
                        self.sidebar.window_width,
                        self.sidebar.window_height,
                    )
                }),
                tarea_item: self.tarea_item_menu,
                kanban_column_menu: self.kanban_column_menu,
            },
            self.persist_error
                .as_deref()
                .or(self.daily_backup_error.as_deref()),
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

        // Frames are only requested while something moves, so an idle window
        // does not redraw. A dragged card may have to scroll the board.
        let frames = if self.motion.is_active() || self.kanban_drag.dragged().is_some() {
            window::frames().map(Message::Frame)
        } else {
            Subscription::none()
        };
        let reminders = if self.tray_ready {
            iced::time::every(REMINDER_INTERVAL).map(|_| Message::ReminderTick)
        } else {
            Subscription::none()
        };

        Subscription::batch([
            resize,
            event::listen_with(on_runtime_event),
            look,
            opened,
            frames,
            reminders,
            self.remote_subscription(),
            window::close_requests().map(Message::CloseRequested),
            Subscription::run(crate::tray::events).map(Message::Tray),
        ])
    }
}

/// The menu of the icon next to the clock follows the language.
fn set_tray_labels() {
    let s = theme::strings();
    crate::tray::set_labels(s.tray_open(), s.quit_app());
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

fn on_runtime_event(event: Event, status: event::Status, _window: window::Id) -> Option<Message> {
    let captured = status == event::Status::Captured;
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
        }) => {
            match crate::shortcuts::from_key_press(&key, physical_key, modifiers, repeat, captured)?
            {
                Shortcut::OpenPalette => Some(Message::OpenPalette),
                Shortcut::OpenCapture => Some(Message::OpenCapture),
                Shortcut::Navigate(direction) => Some(Message::Navigate(direction)),
                Shortcut::ActivateItem => Some(Message::ActivateItem),
                Shortcut::ToggleItem => Some(Message::ToggleItem),
                Shortcut::ToggleSidebar => Some(Message::ToggleSidebar),
                Shortcut::SetSidebarPosition(position) => {
                    Some(Message::SetSidebarPosition(position))
                }
                Shortcut::CloseMenu => Some(Message::CloseOverlays),
                Shortcut::FocusSearch => Some(Message::FocusSearch),
                Shortcut::OpenAgenda => Some(Message::OpenAgenda),
                Shortcut::OpenSettings => Some(Message::OpenSettings),
                Shortcut::OpenCalendar => Some(Message::OpenCalendar),
                Shortcut::Undo => Some(Message::UndoShortcut),
                Shortcut::Redo => Some(Message::RedoShortcut),
            }
        }
        _ => None,
    }
}

#[cfg(test)]
impl TaskflowApp {
    /// An empty app that never writes to disk.
    pub(crate) fn without_storage(load_error: Option<&str>) -> Self {
        let mut app = Self::from_loaded(Workspace::new(), UiPrefs::default(), load_error);
        app.persist_enabled = false;
        app.db_path = None;
        app
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::message::Message;
    use crate::settings::{AppSettings, StartupView};

    fn test_app() -> TaskflowApp {
        let mut app = TaskflowApp::from_loaded(Workspace::new(), UiPrefs::default(), None);
        app.persist_enabled = false;
        app.db_path = None;
        app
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
        let db_path = taskflow_store::default_db_path();
        let before = std::fs::metadata(&db_path)
            .ok()
            .map(|meta| meta.modified().ok());
        let _ = app.update(Message::CreateProyecto);
        let after = std::fs::metadata(&db_path)
            .ok()
            .map(|meta| meta.modified().ok());
        assert_eq!(
            before, after,
            "desktop-ui tests must not write the real Obriva database"
        );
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

    /// Dispatches like `update`, including history recording, but never writes
    /// to the real database.
    fn dispatch(app: &mut TaskflowApp, message: Message) {
        let navigation = matches!(
            message,
            Message::Undo | Message::Redo | Message::HistoryFocusChecked { .. }
        );
        let before = (!navigation).then(|| app.workspace.clone());
        let _ = app.handle_message(message);
        if let Some(before) = before
            && app.workspace != before
        {
            app.history.record(before);
        }
    }

    #[test]
    fn undo_and_redo_restore_workspace_changes() {
        let mut app = test_app();
        let entorno = app.workspace.create_entorno("Personal").unwrap();
        app.selected_entorno = Some(entorno);
        let proyecto = app.workspace.create_proyecto(entorno, "Obriva").unwrap();
        app.selected_proyecto = Some(proyecto);
        let base = app.workspace.clone();

        app.tarea_title_draft = "Write docs".to_owned();
        dispatch(&mut app, Message::CreateTarea);
        assert_eq!(app.workspace.tareas().len(), 1);
        assert!(app.history.can_undo());

        let task = app.workspace.tareas()[0].id();
        dispatch(&mut app, Message::ToggleTarea(task));
        let toggled = app.workspace.clone();
        assert_ne!(toggled, base);

        dispatch(&mut app, Message::Undo);
        dispatch(&mut app, Message::Undo);
        assert_eq!(app.workspace, base);
        assert!(!app.history.can_undo());
        assert_eq!(app.history.redo_len(), 2);

        dispatch(&mut app, Message::Redo);
        assert_eq!(app.workspace.tareas().len(), 1);
        dispatch(&mut app, Message::Redo);
        assert_eq!(app.workspace, toggled);
        assert!(!app.history.can_redo());
    }

    #[test]
    fn undo_does_not_record_itself_and_new_edit_clears_redo() {
        let mut app = test_app();
        let entorno = app.workspace.create_entorno("Personal").unwrap();
        app.selected_entorno = Some(entorno);
        dispatch(&mut app, Message::OpenSettings);
        assert!(!app.history.can_undo(), "navigation is not an edit");

        let proyecto = app.workspace.create_proyecto(entorno, "One").unwrap();
        app.history.record(Workspace::new());
        let _ = proyecto;
        dispatch(&mut app, Message::Undo);
        assert!(app.history.can_redo());
        assert_eq!(app.history.undo_len(), 0);

        app.workspace.create_entorno("Other").unwrap();
        // Simulate a recorded edit after undo.
        app.history.record(Workspace::new());
        assert!(!app.history.can_redo());
    }

    #[test]
    fn undo_reconciles_selection_and_closes_stale_editors() {
        let mut app = test_app();
        let entorno = app.workspace.create_entorno("Personal").unwrap();
        let proyecto = app.workspace.create_proyecto(entorno, "Obriva").unwrap();
        let task = app.workspace.create_tarea(proyecto, "Task").unwrap();
        let before = app.workspace.clone();

        let extra = app.workspace.create_entorno("Temp").unwrap();
        let extra_project = app
            .workspace
            .create_proyecto(extra, "Temp project")
            .unwrap();
        app.history.record(before.clone());
        app.selected_entorno = Some(extra);
        app.selected_proyecto = Some(extra_project);
        app.editing_tarea = Some(task);
        app.task_editor = None;

        dispatch(&mut app, Message::Undo);
        assert_eq!(app.workspace, before);
        assert_eq!(app.selected_entorno, None);
        assert_eq!(app.selected_proyecto, None);
        // Clearing the selection also closes task overlays, including the inline editor.
        assert_eq!(app.editing_tarea, None);

        // Deleting a task and undoing brings it back; redo removes it and
        // closes the editor that pointed at it.
        app.selected_entorno = Some(entorno);
        app.selected_proyecto = Some(proyecto);
        app.tarea_item_menu = Some(TareaItemMenu {
            id: task,
            x: 0.0,
            y: 0.0,
        });
        dispatch(&mut app, Message::DeleteTarea);
        assert!(app.workspace.tarea(task).is_none());
        dispatch(&mut app, Message::Undo);
        assert!(app.workspace.tarea(task).is_some());
        app.editing_tarea = Some(task);
        dispatch(&mut app, Message::Redo);
        assert!(app.workspace.tarea(task).is_none());
        assert_eq!(app.editing_tarea, None);
        assert!(app.tarea_item_menu.is_none());
    }

    #[test]
    fn keyboard_undo_is_ignored_while_editing_text() {
        let mut app = test_app();
        let entorno = app.workspace.create_entorno("Personal").unwrap();
        app.history.record(Workspace::new());
        app.editing_entorno = Some(entorno);
        assert!(app.text_editing_active());
        dispatch(&mut app, Message::UndoShortcut);
        assert_eq!(app.workspace.entornos().len(), 1);
        assert!(app.history.can_undo());

        dispatch(
            &mut app,
            Message::HistoryFocusChecked {
                redo: false,
                text_focused: true,
            },
        );
        assert_eq!(app.workspace.entornos().len(), 1);

        app.editing_entorno = None;
        dispatch(
            &mut app,
            Message::HistoryFocusChecked {
                redo: false,
                text_focused: false,
            },
        );
        assert!(app.workspace.entornos().is_empty());
        assert!(app.history.can_redo());
    }

    #[test]
    fn restoring_a_backup_can_be_undone() {
        let dir = std::env::temp_dir().join(format!("obriva-app-import-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();

        let mut backup_source = Workspace::new();
        backup_source.create_entorno("From backup").unwrap();
        let path = crate::settings::write_backup(&dir, &backup_source, "20261227-120000").unwrap();

        let mut app = test_app();
        app.workspace.create_entorno("Current").unwrap();
        let current = app.workspace.clone();

        // Import through the settings helper writes the safety backup next to
        // the real database, so exercise the parse + replace path directly and
        // record history the same way `update` does.
        let imported = crate::settings::import_json_backup(&path, &app.workspace, &dir).unwrap();
        let before = app.workspace.clone();
        app.workspace = imported.workspace;
        app.reconcile_after_workspace_restore();
        if app.workspace != before {
            app.history.record(before);
        }
        assert_eq!(app.workspace, backup_source);
        assert!(dir.join("backups").join(&imported.safety_backup).is_file());

        dispatch(&mut app, Message::Undo);
        assert_eq!(app.workspace, current);
        dispatch(&mut app, Message::Redo);
        assert_eq!(app.workspace, backup_source);
        let _ = std::fs::remove_dir_all(&dir);
    }

    const CITA_DATE: &str = "2026-12-28";

    fn app_with_cita() -> (TaskflowApp, taskflow_core::CitaId) {
        let mut app = test_app();
        let entorno = app.workspace.create_entorno("Personal").unwrap();
        let id = app
            .workspace
            .add_cita(taskflow_core::CitaDetails {
                entorno_id: entorno,
                proyecto_id: None,
                title: "Standup".to_owned(),
                date: CITA_DATE.to_owned(),
                start_time: "09:00".to_owned(),
                end_time: "09:30".to_owned(),
                location: String::new(),
                notes: String::new(),
                color: AccentColor::Default,
                schedule: taskflow_core::CitaSchedule::default(),
            })
            .unwrap();
        (app, id)
    }

    #[test]
    fn deleting_a_cita_asks_for_confirmation_first() {
        let (mut app, id) = app_with_cita();
        let _ = app.update(Message::DeleteCitaDirect(id, CITA_DATE.to_owned()));
        assert!(
            app.workspace.cita(id).is_some(),
            "a cita must stay until the delete is confirmed"
        );
        assert_eq!(app.confirming_delete_cita, Some((id, CITA_DATE.to_owned())));
    }

    #[test]
    fn confirming_deletes_the_cita_and_cancel_keeps_it() {
        let (mut app, id) = app_with_cita();
        let _ = app.update(Message::DeleteCitaDirect(id, CITA_DATE.to_owned()));
        let _ = app.update(Message::CancelDeleteCita);
        assert!(app.workspace.cita(id).is_some());
        assert_eq!(app.confirming_delete_cita, None);

        let _ = app.update(Message::DeleteCitaDirect(id, CITA_DATE.to_owned()));
        let _ = app.update(Message::CloseOverlays);
        assert!(app.workspace.cita(id).is_some());
        assert_eq!(app.confirming_delete_cita, None);

        let _ = app.update(Message::OpenEditCita(id, CITA_DATE.to_owned()));
        let _ = app.update(Message::DeleteCitaEditor);
        assert!(app.workspace.cita(id).is_some());
        assert_eq!(app.confirming_delete_cita, Some((id, CITA_DATE.to_owned())));
        let _ = app.update(Message::ConfirmDeleteCita);
        assert!(app.workspace.cita(id).is_none());
        assert_eq!(app.confirming_delete_cita, None);
        assert!(app.cita_editor.is_none());
    }

    /// App with one Kanban task in the first column of the selected project.
    fn app_with_kanban_task() -> (TaskflowApp, TareaId) {
        let mut app = test_app();
        let entorno = app.workspace.create_entorno("Personal").unwrap();
        let proyecto = app.workspace.create_proyecto(entorno, "Obriva").unwrap();
        app.workspace
            .set_proyecto_board(proyecto, taskflow_core::TaskBoard::Kanban)
            .unwrap();
        let id = app
            .workspace
            .create_kanban_tarea(proyecto, "Card", taskflow_core::KanbanColumn::Todo)
            .unwrap();
        app.selected_entorno = Some(entorno);
        app.selected_proyecto = Some(proyecto);
        (app, id)
    }

    fn finish_animations(app: &mut TaskflowApp) {
        let later = std::time::Instant::now() + std::time::Duration::from_secs(1);
        let _ = app.update(Message::Frame(later));
        assert!(!app.motion.is_active(), "frames must stop at rest");
    }

    #[test]
    fn completing_a_task_fills_its_ring_but_undo_and_redo_do_not() {
        let mut app = test_app();
        let entorno = app.workspace.create_entorno("Personal").unwrap();
        let proyecto = app.workspace.create_proyecto(entorno, "Obriva").unwrap();
        let id = app.workspace.create_tarea(proyecto, "Task").unwrap();
        app.selected_entorno = Some(entorno);
        app.selected_proyecto = Some(proyecto);

        let _ = app.update(Message::ToggleTarea(id));
        assert!(app.motion.is_completing(id));
        let recorded = app.history.undo_len();
        finish_animations(&mut app);
        assert_eq!(app.history.undo_len(), recorded, "frames are not edits");

        let _ = app.update(Message::Undo);
        assert!(!app.motion.is_active());
        let _ = app.update(Message::Redo);
        assert!(app.workspace.tarea(id).unwrap().done());
        assert!(!app.motion.is_active());

        let _ = app.update(Message::ToggleTarea(id));
        assert!(!app.workspace.tarea(id).unwrap().done());
        assert!(!app.motion.is_active(), "reopening a task is instant");
    }

    #[test]
    fn only_a_card_that_changes_column_settles() {
        let (mut app, id) = app_with_kanban_task();
        let proyecto = app.selected_proyecto.unwrap();
        let columns: Vec<KanbanColumnId> = app
            .workspace
            .kanban_columns_of(proyecto)
            .iter()
            .map(|column| column.id())
            .collect();

        let _ = app.update(Message::HoverKanbanColumn(columns[0]));
        let _ = app.update(Message::StartKanbanDrag(id));
        let _ = app.update(Message::PointerReleased);
        assert!(!app.motion.is_active(), "a click is not a drop");

        let _ = app.update(Message::StartKanbanDrag(id));
        let _ = app.update(Message::HoverKanbanColumn(columns[1]));
        let _ = app.update(Message::PointerReleased);
        assert_eq!(
            app.workspace.tarea(id).unwrap().column_id(),
            Some(columns[1])
        );
        assert!(app.motion.settle_tint(id) > 0.0);
        finish_animations(&mut app);
        assert_eq!(app.motion.settle_tint(id), 0.0);
    }

    #[test]
    fn dropping_a_card_on_a_slot_inserts_it_and_can_be_undone() {
        let (mut app, first) = app_with_kanban_task();
        let proyecto = app.selected_proyecto.unwrap();
        let columns: Vec<KanbanColumnId> = app
            .workspace
            .kanban_columns_of(proyecto)
            .iter()
            .map(|column| column.id())
            .collect();
        let second = app
            .workspace
            .create_kanban_tarea_in_column(proyecto, "Second", columns[1])
            .unwrap();
        let third = app
            .workspace
            .create_kanban_tarea_in_column(proyecto, "Third", columns[1])
            .unwrap();

        let doing_titles = |app: &TaskflowApp| -> Vec<String> {
            app.workspace
                .tareas_of_board(proyecto, taskflow_core::TaskBoard::Kanban)
                .into_iter()
                .filter(|tarea| tarea.column_id() == Some(columns[1]))
                .map(|tarea| tarea.title().to_owned())
                .collect()
        };
        assert_eq!(doing_titles(&app), vec!["Second", "Third"]);

        let _ = app.update(Message::StartKanbanDrag(first));
        let _ = app.update(Message::HoverKanbanSlot {
            column: columns[1],
            index: 1,
        });
        let _ = app.update(Message::PointerReleased);
        assert_eq!(doing_titles(&app), vec!["Second", "Card", "Third"]);
        assert_eq!(
            app.workspace.tarea(first).unwrap().column_id(),
            Some(columns[1])
        );

        let _ = app.update(Message::Undo);
        assert_eq!(
            app.workspace.tarea(first).unwrap().column_id(),
            Some(columns[0])
        );
        assert_eq!(doing_titles(&app), vec!["Second", "Third"]);
        let _ = (second, third);
    }

    #[test]
    fn a_dialog_rises_once_when_it_opens() {
        let (mut app, id) = app_with_kanban_task();
        let _ = app.update(Message::OpenTaskEditor(id));
        assert!(app.motion.dialog_offset() > 0.0);
        finish_animations(&mut app);

        let _ = app.update(Message::TaskEditorTitleChanged("Renamed".to_owned()));
        assert!(!app.motion.is_active(), "typing must not replay it");
        let _ = app.update(Message::SaveTaskEditor);
        assert!(app.task_editor.is_none());
        assert!(!app.motion.is_active());
    }

    #[test]
    fn clicking_a_task_opens_its_detail() {
        let (mut app, _, [one, ..]) = app_with_tasks();
        let _ = app.update(Message::OpenTaskDetail(one));
        assert_eq!(app.task_detail, Some(one));
        assert!(app.task_editor.is_none());
        assert_eq!(app.open_dialog(), Some(Dialog::TareaDetail));
        draw(&app);
    }

    #[test]
    fn the_pencil_and_enter_still_open_the_editor() {
        let (mut app, _, [one, ..]) = app_with_tasks();
        let _ = app.update(Message::OpenTaskEditor(one));
        assert_eq!(app.task_editor.as_ref().map(|editor| editor.id), Some(one));
        assert!(app.task_detail.is_none());

        let _ = app.update(Message::CloseTaskEditor);
        app.nav_tarea = Some(one);
        let _ = app.update(Message::ActivateItem);
        assert_eq!(app.task_editor.as_ref().map(|editor| editor.id), Some(one));
        assert!(app.task_detail.is_none());
    }

    #[test]
    fn escape_closes_the_task_detail() {
        let (mut app, _, [one, ..]) = app_with_tasks();
        let _ = app.update(Message::OpenTaskDetail(one));
        let _ = app.update(Message::CloseOverlays);
        assert!(app.task_detail.is_none());
        assert_eq!(app.open_dialog(), None);
    }

    #[test]
    fn a_click_outside_closes_the_task_detail() {
        let (mut app, _, [one, ..]) = app_with_tasks();
        let _ = app.update(Message::OpenTaskDetail(one));
        let _ = app.update(Message::CloseTaskDetail);
        assert!(app.task_detail.is_none());
    }

    #[test]
    fn edit_from_the_detail_opens_the_editor() {
        let (mut app, _, [one, ..]) = app_with_tasks();
        let _ = app.update(Message::OpenTaskDetail(one));
        let _ = app.update(Message::OpenTaskEditor(one));
        assert!(app.task_detail.is_none());
        assert_eq!(app.task_editor.as_ref().map(|editor| editor.id), Some(one));
    }

    #[test]
    fn a_quiet_kanban_click_opens_the_detail_without_dragging() {
        let (mut app, id) = app_with_kanban_task();
        let _ = app.update(Message::CursorMoved { x: 40.0, y: 40.0 });
        let _ = app.update(Message::PressKanbanCard(id));
        let _ = app.update(Message::PointerReleased);
        assert_eq!(app.task_detail, Some(id));
        assert!(app.kanban_drag.dragged().is_none());
        assert!(app.task_editor.is_none());
    }

    #[test]
    fn moving_the_pointer_after_pressing_a_card_starts_the_drag() {
        let (mut app, id) = app_with_kanban_task();
        let _ = app.update(Message::CursorMoved { x: 40.0, y: 40.0 });
        let _ = app.update(Message::PressKanbanCard(id));
        let _ = app.update(Message::CursorMoved { x: 56.0, y: 40.0 });
        assert_eq!(app.kanban_drag.dragged(), Some(id));
        assert!(app.task_detail.is_none());
        let _ = app.update(Message::PointerReleased);
        assert!(app.task_detail.is_none());
        assert!(app.kanban_drag.dragged().is_none());
    }

    #[test]
    fn completing_from_the_detail_can_be_undone() {
        let (mut app, _, [one, ..]) = app_with_tasks();
        let _ = app.update(Message::OpenTaskDetail(one));
        let _ = app.update(Message::ToggleTarea(one));
        assert!(app.workspace.tarea(one).unwrap().done());
        assert_eq!(app.task_detail, Some(one));
        let _ = app.update(Message::Undo);
        assert!(!app.workspace.tarea(one).unwrap().done());
        assert_eq!(app.task_detail, Some(one));
    }

    #[test]
    fn completing_a_kanban_card_from_the_detail_can_be_undone() {
        let (mut app, id) = app_with_kanban_task();
        let _ = app.update(Message::OpenTaskDetail(id));
        let _ = app.update(Message::ToggleTarea(id));
        assert!(
            app.workspace
                .is_tarea_completed(app.workspace.tarea(id).unwrap())
        );
        assert_eq!(app.task_detail, Some(id));
        let _ = app.update(Message::Undo);
        assert!(
            !app.workspace
                .is_tarea_completed(app.workspace.tarea(id).unwrap())
        );
        assert_eq!(app.task_detail, Some(id));
    }

    #[test]
    fn toggling_a_subtask_from_the_detail_can_be_undone() {
        let (mut app, _, [one, ..]) = app_with_tasks();
        let sub = app.workspace.create_subtarea(one, "Paso").unwrap();
        let _ = app.update(Message::OpenTaskDetail(one));
        let _ = app.update(Message::TaskDetailToggleSubtask(sub));
        assert!(
            app.workspace
                .tarea(one)
                .unwrap()
                .subtareas()
                .iter()
                .any(|item| item.id() == sub && item.done())
        );
        let _ = app.update(Message::Undo);
        assert!(
            app.workspace
                .tarea(one)
                .unwrap()
                .subtareas()
                .iter()
                .any(|item| item.id() == sub && !item.done())
        );
        assert_eq!(app.task_detail, Some(one));
    }

    #[test]
    fn an_archived_task_can_be_opened() {
        let (mut app, _, [one, ..]) = app_with_tasks();
        let _ = app.update(Message::ToggleTarea(one));
        app.workspace.set_tarea_archived(one, true).unwrap();
        let _ = app.update(Message::ToggleArchivedTareas);
        let _ = app.update(Message::OpenTaskDetail(one));
        assert_eq!(app.task_detail, Some(one));
        draw(&app);
    }

    #[test]
    fn an_archived_task_detail_does_not_toggle_subtasks() {
        let (mut app, _, [one, ..]) = app_with_tasks();
        let sub = app.workspace.create_subtarea(one, "Paso").unwrap();
        let _ = app.update(Message::ToggleTarea(one));
        app.workspace.set_tarea_archived(one, true).unwrap();
        let _ = app.update(Message::ToggleArchivedTareas);
        let _ = app.update(Message::OpenTaskDetail(one));
        let _ = app.update(Message::TaskDetailToggleSubtask(sub));
        assert!(
            app.workspace
                .tarea(one)
                .unwrap()
                .subtareas()
                .iter()
                .any(|item| item.id() == sub && !item.done())
        );
        assert_eq!(app.task_detail, Some(one));
    }

    #[test]
    fn calendar_edits_and_searches_tasks_of_any_project() {
        let (mut app, id) = app_with_kanban_task();
        let proyecto = app.selected_proyecto.take().unwrap();
        let _ = app.update(Message::OpenCalendar);

        assert_eq!(app.update(Message::FocusSearch).units(), 1);

        let _ = app.update(Message::OpenTaskEditor(id));
        assert_eq!(app.task_editor.as_ref().map(|editor| editor.id), Some(id));
        assert_eq!(
            app.update(Message::FocusSearch).units(),
            0,
            "the search bar is behind the dialog"
        );
        let _ = app.update(Message::CloseTaskEditor);

        // The project link lands on the board that holds the task.
        app.workspace
            .set_proyecto_board(proyecto, taskflow_core::TaskBoard::Checklist)
            .unwrap();
        let _ = app.update(Message::OpenCalendarProject(
            proyecto,
            taskflow_core::TaskBoard::Kanban,
        ));
        assert_eq!(app.selected_proyecto, Some(proyecto));
        assert_eq!(app.selected_board(), taskflow_core::TaskBoard::Kanban);
    }

    #[test]
    fn closing_a_changed_task_editor_asks_first() {
        let (mut app, id) = app_with_kanban_task();

        let _ = app.update(Message::OpenTaskEditor(id));
        let _ = app.update(Message::CloseOverlays);
        assert!(app.task_editor.is_none(), "nothing to lose, nothing to ask");

        let _ = app.update(Message::OpenTaskEditor(id));
        let _ = app.update(Message::TaskEditorTitleChanged("Renamed".to_owned()));
        for close in [Message::CloseOverlays, Message::CloseTaskEditor] {
            let _ = app.update(close);
            assert_eq!(app.open_dialog(), Some(Dialog::DiscardChanges));
            let _ = app.update(Message::CloseOverlays);
            assert_eq!(app.open_dialog(), Some(Dialog::Tarea));
            assert_eq!(app.task_editor.as_ref().unwrap().title, "Renamed");
        }

        let _ = app.update(Message::CloseOverlays);
        let _ = app.update(Message::ConfirmDiscardChanges);
        assert_eq!(app.open_dialog(), None);
        assert_eq!(app.workspace.tarea(id).unwrap().title(), "Card");
        assert!(!app.history.can_undo());
    }

    #[test]
    fn every_unsaved_field_of_the_task_editor_counts() {
        let (mut app, id) = app_with_kanban_task();
        app.workspace
            .update_tarea(
                id,
                TareaDetails {
                    title: "Card".to_owned(),
                    priority: Priority::High,
                    due_date: Some("2026-12-31".to_owned()),
                    notes: "One\nTwo\n".to_owned(),
                    tags: vec!["work".to_owned()],
                    recurrence: Recurrence::Weekly,
                },
            )
            .unwrap();
        let _ = app.update(Message::OpenTaskEditor(id));
        assert!(!app.task_editor.as_ref().unwrap().has_changes());

        let typed = text_editor::Action::Edit(text_editor::Edit::Insert('x'));
        for change in [
            Message::TaskEditorPriorityChanged(Priority::Low),
            Message::TaskEditorClearDue,
            Message::TaskEditorRecurrenceChanged(Recurrence::None),
            Message::TaskEditorNotesAction(typed),
            Message::TaskEditorRemoveTag("work".to_owned()),
            Message::TaskEditorTagInputChanged("new".to_owned()),
            Message::TaskEditorSubtaskInputChanged("step".to_owned()),
        ] {
            let _ = app.update(Message::OpenTaskEditor(id));
            let _ = app.update(change.clone());
            assert!(
                app.task_editor.as_ref().unwrap().has_changes(),
                "{change:?}"
            );
        }
    }

    #[test]
    fn a_shortcut_waits_until_the_changes_are_discarded() {
        let (mut app, id) = app_with_kanban_task();
        let _ = app.update(Message::OpenTaskEditor(id));
        let _ = app.update(Message::TaskEditorTitleChanged("Renamed".to_owned()));

        let _ = app.update(Message::OpenAgenda);
        assert!(!app.agenda.is_open());
        assert!(app.task_editor.is_some());

        let _ = app.update(Message::ConfirmDiscardChanges);
        assert!(app.agenda.is_open());
        assert!(app.task_editor.is_none());
    }

    #[test]
    fn esc_closes_the_cita_editor_before_clearing_the_filter() {
        let (mut app, id) = app_with_cita();
        app.task_filter.query = "stand".to_owned();

        let _ = app.update(Message::OpenEditCita(id, CITA_DATE.to_owned()));
        let _ = app.update(Message::CloseOverlays);
        assert!(app.cita_editor.is_none());
        assert_eq!(app.task_filter.query, "stand");

        let _ = app.update(Message::OpenEditCita(id, CITA_DATE.to_owned()));
        let _ = app.update(Message::CitaEditorTitleChanged("Retro".to_owned()));
        let _ = app.update(Message::CloseOverlays);
        assert_eq!(app.open_dialog(), Some(Dialog::DiscardChanges));
        let _ = app.update(Message::ConfirmDiscardChanges);
        assert!(app.cita_editor.is_none());
        assert_eq!(app.task_filter.query, "stand");
        assert_eq!(app.workspace.cita(id).unwrap().title(), "Standup");

        let _ = app.update(Message::CloseOverlays);
        assert!(app.task_filter.query.is_empty());
    }

    /// App with two projects in one space. The first one is selected, uses the
    /// checklist and has the tasks "One", "Two" and "Three".
    fn app_with_tasks() -> (TaskflowApp, [ProyectoId; 2], [TareaId; 3]) {
        let mut app = test_app();
        let entorno = app.workspace.create_entorno("Personal").unwrap();
        let first = app.workspace.create_proyecto(entorno, "Obriva").unwrap();
        let second = app.workspace.create_proyecto(entorno, "Garden").unwrap();
        let tasks =
            ["One", "Two", "Three"].map(|title| app.workspace.create_tarea(first, title).unwrap());
        app.selected_entorno = Some(entorno);
        app.selected_proyecto = Some(first);
        (app, [first, second], tasks)
    }

    fn row_titles(app: &TaskflowApp) -> Vec<String> {
        app.palette_rows()
            .into_iter()
            .map(|row| row.title)
            .collect()
    }

    /// Drawing is a function of the state: building it must never panic.
    fn draw(app: &TaskflowApp) {
        let _ = app.view();
    }

    #[test]
    fn palette_finds_tasks_of_any_project_and_opens_them() {
        let (mut app, [_, garden], _) = app_with_tasks();
        let roses = app.workspace.create_tarea(garden, "Water roses").unwrap();

        let _ = app.update(Message::OpenPalette);
        assert_eq!(app.open_dialog(), Some(Dialog::Palette));
        assert!(!row_titles(&app).is_empty(), "commands show before typing");
        draw(&app);

        let _ = app.update(Message::PaletteQueryChanged("roses".to_owned()));
        assert_eq!(row_titles(&app), vec!["Water roses"]);
        draw(&app);
        let _ = app.update(Message::PaletteRun(None));
        assert!(app.palette.is_none());
        assert_eq!(app.selected_proyecto, Some(garden));
        assert_eq!(app.task_editor.as_ref().map(|e| e.id), Some(roses));
        assert!(!app.history.can_undo(), "looking for a task is not an edit");

        let _ = app.update(Message::CloseOverlays);
        let _ = app.update(Message::OpenPalette);
        let _ = app.update(Message::PaletteQueryChanged("zzz".to_owned()));
        assert!(row_titles(&app).is_empty());
        draw(&app);
        let _ = app.update(Message::PaletteRun(None));
        assert!(app.palette.is_some(), "there was nothing to run");
        let _ = app.update(Message::OpenPalette);
        assert!(app.palette.is_none(), "the shortcut also closes it");
    }

    #[test]
    fn palette_arrows_choose_the_row_that_enter_runs() {
        let (mut app, _, _) = app_with_tasks();
        let _ = app.update(Message::OpenPalette);
        let rows = app.palette_rows();
        let calendar = rows
            .iter()
            .position(|row| matches!(row.message, Message::OpenCalendar))
            .unwrap();
        for _ in 0..calendar {
            let _ = app.update(Message::Navigate(taskflow_ui::navigation::Direction::Down));
        }
        let _ = app.update(Message::PaletteRun(None));
        assert!(app.calendar.is_open());
        assert_eq!(app.nav_tarea, None);
    }

    #[test]
    fn a_task_moves_to_another_project_from_the_palette() {
        let (mut app, [_, garden], [one, ..]) = app_with_tasks();
        app.workspace
            .set_proyecto_board(garden, taskflow_core::TaskBoard::Kanban)
            .unwrap();
        let _ = app.update(Message::OpenTareaItemMenu(one));
        draw(&app);
        let _ = app.update(Message::OpenMoveTarea(one));
        assert_eq!(row_titles(&app), vec!["Garden"], "not the current project");
        draw(&app);
        let _ = app.update(Message::PaletteRun(None));

        let moved = app.workspace.tarea(one).unwrap();
        assert_eq!(moved.proyecto_id(), garden);
        let first_column = app.workspace.kanban_columns_of(garden)[0].id();
        assert_eq!(moved.column_id(), Some(first_column));
        let _ = app.update(Message::Undo);
        assert_ne!(app.workspace.tarea(one).unwrap().proyecto_id(), garden);
    }

    #[test]
    fn capture_creates_a_task_from_any_view() {
        let (mut app, [obriva, garden], _) = app_with_tasks();
        let _ = app.update(Message::OpenCalendar);
        let _ = app.update(Message::SelectCalendarDate("2027-01-15".to_owned()));
        let _ = app.update(Message::OpenCapture);
        assert_eq!(app.open_dialog(), Some(Dialog::Capture));
        draw(&app);
        let capture = app.capture.as_ref().unwrap();
        assert_eq!(capture.proyecto, Some(obriva));
        assert_eq!(capture.due_date, "2027-01-15");

        let before = app.workspace.tareas().len();
        let _ = app.update(Message::SaveCapture);
        assert!(app.capture.as_ref().unwrap().error.is_some(), "no title");
        let _ = app.update(Message::CaptureTitleChanged("Buy soil".to_owned()));
        let _ = app.update(Message::CaptureDateChanged("tomorrow".to_owned()));
        let _ = app.update(Message::SaveCapture);
        assert!(app.capture.as_ref().unwrap().error.is_some(), "bad date");
        assert_eq!(app.workspace.tareas().len(), before);

        let _ = app.update(Message::CaptureDateChanged("2027-01-20".to_owned()));
        let _ = app.update(Message::CaptureProyectoChanged(garden));
        let _ = app.update(Message::SaveCapture);
        assert!(app.capture.is_none());
        let created = app.workspace.tareas().last().unwrap();
        assert_eq!(created.title(), "Buy soil");
        assert_eq!(created.proyecto_id(), garden);
        assert_eq!(created.due_date(), Some("2027-01-20"));
    }

    #[test]
    fn capture_with_text_asks_before_closing() {
        let (mut app, _, _) = app_with_tasks();
        let _ = app.update(Message::OpenCapture);
        let _ = app.update(Message::CloseOverlays);
        assert!(app.capture.is_none());

        let _ = app.update(Message::OpenCapture);
        let _ = app.update(Message::CaptureTitleChanged("Idea".to_owned()));
        let _ = app.update(Message::CloseOverlays);
        assert_eq!(app.open_dialog(), Some(Dialog::DiscardChanges));
        let _ = app.update(Message::CancelDiscardChanges);
        assert_eq!(app.capture.as_ref().unwrap().title, "Idea");
        let _ = app.update(Message::CloseOverlays);
        let _ = app.update(Message::ConfirmDiscardChanges);
        assert!(app.capture.is_none());
    }

    #[test]
    fn arrows_highlight_a_task_that_enter_and_space_use() {
        use taskflow_ui::navigation::Direction;
        let (mut app, _, [one, two, _]) = app_with_tasks();
        let _ = app.update(Message::ToggleItem);
        assert!(!app.history.can_undo(), "nothing is highlighted yet");

        let _ = app.update(Message::Navigate(Direction::Down));
        assert_eq!(app.nav_tarea, Some(one));
        let _ = app.update(Message::Navigate(Direction::Down));
        assert_eq!(app.nav_tarea, Some(two));
        draw(&app);
        let _ = app.update(Message::ToggleItem);
        assert!(app.workspace.tarea(two).unwrap().done());

        let _ = app.update(Message::ActivateItem);
        assert_eq!(app.task_editor.as_ref().map(|e| e.id), Some(two));
        let _ = app.update(Message::Navigate(Direction::Up));
        assert_eq!(app.nav_tarea, Some(two), "the dialog has the keyboard");

        let _ = app.update(Message::CloseOverlays);
        let _ = app.update(Message::CloseOverlays);
        assert_eq!(app.nav_tarea, None);
    }

    #[test]
    fn completing_in_the_agenda_keeps_the_highlight_on_the_list() {
        use taskflow_ui::navigation::Direction;
        let (mut app, _, [one, two, _]) = app_with_tasks();
        let today = app.today.clone();
        for id in [one, two] {
            app.change_tarea(id, |details| details.due_date = Some(today.clone()));
        }
        let _ = app.update(Message::OpenAgenda);
        let _ = app.update(Message::Navigate(Direction::Down));
        assert_eq!(app.nav_tarea, Some(one));
        let _ = app.update(Message::ToggleItem);
        assert!(app.workspace.tarea(one).unwrap().done());
        assert_eq!(app.nav_tarea, Some(two));
        draw(&app);
    }

    #[test]
    fn pickers_write_in_their_field() {
        use taskflow_ui::picker::{DateField, TimeField};
        let (mut app, _, [one, ..]) = app_with_tasks();
        let _ = app.update(Message::OpenTaskEditor(one));
        let _ = app.update(Message::ToggleDatePicker(DateField::TaskDue));
        draw(&app);
        let _ = app.update(Message::TurnPickerMonth(true));
        let _ = app.update(Message::PickDate("2027-02-03".to_owned()));
        assert_eq!(app.task_editor.as_ref().unwrap().due_date, "2027-02-03");
        assert!(app.picker.is_none());

        // Esc closes the calendar first and then the editor.
        let _ = app.update(Message::ToggleDatePicker(DateField::TaskDue));
        let _ = app.update(Message::CloseOverlays);
        assert!(app.picker.is_none() && app.task_editor.is_some());
        let _ = app.update(Message::ToggleDatePicker(DateField::TaskDue));
        let _ = app.update(Message::SaveTaskEditor);
        assert!(app.picker.is_none(), "it goes away with its editor");

        let _ = app.update(Message::OpenNewCita(CITA_DATE.to_owned()));
        let _ = app.update(Message::ToggleTimePicker(TimeField::CitaStart));
        draw(&app);
        let _ = app.update(Message::PickHour(14));
        let _ = app.update(Message::PickMinute(30));
        let editor = app.cita_editor.as_ref().unwrap();
        assert_eq!(editor.start_time, "14:30");
        assert_eq!(editor.end_time, "15:30", "the duration stays");
        assert!(app.picker.is_none());
    }

    fn citas_on(app: &TaskflowApp, date: &str) -> Vec<String> {
        app.workspace
            .calendar_citas_for_date(date, |_| true)
            .into_iter()
            .map(|item| item.cita.title().to_owned())
            .collect()
    }

    /// The appointment of `app_with_cita`, every week.
    fn app_with_weekly_cita() -> (TaskflowApp, CitaId) {
        let (mut app, id) = app_with_cita();
        let _ = app.update(Message::OpenEditCita(id, CITA_DATE.to_owned()));
        let _ = app.update(Message::CitaEditorRecurrenceChanged(Recurrence::Weekly));
        draw(&app);
        let _ = app.update(Message::SaveCitaEditor);
        assert!(app.cita_editor.is_none(), "it was not a series before");
        assert_eq!(citas_on(&app, "2027-01-04"), vec!["Standup"]);
        (app, id)
    }

    #[test]
    fn editing_a_repeating_cita_asks_which_dates_change() {
        let (mut app, id) = app_with_weekly_cita();
        let rename = |app: &mut TaskflowApp, title: &str| {
            let _ = app.update(Message::OpenEditCita(id, "2027-01-04".to_owned()));
            let _ = app.update(Message::CitaEditorTitleChanged(title.to_owned()));
            let _ = app.update(Message::SaveCitaEditor);
            assert_eq!(app.open_dialog(), Some(Dialog::SaveCita));
            draw(app);
        };

        rename(&mut app, "Retro");
        let _ = app.update(Message::CloseOverlays);
        assert_eq!(app.open_dialog(), Some(Dialog::Cita));
        let _ = app.update(Message::SaveCitaEditor);
        let _ = app.update(Message::SaveCitaOccurrence);
        assert_eq!(app.open_dialog(), None);
        assert_eq!(citas_on(&app, CITA_DATE), vec!["Standup"]);
        assert_eq!(citas_on(&app, "2027-01-04"), vec!["Retro"]);
        assert_eq!(citas_on(&app, "2027-01-11"), vec!["Standup"]);

        let _ = app.update(Message::Undo);
        rename(&mut app, "Sync");
        let _ = app.update(Message::SaveCitaSeries);
        for date in [CITA_DATE, "2027-01-04", "2027-01-11"] {
            assert_eq!(citas_on(&app, date), vec!["Sync"]);
        }
    }

    #[test]
    fn deleting_a_repeating_cita_asks_which_dates_go() {
        let (mut app, id) = app_with_weekly_cita();
        let _ = app.update(Message::DeleteCitaDirect(id, "2027-01-04".to_owned()));
        assert_eq!(app.open_dialog(), Some(Dialog::DeleteCita));
        draw(&app);
        let _ = app.update(Message::ConfirmDeleteCitaOccurrence);
        assert!(citas_on(&app, "2027-01-04").is_empty());
        assert_eq!(citas_on(&app, "2027-01-11"), vec!["Standup"]);

        let _ = app.update(Message::DeleteCitaDirect(id, "2027-01-11".to_owned()));
        let _ = app.update(Message::ConfirmDeleteCita);
        assert!(app.workspace.cita(id).is_none());
    }

    #[test]
    fn archived_tasks_leave_the_board_and_come_back() {
        let (mut app, _, [one, two, _]) = app_with_tasks();
        let _ = app.update(Message::ToggleTarea(one));
        draw(&app);
        let _ = app.update(Message::ArchiveCompleted);
        assert!(app.workspace.tarea(one).unwrap().is_archived());
        assert!(!app.workspace.tarea(two).unwrap().is_archived());
        let shown = app.task_panel().of_selected_proyecto();
        assert!(shown.iter().all(|tarea| tarea.id() != one));

        let _ = app.update(Message::ToggleArchivedTareas);
        assert!(app.archived_list_open());
        draw(&app);
        let _ = app.update(Message::SetTareaArchived(one, false));
        assert!(!app.workspace.tarea(one).unwrap().is_archived());
        draw(&app);
        let _ = app.update(Message::CloseOverlays);
        assert!(!app.archived_list_open());
    }

    #[test]
    fn duplicating_a_task_can_be_undone() {
        let (mut app, _, [one, ..]) = app_with_tasks();
        let _ = app.update(Message::DuplicateTarea(one));
        assert_eq!(app.workspace.tareas().len(), 4);
        assert_ne!(app.nav_tarea, Some(one));
        let _ = app.update(Message::Undo);
        assert_eq!(app.workspace.tareas().len(), 3);
    }

    #[test]
    fn a_column_limit_warns_but_does_not_block() {
        let (mut app, card) = app_with_kanban_task();
        let proyecto = app.selected_proyecto.unwrap();
        let column = app.workspace.kanban_columns_of(proyecto)[1].id();
        app.workspace
            .create_kanban_tarea_in_column(proyecto, "Busy", column)
            .unwrap();
        let _ = app.update(Message::OpenKanbanColumnMenu(column));
        let _ = app.update(Message::SetKanbanColumnLimit(column, Some(1)));
        assert!(app.kanban_column_menu.is_some(), "it can be changed again");
        draw(&app);

        let _ = app.update(Message::MoveKanbanTareaDirect(card, column));
        assert_eq!(app.workspace.tarea(card).unwrap().column_id(), Some(column));
        assert!(
            app.workspace
                .kanban_column(column)
                .unwrap()
                .is_over_limit(2)
        );
        let _ = app.update(Message::CloseOverlays);
        draw(&app);
    }

    #[test]
    fn a_card_held_near_an_edge_scrolls_its_column() {
        use iced::Rectangle;
        use std::time::Duration;
        let (mut app, card) = app_with_kanban_task();
        let proyecto = app.selected_proyecto.unwrap();
        let column = app.workspace.kanban_columns_of(proyecto)[0].id();
        let area = Rectangle {
            x: 100.0,
            y: 100.0,
            width: 260.0,
            height: 400.0,
        };
        let _ = app.update(Message::KanbanViewport(Some(0), area));
        let _ = app.update(Message::CursorMoved { x: 200.0, y: 300.0 });
        let _ = app.update(Message::StartKanbanDrag(card));
        let _ = app.update(Message::HoverKanbanColumn(column));
        let start = std::time::Instant::now();
        let frame = |app: &mut TaskflowApp, millis: u64| {
            app.update(Message::Frame(start + Duration::from_millis(millis)))
                .units()
        };
        let _ = frame(&mut app, 0);
        assert_eq!(frame(&mut app, 16), 0);

        let _ = app.update(Message::CursorMoved { x: 200.0, y: 498.0 });
        assert_eq!(frame(&mut app, 32), 1);
        draw(&app);
        let _ = app.update(Message::PointerReleased);
        assert_eq!(frame(&mut app, 48), 0);
    }

    #[test]
    fn closing_the_window_hides_it_only_when_the_tray_is_there() {
        let (mut app, _, [one, ..]) = app_with_tasks();
        let _ = app.update(Message::OpenTaskEditor(one));
        let _ = app.update(Message::TaskEditorTitleChanged("Draft".to_owned()));
        let _ = app.update(Message::CloseRequested(window::Id::unique()));
        assert_eq!(
            app.open_dialog(),
            Some(Dialog::DiscardChanges),
            "without a tray it would really close"
        );
        let _ = app.update(Message::CancelDiscardChanges);

        let _ = app.update(Message::Tray(crate::tray::TrayEvent::Ready));
        let _ = app.update(Message::CloseRequested(window::Id::unique()));
        assert_eq!(app.open_dialog(), Some(Dialog::Tarea), "nothing is lost");
        assert!(app.tray_hint_shown);
    }

    #[test]
    fn each_reminder_is_announced_once() {
        let (mut app, id) = app_with_cita();
        let _ = app.update(Message::OpenEditCita(id, CITA_DATE.to_owned()));
        let _ = app.update(Message::CitaEditorReminderChanged(Some(15)));
        let _ = app.update(Message::SaveCitaEditor);
        app.settings.task_reminder_hour = None;

        assert!(app.due_notices(CITA_DATE, 8 * 60 + 44).is_empty());
        let notices = app.due_notices(CITA_DATE, 8 * 60 + 45);
        assert_eq!(notices.len(), 1);
        assert_eq!(notices[0].0, "Standup");
        assert!(app.due_notices(CITA_DATE, 8 * 60 + 46).is_empty());
    }

    #[test]
    fn due_tasks_are_summed_up_once_a_day() {
        let (mut app, _, [one, two, _]) = app_with_tasks();
        app.change_tarea(one, |details| details.due_date = Some(CITA_DATE.to_owned()));
        app.change_tarea(two, |details| {
            details.due_date = Some("2026-12-01".to_owned());
        });
        app.settings.task_reminder_hour = Some(9);

        assert!(app.due_notices(CITA_DATE, 8 * 60 + 59).is_empty());
        let notices = app.due_notices(CITA_DATE, 9 * 60);
        assert_eq!(notices.len(), 1);
        assert!(notices[0].1.contains("One") && notices[0].1.contains("Two"));
        assert!(app.due_notices(CITA_DATE, 10 * 60).is_empty());
        assert_eq!(app.due_notices("2026-12-29", 9 * 60).len(), 1);
    }

    #[test]
    fn reminders_are_not_repeated_after_a_restart() {
        let (mut app, id) = app_with_cita();
        let _ = app.update(Message::OpenEditCita(id, CITA_DATE.to_owned()));
        let _ = app.update(Message::CitaEditorReminderChanged(Some(15)));
        let _ = app.update(Message::SaveCitaEditor);
        let entorno = app.workspace.entornos()[0].id();
        let proyecto = app.workspace.create_proyecto(entorno, "Obriva").unwrap();
        let tarea = app.workspace.create_tarea(proyecto, "Due").unwrap();
        app.change_tarea(tarea, |details| {
            details.due_date = Some(CITA_DATE.to_owned());
        });
        app.settings.task_reminder_hour = Some(9);

        assert_eq!(app.due_notices(CITA_DATE, 9 * 60).len(), 2);
        let prefs = app.persist_snapshot().prefs;
        assert_eq!(prefs.task_reminder_date.as_deref(), Some(CITA_DATE));
        assert!(prefs.last_reminder_check.is_some());

        let mut restarted = TaskflowApp::from_loaded(app.workspace.clone(), prefs, None);
        restarted.persist_enabled = false;
        restarted.db_path = None;
        restarted.settings.task_reminder_hour = Some(9);
        assert!(restarted.due_notices(CITA_DATE, 9 * 60 + 1).is_empty());
    }

    #[test]
    fn deleting_a_project_asks_for_confirmation_first() {
        let (mut app, task) = app_with_kanban_task();
        let proyecto = app.selected_proyecto.unwrap();
        let ask = |app: &mut TaskflowApp| {
            let _ = app.update(Message::OpenProyectoItemMenu(proyecto));
            let _ = app.update(Message::DeleteProyecto);
            assert_eq!(app.open_dialog(), Some(Dialog::DeleteProyecto));
            assert!(app.workspace.tarea(task).is_some());
        };

        for cancel in [Message::CancelDeleteProyecto, Message::CloseOverlays] {
            ask(&mut app);
            let _ = app.update(cancel);
            assert_eq!(app.open_dialog(), None);
            assert!(app.workspace.proyecto(proyecto).is_some());
        }

        ask(&mut app);
        let _ = app.update(Message::ConfirmDeleteProyecto);
        assert!(app.workspace.proyecto(proyecto).is_none());
        assert!(app.workspace.tarea(task).is_none());
        assert_eq!(app.selected_proyecto, None);
        assert_eq!(app.open_dialog(), None);

        let _ = app.update(Message::Undo);
        assert!(app.workspace.tarea(task).is_some());
    }

    #[test]
    fn look_tick_defers_the_look_json_disk_check() {
        let dir = std::env::temp_dir().join(format!("obriva-look-tick-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("look.json");
        std::fs::write(&path, "{}").unwrap();

        let mut app = test_app();
        app.look_path = Some(path);
        app.look_stamp = None;
        let _ = app.update(Message::LookTick);
        assert!(
            app.look_stamp.is_none(),
            "LookTick must not stat look.json on the update thread"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn opening_settings_does_not_list_backups_from_the_real_data_dir() {
        let mut app = test_app();
        app.backups.push(crate::settings::BackupEntry {
            filename: "stale.json".to_owned(),
            path: std::path::PathBuf::from("stale.json"),
            size: 1,
        });
        let _ = app.update(Message::OpenSettings);
        assert!(app.settings_open);
        assert!(
            app.backups.is_empty()
                || app
                    .backups
                    .iter()
                    .all(|entry| entry.filename == "stale.json"),
            "disabled persistence must not list backups from APPDATA during update"
        );
        assert!(
            app.backups
                .iter()
                .any(|entry| entry.filename == "stale.json"),
            "update() should leave backup listing to a later task"
        );
    }

    #[test]
    fn save_error_goes_away_after_the_next_successful_save() {
        let dir = std::env::temp_dir().join(format!("obriva-app-save-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let blocker = dir.join("not-a-folder");
        std::fs::write(&blocker, "file").unwrap();

        let mut app = test_app();
        app.persist_enabled = true;
        app.db_path = Some(blocker.join("obriva.db"));
        app.entorno_name_draft = "Personal".to_owned();
        let _ = app.update(Message::CreateEntorno);
        assert!(app.persist_error.is_some());

        let db_path = dir.join("obriva.db");
        app.db_path = Some(db_path.clone());
        let _ = app.update(Message::ToggleSidebar);
        assert_eq!(app.persist_error, None);
        assert_eq!(load(&db_path).unwrap().workspace, app.workspace);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn load_error_stays_while_saving_is_disabled() {
        let mut app =
            TaskflowApp::from_loaded(Workspace::new(), UiPrefs::default(), Some("load failed"));
        app.persist_enabled = false;
        app.db_path = None;
        let _ = app.update(Message::ToggleSidebar);
        assert_eq!(app.persist_error.as_deref(), Some("load failed"));
    }

    #[test]
    fn daily_backup_skips_empty_and_unloaded_workspaces() {
        let mut app = test_app();
        app.db_path = Some(std::env::temp_dir().join("obriva-never-written.db"));
        app.persist_enabled = true;
        assert_eq!(app.start_daily_backup().units(), 0, "empty workspace");

        app.workspace.create_entorno("Personal").unwrap();
        assert_eq!(app.start_daily_backup().units(), 1);

        app.persist_enabled = false;
        assert_eq!(app.start_daily_backup().units(), 0, "data failed to load");
    }

    #[test]
    fn settings_backup_io_uses_the_app_database_path() {
        let dir = std::env::temp_dir().join(format!("obriva-app-backups-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let db_path = dir.join("obriva.db");
        let mut source = Workspace::new();
        source.create_entorno("From temp").unwrap();
        crate::settings::write_backup(&dir, &source, "20261228-090000").unwrap();

        let mut app = test_app();
        app.persist_enabled = true;
        app.db_path = Some(db_path);
        let _ = app.update(Message::OpenSettings);
        assert!(
            app.backups.is_empty(),
            "OpenSettings must not list backups on the update thread"
        );

        let listed = crate::settings::list_json_backups(&dir);
        let _ = app.update(Message::BackupsListed(listed));
        assert_eq!(app.backups.len(), 1);
        assert_eq!(
            app.backups[0].filename,
            "obriva-backup-20261228-090000.json"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }
}
