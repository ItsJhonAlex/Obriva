use crate::entorno::{CreateEntornoError, DeleteEntornoError, Entorno, EntornoId};
use crate::proyecto::{CreateProyectoError, DeleteProyectoError, Proyecto, ProyectoId};
use crate::date::is_valid_iso_date;
use crate::tarea::{
    CreateTareaError, DeleteTareaError, KanbanColumn, MoveTareaError, Tarea, TareaDetails,
    TareaId, TaskBoard, ToggleTareaError, UpdateTareaError, normalize_tags,
};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Workspace {
    entornos: Vec<Entorno>,
    proyectos: Vec<Proyecto>,
    tareas: Vec<Tarea>,
    next_entorno_id: u64,
    next_proyecto_id: u64,
    next_tarea_id: u64,
}

impl Workspace {
    pub fn new() -> Self {
        Self {
            entornos: Vec::new(),
            proyectos: Vec::new(),
            tareas: Vec::new(),
            next_entorno_id: 1,
            next_proyecto_id: 1,
            next_tarea_id: 1,
        }
    }

    pub fn entornos(&self) -> &[Entorno] {
        &self.entornos
    }

    pub fn entorno(&self, id: EntornoId) -> Option<&Entorno> {
        self.entornos.iter().find(|entorno| entorno.id() == id)
    }

    pub fn create_entorno(
        &mut self,
        name: impl AsRef<str>,
    ) -> Result<EntornoId, CreateEntornoError> {
        let name = name.as_ref().trim();
        if name.is_empty() {
            return Err(CreateEntornoError::EmptyName);
        }

        if self
            .entornos
            .iter()
            .any(|entorno| names_match(entorno.name(), name))
        {
            return Err(CreateEntornoError::DuplicateName);
        }

        let id = EntornoId::new(self.next_entorno_id);
        self.next_entorno_id += 1;
        self.entornos.push(Entorno::new(id, name.to_owned()));
        Ok(id)
    }

    pub fn rename_entorno(
        &mut self,
        id: EntornoId,
        name: impl AsRef<str>,
    ) -> Result<(), CreateEntornoError> {
        let name = name.as_ref().trim();
        if name.is_empty() {
            return Err(CreateEntornoError::EmptyName);
        }

        if self
            .entornos
            .iter()
            .any(|entorno| entorno.id() != id && names_match(entorno.name(), name))
        {
            return Err(CreateEntornoError::DuplicateName);
        }

        let Some(entorno) = self.entornos.iter_mut().find(|entorno| entorno.id() == id) else {
            return Err(CreateEntornoError::NotFound);
        };

        entorno.rename(name.to_owned());
        Ok(())
    }

    pub fn delete_entorno(&mut self, id: EntornoId) -> Result<(), DeleteEntornoError> {
        let index = self
            .entornos
            .iter()
            .position(|entorno| entorno.id() == id)
            .ok_or(DeleteEntornoError::NotFound)?;
        self.entornos.remove(index);
        let removed_proyectos: Vec<ProyectoId> = self
            .proyectos
            .iter()
            .filter(|proyecto| proyecto.entorno_id() == id)
            .map(Proyecto::id)
            .collect();
        self.proyectos
            .retain(|proyecto| proyecto.entorno_id() != id);
        self.tareas
            .retain(|tarea| !removed_proyectos.contains(&tarea.proyecto_id()));
        Ok(())
    }

    pub fn proyectos(&self) -> &[Proyecto] {
        &self.proyectos
    }

    pub fn proyecto(&self, id: ProyectoId) -> Option<&Proyecto> {
        self.proyectos.iter().find(|proyecto| proyecto.id() == id)
    }

    pub fn proyectos_of(&self, entorno_id: EntornoId) -> Vec<&Proyecto> {
        self.proyectos
            .iter()
            .filter(|proyecto| proyecto.entorno_id() == entorno_id)
            .collect()
    }

    pub fn create_proyecto(
        &mut self,
        entorno_id: EntornoId,
        name: impl AsRef<str>,
    ) -> Result<ProyectoId, CreateProyectoError> {
        if self.entorno(entorno_id).is_none() {
            return Err(CreateProyectoError::EntornoNotFound);
        }

        let name = name.as_ref().trim();
        if name.is_empty() {
            return Err(CreateProyectoError::EmptyName);
        }

        if self.proyectos.iter().any(|proyecto| {
            proyecto.entorno_id() == entorno_id && names_match(proyecto.name(), name)
        }) {
            return Err(CreateProyectoError::DuplicateName);
        }

        let id = ProyectoId::new(self.next_proyecto_id);
        self.next_proyecto_id += 1;
        self.proyectos
            .push(Proyecto::new(id, entorno_id, name.to_owned()));
        Ok(id)
    }

    pub fn rename_proyecto(
        &mut self,
        id: ProyectoId,
        name: impl AsRef<str>,
    ) -> Result<(), CreateProyectoError> {
        let index = self
            .proyectos
            .iter()
            .position(|proyecto| proyecto.id() == id)
            .ok_or(CreateProyectoError::NotFound)?;
        let entorno_id = self.proyectos[index].entorno_id();

        let name = name.as_ref().trim();
        if name.is_empty() {
            return Err(CreateProyectoError::EmptyName);
        }

        if self.proyectos.iter().any(|proyecto| {
            proyecto.id() != id
                && proyecto.entorno_id() == entorno_id
                && names_match(proyecto.name(), name)
        }) {
            return Err(CreateProyectoError::DuplicateName);
        }

        self.proyectos[index].rename(name.to_owned());
        Ok(())
    }

    pub fn delete_proyecto(&mut self, id: ProyectoId) -> Result<(), DeleteProyectoError> {
        let index = self
            .proyectos
            .iter()
            .position(|proyecto| proyecto.id() == id)
            .ok_or(DeleteProyectoError::NotFound)?;
        self.proyectos.remove(index);
        self.tareas.retain(|tarea| tarea.proyecto_id() != id);
        Ok(())
    }

    pub fn tareas(&self) -> &[Tarea] {
        &self.tareas
    }

    pub fn tarea(&self, id: TareaId) -> Option<&Tarea> {
        self.tareas.iter().find(|tarea| tarea.id() == id)
    }

    pub fn tareas_of(&self, proyecto_id: ProyectoId) -> Vec<&Tarea> {
        self.tareas
            .iter()
            .filter(|tarea| tarea.proyecto_id() == proyecto_id)
            .collect()
    }

    pub fn tareas_of_board(&self, proyecto_id: ProyectoId, board: TaskBoard) -> Vec<&Tarea> {
        self.tareas
            .iter()
            .filter(|tarea| tarea.proyecto_id() == proyecto_id && tarea.board() == board)
            .collect()
    }

    pub fn set_proyecto_board(
        &mut self,
        id: ProyectoId,
        board: TaskBoard,
    ) -> Result<(), CreateProyectoError> {
        let Some(proyecto) = self
            .proyectos
            .iter_mut()
            .find(|proyecto| proyecto.id() == id)
        else {
            return Err(CreateProyectoError::NotFound);
        };

        proyecto.set_board(board);
        Ok(())
    }

    pub fn create_tarea(
        &mut self,
        proyecto_id: ProyectoId,
        title: impl AsRef<str>,
    ) -> Result<TareaId, CreateTareaError> {
        if self.proyecto(proyecto_id).is_none() {
            return Err(CreateTareaError::ProyectoNotFound);
        }

        let title = title.as_ref().trim();
        if title.is_empty() {
            return Err(CreateTareaError::EmptyTitle);
        }

        let id = TareaId::new(self.next_tarea_id);
        self.next_tarea_id += 1;
        self.tareas
            .push(Tarea::new(id, proyecto_id, title.to_owned()));
        Ok(id)
    }

    pub fn create_kanban_tarea(
        &mut self,
        proyecto_id: ProyectoId,
        title: impl AsRef<str>,
        column: KanbanColumn,
    ) -> Result<TareaId, CreateTareaError> {
        if self.proyecto(proyecto_id).is_none() {
            return Err(CreateTareaError::ProyectoNotFound);
        }

        let title = title.as_ref().trim();
        if title.is_empty() {
            return Err(CreateTareaError::EmptyTitle);
        }

        let id = TareaId::new(self.next_tarea_id);
        self.next_tarea_id += 1;
        self.tareas
            .push(Tarea::kanban(id, proyecto_id, title.to_owned(), column));
        Ok(id)
    }

    pub fn update_tarea(
        &mut self,
        id: TareaId,
        details: TareaDetails,
    ) -> Result<(), UpdateTareaError> {
        let title = details.title.trim();
        if title.is_empty() {
            return Err(UpdateTareaError::EmptyTitle);
        }

        let due_date = match details.due_date.as_deref().map(str::trim) {
            None | Some("") => None,
            Some(value) if is_valid_iso_date(value) => Some(value.to_owned()),
            Some(_) => return Err(UpdateTareaError::InvalidDueDate),
        };

        let Some(tarea) = self.tareas.iter_mut().find(|tarea| tarea.id() == id) else {
            return Err(UpdateTareaError::NotFound);
        };

        let notes = details.notes.trim().to_owned();
        let tags = normalize_tags(details.tags);
        tarea.update_details(title.to_owned(), details.priority, due_date, notes, tags);
        Ok(())
    }

    pub fn rename_tarea(
        &mut self,
        id: TareaId,
        title: impl AsRef<str>,
    ) -> Result<(), CreateTareaError> {
        let title = title.as_ref().trim();
        if title.is_empty() {
            return Err(CreateTareaError::EmptyTitle);
        }

        let Some(tarea) = self.tareas.iter_mut().find(|tarea| tarea.id() == id) else {
            return Err(CreateTareaError::NotFound);
        };

        tarea.rename(title.to_owned());
        Ok(())
    }

    pub fn toggle_tarea(&mut self, id: TareaId) -> Result<(), ToggleTareaError> {
        let Some(tarea) = self.tareas.iter_mut().find(|tarea| tarea.id() == id) else {
            return Err(ToggleTareaError::NotFound);
        };

        if tarea.board() != TaskBoard::Checklist {
            return Err(ToggleTareaError::WrongBoard);
        }

        tarea.toggle();
        Ok(())
    }

    pub fn move_kanban_tarea(
        &mut self,
        id: TareaId,
        column: KanbanColumn,
    ) -> Result<(), MoveTareaError> {
        let Some(tarea) = self.tareas.iter_mut().find(|tarea| tarea.id() == id) else {
            return Err(MoveTareaError::NotFound);
        };

        if tarea.board() != TaskBoard::Kanban {
            return Err(MoveTareaError::WrongBoard);
        }

        tarea.move_to(column);
        Ok(())
    }

    pub fn delete_tarea(&mut self, id: TareaId) -> Result<(), DeleteTareaError> {
        let index = self
            .tareas
            .iter()
            .position(|tarea| tarea.id() == id)
            .ok_or(DeleteTareaError::NotFound)?;
        self.tareas.remove(index);
        Ok(())
    }

    pub fn restore(entornos: Vec<Entorno>, proyectos: Vec<Proyecto>, tareas: Vec<Tarea>) -> Self {
        let next_entorno_id = entornos
            .iter()
            .map(|entorno| entorno.id().get())
            .max()
            .unwrap_or(0)
            + 1;
        let next_proyecto_id = proyectos
            .iter()
            .map(|proyecto| proyecto.id().get())
            .max()
            .unwrap_or(0)
            + 1;
        let next_tarea_id = tareas
            .iter()
            .map(|tarea| tarea.id().get())
            .max()
            .unwrap_or(0)
            + 1;

        Self {
            entornos,
            proyectos,
            tareas,
            next_entorno_id,
            next_proyecto_id,
            next_tarea_id,
        }
    }
}

fn names_match(left: &str, right: &str) -> bool {
    left.to_lowercase() == right.to_lowercase()
}