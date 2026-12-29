//! Keyboard highlight: moving it, opening and completing what it points at.

use iced::Task;
use iced::widget::operation::{self, RelativeOffset};
use taskflow_core::{ProyectoId, TareaId, TaskBoard};
use taskflow_ui::navigation::{Direction, next_item, position_of};

use crate::app::{
    AGENDA_LIST_ID, CALENDAR_QUICK_ADD_ID, KANBAN_BOARD_ID, TASK_LIST_ID, TaskflowApp,
    kanban_column_scroll_id,
};
use crate::message::Message;

/// No widget has this id. Focusing it takes the focus away from every field,
/// so that Enter and Space reach the highlighted task.
const NOTHING_ID: &str = "nothing";

impl TaskflowApp {
    pub(crate) fn handle_navigation_message(&mut self, message: Message) -> Task<Message> {
        if self.palette.is_some() {
            return match message {
                Message::Navigate(Direction::Up) => self.step_palette(false),
                Message::Navigate(Direction::Down) => self.step_palette(true),
                Message::ActivateItem => self.handle_message(Message::PaletteRun(None)),
                _ => Task::none(),
            };
        }
        if self.settings_open || self.keyboard_is_taken() {
            return Task::none();
        }
        if self.calendar.is_open() {
            return match message {
                Message::Navigate(direction) => {
                    self.calendar.step_day(direction);
                    operation::focus(NOTHING_ID)
                }
                Message::ActivateItem => operation::focus(CALENDAR_QUICK_ADD_ID),
                _ => Task::none(),
            };
        }

        let columns = self.nav_columns();
        let current = self
            .nav_tarea
            .filter(|id| position_of(&columns, id).is_some());
        match message {
            Message::Navigate(direction) => {
                self.nav_tarea = next_item(&columns, current, direction);
                Task::batch([operation::focus(NOTHING_ID), self.reveal_nav_tarea()])
            }
            Message::ActivateItem => match current {
                Some(id) => self.handle_message(Message::OpenTaskEditor(id)),
                None => Task::none(),
            },
            Message::ToggleItem => {
                if let Some(id) = current {
                    self.toggle_nav_tarea(id, &columns);
                }
                Task::none()
            }
            _ => Task::none(),
        }
    }

    fn toggle_nav_tarea(&mut self, id: TareaId, columns: &[Vec<TareaId>]) {
        // The task is about to leave the list: keep the highlight in place.
        if self.agenda.is_open()
            && !self.agenda.show_completed()
            && self
                .workspace
                .tarea(id)
                .is_some_and(|tarea| !self.workspace.is_tarea_completed(tarea))
        {
            self.nav_tarea = [Direction::Down, Direction::Up]
                .into_iter()
                .filter_map(|direction| next_item(columns, Some(id), direction))
                .find(|next| *next != id);
        }
        let _ = self.workspace.toggle_tarea_completion_on(id, &self.today);
    }

    /// Whether something on top of the view is using the keyboard.
    fn keyboard_is_taken(&self) -> bool {
        self.open_dialog().is_some()
            || self.text_editing_active()
            || self.menu.is_some()
            || self.entorno_menu_open
            || self.entorno_item_menu.is_some()
            || self.proyecto_item_menu.is_some()
            || self.tarea_item_menu.is_some()
            || self.kanban_column_menu.is_some()
            || self.kanban_drag.dragged().is_some()
    }

    /// Project whose board is on screen.
    pub(crate) fn visible_proyecto(&self) -> Option<ProyectoId> {
        let covered = self.settings_open || self.calendar.is_open() || self.agenda.is_open();
        self.selected_proyecto.filter(|_| !covered)
    }

    pub(crate) fn archived_list_open(&self) -> bool {
        self.showing_archived.is_some() && self.showing_archived == self.visible_proyecto()
    }

    /// Tasks on screen in the order they are drawn, by column.
    fn nav_columns(&self) -> Vec<Vec<TareaId>> {
        if self.agenda.is_open() {
            let groups = self.agenda_panel().groups();
            return vec![
                groups
                    .into_iter()
                    .filter(|group| !self.agenda.is_collapsed(group.bucket))
                    .flat_map(|group| group.items)
                    .map(|item| item.tarea.id())
                    .collect(),
            ];
        }
        let Some(proyecto) = self.visible_proyecto() else {
            return Vec::new();
        };
        if self.archived_list_open() {
            let archived = self.workspace.archived_tareas_of(proyecto);
            return vec![archived.into_iter().map(|tarea| tarea.id()).collect()];
        }
        let panel = self.task_panel();
        let tareas = panel.filtered_of_selected_proyecto();
        match self.selected_board() {
            TaskBoard::Checklist => vec![tareas.into_iter().map(|tarea| tarea.id()).collect()],
            TaskBoard::Kanban => panel
                .columns_of_selected_proyecto()
                .into_iter()
                .map(|column| {
                    tareas
                        .iter()
                        .filter(|tarea| tarea.column_id() == Some(column.id()))
                        .map(|tarea| tarea.id())
                        .collect()
                })
                .collect(),
        }
    }

    /// Scrolls until the highlighted task is on screen.
    pub(crate) fn reveal_nav_tarea(&self) -> Task<Message> {
        let Some(id) = self.nav_tarea else {
            return Task::none();
        };
        if self.agenda.is_open() {
            // Headers and appointments take a row too.
            let mut rows = 0;
            let mut found = None;
            for group in self.agenda_panel().groups() {
                rows += 1;
                if self.agenda.is_collapsed(group.bucket) {
                    continue;
                }
                rows += group.citas.len();
                for item in group.items {
                    if item.tarea.id() == id {
                        found = Some(rows);
                    }
                    rows += 1;
                }
            }
            return found.map_or_else(Task::none, |row| reveal_row(AGENDA_LIST_ID, row, rows));
        }
        let columns = self.nav_columns();
        let Some((column, row)) = position_of(&columns, &id) else {
            return Task::none();
        };
        let rows = columns[column].len();
        if self.archived_list_open() || self.selected_board() == TaskBoard::Checklist {
            return reveal_row(TASK_LIST_ID, row, rows);
        }
        let across = RelativeOffset {
            x: Some(fraction(column, columns.len())),
            y: None,
        };
        Task::batch([
            operation::snap_to(KANBAN_BOARD_ID, across),
            reveal_row(kanban_column_scroll_id(column), row, rows),
        ])
    }
}

/// Position of an item as a share of the scrollable length. The first one is
/// at the start and the last one at the end, so every one stays visible.
fn fraction(index: usize, count: usize) -> f32 {
    if count > 1 {
        index as f32 / (count - 1) as f32
    } else {
        0.0
    }
}

pub(super) fn reveal_row(
    list: impl Into<iced::widget::Id>,
    row: usize,
    rows: usize,
) -> Task<Message> {
    let down = RelativeOffset {
        x: None,
        y: Some(fraction(row, rows)),
    };
    operation::snap_to(list, down)
}
