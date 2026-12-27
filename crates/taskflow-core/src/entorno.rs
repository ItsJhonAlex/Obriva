use crate::style::{AccentColor, normalize_icon};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct EntornoId(u64);

impl EntornoId {
    pub fn new(value: u64) -> Self {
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
    color: AccentColor,
    icon: Option<String>,
}

impl Entorno {
    pub fn new(id: EntornoId, name: String) -> Self {
        Self::restore(id, name, AccentColor::Default, None)
    }

    pub fn restore(
        id: EntornoId,
        name: String,
        color: AccentColor,
        icon: Option<String>,
    ) -> Self {
        Self {
            id,
            name,
            color,
            icon: normalize_icon(icon.as_deref()),
        }
    }

    pub fn id(&self) -> EntornoId {
        self.id
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn color(&self) -> AccentColor {
        self.color
    }

    pub fn icon(&self) -> Option<&str> {
        self.icon.as_deref()
    }

    pub(crate) fn rename(&mut self, name: String) {
        self.name = name;
    }

    pub(crate) fn set_appearance(&mut self, color: AccentColor, icon: Option<String>) {
        self.color = color;
        self.icon = normalize_icon(icon.as_deref());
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
