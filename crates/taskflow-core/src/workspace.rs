use crate::date::is_valid_iso_date;
use crate::entorno::{CreateEntornoError, DeleteEntornoError, Entorno, EntornoId};
use crate::kanban::{
    DEFAULT_KANBAN_COLUMNS, KanbanColumnDef, KanbanColumnError, KanbanColumnId,
};
use crate::proyecto::{CreateProyectoError, DeleteProyectoError, Proyecto, ProyectoId};
use crate::style::AccentColor;
use crate::tarea::{
    CreateTareaError, DeleteTareaError, KanbanColumn, MoveTareaError, Subtarea, SubtareaError,
    SubtareaId, Tarea, TareaDetails, TareaId, TaskBoard, ToggleTareaError, UpdateTareaError,
    normalize_tags,
};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Workspace {
    entornos: Vec<Entorno>,
    proyectos: Vec<Proyecto>,
    kanban_columns: Vec<KanbanColumnDef>,
    tareas: Vec<Tarea>,
    next_entorno_id: u64,
    next_proyecto_id: u64,
    next_column_id: u64,
    next_tarea_id: u64,
    next_subtarea_id: u64,
}

impl Workspace {
    pub fn new() -> Self {
        Self {
            entornos: Vec::new(),
            proyectos: Vec::new(),
            kanban_columns: Vec::new(),
            tareas: Vec::new(),
            next_entorno_id: 1,
            next_proyecto_id: 1,
            next_column_id: 1,
            next_tarea_id: 1,
            next_subtarea_id: 1,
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

    pub fn set_entorno_appearance(
        &mut self,
        id: EntornoId,
        color: AccentColor,
        icon: Option<String>,
    ) -> Result<(), CreateEntornoError> {
        let Some(entorno) = self.entornos.iter_mut().find(|entorno| entorno.id() == id) else {
            return Err(CreateEntornoError::NotFound);
        };
        entorno.set_appearance(color, icon);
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
        self.kanban_columns
            .retain(|col| !removed_proyectos.contains(&col.proyecto_id()));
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
        self.seed_default_columns(id);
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

    pub fn set_proyecto_appearance(
        &mut self,
        id: ProyectoId,
        color: AccentColor,
        icon: Option<String>,
    ) -> Result<(), CreateProyectoError> {
        let Some(proyecto) = self
            .proyectos
            .iter_mut()
            .find(|proyecto| proyecto.id() == id)
        else {
            return Err(CreateProyectoError::NotFound);
        };
        proyecto.set_appearance(color, icon);
        Ok(())
    }

    pub fn delete_proyecto(&mut self, id: ProyectoId) -> Result<(), DeleteProyectoError> {
        let index = self
            .proyectos
            .iter()
            .position(|proyecto| proyecto.id() == id)
            .ok_or(DeleteProyectoError::NotFound)?;
        self.proyectos.remove(index);
        self.kanban_columns.retain(|col| col.proyecto_id() != id);
        self.tareas.retain(|tarea| tarea.proyecto_id() != id);
        Ok(())
    }

    pub fn kanban_columns(&self) -> &[KanbanColumnDef] {
        &self.kanban_columns
    }

    pub fn kanban_column(&self, id: KanbanColumnId) -> Option<&KanbanColumnDef> {
        self.kanban_columns.iter().find(|col| col.id() == id)
    }

    pub fn kanban_columns_of(&self, proyecto_id: ProyectoId) -> Vec<&KanbanColumnDef> {
        let mut cols: Vec<&KanbanColumnDef> = self
            .kanban_columns
            .iter()
            .filter(|col| col.proyecto_id() == proyecto_id)
            .collect();
        cols.sort_by_key(|col| (col.position(), col.id().get()));
        cols
    }

    pub fn add_kanban_column(
        &mut self,
        proyecto_id: ProyectoId,
        name: impl AsRef<str>,
        is_done: bool,
    ) -> Result<KanbanColumnId, KanbanColumnError> {
        if self.proyecto(proyecto_id).is_none() {
            return Err(KanbanColumnError::ProyectoNotFound);
        }

        let name = name.as_ref().trim();
        if name.is_empty() {
            return Err(KanbanColumnError::EmptyName);
        }

        if self
            .kanban_columns
            .iter()
            .any(|col| col.proyecto_id() == proyecto_id && names_match(col.name(), name))
        {
            return Err(KanbanColumnError::DuplicateName);
        }

        let position = self
            .kanban_columns
            .iter()
            .filter(|col| col.proyecto_id() == proyecto_id)
            .count();
        let id = KanbanColumnId::new(self.next_column_id);
        self.next_column_id += 1;
        self.kanban_columns.push(KanbanColumnDef::restore(
            id,
            proyecto_id,
            name.to_owned(),
            position,
            is_done,
        ));
        Ok(id)
    }

    pub fn rename_kanban_column(
        &mut self,
        id: KanbanColumnId,
        name: impl AsRef<str>,
    ) -> Result<(), KanbanColumnError> {
        let index = self
            .kanban_columns
            .iter()
            .position(|col| col.id() == id)
            .ok_or(KanbanColumnError::NotFound)?;
        let proyecto_id = self.kanban_columns[index].proyecto_id();

        let name = name.as_ref().trim();
        if name.is_empty() {
            return Err(KanbanColumnError::EmptyName);
        }

        if self.kanban_columns.iter().any(|col| {
            col.id() != id && col.proyecto_id() == proyecto_id && names_match(col.name(), name)
        }) {
            return Err(KanbanColumnError::DuplicateName);
        }

        self.kanban_columns[index].rename(name.to_owned());
        Ok(())
    }

    pub fn set_kanban_column_done(
        &mut self,
        id: KanbanColumnId,
        is_done: bool,
    ) -> Result<(), KanbanColumnError> {
        let index = self
            .kanban_columns
            .iter()
            .position(|col| col.id() == id)
            .ok_or(KanbanColumnError::NotFound)?;
        self.kanban_columns[index].set_is_done(is_done);
        let legacy = self.kanban_columns[index].legacy_column();
        for tarea in &mut self.tareas {
            if tarea.board() == TaskBoard::Kanban && tarea.column_id() == Some(id) {
                tarea.move_to_column(legacy, Some(id));
            }
        }
        Ok(())
    }

    /// Reorders a Kanban column within its project by `delta` (-1 left, +1 right).
    pub fn move_kanban_column(
        &mut self,
        id: KanbanColumnId,
        delta: isize,
    ) -> Result<(), KanbanColumnError> {
        let proyecto_id = self
            .kanban_column(id)
            .map(KanbanColumnDef::proyecto_id)
            .ok_or(KanbanColumnError::NotFound)?;

        let mut ordered: Vec<KanbanColumnId> = self
            .kanban_columns_of(proyecto_id)
            .into_iter()
            .map(KanbanColumnDef::id)
            .collect();
        let Some(pos) = ordered.iter().position(|cid| *cid == id) else {
            return Err(KanbanColumnError::NotFound);
        };
        let target = (pos as isize + delta).clamp(0, ordered.len().saturating_sub(1) as isize)
            as usize;
        if target != pos {
            let item = ordered.remove(pos);
            ordered.insert(target, item);
            self.apply_column_order(&ordered);
        }
        Ok(())
    }

    /// Deletes a Kanban column, migrating any tasks in it to an adjacent column.
    /// Rejects deleting the last remaining column on a project.
    pub fn delete_kanban_column(&mut self, id: KanbanColumnId) -> Result<(), KanbanColumnError> {
        let proyecto_id = self
            .kanban_column(id)
            .map(KanbanColumnDef::proyecto_id)
            .ok_or(KanbanColumnError::NotFound)?;

        let ordered: Vec<KanbanColumnId> = self
            .kanban_columns_of(proyecto_id)
            .into_iter()
            .map(KanbanColumnDef::id)
            .collect();
        if ordered.len() <= 1 {
            return Err(KanbanColumnError::LastColumn);
        }

        let pos = ordered
            .iter()
            .position(|cid| *cid == id)
            .ok_or(KanbanColumnError::NotFound)?;
        let fallback_id = if pos > 0 {
            ordered[pos - 1]
        } else {
            ordered[pos + 1]
        };
        let fallback_legacy = self
            .kanban_column(fallback_id)
            .map(KanbanColumnDef::legacy_column)
            .unwrap_or(KanbanColumn::Todo);

        for tarea in &mut self.tareas {
            if tarea.board() == TaskBoard::Kanban && tarea.column_id() == Some(id) {
                tarea.move_to_column(fallback_legacy, Some(fallback_id));
            }
        }

        self.kanban_columns.retain(|col| col.id() != id);
        let remaining: Vec<KanbanColumnId> = ordered
            .into_iter()
            .filter(|cid| *cid != id)
            .collect();
        self.apply_column_order(&remaining);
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

        let column_id = self.resolve_legacy_column_id(proyecto_id, column);
        let id = TareaId::new(self.next_tarea_id);
        self.next_tarea_id += 1;
        self.tareas.push(Tarea::kanban_in_column(
            id,
            proyecto_id,
            title.to_owned(),
            column,
            column_id,
        ));
        Ok(id)
    }

    pub fn create_kanban_tarea_in_column(
        &mut self,
        proyecto_id: ProyectoId,
        title: impl AsRef<str>,
        column_id: KanbanColumnId,
    ) -> Result<TareaId, CreateTareaError> {
        if self.proyecto(proyecto_id).is_none() {
            return Err(CreateTareaError::ProyectoNotFound);
        }

        let title = title.as_ref().trim();
        if title.is_empty() {
            return Err(CreateTareaError::EmptyTitle);
        }

        let Some(col) = self.kanban_column(column_id) else {
            return Err(CreateTareaError::NotFound);
        };
        if col.proyecto_id() != proyecto_id {
            return Err(CreateTareaError::NotFound);
        }
        let legacy = col.legacy_column();

        let id = TareaId::new(self.next_tarea_id);
        self.next_tarea_id += 1;
        self.tareas.push(Tarea::kanban_in_column(
            id,
            proyecto_id,
            title.to_owned(),
            legacy,
            Some(column_id),
        ));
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

    /// Toggles completion for either a Checklist task or a Kanban card (moving
    /// Kanban cards between the project's `is_done` column and first open column).
    pub fn toggle_tarea_completion(&mut self, id: TareaId) -> Result<(), ToggleTareaError> {
        let (board, proyecto_id, completed) = {
            let Some(tarea) = self.tarea(id) else {
                return Err(ToggleTareaError::NotFound);
            };
            (
                tarea.board(),
                tarea.proyecto_id(),
                self.is_tarea_completed(tarea),
            )
        };

        match board {
            TaskBoard::Checklist => self.toggle_tarea(id),
            TaskBoard::Kanban => {
                let cols = self.kanban_columns_of(proyecto_id);
                let target_col = if completed {
                    cols.iter()
                        .find(|col| !col.is_done())
                        .or_else(|| cols.first())
                        .copied()
                } else {
                    cols.iter()
                        .find(|col| col.is_done())
                        .or_else(|| cols.last())
                        .copied()
                };
                if let Some(col) = target_col {
                    let col_id = col.id();
                    let legacy = if completed {
                        KanbanColumn::Todo
                    } else {
                        KanbanColumn::Done
                    };
                    if let Some(tarea) = self.tareas.iter_mut().find(|t| t.id() == id) {
                        tarea.move_to_column(legacy, Some(col_id));
                    }
                } else {
                    let legacy = if completed {
                        KanbanColumn::Todo
                    } else {
                        KanbanColumn::Done
                    };
                    if let Some(tarea) = self.tareas.iter_mut().find(|t| t.id() == id) {
                        tarea.move_to_column(legacy, None);
                    }
                }
                Ok(())
            }
        }
    }

    pub fn move_kanban_tarea(
        &mut self,
        id: TareaId,
        column: KanbanColumn,
    ) -> Result<(), MoveTareaError> {
        let proyecto_id = {
            let Some(tarea) = self.tarea(id) else {
                return Err(MoveTareaError::NotFound);
            };
            if tarea.board() != TaskBoard::Kanban {
                return Err(MoveTareaError::WrongBoard);
            }
            tarea.proyecto_id()
        };

        let column_id = self.resolve_legacy_column_id(proyecto_id, column);
        let tarea = self
            .tareas
            .iter_mut()
            .find(|tarea| tarea.id() == id)
            .ok_or(MoveTareaError::NotFound)?;
        tarea.move_to_column(column, column_id);
        Ok(())
    }

    pub fn move_kanban_tarea_to_column(
        &mut self,
        id: TareaId,
        column_id: KanbanColumnId,
    ) -> Result<(), MoveTareaError> {
        let proyecto_id = {
            let Some(tarea) = self.tarea(id) else {
                return Err(MoveTareaError::NotFound);
            };
            if tarea.board() != TaskBoard::Kanban {
                return Err(MoveTareaError::WrongBoard);
            }
            tarea.proyecto_id()
        };

        let Some(col) = self.kanban_column(column_id) else {
            return Err(MoveTareaError::NotFound);
        };
        if col.proyecto_id() != proyecto_id {
            return Err(MoveTareaError::NotFound);
        }
        let legacy = col.legacy_column();

        let tarea = self
            .tareas
            .iter_mut()
            .find(|tarea| tarea.id() == id)
            .ok_or(MoveTareaError::NotFound)?;
        tarea.move_to_column(legacy, Some(column_id));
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

    pub fn create_subtarea(
        &mut self,
        tarea_id: TareaId,
        title: impl AsRef<str>,
    ) -> Result<SubtareaId, SubtareaError> {
        let title = title.as_ref().trim();
        if title.is_empty() {
            return Err(SubtareaError::EmptyTitle);
        }
        let Some(tarea) = self.tareas.iter_mut().find(|t| t.id() == tarea_id) else {
            return Err(SubtareaError::TareaNotFound);
        };
        let id = SubtareaId::new(self.next_subtarea_id);
        self.next_subtarea_id += 1;
        tarea
            .subtareas_mut()
            .push(Subtarea::restore(id, title.to_owned(), false));
        Ok(id)
    }

    pub fn toggle_subtarea(
        &mut self,
        tarea_id: TareaId,
        subtarea_id: SubtareaId,
    ) -> Result<(), SubtareaError> {
        let Some(tarea) = self.tareas.iter_mut().find(|t| t.id() == tarea_id) else {
            return Err(SubtareaError::TareaNotFound);
        };
        let Some(sub) = tarea
            .subtareas_mut()
            .iter_mut()
            .find(|s| s.id() == subtarea_id)
        else {
            return Err(SubtareaError::NotFound);
        };
        sub.toggle();
        Ok(())
    }

    pub fn rename_subtarea(
        &mut self,
        tarea_id: TareaId,
        subtarea_id: SubtareaId,
        title: impl AsRef<str>,
    ) -> Result<(), SubtareaError> {
        let title = title.as_ref().trim();
        if title.is_empty() {
            return Err(SubtareaError::EmptyTitle);
        }
        let Some(tarea) = self.tareas.iter_mut().find(|t| t.id() == tarea_id) else {
            return Err(SubtareaError::TareaNotFound);
        };
        let Some(sub) = tarea
            .subtareas_mut()
            .iter_mut()
            .find(|s| s.id() == subtarea_id)
        else {
            return Err(SubtareaError::NotFound);
        };
        sub.rename(title.to_owned());
        Ok(())
    }

    pub fn move_subtarea(
        &mut self,
        tarea_id: TareaId,
        subtarea_id: SubtareaId,
        delta: isize,
    ) -> Result<(), SubtareaError> {
        let Some(tarea) = self.tareas.iter_mut().find(|t| t.id() == tarea_id) else {
            return Err(SubtareaError::TareaNotFound);
        };
        let list = tarea.subtareas_mut();
        let Some(pos) = list.iter().position(|s| s.id() == subtarea_id) else {
            return Err(SubtareaError::NotFound);
        };
        let target = (pos as isize + delta).clamp(0, list.len().saturating_sub(1) as isize)
            as usize;
        if target != pos {
            let item = list.remove(pos);
            list.insert(target, item);
        }
        Ok(())
    }

    pub fn delete_subtarea(
        &mut self,
        tarea_id: TareaId,
        subtarea_id: SubtareaId,
    ) -> Result<(), SubtareaError> {
        let Some(tarea) = self.tareas.iter_mut().find(|t| t.id() == tarea_id) else {
            return Err(SubtareaError::TareaNotFound);
        };
        let list = tarea.subtareas_mut();
        let Some(pos) = list.iter().position(|s| s.id() == subtarea_id) else {
            return Err(SubtareaError::NotFound);
        };
        list.remove(pos);
        Ok(())
    }

    pub fn restore(entornos: Vec<Entorno>, proyectos: Vec<Proyecto>, tareas: Vec<Tarea>) -> Self {
        Self::restore_with_columns(entornos, proyectos, Vec::new(), tareas)
    }

    pub fn restore_with_columns(
        entornos: Vec<Entorno>,
        proyectos: Vec<Proyecto>,
        kanban_columns: Vec<KanbanColumnDef>,
        tareas: Vec<Tarea>,
    ) -> Self {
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
        let next_column_id = kanban_columns
            .iter()
            .map(|col| col.id().get())
            .max()
            .unwrap_or(0)
            + 1;
        let next_tarea_id = tareas
            .iter()
            .map(|tarea| tarea.id().get())
            .max()
            .unwrap_or(0)
            + 1;
        let next_subtarea_id = tareas
            .iter()
            .flat_map(|tarea| tarea.subtareas().iter())
            .map(|sub| sub.id().get())
            .max()
            .unwrap_or(0)
            + 1;

        let mut workspace = Self {
            entornos,
            proyectos,
            kanban_columns,
            tareas,
            next_entorno_id,
            next_proyecto_id,
            next_column_id,
            next_tarea_id,
            next_subtarea_id,
        };

        let project_ids: Vec<ProyectoId> =
            workspace.proyectos.iter().map(Proyecto::id).collect();
        for proyecto_id in project_ids {
            if !workspace
                .kanban_columns
                .iter()
                .any(|col| col.proyecto_id() == proyecto_id)
            {
                workspace.seed_default_columns(proyecto_id);
            }
        }

        // Reconcile any Kanban tasks whose column_id is missing or invalid.
        let tarea_fixes: Vec<(usize, KanbanColumn, Option<KanbanColumnId>)> = workspace
            .tareas
            .iter()
            .enumerate()
            .filter(|(_, t)| t.board() == TaskBoard::Kanban)
            .filter_map(|(idx, t)| {
                let valid = t.column_id().is_some_and(|cid| {
                    workspace
                        .kanban_column(cid)
                        .is_some_and(|c| c.proyecto_id() == t.proyecto_id())
                });
                if valid {
                    None
                } else {
                    let legacy = t.column().unwrap_or(KanbanColumn::Todo);
                    let resolved = workspace.resolve_legacy_column_id(t.proyecto_id(), legacy);
                    Some((idx, legacy, resolved))
                }
            })
            .collect();

        for (idx, legacy, resolved) in tarea_fixes {
            workspace.tareas[idx].move_to_column(legacy, resolved);
        }

        workspace
    }

    fn seed_default_columns(&mut self, proyecto_id: ProyectoId) {
        for (position, (name, is_done, _)) in DEFAULT_KANBAN_COLUMNS.into_iter().enumerate() {
            let id = KanbanColumnId::new(self.next_column_id);
            self.next_column_id += 1;
            self.kanban_columns.push(KanbanColumnDef::restore(
                id,
                proyecto_id,
                name.to_owned(),
                position,
                is_done,
            ));
        }
    }

    fn apply_column_order(&mut self, ordered: &[KanbanColumnId]) {
        for (pos, cid) in ordered.iter().enumerate() {
            if let Some(col) = self.kanban_columns.iter_mut().find(|c| c.id() == *cid) {
                col.set_position(pos);
            }
        }
    }

    fn resolve_legacy_column_id(
        &self,
        proyecto_id: ProyectoId,
        column: KanbanColumn,
    ) -> Option<KanbanColumnId> {
        let cols = self.kanban_columns_of(proyecto_id);
        if cols.is_empty() {
            return None;
        }
        match column {
            KanbanColumn::Done => cols
                .iter()
                .find(|c| c.is_done())
                .or_else(|| cols.last())
                .map(|c| c.id()),
            KanbanColumn::Todo => cols
                .iter()
                .find(|c| !c.is_done())
                .or_else(|| cols.first())
                .map(|c| c.id()),
            KanbanColumn::Doing => cols
                .iter()
                .filter(|c| !c.is_done())
                .nth(1)
                .or_else(|| cols.get(1))
                .or_else(|| cols.first())
                .map(|c| c.id()),
        }
    }
}

fn names_match(left: &str, right: &str) -> bool {
    left.to_lowercase() == right.to_lowercase()
}
