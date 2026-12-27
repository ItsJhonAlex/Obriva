use std::fs;
use std::path::{Path, PathBuf};

use rusqlite::{Connection, OptionalExtension};

use crate::entorno::{Entorno, EntornoId};
use crate::proyecto::{Proyecto, ProyectoId};
use crate::tarea::{KanbanColumn, TaskBoard, Tarea, TareaId};
use crate::workspace::Workspace;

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
    let base = std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));
    base.join("TaskFlow").join("taskflow.db")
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
        let mut statement = connection
            .prepare("SELECT id, entorno_id, name, board FROM proyectos ORDER BY id")?;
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
        let mut statement =
            connection.prepare(
                "SELECT id, proyecto_id, title, done, board, kanban_column FROM tareas ORDER BY id",
            )?;
        let rows = statement.query_map([], |row| {
            let board = TaskBoard::from_key(&row.get::<_, String>(4)?);
            let column = row
                .get::<_, Option<String>>(5)?
                .as_deref()
                .map(KanbanColumn::from_key)
                .unwrap_or(KanbanColumn::Todo);
            Ok(Tarea::restore(
                TareaId::new(row.get::<_, i64>(0)? as u64),
                ProyectoId::new(row.get::<_, i64>(1)? as u64),
                row.get(2)?,
                board,
                row.get::<_, i64>(3)? != 0,
                column,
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
        let mut insert =
            transaction.prepare("INSERT INTO entornos (id, name) VALUES (?1, ?2)")?;
        for entorno in workspace.entornos() {
            insert.execute((entorno.id().get() as i64, entorno.name()))?;
        }
    }
    {
        let mut insert = transaction
            .prepare("INSERT INTO proyectos (id, entorno_id, name, board) VALUES (?1, ?2, ?3, ?4)")?;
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
        let mut insert = transaction
            .prepare(
                "INSERT INTO tareas (id, proyecto_id, title, done, board, kanban_column)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            )?;
        for tarea in workspace.tareas() {
            insert.execute((
                tarea.id().get() as i64,
                tarea.proyecto_id().get() as i64,
                tarea.title(),
                i64::from(tarea.done()),
                tarea.board().as_key(),
                tarea.column().map(KanbanColumn::as_key),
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

fn ensure_schema(connection: &Connection) -> rusqlite::Result<()> {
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
            kanban_column TEXT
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
