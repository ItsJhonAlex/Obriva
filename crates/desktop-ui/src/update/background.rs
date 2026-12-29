//! Life in the tray: hiding, coming back, quitting and reminders.

use iced::{Task, window};
use taskflow_core::{CitaReminder, DueStatus, MAX_REMINDER_MINUTES, local_now, minute_stamp};

use crate::app::{TaskflowApp, apply_material};
use crate::message::Message;
use crate::theme::strings;
use crate::tray::{self, TrayEvent};

/// Task titles listed in the daily reminder.
const LISTED_TASKS: usize = 3;
const NOTICE_GAP: std::time::Duration = std::time::Duration::from_secs(6);

/// Title and text of a notification.
pub(crate) type Notice = (String, String);

impl TaskflowApp {
    pub(crate) fn handle_background_message(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::CloseRequested(id) => {
                if !self.tray_ready {
                    return self.handle_message(Message::QuitApp);
                }
                let hide = window::set_mode(id, window::Mode::Hidden);
                if self.tray_hint_shown {
                    return hide;
                }
                self.tray_hint_shown = true;
                let s = strings();
                let hint = (
                    s.tray_hint_title().to_owned(),
                    s.tray_hint_detail().to_owned(),
                );
                Task::batch([hide, deliver(vec![hint])])
            }
            Message::Tray(TrayEvent::Ready) => {
                self.tray_ready = true;
                self.check_reminders()
            }
            Message::Tray(TrayEvent::Open) => self.show_window(),
            Message::Tray(TrayEvent::Quit) => {
                // The question about unsaved changes has to be seen.
                let show = if self.would_discard_changes(&Message::QuitApp) {
                    self.show_window()
                } else {
                    Task::none()
                };
                Task::batch([show, self.handle_message(Message::QuitApp)])
            }
            Message::QuitApp => iced::exit(),
            Message::ReminderTick => self.check_reminders(),
            _ => Task::none(),
        }
    }

    fn show_window(&self) -> Task<Message> {
        let show = window::oldest().and_then(|id| {
            Task::batch([
                window::set_mode(id, window::Mode::Windowed),
                window::minimize(id, false),
                window::gain_focus(id),
            ])
        });
        show.chain(apply_material(&self.look))
    }

    fn check_reminders(&mut self) -> Task<Message> {
        if !self.tray_ready {
            return Task::none();
        }
        let (date, minutes) = local_now();
        deliver(self.due_notices(&date, minutes))
    }

    /// What has to be announced at this moment. Each thing is returned once.
    pub(crate) fn due_notices(&mut self, date: &str, minutes: u16) -> Vec<Notice> {
        let Some(now) = minute_stamp(date, minutes) else {
            return Vec::new();
        };
        // The first check looks back as far as a reminder can be, so that
        // starting late still announces what has not happened yet.
        let after = self
            .last_reminder_check
            .unwrap_or(now - i64::from(MAX_REMINDER_MINUTES));
        self.last_reminder_check = Some(now);

        let citas = self.workspace.cita_reminders(after, now);
        let mut notices: Vec<Notice> = cita_notice(&citas).into_iter().collect();
        if let Some(hour) = self.settings.task_reminder_hour
            && minutes >= u16::from(hour) * 60
            && self.task_reminder_date.as_deref() != Some(date)
        {
            self.task_reminder_date = Some(date.to_owned());
            notices.extend(self.task_notice(date));
        }
        notices
    }

    fn task_notice(&self, today: &str) -> Option<Notice> {
        let tareas = self.workspace.tareas_to_remind(today);
        if tareas.is_empty() {
            return None;
        }
        let due_today = tareas
            .iter()
            .filter(|tarea| tarea.due_status(today) == DueStatus::Today)
            .count();
        let mut lines: Vec<String> = tareas
            .iter()
            .take(LISTED_TASKS)
            .map(|tarea| tarea.title().to_owned())
            .collect();
        if tareas.len() > LISTED_TASKS {
            lines.push(format!("+{}", tareas.len() - LISTED_TASKS));
        }
        let title = strings().reminder_tasks(due_today, tareas.len() - due_today);
        Some((title, lines.join("\n")))
    }
}

/// One notification, even when several appointments come together.
fn cita_notice(reminders: &[CitaReminder<'_>]) -> Option<Notice> {
    let s = strings();
    match reminders {
        [] => None,
        [one] => {
            let mut detail = vec![s.reminder_starts(one.minutes_left), one.cita.time_range()];
            if !one.cita.location().is_empty() {
                detail.push(one.cita.location().to_owned());
            }
            Some((one.cita.title().to_owned(), detail.join(" · ")))
        }
        many => {
            let lines: Vec<String> = many
                .iter()
                .map(|reminder| {
                    let starts = s.reminder_starts(reminder.minutes_left);
                    format!("{} · {starts}", reminder.cita.title())
                })
                .collect();
            Some((s.appointment_count(many.len()), lines.join("\n")))
        }
    }
}

/// Shows notifications away from the interface thread.
fn deliver(notices: Vec<Notice>) -> Task<Message> {
    if notices.is_empty() {
        return Task::none();
    }
    Task::future(async move {
        for (index, (title, detail)) in notices.into_iter().enumerate() {
            if index > 0 {
                // Otherwise it would take the place of the one before.
                std::thread::sleep(NOTICE_GAP);
            }
            tray::notify(&title, &detail);
        }
    })
    .discard()
}
