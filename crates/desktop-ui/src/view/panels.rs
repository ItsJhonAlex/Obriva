use iced::Point;
use taskflow_core::{
    Entorno, EntornoId, KanbanColumn, Proyecto, ProyectoId, Tarea, TareaId, TaskBoard, TaskFilter,
    collect_tags,
};

use crate::app::TaskEditor;

#[derive(Clone, Copy)]
pub struct EntornoPanel<'a> {
    pub entornos: &'a [Entorno],
    pub selected: Option<EntornoId>,
    pub draft_name: &'a str,
    pub error: Option<&'a str>,
    pub menu_open: bool,
    pub creating: bool,
    pub editing: Option<EntornoId>,
    pub edit_draft: &'a str,
    pub edit_error: Option<&'a str>,
    pub rename_input_id: &'static str,
    pub name_input_id: &'static str,
    pub confirm_delete: Option<(&'a str, usize)>,
}

#[derive(Clone, Copy)]
pub struct ProjectPanel<'a> {
    pub proyectos: &'a [Proyecto],
    pub selected_entorno: Option<EntornoId>,
    pub selected: Option<ProyectoId>,
    pub draft_name: &'a str,
    pub error: Option<&'a str>,
    pub creating: bool,
    pub name_input_id: &'static str,
    pub editing: Option<ProyectoId>,
    pub edit_draft: &'a str,
    pub edit_error: Option<&'a str>,
    pub rename_input_id: &'static str,
}

#[derive(Clone, Copy)]
pub struct OverlayMenus {
    pub entorno_item: Option<(f32, f32)>,
    pub proyecto_item: Option<(f32, f32)>,
    pub tarea_item: Option<(f32, f32)>,
    pub tarea_kanban_column: Option<KanbanColumn>,
}

#[derive(Clone, Copy)]
pub struct TaskPanel<'a> {
    pub tareas: &'a [Tarea],
    pub selected_proyecto: Option<ProyectoId>,
    pub board: TaskBoard,
    pub draft_title: &'a str,
    pub error: Option<&'a str>,
    pub creating: bool,
    pub creating_column: Option<KanbanColumn>,
    pub title_input_id: &'static str,
    pub editing: Option<TareaId>,
    pub edit_draft: &'a str,
    pub edit_error: Option<&'a str>,
    pub rename_input_id: &'static str,
    pub dragging: Option<TareaId>,
    pub hover_column: Option<KanbanColumn>,
    pub cursor: Point,
    pub filter: &'a TaskFilter,
    pub search_input_id: &'static str,
    pub today: &'a str,
    pub task_editor: Option<&'a TaskEditor>,
    pub editor_title_input_id: &'static str,
    pub editor_tag_input_id: &'static str,
    pub agenda: super::agenda::AgendaPanel<'a>,
}

impl<'a> TaskPanel<'a> {
    pub fn of_selected_proyecto(self) -> Vec<&'a Tarea> {
        let Some(proyecto_id) = self.selected_proyecto else {
            return Vec::new();
        };

        self.tareas
            .iter()
            .filter(|tarea| tarea.proyecto_id() == proyecto_id && tarea.board() == self.board)
            .collect()
    }

    pub fn filtered_of_selected_proyecto(self) -> Vec<&'a Tarea> {
        self.of_selected_proyecto()
            .into_iter()
            .filter(|tarea| self.filter.matches(tarea, self.today))
            .collect()
    }

    pub fn available_tags(self) -> Vec<String> {
        let all = self.of_selected_proyecto();
        collect_tags(&all)
    }
}

impl<'a> ProjectPanel<'a> {
    pub fn of_selected_entorno(self) -> Vec<&'a Proyecto> {
        let Some(entorno_id) = self.selected_entorno else {
            return Vec::new();
        };

        self.proyectos
            .iter()
            .filter(|proyecto| proyecto.entorno_id() == entorno_id)
            .collect()
    }

    pub fn selected_proyecto(self) -> Option<&'a Proyecto> {
        self.selected
            .and_then(|id| self.proyectos.iter().find(|proyecto| proyecto.id() == id))
    }
}

impl<'a> EntornoPanel<'a> {
    pub fn current_name(self) -> String {
        self.selected
            .and_then(|id| self.entornos.iter().find(|entorno| entorno.id() == id))
            .map(|entorno| entorno.name().to_owned())
            .unwrap_or_else(|| crate::theme::strings().no_entorno().to_owned())
    }
}
