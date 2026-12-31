//! Release notes shown after an update or from Settings.

use iced::Task;
use iced::widget::operation::{self, AbsoluteOffset};
use taskflow_ui::changelog::{self, Shown, Startup, Version};
use taskflow_ui::navigation::Direction;

use crate::app::{CHANGELOG_LIST_ID, TaskflowApp};
use crate::message::Message;
use crate::theme::strings;
use crate::view::changelog::ChangelogPanel;

/// Pixels moved by each press of an arrow key.
const SCROLL_STEP: f32 = 60.0;

#[derive(Default)]
pub(crate) struct ChangelogState {
    pub(crate) shown: Option<Shown>,
    /// The browser could not be opened.
    pub(crate) link_failed: bool,
    /// Version to remember once the notes of this update are closed.
    unseen: Option<Version>,
    /// Version to remember as soon as the window is ready.
    to_remember: Option<Version>,
}

impl ChangelogState {
    pub(crate) fn panel(&self) -> Option<ChangelogPanel> {
        Some(ChangelogPanel {
            shown: self.shown?,
            link_failed: self.link_failed,
            // Notes opened on purpose are already under the user's control.
            can_silence: self.unseen.is_some(),
        })
    }
}

fn current_version() -> Option<Version> {
    Version::parse(env!("CARGO_PKG_VERSION"))
}

impl TaskflowApp {
    /// Decides whether this start follows an update. Call it after loading
    /// the settings.
    pub(crate) fn check_for_update(&mut self, used_before: bool) {
        // The notes would cover the error.
        if self.load_failed() {
            return;
        }
        let Some(current) = current_version() else {
            return;
        };
        let mut startup = changelog::on_startup(
            self.settings.last_seen_version,
            used_before,
            current,
            strings().changelog(),
        );
        if !self.settings.show_changelog {
            startup = startup.silenced();
        }
        match startup {
            Startup::Nothing => {}
            Startup::Remember => self.changelog.to_remember = Some(current),
            Startup::Show(shown) => {
                self.changelog.shown = Some(shown);
                self.changelog.unseen = Some(current);
            }
        }
    }

    pub(crate) fn remember_version_if_due(&mut self) -> Task<Message> {
        match self.changelog.to_remember.take() {
            Some(version) => self.remember_version(version),
            None => Task::none(),
        }
    }

    fn remember_version(&mut self, version: Version) -> Task<Message> {
        self.settings.last_seen_version = Some(version);
        self.persist_settings()
    }

    pub(crate) fn handle_changelog_message(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::OpenChangelog => {
                self.changelog.link_failed = false;
                let shown = current_version().map(|up_to| Shown { after: None, up_to });
                self.changelog.shown = shown.filter(|shown| !shown.is_empty(strings().changelog()));
                Task::none()
            }
            Message::CloseChangelog => {
                self.changelog.shown = None;
                self.changelog.link_failed = false;
                match self.changelog.unseen.take() {
                    Some(version) => self.remember_version(version),
                    None => Task::none(),
                }
            }
            Message::SilenceChangelog => {
                self.settings.show_changelog = false;
                self.changelog.shown = None;
                self.changelog.link_failed = false;
                if let Some(version) = self.changelog.unseen.take() {
                    self.settings.last_seen_version = Some(version);
                }
                self.persist_settings()
            }
            // The notes stay open for when the user comes back.
            Message::OpenProjectLink(link) => Task::perform(
                async move { crate::links::open(link) },
                Message::ProjectLinkOpened,
            ),
            Message::ProjectLinkOpened(ok) => {
                let shown = self.changelog.shown.is_some() || self.settings_open;
                self.changelog.link_failed = !ok && shown;
                Task::none()
            }
            _ => Task::none(),
        }
    }

    /// Takes the keyboard while the notes are open, so that nothing changes
    /// behind them. `None` leaves the message to its usual handler.
    pub(crate) fn changelog_key(&mut self, message: &Message) -> Option<Task<Message>> {
        self.changelog.shown?;
        let scroll = |y| operation::scroll_by(CHANGELOG_LIST_ID, AbsoluteOffset { x: 0.0, y });
        Some(match message {
            Message::CloseOverlays | Message::ActivateItem => {
                self.handle_changelog_message(Message::CloseChangelog)
            }
            Message::Navigate(Direction::Up) => scroll(-SCROLL_STEP),
            Message::Navigate(Direction::Down) => scroll(SCROLL_STEP),
            Message::Navigate(_)
            | Message::ToggleItem
            | Message::OpenPalette
            | Message::OpenCapture
            | Message::ToggleSidebar
            | Message::SetSidebarPosition(_)
            | Message::FocusSearch
            | Message::OpenAgenda
            | Message::OpenCalendar
            | Message::OpenSettings
            | Message::UndoShortcut
            | Message::RedoShortcut => Task::none(),
            _ => return None,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::Dialog;
    use crate::i18n::{Language, Strings};

    fn updated_app() -> TaskflowApp {
        let mut app = TaskflowApp::without_storage(None);
        app.check_for_update(true);
        app
    }

    #[test]
    fn both_languages_describe_the_same_releases() {
        let shape = |language| {
            Strings::new(language)
                .changelog()
                .iter()
                .map(|release| {
                    let notes: Vec<usize> = release.groups.iter().map(|g| g.notes.len()).collect();
                    (release.version, notes)
                })
                .collect::<Vec<_>>()
        };
        let english = shape(Language::En);
        assert_eq!(english, shape(Language::Es));
        assert!(
            english
                .iter()
                .any(|(version, _)| Some(*version) == current_version()),
            "CHANGELOG.md has no notes for {}",
            env!("CARGO_PKG_VERSION")
        );
    }

    #[test]
    fn an_update_shows_the_notes_once() {
        for close in [
            Message::CloseChangelog,
            Message::CloseOverlays,
            Message::ActivateItem,
        ] {
            let mut app = updated_app();
            assert_eq!(app.open_dialog(), Some(Dialog::Changelog));
            let _ = app.view();
            assert_eq!(app.settings.last_seen_version, None);

            let _ = app.update(close);
            assert_eq!(app.open_dialog(), None);
            assert_eq!(app.settings.last_seen_version, current_version());

            app.check_for_update(true);
            assert_eq!(app.open_dialog(), None);
        }
    }

    #[test]
    fn closing_saves_the_version_in_the_background() {
        let mut app = updated_app();
        app.persist_enabled = true;
        app.db_path = Some(std::env::temp_dir().join("obriva-never-written.db"));
        assert_eq!(app.update(Message::CloseChangelog).units(), 1);
    }

    #[test]
    fn silenced_notes_wait_until_turned_back_on() {
        let mut app = updated_app();
        assert!(app.changelog.panel().unwrap().can_silence);
        let _ = app.update(Message::SilenceChangelog);
        assert_eq!(app.open_dialog(), None);
        assert!(!app.settings.show_changelog);
        assert_eq!(app.settings.last_seen_version, current_version());

        app.settings.last_seen_version = Some(Version::new(0, 0, 1));
        app.check_for_update(true);
        assert_eq!(app.open_dialog(), None);
        let _ = app.remember_version_if_due();
        assert_eq!(app.settings.last_seen_version, current_version());

        let _ = app.update(Message::OpenChangelog);
        assert!(!app.changelog.panel().unwrap().can_silence);
        let _ = app.view();
        let _ = app.update(Message::CloseChangelog);
        assert!(!app.settings.show_changelog);

        let _ = app.update(Message::SetShowChangelog(true));
        app.settings.last_seen_version = Some(Version::new(0, 0, 1));
        app.check_for_update(true);
        assert_eq!(app.open_dialog(), Some(Dialog::Changelog));
    }

    #[test]
    fn silencing_saves_in_the_background() {
        let mut app = updated_app();
        app.persist_enabled = true;
        app.db_path = Some(std::env::temp_dir().join("obriva-never-written.db"));
        assert_eq!(app.update(Message::SilenceChangelog).units(), 1);
    }

    #[test]
    fn a_new_installation_remembers_without_showing() {
        let mut app = TaskflowApp::without_storage(None);
        app.check_for_update(false);
        assert_eq!(app.open_dialog(), None);
        let _ = app.remember_version_if_due();
        assert_eq!(app.settings.last_seen_version, current_version());
    }

    #[test]
    fn nothing_covers_a_failed_load() {
        let mut app = TaskflowApp::without_storage(Some("load failed"));
        app.check_for_update(true);
        assert_eq!(app.open_dialog(), None);
    }

    #[test]
    fn shortcuts_wait_while_the_notes_are_open() {
        let mut app = updated_app();
        for shortcut in [
            Message::OpenPalette,
            Message::OpenCapture,
            Message::OpenSettings,
            Message::OpenAgenda,
        ] {
            let _ = app.update(shortcut);
            assert_eq!(app.open_dialog(), Some(Dialog::Changelog));
        }
        assert!(!app.settings_open && !app.agenda.is_open());
    }

    #[test]
    fn a_link_opens_in_the_background_and_reports_failure() {
        let mut app = updated_app();
        let open = Message::OpenProjectLink(crate::links::ProjectLink::Repository);
        assert_eq!(app.update(open).units(), 1);
        assert_eq!(app.open_dialog(), Some(Dialog::Changelog));

        let _ = app.update(Message::ProjectLinkOpened(false));
        assert!(app.changelog.link_failed);
        let _ = app.view();
        let _ = app.update(Message::ProjectLinkOpened(true));
        assert!(!app.changelog.link_failed);

        let _ = app.update(Message::CloseChangelog);
        let _ = app.update(Message::ProjectLinkOpened(false));
        assert!(!app.changelog.link_failed);

        let _ = app.update(Message::OpenSettings);
        let _ = app.update(Message::ProjectLinkOpened(false));
        assert!(app.changelog.link_failed);
    }

    #[test]
    fn settings_reopen_the_notes_and_stay_behind_them() {
        let mut app = TaskflowApp::without_storage(None);
        app.settings_open = true;
        let _ = app.update(Message::OpenChangelog);
        assert_eq!(app.open_dialog(), Some(Dialog::Changelog));
        let _ = app.update(Message::CloseOverlays);
        assert_eq!(app.open_dialog(), None);
        assert!(app.settings_open);
        assert_eq!(app.settings.last_seen_version, None);
    }
}
