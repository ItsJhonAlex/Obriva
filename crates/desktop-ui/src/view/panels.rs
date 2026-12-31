use iced::Point;
use taskflow_core::{
    AccentColor, Cita, Entorno, EntornoId, KanbanColumnDef, KanbanColumnId, Proyecto, ProyectoId,
    Tarea, TareaId, TaskBoard, TaskFilter, Workspace, collect_tags,
};

use taskflow_ui::layout::Viewport;
use taskflow_ui::picker::Picker;

use super::palette::PalettePanel;
use crate::app::{Capture, CitaEditor, KanbanColumnMenu, TareaItemMenu, TaskEditor};
use crate::motion::Motion;

#[derive(Clone, Copy)]
pub struct EntornoPanel<'a> {
    pub entornos: &'a [Entorno],
    pub selected: Option<EntornoId>,
    pub draft_name: &'a str,
    pub draft_color: AccentColor,
    pub draft_icon: Option<&'a str>,
    pub error: Option<&'a str>,
    pub menu_open: bool,
    pub creating: bool,
    pub editing: Option<EntornoId>,
    pub edit_draft: &'a str,
    pub edit_color: AccentColor,
    pub edit_icon: Option<&'a str>,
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
    pub draft_color: AccentColor,
    pub draft_icon: Option<&'a str>,
    pub error: Option<&'a str>,
    pub creating: bool,
    pub name_input_id: &'static str,
    pub editing: Option<ProyectoId>,
    pub edit_draft: &'a str,
    pub edit_color: AccentColor,
    pub edit_icon: Option<&'a str>,
    pub edit_error: Option<&'a str>,
    pub rename_input_id: &'static str,
    pub archived_expanded: bool,
    /// Name and number of tasks of the project about to be deleted.
    pub confirm_delete: Option<(&'a str, usize)>,
}

/// Menus and the palette, which float over the whole window.
pub struct OverlayMenus<'a> {
    /// Releases to list, and whether a link could not be opened.
    pub changelog: Option<super::changelog::ChangelogPanel>,
    pub palette: Option<PalettePanel<'a>>,
    pub entorno_item: Option<(f32, f32)>,
    pub proyecto_item: Option<(f32, f32)>,
    pub proyecto_archived: bool,
    pub proyecto_menu_id: Option<taskflow_core::ProyectoId>,
    /// These two are placed by the view, which knows how tall they are.
    pub tarea_item: Option<TareaItemMenu>,
    pub kanban_column_menu: Option<KanbanColumnMenu>,
}

#[derive(Clone, Copy)]
pub struct TaskPanel<'a> {
    pub tareas: &'a [Tarea],
    pub kanban_columns: &'a [KanbanColumnDef],
    pub selected_proyecto: Option<ProyectoId>,
    pub board: TaskBoard,
    /// The archived tasks of the project replace its board.
    pub showing_archived: bool,
    /// Task the keyboard is on.
    pub highlighted: Option<TareaId>,
    pub draft_title: &'a str,
    pub error: Option<&'a str>,
    pub creating: bool,
    pub creating_column: Option<KanbanColumnId>,
    pub adding_column: bool,
    pub new_column_name: &'a str,
    pub new_column_is_done: bool,
    pub column_error: Option<&'a str>,
    pub new_column_input_id: &'static str,
    pub editing_column: Option<KanbanColumnId>,
    pub column_rename_draft: &'a str,
    pub column_rename_error: Option<&'a str>,
    pub column_rename_input_id: &'static str,
    pub title_input_id: &'static str,
    pub editing: Option<TareaId>,
    pub edit_draft: &'a str,
    pub edit_error: Option<&'a str>,
    pub rename_input_id: &'static str,
    pub dragging: Option<TareaId>,
    pub hover_column: Option<KanbanColumnId>,
    pub hover_index: Option<usize>,
    pub cursor: Point,
    pub motion: &'a Motion,
    pub viewport: Viewport,
    pub filter: &'a TaskFilter,
    pub search_input_id: &'static str,
    pub today: &'a str,
    pub task_editor: Option<&'a TaskEditor>,
    pub task_detail: Option<TareaId>,
    pub editor_title_input_id: &'static str,
    pub editor_tag_input_id: &'static str,
    pub cita_editor: Option<&'a CitaEditor>,
    pub cita_title_input_id: &'static str,
    pub cita_date_input_id: &'static str,
    pub cita_start_input_id: &'static str,
    pub cita_end_input_id: &'static str,
    pub cita_location_input_id: &'static str,
    pub capture: Option<&'a Capture>,
    /// Calendar or clock open under a field of the current dialog.
    pub picker: Option<Picker>,
    /// The open editor has unsaved changes and something wants to close it.
    pub confirm_discard: bool,
    /// The edited appointment repeats: for this date or for all of them?
    pub confirm_save_cita: bool,
    /// Appointment about to be deleted and the date it was opened on.
    pub confirm_delete_cita: Option<(&'a Cita, &'a str)>,
    pub agenda: super::agenda::AgendaPanel<'a>,
    pub calendar: super::calendar::CalendarPanel<'a>,
    pub settings_open: bool,
    pub settings: super::settings::SettingsPanel<'a>,
}

impl<'a> TaskPanel<'a> {
    pub fn workspace(self) -> &'a Workspace {
        self.agenda.workspace
    }

    /// Tasks of the project on its current board, without the archived ones.
    pub fn of_selected_proyecto(self) -> Vec<&'a Tarea> {
        let Some(proyecto_id) = self.selected_proyecto else {
            return Vec::new();
        };

        self.workspace().tareas_of_board(proyecto_id, self.board)
    }

    pub fn columns_of_selected_proyecto(self) -> Vec<&'a KanbanColumnDef> {
        let Some(proyecto_id) = self.selected_proyecto else {
            return Vec::new();
        };
        let mut cols: Vec<&'a KanbanColumnDef> = self
            .kanban_columns
            .iter()
            .filter(|col| col.proyecto_id() == proyecto_id)
            .collect();
        cols.sort_by_key(|col| (col.position(), col.id().get()));
        cols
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
    pub fn selected_entorno(self) -> Option<&'a Entorno> {
        self.selected
            .and_then(|id| self.entornos.iter().find(|entorno| entorno.id() == id))
    }

    pub fn current_name(self) -> String {
        self.selected_entorno()
            .map(|entorno| entorno.name().to_owned())
            .unwrap_or_else(|| crate::theme::strings().no_entorno().to_owned())
    }
}
