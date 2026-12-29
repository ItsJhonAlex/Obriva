//! Date and time pickers. They only write in the text of their field.

use iced::Task;
use taskflow_ui::picker::{DateField, Picker, TimeField, shifted_end, with_hour, with_minute};

use crate::app::TaskflowApp;
use crate::message::Message;

impl TaskflowApp {
    pub(crate) fn handle_picker_message(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::ToggleDatePicker(field) => {
                let open = self
                    .picker
                    .is_some_and(|picker| picker.month_of(field).is_some());
                self.picker = if open {
                    None
                } else {
                    let today = self.today.clone();
                    self.date_text(field)
                        .map(|current| Picker::date(field, current, &today))
                };
            }
            Message::TurnPickerMonth(forward) => {
                if let Some(picker) = self.picker.as_mut() {
                    picker.turn_month(forward);
                }
            }
            Message::PickDate(date) => {
                if let Some(Picker::Date { field, .. }) = self.picker.take()
                    && let Some(text) = self.date_text(field)
                {
                    *text = date;
                    self.clear_editor_errors();
                }
            }
            Message::ToggleTimePicker(field) => {
                let open = self.picker.is_some_and(|picker| picker.is_time(field));
                self.picker = (!open && self.cita_editor.is_some()).then_some(Picker::Time(field));
            }
            Message::PickHour(hour) => self.change_time(|current| with_hour(current, hour)),
            Message::PickMinute(minute) => {
                self.change_time(|current| with_minute(current, minute));
                self.picker = None;
            }
            _ => {}
        }
        Task::none()
    }

    fn date_text(&mut self, field: DateField) -> Option<&mut String> {
        match field {
            DateField::TaskDue => self.task_editor.as_mut().map(|editor| &mut editor.due_date),
            DateField::Capture => self.capture.as_mut().map(|capture| &mut capture.due_date),
            DateField::CitaDate => self.cita_editor.as_mut().map(|editor| &mut editor.date),
            DateField::CitaUntil => self.cita_editor.as_mut().map(|editor| &mut editor.until),
        }
    }

    /// Changes the time of the open picker. Moving the start keeps the
    /// duration of the appointment.
    fn change_time(&mut self, change: impl Fn(&str) -> String) {
        let Some(Picker::Time(field)) = self.picker else {
            return;
        };
        let Some(editor) = self.cita_editor.as_mut() else {
            return;
        };
        match field {
            TimeField::CitaStart => {
                let start = change(&editor.start_time);
                if let Some(end) = shifted_end(&editor.start_time, &start, &editor.end_time) {
                    editor.end_time = end;
                }
                editor.start_time = start;
            }
            TimeField::CitaEnd => editor.end_time = change(&editor.end_time),
        }
        editor.error = None;
    }

    fn clear_editor_errors(&mut self) {
        if let Some(editor) = self.task_editor.as_mut() {
            editor.error = None;
        }
        if let Some(editor) = self.cita_editor.as_mut() {
            editor.error = None;
        }
        if let Some(capture) = self.capture.as_mut() {
            capture.error = None;
        }
    }
}
