//! Command palette: global search, commands and the choice of a project.

use iced::Task;
use iced::widget::operation::{self, RelativeOffset};
use taskflow_core::{CitaId, SearchHit, SearchTarget, TareaId, match_rank};
use taskflow_ui::palette::{Palette, PaletteMode};

use crate::app::{PALETTE_INPUT_ID, PALETTE_LIST_ID, TaskflowApp};
use crate::message::Message;
use crate::theme::strings;
use crate::view::agenda::quick_add_projects;

/// Search results shown at once; more text narrows them down.
const MAX_RESULTS: usize = 40;

/// One line of the palette and what it does.
#[derive(Debug, Clone)]
pub struct PaletteRow {
    pub title: String,
    /// Shortcut of a command, or where a result comes from.
    pub detail: String,
    /// Finished or archived work.
    pub faded: bool,
    pub message: Message,
}

impl PaletteRow {
    fn command(title: impl Into<String>, shortcut: &str, message: Message) -> Self {
        Self {
            title: title.into(),
            detail: shortcut.to_owned(),
            faded: false,
            message,
        }
    }
}

impl TaskflowApp {
    pub(crate) fn handle_palette_message(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::OpenPalette => {
                let was_open = self.palette.is_some();
                self.close_overlays();
                if !was_open {
                    return self.open_palette(PaletteMode::Search);
                }
            }
            Message::OpenMoveTarea(id) => {
                self.close_overlays();
                if self.workspace.tarea(id).is_some() {
                    return self.open_palette(PaletteMode::MoveTarea(id));
                }
            }
            Message::PaletteQueryChanged(query) => {
                if let Some(palette) = self.palette.as_mut() {
                    palette.set_query(query);
                    return operation::snap_to(PALETTE_LIST_ID, RelativeOffset::START);
                }
            }
            Message::PaletteRun(row) => return self.run_palette_row(row),
            Message::OpenSearchResult(target) => return self.open_search_result(target),
            Message::MoveTareaToProyecto(id, proyecto) => {
                let _ = self
                    .workspace
                    .move_tarea_to_proyecto_on(id, proyecto, &self.today);
            }
            _ => {}
        }
        Task::none()
    }

    fn open_palette(&mut self, mode: PaletteMode) -> Task<Message> {
        self.palette = Some(Palette::new(mode));
        operation::focus(PALETTE_INPUT_ID)
    }

    /// Moves the selected row and keeps it on screen.
    pub(crate) fn step_palette(&mut self, down: bool) -> Task<Message> {
        let rows = self.palette_rows().len();
        let Some(palette) = self.palette.as_mut() else {
            return Task::none();
        };
        palette.step(down, rows);
        match palette.selected(rows) {
            Some(row) => super::navigation::reveal_row(PALETTE_LIST_ID, row, rows),
            None => Task::none(),
        }
    }

    fn run_palette_row(&mut self, row: Option<usize>) -> Task<Message> {
        let mut rows = self.palette_rows();
        let selected = row.or_else(|| self.palette.as_ref()?.selected(rows.len()));
        let Some(index) = selected.filter(|index| *index < rows.len()) else {
            return Task::none();
        };
        self.palette = None;
        match rows.swap_remove(index).message {
            // As messages of their own, so they are not recorded as an edit.
            message @ (Message::Undo | Message::Redo) => Task::done(message),
            // The result shows in Settings.
            Message::CreateJsonBackup => {
                let settings = self.handle_message(Message::OpenSettings);
                self.settings_category = taskflow_ui::settings::Category::Data;
                Task::batch([settings, self.handle_message(Message::CreateJsonBackup)])
            }
            message => self.handle_message(message),
        }
    }

    pub(crate) fn palette_rows(&self) -> Vec<PaletteRow> {
        let Some(palette) = self.palette.as_ref() else {
            return Vec::new();
        };
        let query = palette.query();
        match palette.mode() {
            PaletteMode::Search if query.trim().is_empty() => self.palette_commands(),
            PaletteMode::Search => {
                // Only commands with a word that starts like the query: the
                // rest of the list belongs to what was found.
                let mut rows = best_matches(query, self.palette_commands(), 1);
                rows.extend(
                    self.workspace
                        .search(query, MAX_RESULTS)
                        .into_iter()
                        .map(|hit| self.search_row(hit)),
                );
                rows
            }
            PaletteMode::MoveTarea(id) => best_matches(query, self.move_targets(id), u8::MAX),
        }
    }

    fn move_targets(&self, id: TareaId) -> Vec<PaletteRow> {
        let current = self.workspace.tarea(id).map(|tarea| tarea.proyecto_id());
        quick_add_projects(&self.workspace)
            .into_iter()
            .filter(|(proyecto, _)| Some(*proyecto) != current)
            .map(|(proyecto, name)| {
                PaletteRow::command(name, "", Message::MoveTareaToProyecto(id, proyecto))
            })
            .collect()
    }

    fn search_row(&self, hit: SearchHit<'_>) -> PaletteRow {
        let s = strings();
        let mut detail = vec![s.search_kind(hit.target).to_owned()];
        if !hit.context.is_empty() {
            detail.push(hit.context.to_owned());
        }
        // A repeating appointment shows the date it opens on.
        let date = match hit.target {
            SearchTarget::Cita(id) => self.cita_date_to_open(id),
            _ => hit.date.map(str::to_owned),
        };
        if let Some(date) = date {
            detail.push(s.short_date(&date, &self.today));
        }
        if hit.archived {
            detail.push(s.archived_mark().to_owned());
        }
        PaletteRow {
            title: hit.title.to_owned(),
            detail: detail.join(" · "),
            faded: hit.completed || hit.archived,
            message: Message::OpenSearchResult(hit.target),
        }
    }

    /// Commands that do something right now.
    fn palette_commands(&self) -> Vec<PaletteRow> {
        let s = strings();
        let mut rows = Vec::new();
        let mut add = |available: bool, title: String, shortcut: &str, message: Message| {
            if available {
                rows.push(PaletteRow::command(title, shortcut, message));
            }
        };
        let in_calendar = self.calendar.is_open() && !self.settings_open;
        let in_agenda = self.agenda.is_open() && !self.settings_open && !in_calendar;
        let proyecto = self.visible_proyecto();
        let completed = proyecto.map_or(0, |id| {
            self.workspace
                .tareas_of_board(id, self.selected_board())
                .into_iter()
                .filter(|tarea| self.workspace.is_tarea_completed(tarea))
                .count()
        });
        let archived = proyecto.map_or(0, |id| self.workspace.archived_tareas_of(id).len());

        add(
            !self.active_proyectos().is_empty(),
            s.new_task().to_owned(),
            "Ctrl+N",
            Message::OpenCapture,
        );
        add(
            !self.workspace.entornos().is_empty(),
            s.new_appointment().trim_start_matches("+ ").to_owned(),
            "",
            Message::OpenNewCita(self.default_date().unwrap_or_else(|| self.today.clone())),
        );
        add(
            self.selected_entorno.is_some(),
            s.new_proyecto().to_owned(),
            "",
            Message::StartCreateProyecto,
        );
        add(
            !in_agenda,
            s.agenda_nav().to_owned(),
            "Ctrl+Shift+T",
            Message::OpenAgenda,
        );
        add(
            !in_calendar,
            s.calendar_nav().to_owned(),
            "Ctrl+Shift+C",
            Message::OpenCalendar,
        );
        add(
            !self.settings_open,
            s.settings_nav().to_owned(),
            "Ctrl+,",
            Message::OpenSettings,
        );
        add(
            true,
            s.shortcut_sidebar().to_owned(),
            "Ctrl+B",
            Message::ToggleSidebar,
        );
        add(
            completed > 0,
            s.archive_completed(completed),
            "",
            Message::ArchiveCompleted,
        );
        add(
            archived > 0 && self.showing_archived.is_none(),
            s.archived_tareas(archived),
            "",
            Message::ToggleArchivedTareas,
        );
        add(
            self.history.can_undo(),
            s.undo().to_owned(),
            "Ctrl+Z",
            Message::Undo,
        );
        add(
            self.history.can_redo(),
            s.redo().to_owned(),
            "Ctrl+Y",
            Message::Redo,
        );
        add(
            true,
            s.settings_create_backup().to_owned(),
            "",
            Message::CreateJsonBackup,
        );
        add(true, s.quit_app().to_owned(), "", Message::QuitApp);
        rows
    }

    /// Next date of an appointment, or its first one when it is over.
    fn cita_date_to_open(&self, id: CitaId) -> Option<String> {
        let cita = self.workspace.cita(id)?;
        cita.next_occurrence(&self.today)
            .or_else(|| Some(cita.date().to_owned()))
    }

    fn open_search_result(&mut self, target: SearchTarget) -> Task<Message> {
        match target {
            SearchTarget::Entorno(id) => self.handle_message(Message::SelectEntorno(id)),
            SearchTarget::Proyecto(id) => {
                let Some(proyecto) = self.workspace.proyecto(id) else {
                    return Task::none();
                };
                let entorno = proyecto.entorno_id();
                if proyecto.is_archived() {
                    self.archived_projects_expanded = true;
                }
                let space = self.handle_message(Message::SelectEntorno(entorno));
                Task::batch([space, self.handle_message(Message::SelectProyecto(id))])
            }
            SearchTarget::Tarea(id) => {
                let Some(tarea) = self.workspace.tarea(id) else {
                    return Task::none();
                };
                let (proyecto, board) = (tarea.proyecto_id(), tarea.board());
                let archived = tarea.is_archived();
                self.open_proyecto_board(proyecto, board);
                self.showing_archived = archived.then_some(proyecto);
                self.nav_tarea = Some(id);
                Task::batch([
                    self.reveal_nav_tarea(),
                    self.handle_message(Message::OpenTaskEditor(id)),
                ])
            }
            SearchTarget::Cita(id) => {
                let Some(date) = self.cita_date_to_open(id) else {
                    return Task::none();
                };
                self.settings_open = false;
                self.agenda.close();
                self.task_filter.clear();
                self.calendar.open(&date);
                self.handle_message(Message::OpenEditCita(id, date))
            }
        }
    }
}

/// Rows whose title matches, best first. Up to `worst` is good enough.
fn best_matches(query: &str, rows: Vec<PaletteRow>, worst: u8) -> Vec<PaletteRow> {
    let mut ranked: Vec<(u8, PaletteRow)> = rows
        .into_iter()
        .filter_map(|row| match_rank(query, &row.title, &[]).map(|rank| (rank, row)))
        .filter(|(rank, _)| *rank <= worst)
        .collect();
    if !query.trim().is_empty() {
        ranked.sort_by_key(|(rank, _)| *rank);
    }
    ranked.into_iter().map(|(_, row)| row).collect()
}
