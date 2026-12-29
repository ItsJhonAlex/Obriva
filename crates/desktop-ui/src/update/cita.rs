use iced::Task;
use taskflow_core::{AccentColor, CitaDetails, CitaId, CitaSchedule, add_days};

use crate::app::{CITA_EDITOR_TITLE_ID, CitaEditor, TaskflowApp};
use crate::message::Message;

/// Notice that a new appointment starts with.
const DEFAULT_REMINDER_MINUTES: u16 = 15;

impl TaskflowApp {
    pub(crate) fn handle_cita_message(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::OpenNewCita(date) => {
                let Some(entorno_id) = self
                    .selected_entorno
                    .filter(|id| self.workspace.entorno(*id).is_some())
                    .or_else(|| self.workspace.entornos().first().map(|e| e.id()))
                else {
                    return Task::none();
                };
                let proyecto_id = self.selected_proyecto.filter(|pid| {
                    self.workspace
                        .proyecto(*pid)
                        .is_some_and(|p| p.entorno_id() == entorno_id && !p.is_archived())
                });
                self.close_overlays();
                self.cita_editor = Some(CitaEditor::new(
                    None,
                    CitaDetails {
                        entorno_id,
                        proyecto_id,
                        title: String::new(),
                        date,
                        start_time: "09:00".to_owned(),
                        end_time: "10:00".to_owned(),
                        location: String::new(),
                        notes: String::new(),
                        color: AccentColor::Default,
                        schedule: CitaSchedule {
                            reminder: Some(DEFAULT_REMINDER_MINUTES),
                            ..CitaSchedule::default()
                        },
                    },
                ));
                return iced::widget::operation::focus(CITA_EDITOR_TITLE_ID);
            }
            Message::OpenEditCita(id, date) => {
                let Some(cita) = self.workspace.cita(id).cloned() else {
                    return Task::none();
                };
                self.close_overlays();
                self.cita_editor = Some(CitaEditor::new(
                    Some(cita.id()),
                    CitaDetails {
                        entorno_id: cita.entorno_id(),
                        proyecto_id: cita.proyecto_id(),
                        title: cita.title().to_owned(),
                        date,
                        start_time: cita.start_time().format(),
                        end_time: cita.end_time().format(),
                        location: cita.location().to_owned(),
                        notes: cita.notes().to_owned(),
                        color: cita.color(),
                        schedule: cita.schedule().clone(),
                    },
                ));
                return iced::widget::operation::focus(CITA_EDITOR_TITLE_ID);
            }
            Message::CitaEditorRecurrenceChanged(recurrence) => {
                if let Some(editor) = &mut self.cita_editor {
                    editor.recurrence = recurrence;
                    editor.error = None;
                }
            }
            Message::CitaEditorUntilChanged(until) => {
                if let Some(editor) = &mut self.cita_editor {
                    editor.until = until;
                    editor.error = None;
                }
            }
            Message::CitaEditorReminderChanged(reminder) => {
                if let Some(editor) = &mut self.cita_editor {
                    editor.reminder = reminder;
                }
            }
            Message::CloseCitaEditor => {
                self.cita_editor = None;
            }
            Message::CitaEditorTitleChanged(title) => {
                if let Some(editor) = &mut self.cita_editor {
                    editor.title = title;
                    editor.error = None;
                }
            }
            Message::CitaEditorDateChanged(date) => {
                if let Some(editor) = &mut self.cita_editor {
                    editor.date = date;
                    editor.error = None;
                }
            }
            Message::CitaEditorSetDateToday => {
                if let Some(editor) = &mut self.cita_editor {
                    editor.date = self.today.clone();
                    editor.error = None;
                }
            }
            Message::CitaEditorSetDateTomorrow => {
                if let Some(editor) = &mut self.cita_editor
                    && let Some(tomorrow) = add_days(&self.today, 1)
                {
                    editor.date = tomorrow;
                    editor.error = None;
                }
            }
            Message::CitaEditorStartTimeChanged(start_time) => {
                if let Some(editor) = &mut self.cita_editor {
                    editor.start_time = start_time;
                    editor.error = None;
                }
            }
            Message::CitaEditorEndTimeChanged(end_time) => {
                if let Some(editor) = &mut self.cita_editor {
                    editor.end_time = end_time;
                    editor.error = None;
                }
            }
            Message::CitaEditorLocationChanged(location) => {
                if let Some(editor) = &mut self.cita_editor {
                    editor.location = location;
                    editor.error = None;
                }
            }
            Message::CitaEditorEntornoChanged(entorno_id) => {
                if self.workspace.entorno(entorno_id).is_some()
                    && let Some(editor) = &mut self.cita_editor
                {
                    editor.entorno_id = entorno_id;
                    if editor.proyecto_id.is_some_and(|pid| {
                        self.workspace
                            .proyecto(pid)
                            .is_none_or(|p| p.entorno_id() != entorno_id)
                    }) {
                        editor.proyecto_id = None;
                    }
                    editor.error = None;
                }
            }
            Message::CitaEditorProyectoChanged(proyecto_id) => {
                if let Some(editor) = &mut self.cita_editor {
                    editor.proyecto_id = proyecto_id;
                    editor.error = None;
                }
            }
            Message::CitaEditorColorChanged(color) => {
                if let Some(editor) = &mut self.cita_editor {
                    editor.color = color;
                }
            }
            Message::CitaEditorNotesAction(action) => {
                if let Some(editor) = &mut self.cita_editor {
                    editor.notes.perform(action);
                }
            }
            Message::SaveCitaEditor => {
                let Some(editor) = self.cita_editor.as_ref() else {
                    return Task::none();
                };
                if editor.editing_id.is_some() && !editor.has_changes() {
                    self.cita_editor = None;
                } else if editor.edits_one_of_a_series() {
                    self.confirming_save_cita = true;
                } else {
                    self.save_cita_editor(false);
                }
            }
            Message::SaveCitaOccurrence => self.save_cita_editor(true),
            Message::SaveCitaSeries => self.save_cita_editor(false),
            Message::CancelSaveCita => self.confirming_save_cita = false,
            Message::DeleteCitaEditor => {
                if let Some(editor) = self.cita_editor.as_ref()
                    && let Some(id) = editor.editing_id
                    && self.workspace.cita(id).is_some()
                {
                    let date = editor.occurrence().to_owned();
                    self.confirming_delete_cita = Some((id, date));
                }
            }
            Message::DeleteCitaDirect(id, date) => {
                if self.workspace.cita(id).is_some() {
                    self.confirming_delete_cita = Some((id, date));
                }
            }
            Message::CancelDeleteCita => {
                self.confirming_delete_cita = None;
            }
            Message::ConfirmDeleteCitaOccurrence => {
                if let Some((id, date)) = self.confirming_delete_cita.take() {
                    let _ = self.workspace.exclude_cita_occurrence(id, &date);
                    self.close_editor_of_cita(id);
                }
            }
            Message::ConfirmDeleteCita => {
                if let Some((id, _)) = self.confirming_delete_cita.take() {
                    let _ = self.workspace.delete_cita(id);
                    self.close_editor_of_cita(id);
                }
            }
            _ => {}
        }

        Task::none()
    }

    /// `only_this_one` takes the edited date out of its series.
    fn save_cita_editor(&mut self, only_this_one: bool) {
        self.confirming_save_cita = false;
        let Some(editor) = self.cita_editor.as_ref() else {
            return;
        };
        let details = editor.details();
        let date = editor.occurrence().to_owned();

        let result = match editor.editing_id {
            None => self.workspace.add_cita(details).map(|_| ()),
            Some(id) if only_this_one => self
                .workspace
                .detach_cita_occurrence(id, &date, details)
                .map(|_| ()),
            Some(id) if details.schedule.recurrence.is_recurring() => {
                self.workspace.update_cita_series(id, &date, details)
            }
            // It no longer repeats: the date on screen is the one that stays.
            Some(id) => self.workspace.update_cita(id, details),
        };

        match result {
            Ok(()) => {
                self.cita_editor = None;
            }
            Err(error) => {
                if let Some(editor) = &mut self.cita_editor {
                    editor.error = Some(crate::theme::strings().cita_error(error).to_owned());
                }
            }
        }
    }

    fn close_editor_of_cita(&mut self, id: CitaId) {
        if self
            .cita_editor
            .as_ref()
            .is_some_and(|editor| editor.editing_id == Some(id))
        {
            self.cita_editor = None;
        }
    }
}
