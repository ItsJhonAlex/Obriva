mod entorno;
mod persist;
mod proyecto;
mod tarea;
mod workspace;

pub use entorno::{CreateEntornoError, DeleteEntornoError, Entorno, EntornoId};
pub use proyecto::{CreateProyectoError, DeleteProyectoError, Proyecto, ProyectoId};
pub use tarea::{CreateTareaError, DeleteTareaError, Tarea, TareaId, ToggleTareaError};
pub use persist::{default_db_path, load, save, LoadError, LoadedApp, SaveError, UiPrefs};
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

    fn temp_db(name: &str) -> std::path::PathBuf {
        let path = std::env::temp_dir().join(format!(
            "taskflow-persist-{}-{name}.db",
            std::process::id()
        ));
        let _ = std::fs::remove_file(&path);
        path
    }

    #[test]
    fn loads_an_empty_workspace_when_the_database_is_missing() {
        let path = temp_db("missing");

        let loaded = load(&path).expect("missing database should load as empty");

        assert!(loaded.workspace.entornos().is_empty());
        assert!(loaded.workspace.proyectos().is_empty());
        assert!(loaded.workspace.tareas().is_empty());
        assert_eq!(loaded.prefs, UiPrefs::default());
    }

    #[test]
    fn saves_and_loads_workspace_data_and_prefs() {
        let path = temp_db("roundtrip");
        let mut workspace = Workspace::new();
        let personal = workspace.create_entorno("Personal").unwrap();
        let casa = workspace.create_proyecto(personal, "Casa").unwrap();
        let pan = workspace.create_tarea(casa, "Comprar pan").unwrap();
        workspace.toggle_tarea(pan).unwrap();
        let prefs = UiPrefs {
            selected_entorno: Some(personal),
            selected_proyecto: Some(casa),
            sidebar_position: "Right".to_owned(),
            sidebar_expanded: false,
            sidebar_size: 312.0,
        };

        save(&path, &workspace, &prefs).expect("save should succeed");
        let loaded = load(&path).expect("saved database should load");

        assert_eq!(loaded.workspace.entorno(personal).unwrap().name(), "Personal");
        assert_eq!(loaded.workspace.proyecto(casa).unwrap().name(), "Casa");
        let tarea = loaded.workspace.tarea(pan).unwrap();
        assert_eq!(tarea.title(), "Comprar pan");
        assert!(tarea.done());
        assert_eq!(loaded.prefs, prefs);

        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn continues_ids_after_loading() {
        let path = temp_db("ids");
        let mut workspace = Workspace::new();
        let personal = workspace.create_entorno("Personal").unwrap();
        workspace.create_proyecto(personal, "Casa").unwrap();

        save(&path, &workspace, &UiPrefs::default()).unwrap();
        let mut loaded = load(&path).unwrap().workspace;
        let trabajo = loaded.create_entorno("Trabajo").unwrap();

        assert_ne!(trabajo, personal);
        assert_eq!(loaded.entornos().len(), 2);

        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn rejects_a_corrupt_database() {
        let path = temp_db("corrupt");
        std::fs::write(&path, b"this is not sqlite").unwrap();

        let error = load(&path).expect_err("corrupt database must be rejected");
        assert_eq!(error, LoadError::Corrupt);

        let _ = std::fs::remove_file(&path);
    }
}
