use iced::Task;
use taskflow_core::{
    KanbanColumn, ProyectoId, TareaDetails, TareaId, TaskBoard, add_days, tarea_is_completed,
    today_iso,
};
use taskflow_ui::agenda::RescheduleTarget;

use crate::app::{AGENDA_QUICK_ADD_ID, TaskflowApp};
use crate::message::Message;

impl TaskflowApp {
    pub(crate) fn handle_agenda_message(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::OpenAgenda => {
                self.close_overlays();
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
                self.toggle_agenda_task(id);
            }
            Message::RescheduleAgendaTask(id, target) => {
                self.reschedule_agenda_task(id, target);
            }
            Message::OpenAgendaProject(project) => {
                return self.open_agenda_project(project);
            }
            _ => {}
        }

        Task::none()
    }

    fn agenda_quick_add(&mut self) {
        let available: Vec<ProyectoId> = self
            .workspace
            .proyectos()
            .iter()
            .map(|proyecto| proyecto.id())
            .collect();
        let Some(project) = self
            .agenda
            .quick_add_target(self.selected_proyecto, &available)
        else {
            self.agenda
                .set_quick_error(crate::theme::strings().agenda_no_projects());
            return;
        };

        let title = self.agenda.quick_title().trim().to_owned();
        if title.is_empty() {
            self.agenda.set_quick_error(
                crate::theme::strings()
                    .create_tarea_error(taskflow_core::CreateTareaError::EmptyTitle),
            );
            return;
        }

        let board = self
            .workspace
            .proyecto(project)
            .map(|proyecto| proyecto.board())
            .unwrap_or(TaskBoard::Checklist);
        let created = match board {
            TaskBoard::Checklist => self.workspace.create_tarea(project, &title),
            TaskBoard::Kanban => {
                self.workspace
                    .create_kanban_tarea(project, &title, KanbanColumn::Todo)
            }
        };

        let id = match created {
            Ok(id) => id,
            Err(error) => {
                self.agenda
                    .set_quick_error(crate::theme::strings().create_tarea_error(error));
                return;
            }
        };

        let today = today_iso();
        self.today = today.clone();
        if let Some(tarea) = self.workspace.tarea(id) {
            let details = TareaDetails {
                title: tarea.title().to_owned(),
                priority: tarea.priority(),
                due_date: Some(today),
                notes: tarea.notes().to_owned(),
                tags: tarea.tags().to_vec(),
            };
            let _ = self.workspace.update_tarea(id, details);
        }
        self.agenda.clear_quick_title();
    }

    fn toggle_agenda_task(&mut self, id: TareaId) {
        let Some(tarea) = self.workspace.tarea(id) else {
            return;
        };
        match tarea.board() {
            TaskBoard::Checklist => {
                let _ = self.workspace.toggle_tarea(id);
            }
            TaskBoard::Kanban => {
                let column = if tarea_is_completed(tarea) {
                    KanbanColumn::Todo
                } else {
                    KanbanColumn::Done
                };
                let _ = self.workspace.move_kanban_tarea(id, column);
            }
        }
    }

    fn reschedule_agenda_task(&mut self, id: TareaId, target: RescheduleTarget) {
        let today = today_iso();
        self.today = today.clone();
        let Some(due) = add_days(&today, target.day_offset()) else {
            return;
        };
        let Some(tarea) = self.workspace.tarea(id) else {
            return;
        };
        let details = TareaDetails {
            title: tarea.title().to_owned(),
            priority: tarea.priority(),
            due_date: Some(due),
            notes: tarea.notes().to_owned(),
            tags: tarea.tags().to_vec(),
        };
        let _ = self.workspace.update_tarea(id, details);
    }

    fn open_agenda_project(&mut self, project: ProyectoId) -> Task<Message> {
        let Some(entorno) = self
            .workspace
            .proyecto(project)
            .map(|proyecto| proyecto.entorno_id())
        else {
            return Task::none();
        };
        self.agenda.close();
        self.selected_entorno = Some(entorno);
        self.selected_proyecto = Some(project);
        self.task_filter.clear();
        self.close_overlays();
        Task::none()
    }
}
