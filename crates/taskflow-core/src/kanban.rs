use crate::proyecto::ProyectoId;
use crate::tarea::KanbanColumn;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct KanbanColumnId(u64);

impl KanbanColumnId {
    pub fn new(value: u64) -> Self {
        Self(value)
    }

    pub fn get(self) -> u64 {
        self.0
    }
}

/// Canonical names of the 3 default Kanban columns seeded for every project.
pub const DEFAULT_KANBAN_COLUMNS: [(&str, bool, KanbanColumn); 3] = [
    ("To do", false, KanbanColumn::Todo),
    ("Doing", false, KanbanColumn::Doing),
    ("Done", true, KanbanColumn::Done),
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KanbanColumnDef {
    id: KanbanColumnId,
    proyecto_id: ProyectoId,
    name: String,
    position: usize,
    is_done: bool,
    limit: Option<u16>,
}

impl KanbanColumnDef {
    pub fn restore(
        id: KanbanColumnId,
        proyecto_id: ProyectoId,
        name: String,
        position: usize,
        is_done: bool,
    ) -> Self {
        Self {
            id,
            proyecto_id,
            name,
            position,
            is_done,
            limit: None,
        }
    }

    /// Adds the stored card limit to a restored column. Zero means no limit.
    pub fn with_limit(mut self, limit: Option<u16>) -> Self {
        self.set_limit(limit);
        self
    }

    /// Most cards the column should hold. Going over it is allowed: the limit
    /// is a warning, not a lock.
    pub fn limit(&self) -> Option<u16> {
        self.limit
    }

    pub fn is_over_limit(&self, cards: usize) -> bool {
        self.limit.is_some_and(|limit| cards > usize::from(limit))
    }

    pub(crate) fn set_limit(&mut self, limit: Option<u16>) {
        self.limit = limit.filter(|limit| *limit > 0);
    }

    pub fn id(&self) -> KanbanColumnId {
        self.id
    }

    pub fn proyecto_id(&self) -> ProyectoId {
        self.proyecto_id
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn position(&self) -> usize {
        self.position
    }

    pub fn is_done(&self) -> bool {
        self.is_done
    }

    /// Best-effort mapping to the legacy 3-column enum for compatibility.
    pub fn legacy_column(&self) -> KanbanColumn {
        if self.is_done {
            KanbanColumn::Done
        } else if self.position == 0 {
            KanbanColumn::Todo
        } else {
            KanbanColumn::Doing
        }
    }

    pub(crate) fn rename(&mut self, name: String) {
        self.name = name;
    }

    pub(crate) fn set_position(&mut self, position: usize) {
        self.position = position;
    }

    pub(crate) fn set_is_done(&mut self, is_done: bool) {
        self.is_done = is_done;
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KanbanColumnError {
    EmptyName,
    DuplicateName,
    ProyectoNotFound,
    NotFound,
    LastColumn,
}

impl KanbanColumnError {
    pub fn message(self) -> &'static str {
        match self {
            Self::EmptyName => "El nombre de la columna no puede estar vacío.",
            Self::DuplicateName => "Ya existe una columna con ese nombre en este proyecto.",
            Self::ProyectoNotFound => "Ese proyecto ya no existe.",
            Self::NotFound => "Esa columna ya no existe.",
            Self::LastColumn => "El proyecto debe tener al menos una columna.",
        }
    }
}
