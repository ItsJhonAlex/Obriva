#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct EntornoId(u64);

impl EntornoId {
    pub(crate) fn new(value: u64) -> Self {
        Self(value)
    }

    pub fn get(self) -> u64 {
        self.0
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entorno {
    id: EntornoId,
    name: String,
}

impl Entorno {
    pub(crate) fn new(id: EntornoId, name: String) -> Self {
        Self { id, name }
    }

    pub fn id(&self) -> EntornoId {
        self.id
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub(crate) fn rename(&mut self, name: String) {
        self.name = name;
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CreateEntornoError {
    EmptyName,
    DuplicateName,
    NotFound,
}

impl CreateEntornoError {
    pub fn message(self) -> &'static str {
        match self {
            Self::EmptyName => "El nombre del entorno no puede estar vacío.",
            Self::DuplicateName => "Ya existe un entorno con ese nombre.",
            Self::NotFound => "Ese entorno ya no existe.",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeleteEntornoError {
    NotFound,
}

impl DeleteEntornoError {
    pub fn message(self) -> &'static str {
        match self {
            Self::NotFound => "Ese entorno ya no existe.",
        }
    }
}
