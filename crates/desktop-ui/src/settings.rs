//! User settings for Obriva, stored as \`settings.json\` next to \`obriva.db\`.

use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use taskflow_core::{Priority, TaskBoard, Workspace};

use crate::i18n::Language;

pub const SETTINGS_FILE: &str = "settings.json";
pub const BACKUPS_DIR: &str = "backups";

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
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            language: LanguageSetting::FollowLook,
            theme: ThemeSettingPref::FollowLook,
            startup_view: StartupView::LastProject,
            default_board: TaskBoard::Checklist,
            default_priority: Priority::None,
            agenda_show_completed: false,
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
}

/// Counts spaces, projects and tasks on each project's current board.
pub fn workspace_stats(workspace: &Workspace) -> WorkspaceStats {
    let mut stats = WorkspaceStats {
        espacios: workspace.entornos().len(),
        proyectos: workspace.proyectos().len(),
        ..WorkspaceStats::default()
    };
    for proyecto in workspace.proyectos() {
        for tarea in workspace.tareas_of_board(proyecto.id(), proyecto.board()) {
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
            })
        })
        .collect();
    let tareas: Vec<serde_json::Value> = workspace
        .tareas()
        .iter()
        .map(|tarea| {
            serde_json::json!({
                "id": tarea.id().get(),
                "proyecto_id": tarea.proyecto_id().get(),
                "title": tarea.title(),
                "board": tarea.board().as_key(),
                "done": tarea.done(),
                "column": tarea.column().map(|column| column.as_key()),
                "column_id": tarea.column_id().map(|id| id.get()),
                "priority": tarea.priority().as_key(),
                "due_date": tarea.due_date(),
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

    let document = serde_json::json!({
        "app": "Obriva",
        "version": env!("CARGO_PKG_VERSION"),
        "exported_at": exported_at,
        "entornos": entornos,
        "proyectos": proyectos,
        "kanban_columns": kanban_columns,
        "tareas": tareas,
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
    use crate::look::{Look, LookTheme};

    look.language = settings.language.resolve(look.language);

    let target = match settings.theme {
        ThemeSettingPref::FollowLook => return look,
        ThemeSettingPref::Light => LookTheme::Light,
        ThemeSettingPref::Dark => LookTheme::Dark,
    };
    if look.theme == target {
        return look;
    }

    // Switching theme: use the default palette for the target theme but keep
    // typography, material and accent choices from the look file.
    let mut switched = Look::for_theme(target, look.language);
    switched.version = look.version;
    switched.theme_setting = look.theme_setting;
    switched.font = look.font.clone();
    switched.text_percent = look.text_percent;
    switched.material = look.material;
    switched.glass = look.glass;
    switched.accent = look.accent;
    switched.colors.accent = look.accent;
    switched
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
        };
        assert_eq!(AppSettings::from_json(&settings.to_json()), settings);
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
}
