//! What the user is working on, which a change from an assistant must leave
//! alone.

use taskflow_core::{ProyectoId, Workspace};
use taskflow_ops::{Operation, Target};

/// Items that are open in an editor, being renamed or being dragged.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct InUse {
    /// No change may touch these.
    edited: Vec<Target>,
    /// Where something new is going. They may change, but not disappear.
    containers: Vec<Target>,
    /// Project on whose board the user is typing or dragging.
    board: Option<ProyectoId>,
}

impl InUse {
    pub fn edit(&mut self, target: Target) {
        self.edited.push(target);
    }

    pub fn keep(&mut self, target: Target) {
        self.containers.push(target);
    }

    /// The user is working on the board of `project`.
    pub fn keep_board(&mut self, project: ProyectoId) {
        self.containers.push(Target::Project(project));
        self.board = Some(project);
    }

    /// The first item in use that `operation` would disturb by turning
    /// `before` into `after`.
    pub fn conflict(
        &self,
        operation: &Operation,
        before: &Workspace,
        after: &Workspace,
    ) -> Option<Target> {
        if self.edited.is_empty() && self.containers.is_empty() {
            return None;
        }
        let touched = operation.targets(before);
        if let Some(target) = self.edited.iter().find(|target| touched.contains(target)) {
            return Some(*target);
        }
        if let Some(target) = self
            .containers
            .iter()
            .find(|target| target.exists_in(before) && !target.exists_in(after))
        {
            return Some(*target);
        }
        let board = |ws: &Workspace, id| ws.proyecto(id).map(|project| project.board());
        self.board
            .filter(|id| board(before, *id) != board(after, *id))
            .map(Target::Project)
    }
}

#[cfg(test)]
mod tests {
    use taskflow_core::{EntornoId, TareaId, TaskBoard};
    use taskflow_ops::{Board, DeleteTask, Outcome, UpdateProject, UpdateTask, execute};

    use super::*;

    fn fixture() -> (Workspace, EntornoId, ProyectoId, TareaId, TareaId) {
        let mut ws = Workspace::new();
        let space = ws.create_entorno("Home").unwrap();
        let project = ws.create_proyecto(space, "Chores").unwrap();
        let one = ws.create_tarea(project, "One").unwrap();
        let two = ws.create_tarea(project, "Two").unwrap();
        (ws, space, project, one, two)
    }

    fn rename(id: TareaId) -> Operation {
        Operation::UpdateTask(UpdateTask {
            task_id: id.get(),
            title: Some("Renamed".to_owned()),
            notes: None,
            priority: None,
            due_date: None,
            tags: None,
            recurrence: None,
            archived: None,
        })
    }

    fn project_change(id: ProyectoId, board: Option<Board>) -> Operation {
        Operation::UpdateProject(UpdateProject {
            project_id: id.get(),
            name: Some("Renamed".to_owned()),
            board,
            color: None,
            icon: None,
            archived: None,
        })
    }

    fn check(in_use: &InUse, ws: &Workspace, operation: &Operation) -> Option<Target> {
        let Outcome::Changed { workspace, .. } = execute(ws, operation, "2026-12-30").unwrap()
        else {
            panic!("the operation should change something");
        };
        in_use.conflict(operation, ws, &workspace)
    }

    #[test]
    fn only_the_edited_item_is_protected() {
        let (ws, _, _, one, two) = fixture();
        let mut in_use = InUse::default();
        assert_eq!(check(&in_use, &ws, &rename(one)), None);

        in_use.edit(Target::Task(one));
        assert_eq!(check(&in_use, &ws, &rename(one)), Some(Target::Task(one)));
        assert_eq!(check(&in_use, &ws, &rename(two)), None);
    }

    #[test]
    fn a_container_can_change_but_not_disappear() {
        let (ws, space, project, one, _) = fixture();
        let mut in_use = InUse::default();
        in_use.keep(Target::Space(space));
        in_use.keep(Target::Task(one));
        assert_eq!(check(&in_use, &ws, &project_change(project, None)), None);
        assert_eq!(check(&in_use, &ws, &rename(one)), None);
        let delete = Operation::DeleteTask(DeleteTask { task_id: one.get() });
        assert_eq!(check(&in_use, &ws, &delete), Some(Target::Task(one)));
    }

    #[test]
    fn the_board_in_use_is_not_switched() {
        let (ws, _, project, _, _) = fixture();
        let mut in_use = InUse::default();
        in_use.keep_board(project);
        assert_eq!(check(&in_use, &ws, &project_change(project, None)), None);
        assert_eq!(ws.proyecto(project).unwrap().board(), TaskBoard::Checklist);
        assert_eq!(
            check(&in_use, &ws, &project_change(project, Some(Board::Kanban))),
            Some(Target::Project(project))
        );
    }
}
