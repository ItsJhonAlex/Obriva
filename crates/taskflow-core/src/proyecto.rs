use crate::entorno::EntornoId;
use crate::style::{AccentColor, normalize_icon};
use crate::tarea::TaskBoard;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ProyectoId(u64);

impl ProyectoId {
    pub fn new(value: u64) -> Self {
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
    color: AccentColor,
    icon: Option<String>,
    archived: bool,
}

impl Proyecto {
    pub(crate) fn new(id: ProyectoId, entorno_id: EntornoId, name: String) -> Self {
        Self::restore(id, entorno_id, name, TaskBoard::Checklist)
    }

    pub fn restore(id: ProyectoId, entorno_id: EntornoId, name: String, board: TaskBoard) -> Self {
        Self::restore_with_style(id, entorno_id, name, board, AccentColor::Default, None)
    }

    pub fn restore_with_style(
        id: ProyectoId,
        entorno_id: EntornoId,
        name: String,
        board: TaskBoard,
        color: AccentColor,
        icon: Option<String>,
    ) -> Self {
        Self {
            id,
            entorno_id,
            name,
            board,
            color,
            icon: normalize_icon(icon.as_deref()),
            archived: false,
        }
    }

    /// Restores a project including its archived flag (used by persistence and
    /// backup import). Older data without the flag restores as not archived.
    #[allow(clippy::too_many_arguments)]
    pub fn restore_with_archived(
        id: ProyectoId,
        entorno_id: EntornoId,
        name: String,
        board: TaskBoard,
        color: AccentColor,
        icon: Option<String>,
        archived: bool,
    ) -> Self {
        let mut proyecto = Self::restore_with_style(id, entorno_id, name, board, color, icon);
        proyecto.archived = archived;
        proyecto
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

    pub fn color(&self) -> AccentColor {
        self.color
    }

    pub fn icon(&self) -> Option<&str> {
        self.icon.as_deref()
    }

    pub fn is_archived(&self) -> bool {
        self.archived
    }

    pub(crate) fn rename(&mut self, name: String) {
        self.name = name;
    }

    pub(crate) fn set_board(&mut self, board: TaskBoard) {
        self.board = board;
    }

    pub(crate) fn set_appearance(&mut self, color: AccentColor, icon: Option<String>) {
        self.color = color;
        self.icon = normalize_icon(icon.as_deref());
    }

    pub(crate) fn set_archived(&mut self, archived: bool) {
        self.archived = archived;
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
