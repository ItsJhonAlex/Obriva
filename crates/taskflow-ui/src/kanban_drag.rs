use taskflow_core::{KanbanColumnId, TareaId};

#[derive(Debug, Default, Clone)]
pub struct KanbanDrag {
    tarea: Option<TareaId>,
    hover: Option<KanbanColumnId>,
}

impl KanbanDrag {
    pub fn start(&mut self, id: TareaId) {
        self.tarea = Some(id);
    }

    pub fn hover(&mut self, column: Option<KanbanColumnId>) {
        self.hover = column;
    }

    pub fn leave(&mut self, column: KanbanColumnId) {
        if self.hover == Some(column) {
            self.hover = None;
        }
    }

    pub fn finish(&mut self) -> Option<(TareaId, KanbanColumnId)> {
        let result = self.tarea.zip(self.hover);
        self.tarea = None;
        result
    }

    pub fn cancel(&mut self) {
        self.tarea = None;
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

        assert_eq!(drag.finish(), Some((id, doing)));
        assert!(drag.dragged().is_none());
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
