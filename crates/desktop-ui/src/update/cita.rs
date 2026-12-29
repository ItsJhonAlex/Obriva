use iced::Task;
use iced::widget::text_editor;
use taskflow_core::{AccentColor, CitaDetails, CitaId, add_days};

use crate::app::{CITA_EDITOR_TITLE_ID, CitaEditor, TaskflowApp};
use crate::message::Message;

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
                self.cita_editor = Some(CitaEditor {
                    editing_id: None,
                    entorno_id,
                    proyecto_id,
                    title: String::new(),
                    date,
                    start_time: "09:00".to_owned(),
                    end_time: "10:00".to_owned(),
                    location: String::new(),
                    notes: text_editor::Content::new(),
                    color: AccentColor::Default,
                    error: None,
                });
                return iced::widget::operation::focus(CITA_EDITOR_TITLE_ID);
            }
            Message::OpenEditCita(id) => {
                let Some(cita) = self.workspace.cita(id).cloned() else {
                    return Task::none();
                };
                self.close_overlays();
                self.cita_editor = Some(CitaEditor {
                    editing_id: Some(cita.id()),
                    entorno_id: cita.entorno_id(),
                    proyecto_id: cita.proyecto_id(),
                    title: cita.title().to_owned(),
                    date: cita.date().to_owned(),
                    start_time: cita.start_time().format(),
                    end_time: cita.end_time().format(),
                    location: cita.location().to_owned(),
                    notes: text_editor::Content::with_text(cita.notes()),
                    color: cita.color(),
                    error: None,
                });
                return iced::widget::operation::focus(CITA_EDITOR_TITLE_ID);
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
                self.save_cita_editor();
            }
            Message::DeleteCitaEditor => {
                if let Some(id) = self.cita_editor.as_ref().and_then(|e| e.editing_id)
                    && self.workspace.cita(id).is_some()
                {
                    self.confirming_delete_cita = Some(id);
                }
            }
            Message::DeleteCitaDirect(id) => {
                if self.workspace.cita(id).is_some() {
                    self.confirming_delete_cita = Some(id);
                }
            }
            Message::CancelDeleteCita => {
                self.confirming_delete_cita = None;
            }
            Message::ConfirmDeleteCita => {
                if let Some(id) = self.confirming_delete_cita.take() {
                    self.delete_cita_direct(id);
                }
            }
            _ => {}
        }

        Task::none()
    }

    fn save_cita_editor(&mut self) {
        let Some(editor) = self.cita_editor.as_ref() else {
            return;
        };
        let details = CitaDetails {
            entorno_id: editor.entorno_id,
            proyecto_id: editor.proyecto_id,
            title: editor.title.clone(),
            date: editor.date.clone(),
            start_time: editor.start_time.clone(),
            end_time: editor.end_time.clone(),
            location: editor.location.clone(),
            notes: editor.notes.text().trim_end().to_owned(),
            color: editor.color,
        };
        let editing_id = editor.editing_id;

        let result = match editing_id {
            Some(id) => self.workspace.update_cita(id, details),
            None => self.workspace.add_cita(details).map(|_| ()),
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

    fn delete_cita_direct(&mut self, id: CitaId) {
        let _ = self.workspace.delete_cita(id);
        if self
            .cita_editor
            .as_ref()
            .is_some_and(|editor| editor.editing_id == Some(id))
        {
            self.cita_editor = None;
        }
    }
}
