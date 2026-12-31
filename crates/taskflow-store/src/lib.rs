mod instance;
mod json_backup;

use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

use rusqlite::types::Value;
use rusqlite::{Connection, OptionalExtension, Row, Transaction, TransactionBehavior};

pub use instance::{InstanceLock, InstanceLockError, acquire_instance_lock, instance_lock_path};
pub use json_backup::{
    BackupEntry, BackupImportError, BackupKind, BackupOrigin, DAILY_BACKUPS_KEPT, ImportedBackup,
    PRE_DELETE_BACKUPS_KEPT, backup_origin, import_json_backup, list_json_backups, local_timestamp,
    parse_json_backup, write_backup, write_daily_backup, write_pre_delete_backup,
};
use taskflow_core::{
    AccentColor, Cita, CitaId, CitaSchedule, DEFAULT_KANBAN_COLUMNS, Entorno, EntornoId, KanbanColumn,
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
    /// Last day the reminder of due tasks was shown.
    pub task_reminder_date: Option<String>,
    /// Minute up to which appointment reminders were delivered.
    pub last_reminder_check: Option<i64>,
    /// Whether the user was told that closing keeps Obriva in the tray.
    pub tray_hint_shown: bool,
}

impl Default for UiPrefs {
    fn default() -> Self {
        Self {
            selected_entorno: None,
            selected_proyecto: None,
            sidebar_position: "Left".to_owned(),
            sidebar_expanded: true,
            sidebar_size: 260.0,
            task_reminder_date: None,
            last_reminder_check: None,
            tray_hint_shown: false,
        }
    }
}

#[derive(Debug)]
pub struct LoadedApp {
    pub workspace: Workspace,
    pub prefs: UiPrefs,
    /// Appointments that could not be read. They stay in the database.
    pub unreadable_citas: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LoadError {
    Corrupt,
    /// A newer Obriva wrote this database. Nothing was changed.
    NewerSchema,
    /// The copy that precedes a migration failed, so nothing was migrated.
    MigrationBackup,
}

impl LoadError {
    pub fn message(self) -> &'static str {
        match self {
            Self::Corrupt => "No se pudieron cargar los datos guardados. Se inició vacío.",
            Self::NewerSchema => "Los datos son de una versión más nueva de Obriva.",
            Self::MigrationBackup => "No se pudo crear la copia previa a la actualización.",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SaveError {
    Io,
    Database,
    /// A newer Obriva wrote this database. Nothing was changed.
    NewerSchema,
}

impl SaveError {
    pub fn message(self) -> &'static str {
        match self {
            Self::Io | Self::Database => "No se pudieron guardar los cambios.",
            Self::NewerSchema => "Los datos son de una versión más nueva de Obriva.",
        }
    }
}

/// Internal failure, mapped to `LoadError` or `SaveError` at the boundary.
#[derive(Debug)]
enum StoreError {
    Database,
    NewerSchema,
    MigrationBackup,
}

impl From<rusqlite::Error> for StoreError {
    fn from(_: rusqlite::Error) -> Self {
        Self::Database
    }
}

impl From<StoreError> for LoadError {
    fn from(error: StoreError) -> Self {
        match error {
            StoreError::Database => Self::Corrupt,
            StoreError::NewerSchema => Self::NewerSchema,
            StoreError::MigrationBackup => Self::MigrationBackup,
        }
    }
}

impl From<StoreError> for SaveError {
    fn from(error: StoreError) -> Self {
        match error {
            StoreError::Database | StoreError::MigrationBackup => Self::Database,
            StoreError::NewerSchema => Self::NewerSchema,
        }
    }
}

/// Folder next to the database that holds every kind of backup.
pub const BACKUPS_DIR: &str = "backups";

fn backups_dir(db_path: &Path) -> PathBuf {
    db_path
        .parent()
        .unwrap_or_else(|| Path::new("."))
        .join(BACKUPS_DIR)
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
            unreadable_citas: 0,
        });
    }

    let connection = Connection::open(path).map_err(|_| LoadError::Corrupt)?;
    let _ = connection.pragma_update(None, "foreign_keys", "ON");
    Ok(read_app(&connection, &backups_dir(path))?)
}

pub fn save(path: &Path, workspace: &Workspace, prefs: &UiPrefs) -> Result<(), SaveError> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|_| SaveError::Io)?;
    }

    let mut connection = Connection::open(path).map_err(|_| SaveError::Database)?;
    let _ = connection.pragma_update(None, "foreign_keys", "ON");
    Ok(write_app(
        &mut connection,
        workspace,
        prefs,
        &backups_dir(path),
    )?)
}

const SELECT_CITAS: &str =
    "SELECT id, entorno_id, proyecto_id, title, date, start_time, end_time, location, notes, color,
            recurrence, repeat_until, excluded_dates, reminder
     FROM citas ORDER BY date, start_time, end_time, id";
const INSERT_CITA: &str = "INSERT INTO citas (
        id, entorno_id, proyecto_id, title, date, start_time, end_time, location, notes, color,
        recurrence, repeat_until, excluded_dates, reminder
     ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14)";
const CITA_COLUMNS: usize = 14;

/// Reads a `SELECT_CITAS` row. `None` means that its title, date or times are
/// not valid, so the app cannot show it.
fn parse_cita(row: &Row<'_>) -> rusqlite::Result<Option<Cita>> {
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
    let schedule = CitaSchedule {
        recurrence: Recurrence::parse(&row.get::<_, String>(10)?),
        until: row.get(11)?,
        reminder: row
            .get::<_, Option<i64>>(13)?
            .and_then(|minutes| u16::try_from(minutes).ok()),
    };
    let excluded = serde_json::from_str(&row.get::<_, String>(12)?).unwrap_or_default();
    let cita = Cita::restore(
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
    );
    Ok(Some(cita.with_schedule(schedule, excluded)))
}

/// Raw values of the appointments that `parse_cita` rejects.
fn read_unreadable_citas(connection: &Connection) -> rusqlite::Result<Vec<Vec<Value>>> {
    let mut statement = connection.prepare(SELECT_CITAS)?;
    let mut rows = statement.query([])?;
    let mut unreadable = Vec::new();
    while let Some(row) = rows.next()? {
        if parse_cita(row)?.is_none() {
            unreadable.push(
                (0..CITA_COLUMNS)
                    .map(|index| row.get(index))
                    .collect::<rusqlite::Result<Vec<Value>>>()?,
            );
        }
    }
    Ok(unreadable)
}

/// Puts back the appointments that the app could not read, so that a save does
/// not delete data the user never saw. As with any other appointment, they go
/// away with their space and lose the link to a deleted project.
fn restore_unreadable_citas(
    connection: &Connection,
    workspace: &Workspace,
    unreadable: Vec<Vec<Value>>,
) -> rusqlite::Result<()> {
    if unreadable.is_empty() {
        return Ok(());
    }
    let entornos: HashSet<i64> = workspace
        .entornos()
        .iter()
        .map(|entorno| entorno.id().get() as i64)
        .collect();
    let proyectos: HashSet<i64> = workspace
        .proyectos()
        .iter()
        .map(|proyecto| proyecto.id().get() as i64)
        .collect();
    let taken: HashSet<i64> = workspace
        .citas()
        .iter()
        .map(|cita| cita.id().get() as i64)
        .collect();
    let mut next_id = unreadable
        .iter()
        .filter_map(|cita| match cita[0] {
            Value::Integer(id) => Some(id),
            _ => None,
        })
        .chain(taken.iter().copied())
        .max()
        .unwrap_or(0)
        + 1;

    let mut insert = connection.prepare(INSERT_CITA)?;
    for mut cita in unreadable {
        if !matches!(cita[1], Value::Integer(id) if entornos.contains(&id)) {
            continue;
        }
        if matches!(cita[2], Value::Integer(id) if !proyectos.contains(&id)) {
            cita[2] = Value::Null;
        }
        // The workspace does not know about these rows, so it can hand out the
        // same id to a new appointment.
        if matches!(cita[0], Value::Integer(id) if taken.contains(&id)) {
            cita[0] = Value::Integer(next_id);
            next_id += 1;
        }
        insert.execute(rusqlite::params_from_iter(cita))?;
    }
    Ok(())
}

fn read_app(connection: &Connection, backups: &Path) -> Result<LoadedApp, StoreError> {
    ensure_schema(connection, backups)?;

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
            "SELECT id, proyecto_id, name, position, is_done, card_limit
             FROM kanban_columns ORDER BY proyecto_id, position, id",
        )?;
        let rows = statement.query_map([], |row| {
            Ok(KanbanColumnDef::restore(
                KanbanColumnId::new(row.get::<_, i64>(0)? as u64),
                ProyectoId::new(row.get::<_, i64>(1)? as u64),
                row.get(2)?,
                row.get::<_, i64>(3)?.max(0) as usize,
                row.get::<_, i64>(4)? != 0,
            )
            .with_limit(
                row.get::<_, Option<i64>>(5)?
                    .and_then(|limit| u16::try_from(limit).ok()),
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
            "SELECT id, proyecto_id, title, done, board, kanban_column, column_id, priority, due_date, notes, tags, recurrence, recurrence_day, completed_on, archived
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
            )
            .with_completion(row.get(13)?, row.get::<_, i64>(14)? != 0))
        })?;
        for row in rows {
            tareas.push(row?);
        }
    }

    let prefs = connection
        .query_row(
            "SELECT selected_entorno, selected_proyecto, sidebar_position, sidebar_expanded, sidebar_size,
                    task_reminder_date, tray_hint_shown, last_reminder_check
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
                    task_reminder_date: row.get(5)?,
                    tray_hint_shown: row.get::<_, i64>(6)? != 0,
                    last_reminder_check: row.get(7)?,
                })
            },
        )
        .optional()?
        .unwrap_or_default();

    let mut citas = Vec::new();
    let mut unreadable_citas = 0;
    {
        let mut statement = connection.prepare(SELECT_CITAS)?;
        let rows = statement.query_map([], parse_cita)?;
        for row in rows {
            match row? {
                Some(cita) => citas.push(cita),
                None => unreadable_citas += 1,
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
        unreadable_citas,
    })
}

fn write_app(
    connection: &mut Connection,
    workspace: &Workspace,
    prefs: &UiPrefs,
    backups: &Path,
) -> Result<(), StoreError> {
    ensure_schema(connection, backups)?;
    let transaction = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let unreadable_citas = read_unreadable_citas(&transaction)?;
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
            "INSERT INTO kanban_columns (id, proyecto_id, name, position, is_done, card_limit)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        )?;
        for col in workspace.kanban_columns() {
            insert.execute((
                col.id().get() as i64,
                col.proyecto_id().get() as i64,
                col.name(),
                col.position() as i64,
                i64::from(col.is_done()),
                col.limit().map(i64::from),
            ))?;
        }
    }
    {
        let mut insert = transaction.prepare(
            "INSERT INTO tareas (
                id, proyecto_id, title, done, board, kanban_column, column_id, priority, due_date, notes, tags, position, recurrence, recurrence_day, completed_on, archived
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16)",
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
                tarea.recurrence().key(),
                tarea.recurrence_day().map(i64::from),
                tarea.completed_on(),
                i64::from(tarea.is_archived()),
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
        let mut insert = transaction.prepare(INSERT_CITA)?;
        for cita in workspace.citas() {
            let excluded =
                serde_json::to_string(cita.excluded()).unwrap_or_else(|_| "[]".to_owned());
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
                cita.recurrence().key(),
                cita.until(),
                excluded,
                cita.reminder().map(i64::from),
            ))?;
        }
    }
    restore_unreadable_citas(&transaction, workspace, unreadable_citas)?;

    transaction.execute(
        "INSERT INTO app_state (
            id, selected_entorno, selected_proyecto, sidebar_position, sidebar_expanded, sidebar_size,
            task_reminder_date, tray_hint_shown, last_reminder_check
         ) VALUES (1, ?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
         ON CONFLICT(id) DO UPDATE SET
            selected_entorno = excluded.selected_entorno,
            selected_proyecto = excluded.selected_proyecto,
            sidebar_position = excluded.sidebar_position,
            sidebar_expanded = excluded.sidebar_expanded,
            sidebar_size = excluded.sidebar_size,
            task_reminder_date = excluded.task_reminder_date,
            tray_hint_shown = excluded.tray_hint_shown,
            last_reminder_check = excluded.last_reminder_check",
        (
            prefs.selected_entorno.map(|id| id.get() as i64),
            prefs.selected_proyecto.map(|id| id.get() as i64),
            &prefs.sidebar_position,
            i64::from(prefs.sidebar_expanded),
            prefs.sidebar_size,
            &prefs.task_reminder_date,
            i64::from(prefs.tray_hint_shown),
            prefs.last_reminder_check,
        ),
    )?;
    transaction.commit()?;
    Ok(())
}

const SCHEMA_VERSION: i32 = 10;

fn schema_version(connection: &Connection) -> rusqlite::Result<i32> {
    connection.query_row("PRAGMA user_version", [], |row| row.get(0))
}

/// Brings the database to `SCHEMA_VERSION`. A newer database is rejected: a
/// save would drop whatever this version does not know about.
fn ensure_schema(connection: &Connection, backups: &Path) -> Result<(), StoreError> {
    let current = schema_version(connection)?;
    if current > SCHEMA_VERSION {
        return Err(StoreError::NewerSchema);
    }
    if current == SCHEMA_VERSION {
        return Ok(());
    }

    let has_tables: bool = connection.query_row(
        "SELECT EXISTS (SELECT 1 FROM sqlite_master WHERE type = 'table')",
        [],
        |row| row.get(0),
    )?;
    let backup = if has_tables {
        Some(
            backup_before_migration(connection, backups, current)
                .map_err(|_| StoreError::MigrationBackup)?,
        )
    } else {
        None
    };

    // All or nothing: a failed step leaves the previous schema in place.
    let migrated = Transaction::new_unchecked(connection, TransactionBehavior::Immediate).and_then(
        |transaction| {
            migrate_schema(&transaction, current)?;
            transaction.commit()
        },
    );
    if migrated.is_err()
        && let Some(backup) = backup
        && schema_version(connection).is_ok_and(|version| version == current)
    {
        // The database is as it was, so do not pile up a copy on every launch.
        let _ = fs::remove_file(backup);
    }
    Ok(migrated?)
}

/// Copies the database to `backups/obriva-pre-migration-v<version>.db`.
fn backup_before_migration(
    connection: &Connection,
    backups: &Path,
    version: i32,
) -> Result<PathBuf, Box<dyn std::error::Error>> {
    fs::create_dir_all(backups)?;
    let name = format!("obriva-pre-migration-v{version}");
    let mut path = backups.join(format!("{name}.db"));
    let mut suffix = 2;
    while path.exists() {
        path = backups.join(format!("{name}-{suffix}.db"));
        suffix += 1;
    }
    let tmp = path.with_extension("db.tmp");
    if tmp.exists() {
        fs::remove_file(&tmp)?;
    }
    let target = tmp.to_str().ok_or("backup path is not valid UTF-8")?;
    connection.execute("VACUUM INTO ?1", [target])?;
    fs::rename(&tmp, &path)?;
    Ok(path)
}

fn migrate_schema(connection: &Connection, current: i32) -> rusqlite::Result<()> {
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
    if added_position {
        backfill_tarea_positions(connection)?;
    }
    ensure_column(
        connection,
        "tareas",
        "recurrence",
        "TEXT NOT NULL DEFAULT 'none'",
    )?;
    ensure_column(connection, "tareas", "recurrence_day", "INTEGER")?;
    for (table, column, declaration) in [
        ("tareas", "completed_on", "TEXT"),
        ("tareas", "archived", "INTEGER NOT NULL DEFAULT 0"),
        ("kanban_columns", "card_limit", "INTEGER"),
        ("citas", "recurrence", "TEXT NOT NULL DEFAULT 'none'"),
        ("citas", "repeat_until", "TEXT"),
        ("citas", "excluded_dates", "TEXT NOT NULL DEFAULT '[]'"),
        ("citas", "reminder", "INTEGER"),
        ("app_state", "task_reminder_date", "TEXT"),
        ("app_state", "tray_hint_shown", "INTEGER NOT NULL DEFAULT 0"),
        ("app_state", "last_reminder_check", "INTEGER"),
    ] {
        ensure_column(connection, table, column, declaration)?;
    }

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
            task_reminder_date: Some("2026-12-29".to_owned()),
            last_reminder_check: Some(29_000_000),
            tray_hint_shown: true,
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
        let root = temp_root("legacy-tareas");
        let path = root.join("obriva.db");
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

        let _ = std::fs::remove_dir_all(&root);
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

    #[test]
    fn a_database_without_a_version_keeps_the_order_of_its_tasks() {
        let path = temp_db("version-zero");
        {
            let conn = rusqlite::Connection::open(&path).unwrap();
            conn.execute_batch(
                "CREATE TABLE entornos (id INTEGER PRIMARY KEY, name TEXT NOT NULL);
                 CREATE TABLE proyectos (id INTEGER PRIMARY KEY, entorno_id INTEGER NOT NULL, name TEXT NOT NULL);
                 CREATE TABLE tareas (id INTEGER PRIMARY KEY, proyecto_id INTEGER NOT NULL, title TEXT NOT NULL, done INTEGER NOT NULL);
                 INSERT INTO entornos (id, name) VALUES (1, 'Trabajo');
                 INSERT INTO proyectos (id, entorno_id, name) VALUES (1, 1, 'Alpha');
                 INSERT INTO tareas (id, proyecto_id, title, done) VALUES (5, 1, 'First', 0), (2, 1, 'Second', 0), (9, 1, 'Third', 0);
                 PRAGMA user_version = 0;",
            )
            .unwrap();
        }

        let loaded = load(&path).expect("a database without a version should migrate");
        let titles: Vec<&str> = loaded
            .workspace
            .tareas_of(ProyectoId::new(1))
            .iter()
            .map(|tarea| tarea.title())
            .collect();
        assert_eq!(titles, ["Second", "First", "Third"]);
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

    fn temp_dir(name: &str) -> PathBuf {
        let dir = temp_db(name).with_extension("dir");
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    /// A small database stamped as schema 5, before appointments existed.
    fn create_v5_database(path: &Path) {
        let mut ws = Workspace::new();
        let e = ws.create_entorno("Personal").unwrap();
        let p = ws.create_proyecto(e, "Casa").unwrap();
        ws.create_tarea(p, "Leche").unwrap();
        save(path, &ws, &UiPrefs::default()).unwrap();
        Connection::open(path)
            .unwrap()
            .execute_batch(
                "DROP TABLE citas;
                 ALTER TABLE tareas DROP COLUMN recurrence;
                 ALTER TABLE tareas DROP COLUMN recurrence_day;
                 PRAGMA user_version = 5;",
            )
            .unwrap();
    }

    fn table_exists(connection: &Connection, name: &str) -> bool {
        connection
            .query_row(
                "SELECT EXISTS (SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = ?1)",
                [name],
                |row| row.get(0),
            )
            .unwrap()
    }

    #[test]
    fn rejects_a_newer_schema_without_touching_it() {
        let dir = temp_dir("newer_schema");
        let path = dir.join("obriva.db");
        let mut ws = Workspace::new();
        let e = ws.create_entorno("Personal").unwrap();
        let p = ws.create_proyecto(e, "Casa").unwrap();
        ws.create_tarea(p, "Leche").unwrap();
        save(&path, &ws, &UiPrefs::default()).unwrap();
        Connection::open(&path)
            .unwrap()
            .execute_batch(&format!(
                "ALTER TABLE tareas ADD COLUMN future TEXT;
                 UPDATE tareas SET future = 'keep me';
                 PRAGMA user_version = {};",
                SCHEMA_VERSION + 1
            ))
            .unwrap();
        let before = fs::read(&path).unwrap();

        assert_eq!(load(&path).unwrap_err(), LoadError::NewerSchema);
        assert_eq!(
            save(&path, &Workspace::new(), &UiPrefs::default()).unwrap_err(),
            SaveError::NewerSchema
        );

        assert_eq!(fs::read(&path).unwrap(), before);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn copies_the_database_before_migrating_it() {
        let dir = temp_dir("pre_migration");
        let path = dir.join("obriva.db");
        create_v5_database(&path);

        let loaded = load(&path).unwrap();
        assert_eq!(loaded.workspace.tareas().len(), 1);

        let backups = dir.join(BACKUPS_DIR);
        let copy = backups.join("obriva-pre-migration-v5.db");
        {
            let connection = Connection::open(&copy).unwrap();
            assert_eq!(schema_version(&connection).unwrap(), 5);
            assert!(!table_exists(&connection, "citas"));
            let title: String = connection
                .query_row("SELECT title FROM tareas", [], |row| row.get(0))
                .unwrap();
            assert_eq!(title, "Leche");
        }

        // An up-to-date database is not copied again.
        load(&path).unwrap();
        save(&path, &loaded.workspace, &loaded.prefs).unwrap();
        assert_eq!(fs::read_dir(&backups).unwrap().count(), 1);

        // A second migration from the same version keeps the first copy.
        fs::remove_file(&path).unwrap();
        create_v5_database(&path);
        load(&path).unwrap();
        assert!(backups.join("obriva-pre-migration-v5-2.db").is_file());
        assert!(copy.is_file());

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn does_not_migrate_when_the_copy_fails() {
        let dir = temp_dir("pre_migration_blocked");
        let path = dir.join("obriva.db");
        create_v5_database(&path);
        fs::write(dir.join(BACKUPS_DIR), "a file where the folder should be").unwrap();

        assert_eq!(load(&path).unwrap_err(), LoadError::MigrationBackup);

        let connection = Connection::open(&path).unwrap();
        assert_eq!(schema_version(&connection).unwrap(), 5);
        assert!(!table_exists(&connection, "citas"));
        drop(connection);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_failed_migration_leaves_the_previous_schema() {
        let dir = temp_dir("failed_migration");
        let path = dir.join("obriva.db");
        create_v5_database(&path);
        // `citas` is created before this view makes `ALTER TABLE` fail.
        Connection::open(&path)
            .unwrap()
            .execute_batch(
                "ALTER TABLE tareas RENAME TO tareas_real;
                 CREATE VIEW tareas AS SELECT id, title FROM tareas_real;",
            )
            .unwrap();

        assert_eq!(load(&path).unwrap_err(), LoadError::Corrupt);

        let connection = Connection::open(&path).unwrap();
        assert_eq!(schema_version(&connection).unwrap(), 5);
        assert!(!table_exists(&connection, "citas"));
        assert_eq!(fs::read_dir(dir.join(BACKUPS_DIR)).unwrap().count(), 0);
        drop(connection);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn saving_keeps_unreadable_citas() {
        let path = temp_db("unreadable_citas");
        let mut ws = Workspace::new();
        let personal = ws.create_entorno("Personal").unwrap();
        let trabajo = ws.create_entorno("Trabajo").unwrap();
        let casa = ws.create_proyecto(personal, "Casa").unwrap();
        save(&path, &ws, &UiPrefs::default()).unwrap();
        let conn = Connection::open(&path).unwrap();
        conn.execute(
            "INSERT INTO citas (id, entorno_id, proyecto_id, title, date, start_time, end_time, location, notes, color)
             VALUES (1, ?1, ?2, 'Dentista', '2026-12-30', '9:00', '10:00', 'Centro', 'Llevar orden', 'blue'),
                    (2, ?3, NULL, 'Otra', 'mañana', '09:00', '10:00', '', '', 'default')",
            (personal.get() as i64, casa.get() as i64, trabajo.get() as i64),
        )
        .unwrap();
        let rows = || -> Vec<(i64, Option<i64>, String, String, String)> {
            conn.prepare("SELECT id, proyecto_id, title, start_time, notes FROM citas ORDER BY id")
                .unwrap()
                .query_map([], |row| {
                    Ok((
                        row.get(0)?,
                        row.get(1)?,
                        row.get(2)?,
                        row.get(3)?,
                        row.get(4)?,
                    ))
                })
                .unwrap()
                .collect::<rusqlite::Result<_>>()
                .unwrap()
        };
        let original = rows();

        let mut loaded = load(&path).unwrap();
        assert_eq!(loaded.unreadable_citas, 2);
        assert!(loaded.workspace.citas().is_empty());
        save(&path, &loaded.workspace, &loaded.prefs).unwrap();
        assert_eq!(rows(), original);

        // A new appointment takes id 1; the unreadable one moves out of the way.
        let nueva = loaded
            .workspace
            .add_cita(taskflow_core::CitaDetails {
                entorno_id: personal,
                proyecto_id: None,
                title: "Nueva".to_owned(),
                date: "2026-12-30".to_owned(),
                start_time: "11:00".to_owned(),
                end_time: "12:00".to_owned(),
                location: String::new(),
                notes: String::new(),
                color: AccentColor::Default,
                schedule: taskflow_core::CitaSchedule::default(),
            })
            .unwrap();
        assert_eq!(nueva.get(), 1);
        loaded.workspace.delete_proyecto(casa).unwrap();
        loaded.workspace.delete_entorno(trabajo).unwrap();
        save(&path, &loaded.workspace, &loaded.prefs).unwrap();
        save(&path, &loaded.workspace, &loaded.prefs).unwrap();

        assert_eq!(
            rows(),
            vec![
                (1, None, "Nueva".into(), "11:00".into(), String::new()),
                (
                    3,
                    None,
                    "Dentista".into(),
                    "9:00".into(),
                    "Llevar orden".into()
                ),
            ]
        );

        drop(conn);
        let _ = fs::remove_file(&path);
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
        let dir = temp_dir("v1_migration");
        let path = dir.join("obriva.db");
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

        let _ = fs::remove_dir_all(&dir);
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
                schedule: taskflow_core::CitaSchedule::default(),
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

    #[test]
    fn migrates_v8_to_v9_and_keeps_every_new_field() {
        use taskflow_core::RecurrenceUnit;

        let dir = std::env::temp_dir().join(format!("obriva-store-v9-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("obriva.db");
        {
            let conn = Connection::open(&path).unwrap();
            conn.execute_batch(
                "CREATE TABLE entornos (id INTEGER PRIMARY KEY, name TEXT NOT NULL, color TEXT NOT NULL DEFAULT 'default', icon TEXT);
                 CREATE TABLE proyectos (id INTEGER PRIMARY KEY, entorno_id INTEGER NOT NULL, name TEXT NOT NULL, board TEXT NOT NULL DEFAULT 'checklist', color TEXT NOT NULL DEFAULT 'default', icon TEXT, archived INTEGER NOT NULL DEFAULT 0);
                 CREATE TABLE kanban_columns (id INTEGER PRIMARY KEY, proyecto_id INTEGER NOT NULL, name TEXT NOT NULL, position INTEGER NOT NULL, is_done INTEGER NOT NULL DEFAULT 0);
                 CREATE TABLE tareas (id INTEGER PRIMARY KEY, proyecto_id INTEGER NOT NULL, title TEXT NOT NULL, done INTEGER NOT NULL, board TEXT NOT NULL DEFAULT 'checklist', kanban_column TEXT, column_id INTEGER, priority INTEGER NOT NULL DEFAULT 0, due_date TEXT, notes TEXT NOT NULL DEFAULT '', tags TEXT NOT NULL DEFAULT '[]', position INTEGER NOT NULL DEFAULT 0, recurrence TEXT NOT NULL DEFAULT 'none', recurrence_day INTEGER);
                 CREATE TABLE subtareas (id INTEGER PRIMARY KEY, tarea_id INTEGER NOT NULL, title TEXT NOT NULL, done INTEGER NOT NULL DEFAULT 0, position INTEGER NOT NULL DEFAULT 0);
                 CREATE TABLE citas (id INTEGER PRIMARY KEY, entorno_id INTEGER NOT NULL, proyecto_id INTEGER, title TEXT NOT NULL, date TEXT NOT NULL, start_time TEXT NOT NULL, end_time TEXT NOT NULL, location TEXT NOT NULL DEFAULT '', notes TEXT NOT NULL DEFAULT '', color TEXT NOT NULL DEFAULT 'default');
                 CREATE TABLE app_state (id INTEGER PRIMARY KEY CHECK (id = 1), selected_entorno INTEGER, selected_proyecto INTEGER, sidebar_position TEXT NOT NULL, sidebar_expanded INTEGER NOT NULL, sidebar_size REAL NOT NULL);
                 INSERT INTO entornos (id, name) VALUES (1, 'Trabajo');
                 INSERT INTO proyectos (id, entorno_id, name) VALUES (1, 1, 'Alpha');
                 INSERT INTO kanban_columns (id, proyecto_id, name, position, is_done) VALUES (1, 1, 'To do', 0, 0), (2, 1, 'Done', 1, 1);
                 INSERT INTO tareas (id, proyecto_id, title, done) VALUES (1, 1, 'Hecha', 1), (2, 1, 'Abierta', 0);
                 INSERT INTO citas (id, entorno_id, title, date, start_time, end_time) VALUES
                    (1, 1, 'Standup', '2026-12-28', '09:00', '09:30'),
                    (2, 1, 'Rota', '2026-12-28', '25:00', '26:00');
                 INSERT INTO app_state VALUES (1, 1, 1, 'Left', 1, 260.0);
                 PRAGMA user_version = 8;",
            )
            .unwrap();
        }

        let LoadedApp {
            mut workspace,
            mut prefs,
            unreadable_citas,
        } = load(&path).unwrap();
        assert!(dir.join("backups/obriva-pre-migration-v8.db").is_file());
        assert_eq!(unreadable_citas, 1);
        let done = workspace.tarea(TareaId::new(1)).unwrap();
        assert!(done.done() && !done.is_archived());
        assert_eq!(done.completed_on(), None, "the date was never recorded");
        assert!(!workspace.cita(CitaId::new(1)).unwrap().is_recurring());

        let every_two_weeks = Recurrence::every(2, RecurrenceUnit::Weeks);
        workspace
            .toggle_tarea_on(TareaId::new(2), "2026-12-29")
            .unwrap();
        workspace
            .set_tarea_archived(TareaId::new(2), true)
            .unwrap();
        workspace
            .set_kanban_column_limit(KanbanColumnId::new(1), Some(3))
            .unwrap();
        let series = workspace
            .add_cita(taskflow_core::CitaDetails {
                entorno_id: EntornoId::new(1),
                proyecto_id: None,
                title: "Retro".to_owned(),
                date: "2026-12-29".to_owned(),
                start_time: "10:00".to_owned(),
                end_time: "11:00".to_owned(),
                location: String::new(),
                notes: String::new(),
                color: AccentColor::Blue,
                schedule: CitaSchedule {
                    recurrence: every_two_weeks,
                    until: Some("2027-12-31".to_owned()),
                    reminder: Some(15),
                },
            })
            .unwrap();
        workspace
            .exclude_cita_occurrence(series, "2027-01-12")
            .unwrap();
        prefs.tray_hint_shown = true;
        save(&path, &workspace, &prefs).unwrap();

        let reloaded = load(&path).unwrap();
        assert_eq!(reloaded.workspace.tareas(), workspace.tareas());
        assert_eq!(reloaded.workspace.kanban_columns(), workspace.kanban_columns());
        assert_eq!(reloaded.workspace.cita(series), workspace.cita(series));
        assert_eq!(
            reloaded.workspace.cita(series).unwrap().excluded(),
            ["2027-01-12"]
        );
        assert_eq!(reloaded.prefs, prefs);
        assert_eq!(reloaded.unreadable_citas, 1, "saving keeps what it cannot read");

        let _ = fs::remove_dir_all(&dir);
    }
}
