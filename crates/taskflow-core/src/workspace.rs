use crate::cita::{Cita, CitaDetails, CitaError, CitaId, validate_cita_fields};
use crate::date::{add_days, days_between, is_valid_iso_date, today_iso};
use crate::entorno::{CreateEntornoError, DeleteEntornoError, Entorno, EntornoId};
use crate::kanban::{
    DEFAULT_KANBAN_COLUMNS, KanbanColumnDef, KanbanColumnError, KanbanColumnId,
};
use crate::proyecto::{CreateProyectoError, DeleteProyectoError, Proyecto, ProyectoId};
use crate::style::AccentColor;
use crate::tarea::{
    ArchiveTareaError, CreateTareaError, DeleteTareaError, KanbanColumn, MoveTareaError,
    Recurrence, Subtarea, SubtareaError,
    SubtareaId, Tarea, TareaDetails, TareaId, TaskBoard, ToggleTareaError, UpdateTareaError,
    normalize_tags,
};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Workspace {
    entornos: Vec<Entorno>,
    proyectos: Vec<Proyecto>,
    kanban_columns: Vec<KanbanColumnDef>,
    tareas: Vec<Tarea>,
    citas: Vec<Cita>,
    next_entorno_id: u64,
    next_proyecto_id: u64,
    next_column_id: u64,
    next_tarea_id: u64,
    next_subtarea_id: u64,
    next_cita_id: u64,
}

impl Workspace {
    pub fn new() -> Self {
        Self {
            entornos: Vec::new(),
            proyectos: Vec::new(),
            kanban_columns: Vec::new(),
            tareas: Vec::new(),
            citas: Vec::new(),
            next_entorno_id: 1,
            next_proyecto_id: 1,
            next_column_id: 1,
            next_tarea_id: 1,
            next_subtarea_id: 1,
            next_cita_id: 1,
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
        self.citas.retain(|cita| cita.entorno_id() != id);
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

    /// Archives or restores a project. Archived projects keep all their tasks
    /// but are hidden from the Agenda and Calendar.
    pub fn set_proyecto_archived(
        &mut self,
        id: ProyectoId,
        archived: bool,
    ) -> Result<(), DeleteProyectoError> {
        let Some(proyecto) = self
            .proyectos
            .iter_mut()
            .find(|proyecto| proyecto.id() == id)
        else {
            return Err(DeleteProyectoError::NotFound);
        };
        proyecto.set_archived(archived);
        Ok(())
    }

    /// Projects of a space that are not archived, in creation order.
    pub fn active_proyectos_of(&self, entorno_id: EntornoId) -> Vec<&Proyecto> {
        self.proyectos
            .iter()
            .filter(|proyecto| proyecto.entorno_id() == entorno_id && !proyecto.is_archived())
            .collect()
    }

    /// Archived projects of a space, in creation order.
    pub fn archived_proyectos_of(&self, entorno_id: EntornoId) -> Vec<&Proyecto> {
        self.proyectos
            .iter()
            .filter(|proyecto| proyecto.entorno_id() == entorno_id && proyecto.is_archived())
            .collect()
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
        for cita in &mut self.citas {
            if cita.proyecto_id() == Some(id) {
                cita.clear_proyecto();
            }
        }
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
        self.set_kanban_column_done_on(id, is_done, &today_iso())
    }

    pub fn set_kanban_column_done_on(
        &mut self,
        id: KanbanColumnId,
        is_done: bool,
        today: &str,
    ) -> Result<(), KanbanColumnError> {
        let index = self
            .kanban_columns
            .iter()
            .position(|col| col.id() == id)
            .ok_or(KanbanColumnError::NotFound)?;
        let before = self.completion_in_column(id);
        self.kanban_columns[index].set_is_done(is_done);
        let legacy = self.kanban_columns[index].legacy_column();
        for tarea in &mut self.tareas {
            if tarea.board() == TaskBoard::Kanban && tarea.column_id() == Some(id) {
                tarea.move_to_column(legacy, Some(id));
            }
        }
        for (tarea_id, was_completed) in before {
            self.sync_completion(tarea_id, was_completed, today);
        }
        Ok(())
    }

    /// Sets how many cards a column should hold at most. `None` or zero
    /// removes the limit. It never blocks a card, it only warns.
    pub fn set_kanban_column_limit(
        &mut self,
        id: KanbanColumnId,
        limit: Option<u16>,
    ) -> Result<(), KanbanColumnError> {
        self.kanban_columns
            .iter_mut()
            .find(|col| col.id() == id)
            .ok_or(KanbanColumnError::NotFound)?
            .set_limit(limit);
        Ok(())
    }

    /// Every card of a column with whether it counts as completed.
    fn completion_in_column(&self, id: KanbanColumnId) -> Vec<(TareaId, bool)> {
        self.tareas
            .iter()
            .filter(|tarea| tarea.column_id() == Some(id))
            .map(|tarea| (tarea.id(), self.is_tarea_completed(tarea)))
            .collect()
    }

    /// Keeps the completion date in step after a task may have changed state,
    /// and schedules the next repetition of a task that was just completed.
    fn sync_completion(
        &mut self,
        id: TareaId,
        was_completed: bool,
        today: &str,
    ) -> Option<TareaId> {
        let completed = self
            .tarea(id)
            .is_some_and(|tarea| self.is_tarea_completed(tarea));
        if completed == was_completed {
            return None;
        }
        if let Some(tarea) = self.tareas.iter_mut().find(|tarea| tarea.id() == id) {
            tarea.set_completed_on(completed.then(|| today.to_owned()));
        }
        if completed {
            self.spawn_next_recurrence(id, today)
        } else {
            None
        }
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

        let moved = self.completion_in_column(id);
        for &(tarea_id, _) in &moved {
            if let Some(tarea) = self.tareas.iter_mut().find(|t| t.id() == tarea_id) {
                tarea.move_to_column(fallback_legacy, Some(fallback_id));
            }
            self.place_tarea_at_column_end(tarea_id);
        }

        self.kanban_columns.retain(|col| col.id() != id);
        let remaining: Vec<KanbanColumnId> = ordered
            .into_iter()
            .filter(|cid| *cid != id)
            .collect();
        self.apply_column_order(&remaining);
        let today = today_iso();
        for (tarea_id, was_completed) in moved {
            self.sync_completion(tarea_id, was_completed, &today);
        }
        Ok(())
    }

    pub fn tareas(&self) -> &[Tarea] {
        &self.tareas
    }

    pub fn tarea(&self, id: TareaId) -> Option<&Tarea> {
        self.tareas.iter().find(|tarea| tarea.id() == id)
    }

    /// Every task of a project, on both boards and including archived ones.
    pub fn tareas_of(&self, proyecto_id: ProyectoId) -> Vec<&Tarea> {
        self.tareas
            .iter()
            .filter(|tarea| tarea.proyecto_id() == proyecto_id)
            .collect()
    }

    /// Tasks shown on one board of a project. Archived tasks are left out.
    pub fn tareas_of_board(&self, proyecto_id: ProyectoId, board: TaskBoard) -> Vec<&Tarea> {
        self.tareas
            .iter()
            .filter(|tarea| {
                tarea.proyecto_id() == proyecto_id
                    && tarea.board() == board
                    && !tarea.is_archived()
            })
            .collect()
    }

    /// Archived tasks of a project, the last completed first.
    pub fn archived_tareas_of(&self, proyecto_id: ProyectoId) -> Vec<&Tarea> {
        let mut tareas: Vec<&Tarea> = self
            .tareas
            .iter()
            .filter(|tarea| tarea.proyecto_id() == proyecto_id && tarea.is_archived())
            .collect();
        tareas.sort_by(|a, b| b.completed_on().cmp(&a.completed_on()));
        tareas
    }

    /// Archives a completed task, or brings an archived one back to its list.
    /// Open tasks cannot be archived: they would be hidden work.
    pub fn set_tarea_archived(
        &mut self,
        id: TareaId,
        archived: bool,
    ) -> Result<(), ArchiveTareaError> {
        let tarea = self.tarea(id).ok_or(ArchiveTareaError::NotFound)?;
        if archived && !self.is_tarea_completed(tarea) {
            return Err(ArchiveTareaError::NotCompleted);
        }
        if let Some(tarea) = self.tareas.iter_mut().find(|tarea| tarea.id() == id) {
            tarea.set_archived(archived);
        }
        // Its column may have stopped being a done column in the meantime.
        let completed = self
            .tarea(id)
            .is_some_and(|tarea| self.is_tarea_completed(tarea));
        if !completed
            && let Some(tarea) = self.tareas.iter_mut().find(|tarea| tarea.id() == id)
        {
            tarea.set_completed_on(None);
        }
        Ok(())
    }

    /// Archives every completed task on one board of a project. Returns how
    /// many were archived.
    pub fn archive_completed(&mut self, proyecto_id: ProyectoId, board: TaskBoard) -> usize {
        let completed: Vec<TareaId> = self
            .tareas_of_board(proyecto_id, board)
            .into_iter()
            .filter(|tarea| self.is_tarea_completed(tarea))
            .map(Tarea::id)
            .collect();
        for tarea in &mut self.tareas {
            if completed.contains(&tarea.id()) {
                tarea.set_archived(true);
            }
        }
        completed.len()
    }

    /// Moves a task to another project, onto the board that project uses. It
    /// keeps all its data and stays completed or open; on a Kanban board that
    /// means the done column or the first open one.
    pub fn move_tarea_to_proyecto_on(
        &mut self,
        id: TareaId,
        target: ProyectoId,
        today: &str,
    ) -> Result<(), MoveTareaError> {
        let board = self
            .proyecto(target)
            .ok_or(MoveTareaError::NotFound)?
            .board();
        let tarea = self.tarea(id).ok_or(MoveTareaError::NotFound)?;
        if tarea.proyecto_id() == target {
            return Ok(());
        }
        let was_completed = self.is_tarea_completed(tarea);
        let column = if was_completed {
            KanbanColumn::Done
        } else {
            KanbanColumn::Todo
        };
        let column_id = match board {
            TaskBoard::Kanban => self.resolve_legacy_column_id(target, column),
            TaskBoard::Checklist => None,
        };
        if let Some(tarea) = self.tareas.iter_mut().find(|tarea| tarea.id() == id) {
            let done = was_completed && board == TaskBoard::Checklist;
            tarea.move_to_proyecto(target, board, done, column, column_id);
        }
        self.place_tarea_at_column_end(id);
        self.sync_completion(id, was_completed, today);
        Ok(())
    }

    /// Copies a task right below the original. The copy starts open, with its
    /// subtasks unchecked.
    pub fn duplicate_tarea(&mut self, id: TareaId) -> Result<TareaId, CreateTareaError> {
        let index = self
            .tareas
            .iter()
            .position(|tarea| tarea.id() == id)
            .ok_or(CreateTareaError::NotFound)?;
        let original = self.tareas[index].clone();
        let new_id = TareaId::new(self.next_tarea_id);
        self.next_tarea_id += 1;

        let subtareas = original
            .subtareas()
            .iter()
            .map(|sub| {
                let sub_id = SubtareaId::new(self.next_subtarea_id);
                self.next_subtarea_id += 1;
                Subtarea::restore(sub_id, sub.title().to_owned(), false)
            })
            .collect();
        let (column, column_id) = if self.is_tarea_completed(&original) {
            let column = KanbanColumn::Todo;
            (
                column,
                self.resolve_legacy_column_id(original.proyecto_id(), column),
            )
        } else {
            (
                original.column().unwrap_or(KanbanColumn::Todo),
                original.column_id(),
            )
        };
        self.tareas.insert(
            index + 1,
            Tarea::restore_with_recurrence_day(
                new_id,
                original.proyecto_id(),
                original.title().to_owned(),
                original.board(),
                false,
                column,
                column_id,
                original.priority(),
                original.due_date().map(str::to_owned),
                original.notes().to_owned(),
                original.tags().to_vec(),
                subtareas,
                original.recurrence(),
                original.recurrence_day(),
            ),
        );
        Ok(new_id)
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
        tarea.update_details(
            title.to_owned(),
            details.priority,
            due_date,
            notes,
            tags,
            details.recurrence,
        );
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

    fn spawn_next_recurrence(&mut self, completed_id: TareaId, today: &str) -> Option<TareaId> {
        let (
            proyecto_id,
            title,
            board,
            priority,
            old_due,
            notes,
            tags,
            recurrence,
            recurrence_day,
            subtask_titles,
        ) = {
            let tarea = self.tareas.iter_mut().find(|t| t.id() == completed_id)?;
            let recurrence = tarea.recurrence();
            if !recurrence.is_recurring() {
                return None;
            }
            let snapshot = (
                tarea.proyecto_id(),
                tarea.title().to_owned(),
                tarea.board(),
                tarea.priority(),
                tarea.due_date().map(str::to_owned),
                tarea.notes().to_owned(),
                tarea.tags().to_vec(),
                recurrence,
                tarea.recurrence_day(),
                tarea
                    .subtareas()
                    .iter()
                    .map(|sub| sub.title().to_owned())
                    .collect::<Vec<_>>(),
            );
            // Clear recurrence on the completed historical task so toggling it
            // back and forth never spawns duplicate occurrences.
            tarea.clear_recurrence();
            snapshot
        };

        let next_due = recurrence.next_due_date_on_day(old_due.as_deref(), today, recurrence_day);
        let new_id = TareaId::new(self.next_tarea_id);
        self.next_tarea_id += 1;

        let fresh_subtareas: Vec<Subtarea> = subtask_titles
            .into_iter()
            .map(|sub_title| {
                let sub_id = SubtareaId::new(self.next_subtarea_id);
                self.next_subtarea_id += 1;
                Subtarea::restore(sub_id, sub_title, false)
            })
            .collect();

        let (column, column_id) = match board {
            TaskBoard::Checklist => (KanbanColumn::Todo, None),
            TaskBoard::Kanban => {
                let cols = self.kanban_columns_of(proyecto_id);
                let target_col = cols
                    .iter()
                    .find(|col| !col.is_done())
                    .or_else(|| cols.first())
                    .copied();
                match target_col {
                    Some(col) => (col.legacy_column(), Some(col.id())),
                    None => (KanbanColumn::Todo, None),
                }
            }
        };

        self.tareas.push(Tarea::restore_with_recurrence_day(
            new_id,
            proyecto_id,
            title,
            board,
            false,
            column,
            column_id,
            priority,
            next_due,
            notes,
            tags,
            fresh_subtareas,
            recurrence,
            recurrence_day,
        ));
        Some(new_id)
    }

    pub fn toggle_tarea(&mut self, id: TareaId) -> Result<(), ToggleTareaError> {
        self.toggle_tarea_on(id, &today_iso()).map(|_| ())
    }

    pub fn toggle_tarea_on(
        &mut self,
        id: TareaId,
        today: &str,
    ) -> Result<Option<TareaId>, ToggleTareaError> {
        let Some(tarea) = self.tareas.iter_mut().find(|tarea| tarea.id() == id) else {
            return Err(ToggleTareaError::NotFound);
        };
        if tarea.board() != TaskBoard::Checklist {
            return Err(ToggleTareaError::WrongBoard);
        }
        if tarea.is_archived() {
            return Ok(None);
        }

        let was_completed = tarea.done();
        tarea.toggle();
        Ok(self.sync_completion(id, was_completed, today))
    }

    /// Toggles completion for either a Checklist task or a Kanban card (moving
    /// Kanban cards between the project's `is_done` column and first open column).
    pub fn toggle_tarea_completion(&mut self, id: TareaId) -> Result<(), ToggleTareaError> {
        self.toggle_tarea_completion_on(id, &today_iso())
            .map(|_| ())
    }

    pub fn toggle_tarea_completion_on(
        &mut self,
        id: TareaId,
        today: &str,
    ) -> Result<Option<TareaId>, ToggleTareaError> {
        let (board, proyecto_id, completed) = {
            let Some(tarea) = self.tarea(id) else {
                return Err(ToggleTareaError::NotFound);
            };
            if tarea.is_archived() {
                return Ok(None);
            }
            (
                tarea.board(),
                tarea.proyecto_id(),
                self.is_tarea_completed(tarea),
            )
        };

        match board {
            TaskBoard::Checklist => self.toggle_tarea_on(id, today),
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
                    let changed = self.column_key(id) != Some(col_id);
                    if let Some(tarea) = self.tareas.iter_mut().find(|t| t.id() == id) {
                        tarea.move_to_column(legacy, Some(col_id));
                    }
                    if changed {
                        self.place_tarea_at_column_end(id);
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
                Ok(self.sync_completion(id, completed, today))
            }
        }
    }

    pub fn move_kanban_tarea(
        &mut self,
        id: TareaId,
        column: KanbanColumn,
    ) -> Result<(), MoveTareaError> {
        self.move_kanban_tarea_on(id, column, &today_iso())
            .map(|_| ())
    }

    pub fn move_kanban_tarea_on(
        &mut self,
        id: TareaId,
        column: KanbanColumn,
        today: &str,
    ) -> Result<Option<TareaId>, MoveTareaError> {
        let (proyecto_id, was_completed) = {
            let Some(tarea) = self.tarea(id) else {
                return Err(MoveTareaError::NotFound);
            };
            if tarea.board() != TaskBoard::Kanban {
                return Err(MoveTareaError::WrongBoard);
            }
            if tarea.is_archived() {
                return Err(MoveTareaError::Archived);
            }
            (tarea.proyecto_id(), self.is_tarea_completed(tarea))
        };

        let column_id = self.resolve_legacy_column_id(proyecto_id, column);
        let changed = self.column_key(id) != column_id;
        let tarea = self
            .tareas
            .iter_mut()
            .find(|tarea| tarea.id() == id)
            .ok_or(MoveTareaError::NotFound)?;
        tarea.move_to_column(column, column_id);
        if changed {
            self.place_tarea_at_column_end(id);
        }
        Ok(self.sync_completion(id, was_completed, today))
    }

    pub fn move_kanban_tarea_to_column(
        &mut self,
        id: TareaId,
        column_id: KanbanColumnId,
    ) -> Result<(), MoveTareaError> {
        self.move_kanban_tarea_to_column_on(id, column_id, &today_iso())
            .map(|_| ())
    }

    pub fn move_kanban_tarea_to_column_on(
        &mut self,
        id: TareaId,
        column_id: KanbanColumnId,
        today: &str,
    ) -> Result<Option<TareaId>, MoveTareaError> {
        let (proyecto_id, was_completed) = {
            let Some(tarea) = self.tarea(id) else {
                return Err(MoveTareaError::NotFound);
            };
            if tarea.board() != TaskBoard::Kanban {
                return Err(MoveTareaError::WrongBoard);
            }
            if tarea.is_archived() {
                return Err(MoveTareaError::Archived);
            }
            (tarea.proyecto_id(), self.is_tarea_completed(tarea))
        };

        let Some(col) = self.kanban_column(column_id) else {
            return Err(MoveTareaError::NotFound);
        };
        if col.proyecto_id() != proyecto_id {
            return Err(MoveTareaError::NotFound);
        }
        let legacy = col.legacy_column();
        let changed = self.column_key(id) != Some(column_id);

        let tarea = self
            .tareas
            .iter_mut()
            .find(|tarea| tarea.id() == id)
            .ok_or(MoveTareaError::NotFound)?;
        tarea.move_to_column(legacy, Some(column_id));
        if changed {
            self.place_tarea_at_column_end(id);
        }
        Ok(self.sync_completion(id, was_completed, today))
    }

    /// Moves a Kanban card into `column_id` and places it at `index` among the
    /// other cards of that column. `index` is counted without the dragged card.
    /// An index past the end lands at the bottom. Recurrence still fires when
    /// the card newly enters a done column.
    pub fn move_kanban_tarea_to_index_on(
        &mut self,
        id: TareaId,
        column_id: KanbanColumnId,
        index: usize,
        today: &str,
    ) -> Result<Option<TareaId>, MoveTareaError> {
        let spawned = self.move_kanban_tarea_to_column_on(id, column_id, today)?;
        self.place_tarea_at_column_index(id, index);
        Ok(spawned)
    }

    /// Moves a task up (negative delta) or down (positive delta) among its
    /// siblings: the tasks of the same project and board and, for Kanban
    /// cards, the same column. Tasks of other columns, boards or projects keep
    /// their order. Moving past the first or last sibling is a no-op.
    pub fn move_tarea_order(
        &mut self,
        id: TareaId,
        delta: isize,
    ) -> Result<(), MoveTareaError> {
        let Some(index) = self.tareas.iter().position(|tarea| tarea.id() == id) else {
            return Err(MoveTareaError::NotFound);
        };
        if delta == 0 {
            return Ok(());
        }
        let siblings = self.sibling_indices(index);
        let Some(pos) = siblings.iter().position(|&i| i == index) else {
            return Ok(());
        };
        let target = pos as isize + delta;
        if target < 0 || target >= siblings.len() as isize {
            return Ok(());
        }
        let mut ordered: Vec<Tarea> = siblings
            .iter()
            .map(|&i| self.tareas[i].clone())
            .collect();
        let item = ordered.remove(pos);
        ordered.insert(target as usize, item);
        for (&slot, tarea) in siblings.iter().zip(ordered) {
            self.tareas[slot] = tarea;
        }
        Ok(())
    }

    /// Whether a task can move up and down among its siblings.
    pub fn tarea_order_bounds(&self, id: TareaId) -> Option<(bool, bool)> {
        let index = self.tareas.iter().position(|tarea| tarea.id() == id)?;
        let siblings = self.sibling_indices(index);
        let pos = siblings.iter().position(|&i| i == index)?;
        Some((pos > 0, pos + 1 < siblings.len()))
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

    pub fn citas(&self) -> &[Cita] {
        &self.citas
    }

    pub fn cita(&self, id: CitaId) -> Option<&Cita> {
        self.citas.iter().find(|cita| cita.id() == id)
    }

    pub fn citas_of_entorno(&self, entorno_id: EntornoId) -> Vec<&Cita> {
        let mut items: Vec<&Cita> = self
            .citas
            .iter()
            .filter(|cita| cita.entorno_id() == entorno_id)
            .collect();
        items.sort_by(|a, b| {
            a.date()
                .cmp(b.date())
                .then_with(|| a.start_time().cmp(&b.start_time()))
                .then_with(|| a.end_time().cmp(&b.end_time()))
                .then_with(|| a.id().cmp(&b.id()))
        });
        items
    }

    pub fn citas_on_date(&self, entorno_id: EntornoId, date: &str) -> Vec<&Cita> {
        let mut items: Vec<&Cita> = self
            .citas
            .iter()
            .filter(|cita| cita.entorno_id() == entorno_id && cita.occurs_on(date))
            .collect();
        items.sort_by(|a, b| {
            a.start_time()
                .cmp(&b.start_time())
                .then_with(|| a.end_time().cmp(&b.end_time()))
                .then_with(|| a.id().cmp(&b.id()))
        });
        items
    }

    pub fn add_cita(&mut self, details: CitaDetails) -> Result<CitaId, CitaError> {
        if self.entorno(details.entorno_id).is_none() {
            return Err(CitaError::EntornoNotFound);
        }
        if let Some(proyecto_id) = details.proyecto_id {
            let Some(proyecto) = self.proyecto(proyecto_id) else {
                return Err(CitaError::ProyectoNotFound);
            };
            if proyecto.entorno_id() != details.entorno_id {
                return Err(CitaError::ProyectoEntornoMismatch);
            }
        }
        let (title, date, start_time, end_time, location, notes) =
            validate_cita_fields(&details)?;

        let id = CitaId::new(self.next_cita_id);
        self.next_cita_id += 1;
        let mut cita = Cita::new(
            id,
            details.entorno_id,
            details.proyecto_id,
            title,
            date,
            start_time,
            end_time,
            location,
            notes,
            details.color,
        );
        cita.set_schedule(details.schedule);
        self.citas.push(cita);
        Ok(id)
    }

    /// Edits a whole series from one of its occurrences. Moving that
    /// occurrence to another day moves the series by the same days.
    pub fn update_cita_series(
        &mut self,
        id: CitaId,
        occurrence: &str,
        mut details: CitaDetails,
    ) -> Result<(), CitaError> {
        let cita = self.cita(id).ok_or(CitaError::NotFound)?;
        let moved = days_between(occurrence, details.date.trim()).ok_or(CitaError::InvalidDate)?;
        details.date = add_days(cita.date(), moved).ok_or(CitaError::InvalidDate)?;
        // An until that still matches the series moves with it. A new one is
        // already the date the user asked for.
        let shift_until = moved != 0 && details.schedule.until.as_deref() == cita.until();
        self.update_cita(id, details)?;
        if moved != 0
            && let Some(cita) = self.citas.iter_mut().find(|cita| cita.id() == id)
        {
            cita.shift_excluded(moved);
            if shift_until {
                cita.shift_until(moved);
            }
        }
        Ok(())
    }

    /// Edits one occurrence of a series on its own: the series skips that date
    /// and a separate appointment takes its place.
    pub fn detach_cita_occurrence(
        &mut self,
        id: CitaId,
        occurrence: &str,
        mut details: CitaDetails,
    ) -> Result<CitaId, CitaError> {
        if self.cita(id).is_none() {
            return Err(CitaError::NotFound);
        }
        details.schedule.recurrence = Recurrence::None;
        let detached = self.add_cita(details)?;
        self.exclude_cita_occurrence(id, occurrence)?;
        Ok(detached)
    }

    /// Deletes one occurrence of a series. A series left without dates is
    /// deleted too.
    pub fn exclude_cita_occurrence(
        &mut self,
        id: CitaId,
        occurrence: &str,
    ) -> Result<(), CitaError> {
        if !is_valid_iso_date(occurrence) {
            return Err(CitaError::InvalidDate);
        }
        let cita = self
            .citas
            .iter_mut()
            .find(|cita| cita.id() == id)
            .ok_or(CitaError::NotFound)?;
        cita.exclude(occurrence);
        let first = cita.date().to_owned();
        if cita.next_occurrence(&first).is_none() {
            return self.delete_cita(id);
        }
        Ok(())
    }

    pub fn update_cita(&mut self, id: CitaId, details: CitaDetails) -> Result<(), CitaError> {
        let index = self
            .citas
            .iter()
            .position(|cita| cita.id() == id)
            .ok_or(CitaError::NotFound)?;
        if self.entorno(details.entorno_id).is_none() {
            return Err(CitaError::EntornoNotFound);
        }
        if let Some(proyecto_id) = details.proyecto_id {
            let Some(proyecto) = self.proyecto(proyecto_id) else {
                return Err(CitaError::ProyectoNotFound);
            };
            if proyecto.entorno_id() != details.entorno_id {
                return Err(CitaError::ProyectoEntornoMismatch);
            }
        }
        let (title, date, start_time, end_time, location, notes) =
            validate_cita_fields(&details)?;

        self.citas[index].update(
            details.entorno_id,
            details.proyecto_id,
            title,
            date,
            start_time,
            end_time,
            location,
            notes,
            details.color,
        );
        self.citas[index].set_schedule(details.schedule);
        Ok(())
    }

    pub fn delete_cita(&mut self, id: CitaId) -> Result<(), CitaError> {
        let index = self
            .citas
            .iter()
            .position(|cita| cita.id() == id)
            .ok_or(CitaError::NotFound)?;
        self.citas.remove(index);
        Ok(())
    }

    pub fn restore_with_columns(
        entornos: Vec<Entorno>,
        proyectos: Vec<Proyecto>,
        kanban_columns: Vec<KanbanColumnDef>,
        tareas: Vec<Tarea>,
    ) -> Self {
        Self::restore_with_citas(entornos, proyectos, kanban_columns, tareas, Vec::new())
    }

    pub fn restore_with_citas(
        entornos: Vec<Entorno>,
        proyectos: Vec<Proyecto>,
        kanban_columns: Vec<KanbanColumnDef>,
        tareas: Vec<Tarea>,
        citas: Vec<Cita>,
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
        let next_cita_id = citas
            .iter()
            .map(|cita| cita.id().get())
            .max()
            .unwrap_or(0)
            + 1;

        let mut workspace = Self {
            entornos,
            proyectos,
            kanban_columns,
            tareas,
            citas,
            next_entorno_id,
            next_proyecto_id,
            next_column_id,
            next_tarea_id,
            next_subtarea_id,
            next_cita_id,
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

    fn column_key(&self, id: TareaId) -> Option<KanbanColumnId> {
        self.tarea(id).and_then(Tarea::column_id)
    }

    fn same_siblings(&self, a: &Tarea, b: &Tarea) -> bool {
        if a.proyecto_id() != b.proyecto_id()
            || a.board() != b.board()
            || a.is_archived() != b.is_archived()
        {
            return false;
        }
        a.board() != TaskBoard::Kanban || a.column_id() == b.column_id()
    }

    fn sibling_indices(&self, index: usize) -> Vec<usize> {
        let tarea = &self.tareas[index];
        self.tareas
            .iter()
            .enumerate()
            .filter(|(_, other)| self.same_siblings(tarea, other))
            .map(|(i, _)| i)
            .collect()
    }

    /// Places a Kanban card at `index` among the other cards of its column.
    fn place_tarea_at_column_index(&mut self, id: TareaId, index: usize) {
        let Some(from) = self.tareas.iter().position(|tarea| tarea.id() == id) else {
            return;
        };
        let tarea = self.tareas.remove(from);
        let siblings: Vec<usize> = self
            .tareas
            .iter()
            .enumerate()
            .filter(|(_, other)| self.same_siblings(&tarea, other))
            .map(|(i, _)| i)
            .collect();
        let slot = index.min(siblings.len());
        let insert_at = if slot == siblings.len() {
            siblings
                .last()
                .map(|last| last + 1)
                .unwrap_or(self.tareas.len())
        } else {
            siblings[slot]
        };
        self.tareas.insert(insert_at, tarea);
    }

    /// Moves a task so it becomes the last of its siblings (used when a Kanban
    /// card lands in another column).
    fn place_tarea_at_column_end(&mut self, id: TareaId) {
        let Some(index) = self.tareas.iter().position(|tarea| tarea.id() == id) else {
            return;
        };
        let tarea = self.tareas.remove(index);
        let last = self
            .tareas
            .iter()
            .rposition(|other| self.same_siblings(&tarea, other));
        match last {
            Some(last) => self.tareas.insert(last + 1, tarea),
            None => self.tareas.push(tarea),
        }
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

#[cfg(test)]
mod ordering_and_archive_tests {
    use super::*;
    use crate::agenda::AgendaScope;
    use crate::calendar::CalendarMonth;
    use crate::tarea::TareaDetails;

    fn titles(items: Vec<&Tarea>) -> Vec<&str> {
        items.into_iter().map(Tarea::title).collect()
    }

    fn set_due(ws: &mut Workspace, id: TareaId, due: &str) {
        let title = ws.tarea(id).unwrap().title().to_owned();
        ws.update_tarea(
            id,
            TareaDetails {
                title,
                priority: crate::tarea::Priority::None,
                due_date: Some(due.to_owned()),
                notes: String::new(),
                tags: Vec::new(),
                recurrence: crate::tarea::Recurrence::None,
            },
        )
        .unwrap();
    }

    #[test]
    fn archives_and_restores_projects_keeping_their_tasks() {
        let mut ws = Workspace::new();
        let e = ws.create_entorno("Personal").unwrap();
        let a = ws.create_proyecto(e, "Alpha").unwrap();
        let b = ws.create_proyecto(e, "Beta").unwrap();
        ws.create_tarea(a, "One").unwrap();
        assert!(!ws.proyecto(a).unwrap().is_archived());

        ws.set_proyecto_archived(a, true).unwrap();
        assert!(ws.proyecto(a).unwrap().is_archived());
        assert_eq!(ws.tareas_of(a).len(), 1);
        assert_eq!(
            ws.active_proyectos_of(e)
                .iter()
                .map(|p| p.id())
                .collect::<Vec<_>>(),
            vec![b]
        );
        assert_eq!(
            ws.archived_proyectos_of(e)
                .iter()
                .map(|p| p.id())
                .collect::<Vec<_>>(),
            vec![a]
        );

        ws.set_proyecto_archived(a, false).unwrap();
        assert!(!ws.proyecto(a).unwrap().is_archived());
        assert_eq!(ws.active_proyectos_of(e).len(), 2);
        assert!(ws.archived_proyectos_of(e).is_empty());

        assert_eq!(
            ws.set_proyecto_archived(ProyectoId::new(999), true),
            Err(DeleteProyectoError::NotFound)
        );
    }

    #[test]
    fn archived_projects_are_excluded_from_agenda_and_calendar() {
        let mut ws = Workspace::new();
        let e = ws.create_entorno("Personal").unwrap();
        let a = ws.create_proyecto(e, "Alpha").unwrap();
        let b = ws.create_proyecto(e, "Beta").unwrap();
        let t1 = ws.create_tarea(a, "Alpha task").unwrap();
        let t2 = ws.create_tarea(b, "Beta task").unwrap();
        set_due(&mut ws, t1, "2026-12-10");
        set_due(&mut ws, t2, "2026-12-10");
        let month = CalendarMonth::new(2026, 12).unwrap();

        assert_eq!(ws.agenda_counts("2026-12-01").upcoming, 2);
        assert_eq!(
            ws.calendar_tasks_for_date("2026-12-10", true, |_| true).len(),
            2
        );

        ws.set_proyecto_archived(a, true).unwrap();
        assert_eq!(ws.agenda_counts("2026-12-01").upcoming, 1);
        let groups = ws.agenda_groups("2026-12-01", AgendaScope::AllUpcoming, true, |_| true);
        let agenda_titles: Vec<&str> = groups
            .iter()
            .flat_map(|g| g.items.iter().map(|item| item.tarea.title()))
            .collect();
        assert_eq!(agenda_titles, vec!["Beta task"]);
        let day = ws.calendar_tasks_for_date("2026-12-10", true, |_| true);
        assert_eq!(day.len(), 1);
        assert_eq!(day[0].tarea.title(), "Beta task");
        let grouped = ws.calendar_tasks_for_month(month, true, |_| true);
        assert_eq!(grouped.get("2026-12-10").map(Vec::len), Some(1));
        // Tasks stay intact inside the archived project.
        assert_eq!(titles(ws.tareas_of(a)), vec!["Alpha task"]);

        ws.set_proyecto_archived(a, false).unwrap();
        assert_eq!(ws.agenda_counts("2026-12-01").upcoming, 2);
        assert_eq!(
            ws.calendar_tasks_for_month(month, true, |_| true)
                .get("2026-12-10")
                .map(Vec::len),
            Some(2)
        );
    }

    #[test]
    fn reorders_checklist_tasks_within_their_project() {
        let mut ws = Workspace::new();
        let e = ws.create_entorno("Personal").unwrap();
        let a = ws.create_proyecto(e, "Alpha").unwrap();
        let b = ws.create_proyecto(e, "Beta").unwrap();
        let t1 = ws.create_tarea(a, "A1").unwrap();
        let other = ws.create_tarea(b, "B1").unwrap();
        let t2 = ws.create_tarea(a, "A2").unwrap();
        let t3 = ws.create_tarea(a, "A3").unwrap();

        assert_eq!(ws.tarea_order_bounds(t1), Some((false, true)));
        assert_eq!(ws.tarea_order_bounds(t3), Some((true, false)));

        // Top boundary is a no-op.
        ws.move_tarea_order(t1, -1).unwrap();
        assert_eq!(titles(ws.tareas_of_board(a, TaskBoard::Checklist)), vec!["A1", "A2", "A3"]);

        ws.move_tarea_order(t3, -1).unwrap();
        assert_eq!(titles(ws.tareas_of_board(a, TaskBoard::Checklist)), vec!["A1", "A3", "A2"]);
        ws.move_tarea_order(t1, 1).unwrap();
        assert_eq!(titles(ws.tareas_of_board(a, TaskBoard::Checklist)), vec!["A3", "A1", "A2"]);

        // Bottom boundary is a no-op.
        ws.move_tarea_order(t2, 1).unwrap();
        assert_eq!(titles(ws.tareas_of_board(a, TaskBoard::Checklist)), vec!["A3", "A1", "A2"]);

        // Other projects are untouched.
        assert_eq!(titles(ws.tareas_of(b)), vec!["B1"]);
        assert_eq!(ws.tarea(other).unwrap().title(), "B1");
        let _ = t1;

        assert_eq!(
            ws.move_tarea_order(TareaId::new(999), 1),
            Err(MoveTareaError::NotFound)
        );
    }

    #[test]
    fn reorders_kanban_cards_within_their_column_only() {
        let mut ws = Workspace::new();
        let e = ws.create_entorno("Personal").unwrap();
        let p = ws.create_proyecto(e, "Board").unwrap();
        ws.set_proyecto_board(p, TaskBoard::Kanban).unwrap();
        let cols = ws.kanban_columns_of(p);
        let todo = cols[0].id();
        let doing = cols[1].id();
        let a = ws.create_kanban_tarea_in_column(p, "T1", todo).unwrap();
        let d1 = ws.create_kanban_tarea_in_column(p, "D1", doing).unwrap();
        let b = ws.create_kanban_tarea_in_column(p, "T2", todo).unwrap();
        let c = ws.create_kanban_tarea_in_column(p, "T3", todo).unwrap();

        let column_titles = |ws: &Workspace, col: KanbanColumnId| -> Vec<String> {
            ws.tareas_of_board(p, TaskBoard::Kanban)
                .into_iter()
                .filter(|t| t.column_id() == Some(col))
                .map(|t| t.title().to_owned())
                .collect()
        };

        ws.move_tarea_order(c, -1).unwrap();
        assert_eq!(column_titles(&ws, todo), vec!["T1", "T3", "T2"]);
        ws.move_tarea_order(a, 1).unwrap();
        assert_eq!(column_titles(&ws, todo), vec!["T3", "T1", "T2"]);
        // Boundaries.
        ws.move_tarea_order(c, -1).unwrap();
        ws.move_tarea_order(b, 1).unwrap();
        assert_eq!(column_titles(&ws, todo), vec!["T3", "T1", "T2"]);
        // Single card in Doing cannot move.
        assert_eq!(ws.tarea_order_bounds(d1), Some((false, false)));
        ws.move_tarea_order(d1, -1).unwrap();
        assert_eq!(column_titles(&ws, doing), vec!["D1"]);

        // Moving a card to another column places it at the end of that column.
        ws.move_kanban_tarea_to_column(d1, todo).unwrap();
        assert_eq!(column_titles(&ws, todo), vec!["T3", "T1", "T2", "D1"]);
        assert!(column_titles(&ws, doing).is_empty());
        // Moving to the same column keeps its place.
        ws.move_kanban_tarea_to_column(c, todo).unwrap();
        assert_eq!(column_titles(&ws, todo), vec!["T3", "T1", "T2", "D1"]);
    }

    #[test]
    fn archived_kanban_cards_cannot_be_moved() {
        let mut ws = Workspace::new();
        let e = ws.create_entorno("Personal").unwrap();
        let p = ws.create_proyecto(e, "Board").unwrap();
        ws.set_proyecto_board(p, TaskBoard::Kanban).unwrap();
        let cols = ws.kanban_columns_of(p);
        let todo = cols[0].id();
        let done = cols.iter().find(|col| col.is_done()).unwrap().id();
        let card = ws.create_kanban_tarea_in_column(p, "Card", done).unwrap();
        ws.set_tarea_archived(card, true).unwrap();

        assert_eq!(
            ws.move_kanban_tarea_on(card, KanbanColumn::Todo, "2026-12-29"),
            Err(MoveTareaError::Archived)
        );
        assert_eq!(
            ws.move_kanban_tarea_to_column_on(card, todo, "2026-12-29"),
            Err(MoveTareaError::Archived)
        );
        assert_eq!(
            ws.move_kanban_tarea_to_index_on(card, todo, 0, "2026-12-29"),
            Err(MoveTareaError::Archived)
        );
        assert!(ws.tarea(card).unwrap().is_archived());
        assert_eq!(ws.tareas().len(), 1);
    }

    #[test]
    fn dropping_a_kanban_card_can_insert_it_at_a_chosen_slot() {
        let mut ws = Workspace::new();
        let e = ws.create_entorno("Personal").unwrap();
        let p = ws.create_proyecto(e, "Board").unwrap();
        ws.set_proyecto_board(p, TaskBoard::Kanban).unwrap();
        let cols = ws.kanban_columns_of(p);
        let todo = cols[0].id();
        let doing = cols[1].id();
        let done = cols[2].id();
        let t1 = ws.create_kanban_tarea_in_column(p, "T1", todo).unwrap();
        let t2 = ws.create_kanban_tarea_in_column(p, "T2", todo).unwrap();
        let t3 = ws.create_kanban_tarea_in_column(p, "T3", todo).unwrap();
        let d1 = ws.create_kanban_tarea_in_column(p, "D1", doing).unwrap();

        let column_titles = |ws: &Workspace, col: KanbanColumnId| -> Vec<String> {
            ws.tareas_of_board(p, TaskBoard::Kanban)
                .into_iter()
                .filter(|t| t.column_id() == Some(col))
                .map(|t| t.title().to_owned())
                .collect()
        };

        ws.move_kanban_tarea_to_index_on(d1, todo, 1, "2026-12-28")
            .unwrap();
        assert_eq!(column_titles(&ws, todo), vec!["T1", "D1", "T2", "T3"]);
        assert!(column_titles(&ws, doing).is_empty());

        ws.move_kanban_tarea_to_index_on(t1, todo, 3, "2026-12-28")
            .unwrap();
        assert_eq!(column_titles(&ws, todo), vec!["D1", "T2", "T3", "T1"]);

        ws.move_kanban_tarea_to_index_on(t3, done, 0, "2026-12-28")
            .unwrap();
        assert_eq!(column_titles(&ws, todo), vec!["D1", "T2", "T1"]);
        assert_eq!(column_titles(&ws, done), vec!["T3"]);
        assert!(ws.is_tarea_completed(ws.tarea(t3).unwrap()));

        let _ = (t2,);
    }

    #[test]
    fn recurrence_next_due_date_handles_all_frequencies_and_edges() {
        use crate::tarea::Recurrence;

        assert_eq!(
            Recurrence::None.next_due_date(Some("2026-12-27"), "2026-12-27"),
            None
        );
        // Daily
        assert_eq!(
            Recurrence::Daily.next_due_date(Some("2026-12-31"), "2026-12-31"),
            Some("2027-01-01".to_owned())
        );
        // Fallback to today when current_due is None
        assert_eq!(
            Recurrence::Daily.next_due_date(None, "2026-12-27"),
            Some("2026-12-28".to_owned())
        );
        // Weekdays: Mon-Thu -> +1, Fri/Sat/Sun -> next Monday
        // 2026-12-21 is Mon, 2026-12-24 is Thu, 2026-12-25 is Fri, 2026-12-26 is Sat, 2026-12-27 is Sun, 2026-12-28 is Mon
        assert_eq!(
            Recurrence::Weekdays.next_due_date(Some("2026-12-21"), "2026-12-27"),
            Some("2026-12-28".to_owned())
        );
        assert_eq!(
            Recurrence::Weekdays.next_due_date(Some("2026-12-24"), "2026-12-24"),
            Some("2026-12-25".to_owned())
        );
        assert_eq!(
            Recurrence::Weekdays.next_due_date(Some("2026-12-25"), "2026-12-27"),
            Some("2026-12-28".to_owned())
        );
        assert_eq!(
            Recurrence::Weekdays.next_due_date(Some("2026-12-26"), "2026-12-27"),
            Some("2026-12-28".to_owned())
        );
        assert_eq!(
            Recurrence::Weekdays.next_due_date(Some("2026-12-27"), "2026-12-27"),
            Some("2026-12-28".to_owned())
        );
        // Weekly
        assert_eq!(
            Recurrence::Weekly.next_due_date(Some("2026-12-27"), "2026-12-27"),
            Some("2027-01-03".to_owned())
        );
        // Monthly: normal, Jan 31 -> Feb 28, leap year Jan 31 -> Feb 29, Dec -> Jan rollover
        assert_eq!(
            Recurrence::Monthly.next_due_date(Some("2026-03-15"), "2026-03-15"),
            Some("2026-04-15".to_owned())
        );
        assert_eq!(
            Recurrence::Monthly.next_due_date(Some("2026-01-31"), "2026-01-31"),
            Some("2026-02-28".to_owned())
        );
        assert_eq!(
            Recurrence::Monthly.next_due_date(Some("2028-01-31"), "2028-01-31"),
            Some("2028-02-29".to_owned())
        );
        assert_eq!(
            Recurrence::Monthly.next_due_date(Some("2026-12-15"), "2026-12-15"),
            Some("2027-01-15".to_owned())
        );
        // Overdue daily work catches up to the next date after today.
        assert_eq!(
            Recurrence::Daily.next_due_date(Some("2026-12-20"), "2026-12-28"),
            Some("2026-12-29".to_owned())
        );
    }

    #[test]
    fn completing_recurring_checklist_task_spawns_next_with_reset_subtasks_and_no_double_spawn() {
        use crate::tarea::{Priority, Recurrence, TareaDetails};

        let mut ws = Workspace::new();
        let e = ws.create_entorno("Personal").unwrap();
        let p = ws.create_proyecto(e, "Rutinas").unwrap();
        let t1 = ws.create_tarea(p, "Revisar correo").unwrap();
        ws.update_tarea(
            t1,
            TareaDetails {
                title: "Revisar correo".into(),
                priority: Priority::High,
                due_date: Some("2026-12-25".into()),
                notes: "Bandeja principal".into(),
                tags: vec!["ops".into()],
                recurrence: Recurrence::Weekdays,
            },
        )
        .unwrap();
        let s1 = ws.create_subtarea(t1, "Responder urgentes").unwrap();
        let _s2 = ws.create_subtarea(t1, "Archivar leídos").unwrap();
        ws.toggle_subtarea(t1, s1).unwrap();

        let spawned = ws
            .toggle_tarea_on(t1, "2026-12-25")
            .unwrap()
            .expect("completing recurring task should spawn next occurrence");

        // Original is completed and no longer recurring.
        let orig = ws.tarea(t1).unwrap();
        assert!(orig.done());
        assert_eq!(orig.recurrence(), Recurrence::None);

        // Spawned task inherits details, advances due date Fri -> Mon, and resets subtasks.
        let next = ws.tarea(spawned).unwrap();
        assert!(!next.done());
        assert_eq!(next.title(), "Revisar correo");
        assert_eq!(next.priority(), Priority::High);
        assert_eq!(next.due_date(), Some("2026-12-28"));
        assert_eq!(next.notes(), "Bandeja principal");
        assert_eq!(next.tags(), &["ops".to_owned()]);
        assert_eq!(next.recurrence(), Recurrence::Weekdays);
        assert_eq!(next.subtareas().len(), 2);
        assert!(next.subtareas().iter().all(|sub| !sub.done()));
        assert_ne!(next.subtareas()[0].id(), s1);

        // Re-toggling the completed original back and forth must NOT double-spawn.
        assert_eq!(ws.toggle_tarea_on(t1, "2026-12-25").unwrap(), None);
        assert_eq!(ws.toggle_tarea_on(t1, "2026-12-25").unwrap(), None);
        assert_eq!(ws.tareas().len(), 2);
    }

    #[test]
    fn completing_recurring_kanban_task_spawns_only_on_non_done_to_done_transition() {
        use crate::tarea::{Priority, Recurrence, TareaDetails};

        let mut ws = Workspace::new();
        let e = ws.create_entorno("Trabajo").unwrap();
        let p = ws.create_proyecto(e, "Sprint").unwrap();
        let cols: Vec<_> = ws.kanban_columns_of(p).iter().map(|c| c.id()).collect();
        let (todo, doing, done) = (cols[0], cols[1], cols[2]);
        let done2 = ws.add_kanban_column(p, "Publicado", true).unwrap();

        let card = ws
            .create_kanban_tarea_in_column(p, "Backup semanal", todo)
            .unwrap();
        ws.update_tarea(
            card,
            TareaDetails {
                title: "Backup semanal".into(),
                priority: Priority::Medium,
                due_date: Some("2026-12-27".into()),
                notes: String::new(),
                tags: Vec::new(),
                recurrence: Recurrence::Weekly,
            },
        )
        .unwrap();

        // Moving between non-done columns does NOT spawn.
        assert_eq!(
            ws.move_kanban_tarea_to_column_on(card, doing, "2026-12-27")
                .unwrap(),
            None
        );
        assert_eq!(ws.tareas().len(), 1);

        // Moving from non-done to done spawns next occurrence in first non-done column.
        let spawned = ws
            .move_kanban_tarea_to_column_on(card, done, "2026-12-27")
            .unwrap()
            .expect("moving recurring Kanban card to Done should spawn next occurrence");
        let next = ws.tarea(spawned).unwrap();
        assert_eq!(next.column_id(), Some(todo));
        assert_eq!(next.due_date(), Some("2027-01-03"));
        assert_eq!(next.recurrence(), Recurrence::Weekly);
        assert_eq!(ws.tarea(card).unwrap().recurrence(), Recurrence::None);

        // Moving between two done columns does NOT spawn.
        assert_eq!(
            ws.move_kanban_tarea_to_column_on(card, done2, "2026-12-27")
                .unwrap(),
            None
        );
        assert_eq!(ws.tareas().len(), 2);

        // Toggling completion via toggle_tarea_completion_on (Agenda/Calendar) also spawns.
        let spawned2 = ws
            .toggle_tarea_completion_on(spawned, "2027-01-03")
            .unwrap()
            .expect("toggling recurring Kanban card to done should spawn next occurrence");
        assert_eq!(ws.tarea(spawned2).unwrap().due_date(), Some("2027-01-10"));
        assert_eq!(ws.tarea(spawned2).unwrap().column_id(), Some(todo));
    }

    #[test]
    fn completing_an_overdue_daily_task_schedules_the_next_day_after_today() {
        use crate::tarea::{Priority, Recurrence, TareaDetails};

        let mut ws = Workspace::new();
        let e = ws.create_entorno("Personal").unwrap();
        let p = ws.create_proyecto(e, "Rutinas").unwrap();
        let t = ws.create_tarea(p, "Estirar").unwrap();
        ws.update_tarea(
            t,
            TareaDetails {
                title: "Estirar".into(),
                priority: Priority::None,
                due_date: Some("2026-12-20".into()),
                notes: String::new(),
                tags: Vec::new(),
                recurrence: Recurrence::Daily,
            },
        )
        .unwrap();

        let spawned = ws
            .toggle_tarea_on(t, "2026-12-28")
            .unwrap()
            .expect("overdue daily task should spawn");
        assert_eq!(ws.tarea(spawned).unwrap().due_date(), Some("2026-12-29"));
    }

    #[test]
    fn monthly_recurrence_keeps_the_original_day_after_february_clamp() {
        use crate::tarea::{Priority, Recurrence, TareaDetails};

        let mut ws = Workspace::new();
        let e = ws.create_entorno("Personal").unwrap();
        let p = ws.create_proyecto(e, "Pagos").unwrap();
        let t = ws.create_tarea(p, "Alquiler").unwrap();
        ws.update_tarea(
            t,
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

        let feb = ws
            .toggle_tarea_on(t, "2026-01-31")
            .unwrap()
            .expect("monthly task should spawn February occurrence");
        assert_eq!(ws.tarea(feb).unwrap().due_date(), Some("2026-02-28"));

        let mar = ws
            .toggle_tarea_on(feb, "2026-02-28")
            .unwrap()
            .expect("monthly task should spawn March occurrence");
        assert_eq!(ws.tarea(mar).unwrap().due_date(), Some("2026-03-31"));
    }

    #[test]
    fn editing_a_monthly_task_keeps_its_day_unless_the_due_date_changes() {
        use crate::tarea::{Priority, Recurrence, TareaDetails};

        let details = |title: &str, due: &str, recurrence| TareaDetails {
            title: title.into(),
            priority: Priority::None,
            due_date: Some(due.into()),
            notes: String::new(),
            tags: Vec::new(),
            recurrence,
        };
        let mut ws = Workspace::new();
        let e = ws.create_entorno("Personal").unwrap();
        let p = ws.create_proyecto(e, "Pagos").unwrap();
        let t = ws.create_tarea(p, "Alquiler").unwrap();
        ws.update_tarea(t, details("Alquiler", "2026-01-31", Recurrence::Monthly))
            .unwrap();
        let feb = ws.toggle_tarea_on(t, "2026-01-31").unwrap().unwrap();

        ws.update_tarea(feb, details("Renta", "2026-02-28", Recurrence::Monthly))
            .unwrap();
        assert_eq!(ws.tarea(feb).unwrap().recurrence_day(), Some(31));

        ws.update_tarea(feb, details("Renta", "2026-02-20", Recurrence::Monthly))
            .unwrap();
        assert_eq!(ws.tarea(feb).unwrap().recurrence_day(), Some(20));

        ws.update_tarea(feb, details("Renta", "2026-02-20", Recurrence::Weekly))
            .unwrap();
        assert_eq!(ws.tarea(feb).unwrap().recurrence_day(), None);
    }

    #[test]
    fn marking_a_kanban_column_done_spawns_recurring_cards() {
        use crate::tarea::{Priority, Recurrence, TareaDetails};

        let mut ws = Workspace::new();
        let e = ws.create_entorno("Trabajo").unwrap();
        let p = ws.create_proyecto(e, "Sprint").unwrap();
        let cols: Vec<_> = ws.kanban_columns_of(p).iter().map(|c| c.id()).collect();
        let (todo, doing) = (cols[0], cols[1]);
        let card = ws
            .create_kanban_tarea_in_column(p, "Backup semanal", todo)
            .unwrap();
        ws.update_tarea(
            card,
            TareaDetails {
                title: "Backup semanal".into(),
                priority: Priority::Medium,
                due_date: Some("2026-12-27".into()),
                notes: String::new(),
                tags: Vec::new(),
                recurrence: Recurrence::Weekly,
            },
        )
        .unwrap();
        ws.move_kanban_tarea_to_column_on(card, doing, "2026-12-27")
            .unwrap();

        ws.set_kanban_column_done_on(doing, true, "2026-12-27")
            .unwrap();

        assert!(ws.tarea(card).unwrap().recurrence() == Recurrence::None);
        let spawned = ws
            .tareas()
            .iter()
            .find(|tarea| tarea.id() != card)
            .expect("marking the column done should spawn the next occurrence");
        assert_eq!(spawned.due_date(), Some("2027-01-03"));
        assert_eq!(spawned.column_id(), Some(todo));
        assert_eq!(spawned.recurrence(), Recurrence::Weekly);
    }

    #[test]
    fn every_way_of_completing_a_task_keeps_the_date() {
        let day = "2026-12-29";
        let mut ws = Workspace::new();
        let e = ws.create_entorno("Personal").unwrap();
        let p = ws.create_proyecto(e, "Board").unwrap();
        let cols: Vec<_> = ws.kanban_columns_of(p).iter().map(|c| c.id()).collect();
        let (todo, doing, done) = (cols[0], cols[1], cols[2]);
        let completed_on =
            |ws: &Workspace, id| ws.tarea(id).unwrap().completed_on().map(str::to_owned);

        let item = ws.create_tarea(p, "Item").unwrap();
        ws.toggle_tarea_on(item, day).unwrap();
        assert_eq!(completed_on(&ws, item).as_deref(), Some(day));
        ws.toggle_tarea_on(item, "2026-12-30").unwrap();
        assert_eq!(completed_on(&ws, item), None);

        let card = ws.create_kanban_tarea_in_column(p, "Card", todo).unwrap();
        ws.move_kanban_tarea_to_index_on(card, done, 0, day).unwrap();
        assert_eq!(completed_on(&ws, card).as_deref(), Some(day));
        ws.toggle_tarea_completion_on(card, day).unwrap();
        assert_eq!(completed_on(&ws, card), None);
        ws.move_kanban_tarea_on(card, KanbanColumn::Done, day).unwrap();
        assert_eq!(completed_on(&ws, card).as_deref(), Some(day));

        // The column changes under the card.
        ws.move_kanban_tarea_to_column_on(card, doing, day).unwrap();
        ws.set_kanban_column_done_on(doing, true, day).unwrap();
        assert_eq!(completed_on(&ws, card).as_deref(), Some(day));
        ws.delete_kanban_column(doing).unwrap();
        assert_eq!(ws.tarea(card).unwrap().column_id(), Some(todo));
        assert_eq!(completed_on(&ws, card), None);
    }

    #[test]
    fn archived_tasks_leave_the_lists_and_can_come_back() {
        let day = "2026-12-29";
        let mut ws = Workspace::new();
        let e = ws.create_entorno("Personal").unwrap();
        let p = ws.create_proyecto(e, "Casa").unwrap();
        let open = ws.create_tarea(p, "Open").unwrap();
        let first = ws.create_tarea(p, "First").unwrap();
        let second = ws.create_tarea(p, "Second").unwrap();
        set_due(&mut ws, first, day);
        ws.toggle_tarea_on(first, "2026-12-28").unwrap();
        ws.toggle_tarea_on(second, day).unwrap();

        assert_eq!(
            ws.set_tarea_archived(open, true),
            Err(ArchiveTareaError::NotCompleted)
        );
        assert_eq!(ws.archive_completed(p, TaskBoard::Checklist), 2);
        assert_eq!(titles(ws.tareas_of_board(p, TaskBoard::Checklist)), ["Open"]);
        assert_eq!(titles(ws.archived_tareas_of(p)), ["Second", "First"]);
        assert_eq!(ws.agenda_items(day).len(), 1);
        assert!(ws.calendar_tasks_for_date(day, true, |_| true).is_empty());
        // Archived neighbours do not count when ordering.
        assert_eq!(ws.tarea_order_bounds(open), Some((false, false)));

        ws.set_tarea_archived(first, false).unwrap();
        assert_eq!(
            titles(ws.tareas_of_board(p, TaskBoard::Checklist)),
            ["Open", "First"]
        );
        assert_eq!(ws.tarea(first).unwrap().completed_on(), Some("2026-12-28"));
    }

    #[test]
    fn an_archived_card_stays_completed_when_its_column_goes_away() {
        let mut ws = Workspace::new();
        let e = ws.create_entorno("Personal").unwrap();
        let p = ws.create_proyecto(e, "Board").unwrap();
        ws.set_proyecto_board(p, TaskBoard::Kanban).unwrap();
        let done = ws.kanban_columns_of(p)[2].id();
        let card = ws.create_kanban_tarea_in_column(p, "Card", done).unwrap();
        ws.set_tarea_archived(card, true).unwrap();
        ws.delete_kanban_column(done).unwrap();
        assert!(ws.tareas_of_board(p, TaskBoard::Kanban).is_empty());
        assert!(ws.is_tarea_completed(ws.tarea(card).unwrap()));
        ws.set_tarea_archived(card, false).unwrap();
        assert!(!ws.is_tarea_completed(ws.tarea(card).unwrap()));
        assert_eq!(ws.tareas_of_board(p, TaskBoard::Kanban).len(), 1);
    }

    #[test]
    fn moving_a_task_keeps_its_data_and_its_state() {
        use crate::tarea::{Priority, Recurrence, TareaDetails};
        let day = "2026-12-29";
        let mut ws = Workspace::new();
        let e = ws.create_entorno("Personal").unwrap();
        let list = ws.create_proyecto(e, "List").unwrap();
        let board = ws.create_proyecto(e, "Board").unwrap();
        ws.set_proyecto_board(board, TaskBoard::Kanban).unwrap();
        let cols: Vec<_> = ws.kanban_columns_of(board).iter().map(|c| c.id()).collect();

        let open = ws.create_tarea(list, "Open").unwrap();
        ws.update_tarea(
            open,
            TareaDetails {
                title: "Open".into(),
                priority: Priority::High,
                due_date: Some(day.into()),
                notes: "Notes".into(),
                tags: vec!["tag".into()],
                recurrence: Recurrence::Weekly,
            },
        )
        .unwrap();
        let step = ws.create_subtarea(open, "Step").unwrap();
        ws.toggle_subtarea(open, step).unwrap();
        let done = ws.create_tarea(list, "Done").unwrap();
        ws.toggle_tarea_on(done, "2026-12-01").unwrap();

        ws.move_tarea_to_proyecto_on(open, board, day).unwrap();
        ws.move_tarea_to_proyecto_on(done, board, day).unwrap();
        assert!(ws.tareas_of(list).is_empty());
        let moved = ws.tarea(open).unwrap();
        assert_eq!(moved.column_id(), Some(cols[0]));
        assert_eq!(moved.priority(), Priority::High);
        assert_eq!(moved.due_date(), Some(day));
        assert_eq!(moved.notes(), "Notes");
        assert_eq!(moved.tags(), ["tag"]);
        assert_eq!(moved.recurrence(), Recurrence::Weekly);
        assert_eq!(moved.subtask_progress(), Some((1, 1)));
        let moved = ws.tarea(done).unwrap();
        assert_eq!(moved.column_id(), Some(cols[2]));
        assert_eq!(moved.completed_on(), Some("2026-12-01"));

        ws.move_tarea_to_proyecto_on(done, list, day).unwrap();
        let back = ws.tarea(done).unwrap();
        assert!(back.done());
        assert_eq!(back.column_id(), None);
        assert_eq!(back.completed_on(), Some("2026-12-01"));
        assert_eq!(
            ws.move_tarea_to_proyecto_on(done, ProyectoId::new(99), day),
            Err(MoveTareaError::NotFound)
        );
    }

    #[test]
    fn a_duplicate_starts_open_right_below_the_original() {
        let mut ws = Workspace::new();
        let e = ws.create_entorno("Personal").unwrap();
        let p = ws.create_proyecto(e, "Casa").unwrap();
        let first = ws.create_tarea(p, "First").unwrap();
        ws.create_tarea(p, "Second").unwrap();
        let step = ws.create_subtarea(first, "Step").unwrap();
        ws.toggle_subtarea(first, step).unwrap();
        ws.toggle_tarea(first).unwrap();

        let copy = ws.duplicate_tarea(first).unwrap();
        assert_eq!(
            titles(ws.tareas_of_board(p, TaskBoard::Checklist)),
            ["First", "First", "Second"]
        );
        let copy = ws.tarea(copy).unwrap();
        assert!(!copy.done());
        assert_eq!(copy.completed_on(), None);
        assert_eq!(copy.subtask_progress(), Some((0, 1)));
        assert_ne!(copy.subtareas()[0].id(), step);

        // A finished card is copied to the first open column.
        let cols: Vec<_> = ws.kanban_columns_of(p).iter().map(|c| c.id()).collect();
        let card = ws.create_kanban_tarea_in_column(p, "Card", cols[2]).unwrap();
        let copy = ws.duplicate_tarea(card).unwrap();
        assert_eq!(ws.tarea(copy).unwrap().column_id(), Some(cols[0]));
    }

    #[test]
    fn custom_intervals_repeat_from_the_due_date() {
        use crate::tarea::{Recurrence, RecurrenceUnit};
        let every = Recurrence::every;
        assert_eq!(every(1, RecurrenceUnit::Weeks), Recurrence::Weekly);
        for recurrence in [
            every(3, RecurrenceUnit::Days),
            every(2, RecurrenceUnit::Weeks),
            every(6, RecurrenceUnit::Months),
            Recurrence::Weekdays,
        ] {
            assert_eq!(Recurrence::parse(&recurrence.key()), recurrence);
        }
        for broken in ["every:0:weeks", "every:2:years", "every:x:days", "every:2"] {
            assert_eq!(Recurrence::parse(broken), Recurrence::None);
        }
        assert_eq!(
            every(2, RecurrenceUnit::Weeks)
                .next_due_date(Some("2026-12-01"), "2026-12-29")
                .as_deref(),
            Some("2027-01-12")
        );
        assert_eq!(
            every(3, RecurrenceUnit::Months)
                .next_due_date_on_day(Some("2027-02-28"), "2027-02-28", Some(31))
                .as_deref(),
            Some("2027-05-31")
        );
        assert_eq!(
            Recurrence::Monthly.occurrences("2027-01-31", "2027-02-01", "2027-04-30"),
            ["2027-02-28", "2027-03-31", "2027-04-30"]
        );
        assert_eq!(
            Recurrence::Weekdays.occurrences("2026-12-31", "2026-12-01", "2027-01-05"),
            ["2026-12-31", "2027-01-01", "2027-01-04", "2027-01-05"]
        );
    }

    #[test]
    fn one_occurrence_or_the_whole_series_can_change() {
        use crate::cita::CitaSchedule;
        use crate::tarea::Recurrence;
        let mut ws = Workspace::new();
        let entorno_id = ws.create_entorno("Trabajo").unwrap();
        let details = |date: &str, title: &str| CitaDetails {
            entorno_id,
            proyecto_id: None,
            title: title.into(),
            date: date.into(),
            start_time: "09:00".into(),
            end_time: "09:30".into(),
            location: String::new(),
            notes: String::new(),
            color: AccentColor::Default,
            schedule: CitaSchedule {
                recurrence: Recurrence::Weekly,
                until: None,
                reminder: Some(10),
            },
        };
        let id = ws.add_cita(details("2026-12-07", "Standup")).unwrap();
        let month = CalendarMonth::new(2026, 12).unwrap();
        let dates = |ws: &Workspace, title: &str| -> Vec<String> {
            ws.calendar_citas_for_month(month, |cita| cita.title() == title)
                .into_keys()
                .collect()
        };
        assert_eq!(
            dates(&ws, "Standup"),
            ["2026-12-07", "2026-12-14", "2026-12-21", "2026-12-28"]
        );

        let single = ws
            .detach_cita_occurrence(id, "2026-12-14", details("2026-12-15", "Moved"))
            .unwrap();
        ws.exclude_cita_occurrence(id, "2026-12-28").unwrap();
        assert!(!ws.cita(single).unwrap().is_recurring());
        assert_eq!(ws.cita(single).unwrap().reminder(), Some(10));
        assert_eq!(dates(&ws, "Moved"), ["2026-12-15"]);
        assert_eq!(dates(&ws, "Standup"), ["2026-12-07", "2026-12-21"]);

        // Moving one date of the series moves them all, skipped ones included.
        ws.update_cita_series(id, "2026-12-21", details("2026-12-22", "Standup"))
            .unwrap();
        assert_eq!(dates(&ws, "Standup"), ["2026-12-08", "2026-12-22"]);

        // The agenda lists the coming week, or the next date after it.
        let agenda = |ws: &Workspace, today: &str| -> Vec<String> {
            ws.agenda_citas(today)
                .into_iter()
                .filter(|item| item.cita.id() == id)
                .map(|item| item.date)
                .collect()
        };
        assert_eq!(agenda(&ws, "2026-12-15"), ["2026-12-22"]);
        assert_eq!(agenda(&ws, "2026-12-23"), ["2027-01-05"]);

        let mut wrong = details("2026-12-22", "Standup");
        wrong.schedule.until = Some("2026-01-01".into());
        assert_eq!(
            ws.update_cita_series(id, "2026-12-22", wrong),
            Err(CitaError::InvalidUntil)
        );

        // A series without dates left is gone.
        let mut short = details("2026-12-07", "Short");
        short.schedule.until = Some("2026-12-14".into());
        let short = ws.add_cita(short).unwrap();
        ws.exclude_cita_occurrence(short, "2026-12-07").unwrap();
        assert!(ws.cita(short).is_some());
        ws.exclude_cita_occurrence(short, "2026-12-14").unwrap();
        assert!(ws.cita(short).is_none());

        // A one-time appointment that loses its only date is deleted, not left hidden.
        let mut once_details = details("2026-12-20", "Once");
        once_details.schedule.recurrence = Recurrence::None;
        let once = ws.add_cita(once_details).unwrap();
        assert_eq!(
            ws.exclude_cita_occurrence(once, "not-a-date"),
            Err(CitaError::InvalidDate)
        );
        assert!(ws.cita(once).is_some());
        ws.exclude_cita_occurrence(once, "2026-12-20").unwrap();
        assert!(ws.cita(once).is_none());

        // Moving the series keeps the same length.
        let mut bounded = details("2026-12-07", "Bounded");
        bounded.schedule.until = Some("2026-12-21".into());
        let bounded = ws.add_cita(bounded).unwrap();
        let mut moved = details("2026-12-08", "Bounded");
        moved.schedule.until = Some("2026-12-21".into());
        ws.update_cita_series(bounded, "2026-12-07", moved).unwrap();
        assert_eq!(ws.cita(bounded).unwrap().until(), Some("2026-12-22"));
        assert_eq!(
            dates(&ws, "Bounded"),
            ["2026-12-08", "2026-12-15", "2026-12-22"]
        );
    }

    #[test]
    fn a_column_limit_only_warns() {
        let mut ws = Workspace::new();
        let e = ws.create_entorno("Personal").unwrap();
        let p = ws.create_proyecto(e, "Board").unwrap();
        let todo = ws.kanban_columns_of(p)[0].id();
        ws.set_kanban_column_limit(todo, Some(1)).unwrap();
        for title in ["One", "Two"] {
            ws.create_kanban_tarea_in_column(p, title, todo).unwrap();
        }
        let column = ws.kanban_column(todo).unwrap();
        assert!(!column.is_over_limit(1));
        assert!(column.is_over_limit(2));
        ws.set_kanban_column_limit(todo, Some(0)).unwrap();
        assert_eq!(ws.kanban_column(todo).unwrap().limit(), None);
    }
}
