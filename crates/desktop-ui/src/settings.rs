//! User settings for Obriva, stored as \`settings.json\` next to \`obriva.db\`.

use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use taskflow_core::{Priority, TaskBoard, Workspace};
pub use taskflow_store::{
    BackupEntry, BackupImportError, BackupKind, DAILY_BACKUPS_KEPT, ImportedBackup, backup_origin,
    import_json_backup, list_json_backups, local_timestamp, write_backup, write_daily_backup,
};
use taskflow_ui::changelog::Version;

use crate::i18n::Language;

pub const SETTINGS_FILE: &str = "settings.json";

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
    /// Whether an assistant can read and change the workspace through MCP.
    pub mcp_access: bool,
    /// Newest version whose release notes the user has seen.
    pub last_seen_version: Option<Version>,
    /// Whether the release notes open by themselves after an update.
    pub show_changelog: bool,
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
            mcp_access: false,
            last_seen_version: None,
            show_changelog: true,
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
    /// Only written here: `mcp_server::is_allowed_by` reads it.
    #[serde(default, skip_deserializing)]
    mcp_access: bool,
    /// Any value, so that a wrong one does not discard the other settings.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    last_seen_version: Option<serde_json::Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    show_changelog: Option<serde_json::Value>,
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
            mcp_access: self.mcp_access,
            last_seen_version: self
                .last_seen_version
                .map(|version| version.to_string().into()),
            show_changelog: Some(self.show_changelog.into()),
        };
        let mut json = serde_json::to_string_pretty(&file).unwrap_or_else(|_| "{}".to_owned());
        json.push('\n');
        json
    }

    /// Parses settings JSON. Invalid JSON yields defaults; unknown or missing
    /// fields fall back to their default individually.
    pub fn from_json(raw: &str) -> Self {
        let defaults = Self {
            mcp_access: mcp_server::is_allowed_by(raw),
            ..Self::default()
        };
        let Ok(file) = serde_json::from_str::<SettingsFile>(raw) else {
            return defaults;
        };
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
            mcp_access: defaults.mcp_access,
            last_seen_version: file
                .last_seen_version
                .as_ref()
                .and_then(serde_json::Value::as_str)
                .and_then(Version::parse),
            show_changelog: file
                .show_changelog
                .as_ref()
                .and_then(serde_json::Value::as_bool)
                .unwrap_or(defaults.show_changelog),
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

/// Whether saving on its own would not replace a file that could not be read,
/// which the user may have written by hand.
pub fn settings_can_be_updated(path: &Path) -> bool {
    match fs::read_to_string(path) {
        Ok(raw) => serde_json::from_str::<SettingsFile>(raw.trim_start_matches('\u{feff}')).is_ok(),
        Err(error) => error.kind() == std::io::ErrorKind::NotFound,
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

/// Saves settings in the background, one write at a time. A write that a newer
/// one overtook is skipped: it could turn the access of assistants back on.
#[derive(Debug, Clone, Default)]
pub struct SettingsWriter {
    latest: std::sync::Arc<std::sync::atomic::AtomicU64>,
    writing: std::sync::Arc<std::sync::Mutex<()>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingsWrite {
    /// Written, or left to a newer write.
    Done,
    /// `mcp_access` is what the file still says.
    Failed { mcp_access: bool },
}

impl SettingsWriter {
    /// Call it when the settings change and run the result anywhere.
    pub fn save(
        &self,
        path: PathBuf,
        settings: AppSettings,
    ) -> impl FnOnce() -> SettingsWrite + Send + 'static {
        use std::sync::atomic::Ordering::SeqCst;

        let writer = self.clone();
        let turn = writer.latest.fetch_add(1, SeqCst) + 1;
        move || {
            let _writing = writer
                .writing
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            if writer.latest.load(SeqCst) != turn || save_settings(&path, &settings).is_ok() {
                SettingsWrite::Done
            } else {
                SettingsWrite::Failed {
                    mcp_access: load_settings(&path).mcp_access,
                }
            }
        }
    }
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
            mcp_access: true,
            last_seen_version: Some(Version::new(0, 2, 0)),
            show_changelog: false,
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

    /// Otherwise Settings could show the access off while the server lets
    /// assistants in.
    #[test]
    fn the_app_and_the_mcp_server_agree_on_the_access() {
        assert!(!AppSettings::default().mcp_access);
        for raw in [
            "",
            "{}",
            "{not json",
            r#"{ "mcp_access": true }"#,
            r#"{ "mcp_access": false }"#,
            r#"{ "mcp_access": "yes", "language": "es" }"#,
            r#"{ "mcp_access": true, "language": 5 }"#,
        ] {
            let settings = AppSettings::from_json(raw);
            assert_eq!(settings.mcp_access, mcp_server::is_allowed_by(raw), "{raw}");
            assert_eq!(
                mcp_server::is_allowed_by(&settings.to_json()),
                settings.mcp_access
            );
        }
    }

    #[test]
    fn missing_or_corrupt_settings_file_loads_defaults() {
        let dir = temp_dir("load");
        let path = dir.join(SETTINGS_FILE);
        assert_eq!(load_settings(&path), AppSettings::default());
        assert!(settings_can_be_updated(&path));
        fs::write(&path, "garbage").unwrap();
        assert_eq!(load_settings(&path), AppSettings::default());
        assert!(!settings_can_be_updated(&path));
        fs::write(&path, "\u{feff}{}").unwrap();
        assert!(settings_can_be_updated(&path));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_wrong_seen_version_keeps_the_other_settings() {
        for value in [r#""soon""#, "2", "null"] {
            let raw = format!(r#"{{ "language": "es", "last_seen_version": {value} }}"#);
            let settings = AppSettings::from_json(&raw);
            assert_eq!(settings.language, LanguageSetting::Spanish);
            assert_eq!(settings.last_seen_version, None);
        }
        for value in [r#""no""#, "0", "null"] {
            let raw = format!(r#"{{ "language": "es", "show_changelog": {value} }}"#);
            let settings = AppSettings::from_json(&raw);
            assert_eq!(settings.language, LanguageSetting::Spanish);
            assert!(settings.show_changelog);
        }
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
    fn an_older_write_does_not_replace_a_newer_one() {
        let dir = temp_dir("order");
        let path = dir.join(SETTINGS_FILE);
        let writer = SettingsWriter::default();
        let on = AppSettings {
            mcp_access: true,
            ..AppSettings::default()
        };
        let older = writer.save(path.clone(), on);
        let newer = writer.save(path.clone(), AppSettings::default());
        assert_eq!(newer(), SettingsWrite::Done);
        assert_eq!(older(), SettingsWrite::Done);
        assert!(!load_settings(&path).mcp_access);

        assert_eq!(writer.save(path.clone(), on)(), SettingsWrite::Done);
        assert!(load_settings(&path).mcp_access);
        // A folder in the way of the temporary file makes the write fail.
        fs::create_dir(path.with_extension("json.tmp")).unwrap();
        assert_eq!(
            writer.save(path.clone(), AppSettings::default())(),
            SettingsWrite::Failed { mcp_access: true }
        );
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
}
