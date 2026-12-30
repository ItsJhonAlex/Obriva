//! What an operation touches, so the app can refuse to change something the
//! user has open in an editor.

use taskflow_core::{CitaId, EntornoId, KanbanColumnId, ProyectoId, TareaId, Workspace};

use crate::query::cards_of;
use crate::request::Operation;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Target {
    Space(EntornoId),
    Project(ProyectoId),
    Column(KanbanColumnId),
    Task(TareaId),
    Appointment(CitaId),
}

impl Operation {
    /// Existing items that would change, with everything inside the ones that
    /// would be deleted. Queries and new items touch nothing.
    pub fn targets(&self, ws: &Workspace) -> Vec<Target> {
        let task = |id: u64| vec![Target::Task(TareaId::new(id))];
        match self {
            Self::GetOverview
            | Self::ListTasks(_)
            | Self::GetTask(_)
            | Self::ListAppointments(_)
            | Self::Search(_)
            | Self::CreateSpace(_)
            | Self::CreateProject(_)
            | Self::CreateColumn(_)
            | Self::CreateTask(_)
            | Self::CreateAppointment(_) => Vec::new(),

            Self::UpdateSpace(r) => vec![Target::Space(EntornoId::new(r.space_id))],
            Self::DeleteSpace(r) => {
                let id = EntornoId::new(r.space_id);
                let mut targets = vec![Target::Space(id)];
                for project in ws.proyectos_of(id) {
                    targets.extend(inside_project(ws, project.id()));
                }
                let appointments = ws.citas_of_entorno(id);
                targets.extend(
                    appointments
                        .iter()
                        .map(|cita| Target::Appointment(cita.id())),
                );
                targets
            }
            Self::UpdateProject(r) => vec![Target::Project(ProyectoId::new(r.project_id))],
            Self::DeleteProject(r) => inside_project(ws, ProyectoId::new(r.project_id)),
            Self::UpdateColumn(r) => {
                let id = KanbanColumnId::new(r.column_id);
                let mut targets = vec![Target::Column(id)];
                // It completes or reopens the cards.
                if r.done.is_some() {
                    targets.extend(cards_of(ws, id).map(|task| Target::Task(task.id())));
                }
                targets
            }
            Self::DeleteColumn(r) => {
                let id = KanbanColumnId::new(r.column_id);
                let mut targets = vec![Target::Column(id)];
                targets.extend(cards_of(ws, id).map(|task| Target::Task(task.id())));
                targets
            }

            Self::UpdateTask(r) => task(r.task_id),
            Self::CompleteTask(r) => task(r.task_id),
            Self::MoveTask(r) => task(r.task_id),
            Self::DeleteTask(r) => task(r.task_id),
            Self::AddSubtask(r) => task(r.task_id),
            Self::UpdateSubtask(r) => task(r.task_id),
            Self::DeleteSubtask(r) => task(r.task_id),

            Self::UpdateAppointment(r) => {
                vec![Target::Appointment(CitaId::new(r.appointment_id))]
            }
            Self::DeleteAppointment(r) => {
                vec![Target::Appointment(CitaId::new(r.appointment_id))]
            }
        }
    }
}

/// Its appointments count too: they are kept, but lose their project.
fn inside_project(ws: &Workspace, id: ProyectoId) -> Vec<Target> {
    let columns = ws.kanban_columns_of(id);
    let tasks = ws.tareas_of(id);
    let appointments = ws
        .citas()
        .iter()
        .filter(|cita| cita.proyecto_id() == Some(id));
    let mut targets = vec![Target::Project(id)];
    targets.extend(columns.iter().map(|column| Target::Column(column.id())));
    targets.extend(tasks.iter().map(|task| Target::Task(task.id())));
    targets.extend(appointments.map(|cita| Target::Appointment(cita.id())));
    targets
}
