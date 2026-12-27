use iced::Task;
use iced::widget::text_editor;
use taskflow_core::{TareaDetails, TareaId, TaskBoard, add_days, normalize_tags, today_iso};

use crate::app::{
    SEARCH_INPUT_ID, TAREA_TITLE_ID, TASK_EDITOR_TITLE_ID, TareaItemMenu, TaskEditor, TaskflowApp,
};
use crate::message::Message;

impl TaskflowApp {
    fn open_task_editor(&mut self, id: TareaId) -> Task<Message> {
        let in_agenda = self.agenda.is_open() && self.workspace.tarea(id).is_some();
        if !in_agenda && !self.tarea_belongs_to_selected_proyecto(id) {
            return Task::none();
        }
        let Some(tarea) = self.workspace.tarea(id) else {
            return Task::none();
        };

        let editor = TaskEditor {
            id,
            title: tarea.title().to_owned(),
            priority: tarea.priority(),
            due_date: tarea.due_date().unwrap_or("").to_owned(),
            notes: text_editor::Content::with_text(tarea.notes()),
            tags: tarea.tags().to_vec(),
            tag_input: String::new(),
            error: None,
        };

        self.close_overlays();
        self.task_editor = Some(editor);
        iced::widget::operation::focus(TASK_EDITOR_TITLE_ID)
    }

    pub(crate) fn handle_tarea_message(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::StartKanbanDrag(id) => {
                if self
                    .workspace
                    .tarea(id)
                    .is_some_and(|tarea| tarea.board() == TaskBoard::Kanban)
                    && self.tarea_belongs_to_selected_proyecto(id)
                {
                    self.close_overlays();
                    self.kanban_drag.start(id);
                }
            }
            Message::HoverKanbanColumn(column) => self.kanban_drag.hover(Some(column)),
            Message::LeaveKanbanColumn(column) => self.kanban_drag.leave(column),
            Message::SelectTaskBoard(board) => {
                if let Some(proyecto_id) = self.selected_proyecto {
                    let _ = self.workspace.set_proyecto_board(proyecto_id, board);
                    self.close_tarea_overlays();
                }
            }
            Message::StartCreateTarea => {
                if self.selected_proyecto.is_some() && !self.creating_tarea {
                    self.close_overlays();
                    self.creating_tarea = true;
                    self.creating_kanban_column = None;
                    self.tarea_error = None;
                }
                if self.creating_tarea {
                    return iced::widget::operation::focus(TAREA_TITLE_ID);
                }
            }
            Message::StartCreateKanbanTarea(column) => {
                if self.selected_proyecto.is_some() {
                    self.close_overlays();
                    self.creating_tarea = true;
                    self.creating_kanban_column = Some(column);
                    self.tarea_error = None;
                    return iced::widget::operation::focus(TAREA_TITLE_ID);
                }
            }
            Message::TareaTitleChanged(title) => {
                self.tarea_title_draft = title;
                self.tarea_error = None;
            }
            Message::CreateTarea => {
                let Some(proyecto_id) = self.selected_proyecto else {
                    self.tarea_error = Some(
                        crate::theme::strings()
                            .select_proyecto_for_tarea()
                            .to_owned(),
                    );
                    return Task::none();
                };

                let created = if let Some(column) = self.creating_kanban_column {
                    self.workspace
                        .create_kanban_tarea(proyecto_id, &self.tarea_title_draft, column)
                } else {
                    self.workspace
                        .create_tarea(proyecto_id, &self.tarea_title_draft)
                };

                match created {
                    Ok(_) => self.cancel_tarea_create(),
                    Err(error) => {
                        self.tarea_error =
                            Some(crate::theme::strings().create_tarea_error(error).to_owned());
                        self.creating_tarea = true;
                    }
                }
            }
            Message::ToggleTarea(id) => {
                if self.tarea_belongs_to_selected_proyecto(id) {
                    let _ = self.workspace.toggle_tarea(id);
                    self.tarea_item_menu = None;
                }
            }
            Message::OpenTareaItemMenu(id) => {
                if self.tarea_belongs_to_selected_proyecto(id) {
                    self.menu = None;
                    self.close_entorno_overlays();
                    self.close_proyecto_overlays();
                    self.cancel_tarea_create();
                    self.cancel_tarea_edit();
                    self.task_editor = None;
                    self.tarea_item_menu = Some(TareaItemMenu {
                        id,
                        x: self.cursor.x,
                        y: self.cursor.y,
                    });
                }
            }
            Message::CloseTareaItemMenu => self.tarea_item_menu = None,
            Message::StartEditTarea => {
                if let Some(menu) = self.tarea_item_menu {
                    return self.open_task_editor(menu.id);
                }
            }
            Message::OpenTaskEditor(id) => {
                return self.open_task_editor(id);
            }
            Message::CloseTaskEditor => {
                self.task_editor = None;
            }
            Message::TaskEditorTitleChanged(title) => {
                if let Some(editor) = self.task_editor.as_mut() {
                    editor.title = title;
                    editor.error = None;
                }
            }
            Message::TaskEditorPriorityChanged(priority) => {
                if let Some(editor) = self.task_editor.as_mut() {
                    editor.priority = priority;
                }
            }
            Message::TaskEditorDueDateChanged(due_date) => {
                if let Some(editor) = self.task_editor.as_mut() {
                    editor.due_date = due_date;
                    editor.error = None;
                }
            }
            Message::TaskEditorSetDueToday => {
                let today = today_iso();
                self.today = today.clone();
                if let Some(editor) = self.task_editor.as_mut() {
                    editor.due_date = today;
                    editor.error = None;
                }
            }
            Message::TaskEditorSetDueTomorrow => {
                let today = today_iso();
                self.today = today.clone();
                if let Some(tomorrow) = add_days(&today, 1)
                    && let Some(editor) = self.task_editor.as_mut()
                {
                    editor.due_date = tomorrow;
                    editor.error = None;
                }
            }
            Message::TaskEditorClearDue => {
                if let Some(editor) = self.task_editor.as_mut() {
                    editor.due_date.clear();
                    editor.error = None;
                }
            }
            Message::TaskEditorNotesAction(action) => {
                if let Some(editor) = self.task_editor.as_mut() {
                    editor.notes.perform(action);
                }
            }
            Message::TaskEditorTagInputChanged(value) => {
                if let Some(editor) = self.task_editor.as_mut() {
                    editor.tag_input = value;
                }
            }
            Message::TaskEditorAddTag => {
                if let Some(editor) = self.task_editor.as_mut() {
                    let mut combined = editor.tags.clone();
                    combined.extend(
                        editor
                            .tag_input
                            .split(',')
                            .map(str::trim)
                            .filter(|part| !part.is_empty())
                            .map(str::to_owned),
                    );
                    editor.tags = normalize_tags(combined);
                    editor.tag_input.clear();
                }
            }
            Message::TaskEditorRemoveTag(tag) => {
                if let Some(editor) = self.task_editor.as_mut() {
                    let needle = tag.to_lowercase();
                    editor
                        .tags
                        .retain(|existing| existing.to_lowercase() != needle);
                }
            }
            Message::SaveTaskEditor => {
                if let Some(editor) = self.task_editor.as_mut() {
                    let mut tags = editor.tags.clone();
                    if !editor.tag_input.trim().is_empty() {
                        tags.extend(
                            editor
                                .tag_input
                                .split(',')
                                .map(str::trim)
                                .filter(|part| !part.is_empty())
                                .map(str::to_owned),
                        );
                    }
                    let details = TareaDetails {
                        title: editor.title.clone(),
                        priority: editor.priority,
                        due_date: if editor.due_date.trim().is_empty() {
                            None
                        } else {
                            Some(editor.due_date.clone())
                        },
                        notes: editor.notes.text(),
                        tags,
                    };

                    match self.workspace.update_tarea(editor.id, details) {
                        Ok(()) => self.task_editor = None,
                        Err(error) => {
                            editor.error =
                                Some(crate::theme::strings().update_tarea_error(error).to_owned());
                        }
                    }
                }
            }
            Message::TareaRenameChanged(title) => {
                self.tarea_rename_draft = title;
                self.tarea_rename_error = None;
            }
            Message::SaveTareaRename => {
                if let Some(id) = self.editing_tarea {
                    match self.workspace.rename_tarea(id, &self.tarea_rename_draft) {
                        Ok(()) => self.cancel_tarea_edit(),
                        Err(error) => {
                            self.tarea_rename_error =
                                Some(crate::theme::strings().create_tarea_error(error).to_owned());
                        }
                    }
                }
            }
            Message::MoveKanbanTarea(column) => {
                if let Some(menu) = self.tarea_item_menu {
                    let _ = self.workspace.move_kanban_tarea(menu.id, column);
                    self.tarea_item_menu = None;
                }
            }
            Message::DeleteTarea => {
                if let Some(menu) = self.tarea_item_menu {
                    let _ = self.workspace.delete_tarea(menu.id);
                    if self.editing_tarea == Some(menu.id) {
                        self.cancel_tarea_edit();
                    }
                    if self
                        .task_editor
                        .as_ref()
                        .is_some_and(|editor| editor.id == menu.id)
                    {
                        self.task_editor = None;
                    }
                }
                self.tarea_item_menu = None;
            }
            Message::FocusSearch => {
                if (self.selected_proyecto.is_some() || self.agenda.is_open())
                    && self.task_editor.is_none()
                {
                    self.menu = None;
                    self.entorno_menu_open = false;
                    self.entorno_item_menu = None;
                    self.proyecto_item_menu = None;
                    self.tarea_item_menu = None;
                    return iced::widget::operation::focus(SEARCH_INPUT_ID);
                }
            }
            Message::SearchQueryChanged(query) => {
                self.task_filter.query = query;
            }
            Message::SetFilterPriority(priority) => {
                self.task_filter.priority = priority;
            }
            Message::SetFilterDue(due) => {
                self.task_filter.due = due;
            }
            Message::SetFilterTag(tag) => {
                self.task_filter.tag = tag;
            }
            Message::ClearTaskFilters => {
                self.task_filter.clear();
            }
            _ => {}
        }

        Task::none()
    }
}
