//! Quick capture: a task from any view.

use iced::Task;
use iced::widget::operation;
use taskflow_core::{ProyectoId, UpdateTareaError, is_valid_iso_date};

use crate::app::{CAPTURE_TITLE_ID, Capture, TaskflowApp};
use crate::message::Message;
use crate::theme::strings;

impl TaskflowApp {
    pub(crate) fn handle_capture_message(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::OpenCapture => {
                let active = self.active_proyectos();
                let proyecto = self
                    .selected_proyecto
                    .filter(|id| active.contains(id))
                    .or_else(|| active.first().copied());
                let due_date = self.default_date().unwrap_or_default();
                self.close_overlays();
                self.capture = Some(Capture {
                    title: String::new(),
                    proyecto,
                    due_date,
                    error: None,
                });
                return operation::focus(CAPTURE_TITLE_ID);
            }
            Message::CloseCapture => self.capture = None,
            Message::SaveCapture => self.save_capture(),
            Message::CaptureTitleChanged(title) => {
                if let Some(capture) = self.capture.as_mut() {
                    capture.title = title;
                    capture.error = None;
                }
            }
            Message::CaptureProyectoChanged(proyecto) => {
                if let Some(capture) = self.capture.as_mut() {
                    capture.proyecto = Some(proyecto);
                    capture.error = None;
                }
            }
            Message::CaptureDateChanged(date) => {
                if let Some(capture) = self.capture.as_mut() {
                    capture.due_date = date;
                    capture.error = None;
                }
            }
            _ => {}
        }
        Task::none()
    }

    fn save_capture(&mut self) {
        let Some(capture) = self.capture.as_ref() else {
            return;
        };
        let s = strings();
        let due = capture.due_date.trim().to_owned();
        let result = match capture.proyecto {
            None => Err(s.agenda_no_projects()),
            // Checked first: a task must not be created without its date.
            Some(_) if !due.is_empty() && !is_valid_iso_date(&due) => {
                Err(s.update_tarea_error(UpdateTareaError::InvalidDueDate))
            }
            Some(proyecto) => {
                let title = capture.title.clone();
                self.add_quick_task(proyecto, &title, (!due.is_empty()).then_some(due))
                    .map_err(|error| s.create_tarea_error(error))
            }
        };
        match result {
            Ok(id) => {
                self.capture = None;
                // Points it out when the current view shows it.
                self.nav_tarea = Some(id);
            }
            Err(error) => {
                if let Some(capture) = self.capture.as_mut() {
                    capture.error = Some(error.to_owned());
                }
            }
        }
    }

    /// Projects that can receive tasks.
    pub(crate) fn active_proyectos(&self) -> Vec<ProyectoId> {
        self.workspace
            .proyectos()
            .iter()
            .filter(|proyecto| !proyecto.is_archived())
            .map(|proyecto| proyecto.id())
            .collect()
    }

    /// Date that the view on screen is about, if any.
    pub(crate) fn default_date(&self) -> Option<String> {
        if self.settings_open {
            None
        } else if self.calendar.is_open() {
            Some(self.calendar.selected_date().to_owned())
        } else {
            self.agenda.is_open().then(|| self.today.clone())
        }
    }
}
