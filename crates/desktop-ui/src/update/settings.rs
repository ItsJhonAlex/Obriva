use crate::app::TaskflowApp;
use crate::message::Message;
use crate::settings::{
    SettingsWrite, data_dir, import_json_backup, list_json_backups, local_timestamp, settings_path,
    write_backup, write_daily_backup,
};
use crate::view::settings::SettingsNotice;
use iced::Task;
use iced::widget::operation::{self, AbsoluteOffset};

impl TaskflowApp {
    pub(crate) fn handle_settings_message(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::OpenSettings => {
                self.close_overlays();
                self.settings_open = true;
                self.settings_notice = None;
                self.backup_restore_confirm = None;
                self.changelog.link_failed = false;
                self.refresh_backups()
            }
            Message::SelectSettingsCategory(category) => {
                if self.settings_category == category {
                    return Task::none();
                }
                self.settings_category = category;
                self.backup_restore_confirm = None;
                self.changelog.link_failed = false;
                operation::scroll_to(
                    crate::app::SETTINGS_PAGE_ID,
                    AbsoluteOffset { x: 0.0, y: 0.0 },
                )
            }
            Message::SetShowChangelog(show) => {
                self.settings.show_changelog = show;
                self.persist_settings()
            }
            Message::SetLanguageSetting(language) => {
                self.settings.language = language;
                Task::batch([self.persist_settings(), self.reapply_look()])
            }
            Message::SetThemeSetting(theme) => {
                self.settings.theme = theme;
                Task::batch([self.persist_settings(), self.reapply_look()])
            }
            Message::SetStartupView(view) => {
                self.settings.startup_view = view;
                self.persist_settings()
            }
            Message::SetDefaultBoard(board) => {
                self.settings.default_board = board;
                self.persist_settings()
            }
            Message::SetDefaultPriority(priority) => {
                self.settings.default_priority = priority;
                self.persist_settings()
            }
            Message::SetAgendaShowCompletedDefault(show) => {
                self.settings.agenda_show_completed = show;
                self.persist_settings()
            }
            Message::SetTaskReminderHour(hour) => {
                self.settings.task_reminder_hour = hour;
                self.persist_settings()
            }
            Message::SetMcpAccess(allowed) => {
                // The server reads the file, which cannot be written now.
                if self.load_failed() {
                    self.settings_notice = Some(SettingsNotice::SettingsSaveFailed);
                    return Task::none();
                }
                self.settings.mcp_access = allowed;
                if matches!(
                    self.settings_notice,
                    Some(SettingsNotice::McpConfigCopied | SettingsNotice::McpStillAllowed)
                ) {
                    self.settings_notice = None;
                }
                // Saved even if unchanged: this is how a failed write is retried.
                self.persist_settings()
            }
            Message::CopyMcpConfig => {
                let config = std::env::current_exe()
                    .ok()
                    .and_then(|path| mcp_server::client_config(&path));
                match config {
                    Some(config) => {
                        self.settings_notice = Some(SettingsNotice::McpConfigCopied);
                        iced::clipboard::write(config)
                    }
                    None => {
                        self.settings_notice = Some(SettingsNotice::McpConfigFailed);
                        Task::none()
                    }
                }
            }
            Message::OpenDataFolder => {
                let Some(dir) = self.settings_data_dir() else {
                    return Task::none();
                };
                Task::perform(
                    async move { crate::settings::open_folder(&dir).is_ok() },
                    Message::DataFolderOpened,
                )
            }
            Message::DataFolderOpened(ok) => {
                if !ok {
                    self.settings_notice = Some(SettingsNotice::OpenFolderFailed);
                }
                Task::none()
            }
            Message::CreateJsonBackup => {
                let Some(dir) = self.settings_data_dir() else {
                    return Task::none();
                };
                let workspace = self.workspace.clone();
                let timestamp = local_timestamp();
                Task::perform(
                    async move {
                        write_backup(&dir, &workspace, &timestamp)
                            .ok()
                            .and_then(|path| {
                                path.file_name()
                                    .map(|name| name.to_string_lossy().into_owned())
                            })
                            .ok_or(())
                    },
                    Message::BackupCreated,
                )
            }
            Message::BackupCreated(result) => {
                self.settings_notice = Some(match result {
                    Ok(filename) => {
                        self.daily_backup_error = None;
                        SettingsNotice::BackupSaved(filename)
                    }
                    Err(()) => SettingsNotice::BackupFailed,
                });
                self.refresh_backups()
            }
            Message::DailyBackupFinished(ok) => {
                self.daily_backup_error =
                    (!ok).then(|| crate::theme::strings().daily_backup_failed().to_owned());
                if self.settings_open {
                    self.refresh_backups()
                } else {
                    Task::none()
                }
            }
            Message::DismissSettingsNotice => {
                self.settings_notice = None;
                Task::none()
            }
            Message::RefreshBackups => {
                self.backup_restore_confirm = None;
                self.refresh_backups()
            }
            Message::BackupsListed(backups) => {
                self.backups = backups;
                Task::none()
            }
            Message::RequestRestoreBackup(path) => {
                self.backup_restore_confirm = Some(path);
                Task::none()
            }
            Message::CancelRestoreBackup => {
                self.backup_restore_confirm = None;
                Task::none()
            }
            Message::ConfirmRestoreBackup => {
                if let Some(path) = self.backup_restore_confirm.take() {
                    self.start_backup_import(path)
                } else {
                    Task::none()
                }
            }
            Message::ImportPathChanged(path) => {
                self.import_path_draft = path;
                Task::none()
            }
            Message::ImportBackupFromPath => {
                let raw = self.import_path_draft.trim().trim_matches('"').trim();
                if raw.is_empty() {
                    self.settings_notice = Some(SettingsNotice::ImportPathEmpty);
                    Task::none()
                } else {
                    self.start_backup_import(std::path::PathBuf::from(raw))
                }
            }
            Message::BackupImported { path, result } => self.finish_backup_import(path, result),
            Message::SettingsSaved(result) => {
                if let SettingsWrite::Failed {
                    mcp_access: on_disk,
                } = result
                {
                    // Access stays off here whichever side disagrees.
                    let still_allowed = on_disk && !self.settings.mcp_access;
                    self.settings.mcp_access &= on_disk;
                    self.settings_notice = Some(if still_allowed {
                        SettingsNotice::McpStillAllowed
                    } else {
                        SettingsNotice::SettingsSaveFailed
                    });
                }
                Task::none()
            }
            _ => Task::none(),
        }
    }

    fn settings_data_dir(&self) -> Option<std::path::PathBuf> {
        self.db_path.as_ref().map(|path| data_dir(path))
    }

    pub(crate) fn persist_settings(&mut self) -> Task<Message> {
        if !self.persist_enabled {
            return Task::none();
        }
        let Some(db_path) = self.db_path.clone() else {
            return Task::none();
        };
        let save = self
            .settings_writer
            .save(settings_path(&db_path), self.settings);
        Task::perform(async move { save() }, Message::SettingsSaved)
    }

    /// Recomputes the active look from the base look plus settings overrides.
    pub(crate) fn reapply_look(&mut self) -> Task<Message> {
        let look = crate::settings::apply_settings_to_look(self.base_look.clone(), &self.settings);
        self.apply_look(look)
    }
}

impl TaskflowApp {
    pub(crate) fn refresh_backups(&mut self) -> Task<Message> {
        let Some(dir) = self.settings_data_dir() else {
            return Task::none();
        };
        Task::perform(
            async move { list_json_backups(&dir) },
            Message::BackupsListed,
        )
    }

    /// Saves the automatic backup of `today` in the background.
    ///
    /// An empty workspace is skipped, and so is one whose data failed to load:
    /// either would push good backups out of the rotation.
    pub(crate) fn start_daily_backup(&self) -> Task<Message> {
        if !self.persist_enabled || self.workspace.entornos().is_empty() {
            return Task::none();
        }
        let Some(dir) = self.settings_data_dir() else {
            return Task::none();
        };
        let workspace = self.workspace.clone();
        let today = self.today.clone();
        Task::perform(
            async move { write_daily_backup(&dir, &workspace, &today).is_ok() },
            Message::DailyBackupFinished,
        )
    }

    fn start_backup_import(&mut self, path: std::path::PathBuf) -> Task<Message> {
        let Some(dir) = self.settings_data_dir() else {
            return Task::none();
        };
        let workspace = self.workspace.clone();
        Task::perform(
            async move {
                let result = import_json_backup(&path, &workspace, &dir);
                Message::BackupImported { path, result }
            },
            |message| message,
        )
    }

    /// Validates and imports a JSON backup. Returns true on success.
    ///
    /// The previous workspace is recorded in the undo history by `update`,
    /// so an import can be reverted with Ctrl+Z.
    fn finish_backup_import(
        &mut self,
        path: std::path::PathBuf,
        result: Result<crate::settings::ImportedBackup, crate::settings::BackupImportError>,
    ) -> Task<Message> {
        match result {
            Ok(imported) => {
                self.workspace = imported.workspace;
                self.reconcile_after_workspace_restore();
                self.settings_notice = Some(SettingsNotice::ImportRestored {
                    file: path
                        .file_name()
                        .map(|name| name.to_string_lossy().into_owned())
                        .unwrap_or_else(|| path.display().to_string()),
                    safety_backup: imported.safety_backup,
                });
                let drafted = self.import_path_draft.trim().trim_matches('"').trim();
                if !drafted.is_empty() && std::path::Path::new(drafted) == path.as_path() {
                    self.import_path_draft.clear();
                }
                self.refresh_backups()
            }
            Err(error) => {
                self.settings_notice = Some(SettingsNotice::ImportFailed(error));
                self.refresh_backups()
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_category_can_be_shown() {
        use taskflow_ui::settings::Category;

        let mut app = TaskflowApp::without_storage(None);
        let _ = app.update(Message::OpenSettings);
        assert_eq!(app.settings_category, Category::General);
        app.backups = ["obriva-auto-20261227.json", "mine.json"]
            .map(|name| crate::settings::BackupEntry {
                filename: name.to_owned(),
                path: name.into(),
                size: 2048,
            })
            .to_vec();
        app.settings.mcp_access = true;
        for category in Category::ALL {
            app.backup_restore_confirm = Some("mine.json".into());
            let _ = app.update(Message::SelectSettingsCategory(category));
            assert_eq!(app.settings_category, category);
            let _ = app.view();
            app.backup_restore_confirm = Some("mine.json".into());
            let _ = app.view();
        }
        let _ = app.update(Message::SelectSettingsCategory(Category::Data));
        assert_eq!(app.backup_restore_confirm, None);
    }

    #[test]
    fn the_switch_opens_and_closes_the_channel() {
        let mut app = TaskflowApp::without_storage(None);
        assert_eq!(app.remote_subscription().units(), 0);
        let _ = app.update(Message::SetMcpAccess(true));
        assert!(app.settings.mcp_access);
        assert_eq!(app.remote_subscription().units(), 1);
        let _ = app.update(Message::SetMcpAccess(false));
        assert!(!app.settings.mcp_access);
        assert_eq!(app.remote_subscription().units(), 0);
    }

    #[test]
    fn the_switch_saves_in_the_background() {
        let mut app = TaskflowApp::without_storage(None);
        app.persist_enabled = true;
        app.db_path = Some(std::env::temp_dir().join("obriva-never-written.db"));
        assert_eq!(app.update(Message::SetMcpAccess(true)).units(), 1);
    }

    #[test]
    fn the_switch_does_not_move_after_a_failed_load() {
        let mut app = TaskflowApp::without_storage(Some("load failed"));
        let _ = app.update(Message::SetMcpAccess(true));
        assert!(!app.settings.mcp_access);
        assert_eq!(
            app.settings_notice,
            Some(SettingsNotice::SettingsSaveFailed)
        );
    }

    #[test]
    fn access_that_was_not_saved_stays_off() {
        let mut app = TaskflowApp::without_storage(None);
        let _ = app.update(Message::SetMcpAccess(true));
        let _ = app.update(Message::SettingsSaved(SettingsWrite::Failed {
            mcp_access: false,
        }));
        assert!(!app.settings.mcp_access);
        assert_eq!(
            app.settings_notice,
            Some(SettingsNotice::SettingsSaveFailed)
        );

        let _ = app.update(Message::SettingsSaved(SettingsWrite::Failed {
            mcp_access: true,
        }));
        assert!(!app.settings.mcp_access);
        assert_eq!(app.settings_notice, Some(SettingsNotice::McpStillAllowed));
    }

    #[test]
    fn copying_the_config_says_so() {
        let mut app = TaskflowApp::without_storage(None);
        assert_eq!(app.update(Message::CopyMcpConfig).units(), 1);
        assert_eq!(app.settings_notice, Some(SettingsNotice::McpConfigCopied));
    }
}
