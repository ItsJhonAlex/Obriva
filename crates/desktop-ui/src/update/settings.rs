use crate::app::TaskflowApp;
use crate::message::Message;
use crate::settings::{
    data_dir, import_json_backup, list_json_backups, local_timestamp,
    save_settings, settings_path, write_backup,
};
use crate::view::settings::SettingsNotice;
use iced::Task;

impl TaskflowApp {
    pub(crate) fn handle_settings_message(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::OpenSettings => {
                self.close_overlays();
                self.settings_open = true;
                self.settings_notice = None;
                self.backup_restore_confirm = None;
                self.refresh_backups();
            }
            Message::SetLanguageSetting(language) => {
                self.settings.language = language;
                self.persist_settings();
                return self.reapply_look();
            }
            Message::SetThemeSetting(theme) => {
                self.settings.theme = theme;
                self.persist_settings();
                return self.reapply_look();
            }
            Message::SetStartupView(view) => {
                self.settings.startup_view = view;
                self.persist_settings();
            }
            Message::SetDefaultBoard(board) => {
                self.settings.default_board = board;
                self.persist_settings();
            }
            Message::SetDefaultPriority(priority) => {
                self.settings.default_priority = priority;
                self.persist_settings();
            }
            Message::SetAgendaShowCompletedDefault(show) => {
                self.settings.agenda_show_completed = show;
                self.persist_settings();
            }
            Message::OpenDataFolder => {
                let dir = data_dir(&taskflow_store::default_db_path());
                if crate::settings::open_folder(&dir).is_err() {
                    self.settings_notice = Some(SettingsNotice::OpenFolderFailed);
                }
            }
            Message::CreateJsonBackup => {
                let dir = data_dir(&taskflow_store::default_db_path());
                self.settings_notice = Some(
                    match write_backup(&dir, &self.workspace, &local_timestamp()) {
                        Ok(path) => SettingsNotice::BackupSaved(
                            path.file_name()
                                .map(|name| name.to_string_lossy().into_owned())
                                .unwrap_or_default(),
                        ),
                        Err(_) => SettingsNotice::BackupFailed,
                    },
                );
                self.refresh_backups();
            }
            Message::DismissSettingsNotice => {
                self.settings_notice = None;
            }
            Message::RefreshBackups => {
                self.backup_restore_confirm = None;
                self.refresh_backups();
            }
            Message::RequestRestoreBackup(path) => {
                self.backup_restore_confirm = Some(path);
            }
            Message::CancelRestoreBackup => {
                self.backup_restore_confirm = None;
            }
            Message::ConfirmRestoreBackup => {
                if let Some(path) = self.backup_restore_confirm.take() {
                    self.restore_backup_from(&path);
                }
            }
            Message::ImportPathChanged(path) => {
                self.import_path_draft = path;
            }
            Message::ImportBackupFromPath => {
                let raw = self.import_path_draft.trim().trim_matches('"').trim();
                if raw.is_empty() {
                    self.settings_notice = Some(SettingsNotice::ImportPathEmpty);
                } else {
                    let path = std::path::PathBuf::from(raw);
                    if self.restore_backup_from(&path) {
                        self.import_path_draft.clear();
                    }
                }
            }
            _ => {}
        }
        Task::none()
    }

    pub(crate) fn persist_settings(&mut self) {
        let path = settings_path(&taskflow_store::default_db_path());
        if save_settings(&path, &self.settings).is_err() {
            self.settings_notice = Some(SettingsNotice::SettingsSaveFailed);
        }
    }

    /// Recomputes the active look from the base look plus settings overrides.
    pub(crate) fn reapply_look(&mut self) -> Task<Message> {
        let look = crate::settings::apply_settings_to_look(self.base_look.clone(), &self.settings);
        self.apply_look(look)
    }
}

impl TaskflowApp {
    pub(crate) fn refresh_backups(&mut self) {
        let dir = data_dir(&taskflow_store::default_db_path());
        self.backups = list_json_backups(&dir);
    }

    /// Validates and imports a JSON backup. Returns true on success.
    ///
    /// The previous workspace is recorded in the undo history by `update`,
    /// so an import can be reverted with Ctrl+Z.
    pub(crate) fn restore_backup_from(&mut self, path: &std::path::Path) -> bool {
        let dir = data_dir(&taskflow_store::default_db_path());
        match import_json_backup(path, &self.workspace, &dir) {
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
                self.refresh_backups();
                true
            }
            Err(error) => {
                self.settings_notice = Some(SettingsNotice::ImportFailed(error));
                self.refresh_backups();
                false
            }
        }
    }
}
