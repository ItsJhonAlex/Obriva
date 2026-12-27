use crate::app::TaskflowApp;
use crate::message::Message;
use crate::settings::{data_dir, local_timestamp, save_settings, settings_path, write_backup};
use crate::view::settings::SettingsNotice;
use iced::Task;

impl TaskflowApp {
    pub(crate) fn handle_settings_message(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::OpenSettings => {
                self.close_overlays();
                self.settings_open = true;
                self.settings_notice = None;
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
            }
            Message::DismissSettingsNotice => {
                self.settings_notice = None;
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
