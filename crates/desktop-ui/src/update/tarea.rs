use iced::Task;
use iced::widget::text_editor;
use taskflow_core::{TareaDetails, TareaId, TaskBoard, add_days, normalize_tags, today_iso};

use crate::app::{
    KANBAN_COLUMN_RENAME_ID, KanbanColumnMenu, NEW_KANBAN_COLUMN_ID, SEARCH_INPUT_ID,
    TAREA_TITLE_ID, TASK_EDITOR_TITLE_ID, TareaItemMenu, TaskEditor, TaskflowApp,
};
use crate::message::Message;

impl TaskflowApp {
    /// Applies the default priority from Settings to a newly created task.
    pub(crate) fn apply_default_priority(&mut self, id: TareaId) {
        let priority = self.settings.default_priority;
        if priority == taskflow_core::Priority::None {
            return;
        }
        let Some(tarea) = self.workspace.tarea(id) else {
            return;
        };
        let details = TareaDetails {
            title: tarea.title().to_owned(),
            priority,
            due_date: tarea.due_date().map(str::to_owned),
            notes: tarea.notes().to_owned(),
            tags: tarea.tags().to_vec(),
            recurrence: tarea.recurrence(),
        };
        let _ = self.workspace.update_tarea(id, details);
    }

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
            recurrence: tarea.recurrence(),
            notes: text_editor::Content::with_text(tarea.notes()),
            tags: tarea.tags().to_vec(),
            tag_input: String::new(),
            subtask_input: String::new(),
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
            Message::HoverKanbanSlot { column, index } => {
                if self.kanban_drag.dragged().is_some() {
                    self.kanban_drag.hover_slot(column, index);
                }
            }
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

                let created = if let Some(column_id) = self.creating_kanban_column {
                    self.workspace.create_kanban_tarea_in_column(
                        proyecto_id,
                        &self.tarea_title_draft,
                        column_id,
                    )
                } else {
                    self.workspace
                        .create_tarea(proyecto_id, &self.tarea_title_draft)
                };

                match created {
                    Ok(id) => {
                        self.apply_default_priority(id);
                        self.cancel_tarea_create();
                    }
                    Err(error) => {
                        self.tarea_error =
                            Some(crate::theme::strings().create_tarea_error(error).to_owned());
                        self.creating_tarea = true;
                    }
                }
            }
            Message::ToggleTarea(id) => {
                if self.tarea_belongs_to_selected_proyecto(id) {
                    let _ = self.workspace.toggle_tarea_on(id, &self.today);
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
            Message::TaskEditorRecurrenceChanged(recurrence) => {
                if let Some(editor) = self.task_editor.as_mut() {
                    editor.recurrence = recurrence;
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
            Message::TaskEditorSubtaskInputChanged(value) => {
                if let Some(editor) = self.task_editor.as_mut() {
                    editor.subtask_input = value;
                    editor.error = None;
                }
            }
            Message::TaskEditorAddSubtask => {
                if let Some(editor) = self.task_editor.as_mut() {
                    let tarea_id = editor.id;
                    let draft = editor.subtask_input.clone();
                    match self.workspace.create_subtarea(tarea_id, &draft) {
                        Ok(_) => {
                            editor.subtask_input.clear();
                            editor.error = None;
                        }
                        Err(err) => {
                            editor.error =
                                Some(crate::theme::strings().subtask_error(err).to_owned());
                        }
                    }
                }
            }
            Message::TaskEditorToggleSubtask(sub_id) => {
                if let Some(editor) = self.task_editor.as_ref() {
                    let _ = self.workspace.toggle_subtarea(editor.id, sub_id);
                }
            }
            Message::TaskEditorMoveSubtask(sub_id, delta) => {
                if let Some(editor) = self.task_editor.as_ref() {
                    let _ = self.workspace.move_subtarea(editor.id, sub_id, delta);
                }
            }
            Message::TaskEditorDeleteSubtask(sub_id) => {
                if let Some(editor) = self.task_editor.as_ref() {
                    let _ = self.workspace.delete_subtarea(editor.id, sub_id);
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
                        recurrence: editor.recurrence,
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
            Message::MoveKanbanTarea(column_id) => {
                if let Some(menu) = self.tarea_item_menu {
                    let _ = self.workspace.move_kanban_tarea_to_column_on(
                        menu.id,
                        column_id,
                        &self.today,
                    );
                    self.tarea_item_menu = None;
                }
            }
            Message::MoveKanbanTareaDirect(id, column_id) => {
                if self.tarea_belongs_to_selected_proyecto(id) {
                    let _ =
                        self.workspace
                            .move_kanban_tarea_to_column_on(id, column_id, &self.today);
                }
            }
            Message::MoveTareaOrder(id, delta) => {
                if self.tarea_belongs_to_selected_proyecto(id) {
                    let _ = self.workspace.move_tarea_order(id, delta);
                }
            }
            Message::MoveMenuTareaOrder(delta) => {
                if let Some(menu) = self.tarea_item_menu {
                    let _ = self.workspace.move_tarea_order(menu.id, delta);
                }
                self.tarea_item_menu = None;
            }
            Message::StartAddKanbanColumn => {
                if self.selected_proyecto.is_some() {
                    self.close_overlays();
                    self.adding_kanban_column = true;
                    self.kanban_column_error = None;
                    return iced::widget::operation::focus(NEW_KANBAN_COLUMN_ID);
                }
            }
            Message::CancelAddKanbanColumn => {
                self.cancel_kanban_column_add();
            }
            Message::NewKanbanColumnNameChanged(name) => {
                self.new_column_name_draft = name;
                self.kanban_column_error = None;
            }
            Message::ToggleNewKanbanColumnDone => {
                self.new_column_is_done = !self.new_column_is_done;
            }
            Message::CreateKanbanColumn => {
                if let Some(proyecto_id) = self.selected_proyecto {
                    match self.workspace.add_kanban_column(
                        proyecto_id,
                        &self.new_column_name_draft,
                        self.new_column_is_done,
                    ) {
                        Ok(_) => self.cancel_kanban_column_add(),
                        Err(err) => {
                            self.kanban_column_error =
                                Some(crate::theme::strings().kanban_column_error(err).to_owned());
                        }
                    }
                }
            }
            Message::OpenKanbanColumnMenu(id) => {
                if self
                    .workspace
                    .kanban_column(id)
                    .is_some_and(|col| self.selected_proyecto == Some(col.proyecto_id()))
                {
                    self.close_overlays();
                    self.kanban_column_menu = Some(KanbanColumnMenu {
                        id,
                        x: self.cursor.x,
                        y: self.cursor.y,
                    });
                }
            }
            Message::CloseKanbanColumnMenu => {
                self.kanban_column_menu = None;
            }
            Message::StartRenameKanbanColumn => {
                if let Some(menu) = self.kanban_column_menu
                    && let Some(col) = self.workspace.kanban_column(menu.id)
                {
                    self.editing_kanban_column = Some(menu.id);
                    self.kanban_column_rename_draft = col.name().to_owned();
                    self.kanban_column_rename_error = None;
                    self.kanban_column_menu = None;
                    return iced::widget::operation::focus(KANBAN_COLUMN_RENAME_ID);
                }
            }
            Message::KanbanColumnRenameChanged(name) => {
                self.kanban_column_rename_draft = name;
                self.kanban_column_rename_error = None;
            }
            Message::SaveKanbanColumnRename => {
                if let Some(id) = self.editing_kanban_column {
                    match self
                        .workspace
                        .rename_kanban_column(id, &self.kanban_column_rename_draft)
                    {
                        Ok(()) => self.cancel_kanban_column_rename(),
                        Err(err) => {
                            self.kanban_column_rename_error =
                                Some(crate::theme::strings().kanban_column_error(err).to_owned());
                        }
                    }
                }
            }
            Message::CancelRenameKanbanColumn => {
                self.cancel_kanban_column_rename();
            }
            Message::ToggleKanbanColumnDone(id) => {
                if let Some(col) = self.workspace.kanban_column(id) {
                    let next = !col.is_done();
                    let _ = self.workspace.set_kanban_column_done(id, next);
                }
                self.kanban_column_menu = None;
            }
            Message::MoveKanbanColumn(id, delta) => {
                let _ = self.workspace.move_kanban_column(id, delta);
                self.kanban_column_menu = None;
            }
            Message::DeleteKanbanColumn(id) => {
                let _ = self.workspace.delete_kanban_column(id);
                if self.creating_kanban_column == Some(id) {
                    self.cancel_tarea_create();
                }
                if self.editing_kanban_column == Some(id) {
                    self.cancel_kanban_column_rename();
                }
                self.kanban_column_menu = None;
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
