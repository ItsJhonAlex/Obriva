//! User settings for Obriva, stored as \`settings.json\` next to \`obriva.db\`.

use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use taskflow_core::{Priority, Recurrence, TaskBoard, Workspace};

use crate::i18n::Language;

pub const SETTINGS_FILE: &str = "settings.json";
pub use taskflow_store::BACKUPS_DIR;

const DAILY_BACKUP_PREFIX: &str = "obriva-auto";
/// Automatic backups kept, one per day. Other backups are never deleted.
pub const DAILY_BACKUPS_KEPT: usize = 7;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum LanguageSetting {
    /// Follow \`look.json\` / \`--lang\` / the default language.
    #[default]
    FollowLook,
    English,
    Spanish,
}

impl LanguageSetting {
    pub const ALL: [Self; 3] = [Self::FollowLook, Self::English, Self::Spanish];

    fn key(self) -> &'static str {
        match self {
            Self::FollowLook => "look",
            Self::English => "en",
            Self::Spanish => "es",
        }
    }

    fn from_key(value: &str) -> Self {
        match value.trim().to_ascii_lowercase().as_str() {
            "en" | "english" => Self::English,
            "es" | "spanish" => Self::Spanish,
            _ => Self::FollowLook,
        }
    }

    /// Resolves the language to display.
    pub fn resolve(self, look_language: Language) -> Language {
        match self {
            Self::FollowLook => look_language,
            Self::English => Language::En,
            Self::Spanish => Language::Es,
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum ThemeSettingPref {
    /// Follow \`look.json\` (rustyfiles look) or the system theme.
    #[default]
    FollowLook,
    Light,
    Dark,
}

impl ThemeSettingPref {
    pub const ALL: [Self; 3] = [Self::FollowLook, Self::Light, Self::Dark];

    fn key(self) -> &'static str {
        match self {
            Self::FollowLook => "look",
            Self::Light => "light",
            Self::Dark => "dark",
        }
    }

    fn from_key(value: &str) -> Self {
        match value.trim().to_ascii_lowercase().as_str() {
            "light" => Self::Light,
            "dark" => Self::Dark,
            _ => Self::FollowLook,
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum StartupView {
    #[default]
    LastProject,
    Agenda,
    Calendar,
}

impl StartupView {
    pub const ALL: [Self; 3] = [Self::LastProject, Self::Agenda, Self::Calendar];

    pub fn opens_agenda(self) -> bool {
        self == Self::Agenda
    }

    pub fn opens_calendar(self) -> bool {
        self == Self::Calendar
    }

    fn key(self) -> &'static str {
        match self {
            Self::LastProject => "last_project",
            Self::Agenda => "agenda",
            Self::Calendar => "calendar",
        }
    }

    fn from_key(value: &str) -> Self {
        match value.trim().to_ascii_lowercase().as_str() {
            "agenda" | "today" => Self::Agenda,
            "calendar" => Self::Calendar,
            _ => Self::LastProject,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AppSettings {
    pub language: LanguageSetting,
    pub theme: ThemeSettingPref,
    pub startup_view: StartupView,
    pub default_board: TaskBoard,
    pub default_priority: Priority,
    pub agenda_show_completed: bool,
    /// Hour of the daily reminder of due tasks, or `None` to turn it off.
    pub task_reminder_hour: Option<u8>,
}

/// Stored instead of an hour when the reminder is turned off.
const TASK_REMINDER_OFF: &str = "off";

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            language: LanguageSetting::FollowLook,
            theme: ThemeSettingPref::FollowLook,
            startup_view: StartupView::LastProject,
            default_board: TaskBoard::Checklist,
            default_priority: Priority::None,
            agenda_show_completed: false,
            task_reminder_hour: Some(9),
        }
    }
}

#[derive(Debug, Default, Serialize, Deserialize)]
struct SettingsFile {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    language: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    theme: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    startup_view: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    default_board: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    default_priority: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    agenda_show_completed: Option<bool>,
    /// `HH:00` or `off`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    task_reminder: Option<String>,
}

fn task_reminder_from_key(value: &str) -> Option<u8> {
    if value.trim().eq_ignore_ascii_case(TASK_REMINDER_OFF) {
        return None;
    }
    taskflow_core::TimeOfDay::parse(value)
        .map_or(AppSettings::default().task_reminder_hour, |time| {
            Some(time.hour())
        })
}

impl AppSettings {
    pub fn to_json(self) -> String {
        let file = SettingsFile {
            language: Some(self.language.key().to_owned()),
            theme: Some(self.theme.key().to_owned()),
            startup_view: Some(self.startup_view.key().to_owned()),
            default_board: Some(self.default_board.as_key().to_owned()),
            default_priority: Some(self.default_priority.as_key().to_owned()),
            agenda_show_completed: Some(self.agenda_show_completed),
            task_reminder: Some(self.task_reminder_hour.map_or_else(
                || TASK_REMINDER_OFF.to_owned(),
                |hour| format!("{hour:02}:00"),
            )),
        };
        let mut json = serde_json::to_string_pretty(&file).unwrap_or_else(|_| "{}".to_owned());
        json.push('\n');
        json
    }

    /// Parses settings JSON. Invalid JSON yields defaults; unknown or missing
    /// fields fall back to their default individually.
    pub fn from_json(raw: &str) -> Self {
        let Ok(file) = serde_json::from_str::<SettingsFile>(raw) else {
            return Self::default();
        };
        let defaults = Self::default();
        Self {
            language: file
                .language
                .as_deref()
                .map(LanguageSetting::from_key)
                .unwrap_or(defaults.language),
            theme: file
                .theme
                .as_deref()
                .map(ThemeSettingPref::from_key)
                .unwrap_or(defaults.theme),
            startup_view: file
                .startup_view
                .as_deref()
                .map(StartupView::from_key)
                .unwrap_or(defaults.startup_view),
            default_board: file
                .default_board
                .as_deref()
                .map(TaskBoard::from_key)
                .unwrap_or(defaults.default_board),
            default_priority: file
                .default_priority
                .as_deref()
                .map(Priority::from_key)
                .unwrap_or(defaults.default_priority),
            agenda_show_completed: file
                .agenda_show_completed
                .unwrap_or(defaults.agenda_show_completed),
            task_reminder_hour: file
                .task_reminder
                .as_deref()
                .map_or(defaults.task_reminder_hour, task_reminder_from_key),
        }
    }
}

/// \`settings.json\` lives in the same folder as the active database.
pub fn settings_path(db_path: &Path) -> PathBuf {
    data_dir(db_path).join(SETTINGS_FILE)
}

pub fn data_dir(db_path: &Path) -> PathBuf {
    db_path
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_else(|| PathBuf::from("."))
}

/// Loads settings; a missing or unreadable file yields defaults.
pub fn load_settings(path: &Path) -> AppSettings {
    match fs::read_to_string(path) {
        Ok(raw) => AppSettings::from_json(raw.trim_start_matches('\u{feff}')),
        Err(_) => AppSettings::default(),
    }
}

/// Saves settings atomically: write a temp file, then replace the target.
pub fn save_settings(path: &Path, settings: &AppSettings) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let tmp = path.with_extension("json.tmp");
    fs::write(&tmp, settings.to_json())?;
    if fs::rename(&tmp, path).is_err() {
        // Windows rename fails when the destination exists.
        let _ = fs::remove_file(path);
        fs::rename(&tmp, path)?;
    }
    Ok(())
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct WorkspaceStats {
    pub espacios: usize,
    pub proyectos: usize,
    pub open_tasks: usize,
    pub completed_tasks: usize,
    pub citas: usize,
}

/// Counts spaces, projects, appointments and the tasks of both boards.
pub fn workspace_stats(workspace: &Workspace) -> WorkspaceStats {
    let mut stats = WorkspaceStats {
        espacios: workspace.entornos().len(),
        proyectos: workspace.proyectos().len(),
        citas: workspace.citas().len(),
        ..WorkspaceStats::default()
    };
    for proyecto in workspace.proyectos() {
        for tarea in workspace.tareas_of(proyecto.id()) {
            if workspace.is_tarea_completed(tarea) {
                stats.completed_tasks += 1;
            } else {
                stats.open_tasks += 1;
            }
        }
    }
    stats
}

/// Local timestamp formatted as \`YYYYMMDD-HHMMSS\`.
pub fn local_timestamp() -> String {
    #[cfg(windows)]
    {
        // SAFETY: GetLocalTime takes no arguments and only fills a SYSTEMTIME value.
        let now = unsafe { windows::Win32::System::SystemInformation::GetLocalTime() };
        format!(
            "{:04}{:02}{:02}-{:02}{:02}{:02}",
            now.wYear, now.wMonth, now.wDay, now.wHour, now.wMinute, now.wSecond
        )
    }
    #[cfg(not(windows))]
    {
        let secs = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs() as i64)
            .unwrap_or(0);
        let days = secs.div_euclid(86_400);
        let rem = secs.rem_euclid(86_400);
        let date = taskflow_core::add_days("1970-01-01", days).unwrap_or_default();
        format!(
            "{}-{:02}{:02}{:02}",
            date.replace('-', ""),
            rem / 3600,
            (rem % 3600) / 60,
            rem % 60
        )
    }
}

fn backup_json(workspace: &Workspace, exported_at: &str) -> String {
    let entornos: Vec<serde_json::Value> = workspace
        .entornos()
        .iter()
        .map(|entorno| {
            serde_json::json!({
                "id": entorno.id().get(),
                "name": entorno.name(),
                "color": entorno.color().as_key(),
                "icon": entorno.icon(),
            })
        })
        .collect();
    let proyectos: Vec<serde_json::Value> = workspace
        .proyectos()
        .iter()
        .map(|proyecto| {
            serde_json::json!({
                "id": proyecto.id().get(),
                "entorno_id": proyecto.entorno_id().get(),
                "name": proyecto.name(),
                "board": proyecto.board().as_key(),
                "color": proyecto.color().as_key(),
                "icon": proyecto.icon(),
                "archived": proyecto.is_archived(),
            })
        })
        .collect();
    let kanban_columns: Vec<serde_json::Value> = workspace
        .kanban_columns()
        .iter()
        .map(|col| {
            serde_json::json!({
                "id": col.id().get(),
                "proyecto_id": col.proyecto_id().get(),
                "name": col.name(),
                "position": col.position(),
                "is_done": col.is_done(),
                "limit": col.limit(),
            })
        })
        .collect();
    let tareas: Vec<serde_json::Value> = workspace
        .tareas()
        .iter()
        .enumerate()
        .map(|(position, tarea)| {
            serde_json::json!({
                "position": position,
                "id": tarea.id().get(),
                "proyecto_id": tarea.proyecto_id().get(),
                "title": tarea.title(),
                "board": tarea.board().as_key(),
                "done": tarea.done(),
                "column": tarea.column().map(|column| column.as_key()),
                "column_id": tarea.column_id().map(|id| id.get()),
                "priority": tarea.priority().as_key(),
                "due_date": tarea.due_date(),
                "recurrence": tarea.recurrence().key(),
                "recurrence_day": tarea.recurrence_day(),
                "completed_on": tarea.completed_on(),
                "archived": tarea.is_archived(),
                "notes": tarea.notes(),
                "tags": tarea.tags(),
                "subtareas": tarea
                    .subtareas()
                    .iter()
                    .map(|sub| serde_json::json!({
                        "id": sub.id().get(),
                        "title": sub.title(),
                        "done": sub.done(),
                    }))
                    .collect::<Vec<_>>(),
            })
        })
        .collect();

    let citas: Vec<serde_json::Value> = workspace
        .citas()
        .iter()
        .map(|cita| {
            serde_json::json!({
                "id": cita.id().get(),
                "entorno_id": cita.entorno_id().get(),
                "proyecto_id": cita.proyecto_id().map(|id| id.get()),
                "title": cita.title(),
                "date": cita.date(),
                "start_time": cita.start_time().format(),
                "end_time": cita.end_time().format(),
                "location": cita.location(),
                "notes": cita.notes(),
                "color": cita.color().as_key(),
                "recurrence": cita.recurrence().key(),
                "until": cita.until(),
                "excluded": cita.excluded(),
                "reminder": cita.reminder(),
            })
        })
        .collect();

    let document = serde_json::json!({
        "app": "Obriva",
        "version": env!("CARGO_PKG_VERSION"),
        "exported_at": exported_at,
        "entornos": entornos,
        "proyectos": proyectos,
        "kanban_columns": kanban_columns,
        "tareas": tareas,
        "citas": citas,
    });
    let mut json = serde_json::to_string_pretty(&document).unwrap_or_else(|_| "{}".to_owned());
    json.push('\n');
    json
}

/// Writes \`<data_dir>/backups/obriva-backup-<timestamp>.json\` and returns its path.
pub fn write_backup(
    data_dir: &Path,
    workspace: &Workspace,
    timestamp: &str,
) -> std::io::Result<PathBuf> {
    let dir = data_dir.join(BACKUPS_DIR);
    fs::create_dir_all(&dir)?;
    let path = dir.join(format!("obriva-backup-{timestamp}.json"));
    let tmp = path.with_extension("json.tmp");
    fs::write(&tmp, backup_json(workspace, timestamp))?;
    if path.exists() {
        let _ = fs::remove_file(&path);
    }
    fs::rename(&tmp, &path)?;
    Ok(path)
}

/// A JSON backup file found in \`<data_dir>/backups/\`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BackupEntry {
    pub filename: String,
    pub path: PathBuf,
    pub size: u64,
}

/// Why a JSON backup could not be imported.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BackupImportError {
    /// The file could not be read.
    ReadFailed(String),
    /// The contents are not valid JSON.
    InvalidJson(String),
    /// The JSON is valid but not an Obriva backup object.
    NotABackup,
    /// A required top-level array is missing.
    MissingArray(&'static str),
    /// An entry is missing a required field or has the wrong type.
    InvalidField(String),
    /// Two entries share the same id.
    DuplicateId { kind: &'static str, id: u64 },
    /// An entry references a parent that is not in the backup.
    DanglingReference {
        kind: &'static str,
        id: u64,
        parent: u64,
    },
    /// The safety backup of the current data could not be written.
    SafetyBackupFailed(String),
}

impl std::fmt::Display for BackupImportError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::ReadFailed(detail) => write!(f, "could not read the file: {detail}"),
            Self::InvalidJson(detail) => write!(f, "invalid JSON: {detail}"),
            Self::NotABackup => write!(f, "not an Obriva backup"),
            Self::MissingArray(name) => write!(f, "missing \"{name}\" array"),
            Self::InvalidField(detail) => write!(f, "invalid field: {detail}"),
            Self::DuplicateId { kind, id } => write!(f, "duplicate {kind} id {id}"),
            Self::DanglingReference { kind, id, parent } => {
                write!(f, "{kind} {id} references missing parent {parent}")
            }
            Self::SafetyBackupFailed(detail) => {
                write!(f, "could not create the safety backup: {detail}")
            }
        }
    }
}

impl std::error::Error for BackupImportError {}

/// Result of a successful import: the restored workspace and the file name of
/// the safety backup written before replacing the current data.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportedBackup {
    pub workspace: Workspace,
    pub safety_backup: String,
}

fn field_error(detail: impl Into<String>) -> BackupImportError {
    BackupImportError::InvalidField(detail.into())
}

fn required_u64(
    value: &serde_json::Value,
    key: &str,
    context: &str,
) -> Result<u64, BackupImportError> {
    value
        .get(key)
        .and_then(serde_json::Value::as_u64)
        .ok_or_else(|| field_error(format!("{context}: missing or invalid \"{key}\"")))
}

fn required_str<'a>(
    value: &'a serde_json::Value,
    key: &str,
    context: &str,
) -> Result<&'a str, BackupImportError> {
    value
        .get(key)
        .and_then(serde_json::Value::as_str)
        .ok_or_else(|| field_error(format!("{context}: missing or invalid \"{key}\"")))
}

fn optional_str<'a>(
    value: &'a serde_json::Value,
    key: &str,
    context: &str,
) -> Result<Option<&'a str>, BackupImportError> {
    match value.get(key) {
        None | Some(serde_json::Value::Null) => Ok(None),
        Some(serde_json::Value::String(text)) => Ok(Some(text.as_str())),
        Some(_) => Err(field_error(format!("{context}: \"{key}\" must be text"))),
    }
}

fn optional_bool(
    value: &serde_json::Value,
    key: &str,
    context: &str,
    default: bool,
) -> Result<bool, BackupImportError> {
    match value.get(key) {
        None | Some(serde_json::Value::Null) => Ok(default),
        Some(serde_json::Value::Bool(flag)) => Ok(*flag),
        Some(_) => Err(field_error(format!(
            "{context}: \"{key}\" must be true or false"
        ))),
    }
}

fn optional_u16(
    value: &serde_json::Value,
    key: &str,
    context: &str,
) -> Result<Option<u16>, BackupImportError> {
    match value.get(key) {
        None | Some(serde_json::Value::Null) => Ok(None),
        Some(number) => number
            .as_u64()
            .and_then(|number| u16::try_from(number).ok())
            .map(Some)
            .ok_or_else(|| field_error(format!("{context}: \"{key}\" must be a number"))),
    }
}

fn optional_text_list(
    value: &serde_json::Value,
    key: &str,
    context: &str,
) -> Result<Vec<String>, BackupImportError> {
    let invalid = || field_error(format!("{context}: \"{key}\" must be a list of text"));
    match value.get(key) {
        None | Some(serde_json::Value::Null) => Ok(Vec::new()),
        Some(serde_json::Value::Array(items)) => items
            .iter()
            .map(|item| item.as_str().map(str::to_owned).ok_or_else(invalid))
            .collect(),
        Some(_) => Err(invalid()),
    }
}

fn required_array<'a>(
    document: &'a serde_json::Value,
    key: &'static str,
) -> Result<&'a Vec<serde_json::Value>, BackupImportError> {
    match document.get(key) {
        None | Some(serde_json::Value::Null) => Err(BackupImportError::MissingArray(key)),
        Some(serde_json::Value::Array(items)) => Ok(items),
        Some(_) => Err(field_error(format!("\"{key}\" must be an array"))),
    }
}

fn object_entry<'a>(
    value: &'a serde_json::Value,
    context: &str,
) -> Result<&'a serde_json::Value, BackupImportError> {
    if value.is_object() {
        Ok(value)
    } else {
        Err(field_error(format!("{context}: expected an object")))
    }
}

fn check_unique(
    seen: &mut std::collections::HashSet<u64>,
    kind: &'static str,
    id: u64,
) -> Result<(), BackupImportError> {
    if seen.insert(id) {
        Ok(())
    } else {
        Err(BackupImportError::DuplicateId { kind, id })
    }
}

/// Parses and validates an Obriva JSON backup.
///
/// Older backups without \`kanban_columns\`, colors, icons, rich task fields or
/// \`subtareas\` import cleanly with defaults. Invalid JSON, missing required
/// arrays, duplicate ids and dangling references are rejected.
pub fn parse_json_backup(json: &str) -> Result<Workspace, BackupImportError> {
    use std::collections::HashSet;
    use taskflow_core::{
        AccentColor, Cita, CitaId, CitaSchedule, Entorno, EntornoId, KanbanColumn, KanbanColumnDef,
        KanbanColumnId, Priority, Proyecto, ProyectoId, Subtarea, SubtareaId, Tarea, TareaId,
        TaskBoard, TimeOfDay, is_valid_iso_date,
    };

    let raw = json.trim_start_matches('\u{feff}');
    let document: serde_json::Value = serde_json::from_str(raw)
        .map_err(|error| BackupImportError::InvalidJson(error.to_string()))?;
    if !document.is_object() {
        return Err(BackupImportError::NotABackup);
    }

    // Spaces.
    let mut entorno_ids = HashSet::new();
    let mut entornos = Vec::new();
    for (index, entry) in required_array(&document, "entornos")?.iter().enumerate() {
        let context = format!("entornos[{index}]");
        let entry = object_entry(entry, &context)?;
        let id = required_u64(entry, "id", &context)?;
        check_unique(&mut entorno_ids, "space", id)?;
        let name = required_str(entry, "name", &context)?.to_owned();
        let color = optional_str(entry, "color", &context)?
            .map(AccentColor::from_key)
            .unwrap_or_default();
        let icon = optional_str(entry, "icon", &context)?.map(str::to_owned);
        entornos.push(Entorno::restore(EntornoId::new(id), name, color, icon));
    }

    // Projects.
    let mut proyecto_ids = HashSet::new();
    let mut proyectos = Vec::new();
    for (index, entry) in required_array(&document, "proyectos")?.iter().enumerate() {
        let context = format!("proyectos[{index}]");
        let entry = object_entry(entry, &context)?;
        let id = required_u64(entry, "id", &context)?;
        check_unique(&mut proyecto_ids, "project", id)?;
        let entorno_id = required_u64(entry, "entorno_id", &context)?;
        if !entorno_ids.contains(&entorno_id) {
            return Err(BackupImportError::DanglingReference {
                kind: "project",
                id,
                parent: entorno_id,
            });
        }
        let name = required_str(entry, "name", &context)?.to_owned();
        let board = optional_str(entry, "board", &context)?
            .map(TaskBoard::from_key)
            .unwrap_or(TaskBoard::Checklist);
        let color = optional_str(entry, "color", &context)?
            .map(AccentColor::from_key)
            .unwrap_or_default();
        let icon = optional_str(entry, "icon", &context)?.map(str::to_owned);
        let archived = optional_bool(entry, "archived", &context, false)?;
        proyectos.push(Proyecto::restore_with_archived(
            ProyectoId::new(id),
            EntornoId::new(entorno_id),
            name,
            board,
            color,
            icon,
            archived,
        ));
    }

    // Kanban columns (optional: older backups get the default three columns).
    let mut column_ids = HashSet::new();
    let mut kanban_columns = Vec::new();
    let column_entries: &[serde_json::Value] = match document.get("kanban_columns") {
        None | Some(serde_json::Value::Null) => &[],
        Some(serde_json::Value::Array(items)) => items,
        Some(_) => return Err(field_error("\"kanban_columns\" must be an array")),
    };
    for (index, entry) in column_entries.iter().enumerate() {
        let context = format!("kanban_columns[{index}]");
        let entry = object_entry(entry, &context)?;
        let id = required_u64(entry, "id", &context)?;
        check_unique(&mut column_ids, "column", id)?;
        let proyecto_id = required_u64(entry, "proyecto_id", &context)?;
        if !proyecto_ids.contains(&proyecto_id) {
            return Err(BackupImportError::DanglingReference {
                kind: "column",
                id,
                parent: proyecto_id,
            });
        }
        let name = required_str(entry, "name", &context)?.to_owned();
        let position = match entry.get("position") {
            None | Some(serde_json::Value::Null) => index,
            Some(value) => value
                .as_u64()
                .map(|position| position as usize)
                .ok_or_else(|| field_error(format!("{context}: \"position\" must be a number")))?,
        };
        let is_done = optional_bool(entry, "is_done", &context, false)?;
        let limit = optional_u16(entry, "limit", &context)?;
        kanban_columns.push(
            KanbanColumnDef::restore(
                KanbanColumnId::new(id),
                ProyectoId::new(proyecto_id),
                name,
                position,
                is_done,
            )
            .with_limit(limit),
        );
    }

    // Tasks.
    let mut tarea_ids = HashSet::new();
    let mut subtarea_ids = HashSet::new();
    let mut tareas = Vec::new();
    let mut tarea_positions: Vec<(usize, usize)> = Vec::new();
    for (index, entry) in required_array(&document, "tareas")?.iter().enumerate() {
        let context = format!("tareas[{index}]");
        let entry = object_entry(entry, &context)?;
        let id = required_u64(entry, "id", &context)?;
        check_unique(&mut tarea_ids, "task", id)?;
        let proyecto_id = required_u64(entry, "proyecto_id", &context)?;
        if !proyecto_ids.contains(&proyecto_id) {
            return Err(BackupImportError::DanglingReference {
                kind: "task",
                id,
                parent: proyecto_id,
            });
        }
        let title = required_str(entry, "title", &context)?.to_owned();
        let board = optional_str(entry, "board", &context)?
            .map(TaskBoard::from_key)
            .unwrap_or(TaskBoard::Checklist);
        let done = optional_bool(entry, "done", &context, false)?;
        let column = match optional_str(entry, "column", &context)? {
            Some(key) => KanbanColumn::from_key(key),
            None if done && board == TaskBoard::Kanban => KanbanColumn::Done,
            None => KanbanColumn::Todo,
        };
        let column_id = match entry.get("column_id") {
            None | Some(serde_json::Value::Null) => None,
            Some(value) => Some(KanbanColumnId::new(value.as_u64().ok_or_else(|| {
                field_error(format!("{context}: \"column_id\" must be a number"))
            })?)),
        };
        let priority = optional_str(entry, "priority", &context)?
            .map(Priority::from_key)
            .unwrap_or_default();
        let due_date = match optional_str(entry, "due_date", &context)? {
            Some(date) if !date.trim().is_empty() => {
                let date = date.trim();
                if !is_valid_iso_date(date) {
                    return Err(field_error(format!(
                        "{context}: \"due_date\" must be YYYY-MM-DD"
                    )));
                }
                Some(date.to_owned())
            }
            _ => None,
        };
        let recurrence = optional_str(entry, "recurrence", &context)?
            .map(Recurrence::parse)
            .unwrap_or(Recurrence::None);
        let recurrence_day = match entry.get("recurrence_day") {
            None | Some(serde_json::Value::Null) => None,
            Some(value) => value.as_u64().and_then(|day| u8::try_from(day).ok()),
        };
        let notes = optional_str(entry, "notes", &context)?
            .unwrap_or_default()
            .to_owned();
        let tags = optional_text_list(entry, "tags", &context)?;
        let completed_on = optional_str(entry, "completed_on", &context)?.map(str::to_owned);
        let archived = optional_bool(entry, "archived", &context, false)?;
        let mut subtareas = Vec::new();
        match entry.get("subtareas") {
            None | Some(serde_json::Value::Null) => {}
            Some(serde_json::Value::Array(items)) => {
                for (sub_index, sub) in items.iter().enumerate() {
                    let sub_context = format!("{context}.subtareas[{sub_index}]");
                    let sub = object_entry(sub, &sub_context)?;
                    let sub_id = required_u64(sub, "id", &sub_context)?;
                    check_unique(&mut subtarea_ids, "subtask", sub_id)?;
                    let sub_title = required_str(sub, "title", &sub_context)?.to_owned();
                    let sub_done = optional_bool(sub, "done", &sub_context, false)?;
                    subtareas.push(Subtarea::restore(
                        SubtareaId::new(sub_id),
                        sub_title,
                        sub_done,
                    ));
                }
            }
            Some(_) => {
                return Err(field_error(format!(
                    "{context}: \"subtareas\" must be a list"
                )));
            }
        }

        let position = match entry.get("position") {
            None | Some(serde_json::Value::Null) => index,
            Some(value) => value
                .as_u64()
                .map(|position| position as usize)
                .ok_or_else(|| field_error(format!("{context}: \"position\" must be a number")))?,
        };
        tarea_positions.push((position, index));

        tareas.push(
            Tarea::restore_with_recurrence_day(
                TareaId::new(id),
                ProyectoId::new(proyecto_id),
                title,
                board,
                done,
                column,
                column_id,
                priority,
                due_date,
                notes,
                tags,
                subtareas,
                recurrence,
                recurrence_day,
            )
            .with_completion(completed_on, archived),
        );
    }

    // Preserve the saved task order (stable for equal or missing positions).
    let mut order: Vec<usize> = (0..tareas.len()).collect();
    order.sort_by_key(|&i| tarea_positions[i]);
    let mut slots: Vec<Option<Tarea>> = tareas.into_iter().map(Some).collect();
    let tareas: Vec<Tarea> = order
        .into_iter()
        .map(|i| slots[i].take().expect("each task is placed once"))
        .collect();

    // Optional appointments (older backups omit "citas").
    let mut cita_ids = HashSet::new();
    let mut citas = Vec::new();
    if let Some(raw_citas) = document.get("citas")
        && !raw_citas.is_null()
    {
        let entries = raw_citas
            .as_array()
            .ok_or_else(|| field_error("\"citas\" must be an array"))?;
        for (index, entry) in entries.iter().enumerate() {
            let context = format!("citas[{index}]");
            let entry = object_entry(entry, &context)?;
            let id = required_u64(entry, "id", &context)?;
            check_unique(&mut cita_ids, "appointment", id)?;
            let entorno_id = required_u64(entry, "entorno_id", &context)?;
            if !entorno_ids.contains(&entorno_id) {
                return Err(BackupImportError::DanglingReference {
                    kind: "appointment",
                    id,
                    parent: entorno_id,
                });
            }
            let proyecto_id = match entry.get("proyecto_id") {
                None | Some(serde_json::Value::Null) => None,
                Some(v) => {
                    let pid = v.as_u64().ok_or_else(|| {
                        field_error(format!("{context}: \"proyecto_id\" must be a number"))
                    })?;
                    if !proyecto_ids.contains(&pid) {
                        return Err(BackupImportError::DanglingReference {
                            kind: "appointment",
                            id,
                            parent: pid,
                        });
                    }
                    Some(ProyectoId::new(pid))
                }
            };
            let title = required_str(entry, "title", &context)?.trim().to_owned();
            if title.is_empty() {
                return Err(field_error(format!("{context}: \"title\" cannot be empty")));
            }
            let date = required_str(entry, "date", &context)?.trim().to_owned();
            if !is_valid_iso_date(&date) {
                return Err(field_error(format!("{context}: invalid \"date\"")));
            }
            let start_raw = required_str(entry, "start_time", &context)?;
            let end_raw = required_str(entry, "end_time", &context)?;
            let start_time = TimeOfDay::parse(start_raw)
                .ok_or_else(|| field_error(format!("{context}: invalid \"start_time\"")))?;
            let end_time = TimeOfDay::parse(end_raw)
                .ok_or_else(|| field_error(format!("{context}: invalid \"end_time\"")))?;
            if end_time <= start_time {
                return Err(field_error(format!(
                    "{context}: \"end_time\" must be after \"start_time\""
                )));
            }
            let location = optional_str(entry, "location", &context)?
                .unwrap_or("")
                .to_owned();
            let notes = optional_str(entry, "notes", &context)?
                .unwrap_or("")
                .to_owned();
            let color = optional_str(entry, "color", &context)?
                .map(AccentColor::from_key)
                .unwrap_or_default();
            let schedule = CitaSchedule {
                recurrence: optional_str(entry, "recurrence", &context)?
                    .map(Recurrence::parse)
                    .unwrap_or_default(),
                until: optional_str(entry, "until", &context)?.map(str::to_owned),
                reminder: optional_u16(entry, "reminder", &context)?,
            };
            let excluded = optional_text_list(entry, "excluded", &context)?;
            citas.push(
                Cita::restore(
                    CitaId::new(id),
                    EntornoId::new(entorno_id),
                    proyecto_id,
                    title,
                    date,
                    start_time,
                    end_time,
                    location,
                    notes,
                    color,
                )
                .with_schedule(schedule, excluded),
            );
        }
    }

    Ok(Workspace::restore_with_citas(
        entornos,
        proyectos,
        kanban_columns,
        tareas,
        citas,
    ))
}

/// Lists \`*.json\` backups in \`<data_dir>/backups/\`, newest first.
pub fn list_json_backups(data_dir: &Path) -> Vec<BackupEntry> {
    let dir = data_dir.join(BACKUPS_DIR);
    let Ok(entries) = fs::read_dir(&dir) else {
        return Vec::new();
    };
    let mut backups: Vec<(std::time::SystemTime, BackupEntry)> = entries
        .filter_map(Result::ok)
        .filter_map(|entry| {
            let path = entry.path();
            let is_json = path
                .extension()
                .and_then(|ext| ext.to_str())
                .is_some_and(|ext| ext.eq_ignore_ascii_case("json"));
            if !is_json {
                return None;
            }
            let metadata = entry.metadata().ok()?;
            if !metadata.is_file() {
                return None;
            }
            let modified = metadata
                .modified()
                .unwrap_or(std::time::SystemTime::UNIX_EPOCH);
            Some((
                modified,
                BackupEntry {
                    filename: entry.file_name().to_string_lossy().into_owned(),
                    path,
                    size: metadata.len(),
                },
            ))
        })
        .collect();
    backups.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| b.1.filename.cmp(&a.1.filename)));
    backups.into_iter().map(|(_, entry)| entry).collect()
}

/// Reads and validates \`path\`, then writes a safety backup of
/// \`current_workspace\` as \`obriva-pre-import-<timestamp>.json\`.
///
/// The target file is validated first, so a bad backup never touches current
/// data and never creates a safety file.
pub fn import_json_backup(
    path: &Path,
    current_workspace: &Workspace,
    data_dir: &Path,
) -> Result<ImportedBackup, BackupImportError> {
    let raw = fs::read_to_string(path)
        .map_err(|error| BackupImportError::ReadFailed(error.to_string()))?;
    let workspace = parse_json_backup(&raw)?;
    let safety = write_named_backup(
        data_dir,
        current_workspace,
        "obriva-pre-import",
        &local_timestamp(),
    )
    .map_err(|error| BackupImportError::SafetyBackupFailed(error.to_string()))?;
    Ok(ImportedBackup {
        workspace,
        safety_backup: safety
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default(),
    })
}

fn write_named_backup(
    data_dir: &Path,
    workspace: &Workspace,
    prefix: &str,
    timestamp: &str,
) -> std::io::Result<PathBuf> {
    let dir = data_dir.join(BACKUPS_DIR);
    fs::create_dir_all(&dir)?;
    let mut path = dir.join(format!("{prefix}-{timestamp}.json"));
    let mut suffix = 2;
    while path.exists() {
        path = dir.join(format!("{prefix}-{timestamp}-{suffix}.json"));
        suffix += 1;
    }
    let tmp = path.with_extension("json.tmp");
    fs::write(&tmp, backup_json(workspace, timestamp))?;
    fs::rename(&tmp, &path)?;
    Ok(path)
}

/// Writes `obriva-auto-<YYYYMMDD>.json` unless `day` (`YYYY-MM-DD`) already has
/// one, then deletes the oldest automatic backups.
pub fn write_daily_backup(
    data_dir: &Path,
    workspace: &Workspace,
    day: &str,
) -> std::io::Result<()> {
    let day = day.replace('-', "");
    let dir = data_dir.join(BACKUPS_DIR);
    if !dir
        .join(format!("{DAILY_BACKUP_PREFIX}-{day}.json"))
        .is_file()
    {
        write_named_backup(data_dir, workspace, DAILY_BACKUP_PREFIX, &day)?;
    }
    prune_daily_backups(&dir);
    Ok(())
}

/// Best effort: a backup that cannot be deleted now is retried the next day.
fn prune_daily_backups(dir: &Path) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    let mut names: Vec<String> = entries
        .filter_map(Result::ok)
        .filter_map(|entry| entry.file_name().into_string().ok())
        .filter(|name| is_daily_backup(name))
        .collect();
    // The date in the name sorts chronologically.
    names.sort_unstable_by(|a, b| b.cmp(a));
    for name in names.iter().skip(DAILY_BACKUPS_KEPT) {
        let _ = fs::remove_file(dir.join(name));
    }
}

fn is_daily_backup(name: &str) -> bool {
    name.strip_prefix(DAILY_BACKUP_PREFIX)
        .and_then(|rest| rest.strip_prefix('-'))
        .and_then(|rest| rest.strip_suffix(".json"))
        .is_some_and(|day| day.len() == 8 && day.bytes().all(|byte| byte.is_ascii_digit()))
}

/// Opens a folder in the system file manager.
pub fn open_folder(path: &Path) -> std::io::Result<()> {
    fs::create_dir_all(path)?;
    #[cfg(windows)]
    {
        std::process::Command::new("explorer.exe")
            .arg(path)
            .spawn()?;
        Ok(())
    }
    #[cfg(not(windows))]
    {
        std::process::Command::new("xdg-open").arg(path).spawn()?;
        Ok(())
    }
}

/// Applies settings overrides on top of the look loaded from `look.json`.
pub fn apply_settings_to_look(
    mut look: crate::look::Look,
    settings: &AppSettings,
) -> crate::look::Look {
    use crate::look::LookTheme;

    look.language = settings.language.resolve(look.language);

    let target = match settings.theme {
        ThemeSettingPref::FollowLook => return look,
        ThemeSettingPref::Light => LookTheme::Light,
        ThemeSettingPref::Dark => LookTheme::Dark,
    };
    if look.theme == target {
        return look;
    }

    // Typography, material and the host accent survive a theme switch.
    look.switched_to(target)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "obriva-settings-test-{name}-{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn defaults_follow_look_and_last_project() {
        let settings = AppSettings::default();
        assert_eq!(settings.language, LanguageSetting::FollowLook);
        assert_eq!(settings.theme, ThemeSettingPref::FollowLook);
        assert_eq!(settings.startup_view, StartupView::LastProject);
        assert_eq!(settings.default_board, TaskBoard::Checklist);
        assert_eq!(settings.default_priority, Priority::None);
        assert!(!settings.agenda_show_completed);
        assert!(!settings.startup_view.opens_agenda());
        assert!(StartupView::Agenda.opens_agenda());
    }

    #[test]
    fn settings_round_trip_through_json() {
        let settings = AppSettings {
            language: LanguageSetting::Spanish,
            theme: ThemeSettingPref::Light,
            startup_view: StartupView::Agenda,
            default_board: TaskBoard::Kanban,
            default_priority: Priority::High,
            agenda_show_completed: true,
            task_reminder_hour: Some(18),
        };
        assert_eq!(AppSettings::from_json(&settings.to_json()), settings);

        let silent = AppSettings {
            task_reminder_hour: None,
            ..settings
        };
        assert_eq!(AppSettings::from_json(&silent.to_json()), silent);
        for raw in ["{}", r#"{ "task_reminder": "later" }"#] {
            assert_eq!(AppSettings::from_json(raw).task_reminder_hour, Some(9));
        }
    }

    #[test]
    fn invalid_or_partial_json_falls_back_to_defaults() {
        assert_eq!(AppSettings::from_json("{not json"), AppSettings::default());
        assert_eq!(AppSettings::from_json(""), AppSettings::default());
        let partial = AppSettings::from_json(r#"{ "language": "es", "theme": "neon" }"#);
        assert_eq!(partial.language, LanguageSetting::Spanish);
        assert_eq!(partial.theme, ThemeSettingPref::FollowLook);
        assert_eq!(partial.startup_view, StartupView::LastProject);
    }

    #[test]
    fn missing_or_corrupt_settings_file_loads_defaults() {
        let dir = temp_dir("load");
        let path = dir.join(SETTINGS_FILE);
        assert_eq!(load_settings(&path), AppSettings::default());
        fs::write(&path, "garbage").unwrap();
        assert_eq!(load_settings(&path), AppSettings::default());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn saved_settings_are_loaded_back_and_replaced() {
        let dir = temp_dir("save");
        let path = settings_path(&dir.join("obriva.db"));
        assert_eq!(path, dir.join(SETTINGS_FILE));
        let first = AppSettings {
            language: LanguageSetting::English,
            ..AppSettings::default()
        };
        save_settings(&path, &first).unwrap();
        assert_eq!(load_settings(&path), first);

        let second = AppSettings {
            theme: ThemeSettingPref::Dark,
            agenda_show_completed: true,
            ..first
        };
        save_settings(&path, &second).unwrap();
        assert_eq!(load_settings(&path), second);
        assert!(!path.with_extension("json.tmp").exists());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn language_setting_resolves_against_look_language() {
        assert_eq!(
            LanguageSetting::FollowLook.resolve(Language::Es),
            Language::Es
        );
        assert_eq!(LanguageSetting::English.resolve(Language::Es), Language::En);
        assert_eq!(LanguageSetting::Spanish.resolve(Language::En), Language::Es);
    }

    #[test]
    fn backup_writes_timestamped_json_snapshot() {
        let dir = temp_dir("backup");
        let mut workspace = Workspace::new();
        let e = workspace.create_entorno("Personal").unwrap();
        let p = workspace.create_proyecto(e, "Obriva").unwrap();
        workspace.create_tarea(p, "Write backup").unwrap();

        let path = write_backup(&dir, &workspace, "20261227-101500").unwrap();
        assert_eq!(
            path,
            dir.join(BACKUPS_DIR)
                .join("obriva-backup-20261227-101500.json")
        );
        let raw = fs::read_to_string(&path).unwrap();
        let value: serde_json::Value = serde_json::from_str(&raw).unwrap();
        assert_eq!(value["app"], "Obriva");
        assert_eq!(value["entornos"][0]["name"], "Personal");
        assert_eq!(value["proyectos"][0]["name"], "Obriva");
        assert_eq!(value["tareas"][0]["title"], "Write backup");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn daily_backup_is_written_once_per_day_and_can_be_restored() {
        let dir = temp_dir("daily");
        let mut morning = Workspace::new();
        morning.create_entorno("Morning").unwrap();
        write_daily_backup(&dir, &morning, "2026-12-29").unwrap();

        let mut later = morning.clone();
        later.create_entorno("Later").unwrap();
        write_daily_backup(&dir, &later, "2026-12-29").unwrap();

        let backups = list_json_backups(&dir);
        assert_eq!(backups.len(), 1);
        assert_eq!(backups[0].filename, "obriva-auto-20261229.json");
        let raw = fs::read_to_string(&backups[0].path).unwrap();
        assert_eq!(parse_json_backup(&raw).unwrap(), morning);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn daily_backups_rotate_without_touching_other_files() {
        let dir = temp_dir("daily-rotation");
        let mut workspace = Workspace::new();
        workspace.create_entorno("Personal").unwrap();
        write_backup(&dir, &workspace, "20200101-000000").unwrap();
        let backups = dir.join(BACKUPS_DIR);
        for name in [
            "obriva-pre-import-20200101-000000.json",
            "obriva-pre-migration-v7.db",
            "obriva-auto-notes.json",
        ] {
            fs::write(backups.join(name), "keep").unwrap();
        }

        for day in 1..=9 {
            write_daily_backup(&dir, &workspace, &format!("2026-12-{day:02}")).unwrap();
        }

        let mut names: Vec<String> = fs::read_dir(&backups)
            .unwrap()
            .map(|entry| entry.unwrap().file_name().into_string().unwrap())
            .collect();
        names.sort();
        let mut expected: Vec<String> = (3..=9)
            .map(|day| format!("obriva-auto-202612{day:02}.json"))
            .collect();
        expected.extend([
            "obriva-auto-notes.json".to_owned(),
            "obriva-backup-20200101-000000.json".to_owned(),
            "obriva-pre-import-20200101-000000.json".to_owned(),
            "obriva-pre-migration-v7.db".to_owned(),
        ]);
        assert_eq!(names, expected);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn stats_count_spaces_projects_and_task_states() {
        let mut workspace = Workspace::new();
        let e = workspace.create_entorno("Personal").unwrap();
        let p = workspace.create_proyecto(e, "Obriva").unwrap();
        let done = workspace.create_tarea(p, "Done").unwrap();
        workspace.create_tarea(p, "Open").unwrap();
        workspace.toggle_tarea(done).unwrap();

        assert_eq!(
            workspace_stats(&workspace),
            WorkspaceStats {
                espacios: 1,
                proyectos: 1,
                open_tasks: 1,
                completed_tasks: 1,
                citas: 0,
            }
        );
    }

    #[test]
    fn timestamp_has_backup_format() {
        let stamp = local_timestamp();
        assert_eq!(stamp.len(), 15);
        assert_eq!(&stamp[8..9], "-");
        assert!(
            stamp
                .chars()
                .enumerate()
                .all(|(i, c)| i == 8 || c.is_ascii_digit())
        );
    }

    #[test]
    fn theme_and_language_overrides_apply_on_top_of_the_look() {
        use crate::look::{Look, LookTheme};
        let base = Look::for_theme(LookTheme::Dark, Language::Es);

        let follow = apply_settings_to_look(base.clone(), &AppSettings::default());
        assert_eq!(follow.theme, LookTheme::Dark);
        assert_eq!(follow.language, Language::Es);

        let light_en = AppSettings {
            language: LanguageSetting::English,
            theme: ThemeSettingPref::Light,
            ..AppSettings::default()
        };
        let applied = apply_settings_to_look(base.clone(), &light_en);
        assert_eq!(applied.theme, LookTheme::Light);
        assert_eq!(applied.language, Language::En);
        assert_eq!(applied.accent, base.accent);
        assert_eq!(applied.font, base.font);

        let spanish = AppSettings {
            language: LanguageSetting::Spanish,
            ..AppSettings::default()
        };
        let applied =
            apply_settings_to_look(Look::for_theme(LookTheme::Light, Language::En), &spanish);
        assert_eq!(applied.theme, LookTheme::Light);
        assert_eq!(applied.language, Language::Es);
    }

    #[test]
    fn backup_includes_colors_icons_and_custom_kanban_columns() {
        let mut ws = Workspace::new();
        let e = ws.create_entorno("Trabajo").unwrap();
        ws.set_entorno_appearance(e, taskflow_core::AccentColor::Blue, Some("★".into()))
            .unwrap();
        let p = ws.create_proyecto(e, "Obriva").unwrap();
        ws.set_proyecto_appearance(p, taskflow_core::AccentColor::Teal, Some("⚡".into()))
            .unwrap();
        ws.set_proyecto_board(p, TaskBoard::Kanban).unwrap();
        let review = ws.add_kanban_column(p, "Review", false).unwrap();
        let card = ws
            .create_kanban_tarea_in_column(p, "Audit", review)
            .unwrap();

        let raw = backup_json(&ws, "20261227-110000");
        let doc: serde_json::Value = serde_json::from_str(&raw).unwrap();
        assert_eq!(doc["entornos"][0]["color"], "blue");
        assert_eq!(doc["entornos"][0]["icon"], "★");
        assert_eq!(doc["proyectos"][0]["color"], "teal");
        assert_eq!(doc["proyectos"][0]["icon"], "⚡");
        assert_eq!(doc["kanban_columns"].as_array().unwrap().len(), 4);
        assert_eq!(doc["tareas"][0]["id"], card.get());
        assert_eq!(doc["tareas"][0]["column_id"], review.get());
    }

    #[test]
    fn backup_includes_subtareas_inside_each_task() {
        let mut ws = Workspace::new();
        let e = ws.create_entorno("Personal").unwrap();
        let p = ws.create_proyecto(e, "Home").unwrap();
        let t = ws.create_tarea(p, "Prepare trip").unwrap();
        let s1 = ws.create_subtarea(t, "Passport").unwrap();
        let s2 = ws.create_subtarea(t, "Tickets").unwrap();
        ws.toggle_subtarea(t, s1).unwrap();

        let raw = backup_json(&ws, "20261227-113000");
        let doc: serde_json::Value = serde_json::from_str(&raw).unwrap();
        let subs = doc["tareas"][0]["subtareas"].as_array().unwrap();
        assert_eq!(subs.len(), 2);
        assert_eq!(subs[0]["id"], s1.get());
        assert_eq!(subs[0]["title"], "Passport");
        assert_eq!(subs[0]["done"], true);
        assert_eq!(subs[1]["id"], s2.get());
        assert_eq!(subs[1]["done"], false);
    }

    fn rich_workspace() -> Workspace {
        use taskflow_core::{AccentColor, Priority, TareaDetails};
        let mut ws = Workspace::new();
        let e = ws.create_entorno("Personal").unwrap();
        ws.set_entorno_appearance(e, AccentColor::Blue, Some("★".into()))
            .unwrap();
        let work = ws.create_entorno("Trabajo").unwrap();
        let home = ws.create_proyecto(e, "Home").unwrap();
        let obriva = ws.create_proyecto(work, "Obriva").unwrap();
        ws.set_proyecto_appearance(obriva, AccentColor::Teal, Some("⚡".into()))
            .unwrap();
        ws.set_proyecto_board(obriva, TaskBoard::Kanban).unwrap();
        let review = ws.add_kanban_column(obriva, "Review", false).unwrap();
        ws.add_kanban_column(obriva, "Shipped", true).unwrap();
        let card = ws
            .create_kanban_tarea_in_column(obriva, "Audit", review)
            .unwrap();
        ws.update_tarea(
            card,
            TareaDetails {
                title: "Audit".into(),
                priority: Priority::High,
                due_date: Some("2026-12-31".into()),
                notes: "Check the release".into(),
                tags: vec!["release".into(), "qa".into()],
                recurrence: Recurrence::Weekly,
            },
        )
        .unwrap();
        let sub = ws.create_subtarea(card, "Checksums").unwrap();
        ws.create_subtarea(card, "VirusTotal").unwrap();
        ws.toggle_subtarea(card, sub).unwrap();
        let task = ws.create_tarea(home, "Buy milk").unwrap();
        ws.create_subtarea(task, "Whole milk").unwrap();
        ws.toggle_tarea_on(task, "2026-12-20").unwrap();
        ws.set_tarea_archived(task, true).unwrap();
        ws.set_kanban_column_limit(review, Some(3)).unwrap();
        let standup = ws
            .add_cita(taskflow_core::CitaDetails {
                entorno_id: work,
                proyecto_id: Some(obriva),
                title: "Standup".into(),
                date: "2026-12-28".into(),
                start_time: "09:00".into(),
                end_time: "09:15".into(),
                location: String::new(),
                notes: String::new(),
                color: AccentColor::Default,
                schedule: taskflow_core::CitaSchedule {
                    recurrence: Recurrence::every(2, taskflow_core::RecurrenceUnit::Weeks),
                    until: Some("2027-06-30".into()),
                    reminder: Some(15),
                },
            })
            .unwrap();
        ws.exclude_cita_occurrence(standup, "2027-01-11").unwrap();
        ws
    }

    #[test]
    fn backup_export_import_round_trip_preserves_everything() {
        let ws = rich_workspace();
        let raw = backup_json(&ws, "20261227-120000");
        let restored = parse_json_backup(&raw).expect("exported backup imports");
        assert_eq!(restored, ws);
        assert_eq!(restored.kanban_columns().len(), ws.kanban_columns().len());
        let card = restored
            .tareas()
            .iter()
            .find(|t| t.title() == "Audit")
            .unwrap();
        assert_eq!(card.subtareas().len(), 2);
        assert_eq!(card.tags(), ["release".to_owned(), "qa".to_owned()]);
        assert_eq!(card.recurrence(), Recurrence::Weekly);

        let review = |ws: &Workspace| ws.kanban_columns().iter().find_map(|col| col.limit());
        assert_eq!(review(&restored), Some(3));
        let milk = restored.tareas().iter().find(|t| t.is_archived()).unwrap();
        assert_eq!(milk.completed_on(), Some("2026-12-20"));
        let standup = &restored.citas()[0];
        assert_eq!(standup.excluded(), ["2027-01-11".to_owned()]);
        assert_eq!(standup.until(), Some("2027-06-30"));
        assert_eq!(standup.reminder(), Some(15));
    }

    #[test]
    fn older_backups_without_optional_fields_import_with_defaults() {
        let old = r#"{
            "app": "Obriva",
            "entornos": [{ "id": 1, "name": "Personal" }],
            "proyectos": [
                { "id": 1, "entorno_id": 1, "name": "Home" },
                { "id": 2, "entorno_id": 1, "name": "Board", "board": "kanban" }
            ],
            "tareas": [
                { "id": 1, "proyecto_id": 1, "title": "Old task", "done": true },
                { "id": 2, "proyecto_id": 2, "title": "Old card", "board": "kanban", "column": "doing" },
                { "id": 3, "proyecto_id": 2, "title": "Finished card", "board": "kanban", "done": true }
            ]
        }"#;
        let ws = parse_json_backup(old).expect("older backup imports");
        assert_eq!(ws.entornos().len(), 1);
        assert_eq!(
            ws.entornos()[0].color(),
            taskflow_core::AccentColor::Default
        );
        assert_eq!(ws.entornos()[0].icon(), None);
        assert_eq!(ws.proyectos().len(), 2);
        // Default three columns seeded for each project.
        assert_eq!(ws.kanban_columns().len(), 6);
        let card = ws
            .tareas()
            .iter()
            .find(|t| t.title() == "Old card")
            .unwrap();
        assert_eq!(card.column(), Some(taskflow_core::KanbanColumn::Doing));
        assert!(card.column_id().is_some());
        assert!(card.subtareas().is_empty());
        assert_eq!(card.priority(), Priority::None);
        let finished = ws
            .tareas()
            .iter()
            .find(|t| t.title() == "Finished card")
            .unwrap();
        let column = ws.kanban_column(finished.column_id().unwrap()).unwrap();
        assert!(column.is_done());
        let old_task = ws
            .tareas()
            .iter()
            .find(|t| t.title() == "Old task")
            .unwrap();
        assert!(old_task.done());
        assert_eq!(old_task.board(), TaskBoard::Checklist);
        assert_eq!(old_task.recurrence(), Recurrence::None);
    }

    #[test]
    fn corrupt_or_incomplete_backups_are_rejected() {
        assert!(matches!(
            parse_json_backup("{not json"),
            Err(BackupImportError::InvalidJson(_))
        ));
        assert_eq!(
            parse_json_backup("[1, 2]"),
            Err(BackupImportError::NotABackup)
        );
        assert_eq!(
            parse_json_backup(r#"{ "entornos": [], "proyectos": [] }"#),
            Err(BackupImportError::MissingArray("tareas"))
        );
        assert_eq!(
            parse_json_backup(r#"{ "settings": true }"#),
            Err(BackupImportError::MissingArray("entornos"))
        );
        assert!(matches!(
            parse_json_backup(
                r#"{ "entornos": [], "proyectos": [{ "id": 1, "entorno_id": 9, "name": "X" }], "tareas": [] }"#
            ),
            Err(BackupImportError::DanglingReference {
                kind: "project",
                ..
            })
        ));
        assert!(matches!(
            parse_json_backup(
                r#"{ "entornos": [{ "id": 1, "name": "A" }], "proyectos": [{ "id": 1, "entorno_id": 1, "name": "X" }], "tareas": [{ "id": 1, "proyecto_id": 7, "title": "T" }] }"#
            ),
            Err(BackupImportError::DanglingReference { kind: "task", .. })
        ));
        assert!(matches!(
            parse_json_backup(
                r#"{ "entornos": [{ "id": 1, "name": "A" }, { "id": 1, "name": "B" }], "proyectos": [], "tareas": [] }"#
            ),
            Err(BackupImportError::DuplicateId { kind: "space", .. })
        ));
        assert!(matches!(
            parse_json_backup(
                r#"{ "entornos": [{ "id": 1, "name": "A" }], "proyectos": [{ "id": 1, "entorno_id": 1, "name": "X" }], "tareas": [{ "id": 1, "proyecto_id": 1, "title": "T", "due_date": "31/12/2026" }] }"#
            ),
            Err(BackupImportError::InvalidField(_))
        ));
    }

    #[test]
    fn import_creates_safety_backup_and_bad_files_change_nothing() {
        let dir = temp_dir("import");
        let source = rich_workspace();
        let backup = write_backup(&dir, &source, "20261227-090000").unwrap();

        let mut current = Workspace::new();
        current.create_entorno("Current").unwrap();

        let imported = import_json_backup(&backup, &current, &dir).unwrap();
        assert_eq!(imported.workspace, source);
        assert!(imported.safety_backup.starts_with("obriva-pre-import-"));
        let safety_path = dir.join(BACKUPS_DIR).join(&imported.safety_backup);
        let safety = parse_json_backup(&fs::read_to_string(&safety_path).unwrap()).unwrap();
        assert_eq!(safety, current);

        let listed = list_json_backups(&dir);
        assert_eq!(listed.len(), 2);
        assert!(
            listed
                .iter()
                .any(|entry| entry.filename == imported.safety_backup)
        );
        assert!(listed.iter().all(|entry| entry.size > 0));

        // A corrupt file is rejected before any safety backup is written.
        let bad = dir.join("bad.json");
        fs::write(&bad, "{ broken").unwrap();
        assert!(matches!(
            import_json_backup(&bad, &current, &dir),
            Err(BackupImportError::InvalidJson(_))
        ));
        assert!(matches!(
            import_json_backup(&dir.join("missing.json"), &current, &dir),
            Err(BackupImportError::ReadFailed(_))
        ));
        assert_eq!(list_json_backups(&dir).len(), 2);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn listing_backups_is_empty_without_a_backups_folder() {
        let dir = temp_dir("list-empty");
        assert!(list_json_backups(&dir).is_empty());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn backup_round_trips_citas_and_keeps_legacy_compatibility() {
        let mut ws = Workspace::new();
        let e = ws.create_entorno("Trabajo").unwrap();
        let p = ws.create_proyecto(e, "Web").unwrap();
        ws.add_cita(taskflow_core::CitaDetails {
            entorno_id: e,
            proyecto_id: Some(p),
            title: "Kickoff".to_owned(),
            date: "2026-12-27".to_owned(),
            start_time: "09:00".to_owned(),
            end_time: "10:00".to_owned(),
            location: "Meet".to_owned(),
            notes: "Agenda".to_owned(),
            color: taskflow_core::AccentColor::Teal,
            schedule: taskflow_core::CitaSchedule::default(),
        })
        .unwrap();

        let json = backup_json(&ws, "2026-12-27T10:00:00");
        let restored = parse_json_backup(&json).unwrap();
        assert_eq!(restored.citas().len(), 1);
        assert_eq!(restored.citas()[0].title(), "Kickoff");
        assert_eq!(restored.citas()[0].start_time().format(), "09:00");
        assert_eq!(restored.citas()[0].end_time().format(), "10:00");
        assert_eq!(restored.citas()[0].location(), "Meet");
        assert_eq!(
            restored.citas()[0].color(),
            taskflow_core::AccentColor::Teal
        );

        let mut doc: serde_json::Value = serde_json::from_str(&json).unwrap();
        doc.as_object_mut().unwrap().remove("citas");
        let legacy = parse_json_backup(&doc.to_string()).unwrap();
        assert!(legacy.citas().is_empty());
    }
}
