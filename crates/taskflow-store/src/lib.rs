use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

use rusqlite::{Connection, OptionalExtension};
use taskflow_core::{
    AccentColor, Cita, CitaId, DEFAULT_KANBAN_COLUMNS, Entorno, EntornoId, KanbanColumn,
    KanbanColumnDef, KanbanColumnId, Priority, Proyecto, ProyectoId, Recurrence, Subtarea,
    SubtareaId, Tarea, TareaId, TaskBoard, TimeOfDay, Workspace,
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
    let _ = connection.pragma_update(None, "foreign_keys", "ON");
    read_app(&connection).map_err(|_| LoadError::Corrupt)
}

pub fn save(path: &Path, workspace: &Workspace, prefs: &UiPrefs) -> Result<(), SaveError> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|_| SaveError::Io)?;
    }

    let mut connection = Connection::open(path).map_err(|_| SaveError::Database)?;
    let _ = connection.pragma_update(None, "foreign_keys", "ON");
    write_app(&mut connection, workspace, prefs).map_err(|_| SaveError::Database)
}

fn read_app(connection: &Connection) -> rusqlite::Result<LoadedApp> {
    ensure_schema(connection)?;

    let mut entornos = Vec::new();
    {
        let mut statement =
            connection.prepare("SELECT id, name, color, icon FROM entornos ORDER BY id")?;
        let rows = statement.query_map([], |row| {
            let color = AccentColor::from_key(&row.get::<_, String>(2)?);
            let icon: Option<String> = row.get(3)?;
            Ok(Entorno::restore(
                EntornoId::new(row.get::<_, i64>(0)? as u64),
                row.get(1)?,
                color,
                icon,
            ))
        })?;
        for row in rows {
            entornos.push(row?);
        }
    }

    let mut proyectos = Vec::new();
    {
        let mut statement = connection.prepare(
            "SELECT id, entorno_id, name, board, color, icon, archived FROM proyectos ORDER BY id",
        )?;
        let rows = statement.query_map([], |row| {
            let color = AccentColor::from_key(&row.get::<_, String>(4)?);
            let icon: Option<String> = row.get(5)?;
            Ok(Proyecto::restore_with_archived(
                ProyectoId::new(row.get::<_, i64>(0)? as u64),
                EntornoId::new(row.get::<_, i64>(1)? as u64),
                row.get(2)?,
                TaskBoard::from_key(&row.get::<_, String>(3)?),
                color,
                icon,
                row.get::<_, i64>(6)? != 0,
            ))
        })?;
        for row in rows {
            proyectos.push(row?);
        }
    }

    let mut kanban_columns = Vec::new();
    {
        let mut statement = connection.prepare(
            "SELECT id, proyecto_id, name, position, is_done
             FROM kanban_columns ORDER BY proyecto_id, position, id",
        )?;
        let rows = statement.query_map([], |row| {
            Ok(KanbanColumnDef::restore(
                KanbanColumnId::new(row.get::<_, i64>(0)? as u64),
                ProyectoId::new(row.get::<_, i64>(1)? as u64),
                row.get(2)?,
                row.get::<_, i64>(3)?.max(0) as usize,
                row.get::<_, i64>(4)? != 0,
            ))
        })?;
        for row in rows {
            kanban_columns.push(row?);
        }
    }

    let mut subtareas_by_tarea: HashMap<u64, Vec<Subtarea>> = HashMap::new();
    {
        let mut statement = connection.prepare(
            "SELECT id, tarea_id, title, done
             FROM subtareas ORDER BY tarea_id, position, id",
        )?;
        let rows = statement.query_map([], |row| {
            Ok((
                row.get::<_, i64>(1)? as u64,
                Subtarea::restore(
                    SubtareaId::new(row.get::<_, i64>(0)? as u64),
                    row.get(2)?,
                    row.get::<_, i64>(3)? != 0,
                ),
            ))
        })?;
        for row in rows {
            let (tarea_id, sub) = row?;
            subtareas_by_tarea.entry(tarea_id).or_default().push(sub);
        }
    }

    let mut tareas = Vec::new();
    {
        let mut statement = connection.prepare(
            "SELECT id, proyecto_id, title, done, board, kanban_column, column_id, priority, due_date, notes, tags, recurrence, recurrence_day
             FROM tareas ORDER BY position, id",
        )?;
        let rows = statement.query_map([], |row| {
            let tarea_id_raw = row.get::<_, i64>(0)? as u64;
            let board = TaskBoard::from_key(&row.get::<_, String>(4)?);
            let column = row
                .get::<_, Option<String>>(5)?
                .as_deref()
                .map(KanbanColumn::from_key)
                .unwrap_or(KanbanColumn::Todo);
            let column_id = row
                .get::<_, Option<i64>>(6)?
                .map(|id| KanbanColumnId::new(id as u64));
            let priority = Priority::from_u8(row.get::<_, i64>(7)?.clamp(0, 255) as u8);
            let due_date: Option<String> = row.get(8)?;
            let notes: String = row.get(9)?;
            let tags_json: String = row.get(10)?;
            let tags: Vec<String> = serde_json::from_str(&tags_json).unwrap_or_default();
            let recurrence = Recurrence::parse(&row.get::<_, String>(11)?);
            let recurrence_day = row
                .get::<_, Option<i64>>(12)?
                .and_then(|day| u8::try_from(day).ok());
            let subs = subtareas_by_tarea.remove(&tarea_id_raw).unwrap_or_default();
            Ok(Tarea::restore_with_recurrence_day(
                TareaId::new(tarea_id_raw),
                ProyectoId::new(row.get::<_, i64>(1)? as u64),
                row.get(2)?,
                board,
                row.get::<_, i64>(3)? != 0,
                column,
                column_id,
                priority,
                due_date,
                notes,
                tags,
                subs,
                recurrence,
                recurrence_day,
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

    let mut citas = Vec::new();
    {
        let mut statement = connection.prepare(
            "SELECT id, entorno_id, proyecto_id, title, date, start_time, end_time, location, notes, color
             FROM citas ORDER BY date, start_time, end_time, id",
        )?;
        let rows = statement.query_map([], |row| {
            let start_raw: String = row.get(5)?;
            let end_raw: String = row.get(6)?;
            let Some(start_time) = TimeOfDay::parse(&start_raw) else {
                return Ok(None);
            };
            let Some(end_time) = TimeOfDay::parse(&end_raw) else {
                return Ok(None);
            };
            if end_time <= start_time {
                return Ok(None);
            }
            let date: String = row.get(4)?;
            if !taskflow_core::is_valid_iso_date(&date) {
                return Ok(None);
            }
            let title: String = row.get(3)?;
            if title.trim().is_empty() {
                return Ok(None);
            }
            let color = AccentColor::from_key(&row.get::<_, String>(9)?);
            Ok(Some(Cita::restore(
                CitaId::new(row.get::<_, i64>(0)? as u64),
                EntornoId::new(row.get::<_, i64>(1)? as u64),
                row.get::<_, Option<i64>>(2)?
                    .map(|id| ProyectoId::new(id as u64)),
                title,
                date,
                start_time,
                end_time,
                row.get(7)?,
                row.get(8)?,
                color,
            )))
        })?;
        for row in rows {
            if let Some(cita) = row? {
                citas.push(cita);
            }
        }
    }

    Ok(LoadedApp {
        workspace: Workspace::restore_with_citas(
            entornos,
            proyectos,
            kanban_columns,
            tareas,
            citas,
        ),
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
    transaction.execute("DELETE FROM citas", [])?;
    transaction.execute("DELETE FROM subtareas", [])?;
    transaction.execute("DELETE FROM tareas", [])?;
    transaction.execute("DELETE FROM kanban_columns", [])?;
    transaction.execute("DELETE FROM proyectos", [])?;
    transaction.execute("DELETE FROM entornos", [])?;

    {
        let mut insert = transaction.prepare(
            "INSERT INTO entornos (id, name, color, icon) VALUES (?1, ?2, ?3, ?4)",
        )?;
        for entorno in workspace.entornos() {
            insert.execute((
                entorno.id().get() as i64,
                entorno.name(),
                entorno.color().as_key(),
                entorno.icon(),
            ))?;
        }
    }
    {
        let mut insert = transaction.prepare(
            "INSERT INTO proyectos (id, entorno_id, name, board, color, icon, archived) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        )?;
        for proyecto in workspace.proyectos() {
            insert.execute((
                proyecto.id().get() as i64,
                proyecto.entorno_id().get() as i64,
                proyecto.name(),
                proyecto.board().as_key(),
                proyecto.color().as_key(),
                proyecto.icon(),
                i64::from(proyecto.is_archived()),
            ))?;
        }
    }
    {
        let mut insert = transaction.prepare(
            "INSERT INTO kanban_columns (id, proyecto_id, name, position, is_done)
             VALUES (?1, ?2, ?3, ?4, ?5)",
        )?;
        for col in workspace.kanban_columns() {
            insert.execute((
                col.id().get() as i64,
                col.proyecto_id().get() as i64,
                col.name(),
                col.position() as i64,
                i64::from(col.is_done()),
            ))?;
        }
    }
    {
        let mut insert = transaction.prepare(
            "INSERT INTO tareas (
                id, proyecto_id, title, done, board, kanban_column, column_id, priority, due_date, notes, tags, position, recurrence, recurrence_day
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14)",
        )?;
        for (position, tarea) in workspace.tareas().iter().enumerate() {
            let tags_json = serde_json::to_string(tarea.tags()).unwrap_or_else(|_| "[]".to_owned());
            insert.execute((
                tarea.id().get() as i64,
                tarea.proyecto_id().get() as i64,
                tarea.title(),
                i64::from(tarea.done()),
                tarea.board().as_key(),
                tarea.column().map(KanbanColumn::as_key),
                tarea.column_id().map(|id| id.get() as i64),
                i64::from(tarea.priority().as_u8()),
                tarea.due_date(),
                tarea.notes(),
                tags_json,
                position as i64,
                tarea.recurrence().as_str(),
                tarea.recurrence_day().map(i64::from),
            ))?;
        }
    }
    {
        let mut insert = transaction.prepare(
            "INSERT INTO subtareas (id, tarea_id, title, done, position)
             VALUES (?1, ?2, ?3, ?4, ?5)",
        )?;
        for tarea in workspace.tareas() {
            for (pos, sub) in tarea.subtareas().iter().enumerate() {
                insert.execute((
                    sub.id().get() as i64,
                    tarea.id().get() as i64,
                    sub.title(),
                    i64::from(sub.done()),
                    pos as i64,
                ))?;
            }
        }
    }

    {
        let mut insert = transaction.prepare(
            "INSERT INTO citas (
                id, entorno_id, proyecto_id, title, date, start_time, end_time, location, notes, color
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
        )?;
        for cita in workspace.citas() {
            insert.execute((
                cita.id().get() as i64,
                cita.entorno_id().get() as i64,
                cita.proyecto_id().map(|id| id.get() as i64),
                cita.title(),
                cita.date(),
                cita.start_time().format(),
                cita.end_time().format(),
                cita.location(),
                cita.notes(),
                cita.color().as_key(),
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

const SCHEMA_VERSION: i32 = 8;

fn schema_version(connection: &Connection) -> rusqlite::Result<i32> {
    connection.query_row("PRAGMA user_version", [], |row| row.get(0))
}

fn ensure_schema(connection: &Connection) -> rusqlite::Result<()> {
    let current = schema_version(connection)?;
    if current >= SCHEMA_VERSION {
        return Ok(());
    }

    connection.execute_batch(
        "CREATE TABLE IF NOT EXISTS entornos (
            id INTEGER PRIMARY KEY,
            name TEXT NOT NULL,
            color TEXT NOT NULL DEFAULT 'default',
            icon TEXT
         );
         CREATE TABLE IF NOT EXISTS proyectos (
            id INTEGER PRIMARY KEY,
            entorno_id INTEGER NOT NULL,
            name TEXT NOT NULL,
            board TEXT NOT NULL DEFAULT 'checklist',
            color TEXT NOT NULL DEFAULT 'default',
            icon TEXT
         );
         CREATE TABLE IF NOT EXISTS kanban_columns (
            id INTEGER PRIMARY KEY,
            proyecto_id INTEGER NOT NULL,
            name TEXT NOT NULL,
            position INTEGER NOT NULL,
            is_done INTEGER NOT NULL DEFAULT 0
         );
         CREATE TABLE IF NOT EXISTS tareas (
            id INTEGER PRIMARY KEY,
            proyecto_id INTEGER NOT NULL,
            title TEXT NOT NULL,
            done INTEGER NOT NULL,
            board TEXT NOT NULL DEFAULT 'checklist',
            kanban_column TEXT,
            column_id INTEGER,
            priority INTEGER NOT NULL DEFAULT 0,
            due_date TEXT,
            notes TEXT NOT NULL DEFAULT '',
            tags TEXT NOT NULL DEFAULT '[]'
         );
         CREATE TABLE IF NOT EXISTS subtareas (
            id INTEGER PRIMARY KEY,
            tarea_id INTEGER NOT NULL REFERENCES tareas(id) ON DELETE CASCADE,
            title TEXT NOT NULL,
            done INTEGER NOT NULL DEFAULT 0,
            position INTEGER NOT NULL DEFAULT 0
         );
         CREATE TABLE IF NOT EXISTS citas (
            id INTEGER PRIMARY KEY,
            entorno_id INTEGER NOT NULL REFERENCES entornos(id) ON DELETE CASCADE,
            proyecto_id INTEGER REFERENCES proyectos(id) ON DELETE SET NULL,
            title TEXT NOT NULL,
            date TEXT NOT NULL,
            start_time TEXT NOT NULL,
            end_time TEXT NOT NULL,
            location TEXT NOT NULL DEFAULT '',
            notes TEXT NOT NULL DEFAULT '',
            color TEXT NOT NULL DEFAULT 'default'
         );
         CREATE INDEX IF NOT EXISTS idx_citas_entorno_date
            ON citas(entorno_id, date, start_time);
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
        "entornos",
        "color",
        "TEXT NOT NULL DEFAULT 'default'",
    )?;
    ensure_column(connection, "entornos", "icon", "TEXT")?;
    ensure_column(
        connection,
        "proyectos",
        "board",
        "TEXT NOT NULL DEFAULT 'checklist'",
    )?;
    ensure_column(
        connection,
        "proyectos",
        "color",
        "TEXT NOT NULL DEFAULT 'default'",
    )?;
    ensure_column(connection, "proyectos", "icon", "TEXT")?;
    ensure_column(
        connection,
        "tareas",
        "board",
        "TEXT NOT NULL DEFAULT 'checklist'",
    )?;
    ensure_column(connection, "tareas", "kanban_column", "TEXT")?;
    ensure_column(connection, "tareas", "column_id", "INTEGER")?;
    ensure_column(
        connection,
        "tareas",
        "priority",
        "INTEGER NOT NULL DEFAULT 0",
    )?;
    ensure_column(connection, "tareas", "due_date", "TEXT")?;
    ensure_column(connection, "tareas", "notes", "TEXT NOT NULL DEFAULT ''")?;
    ensure_column(connection, "tareas", "tags", "TEXT NOT NULL DEFAULT '[]'")?;
    ensure_column(
        connection,
        "proyectos",
        "archived",
        "INTEGER NOT NULL DEFAULT 0",
    )?;
    let added_position = ensure_column(
        connection,
        "tareas",
        "position",
        "INTEGER NOT NULL DEFAULT 0",
    )?;
    if added_position && current > 0 {
        backfill_tarea_positions(connection)?;
    }
    ensure_column(
        connection,
        "tareas",
        "recurrence",
        "TEXT NOT NULL DEFAULT 'none'",
    )?;
    ensure_column(connection, "tareas", "recurrence_day", "INTEGER")?;

    if current < 3 {
        migrate_v2_to_v3_columns(connection)?;
    }

    connection.pragma_update(None, "user_version", SCHEMA_VERSION)?;
    Ok(())
}

fn migrate_v2_to_v3_columns(connection: &Connection) -> rusqlite::Result<()> {
    let project_ids: Vec<i64> = {
        let mut stmt = connection.prepare("SELECT id FROM proyectos ORDER BY id")?;
        stmt.query_map([], |row| row.get(0))?
            .collect::<Result<Vec<_>, _>>()?
    };

    let mut next_col_id: i64 = connection
        .query_row(
            "SELECT COALESCE(MAX(id), 0) + 1 FROM kanban_columns",
            [],
            |row| row.get(0),
        )?;

    for project_id in project_ids {
        let existing_count: i64 = connection.query_row(
            "SELECT COUNT(*) FROM kanban_columns WHERE proyecto_id = ?1",
            [project_id],
            |row| row.get(0),
        )?;

        let mut seeded_ids = [0i64; 3];
        if existing_count == 0 {
            for (pos, (name, is_done, _)) in DEFAULT_KANBAN_COLUMNS.into_iter().enumerate() {
                let col_id = next_col_id;
                next_col_id += 1;
                connection.execute(
                    "INSERT INTO kanban_columns (id, proyecto_id, name, position, is_done)
                     VALUES (?1, ?2, ?3, ?4, ?5)",
                    (col_id, project_id, name, pos as i64, i64::from(is_done)),
                )?;
                seeded_ids[pos] = col_id;
            }
        } else {
            let mut stmt = connection.prepare(
                "SELECT id FROM kanban_columns WHERE proyecto_id = ?1 ORDER BY position, id",
            )?;
            let ids: Vec<i64> = stmt
                .query_map([project_id], |row| row.get(0))?
                .collect::<Result<Vec<_>, _>>()?;
            seeded_ids[0] = ids.first().copied().unwrap_or(0);
            seeded_ids[1] = ids.get(1).copied().unwrap_or(seeded_ids[0]);
            seeded_ids[2] = ids.last().copied().unwrap_or(seeded_ids[0]);
        }

        // Map legacy Kanban tasks without column_id to the seeded columns
        let legacy_tasks: Vec<(i64, Option<String>)> = {
            let mut stmt = connection.prepare(
                "SELECT id, kanban_column FROM tareas
                 WHERE proyecto_id = ?1 AND board = 'kanban' AND column_id IS NULL",
            )?;
            stmt.query_map([project_id], |row| Ok((row.get(0)?, row.get(1)?)))?
                .collect::<Result<Vec<_>, _>>()?
        };
        for (task_id, legacy_col) in legacy_tasks {
            let col_id = match legacy_col.as_deref() {
                Some("doing") => seeded_ids[1],
                Some("done") => seeded_ids[2],
                _ => seeded_ids[0],
            };
            if col_id > 0 {
                connection.execute(
                    "UPDATE tareas SET column_id = ?1 WHERE id = ?2",
                    (col_id, task_id),
                )?;
            }
        }
    }

    Ok(())
}

/// Gives existing tasks a position that preserves their previous order (by id).
fn backfill_tarea_positions(connection: &Connection) -> rusqlite::Result<()> {
    let ids: Vec<i64> = {
        let mut stmt = connection.prepare("SELECT id FROM tareas ORDER BY id")?;
        stmt.query_map([], |row| row.get(0))?
            .collect::<Result<Vec<_>, _>>()?
    };
    for (position, id) in ids.into_iter().enumerate() {
        connection.execute(
            "UPDATE tareas SET position = ?1 WHERE id = ?2",
            (position as i64, id),
        )?;
    }
    Ok(())
}

/// Adds a column when missing. Returns whether the column was added.
fn ensure_column(
    connection: &Connection,
    table: &str,
    column: &str,
    declaration: &str,
) -> rusqlite::Result<bool> {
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
    Ok(!exists)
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
                recurrence: Recurrence::None,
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
        assert_eq!(version, SCHEMA_VERSION);

        let _ = fs::remove_file(&path);
    }

    #[test]
    fn migrates_v2_database_to_v3_preserving_tasks_and_seeding_columns() {
        let dir = std::env::temp_dir().join(format!(
            "obriva-v2-to-v3-{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir_all(&dir).unwrap();
        let db = dir.join("obriva.db");

        // Create a v2 database directly via SQL
        {
            let conn = Connection::open(&db).unwrap();
            conn.execute_batch(
                "CREATE TABLE entornos (id INTEGER PRIMARY KEY, name TEXT NOT NULL);
                 CREATE TABLE proyectos (id INTEGER PRIMARY KEY, entorno_id INTEGER NOT NULL, name TEXT NOT NULL, board TEXT NOT NULL DEFAULT 'checklist');
                 CREATE TABLE tareas (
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
                 CREATE TABLE app_state (
                    id INTEGER PRIMARY KEY CHECK (id = 1),
                    selected_entorno INTEGER,
                    selected_proyecto INTEGER,
                    sidebar_position TEXT NOT NULL,
                    sidebar_expanded INTEGER NOT NULL,
                    sidebar_size REAL NOT NULL
                 );
                 INSERT INTO entornos (id, name) VALUES (1, 'Trabajo');
                 INSERT INTO proyectos (id, entorno_id, name, board) VALUES (10, 1, 'Obriva', 'kanban');
                 INSERT INTO tareas (id, proyecto_id, title, done, board, kanban_column, priority, due_date, notes, tags)
                 VALUES
                    (100, 10, 'Backlog item', 0, 'kanban', 'todo', 1, '2026-12-28', 'note', '[]'),
                    (101, 10, 'In progress', 0, 'kanban', 'doing', 2, NULL, '', '[]'),
                    (102, 10, 'Shipped', 0, 'kanban', 'done', 3, '2026-12-27', '', '[]');
                 PRAGMA user_version = 2;",
            )
            .unwrap();
        }

        let loaded = load(&db).expect("v2 database should migrate cleanly to v3");
        let conn = Connection::open(&db).unwrap();
        let version: i32 = conn
            .query_row("PRAGMA user_version", [], |row| row.get(0))
            .unwrap();
        assert_eq!(version, SCHEMA_VERSION);

        let ws = loaded.workspace;
        let p = ProyectoId::new(10);
        assert_eq!(ws.entorno(EntornoId::new(1)).unwrap().color(), AccentColor::Default);
        assert_eq!(ws.proyecto(p).unwrap().color(), AccentColor::Default);

        let cols = ws.kanban_columns_of(p);
        assert_eq!(cols.len(), 3);
        assert_eq!(cols[0].name(), "To do");
        assert_eq!(cols[1].name(), "Doing");
        assert_eq!(cols[2].name(), "Done");
        assert!(cols[2].is_done());

        assert_eq!(ws.tarea(TareaId::new(100)).unwrap().column_id(), Some(cols[0].id()));
        assert_eq!(ws.tarea(TareaId::new(101)).unwrap().column_id(), Some(cols[1].id()));
        assert_eq!(ws.tarea(TareaId::new(102)).unwrap().column_id(), Some(cols[2].id()));
        assert!(ws.is_tarea_completed(ws.tarea(TareaId::new(102)).unwrap()));

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn round_trips_colors_icons_and_custom_kanban_columns() {
        let dir = std::env::temp_dir().join(format!(
            "obriva-v3-roundtrip-{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let db = dir.join("obriva.db");

        let mut ws = Workspace::new();
        let e = ws.create_entorno("Personal").unwrap();
        ws.set_entorno_appearance(e, AccentColor::Indigo, Some("★".into()))
            .unwrap();
        let p = ws.create_proyecto(e, "App").unwrap();
        ws.set_proyecto_appearance(p, AccentColor::Green, Some("⚡".into()))
            .unwrap();
        ws.set_proyecto_board(p, TaskBoard::Kanban).unwrap();
        let review = ws.add_kanban_column(p, "Review", false).unwrap();
        ws.move_kanban_column(review, -1).unwrap();
        let card = ws
            .create_kanban_tarea_in_column(p, "Check PR", review)
            .unwrap();

        save(&db, &ws, &UiPrefs::default()).unwrap();
        let loaded = load(&db).unwrap().workspace;

        assert_eq!(loaded.entorno(e).unwrap().color(), AccentColor::Indigo);
        assert_eq!(loaded.entorno(e).unwrap().icon(), Some("★"));
        assert_eq!(loaded.proyecto(p).unwrap().color(), AccentColor::Green);
        assert_eq!(loaded.proyecto(p).unwrap().icon(), Some("⚡"));

        let cols = loaded.kanban_columns_of(p);
        assert_eq!(cols.len(), 4);
        assert_eq!(cols[2].id(), review);
        assert_eq!(cols[2].name(), "Review");
        assert_eq!(loaded.tarea(card).unwrap().column_id(), Some(review));

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn migrates_v3_database_to_v4_and_persists_subtareas() {
        let dir = std::env::temp_dir().join(format!(
            "obriva-v3-to-v4-{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir_all(&dir).unwrap();
        let db = dir.join("obriva.db");

        {
            let conn = Connection::open(&db).unwrap();
            conn.execute_batch(
                "CREATE TABLE entornos (id INTEGER PRIMARY KEY, name TEXT NOT NULL, color TEXT NOT NULL DEFAULT 'default', icon TEXT);
                 CREATE TABLE proyectos (id INTEGER PRIMARY KEY, entorno_id INTEGER NOT NULL, name TEXT NOT NULL, board TEXT NOT NULL DEFAULT 'checklist', color TEXT NOT NULL DEFAULT 'default', icon TEXT);
                 CREATE TABLE kanban_columns (id INTEGER PRIMARY KEY, proyecto_id INTEGER NOT NULL, name TEXT NOT NULL, position INTEGER NOT NULL, is_done INTEGER NOT NULL DEFAULT 0);
                 CREATE TABLE tareas (
                    id INTEGER PRIMARY KEY,
                    proyecto_id INTEGER NOT NULL,
                    title TEXT NOT NULL,
                    done INTEGER NOT NULL,
                    board TEXT NOT NULL DEFAULT 'checklist',
                    kanban_column TEXT,
                    column_id INTEGER,
                    priority INTEGER NOT NULL DEFAULT 0,
                    due_date TEXT,
                    notes TEXT NOT NULL DEFAULT '',
                    tags TEXT NOT NULL DEFAULT '[]'
                 );
                 CREATE TABLE app_state (
                    id INTEGER PRIMARY KEY CHECK (id = 1),
                    selected_entorno INTEGER,
                    selected_proyecto INTEGER,
                    sidebar_position TEXT NOT NULL,
                    sidebar_expanded INTEGER NOT NULL,
                    sidebar_size REAL NOT NULL
                 );
                 INSERT INTO entornos (id, name, color, icon) VALUES (1, 'Trabajo', 'blue', NULL);
                 INSERT INTO proyectos (id, entorno_id, name, board, color, icon) VALUES (10, 1, 'Obriva', 'checklist', 'teal', NULL);
                 INSERT INTO kanban_columns (id, proyecto_id, name, position, is_done) VALUES (1, 10, 'To do', 0, 0), (2, 10, 'Doing', 1, 0), (3, 10, 'Done', 2, 1);
                 INSERT INTO tareas (id, proyecto_id, title, done, board, kanban_column, column_id, priority, due_date, notes, tags)
                 VALUES (100, 10, 'Release v0.2', 0, 'checklist', NULL, NULL, 2, '2026-12-30', '', '[]');
                 PRAGMA user_version = 3;",
            )
            .unwrap();
        }

        let mut loaded = load(&db).expect("v3 database should migrate cleanly to v4");
        let conn = Connection::open(&db).unwrap();
        let version: i32 = conn
            .query_row("PRAGMA user_version", [], |row| row.get(0))
            .unwrap();
        assert_eq!(version, SCHEMA_VERSION);

        let tid = TareaId::new(100);
        assert!(loaded.workspace.tarea(tid).unwrap().subtareas().is_empty());

        let s1 = loaded.workspace.create_subtarea(tid, "Write docs").unwrap();
        let s2 = loaded.workspace.create_subtarea(tid, "Run tests").unwrap();
        loaded.workspace.toggle_subtarea(tid, s2).unwrap();
        loaded.workspace.move_subtarea(tid, s2, -1).unwrap();

        save(&db, &loaded.workspace, &loaded.prefs).unwrap();
        let reloaded = load(&db).unwrap().workspace;
        let subs = reloaded.tarea(tid).unwrap().subtareas();
        assert_eq!(subs.len(), 2);
        assert_eq!(subs[0].id(), s2);
        assert_eq!(subs[0].title(), "Run tests");
        assert!(subs[0].done());
        assert_eq!(subs[1].id(), s1);
        assert_eq!(subs[1].title(), "Write docs");
        assert!(!subs[1].done());

        // Deleting parent task cascades and removes subtasks from SQLite
        let mut ws = reloaded;
        ws.delete_tarea(tid).unwrap();
        save(&db, &ws, &loaded.prefs).unwrap();
        let remaining_subs: i64 = conn
            .query_row("SELECT COUNT(*) FROM subtareas", [], |row| row.get(0))
            .unwrap();
        assert_eq!(remaining_subs, 0);

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn migrates_v4_database_to_v5_and_persists_archive_and_task_order() {
        let dir = std::env::temp_dir().join(format!(
            "obriva-v4-to-v5-{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir_all(&dir).unwrap();
        let db = dir.join("obriva.db");

        {
            let conn = Connection::open(&db).unwrap();
            conn.execute_batch(
                "CREATE TABLE entornos (id INTEGER PRIMARY KEY, name TEXT NOT NULL, color TEXT NOT NULL DEFAULT 'default', icon TEXT);
                 CREATE TABLE proyectos (id INTEGER PRIMARY KEY, entorno_id INTEGER NOT NULL, name TEXT NOT NULL, board TEXT NOT NULL DEFAULT 'checklist', color TEXT NOT NULL DEFAULT 'default', icon TEXT);
                 CREATE TABLE kanban_columns (id INTEGER PRIMARY KEY, proyecto_id INTEGER NOT NULL, name TEXT NOT NULL, position INTEGER NOT NULL, is_done INTEGER NOT NULL DEFAULT 0);
                 CREATE TABLE tareas (
                    id INTEGER PRIMARY KEY,
                    proyecto_id INTEGER NOT NULL,
                    title TEXT NOT NULL,
                    done INTEGER NOT NULL,
                    board TEXT NOT NULL DEFAULT 'checklist',
                    kanban_column TEXT,
                    column_id INTEGER,
                    priority INTEGER NOT NULL DEFAULT 0,
                    due_date TEXT,
                    notes TEXT NOT NULL DEFAULT '',
                    tags TEXT NOT NULL DEFAULT '[]'
                 );
                 CREATE TABLE subtareas (
                    id INTEGER PRIMARY KEY,
                    tarea_id INTEGER NOT NULL REFERENCES tareas(id) ON DELETE CASCADE,
                    title TEXT NOT NULL,
                    done INTEGER NOT NULL DEFAULT 0,
                    position INTEGER NOT NULL DEFAULT 0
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
                 INSERT INTO proyectos (id, entorno_id, name, board) VALUES (10, 1, 'Obriva', 'checklist'), (11, 1, 'Otro', 'checklist');
                 INSERT INTO kanban_columns (id, proyecto_id, name, position, is_done) VALUES (1, 10, 'To do', 0, 0), (2, 10, 'Doing', 1, 0), (3, 10, 'Done', 2, 1);
                 INSERT INTO tareas (id, proyecto_id, title, done) VALUES (5, 10, 'First', 0), (2, 10, 'Second', 0), (9, 10, 'Third', 0);
                 PRAGMA user_version = 4;",
            )
            .unwrap();
        }

        let loaded = load(&db).expect("v4 database should migrate cleanly to v5");
        let conn = Connection::open(&db).unwrap();
        let version: i32 = conn
            .query_row("PRAGMA user_version", [], |row| row.get(0))
            .unwrap();
        assert_eq!(version, SCHEMA_VERSION);

        let mut ws = loaded.workspace;
        let p = ProyectoId::new(10);
        // Existing order (by id) is preserved by the backfill.
        let order: Vec<&str> = ws.tareas_of(p).iter().map(|t| t.title()).collect();
        assert_eq!(order, vec!["Second", "First", "Third"]);
        assert!(!ws.proyecto(p).unwrap().is_archived());

        // Custom order + archived state survive a save/reload.
        ws.move_tarea_order(TareaId::new(9), -1).unwrap();
        ws.move_tarea_order(TareaId::new(9), -1).unwrap();
        ws.set_proyecto_archived(ProyectoId::new(11), true).unwrap();
        save(&db, &ws, &loaded.prefs).unwrap();

        let reloaded = load(&db).unwrap().workspace;
        let order: Vec<&str> = reloaded.tareas_of(p).iter().map(|t| t.title()).collect();
        assert_eq!(order, vec!["Third", "Second", "First"]);
        assert!(reloaded.proyecto(ProyectoId::new(11)).unwrap().is_archived());
        assert!(!reloaded.proyecto(p).unwrap().is_archived());

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn migrates_v5_database_to_v6_and_roundtrips_citas() {
        let dir = std::env::temp_dir().join(format!(
            "obriva-store-v6-test-{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("obriva.db");

        // Create a v5 database without the citas table.
        {
            let conn = Connection::open(&path).unwrap();
            conn.execute_batch(
                "CREATE TABLE entornos (id INTEGER PRIMARY KEY, name TEXT NOT NULL, color TEXT NOT NULL DEFAULT 'default', icon TEXT);
                 CREATE TABLE proyectos (id INTEGER PRIMARY KEY, entorno_id INTEGER NOT NULL, name TEXT NOT NULL, board TEXT NOT NULL DEFAULT 'checklist', color TEXT NOT NULL DEFAULT 'default', icon TEXT, archived INTEGER NOT NULL DEFAULT 0);
                 CREATE TABLE kanban_columns (id INTEGER PRIMARY KEY, proyecto_id INTEGER NOT NULL, name TEXT NOT NULL, position INTEGER NOT NULL, is_done INTEGER NOT NULL DEFAULT 0);
                 CREATE TABLE tareas (id INTEGER PRIMARY KEY, proyecto_id INTEGER NOT NULL, title TEXT NOT NULL, done INTEGER NOT NULL, board TEXT NOT NULL DEFAULT 'checklist', kanban_column TEXT, column_id INTEGER, priority INTEGER NOT NULL DEFAULT 0, due_date TEXT, notes TEXT NOT NULL DEFAULT '', tags TEXT NOT NULL DEFAULT '[]', position INTEGER NOT NULL DEFAULT 0);
                 CREATE TABLE subtareas (id INTEGER PRIMARY KEY, tarea_id INTEGER NOT NULL, title TEXT NOT NULL, done INTEGER NOT NULL DEFAULT 0, position INTEGER NOT NULL DEFAULT 0);
                 CREATE TABLE app_state (id INTEGER PRIMARY KEY CHECK (id = 1), selected_entorno INTEGER, selected_proyecto INTEGER, sidebar_position TEXT NOT NULL, sidebar_expanded INTEGER NOT NULL, sidebar_size REAL NOT NULL);
                 INSERT INTO entornos (id, name) VALUES (1, 'Trabajo');
                 INSERT INTO proyectos (id, entorno_id, name) VALUES (1, 1, 'Alpha');
                 PRAGMA user_version = 5;",
            )
            .unwrap();
        }

        // Loading upgrades v5 -> v6 cleanly with zero citas.
        let mut loaded = load(&path).unwrap();
        assert!(loaded.workspace.citas().is_empty());
        {
            let conn = Connection::open(&path).unwrap();
            assert_eq!(schema_version(&conn).unwrap(), SCHEMA_VERSION);
        }

        // Add citas and save/reload round-trip.
        let e1 = EntornoId::new(1);
        let p1 = ProyectoId::new(1);
        let c1 = loaded
            .workspace
            .add_cita(taskflow_core::CitaDetails {
                entorno_id: e1,
                proyecto_id: Some(p1),
                title: "Reunión semanal".to_owned(),
                date: "2026-12-27".to_owned(),
                start_time: "09:30".to_owned(),
                end_time: "10:15".to_owned(),
                location: "Sala A".to_owned(),
                notes: "Revisar avances".to_owned(),
                color: AccentColor::Blue,
            })
            .unwrap();
        save(&path, &loaded.workspace, &loaded.prefs).unwrap();

        let reloaded = load(&path).unwrap();
        assert_eq!(reloaded.workspace.citas().len(), 1);
        let cita = reloaded.workspace.cita(c1).unwrap();
        assert_eq!(cita.title(), "Reunión semanal");
        assert_eq!(cita.date(), "2026-12-27");
        assert_eq!(cita.start_time().format(), "09:30");
        assert_eq!(cita.end_time().format(), "10:15");
        assert_eq!(cita.location(), "Sala A");
        assert_eq!(cita.notes(), "Revisar avances");
        assert_eq!(cita.color(), AccentColor::Blue);
        assert_eq!(cita.proyecto_id(), Some(p1));

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn migrates_v6_to_v7_and_persists_task_recurrence() {
        use taskflow_core::TareaDetails;

        let dir = std::env::temp_dir().join(format!(
            "obriva-store-v7-test-{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("obriva.db");

        {
            let conn = Connection::open(&path).unwrap();
            conn.execute_batch(
                "CREATE TABLE entornos (id INTEGER PRIMARY KEY, name TEXT NOT NULL, color TEXT NOT NULL DEFAULT 'default', icon TEXT);
                 CREATE TABLE proyectos (id INTEGER PRIMARY KEY, entorno_id INTEGER NOT NULL, name TEXT NOT NULL, board TEXT NOT NULL DEFAULT 'checklist', color TEXT NOT NULL DEFAULT 'default', icon TEXT, archived INTEGER NOT NULL DEFAULT 0);
                 CREATE TABLE kanban_columns (id INTEGER PRIMARY KEY, proyecto_id INTEGER NOT NULL, name TEXT NOT NULL, position INTEGER NOT NULL, is_done INTEGER NOT NULL DEFAULT 0);
                 CREATE TABLE tareas (id INTEGER PRIMARY KEY, proyecto_id INTEGER NOT NULL, title TEXT NOT NULL, done INTEGER NOT NULL, board TEXT NOT NULL DEFAULT 'checklist', kanban_column TEXT, column_id INTEGER, priority INTEGER NOT NULL DEFAULT 0, due_date TEXT, notes TEXT NOT NULL DEFAULT '', tags TEXT NOT NULL DEFAULT '[]', position INTEGER NOT NULL DEFAULT 0);
                 CREATE TABLE subtareas (id INTEGER PRIMARY KEY, tarea_id INTEGER NOT NULL, title TEXT NOT NULL, done INTEGER NOT NULL DEFAULT 0, position INTEGER NOT NULL DEFAULT 0);
                 CREATE TABLE citas (id INTEGER PRIMARY KEY, entorno_id INTEGER NOT NULL, proyecto_id INTEGER, title TEXT NOT NULL, date TEXT NOT NULL, start_time TEXT NOT NULL, end_time TEXT NOT NULL, location TEXT NOT NULL DEFAULT '', notes TEXT NOT NULL DEFAULT '', color TEXT NOT NULL DEFAULT 'default');
                 CREATE TABLE app_state (id INTEGER PRIMARY KEY CHECK (id = 1), selected_entorno INTEGER, selected_proyecto INTEGER, sidebar_position TEXT NOT NULL, sidebar_expanded INTEGER NOT NULL, sidebar_size REAL NOT NULL);
                 INSERT INTO entornos (id, name) VALUES (1, 'Personal');
                 INSERT INTO proyectos (id, entorno_id, name) VALUES (1, 1, 'Rutinas');
                 INSERT INTO tareas (id, proyecto_id, title, done, board, position) VALUES (1, 1, 'Existente', 0, 'checklist', 0);
                 PRAGMA user_version = 6;",
            )
            .unwrap();
        }

        // Loading upgrades v6 -> v7 cleanly and defaults existing tasks to Recurrence::None.
        let mut loaded = load(&path).unwrap();
        let t1 = TareaId::new(1);
        assert_eq!(loaded.workspace.tarea(t1).unwrap().recurrence(), Recurrence::None);
        {
            let conn = Connection::open(&path).unwrap();
            assert_eq!(schema_version(&conn).unwrap(), SCHEMA_VERSION);
        }

        // Updating recurrence and saving round-trips cleanly.
        loaded
            .workspace
            .update_tarea(
                t1,
                TareaDetails {
                    title: "Existente".into(),
                    priority: Priority::Medium,
                    due_date: Some("2026-12-27".into()),
                    notes: String::new(),
                    tags: Vec::new(),
                    recurrence: Recurrence::Monthly,
                },
            )
            .unwrap();
        save(&path, &loaded.workspace, &loaded.prefs).unwrap();

        let reloaded = load(&path).unwrap();
        assert_eq!(
            reloaded.workspace.tarea(t1).unwrap().recurrence(),
            Recurrence::Monthly
        );

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn loads_workspace_when_one_cita_has_an_invalid_time() {
        let path = temp_db("invalid-cita-time");
        let mut workspace = Workspace::new();
        let entorno = workspace.create_entorno("Personal").unwrap();
        let proyecto = workspace.create_proyecto(entorno, "Casa").unwrap();
        workspace.create_tarea(proyecto, "Leche").unwrap();
        save(&path, &workspace, &UiPrefs::default()).unwrap();

        {
            let conn = Connection::open(&path).unwrap();
            conn.execute(
                "INSERT INTO citas (id, entorno_id, proyecto_id, title, date, start_time, end_time, location, notes, color)
                 VALUES (1, ?1, ?2, 'Cita rota', '2026-12-28', '25:00', '26:00', '', '', 'default')",
                rusqlite::params![entorno.get() as i64, proyecto.get() as i64],
            )
            .unwrap();
        }

        let loaded = load(&path).expect("an invalid appointment time must not mark the database corrupt");
        assert_eq!(loaded.workspace.tareas().len(), 1);
        assert_eq!(loaded.workspace.tareas()[0].title(), "Leche");
        assert!(loaded.workspace.citas().is_empty());

        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn persists_monthly_recurrence_day_across_february_clamp() {
        use taskflow_core::TareaDetails;

        let path = temp_db("monthly-anchor");
        let mut workspace = Workspace::new();
        let entorno = workspace.create_entorno("Personal").unwrap();
        let proyecto = workspace.create_proyecto(entorno, "Pagos").unwrap();
        let tarea = workspace.create_tarea(proyecto, "Alquiler").unwrap();
        workspace
            .update_tarea(
                tarea,
                TareaDetails {
                    title: "Alquiler".into(),
                    priority: Priority::High,
                    due_date: Some("2026-01-31".into()),
                    notes: String::new(),
                    tags: Vec::new(),
                    recurrence: Recurrence::Monthly,
                },
            )
            .unwrap();
        let february = workspace
            .toggle_tarea_on(tarea, "2026-01-31")
            .unwrap()
            .unwrap();
        save(&path, &workspace, &UiPrefs::default()).unwrap();

        let mut loaded = load(&path).unwrap().workspace;
        assert_eq!(loaded.tarea(february).unwrap().due_date(), Some("2026-02-28"));
        assert_eq!(loaded.tarea(february).unwrap().recurrence_day(), Some(31));
        let march = loaded
            .toggle_tarea_on(february, "2026-02-28")
            .unwrap()
            .unwrap();
        assert_eq!(loaded.tarea(march).unwrap().due_date(), Some("2026-03-31"));

        let _ = std::fs::remove_file(&path);
    }
}
