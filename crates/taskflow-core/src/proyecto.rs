use crate::entorno::EntornoId;
use crate::tarea::TaskBoard;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ProyectoId(u64);

impl ProyectoId {
    pub(crate) fn new(value: u64) -> Self {
        Self(value)
    }

    pub fn get(self) -> u64 {
        self.0
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Proyecto {
    id: ProyectoId,
    entorno_id: EntornoId,
    name: String,
    board: TaskBoard,
}

impl Proyecto {
    pub(crate) fn new(id: ProyectoId, entorno_id: EntornoId, name: String) -> Self {
        Self::restore(id, entorno_id, name, TaskBoard::Checklist)
    }

    pub(crate) fn restore(
        id: ProyectoId,
        entorno_id: EntornoId,
        name: String,
        board: TaskBoard,
    ) -> Self {
        Self {
            id,
            entorno_id,
            name,
            board,
        }
    }

    pub fn id(&self) -> ProyectoId {
        self.id
    }

    pub fn entorno_id(&self) -> EntornoId {
        self.entorno_id
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn board(&self) -> TaskBoard {
        self.board
    }

    pub(crate) fn rename(&mut self, name: String) {
        self.name = name;
    }

    pub(crate) fn set_board(&mut self, board: TaskBoard) {
        self.board = board;
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CreateProyectoError {
    EmptyName,
    DuplicateName,
    EntornoNotFound,
    NotFound,
}

impl CreateProyectoError {
    pub fn message(self) -> &'static str {
        match self {
            Self::EmptyName => "El nombre del proyecto no puede estar vacío.",
            Self::DuplicateName => "Ya existe un proyecto con ese nombre en este entorno.",
            Self::EntornoNotFound => "Ese entorno ya no existe.",
            Self::NotFound => "Ese proyecto ya no existe.",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeleteProyectoError {
    NotFound,
}

impl DeleteProyectoError {
    pub fn message(self) -> &'static str {
        match self {
            Self::NotFound => "Ese proyecto ya no existe.",
        }
    }
}
