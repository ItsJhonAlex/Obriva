use iced::Task;
use taskflow_core::{is_valid_iso_date, today_iso};

use crate::app::{CALENDAR_QUICK_ADD_ID, TaskflowApp};
use crate::message::Message;

impl TaskflowApp {
    pub(crate) fn handle_calendar_message(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::OpenCalendar => {
                self.close_overlays();
                let settings_was_open = self.settings_open;
                self.settings_open = false;
                self.today = today_iso();
                if self.calendar.is_open() && !self.agenda.is_open() && !settings_was_open {
                    // Ctrl+Shift+C toggles the calendar closed again.
                    self.calendar.close();
                    return Task::none();
                }
                if self.agenda.is_open() {
                    self.task_filter.clear();
                    self.agenda.close();
                }
                if !self.calendar.is_open() {
                    self.task_filter.clear();
                    let today = self.today.clone();
                    self.calendar.open(&today);
                }
                return iced::widget::operation::focus(CALENDAR_QUICK_ADD_ID);
            }
            Message::CalendarPrevMonth => {
                self.calendar.prev_month();
            }
            Message::CalendarNextMonth => {
                self.calendar.next_month();
            }
            Message::CalendarGoToday => {
                self.today = today_iso();
                let today = self.today.clone();
                self.calendar.go_to_today(&today);
            }
            Message::SelectCalendarDate(date) => {
                if is_valid_iso_date(&date) {
                    self.calendar.select_date(&date);
                    return iced::widget::operation::focus(CALENDAR_QUICK_ADD_ID);
                }
            }
            Message::ToggleCalendarCompleted => {
                self.calendar.toggle_show_completed();
            }
            Message::CalendarQuickTitleChanged(title) => {
                self.calendar.set_quick_add_draft(title);
            }
            Message::SetCalendarQuickProject(project) => {
                if self.workspace.proyecto(project).is_some() {
                    self.calendar.set_quick_add_project(Some(project));
                }
            }
            Message::CalendarQuickAdd => {
                self.calendar_quick_add();
                return iced::widget::operation::focus(CALENDAR_QUICK_ADD_ID);
            }
            Message::ToggleCalendarTask(id) => {
                let _ = self.workspace.toggle_tarea_completion_on(id, &self.today);
            }
            Message::OpenCalendarProject(project, board) => {
                self.open_proyecto_board(project, board);
            }
            _ => {}
        }

        Task::none()
    }

    fn calendar_quick_add(&mut self) {
        let available = self.active_proyectos();
        let Some(project) = self
            .calendar
            .quick_add_target(self.selected_proyecto, &available)
        else {
            self.calendar
                .set_quick_add_error(crate::theme::strings().agenda_no_projects());
            return;
        };

        let title = self.calendar.quick_add_draft().to_owned();
        let due = self.calendar.selected_date().to_owned();
        match self.add_quick_task(project, &title, Some(due)) {
            Ok(_) => self.calendar.clear_quick_add_draft(),
            Err(error) => self
                .calendar
                .set_quick_add_error(crate::theme::strings().create_tarea_error(error)),
        }
    }
}
