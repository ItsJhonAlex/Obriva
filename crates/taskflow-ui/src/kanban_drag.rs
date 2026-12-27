use taskflow_core::{KanbanColumn, TareaId};

#[derive(Debug, Default, Clone)]
pub struct KanbanDrag {
    tarea: Option<TareaId>,
    hover: Option<KanbanColumn>,
}

impl KanbanDrag {
    pub fn start(&mut self, id: TareaId) {
        self.tarea = Some(id);
    }

    pub fn hover(&mut self, column: Option<KanbanColumn>) {
        self.hover = column;
    }

    pub fn leave(&mut self, column: KanbanColumn) {
        if self.hover == Some(column) {
            self.hover = None;
        }
    }

    pub fn finish(&mut self) -> Option<(TareaId, KanbanColumn)> {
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

    pub fn hovered(&self) -> Option<KanbanColumn> {
        self.hover
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use taskflow_core::{KanbanColumn, Workspace};

    fn sample_id() -> TareaId {
        let mut workspace = Workspace::new();
        let entorno = workspace.create_entorno("Casa").unwrap();
        let proyecto = workspace.create_proyecto(entorno, "Tablero").unwrap();
        workspace
            .create_kanban_tarea(proyecto, "Mover tarjeta", KanbanColumn::Todo)
            .unwrap()
    }

    #[test]
    fn dropping_on_a_hovered_column_returns_the_dragged_card() {
        let id = sample_id();
        let mut drag = KanbanDrag::default();

        drag.start(id);
        drag.hover(Some(KanbanColumn::Doing));

        assert_eq!(drag.finish(), Some((id, KanbanColumn::Doing)));
        assert!(drag.dragged().is_none());
    }

    #[test]
    fn dropping_without_a_hovered_column_cancels_the_drag() {
        let id = sample_id();
        let mut drag = KanbanDrag::default();

        drag.start(id);

        assert_eq!(drag.finish(), None);
        assert!(drag.dragged().is_none());
    }

    #[test]
    fn leaving_the_hovered_column_clears_only_that_column() {
        let mut drag = KanbanDrag::default();
        drag.hover(Some(KanbanColumn::Todo));
        drag.leave(KanbanColumn::Doing);
        assert_eq!(drag.hovered(), Some(KanbanColumn::Todo));

        drag.leave(KanbanColumn::Todo);
        assert_eq!(drag.hovered(), None);
    }
}
