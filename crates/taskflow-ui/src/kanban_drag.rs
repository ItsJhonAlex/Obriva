use taskflow_core::{KanbanColumnId, TareaId};

#[derive(Debug, Default, Clone)]
pub struct KanbanDrag {
    tarea: Option<TareaId>,
    hover: Option<KanbanColumnId>,
    index: Option<usize>,
}

impl KanbanDrag {
    pub fn start(&mut self, id: TareaId) {
        self.tarea = Some(id);
    }

    pub fn hover(&mut self, column: Option<KanbanColumnId>) {
        if self.hover != column {
            self.index = None;
        }
        self.hover = column;
        if column.is_none() {
            self.index = None;
        }
    }

    pub fn leave(&mut self, column: KanbanColumnId) {
        if self.hover == Some(column) {
            self.hover = None;
            self.index = None;
        }
    }

    pub fn hover_slot(&mut self, column: KanbanColumnId, index: usize) {
        self.hover = Some(column);
        self.index = Some(index);
    }

    pub fn insert_index(&self) -> Option<usize> {
        self.index
    }

    pub fn finish(&mut self) -> Option<(TareaId, KanbanColumnId, Option<usize>)> {
        let result = self
            .tarea
            .zip(self.hover)
            .map(|(id, column)| (id, column, self.index));
        self.tarea = None;
        self.hover = None;
        self.index = None;
        result
    }

    pub fn cancel(&mut self) {
        self.tarea = None;
        self.hover = None;
        self.index = None;
    }

    pub fn dragged(&self) -> Option<TareaId> {
        self.tarea
    }

    pub fn hovered(&self) -> Option<KanbanColumnId> {
        self.hover
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use taskflow_core::{KanbanColumn, Workspace};

    fn sample_id() -> (TareaId, KanbanColumnId, KanbanColumnId) {
        let mut workspace = Workspace::new();
        let entorno = workspace.create_entorno("Casa").unwrap();
        let proyecto = workspace.create_proyecto(entorno, "Tablero").unwrap();
        let cols = workspace.kanban_columns_of(proyecto);
        let todo = cols[0].id();
        let doing = cols[1].id();
        let tarea = workspace
            .create_kanban_tarea(proyecto, "Mover tarjeta", KanbanColumn::Todo)
            .unwrap();
        (tarea, todo, doing)
    }

    #[test]
    fn dropping_on_a_hovered_column_returns_the_dragged_card() {
        let (id, _, doing) = sample_id();
        let mut drag = KanbanDrag::default();

        drag.start(id);
        drag.hover(Some(doing));

        assert_eq!(drag.finish(), Some((id, doing, None)));
        assert!(drag.dragged().is_none());
    }

    #[test]
    fn dropping_on_a_slot_keeps_the_insert_index() {
        let (id, _, doing) = sample_id();
        let mut drag = KanbanDrag::default();

        drag.start(id);
        drag.hover_slot(doing, 0);

        assert_eq!(drag.finish(), Some((id, doing, Some(0))));
        assert!(drag.dragged().is_none());
        assert_eq!(drag.insert_index(), None);
    }

    #[test]
    fn dropping_without_a_hovered_column_cancels_the_drag() {
        let (id, _, _) = sample_id();
        let mut drag = KanbanDrag::default();

        drag.start(id);

        assert_eq!(drag.finish(), None);
        assert!(drag.dragged().is_none());
    }

    #[test]
    fn leaving_the_hovered_column_clears_only_that_column() {
        let (_, todo, doing) = sample_id();
        let mut drag = KanbanDrag::default();
        drag.hover(Some(todo));
        drag.leave(doing);
        assert_eq!(drag.hovered(), Some(todo));

        drag.leave(todo);
        assert_eq!(drag.hovered(), None);
    }
}
