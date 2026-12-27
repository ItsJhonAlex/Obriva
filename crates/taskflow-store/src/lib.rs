use std::fs;
use std::path::{Path, PathBuf};

use rusqlite::{Connection, OptionalExtension};
use taskflow_core::{
    Entorno, EntornoId, KanbanColumn, Priority, Proyecto, ProyectoId, Tarea, TareaId, TaskBoard,
    Workspace,
};

#[derive(Debug, Clone, PartialEq)]
pub struct UiPrefs {
    pub selected_entorno: Option<EntornoId>,
    pub selected_proyecto: Option<ProyectoId>,
    pub sidebar_position: String,
    pub sidebar_expanded: bool,
    pub sidebar_size: f32,
}

impl Default for UiPrefs {
    fn default() -> Self {
        Self {
            selected_entorno: None,
            selected_proyecto: None,
            sidebar_position: "Left".to_owned(),
            sidebar_expanded: true,
            sidebar_size: 260.0,
        }
    }
}

#[derive(Debug)]
pub struct LoadedApp {
    pub workspace: Workspace,
    pub prefs: UiPrefs,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LoadError {
    Corrupt,
}

impl LoadError {
    pub fn message(self) -> &'static str {
        match self {
            Self::Corrupt => "No se pudieron cargar los datos guardados. Se inició vacío.",
        }
    }
}

#[derive(Debug)]
pub enum SaveError {
    Io,
    Database,
}

impl SaveError {
    pub fn message(self) -> &'static str {
        match self {
            Self::Io | Self::Database => "No se pudieron guardar los cambios.",
        }
    }
}

pub fn default_db_path() -> PathBuf {
    resolve_db_path(&data_root())
}

pub fn data_root() -> PathBuf {
    std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
}

pub fn obriva_db_path(root: &Path) -> PathBuf {
    root.join("Obriva").join("obriva.db")
}

pub fn legacy_taskflow_db_path(root: &Path) -> PathBuf {
    root.join("TaskFlow").join("taskflow.db")
}

/// Prefer `%APPDATA%\Obriva\obriva.db`. If that file is missing and the legacy
/// TaskFlow database exists, copy it into the Obriva folder. If the copy fails,
/// keep reading the legacy file so no user data is lost.
pub fn resolve_db_path(root: &Path) -> PathBuf {
    let obriva = obriva_db_path(root);
    if obriva.exists() {
        return obriva;
    }

    let legacy = legacy_taskflow_db_path(root);
    if !legacy.exists() {
        return obriva;
    }

    if let Some(parent) = obriva.parent()
        && fs::create_dir_all(parent).is_ok()
        && fs::copy(&legacy, &obriva).is_ok()
    {
        return obriva;
    }

    legacy
}

pub fn load(path: &Path) -> Result<LoadedApp, LoadError> {
    if !path.exists() {
        return Ok(LoadedApp {
            workspace: Workspace::new(),
            prefs: UiPrefs::default(),
        });
    }

    let connection = Connection::open(path).map_err(|_| LoadError::Corrupt)?;
    read_app(&connection).map_err(|_| LoadError::Corrupt)
}

pub fn save(path: &Path, workspace: &Workspace, prefs: &UiPrefs) -> Result<(), SaveError> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|_| SaveError::Io)?;
    }

    let mut connection = Connection::open(path).map_err(|_| SaveError::Database)?;
    write_app(&mut connection, workspace, prefs).map_err(|_| SaveError::Database)
}

fn read_app(connection: &Connection) -> rusqlite::Result<LoadedApp> {
    ensure_schema(connection)?;

    let mut entornos = Vec::new();
    {
        let mut statement = connection.prepare("SELECT id, name FROM entornos ORDER BY id")?;
        let rows = statement.query_map([], |row| {
            Ok(Entorno::new(
                EntornoId::new(row.get::<_, i64>(0)? as u64),
                row.get(1)?,
            ))
        })?;
        for row in rows {
            entornos.push(row?);
        }
    }

    let mut proyectos = Vec::new();
    {
        let mut statement =
            connection.prepare("SELECT id, entorno_id, name, board FROM proyectos ORDER BY id")?;
        let rows = statement.query_map([], |row| {
            Ok(Proyecto::restore(
                ProyectoId::new(row.get::<_, i64>(0)? as u64),
                EntornoId::new(row.get::<_, i64>(1)? as u64),
                row.get(2)?,
                TaskBoard::from_key(&row.get::<_, String>(3)?),
            ))
        })?;
        for row in rows {
            proyectos.push(row?);
        }
    }

    let mut tareas = Vec::new();
    {
        let mut statement = connection.prepare(
            "SELECT id, proyecto_id, title, done, board, kanban_column, priority, due_date, notes, tags
             FROM tareas ORDER BY id",
        )?;
        let rows = statement.query_map([], |row| {
            let board = TaskBoard::from_key(&row.get::<_, String>(4)?);
            let column = row
                .get::<_, Option<String>>(5)?
                .as_deref()
                .map(KanbanColumn::from_key)
                .unwrap_or(KanbanColumn::Todo);
            let priority = Priority::from_u8(row.get::<_, i64>(6)?.clamp(0, 255) as u8);
            let due_date: Option<String> = row.get(7)?;
            let notes: String = row.get(8)?;
            let tags_json: String = row.get(9)?;
            let tags: Vec<String> = serde_json::from_str(&tags_json).unwrap_or_default();
            Ok(Tarea::restore_rich(
                TareaId::new(row.get::<_, i64>(0)? as u64),
                ProyectoId::new(row.get::<_, i64>(1)? as u64),
                row.get(2)?,
                board,
                row.get::<_, i64>(3)? != 0,
                column,
                priority,
                due_date,
                notes,
                tags,
            ))
        })?;
        for row in rows {
            tareas.push(row?);
        }
    }

    let prefs = connection
        .query_row(
            "SELECT selected_entorno, selected_proyecto, sidebar_position, sidebar_expanded, sidebar_size
             FROM app_state WHERE id = 1",
            [],
            |row| {
                Ok(UiPrefs {
                    selected_entorno: row
                        .get::<_, Option<i64>>(0)?
                        .map(|id| EntornoId::new(id as u64)),
                    selected_proyecto: row
                        .get::<_, Option<i64>>(1)?
                        .map(|id| ProyectoId::new(id as u64)),
                    sidebar_position: row.get(2)?,
                    sidebar_expanded: row.get::<_, i64>(3)? != 0,
                    sidebar_size: row.get(4)?,
                })
            },
        )
        .optional()?
        .unwrap_or_default();

    Ok(LoadedApp {
        workspace: Workspace::restore(entornos, proyectos, tareas),
        prefs,
    })
}

fn write_app(
    connection: &mut Connection,
    workspace: &Workspace,
    prefs: &UiPrefs,
) -> rusqlite::Result<()> {
    ensure_schema(connection)?;
    let transaction = connection.transaction()?;
    transaction.execute("DELETE FROM tareas", [])?;
    transaction.execute("DELETE FROM proyectos", [])?;
    transaction.execute("DELETE FROM entornos", [])?;

    {
        let mut insert = transaction.prepare("INSERT INTO entornos (id, name) VALUES (?1, ?2)")?;
        for entorno in workspace.entornos() {
            insert.execute((entorno.id().get() as i64, entorno.name()))?;
        }
    }
    {
        let mut insert = transaction.prepare(
            "INSERT INTO proyectos (id, entorno_id, name, board) VALUES (?1, ?2, ?3, ?4)",
        )?;
        for proyecto in workspace.proyectos() {
            insert.execute((
                proyecto.id().get() as i64,
                proyecto.entorno_id().get() as i64,
                proyecto.name(),
                proyecto.board().as_key(),
            ))?;
        }
    }
    {
        let mut insert = transaction.prepare(
            "INSERT INTO tareas (
                id, proyecto_id, title, done, board, kanban_column, priority, due_date, notes, tags
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
        )?;
        for tarea in workspace.tareas() {
            let tags_json = serde_json::to_string(tarea.tags()).unwrap_or_else(|_| "[]".to_owned());
            insert.execute((
                tarea.id().get() as i64,
                tarea.proyecto_id().get() as i64,
                tarea.title(),
                i64::from(tarea.done()),
                tarea.board().as_key(),
                tarea.column().map(KanbanColumn::as_key),
                i64::from(tarea.priority().as_u8()),
                tarea.due_date(),
                tarea.notes(),
                tags_json,
            ))?;
        }
    }

    transaction.execute(
        "INSERT INTO app_state (
            id, selected_entorno, selected_proyecto, sidebar_position, sidebar_expanded, sidebar_size
         ) VALUES (1, ?1, ?2, ?3, ?4, ?5)
         ON CONFLICT(id) DO UPDATE SET
            selected_entorno = excluded.selected_entorno,
            selected_proyecto = excluded.selected_proyecto,
            sidebar_position = excluded.sidebar_position,
            sidebar_expanded = excluded.sidebar_expanded,
            sidebar_size = excluded.sidebar_size",
        (
            prefs.selected_entorno.map(|id| id.get() as i64),
            prefs.selected_proyecto.map(|id| id.get() as i64),
            &prefs.sidebar_position,
            i64::from(prefs.sidebar_expanded),
            prefs.sidebar_size,
        ),
    )?;
    transaction.commit()
}

const SCHEMA_VERSION: i32 = 2;

fn schema_version(connection: &Connection) -> rusqlite::Result<i32> {
    connection.query_row("PRAGMA user_version", [], |row| row.get(0))
}

fn ensure_schema(connection: &Connection) -> rusqlite::Result<()> {
    if schema_version(connection)? >= SCHEMA_VERSION {
        return Ok(());
    }

    connection.execute_batch(
        "CREATE TABLE IF NOT EXISTS entornos (
            id INTEGER PRIMARY KEY,
            name TEXT NOT NULL
         );
         CREATE TABLE IF NOT EXISTS proyectos (
            id INTEGER PRIMARY KEY,
            entorno_id INTEGER NOT NULL,
            name TEXT NOT NULL,
            board TEXT NOT NULL DEFAULT 'checklist'
         );
         CREATE TABLE IF NOT EXISTS tareas (
            id INTEGER PRIMARY KEY,
            proyecto_id INTEGER NOT NULL,
            title TEXT NOT NULL,
            done INTEGER NOT NULL,
            board TEXT NOT NULL DEFAULT 'checklist',
            kanban_column TEXT,
            priority INTEGER NOT NULL DEFAULT 0,
            due_date TEXT,
            notes TEXT NOT NULL DEFAULT '',
            tags TEXT NOT NULL DEFAULT '[]'
         );
         CREATE TABLE IF NOT EXISTS app_state (
            id INTEGER PRIMARY KEY CHECK (id = 1),
            selected_entorno INTEGER,
            selected_proyecto INTEGER,
            sidebar_position TEXT NOT NULL,
            sidebar_expanded INTEGER NOT NULL,
            sidebar_size REAL NOT NULL
         );",
    )?;
    ensure_column(
        connection,
        "proyectos",
        "board",
        "TEXT NOT NULL DEFAULT 'checklist'",
    )?;
    ensure_column(
        connection,
        "tareas",
        "board",
        "TEXT NOT NULL DEFAULT 'checklist'",
    )?;
    ensure_column(connection, "tareas", "kanban_column", "TEXT")?;
    ensure_column(
        connection,
        "tareas",
        "priority",
        "INTEGER NOT NULL DEFAULT 0",
    )?;
    ensure_column(connection, "tareas", "due_date", "TEXT")?;
    ensure_column(connection, "tareas", "notes", "TEXT NOT NULL DEFAULT ''")?;
    ensure_column(connection, "tareas", "tags", "TEXT NOT NULL DEFAULT '[]'")?;
    connection.pragma_update(None, "user_version", SCHEMA_VERSION)?;
    Ok(())
}

fn ensure_column(
    connection: &Connection,
    table: &str,
    column: &str,
    declaration: &str,
) -> rusqlite::Result<()> {
    let mut statement = connection.prepare(&format!("PRAGMA table_info({table})"))?;
    let exists = statement
        .query_map([], |row| row.get::<_, String>(1))?
        .collect::<Result<Vec<_>, _>>()?
        .iter()
        .any(|name| name == column);
    if !exists {
        connection.execute(
            &format!("ALTER TABLE {table} ADD COLUMN {column} {declaration}"),
            [],
        )?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use taskflow_core::{KanbanColumn, ProyectoId, TareaId, TaskBoard, Workspace};

    fn temp_db(name: &str) -> std::path::PathBuf {
        let path =
            std::env::temp_dir().join(format!("taskflow-persist-{}-{name}.db", std::process::id()));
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

        assert_eq!(
            loaded.workspace.entorno(personal).unwrap().name(),
            "Personal"
        );
        assert_eq!(loaded.workspace.proyecto(casa).unwrap().name(), "Casa");
        let tarea = loaded.workspace.tarea(pan).unwrap();
        assert_eq!(tarea.title(), "Comprar pan");
        assert!(tarea.done());
        assert_eq!(tarea.board(), TaskBoard::Checklist);
        assert_eq!(loaded.prefs, prefs);

        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn saves_and_loads_kanban_tareas_and_proyecto_board() {
        let path = temp_db("kanban-roundtrip");
        let mut workspace = Workspace::new();
        let personal = workspace.create_entorno("Personal").unwrap();
        let casa = workspace.create_proyecto(personal, "Casa").unwrap();
        workspace.create_tarea(casa, "Comprar pan").unwrap();
        let card = workspace
            .create_kanban_tarea(casa, "Diseñar tablero", KanbanColumn::Doing)
            .unwrap();
        workspace
            .set_proyecto_board(casa, TaskBoard::Kanban)
            .unwrap();

        save(&path, &workspace, &UiPrefs::default()).expect("save should succeed");
        let loaded = load(&path).expect("saved database should load");

        let checklist = loaded.workspace.tareas_of_board(casa, TaskBoard::Checklist);
        let kanban = loaded.workspace.tareas_of_board(casa, TaskBoard::Kanban);
        assert_eq!(checklist.len(), 1);
        assert_eq!(checklist[0].title(), "Comprar pan");
        assert_eq!(kanban.len(), 1);
        assert_eq!(kanban[0].id(), card);
        assert_eq!(kanban[0].column(), Some(KanbanColumn::Doing));
        assert_eq!(
            loaded.workspace.proyecto(casa).unwrap().board(),
            TaskBoard::Kanban
        );

        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn loads_legacy_tareas_as_checklist() {
        let path = temp_db("legacy-tareas");
        {
            let connection = rusqlite::Connection::open(&path).unwrap();
            connection
                .execute_batch(
                    "CREATE TABLE entornos (
                        id INTEGER PRIMARY KEY,
                        name TEXT NOT NULL
                     );
                     CREATE TABLE proyectos (
                        id INTEGER PRIMARY KEY,
                        entorno_id INTEGER NOT NULL,
                        name TEXT NOT NULL
                     );
                     CREATE TABLE tareas (
                        id INTEGER PRIMARY KEY,
                        proyecto_id INTEGER NOT NULL,
                        title TEXT NOT NULL,
                        done INTEGER NOT NULL
                     );
                     CREATE TABLE app_state (
                        id INTEGER PRIMARY KEY CHECK (id = 1),
                        selected_entorno INTEGER,
                        selected_proyecto INTEGER,
                        sidebar_position TEXT NOT NULL,
                        sidebar_expanded INTEGER NOT NULL,
                        sidebar_size REAL NOT NULL
                     );
                     INSERT INTO entornos (id, name) VALUES (1, 'Casa');
                     INSERT INTO proyectos (id, entorno_id, name) VALUES (1, 1, 'Compras');
                     INSERT INTO tareas (id, proyecto_id, title, done) VALUES (1, 1, 'Leche', 1);",
                )
                .unwrap();
        }

        let loaded = load(&path).expect("legacy database should load");
        let tarea = loaded.workspace.tarea(TareaId::new(1)).unwrap();
        assert_eq!(tarea.title(), "Leche");
        assert!(tarea.done());
        assert_eq!(tarea.board(), TaskBoard::Checklist);
        assert_eq!(
            loaded
                .workspace
                .proyecto(ProyectoId::new(1))
                .unwrap()
                .board(),
            TaskBoard::Checklist
        );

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

    fn temp_root(name: &str) -> std::path::PathBuf {
        let path = std::env::temp_dir().join(format!("obriva-data-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&path);
        std::fs::create_dir_all(&path).unwrap();
        path
    }

    #[test]
    fn uses_obriva_database_when_it_already_exists() {
        let root = temp_root("existing-obriva");
        let obriva = obriva_db_path(&root);
        std::fs::create_dir_all(obriva.parent().unwrap()).unwrap();
        std::fs::write(&obriva, b"obriva").unwrap();
        let legacy = legacy_taskflow_db_path(&root);
        std::fs::create_dir_all(legacy.parent().unwrap()).unwrap();
        std::fs::write(&legacy, b"legacy").unwrap();

        assert_eq!(resolve_db_path(&root), obriva);

        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn copies_legacy_taskflow_database_into_obriva() {
        let root = temp_root("migrate-legacy");
        let legacy = legacy_taskflow_db_path(&root);
        std::fs::create_dir_all(legacy.parent().unwrap()).unwrap();
        let mut workspace = Workspace::new();
        workspace.create_entorno("Personal").unwrap();
        save(&legacy, &workspace, &UiPrefs::default()).unwrap();

        let resolved = resolve_db_path(&root);
        assert_eq!(resolved, obriva_db_path(&root));
        let loaded = load(&resolved).unwrap();
        assert_eq!(loaded.workspace.entornos()[0].name(), "Personal");
        assert!(legacy.exists());

        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn creates_a_new_obriva_path_when_no_database_exists() {
        let root = temp_root("fresh");
        assert_eq!(resolve_db_path(&root), obriva_db_path(&root));
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn stamps_schema_version_after_the_first_open() {
        let path = temp_db("schema-version");
        save(&path, &Workspace::new(), &UiPrefs::default()).unwrap();

        let connection = rusqlite::Connection::open(&path).unwrap();
        let version: i32 = connection
            .query_row("PRAGMA user_version", [], |row| row.get(0))
            .unwrap();
        assert_eq!(version, SCHEMA_VERSION);

        let loaded = load(&path).expect("versioned database should still load");
        assert!(loaded.workspace.entornos().is_empty());

        let _ = std::fs::remove_file(&path);
    }
}
#[cfg(test)]
mod rich_migration_tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};
    use taskflow_core::TareaDetails;

    fn temp_db(name: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        std::env::temp_dir().join(format!("obriva_{name}_{nanos}.db"))
    }

    #[test]
    fn round_trips_rich_task_fields() {
        let path = temp_db("rich_roundtrip");
        let mut ws = Workspace::new();
        let e = ws.create_entorno("Personal").unwrap();
        let p = ws.create_proyecto(e, "Obriva").unwrap();
        let t = ws.create_tarea(p, "Ship v0.2").unwrap();
        ws.update_tarea(
            t,
            TareaDetails {
                title: "Ship v0.2".into(),
                priority: Priority::Urgent,
                due_date: Some("2026-12-31".into()),
                notes: "Line 1\nLine 2 with \"quotes\"".into(),
                tags: vec!["Rust".into(), "release-0.2".into()],
            },
        )
        .unwrap();

        save(&path, &ws, &UiPrefs::default()).expect("save should succeed");
        let loaded = load(&path).expect("load should succeed");
        let tarea = loaded.workspace.tarea(t).expect("task should exist");

        assert_eq!(tarea.title(), "Ship v0.2");
        assert_eq!(tarea.priority(), Priority::Urgent);
        assert_eq!(tarea.due_date(), Some("2026-12-31"));
        assert_eq!(tarea.notes(), "Line 1\nLine 2 with \"quotes\"");
        assert_eq!(tarea.tags(), &["Rust", "release-0.2"]);

        let _ = fs::remove_file(&path);
    }

    #[test]
    fn migrates_v1_database_without_losing_existing_tasks() {
        let path = temp_db("v1_migration");
        {
            let conn = Connection::open(&path).unwrap();
            conn.execute_batch(
                "CREATE TABLE entornos (id INTEGER PRIMARY KEY, name TEXT NOT NULL);
                 CREATE TABLE proyectos (
                    id INTEGER PRIMARY KEY,
                    entorno_id INTEGER NOT NULL,
                    name TEXT NOT NULL,
                    board TEXT NOT NULL DEFAULT 'checklist'
                 );
                 CREATE TABLE tareas (
                    id INTEGER PRIMARY KEY,
                    proyecto_id INTEGER NOT NULL,
                    title TEXT NOT NULL,
                    done INTEGER NOT NULL,
                    board TEXT NOT NULL DEFAULT 'checklist',
                    kanban_column TEXT
                 );
                 CREATE TABLE app_state (
                    id INTEGER PRIMARY KEY CHECK (id = 1),
                    selected_entorno INTEGER,
                    selected_proyecto INTEGER,
                    sidebar_position TEXT NOT NULL,
                    sidebar_expanded INTEGER NOT NULL,
                    sidebar_size REAL NOT NULL
                 );
                 INSERT INTO entornos (id, name) VALUES (1, 'Trabajo');
                 INSERT INTO proyectos (id, entorno_id, name, board) VALUES (1, 1, 'Legacy', 'kanban');
                 INSERT INTO tareas (id, proyecto_id, title, done, board, kanban_column)
                    VALUES (1, 1, 'Existing task', 0, 'kanban', 'doing');
                 PRAGMA user_version = 1;",
            )
            .unwrap();
        }

        let loaded = load(&path).expect("v1 db should migrate cleanly");
        let tarea = loaded
            .workspace
            .tarea(TareaId::new(1))
            .expect("existing task should be preserved");
        assert_eq!(tarea.title(), "Existing task");
        assert_eq!(tarea.column(), Some(KanbanColumn::Doing));
        assert_eq!(tarea.priority(), Priority::None);
        assert_eq!(tarea.due_date(), None);
        assert_eq!(tarea.notes(), "");
        assert!(tarea.tags().is_empty());

        let conn = Connection::open(&path).unwrap();
        let version: i32 = conn
            .query_row("PRAGMA user_version", [], |row| row.get(0))
            .unwrap();
        assert_eq!(version, 2);

        let _ = fs::remove_file(&path);
    }
}
