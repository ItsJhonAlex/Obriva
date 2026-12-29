//! Scrolls the board and its columns while a card is held near an edge.

use std::time::Instant;

use iced::widget::operation::{self, AbsoluteOffset};
use iced::{Point, Rectangle, Task};
use taskflow_core::KanbanColumnId;
use taskflow_ui::edge_scroll::speed;

use crate::app::{KANBAN_BOARD_ID, TaskflowApp, kanban_column_scroll_id};
use crate::message::Message;

/// Pointer movement that tells a drag from a click.
const DRAG_THRESHOLD: f32 = 6.0;
/// Longest step, so a slow frame does not jump.
const MAX_STEP_SECONDS: f32 = 0.05;

/// What scrolling needs to know about the board and the current drag.
#[derive(Debug, Default)]
pub(crate) struct KanbanScroll {
    /// Areas that can scroll, as last reported. Columns go by position, like
    /// the widgets that report them; they do not report again if nothing
    /// changed, so these are never cleared.
    board: Option<Rectangle>,
    columns: Vec<Option<Rectangle>>,
    /// Last column under the pointer, kept when it goes past its end.
    column: Option<KanbanColumnId>,
    start: Point,
    moved: bool,
    last_frame: Option<Instant>,
}

impl KanbanScroll {
    pub(crate) fn set_area(&mut self, column: Option<usize>, area: Rectangle) {
        match column {
            None => self.board = Some(area),
            Some(index) => {
                if self.columns.len() <= index {
                    self.columns.resize(index + 1, None);
                }
                self.columns[index] = Some(area);
            }
        }
    }

    pub(crate) fn begin(&mut self, cursor: Point) {
        self.start = cursor;
        self.moved = false;
        self.column = None;
        self.last_frame = None;
    }

    pub(crate) fn hover(&mut self, column: KanbanColumnId) {
        self.column = Some(column);
    }

    /// Seconds since the previous frame of this drag.
    fn step(&mut self, now: Instant) -> f32 {
        let elapsed = self
            .last_frame
            .map_or(0.0, |last| now.duration_since(last).as_secs_f32());
        self.last_frame = Some(now);
        elapsed.min(MAX_STEP_SECONDS)
    }
}

impl TaskflowApp {
    /// Runs on every frame of a drag.
    pub(crate) fn scroll_while_dragging(&mut self, now: Instant) -> Task<Message> {
        if self.kanban_drag.dragged().is_none() {
            return Task::none();
        }
        let cursor = self.cursor;
        let seconds = self.kanban_scroll.step(now);
        self.kanban_scroll.moved |= cursor.distance(self.kanban_scroll.start) > DRAG_THRESHOLD;
        if !self.kanban_scroll.moved {
            return Task::none();
        }

        let mut tasks = Vec::new();
        if let Some(area) = self.kanban_scroll.board {
            let x = speed(cursor.x, area.x, area.x + area.width) * seconds;
            if x != 0.0 {
                tasks.push(operation::scroll_by(
                    KANBAN_BOARD_ID,
                    AbsoluteOffset { x, y: 0.0 },
                ));
            }
        }
        if let Some(index) = self.kanban_scroll.column.and_then(|id| {
            let proyecto = self.selected_proyecto?;
            let columns = self.workspace.kanban_columns_of(proyecto);
            columns.iter().position(|column| column.id() == id)
        }) && let Some(area) = self.kanban_scroll.columns.get(index).copied().flatten()
        {
            let y = speed(cursor.y, area.y, area.y + area.height) * seconds;
            if y != 0.0 {
                tasks.push(operation::scroll_by(
                    kanban_column_scroll_id(index),
                    AbsoluteOffset { x: 0.0, y },
                ));
            }
        }
        Task::batch(tasks)
    }
}
