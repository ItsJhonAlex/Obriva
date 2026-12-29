use iced::Task;
use taskflow_core::{add_days, today_iso};

use crate::app::{AGENDA_QUICK_ADD_ID, TaskflowApp};
use crate::message::Message;

impl TaskflowApp {
    pub(crate) fn handle_agenda_message(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::OpenAgenda => {
                self.close_overlays();
                self.settings_open = false;
                self.calendar.close();
                if !self.agenda.is_open() {
                    self.task_filter.clear();
                    self.agenda.open();
                }
                self.today = today_iso();
                return iced::widget::operation::focus(AGENDA_QUICK_ADD_ID);
            }
            Message::SetAgendaScope(scope) => {
                self.agenda.set_scope(scope);
            }
            Message::ToggleAgendaCompleted => {
                self.agenda.toggle_show_completed();
            }
            Message::ToggleAgendaGroup(bucket) => {
                self.agenda.toggle_collapsed(bucket);
            }
            Message::AgendaQuickTitleChanged(title) => {
                self.agenda.set_quick_title(title);
            }
            Message::SetAgendaQuickProject(project) => {
                if self.workspace.proyecto(project).is_some() {
                    self.agenda.set_quick_project(Some(project));
                }
            }
            Message::AgendaQuickAdd => {
                self.agenda_quick_add();
                return iced::widget::operation::focus(AGENDA_QUICK_ADD_ID);
            }
            Message::ToggleAgendaTask(id) => {
                let _ = self.workspace.toggle_tarea_completion_on(id, &self.today);
            }
            Message::RescheduleAgendaTask(id, target) => {
                self.today = today_iso();
                if let Some(due) = add_days(&self.today, target.day_offset()) {
                    self.change_tarea(id, |details| details.due_date = Some(due));
                }
            }
            Message::OpenAgendaProject(project, board) => {
                self.open_proyecto_board(project, board);
            }
            _ => {}
        }

        Task::none()
    }

    fn agenda_quick_add(&mut self) {
        let available = self.active_proyectos();
        let Some(project) = self
            .agenda
            .quick_add_target(self.selected_proyecto, &available)
        else {
            self.agenda
                .set_quick_error(crate::theme::strings().agenda_no_projects());
            return;
        };

        self.today = today_iso();
        let title = self.agenda.quick_title().to_owned();
        match self.add_quick_task(project, &title, Some(self.today.clone())) {
            Ok(_) => self.agenda.clear_quick_title(),
            Err(error) => self
                .agenda
                .set_quick_error(crate::theme::strings().create_tarea_error(error)),
        }
    }
}
