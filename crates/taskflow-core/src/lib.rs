mod agenda;
mod calendar;
mod cita;
mod date;
mod entorno;
mod filter;
mod kanban;
mod proyecto;
mod reminder;
mod search;
mod style;
mod tarea;
mod workspace;

pub use agenda::{
    AgendaBucket, AgendaCita, AgendaCounts, AgendaGroup, AgendaItem, AgendaScope, agenda_bucket,
    tarea_is_completed,
};
pub use calendar::{CalendarCell, CalendarCita, CalendarMonth, CalendarTask};
pub use cita::{Cita, CitaDetails, CitaError, CitaId, CitaSchedule, TimeOfDay};
pub use date::{
    DueStatus, add_days, add_months_clamped, add_months_on_day, classify_due_date, format_iso_date,
    is_valid_iso_date, local_now, local_now_seconds, minute_stamp, month_length, parse_iso_date,
    today_iso,
    weekday_from_ymd,
};
pub use entorno::{CreateEntornoError, DeleteEntornoError, Entorno, EntornoId};
pub use filter::{DueFilter, TaskFilter, collect_tags};
pub use kanban::{
    DEFAULT_KANBAN_COLUMNS, KanbanColumnDef, KanbanColumnError, KanbanColumnId,
};
pub use proyecto::{CreateProyectoError, DeleteProyectoError, Proyecto, ProyectoId};
pub use reminder::{CitaReminder, MAX_REMINDER_MINUTES};
pub use search::{SearchHit, SearchTarget, fold_text, match_rank};
pub use style::{AccentColor, PRESET_ICONS, normalize_icon};
pub use tarea::{
    ArchiveTareaError, CreateTareaError, DeleteTareaError, KanbanColumn, MoveTareaError, Priority, Recurrence,
    RecurrenceUnit, Subtarea, SubtareaError, SubtareaId, Tarea, TareaDetails, TareaId, TaskBoard,
    ToggleTareaError, UpdateTareaError, normalize_tags,
};
pub use workspace::Workspace;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creates_an_entorno_with_a_trimmed_name() {
        let mut workspace = Workspace::new();

        let id = workspace
            .create_entorno("  Personal  ")
            .expect("valid name should create an entorno");

        let entorno = workspace.entorno(id).expect("created entorno should exist");
        assert_eq!(entorno.id(), id);
        assert_eq!(entorno.name(), "Personal");
        assert_eq!(workspace.entornos().len(), 1);
    }

    #[test]
    fn rejects_blank_entorno_names() {
        let mut workspace = Workspace::new();

        let error = workspace
            .create_entorno("   ")
            .expect_err("blank names must be rejected");

        assert_eq!(error, CreateEntornoError::EmptyName);
        assert!(workspace.entornos().is_empty());
    }

    #[test]
    fn rejects_duplicate_entorno_names_ignoring_case() {
        let mut workspace = Workspace::new();
        workspace
            .create_entorno("Trabajo")
            .expect("first entorno should be created");

        let error = workspace
            .create_entorno("trabajo")
            .expect_err("duplicate names must be rejected");

        assert_eq!(error, CreateEntornoError::DuplicateName);
        assert_eq!(workspace.entornos().len(), 1);
    }

    #[test]
    fn rejects_duplicate_entorno_names_ignoring_unicode_case() {
        let mut workspace = Workspace::new();
        workspace
            .create_entorno("Área")
            .expect("first entorno should be created");

        let error = workspace
            .create_entorno("área")
            .expect_err("unicode case-insensitive duplicates must be rejected");

        assert_eq!(error, CreateEntornoError::DuplicateName);
        assert_eq!(workspace.entornos().len(), 1);
    }

    #[test]
    fn assigns_incremental_ids() {
        let mut workspace = Workspace::new();

        let first = workspace.create_entorno("Personal").unwrap();
        let second = workspace.create_entorno("Pareja").unwrap();

        assert_ne!(first, second);
        assert_eq!(workspace.entornos()[0].name(), "Personal");
        assert_eq!(workspace.entornos()[1].name(), "Pareja");
    }

    #[test]
    fn renames_an_entorno_with_a_trimmed_name() {
        let mut workspace = Workspace::new();
        let id = workspace.create_entorno("Personal").unwrap();

        workspace
            .rename_entorno(id, "  Casa  ")
            .expect("valid rename should succeed");

        assert_eq!(workspace.entorno(id).unwrap().name(), "Casa");
    }

    #[test]
    fn rejects_blank_rename() {
        let mut workspace = Workspace::new();
        let id = workspace.create_entorno("Personal").unwrap();

        let error = workspace
            .rename_entorno(id, "   ")
            .expect_err("blank rename must be rejected");

        assert_eq!(error, CreateEntornoError::EmptyName);
        assert_eq!(workspace.entorno(id).unwrap().name(), "Personal");
    }

    #[test]
    fn rejects_duplicate_rename_ignoring_case() {
        let mut workspace = Workspace::new();
        let personal = workspace.create_entorno("Personal").unwrap();
        workspace.create_entorno("Trabajo").unwrap();

        let error = workspace
            .rename_entorno(personal, "trabajo")
            .expect_err("duplicate rename must be rejected");

        assert_eq!(error, CreateEntornoError::DuplicateName);
        assert_eq!(workspace.entorno(personal).unwrap().name(), "Personal");
    }

    #[test]
    fn allows_renaming_an_entorno_to_the_same_name_with_different_case() {
        let mut workspace = Workspace::new();
        let id = workspace.create_entorno("Personal").unwrap();

        workspace
            .rename_entorno(id, "personal")
            .expect("same entorno can change casing");

        assert_eq!(workspace.entorno(id).unwrap().name(), "personal");
    }

    #[test]
    fn allows_renaming_an_entorno_to_the_same_name_with_different_unicode_case() {
        let mut workspace = Workspace::new();
        let id = workspace.create_entorno("Área").unwrap();

        workspace
            .rename_entorno(id, "área")
            .expect("same entorno can change unicode casing");

        assert_eq!(workspace.entorno(id).unwrap().name(), "área");
    }

    #[test]
    fn rejects_duplicate_entorno_rename_ignoring_unicode_case() {
        let mut workspace = Workspace::new();
        workspace.create_entorno("Área").unwrap();
        let trabajo = workspace.create_entorno("Trabajo").unwrap();

        let error = workspace
            .rename_entorno(trabajo, "área")
            .expect_err("unicode duplicate rename must be rejected");

        assert_eq!(error, CreateEntornoError::DuplicateName);
        assert_eq!(workspace.entorno(trabajo).unwrap().name(), "Trabajo");
    }

    #[test]
    fn deletes_an_entorno() {
        let mut workspace = Workspace::new();
        let personal = workspace.create_entorno("Personal").unwrap();
        let trabajo = workspace.create_entorno("Trabajo").unwrap();

        workspace
            .delete_entorno(personal)
            .expect("existing entorno should be deleted");

        assert!(workspace.entorno(personal).is_none());
        assert_eq!(workspace.entornos().len(), 1);
        assert_eq!(workspace.entorno(trabajo).unwrap().name(), "Trabajo");
    }

    #[test]
    fn creates_a_proyecto_with_a_trimmed_name() {
        let mut workspace = Workspace::new();
        let entorno = workspace.create_entorno("Personal").unwrap();

        let id = workspace
            .create_proyecto(entorno, "  Casa  ")
            .expect("valid name should create a proyecto");

        let proyecto = workspace
            .proyecto(id)
            .expect("created proyecto should exist");
        assert_eq!(proyecto.id(), id);
        assert_eq!(proyecto.entorno_id(), entorno);
        assert_eq!(proyecto.name(), "Casa");
        assert_eq!(workspace.proyectos_of(entorno).len(), 1);
    }

    #[test]
    fn rejects_blank_proyecto_names() {
        let mut workspace = Workspace::new();
        let entorno = workspace.create_entorno("Personal").unwrap();

        let error = workspace
            .create_proyecto(entorno, "   ")
            .expect_err("blank names must be rejected");

        assert_eq!(error, CreateProyectoError::EmptyName);
        assert!(workspace.proyectos_of(entorno).is_empty());
    }

    #[test]
    fn rejects_duplicate_proyecto_names_in_the_same_entorno() {
        let mut workspace = Workspace::new();
        let entorno = workspace.create_entorno("Personal").unwrap();
        workspace
            .create_proyecto(entorno, "Casa")
            .expect("first proyecto should be created");

        let error = workspace
            .create_proyecto(entorno, "casa")
            .expect_err("duplicate names in the same entorno must be rejected");

        assert_eq!(error, CreateProyectoError::DuplicateName);
        assert_eq!(workspace.proyectos_of(entorno).len(), 1);
    }

    #[test]
    fn rejects_duplicate_proyecto_names_ignoring_unicode_case() {
        let mut workspace = Workspace::new();
        let entorno = workspace.create_entorno("Personal").unwrap();
        workspace
            .create_proyecto(entorno, "Área")
            .expect("first proyecto should be created");

        let error = workspace
            .create_proyecto(entorno, "área")
            .expect_err("unicode case-insensitive duplicates must be rejected");

        assert_eq!(error, CreateProyectoError::DuplicateName);
        assert_eq!(workspace.proyectos_of(entorno).len(), 1);
    }

    #[test]
    fn allows_the_same_proyecto_name_in_different_entornos() {
        let mut workspace = Workspace::new();
        let personal = workspace.create_entorno("Personal").unwrap();
        let trabajo = workspace.create_entorno("Trabajo").unwrap();

        workspace.create_proyecto(personal, "Casa").unwrap();
        workspace
            .create_proyecto(trabajo, "Casa")
            .expect("the same name can exist in another entorno");

        assert_eq!(workspace.proyectos_of(personal).len(), 1);
        assert_eq!(workspace.proyectos_of(trabajo).len(), 1);
    }

    #[test]
    fn rejects_creating_a_proyecto_in_a_missing_entorno() {
        let mut workspace = Workspace::new();
        let missing = workspace.create_entorno("Personal").unwrap();
        workspace.delete_entorno(missing).unwrap();

        let error = workspace
            .create_proyecto(missing, "Casa")
            .expect_err("missing entorno must be rejected");

        assert_eq!(error, CreateProyectoError::EntornoNotFound);
    }

    #[test]
    fn deleting_an_entorno_removes_its_proyectos() {
        let mut workspace = Workspace::new();
        let personal = workspace.create_entorno("Personal").unwrap();
        let trabajo = workspace.create_entorno("Trabajo").unwrap();
        let casa = workspace.create_proyecto(personal, "Casa").unwrap();
        workspace.create_proyecto(trabajo, "Oficina").unwrap();

        workspace.delete_entorno(personal).unwrap();

        assert!(workspace.proyecto(casa).is_none());
        assert!(workspace.proyectos_of(personal).is_empty());
        assert_eq!(workspace.proyectos_of(trabajo).len(), 1);
    }

    #[test]
    fn renames_a_proyecto_with_a_trimmed_name() {
        let mut workspace = Workspace::new();
        let entorno = workspace.create_entorno("Personal").unwrap();
        let id = workspace.create_proyecto(entorno, "Casa").unwrap();

        workspace
            .rename_proyecto(id, "  Oficina  ")
            .expect("valid rename should succeed");

        assert_eq!(workspace.proyecto(id).unwrap().name(), "Oficina");
    }

    #[test]
    fn rejects_blank_proyecto_rename() {
        let mut workspace = Workspace::new();
        let entorno = workspace.create_entorno("Personal").unwrap();
        let id = workspace.create_proyecto(entorno, "Casa").unwrap();

        let error = workspace
            .rename_proyecto(id, "   ")
            .expect_err("blank rename must be rejected");

        assert_eq!(error, CreateProyectoError::EmptyName);
        assert_eq!(workspace.proyecto(id).unwrap().name(), "Casa");
    }

    #[test]
    fn rejects_duplicate_proyecto_rename_in_the_same_entorno() {
        let mut workspace = Workspace::new();
        let entorno = workspace.create_entorno("Personal").unwrap();
        let casa = workspace.create_proyecto(entorno, "Casa").unwrap();
        workspace.create_proyecto(entorno, "Oficina").unwrap();

        let error = workspace
            .rename_proyecto(casa, "oficina")
            .expect_err("duplicate rename must be rejected");

        assert_eq!(error, CreateProyectoError::DuplicateName);
        assert_eq!(workspace.proyecto(casa).unwrap().name(), "Casa");
    }

    #[test]
    fn allows_renaming_a_proyecto_to_the_same_name_with_different_case() {
        let mut workspace = Workspace::new();
        let entorno = workspace.create_entorno("Personal").unwrap();
        let id = workspace.create_proyecto(entorno, "Casa").unwrap();

        workspace
            .rename_proyecto(id, "casa")
            .expect("same proyecto can change casing");

        assert_eq!(workspace.proyecto(id).unwrap().name(), "casa");
    }

    #[test]
    fn allows_renaming_a_proyecto_to_the_same_name_with_different_unicode_case() {
        let mut workspace = Workspace::new();
        let entorno = workspace.create_entorno("Personal").unwrap();
        let id = workspace.create_proyecto(entorno, "Área").unwrap();

        workspace
            .rename_proyecto(id, "área")
            .expect("same proyecto can change unicode casing");

        assert_eq!(workspace.proyecto(id).unwrap().name(), "área");
    }

    #[test]
    fn rejects_duplicate_proyecto_rename_ignoring_unicode_case() {
        let mut workspace = Workspace::new();
        let entorno = workspace.create_entorno("Personal").unwrap();
        workspace.create_proyecto(entorno, "Área").unwrap();
        let oficina = workspace.create_proyecto(entorno, "Oficina").unwrap();

        let error = workspace
            .rename_proyecto(oficina, "área")
            .expect_err("unicode duplicate rename must be rejected");

        assert_eq!(error, CreateProyectoError::DuplicateName);
        assert_eq!(workspace.proyecto(oficina).unwrap().name(), "Oficina");
    }

    #[test]
    fn allows_renaming_a_proyecto_to_a_name_used_in_another_entorno() {
        let mut workspace = Workspace::new();
        let personal = workspace.create_entorno("Personal").unwrap();
        let trabajo = workspace.create_entorno("Trabajo").unwrap();
        let casa = workspace.create_proyecto(personal, "Casa").unwrap();
        workspace.create_proyecto(trabajo, "Oficina").unwrap();

        workspace
            .rename_proyecto(casa, "Oficina")
            .expect("the same name can exist in another entorno");

        assert_eq!(workspace.proyecto(casa).unwrap().name(), "Oficina");
    }

    #[test]
    fn rejects_renaming_a_missing_proyecto() {
        let mut workspace = Workspace::new();
        let entorno = workspace.create_entorno("Personal").unwrap();
        let id = workspace.create_proyecto(entorno, "Casa").unwrap();
        workspace.delete_proyecto(id).unwrap();

        let error = workspace
            .rename_proyecto(id, "Oficina")
            .expect_err("missing proyecto must be rejected");

        assert_eq!(error, CreateProyectoError::NotFound);
    }

    #[test]
    fn deletes_a_proyecto() {
        let mut workspace = Workspace::new();
        let entorno = workspace.create_entorno("Personal").unwrap();
        let casa = workspace.create_proyecto(entorno, "Casa").unwrap();
        let oficina = workspace.create_proyecto(entorno, "Oficina").unwrap();

        workspace
            .delete_proyecto(casa)
            .expect("existing proyecto should be deleted");

        assert!(workspace.proyecto(casa).is_none());
        assert_eq!(workspace.proyectos_of(entorno).len(), 1);
        assert_eq!(workspace.proyecto(oficina).unwrap().name(), "Oficina");
    }

    #[test]
    fn rejects_deleting_a_missing_proyecto() {
        let mut workspace = Workspace::new();
        let entorno = workspace.create_entorno("Personal").unwrap();
        let id = workspace.create_proyecto(entorno, "Casa").unwrap();
        workspace.delete_proyecto(id).unwrap();

        let error = workspace
            .delete_proyecto(id)
            .expect_err("missing proyecto must be rejected");

        assert_eq!(error, DeleteProyectoError::NotFound);
    }

    fn proyecto_fixture() -> (Workspace, ProyectoId) {
        let mut workspace = Workspace::new();
        let entorno = workspace.create_entorno("Personal").unwrap();
        let proyecto = workspace.create_proyecto(entorno, "Casa").unwrap();
        (workspace, proyecto)
    }

    #[test]
    fn creates_a_tarea_with_a_trimmed_title() {
        let (mut workspace, proyecto) = proyecto_fixture();

        let id = workspace
            .create_tarea(proyecto, "  Comprar pan  ")
            .expect("valid title should create a tarea");

        let tarea = workspace.tarea(id).expect("created tarea should exist");
        assert_eq!(tarea.id(), id);
        assert_eq!(tarea.proyecto_id(), proyecto);
        assert_eq!(tarea.title(), "Comprar pan");
        assert!(!tarea.done());
        assert_eq!(workspace.tareas_of(proyecto).len(), 1);
    }

    #[test]
    fn rejects_blank_tarea_titles() {
        let (mut workspace, proyecto) = proyecto_fixture();

        let error = workspace
            .create_tarea(proyecto, "   ")
            .expect_err("blank titles must be rejected");

        assert_eq!(error, CreateTareaError::EmptyTitle);
        assert!(workspace.tareas_of(proyecto).is_empty());
    }

    #[test]
    fn allows_duplicate_tarea_titles_in_the_same_proyecto() {
        let (mut workspace, proyecto) = proyecto_fixture();
        workspace.create_tarea(proyecto, "Comprar pan").unwrap();

        workspace
            .create_tarea(proyecto, "Comprar pan")
            .expect("duplicate titles are allowed");

        assert_eq!(workspace.tareas_of(proyecto).len(), 2);
    }

    #[test]
    fn rejects_creating_a_tarea_in_a_missing_proyecto() {
        let (mut workspace, proyecto) = proyecto_fixture();
        workspace.delete_proyecto(proyecto).unwrap();

        let error = workspace
            .create_tarea(proyecto, "Comprar pan")
            .expect_err("missing proyecto must be rejected");

        assert_eq!(error, CreateTareaError::ProyectoNotFound);
    }

    #[test]
    fn lists_tareas_only_for_their_proyecto() {
        let mut workspace = Workspace::new();
        let entorno = workspace.create_entorno("Personal").unwrap();
        let casa = workspace.create_proyecto(entorno, "Casa").unwrap();
        let oficina = workspace.create_proyecto(entorno, "Oficina").unwrap();
        workspace.create_tarea(casa, "Comprar pan").unwrap();
        workspace.create_tarea(oficina, "Enviar informe").unwrap();

        let tareas = workspace.tareas_of(casa);
        assert_eq!(tareas.len(), 1);
        assert_eq!(tareas[0].title(), "Comprar pan");
    }

    #[test]
    fn toggles_a_tarea_done_state() {
        let (mut workspace, proyecto) = proyecto_fixture();
        let id = workspace.create_tarea(proyecto, "Comprar pan").unwrap();

        workspace
            .toggle_tarea(id)
            .expect("existing tarea should toggle");
        assert!(workspace.tarea(id).unwrap().done());

        workspace.toggle_tarea(id).unwrap();
        assert!(!workspace.tarea(id).unwrap().done());
    }

    #[test]
    fn rejects_toggling_a_missing_tarea() {
        let (mut workspace, proyecto) = proyecto_fixture();
        let id = workspace.create_tarea(proyecto, "Comprar pan").unwrap();
        workspace.delete_tarea(id).unwrap();

        let error = workspace
            .toggle_tarea(id)
            .expect_err("missing tarea must be rejected");

        assert_eq!(error, ToggleTareaError::NotFound);
    }

    #[test]
    fn renames_a_tarea_with_a_trimmed_title() {
        let (mut workspace, proyecto) = proyecto_fixture();
        let id = workspace.create_tarea(proyecto, "Comprar pan").unwrap();

        workspace
            .rename_tarea(id, "  Comprar leche  ")
            .expect("valid rename should succeed");

        assert_eq!(workspace.tarea(id).unwrap().title(), "Comprar leche");
    }

    #[test]
    fn rejects_blank_tarea_rename() {
        let (mut workspace, proyecto) = proyecto_fixture();
        let id = workspace.create_tarea(proyecto, "Comprar pan").unwrap();

        let error = workspace
            .rename_tarea(id, "   ")
            .expect_err("blank rename must be rejected");

        assert_eq!(error, CreateTareaError::EmptyTitle);
        assert_eq!(workspace.tarea(id).unwrap().title(), "Comprar pan");
    }

    #[test]
    fn allows_renaming_a_tarea_to_a_duplicate_title() {
        let (mut workspace, proyecto) = proyecto_fixture();
        let pan = workspace.create_tarea(proyecto, "Comprar pan").unwrap();
        workspace.create_tarea(proyecto, "Comprar leche").unwrap();

        workspace
            .rename_tarea(pan, "Comprar leche")
            .expect("duplicate titles are allowed");

        assert_eq!(workspace.tarea(pan).unwrap().title(), "Comprar leche");
    }

    #[test]
    fn rejects_renaming_a_missing_tarea() {
        let (mut workspace, proyecto) = proyecto_fixture();
        let id = workspace.create_tarea(proyecto, "Comprar pan").unwrap();
        workspace.delete_tarea(id).unwrap();

        let error = workspace
            .rename_tarea(id, "Comprar leche")
            .expect_err("missing tarea must be rejected");

        assert_eq!(error, CreateTareaError::NotFound);
    }

    #[test]
    fn deletes_a_tarea() {
        let (mut workspace, proyecto) = proyecto_fixture();
        let pan = workspace.create_tarea(proyecto, "Comprar pan").unwrap();
        let leche = workspace.create_tarea(proyecto, "Comprar leche").unwrap();

        workspace
            .delete_tarea(pan)
            .expect("existing tarea should be deleted");

        assert!(workspace.tarea(pan).is_none());
        assert_eq!(workspace.tareas_of(proyecto).len(), 1);
        assert_eq!(workspace.tarea(leche).unwrap().title(), "Comprar leche");
    }

    #[test]
    fn rejects_deleting_a_missing_tarea() {
        let (mut workspace, proyecto) = proyecto_fixture();
        let id = workspace.create_tarea(proyecto, "Comprar pan").unwrap();
        workspace.delete_tarea(id).unwrap();

        let error = workspace
            .delete_tarea(id)
            .expect_err("missing tarea must be rejected");

        assert_eq!(error, DeleteTareaError::NotFound);
    }

    #[test]
    fn deleting_a_proyecto_removes_its_tareas() {
        let mut workspace = Workspace::new();
        let entorno = workspace.create_entorno("Personal").unwrap();
        let casa = workspace.create_proyecto(entorno, "Casa").unwrap();
        let oficina = workspace.create_proyecto(entorno, "Oficina").unwrap();
        let pan = workspace.create_tarea(casa, "Comprar pan").unwrap();
        workspace.create_tarea(oficina, "Enviar informe").unwrap();

        workspace.delete_proyecto(casa).unwrap();

        assert!(workspace.tarea(pan).is_none());
        assert!(workspace.tareas_of(casa).is_empty());
        assert_eq!(workspace.tareas_of(oficina).len(), 1);
    }

    #[test]
    fn deleting_an_entorno_removes_its_tareas() {
        let mut workspace = Workspace::new();
        let personal = workspace.create_entorno("Personal").unwrap();
        let trabajo = workspace.create_entorno("Trabajo").unwrap();
        let casa = workspace.create_proyecto(personal, "Casa").unwrap();
        let oficina = workspace.create_proyecto(trabajo, "Oficina").unwrap();
        let pan = workspace.create_tarea(casa, "Comprar pan").unwrap();
        workspace.create_tarea(oficina, "Enviar informe").unwrap();

        workspace.delete_entorno(personal).unwrap();

        assert!(workspace.tarea(pan).is_none());
        assert!(workspace.tareas_of(casa).is_empty());
        assert_eq!(workspace.tareas_of(oficina).len(), 1);
    }

    #[test]
    fn creates_checklist_and_kanban_tareas_as_separate_lists() {
        let (mut workspace, proyecto) = proyecto_fixture();

        let checklist = workspace
            .create_tarea(proyecto, "Comprar pan")
            .expect("checklist tarea should be created");
        let kanban = workspace
            .create_kanban_tarea(proyecto, "Diseñar tablero", KanbanColumn::Todo)
            .expect("kanban tarea should be created");

        let checklist_tarea = workspace.tarea(checklist).unwrap();
        let kanban_tarea = workspace.tarea(kanban).unwrap();
        assert_eq!(checklist_tarea.board(), TaskBoard::Checklist);
        assert_eq!(kanban_tarea.board(), TaskBoard::Kanban);
        assert_eq!(kanban_tarea.column(), Some(KanbanColumn::Todo));
        assert_eq!(
            workspace
                .tareas_of_board(proyecto, TaskBoard::Checklist)
                .iter()
                .map(|tarea| tarea.title())
                .collect::<Vec<_>>(),
            vec!["Comprar pan"]
        );
        assert_eq!(
            workspace
                .tareas_of_board(proyecto, TaskBoard::Kanban)
                .iter()
                .map(|tarea| tarea.title())
                .collect::<Vec<_>>(),
            vec!["Diseñar tablero"]
        );
    }

    #[test]
    fn moves_a_kanban_tarea_between_columns() {
        let (mut workspace, proyecto) = proyecto_fixture();
        let id = workspace
            .create_kanban_tarea(proyecto, "Diseñar tablero", KanbanColumn::Todo)
            .unwrap();

        workspace
            .move_kanban_tarea(id, KanbanColumn::Doing)
            .expect("kanban tarea should move");

        assert_eq!(
            workspace.tarea(id).unwrap().column(),
            Some(KanbanColumn::Doing)
        );
    }

    #[test]
    fn rejects_moving_a_checklist_tarea() {
        let (mut workspace, proyecto) = proyecto_fixture();
        let id = workspace.create_tarea(proyecto, "Comprar pan").unwrap();

        let error = workspace
            .move_kanban_tarea(id, KanbanColumn::Done)
            .expect_err("checklist tareas must not move as kanban cards");

        assert_eq!(error, MoveTareaError::WrongBoard);
        assert_eq!(workspace.tarea(id).unwrap().board(), TaskBoard::Checklist);
    }

    #[test]
    fn rejects_toggling_a_kanban_tarea() {
        let (mut workspace, proyecto) = proyecto_fixture();
        let id = workspace
            .create_kanban_tarea(proyecto, "Diseñar tablero", KanbanColumn::Todo)
            .unwrap();

        let error = workspace
            .toggle_tarea(id)
            .expect_err("kanban tareas must not use the checklist toggle");

        assert_eq!(error, ToggleTareaError::WrongBoard);
        assert_eq!(
            workspace.tarea(id).unwrap().column(),
            Some(KanbanColumn::Todo)
        );
    }

    #[test]
    fn remembers_the_selected_board_of_a_proyecto() {
        let (mut workspace, proyecto) = proyecto_fixture();

        assert_eq!(
            workspace.proyecto(proyecto).unwrap().board(),
            TaskBoard::Checklist
        );

        workspace
            .set_proyecto_board(proyecto, TaskBoard::Kanban)
            .expect("existing proyecto should change board");

        assert_eq!(
            workspace.proyecto(proyecto).unwrap().board(),
            TaskBoard::Kanban
        );
    }
}
#[cfg(test)]
mod rich_task_tests {
    use super::*;

    #[test]
    fn updates_rich_task_fields_and_normalizes_tags() {
        let mut ws = Workspace::new();
        let e = ws.create_entorno("Trabajo").unwrap();
        let p = ws.create_proyecto(e, "Obriva").unwrap();
        let t = ws.create_tarea(p, "Initial").unwrap();

        ws.update_tarea(
            t,
            TareaDetails {
                title: "  Ship v0.2.0  ".into(),
                priority: Priority::High,
                due_date: Some(" 2026-12-31 ".into()),
                notes: "  Verify clippy and SQLite migration  ".into(),
                recurrence: Recurrence::None,
                tags: vec![
                    " #Rust ".into(),
                    "rust".into(),
                    "".into(),
                    "UI".into(),
                    "ui".into(),
                ],
            },
        )
        .expect("valid rich update should succeed");

        let tarea = ws.tarea(t).unwrap();
        assert_eq!(tarea.title(), "Ship v0.2.0");
        assert_eq!(tarea.priority(), Priority::High);
        assert_eq!(tarea.due_date(), Some("2026-12-31"));
        assert_eq!(tarea.notes(), "Verify clippy and SQLite migration");
        assert_eq!(tarea.tags(), &["Rust", "UI"]);
    }

    #[test]
    fn rejects_invalid_due_date_and_blank_title() {
        let mut ws = Workspace::new();
        let e = ws.create_entorno("Personal").unwrap();
        let p = ws.create_proyecto(e, "Casa").unwrap();
        let t = ws.create_tarea(p, "Pagar luz").unwrap();

        let err = ws
            .update_tarea(
                t,
                TareaDetails {
                    title: "Pagar luz".into(),
                    priority: Priority::Medium,
                    due_date: Some("2026-02-30".into()),
                    notes: String::new(),
                    tags: vec![],
                    recurrence: Recurrence::None,
                },
            )
            .expect_err("invalid ISO date must fail");
        assert_eq!(err, UpdateTareaError::InvalidDueDate);

        let err = ws
            .update_tarea(
                t,
                TareaDetails {
                    title: "   ".into(),
                    priority: Priority::None,
                    due_date: None,
                    notes: String::new(),
                    tags: vec![],
                    recurrence: Recurrence::None,
                },
            )
            .expect_err("blank title must fail");
        assert_eq!(err, UpdateTareaError::EmptyTitle);
    }

    #[test]
    fn clears_due_date_when_blank() {
        let mut ws = Workspace::new();
        let e = ws.create_entorno("Personal").unwrap();
        let p = ws.create_proyecto(e, "Casa").unwrap();
        let t = ws.create_tarea(p, "Tarea").unwrap();

        ws.update_tarea(
            t,
            TareaDetails {
                title: "Tarea".into(),
                priority: Priority::Low,
                due_date: Some("   ".into()),
                notes: String::new(),
                tags: vec![],
                recurrence: Recurrence::None,
            },
        )
        .unwrap();

        assert_eq!(ws.tarea(t).unwrap().due_date(), None);
    }

    #[test]
    fn updates_entorno_and_proyecto_color_and_icon() {
        let mut workspace = Workspace::new();
        let e = workspace.create_entorno("Personal").unwrap();
        let p = workspace.create_proyecto(e, "Obriva").unwrap();

        assert_eq!(workspace.entorno(e).unwrap().color(), AccentColor::Default);
        assert_eq!(workspace.entorno(e).unwrap().icon(), None);

        workspace
            .set_entorno_appearance(e, AccentColor::Purple, Some("  ★  ".into()))
            .unwrap();
        workspace
            .set_proyecto_appearance(p, AccentColor::Teal, Some("  ⚡  ".into()))
            .unwrap();

        assert_eq!(workspace.entorno(e).unwrap().color(), AccentColor::Purple);
        assert_eq!(workspace.entorno(e).unwrap().icon(), Some("★"));
        assert_eq!(workspace.proyecto(p).unwrap().color(), AccentColor::Teal);
        assert_eq!(workspace.proyecto(p).unwrap().icon(), Some("⚡"));

        // Blank icon clears it
        workspace
            .set_proyecto_appearance(p, AccentColor::Amber, Some("   ".into()))
            .unwrap();
        assert_eq!(workspace.proyecto(p).unwrap().icon(), None);
    }

    #[test]
    fn seeds_three_default_kanban_columns_for_new_project() {
        let mut workspace = Workspace::new();
        let e = workspace.create_entorno("Work").unwrap();
        let p = workspace.create_proyecto(e, "App").unwrap();

        let cols = workspace.kanban_columns_of(p);
        assert_eq!(cols.len(), 3);
        assert_eq!(cols[0].name(), "To do");
        assert!(!cols[0].is_done());
        assert_eq!(cols[1].name(), "Doing");
        assert!(!cols[1].is_done());
        assert_eq!(cols[2].name(), "Done");
        assert!(cols[2].is_done());
    }

    #[test]
    fn supports_custom_kanban_column_crud_reordering_and_safe_delete() {
        let mut workspace = Workspace::new();
        let e = workspace.create_entorno("Work").unwrap();
        let p = workspace.create_proyecto(e, "App").unwrap();
        workspace.set_proyecto_board(p, TaskBoard::Kanban).unwrap();

        let review = workspace.add_kanban_column(p, "Review", false).unwrap();
        assert_eq!(workspace.kanban_columns_of(p).len(), 4);

        // Duplicate name rejected
        assert_eq!(
            workspace.add_kanban_column(p, "review", false),
            Err(KanbanColumnError::DuplicateName)
        );

        // Move Review left (before Done)
        workspace.move_kanban_column(review, -1).unwrap();
        let names: Vec<&str> = workspace
            .kanban_columns_of(p)
            .into_iter()
            .map(KanbanColumnDef::name)
            .collect();
        assert_eq!(names, vec!["To do", "Doing", "Review", "Done"]);

        // Create card in Review, then rename Review
        let card = workspace
            .create_kanban_tarea_in_column(p, "PR #42", review)
            .unwrap();
        assert_eq!(workspace.tarea(card).unwrap().column_id(), Some(review));
        workspace.rename_kanban_column(review, "QA").unwrap();
        assert_eq!(workspace.kanban_column(review).unwrap().name(), "QA");

        // Deleting QA migrates the card to the previous column (Doing)
        let doing_id = workspace.kanban_columns_of(p)[1].id();
        workspace.delete_kanban_column(review).unwrap();
        assert_eq!(workspace.kanban_columns_of(p).len(), 3);
        assert_eq!(workspace.tarea(card).unwrap().column_id(), Some(doing_id));

        // Cannot delete the last remaining column
        let c2 = workspace.kanban_columns_of(p)[2].id();
        let c1 = workspace.kanban_columns_of(p)[1].id();
        let c0 = workspace.kanban_columns_of(p)[0].id();
        workspace.delete_kanban_column(c2).unwrap();
        workspace.delete_kanban_column(c1).unwrap();
        assert_eq!(
            workspace.delete_kanban_column(c0),
            Err(KanbanColumnError::LastColumn)
        );
    }

    #[test]
    fn agenda_completion_respects_custom_is_done_kanban_column() {
        let mut workspace = Workspace::new();
        let e = workspace.create_entorno("Work").unwrap();
        let p = workspace.create_proyecto(e, "Ship").unwrap();
        workspace.set_proyecto_board(p, TaskBoard::Kanban).unwrap();

        let shipped = workspace.add_kanban_column(p, "Shipped", true).unwrap();
        let todo = workspace.kanban_columns_of(p)[0].id();
        let card = workspace
            .create_kanban_tarea_in_column(p, "Release v0.2", todo)
            .unwrap();
        workspace
            .update_tarea(
                card,
                TareaDetails {
                    title: "Release v0.2".into(),
                    priority: Priority::High,
                    due_date: Some("2026-12-27".into()),
                    notes: String::new(),
                    tags: Vec::new(),
                    recurrence: Recurrence::None,
                },
            )
            .unwrap();

        assert!(!workspace.is_tarea_completed(workspace.tarea(card).unwrap()));

        // Move to custom Shipped (is_done = true)
        workspace.move_kanban_tarea_to_column(card, shipped).unwrap();
        assert!(workspace.is_tarea_completed(workspace.tarea(card).unwrap()));

        // Toggle completion via workspace -> moves back to first non-done column
        workspace.toggle_tarea_completion(card).unwrap();
        assert!(!workspace.is_tarea_completed(workspace.tarea(card).unwrap()));
        assert_eq!(workspace.tarea(card).unwrap().column_id(), Some(todo));

        // Toggle again -> moves to a done column
        workspace.toggle_tarea_completion(card).unwrap();
        assert!(workspace.is_tarea_completed(workspace.tarea(card).unwrap()));
    }

    #[test]
    fn creates_toggles_renames_reorders_and_deletes_subtareas() {
        let mut workspace = Workspace::new();
        let e = workspace.create_entorno("Work").unwrap();
        let p = workspace.create_proyecto(e, "Obriva").unwrap();
        let t = workspace.create_tarea(p, "Ship subtasks").unwrap();

        assert_eq!(workspace.tarea(t).unwrap().subtask_progress(), None);

        // Validation errors
        assert_eq!(
            workspace.create_subtarea(t, "   "),
            Err(SubtareaError::EmptyTitle)
        );
        assert_eq!(
            workspace.create_subtarea(TareaId::new(999), "Ghost"),
            Err(SubtareaError::TareaNotFound)
        );

        let s1 = workspace.create_subtarea(t, "  Core model  ").unwrap();
        let s2 = workspace.create_subtarea(t, "SQLite migration").unwrap();
        let s3 = workspace.create_subtarea(t, "UI progress bars").unwrap();

        assert_eq!(workspace.tarea(t).unwrap().subtask_progress(), Some((0, 3)));
        assert_eq!(workspace.tarea(t).unwrap().subtareas()[0].title(), "Core model");

        // Toggle
        workspace.toggle_subtarea(t, s1).unwrap();
        workspace.toggle_subtarea(t, s3).unwrap();
        assert_eq!(workspace.tarea(t).unwrap().subtask_progress(), Some((2, 3)));

        // Rename
        workspace.rename_subtarea(t, s2, "  DB v4  ").unwrap();
        assert_eq!(workspace.tarea(t).unwrap().subtareas()[1].title(), "DB v4");
        assert_eq!(
            workspace.rename_subtarea(t, s2, " "),
            Err(SubtareaError::EmptyTitle)
        );

        // Reorder
        workspace.move_subtarea(t, s3, -2).unwrap();
        let ids: Vec<SubtareaId> = workspace
            .tarea(t)
            .unwrap()
            .subtareas()
            .iter()
            .map(Subtarea::id)
            .collect();
        assert_eq!(ids, vec![s3, s1, s2]);

        // Delete
        workspace.delete_subtarea(t, s2).unwrap();
        assert_eq!(workspace.tarea(t).unwrap().subtask_progress(), Some((2, 2)));
        assert_eq!(
            workspace.delete_subtarea(t, s2),
            Err(SubtareaError::NotFound)
        );
    }

    #[test]
    fn continues_subtarea_ids_after_restore() {
        let mut workspace = Workspace::new();
        let e = workspace.create_entorno("Personal").unwrap();
        let p = workspace.create_proyecto(e, "Home").unwrap();
        let t = workspace.create_tarea(p, "Clean").unwrap();
        let s1 = workspace.create_subtarea(t, "Desk").unwrap();
        let s2 = workspace.create_subtarea(t, "Floor").unwrap();

        let mut restored = Workspace::restore_with_columns(
            workspace.entornos().to_vec(),
            workspace.proyectos().to_vec(),
            workspace.kanban_columns().to_vec(),
            workspace.tareas().to_vec(),
        );
        let s3 = restored.create_subtarea(t, "Kitchen").unwrap();
        assert!(s3.get() > s2.get());
        assert!(s2.get() > s1.get());
    }

    #[test]
    fn cita_crud_validation_cascade_and_project_detach() {
        let mut ws = Workspace::new();
        let e1 = ws.create_entorno("Trabajo").unwrap();
        let e2 = ws.create_entorno("Personal").unwrap();
        let p1 = ws.create_proyecto(e1, "Cliente A").unwrap();
        let p2 = ws.create_proyecto(e2, "Casa").unwrap();

        // Validation errors
        assert_eq!(
            ws.add_cita(CitaDetails {
                entorno_id: e1,
                proyecto_id: None,
                title: "   ".to_owned(),
                date: "2026-12-27".to_owned(),
                start_time: "09:00".to_owned(),
                end_time: "10:00".to_owned(),
                location: String::new(),
                notes: String::new(),
                color: AccentColor::Default,
                schedule: crate::CitaSchedule::default(),
            }),
            Err(CitaError::EmptyTitle)
        );
        assert_eq!(
            ws.add_cita(CitaDetails {
                entorno_id: e1,
                proyecto_id: None,
                title: "Bad date".to_owned(),
                date: "2026-02-30".to_owned(),
                start_time: "09:00".to_owned(),
                end_time: "10:00".to_owned(),
                location: String::new(),
                notes: String::new(),
                color: AccentColor::Default,
                schedule: crate::CitaSchedule::default(),
            }),
            Err(CitaError::InvalidDate)
        );
        assert_eq!(
            ws.add_cita(CitaDetails {
                entorno_id: e1,
                proyecto_id: None,
                title: "Equal times".to_owned(),
                date: "2026-12-27".to_owned(),
                start_time: "10:00".to_owned(),
                end_time: "10:00".to_owned(),
                location: String::new(),
                notes: String::new(),
                color: AccentColor::Default,
                schedule: crate::CitaSchedule::default(),
            }),
            Err(CitaError::EndBeforeOrEqualStart)
        );
        assert_eq!(
            ws.add_cita(CitaDetails {
                entorno_id: e1,
                proyecto_id: Some(p2),
                title: "Wrong space project".to_owned(),
                date: "2026-12-27".to_owned(),
                start_time: "09:00".to_owned(),
                end_time: "10:00".to_owned(),
                location: String::new(),
                notes: String::new(),
                color: AccentColor::Default,
                schedule: crate::CitaSchedule::default(),
            }),
            Err(CitaError::ProyectoEntornoMismatch)
        );

        // Create & read
        let c1 = ws
            .add_cita(CitaDetails {
                entorno_id: e1,
                proyecto_id: Some(p1),
                title: "  Demo  ".to_owned(),
                date: "2026-12-27".to_owned(),
                start_time: "10:00".to_owned(),
                end_time: "11:00".to_owned(),
                location: "  Zoom  ".to_owned(),
                notes: "  Traer slides  ".to_owned(),
                color: AccentColor::Blue,
                schedule: crate::CitaSchedule::default(),
            })
            .unwrap();
        let cita = ws.cita(c1).unwrap();
        assert_eq!(cita.title(), "Demo");
        assert_eq!(cita.location(), "Zoom");
        assert_eq!(cita.notes(), "Traer slides");
        assert_eq!(cita.time_range(), "10:00–11:00");
        assert_eq!(ws.citas_on_date(e1, "2026-12-27").len(), 1);

        // Update
        ws.update_cita(
            c1,
            CitaDetails {
                entorno_id: e1,
                proyecto_id: Some(p1),
                title: "Demo final".to_owned(),
                date: "2026-12-28".to_owned(),
                start_time: "11:00".to_owned(),
                end_time: "12:30".to_owned(),
                location: "Sala 2".to_owned(),
                notes: String::new(),
                color: AccentColor::Green,
                schedule: crate::CitaSchedule::default(),
            },
        )
        .unwrap();
        assert_eq!(ws.cita(c1).unwrap().title(), "Demo final");
        assert_eq!(ws.cita(c1).unwrap().date(), "2026-12-28");

        // Deleting linked project detaches proyecto_id without deleting the cita
        ws.delete_proyecto(p1).unwrap();
        assert_eq!(ws.cita(c1).unwrap().proyecto_id(), None);

        // Deleting entorno cascades to its citas
        ws.delete_entorno(e1).unwrap();
        assert!(ws.cita(c1).is_none());
        assert!(ws.citas_of_entorno(e1).is_empty());
    }
}
