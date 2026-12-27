use crate::proyecto::ProyectoId;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TaskBoard {
    Checklist,
    Kanban,
}

impl TaskBoard {
    pub fn as_key(self) -> &'static str {
        match self {
            Self::Checklist => "checklist",
            Self::Kanban => "kanban",
        }
    }

    pub fn from_key(value: &str) -> Self {
        match value {
            "kanban" => Self::Kanban,
            _ => Self::Checklist,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum KanbanColumn {
    Todo,
    Doing,
    Done,
}

impl KanbanColumn {
    pub const ALL: [Self; 3] = [Self::Todo, Self::Doing, Self::Done];

    pub fn label(self) -> &'static str {
        match self {
            Self::Todo => "Pendiente",
            Self::Doing => "En curso",
            Self::Done => "Hecho",
        }
    }

    pub fn as_key(self) -> &'static str {
        match self {
            Self::Todo => "todo",
            Self::Doing => "doing",
            Self::Done => "done",
        }
    }

    pub fn from_key(value: &str) -> Self {
        match value {
            "doing" => Self::Doing,
            "done" => Self::Done,
            _ => Self::Todo,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct TareaId(u64);

impl TareaId {
    pub(crate) fn new(value: u64) -> Self {
        Self(value)
    }

    pub fn get(self) -> u64 {
        self.0
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tarea {
    id: TareaId,
    proyecto_id: ProyectoId,
    title: String,
    board: TaskBoard,
    done: bool,
    column: KanbanColumn,
}

impl Tarea {
    pub(crate) fn new(id: TareaId, proyecto_id: ProyectoId, title: String) -> Self {
        Self::restore(
            id,
            proyecto_id,
            title,
            TaskBoard::Checklist,
            false,
            KanbanColumn::Todo,
        )
    }

    pub(crate) fn kanban(
        id: TareaId,
        proyecto_id: ProyectoId,
        title: String,
        column: KanbanColumn,
    ) -> Self {
        Self::restore(id, proyecto_id, title, TaskBoard::Kanban, false, column)
    }

    pub(crate) fn restore(
        id: TareaId,
        proyecto_id: ProyectoId,
        title: String,
        board: TaskBoard,
        done: bool,
        column: KanbanColumn,
    ) -> Self {
        Self {
            id,
            proyecto_id,
            title,
            board,
            done,
            column,
        }
    }

    pub fn id(&self) -> TareaId {
        self.id
    }

    pub fn proyecto_id(&self) -> ProyectoId {
        self.proyecto_id
    }

    pub fn title(&self) -> &str {
        &self.title
    }

    pub fn board(&self) -> TaskBoard {
        self.board
    }

    pub fn done(&self) -> bool {
        self.done
    }

    pub fn column(&self) -> Option<KanbanColumn> {
        match self.board {
            TaskBoard::Kanban => Some(self.column),
            TaskBoard::Checklist => None,
        }
    }

    pub(crate) fn rename(&mut self, title: String) {
        self.title = title;
    }

    pub(crate) fn toggle(&mut self) {
        self.done = !self.done;
    }

    pub(crate) fn move_to(&mut self, column: KanbanColumn) {
        self.column = column;
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CreateTareaError {
    EmptyTitle,
    ProyectoNotFound,
    NotFound,
}

impl CreateTareaError {
    pub fn message(self) -> &'static str {
        match self {
            Self::EmptyTitle => "El título de la tarea no puede estar vacío.",
            Self::ProyectoNotFound => "Ese proyecto ya no existe.",
            Self::NotFound => "Esa tarea ya no existe.",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeleteTareaError {
    NotFound,
}

impl DeleteTareaError {
    pub fn message(self) -> &'static str {
        match self {
            Self::NotFound => "Esa tarea ya no existe.",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToggleTareaError {
    NotFound,
    WrongBoard,
}

impl ToggleTareaError {
    pub fn message(self) -> &'static str {
        match self {
            Self::NotFound => "Esa tarea ya no existe.",
            Self::WrongBoard => "Esa tarea no pertenece al checklist.",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MoveTareaError {
    NotFound,
    WrongBoard,
}

impl MoveTareaError {
    pub fn message(self) -> &'static str {
        match self {
            Self::NotFound => "Esa tarea ya no existe.",
            Self::WrongBoard => "Esa tarea no pertenece al Kanban.",
        }
    }
}
