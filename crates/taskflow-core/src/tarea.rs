use crate::proyecto::ProyectoId;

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
    done: bool,
}

impl Tarea {
    pub(crate) fn new(id: TareaId, proyecto_id: ProyectoId, title: String) -> Self {
        Self::restore(id, proyecto_id, title, false)
    }

    pub(crate) fn restore(id: TareaId, proyecto_id: ProyectoId, title: String, done: bool) -> Self {
        Self {
            id,
            proyecto_id,
            title,
            done,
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

    pub fn done(&self) -> bool {
        self.done
    }

    pub(crate) fn rename(&mut self, title: String) {
        self.title = title;
    }

    pub(crate) fn toggle(&mut self) {
        self.done = !self.done;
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
}

impl ToggleTareaError {
    pub fn message(self) -> &'static str {
        match self {
            Self::NotFound => "Esa tarea ya no existe.",
        }
    }
}
