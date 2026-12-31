use std::borrow::Cow;
use std::sync::OnceLock;

use taskflow_core::{
    AgendaBucket, AgendaScope, CitaError, CreateEntornoError, CreateProyectoError,
    CreateTareaError, DueFilter, DueStatus, KanbanColumn, KanbanColumnError, Priority, Recurrence,
    RecurrenceUnit, SearchTarget, SubtareaError, UpdateTareaError,
};
use taskflow_store::{LoadError, SaveError};
use taskflow_ui::changelog::{self, Release};
use taskflow_ui::sidebar::SidebarPosition;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Language {
    En,
    Es,
}

impl Language {
    pub fn resolve(code: &str) -> Self {
        let normalized = code.trim().to_ascii_lowercase().replace('_', "-");
        if normalized == "system" {
            return Self::from_system();
        }
        if normalized == "es" || normalized.starts_with("es-") {
            Self::Es
        } else {
            Self::En
        }
    }

    pub fn from_system() -> Self {
        sys_locale::get_locale()
            .as_deref()
            .map(Self::resolve)
            .unwrap_or(Self::En)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Strings {
    language: Language,
}

impl Strings {
    pub fn new(language: Language) -> Self {
        Self { language }
    }

    fn pick(self, en: &'static str, es: &'static str) -> &'static str {
        match self.language {
            Language::En => en,
            Language::Es => es,
        }
    }

    pub fn app_name(self) -> &'static str {
        "Obriva"
    }

    pub fn no_entorno(self) -> &'static str {
        self.pick("No space", "Sin entorno")
    }

    pub fn entornos(self) -> &'static str {
        self.pick("Spaces", "Entornos")
    }

    pub fn proyectos(self) -> &'static str {
        self.pick("Projects", "Proyectos")
    }

    pub fn checklist(self) -> &'static str {
        "Checklist"
    }

    pub fn kanban(self) -> &'static str {
        "Kanban"
    }

    pub fn empty_entornos(self) -> &'static str {
        self.pick("There are no spaces yet.", "Aún no hay entornos.")
    }

    pub fn new_entorno(self) -> &'static str {
        self.pick("New space", "Nuevo entorno")
    }

    pub fn entorno_name(self) -> &'static str {
        self.pick("Space name", "Nombre del entorno")
    }

    pub fn create_entorno(self) -> &'static str {
        self.pick("Create space", "Crear entorno")
    }

    pub fn proyecto_name(self) -> &'static str {
        self.pick("Project name", "Nombre del proyecto")
    }

    pub fn create_proyecto(self) -> &'static str {
        self.pick("Create project", "Crear proyecto")
    }

    pub fn tarea_title(self) -> &'static str {
        self.pick("Task title", "Título de la tarea")
    }

    pub fn create_tarea(self) -> &'static str {
        self.pick("Create task", "Crear tarea")
    }

    pub fn edit(self) -> &'static str {
        self.pick("Edit", "Editar")
    }

    pub fn archive_proyecto(self) -> &'static str {
        self.pick("Archive", "Archivar")
    }

    pub fn unarchive_proyecto(self) -> &'static str {
        self.pick("Unarchive", "Restaurar")
    }

    pub fn archived_proyecto(self) -> &'static str {
        self.pick("Archived project", "Proyecto archivado")
    }

    pub fn archived_section(self, count: usize) -> String {
        match self.language {
            Language::En => format!("Archived ({count})"),
            Language::Es => format!("Archivados ({count})"),
        }
    }

    pub fn move_task_up(self) -> &'static str {
        self.pick("Move up", "Subir")
    }

    pub fn move_task_down(self) -> &'static str {
        self.pick("Move down", "Bajar")
    }

    pub fn delete(self) -> &'static str {
        self.pick("Delete", "Eliminar")
    }

    pub fn cancel(self) -> &'static str {
        self.pick("Cancel", "Cancelar")
    }

    pub fn collapse(self) -> &'static str {
        self.pick("Collapse", "Contraer")
    }

    pub fn expand(self) -> &'static str {
        self.pick("Expand", "Extender")
    }

    pub fn side(self) -> &'static str {
        self.pick("Side", "Lado")
    }

    pub fn delete_entorno(self) -> &'static str {
        self.pick("Delete space", "Eliminar entorno")
    }

    pub fn delete_proyecto(self) -> &'static str {
        self.pick("Delete project", "Eliminar proyecto")
    }

    pub fn delete_proyecto_detail(self, name: &str, tarea_count: usize) -> String {
        match (self.language, tarea_count) {
            (Language::En, 0) => format!("The project {name} will be deleted."),
            (Language::En, 1) => format!("The project {name} and its task will be deleted."),
            (Language::En, count) => {
                format!("The project {name} and its {count} tasks will be deleted.")
            }
            (Language::Es, 0) => format!("Se eliminará el proyecto {name}."),
            (Language::Es, 1) => format!("Se eliminará el proyecto {name} y su tarea."),
            (Language::Es, count) => {
                format!("Se eliminará el proyecto {name} y sus {count} tareas.")
            }
        }
    }

    pub fn discard_changes(self) -> &'static str {
        self.pick("Discard changes?", "¿Descartar los cambios?")
    }

    pub fn discard_changes_detail(self) -> &'static str {
        self.pick(
            "Your changes have not been saved.",
            "Los cambios no se han guardado.",
        )
    }

    pub fn discard(self) -> &'static str {
        self.pick("Discard", "Descartar")
    }

    pub fn keep_editing(self) -> &'static str {
        self.pick("Keep editing", "Seguir editando")
    }

    pub fn delete_appointment(self) -> &'static str {
        self.pick("Delete appointment", "Eliminar cita")
    }

    pub fn delete_appointment_detail(self, name: &str) -> String {
        match self.language {
            Language::En => format!("The appointment {name} will be deleted."),
            Language::Es => format!("Se eliminará la cita {name}."),
        }
    }

    pub fn empty_proyecto_tareas(self) -> &'static str {
        self.pick(
            "This project has no tasks yet.",
            "Este proyecto todavía no tiene tareas.",
        )
    }

    pub fn empty_kanban_column(self) -> &'static str {
        self.pick("No tasks", "Sin tareas")
    }

    pub fn empty_entorno_proyectos(self) -> &'static str {
        self.pick(
            "This space has no projects yet.",
            "Este entorno todavía no tiene proyectos.",
        )
    }

    pub fn select_proyecto(self) -> &'static str {
        self.pick(
            "Select a project in this space.",
            "Selecciona un proyecto de este entorno.",
        )
    }

    pub fn start_hint(self) -> &'static str {
        self.pick(
            "Create a space such as Personal, Work, or Couple to get started.",
            "Crea un entorno como Personal, Trabajo o Pareja para empezar.",
        )
    }

    pub fn select_or_create_entorno(self) -> &'static str {
        self.pick(
            "Select or create a space to see its projects.",
            "Selecciona o crea un entorno para ver sus proyectos.",
        )
    }

    pub fn proyectos_will_appear(self) -> &'static str {
        self.pick(
            "Projects in this space will appear here.",
            "Los proyectos de este entorno aparecerán aquí.",
        )
    }

    pub fn select_entorno_for_proyecto(self) -> &'static str {
        self.pick(
            "Select a space to create a project.",
            "Selecciona un entorno para crear un proyecto.",
        )
    }

    pub fn select_proyecto_for_tarea(self) -> &'static str {
        self.pick(
            "Select a project to create a task.",
            "Selecciona un proyecto para crear una tarea.",
        )
    }

    pub fn already_running(self) -> &'static str {
        self.pick(
            "Obriva is already open. Close it before starting it again.",
            "Obriva ya está abierto. Ciérralo antes de iniciarlo de nuevo.",
        )
    }

    pub fn persist_load_error(self, error: LoadError) -> &'static str {
        match error {
            LoadError::Corrupt => self.pick(
                "Saved data could not be loaded. Started empty.",
                "No se pudieron cargar los datos guardados. Se inició vacío.",
            ),
            LoadError::NewerSchema => self.pick(
                "Your data was saved by a newer version of Obriva. Update Obriva to open it. Your data has not been changed, and anything you do now will not be saved.",
                "Tus datos se guardaron con una versión más nueva de Obriva. Actualiza Obriva para abrirlos. Tus datos no se modificaron y lo que hagas ahora no se guardará.",
            ),
            LoadError::MigrationBackup => self.pick(
                "Your data needs an update, but the backup that comes first could not be created. Check the free disk space and restart Obriva. Your data has not been changed, and anything you do now will not be saved.",
                "Hay que actualizar tus datos, pero no se pudo crear la copia previa. Revisa el espacio libre en disco y reinicia Obriva. Tus datos no se modificaron y lo que hagas ahora no se guardará.",
            ),
        }
    }

    pub fn persist_save_error(self, error: SaveError) -> &'static str {
        match error {
            SaveError::Io | SaveError::Database => self.pick(
                "Changes could not be saved.",
                "No se pudieron guardar los cambios.",
            ),
            SaveError::NewerSchema => self.pick(
                "Changes could not be saved: a newer version of Obriva updated your data. Close this version and open the newer one.",
                "No se pudieron guardar los cambios: una versión más nueva de Obriva actualizó tus datos. Cierra esta versión y abre la nueva.",
            ),
        }
    }

    pub fn daily_backup_failed(self) -> &'static str {
        self.pick(
            "Today's automatic backup could not be created.",
            "No se pudo crear la copia automática de hoy.",
        )
    }

    pub fn settings_auto_backup_hint(self, kept: usize) -> String {
        match self.language {
            Language::En => format!(
                "Obriva saves one automatic backup per day and keeps the last {kept}. Backups you create are never deleted."
            ),
            Language::Es => format!(
                "Obriva guarda una copia automática por día y conserva las últimas {kept}. Las copias que creas tú nunca se borran."
            ),
        }
    }

    pub fn settings_unreadable_citas(self, count: usize) -> String {
        match self.language {
            Language::En => format!(
                "Appointments that could not be read: {count}. They are not shown, but they remain in the database."
            ),
            Language::Es => format!(
                "Citas que no se pudieron leer: {count}. No se muestran, pero siguen en la base de datos."
            ),
        }
    }

    pub fn delete_entorno_detail(self, name: &str, proyecto_count: usize) -> String {
        match (self.language, proyecto_count) {
            (Language::En, 0) => format!("The space {name} will be deleted."),
            (Language::En, 1) => format!("The space {name} and its project will be deleted."),
            (Language::En, count) => {
                format!("The space {name} and its {count} projects will be deleted.")
            }
            (Language::Es, 0) => format!("Se eliminará el entorno {name}."),
            (Language::Es, 1) => format!("Se eliminará el entorno {name} y su proyecto."),
            (Language::Es, count) => {
                format!("Se eliminará el entorno {name} y sus {count} proyectos.")
            }
        }
    }

    #[allow(dead_code)]
    pub fn move_to_column(self, column: KanbanColumn) -> &'static str {
        match (self.language, column) {
            (Language::En, KanbanColumn::Todo) => "Move to To do",
            (Language::En, KanbanColumn::Doing) => "Move to Doing",
            (Language::En, KanbanColumn::Done) => "Move to Done",
            (Language::Es, KanbanColumn::Todo) => "Mover a Pendiente",
            (Language::Es, KanbanColumn::Doing) => "Mover a En curso",
            (Language::Es, KanbanColumn::Done) => "Mover a Hecho",
        }
    }

    pub fn search_placeholder(self) -> &'static str {
        self.pick("Filter tasks... (Ctrl+F)", "Filtrar tareas... (Ctrl+F)")
    }

    pub fn clear_filters(self) -> &'static str {
        self.pick("Clear", "Limpiar")
    }

    pub fn any_priority(self) -> &'static str {
        self.pick("Any priority", "Cualquier prioridad")
    }

    pub fn any_tag(self) -> &'static str {
        self.pick("Any tag", "Cualquier etiqueta")
    }

    pub fn no_matching_tasks(self) -> &'static str {
        self.pick(
            "No tasks match the current search or filters.",
            "Ninguna tarea coincide con la búsqueda o filtros actuales.",
        )
    }

    pub fn edit_task(self) -> &'static str {
        self.pick("Edit task", "Editar tarea")
    }

    pub fn task_detail_title(self) -> &'static str {
        self.pick("Task", "Tarea")
    }

    pub fn task_status_open(self) -> &'static str {
        self.pick("Open", "Abierta")
    }

    pub fn task_status_done(self) -> &'static str {
        self.pick("Completed", "Completada")
    }

    pub fn task_status_archived(self) -> &'static str {
        self.pick("Archived", "Archivada")
    }

    pub fn complete_task(self) -> &'static str {
        self.pick("Complete", "Completar")
    }

    pub fn reopen_task(self) -> &'static str {
        self.pick("Reopen", "Reabrir")
    }

    pub fn close(self) -> &'static str {
        self.pick("Close", "Cerrar")
    }

    pub fn column_label(self) -> &'static str {
        self.pick("Column", "Columna")
    }

    pub fn status_label(self) -> &'static str {
        self.pick("Status", "Estado")
    }

    pub fn save(self) -> &'static str {
        self.pick("Save", "Guardar")
    }

    pub fn priority_label(self) -> &'static str {
        self.pick("Priority", "Prioridad")
    }

    pub fn priority(self, priority: Priority) -> &'static str {
        match priority {
            Priority::None => self.pick("None", "Ninguna"),
            Priority::Low => self.pick("Low", "Baja"),
            Priority::Medium => self.pick("Medium", "Media"),
            Priority::High => self.pick("High", "Alta"),
            Priority::Urgent => self.pick("Urgent", "Urgente"),
        }
    }

    pub fn due_date_label(self) -> &'static str {
        self.pick("Due date", "Fecha límite")
    }

    pub fn due_date_placeholder(self) -> &'static str {
        self.pick("YYYY-MM-DD", "AAAA-MM-DD")
    }

    pub fn today(self) -> &'static str {
        self.pick("Today", "Hoy")
    }

    pub fn tomorrow(self) -> &'static str {
        self.pick("Tomorrow", "Mañana")
    }

    pub fn due_filter(self, filter: DueFilter) -> &'static str {
        match filter {
            DueFilter::All => self.pick("Any date", "Cualquier fecha"),
            DueFilter::Overdue => self.pick("Overdue", "Vencidas"),
            DueFilter::Today => self.pick("Today", "Hoy"),
            DueFilter::Upcoming => self.pick("Upcoming", "Próximas"),
            DueFilter::HasDueDate => self.pick("With date", "Con fecha"),
        }
    }

    pub fn due_status_short(self, status: DueStatus) -> &'static str {
        match status {
            DueStatus::Overdue => self.pick("Overdue", "Vencida"),
            DueStatus::Today => self.pick("Today", "Hoy"),
            DueStatus::Upcoming | DueStatus::None => "",
        }
    }

    pub fn tags_label(self) -> &'static str {
        self.pick("Tags", "Etiquetas")
    }

    pub fn tag_placeholder(self) -> &'static str {
        self.pick(
            "Add tag and press Enter",
            "Agregar etiqueta y presionar Enter",
        )
    }

    pub fn notes_label(self) -> &'static str {
        self.pick("Notes", "Notas")
    }

    pub fn notes_placeholder(self) -> &'static str {
        self.pick("Add notes or details...", "Agrega notas o detalles...")
    }

    pub fn has_notes_badge(self) -> &'static str {
        self.pick("Notes", "Notas")
    }

    pub fn calendar_nav(self) -> &'static str {
        self.pick("Calendar", "Calendario")
    }

    /// Localized "Month Year" title, e.g. "December 2026" / "Diciembre 2026".
    pub fn calendar_month_title(self, year: i32, month: u8) -> String {
        let name = match month {
            1 => self.pick("January", "Enero"),
            2 => self.pick("February", "Febrero"),
            3 => self.pick("March", "Marzo"),
            4 => self.pick("April", "Abril"),
            5 => self.pick("May", "Mayo"),
            6 => self.pick("June", "Junio"),
            7 => self.pick("July", "Julio"),
            8 => self.pick("August", "Agosto"),
            9 => self.pick("September", "Septiembre"),
            10 => self.pick("October", "Octubre"),
            11 => self.pick("November", "Noviembre"),
            _ => self.pick("December", "Diciembre"),
        };
        format!("{name} {year}")
    }

    /// Compact date such as "Dec 28" / "28 dic", with the year only when it is
    /// not the current one.
    pub fn short_date(self, iso_date: &str, today: &str) -> String {
        let Some((year, month, day)) = taskflow_core::parse_iso_date(iso_date) else {
            return iso_date.to_owned();
        };
        let name = self.calendar_month_title(year, month as u8);
        let month_name: String = name.chars().take(3).collect();
        let date = match self.language {
            Language::En => format!("{month_name} {day}"),
            Language::Es => format!("{day} {}", month_name.to_lowercase()),
        };
        if taskflow_core::parse_iso_date(today).is_some_and(|(current, _, _)| current == year) {
            date
        } else {
            format!("{date} {year}")
        }
    }

    /// Weekday headers, Monday first.
    pub fn calendar_weekdays(self) -> [&'static str; 7] {
        match self.language {
            Language::En => ["M", "T", "W", "T", "F", "S", "S"],
            Language::Es => ["L", "M", "X", "J", "V", "S", "D"],
        }
    }

    /// Long selected-day heading, e.g. "Sunday, December 27, 2026".
    pub fn calendar_day_heading(self, iso_date: &str) -> String {
        let Some((year, month, day)) = taskflow_core::parse_iso_date(iso_date) else {
            return iso_date.to_owned();
        };
        let title = self.calendar_month_title(year, month as u8);
        let month_name = title.rsplit_once(' ').map(|(name, _)| name).unwrap_or("");
        let weekday = taskflow_core::CalendarMonth::weekday(year, month as u8, day as u8);
        let weekday_name = match weekday {
            0 => self.pick("Monday", "Lunes"),
            1 => self.pick("Tuesday", "Martes"),
            2 => self.pick("Wednesday", "Miércoles"),
            3 => self.pick("Thursday", "Jueves"),
            4 => self.pick("Friday", "Viernes"),
            5 => self.pick("Saturday", "Sábado"),
            _ => self.pick("Sunday", "Domingo"),
        };
        match self.language {
            Language::En => format!("{weekday_name}, {month_name} {day}, {year}"),
            Language::Es => format!(
                "{weekday_name}, {day} de {} de {year}",
                month_name.to_lowercase()
            ),
        }
    }

    pub fn calendar_task_count(self, count: usize) -> String {
        match (self.language, count) {
            (Language::En, 1) => "1 task".to_owned(),
            (Language::En, n) => format!("{n} tasks"),
            (Language::Es, 1) => "1 tarea".to_owned(),
            (Language::Es, n) => format!("{n} tareas"),
        }
    }

    pub fn calendar_empty_day(self) -> &'static str {
        self.pick("No tasks due on this day.", "No hay tareas para este día.")
    }

    pub fn calendar_quick_add_placeholder(self) -> &'static str {
        self.pick("Add a task for this day", "Agrega una tarea para este día")
    }

    pub fn calendar_quick_add(self) -> &'static str {
        self.pick("Add", "Agregar")
    }

    pub fn shortcut_calendar(self) -> &'static str {
        self.pick("Open or close the Calendar", "Abrir o cerrar el Calendario")
    }

    pub fn agenda_nav(self) -> &'static str {
        self.pick("Today / Agenda", "Hoy / Agenda")
    }

    // Pieces of the Agenda summary, e.g. "2 vencidas · 3 para hoy".

    pub fn summary_overdue(self, count: usize) -> String {
        match (self.language, count) {
            (Language::En, n) => format!("{n} overdue"),
            (Language::Es, 1) => "1 vencida".to_owned(),
            (Language::Es, n) => format!("{n} vencidas"),
        }
    }

    pub fn summary_today(self, count: usize) -> String {
        match self.language {
            Language::En => format!("{count} due today"),
            Language::Es => format!("{count} para hoy"),
        }
    }

    pub fn summary_citas_today(self, count: usize) -> String {
        format!(
            "{} {}",
            self.appointment_count(count),
            self.pick("today", "hoy")
        )
    }

    pub fn summary_upcoming(self, count: usize) -> String {
        match (self.language, count) {
            (Language::En, n) => format!("{n} upcoming"),
            (Language::Es, 1) => "1 próxima".to_owned(),
            (Language::Es, n) => format!("{n} próximas"),
        }
    }

    pub fn summary_unscheduled(self, count: usize) -> String {
        match self.language {
            Language::En => format!("{count} without a date"),
            Language::Es => format!("{count} sin fecha"),
        }
    }

    pub fn summary_clear(self) -> &'static str {
        self.pick("Nothing pending", "Nada pendiente")
    }

    pub fn agenda_scope(self, scope: AgendaScope) -> &'static str {
        match scope {
            AgendaScope::AllUpcoming => self.pick("All upcoming", "Todas las próximas"),
            AgendaScope::TodayAndOverdue => self.pick("Today & overdue", "Hoy y vencidas"),
            AgendaScope::Next7Days => self.pick("Next 7 days", "Próximos 7 días"),
            AgendaScope::Unscheduled => self.pick("Unscheduled", "Sin fecha"),
        }
    }

    pub fn agenda_bucket(self, bucket: AgendaBucket) -> &'static str {
        match bucket {
            AgendaBucket::Overdue => self.pick("Overdue", "Vencidas"),
            AgendaBucket::Today => self.pick("Today", "Hoy"),
            AgendaBucket::Tomorrow => self.pick("Tomorrow", "Mañana"),
            AgendaBucket::ThisWeek => self.pick("This week", "Esta semana"),
            AgendaBucket::Later => self.pick("Later", "Más adelante"),
            AgendaBucket::Unscheduled => self.pick("Unscheduled", "Sin fecha"),
        }
    }

    pub fn agenda_show_completed(self) -> &'static str {
        self.pick("Show completed", "Mostrar completadas")
    }

    pub fn agenda_hide_completed(self) -> &'static str {
        self.pick("Hide completed", "Ocultar completadas")
    }

    pub fn agenda_quick_add_placeholder(self) -> &'static str {
        self.pick(
            "Add a task for today and press Enter",
            "Agrega una tarea para hoy y presiona Enter",
        )
    }

    pub fn agenda_quick_add(self) -> &'static str {
        self.pick("Add for today", "Agregar para hoy")
    }

    pub fn agenda_add_to(self) -> &'static str {
        self.pick("Add to", "Agregar a")
    }

    pub fn agenda_no_projects(self) -> &'static str {
        self.pick(
            "Create a project first to add tasks.",
            "Crea primero un proyecto para agregar tareas.",
        )
    }

    pub fn agenda_empty(self) -> &'static str {
        self.pick(
            "Nothing scheduled here. Enjoy the clear agenda!",
            "No hay nada programado aquí. ¡Agenda despejada!",
        )
    }

    pub fn settings_nav(self) -> &'static str {
        self.pick("Settings", "Configuración")
    }

    pub fn settings_title(self) -> &'static str {
        self.pick("Settings", "Configuración")
    }

    pub fn settings_general(self) -> &'static str {
        "General"
    }

    pub fn settings_language(self) -> &'static str {
        self.pick("Language", "Idioma")
    }

    pub fn settings_language_option(
        self,
        option: crate::settings::LanguageSetting,
    ) -> &'static str {
        match option {
            crate::settings::LanguageSetting::FollowLook => self.pick("Automatic", "Automático"),
            crate::settings::LanguageSetting::English => "English",
            crate::settings::LanguageSetting::Spanish => "Español",
        }
    }

    pub fn settings_theme(self) -> &'static str {
        self.pick("Theme", "Tema")
    }

    pub fn settings_theme_option(self, option: crate::settings::ThemeSettingPref) -> &'static str {
        match option {
            crate::settings::ThemeSettingPref::FollowLook => self.pick("Automatic", "Automático"),
            crate::settings::ThemeSettingPref::Light => self.pick("Light", "Claro"),
            crate::settings::ThemeSettingPref::Dark => self.pick("Dark", "Oscuro"),
        }
    }

    pub fn settings_look_active_note(self) -> &'static str {
        self.pick(
            "A look.json (rustyfiles look) is active. \"Automatic\" uses it; the other options override it.",
            "Hay un look.json (look de rustyfiles) activo. \"Automático\" lo usa; las otras opciones lo reemplazan.",
        )
    }

    pub fn settings_startup_view(self) -> &'static str {
        self.pick("Startup view", "Vista al iniciar")
    }

    pub fn settings_startup_option(self, option: crate::settings::StartupView) -> &'static str {
        match option {
            crate::settings::StartupView::LastProject => {
                self.pick("Last opened project", "Último proyecto abierto")
            }
            crate::settings::StartupView::Agenda => self.pick("Today / Agenda", "Hoy / Agenda"),
            crate::settings::StartupView::Calendar => self.pick("Calendar", "Calendario"),
        }
    }

    pub fn settings_tasks(self) -> &'static str {
        self.pick("Tasks", "Tareas")
    }

    pub fn settings_default_board(self) -> &'static str {
        self.pick("Default board", "Tablero predeterminado")
    }

    pub fn settings_default_priority(self) -> &'static str {
        self.pick("Default priority", "Prioridad predeterminada")
    }

    pub fn settings_agenda_completed(self) -> &'static str {
        self.pick(
            "Completed tasks in Agenda",
            "Tareas completadas en la Agenda",
        )
    }

    pub fn settings_on(self) -> &'static str {
        self.pick("On", "Activado")
    }

    pub fn settings_off(self) -> &'static str {
        self.pick("Off", "Desactivado")
    }

    pub fn settings_assistants(self) -> &'static str {
        self.pick("Assistants", "Asistentes")
    }

    pub fn settings_mcp_access(self) -> &'static str {
        self.pick(
            "Allow access for assistants",
            "Permitir acceso a asistentes",
        )
    }

    pub fn settings_mcp_hint(self) -> &'static str {
        self.pick(
            "Assistants such as Cursor or Claude can read, create, edit and delete your spaces, projects, tasks and appointments, even while Obriva is closed. Obriva saves a backup before each deletion.",
            "Asistentes como Cursor o Claude pueden leer, crear, editar y borrar tus entornos, proyectos, tareas y citas, incluso con Obriva cerrado. Obriva guarda una copia de seguridad antes de cada borrado.",
        )
    }

    pub fn settings_mcp_copy(self) -> &'static str {
        self.pick("Copy configuration", "Copiar configuración")
    }

    pub fn settings_mcp_copy_hint(self) -> &'static str {
        self.pick(
            "Paste it into the MCP settings of your assistant.",
            "Pégala en la configuración de MCP de tu asistente.",
        )
    }

    pub fn settings_mcp_copied(self) -> &'static str {
        self.pick(
            "Configuration copied. Paste it into the MCP settings of your assistant.",
            "Configuración copiada. Pégala en la configuración de MCP de tu asistente.",
        )
    }

    pub fn settings_mcp_copy_failed(self) -> &'static str {
        self.pick(
            "The path of Obriva could not be found, so there is no configuration to copy.",
            "No se encontró la ruta de Obriva, así que no hay configuración para copiar.",
        )
    }

    pub fn settings_mcp_still_allowed(self) -> &'static str {
        self.pick(
            "Settings could not be saved. Assistants may still have access after you quit Obriva. Choose Off again to retry.",
            "No se pudo guardar la configuración. Los asistentes podrían seguir teniendo acceso cuando salgas de Obriva. Elige Desactivado otra vez para reintentar.",
        )
    }

    pub fn settings_data(self) -> &'static str {
        self.pick("Data", "Datos")
    }

    pub fn settings_open_tasks(self) -> &'static str {
        self.pick("Open tasks", "Tareas abiertas")
    }

    pub fn settings_completed_tasks(self) -> &'static str {
        self.pick("Completed tasks", "Tareas completadas")
    }

    pub fn settings_database(self) -> &'static str {
        self.pick("Database", "Base de datos")
    }

    pub fn settings_open_folder(self) -> &'static str {
        self.pick("Open folder", "Abrir carpeta")
    }

    pub fn settings_create_backup(self) -> &'static str {
        self.pick("Create JSON backup", "Crear copia JSON")
    }

    pub fn settings_backup_saved(self, file: &str) -> String {
        match self.language {
            Language::En => format!("Backup saved: {file}"),
            Language::Es => format!("Copia de seguridad guardada: {file}"),
        }
    }

    pub fn settings_backup_failed(self) -> &'static str {
        self.pick(
            "The backup could not be created.",
            "No se pudo crear la copia de seguridad.",
        )
    }

    pub fn settings_open_folder_failed(self) -> &'static str {
        self.pick(
            "The data folder could not be opened.",
            "No se pudo abrir la carpeta de datos.",
        )
    }

    pub fn settings_save_failed(self) -> &'static str {
        self.pick(
            "Settings could not be saved.",
            "No se pudo guardar la configuración.",
        )
    }

    pub fn settings_shortcuts(self) -> &'static str {
        self.pick("Keyboard shortcuts", "Atajos de teclado")
    }

    pub fn shortcut_search(self) -> &'static str {
        self.pick("Filter the current view", "Filtrar la vista actual")
    }

    pub fn shortcut_agenda(self) -> &'static str {
        self.pick("Open Today / Agenda", "Abrir Hoy / Agenda")
    }

    pub fn shortcut_settings(self) -> &'static str {
        self.pick("Open Settings", "Abrir Configuración")
    }

    pub fn shortcut_sidebar(self) -> &'static str {
        self.pick(
            "Collapse or expand the sidebar",
            "Contraer o extender la barra lateral",
        )
    }

    pub fn shortcut_sidebar_position(self) -> &'static str {
        self.pick(
            "Move the sidebar to that side",
            "Mover la barra lateral a ese lado",
        )
    }

    pub fn shortcut_escape(self) -> &'static str {
        self.pick(
            "Close dialogs and menus, clear filters, leave Settings",
            "Cerrar diálogos y menús, limpiar filtros, salir de Configuración",
        )
    }

    pub fn shortcut_enter(self) -> &'static str {
        self.pick(
            "Open the highlighted task, or confirm what you are typing",
            "Abrir la tarea resaltada, o confirmar lo que escribes",
        )
    }

    pub fn settings_backups_found(self) -> &'static str {
        self.pick("Saved backups", "Copias guardadas")
    }

    pub fn settings_refresh_backups(self) -> &'static str {
        self.pick("Refresh", "Actualizar")
    }

    pub fn settings_no_backups(self) -> &'static str {
        self.pick(
            "No backups in the backups folder yet.",
            "Todavía no hay copias en la carpeta de respaldos.",
        )
    }

    pub fn settings_restore(self) -> &'static str {
        self.pick("Restore", "Restaurar")
    }

    pub fn settings_restore_question(self) -> &'static str {
        self.pick(
            "Replace current data with this backup?",
            "¿Reemplazar los datos actuales con esta copia?",
        )
    }

    pub fn settings_confirm_restore(self) -> &'static str {
        self.pick("Confirm restore", "Confirmar restauración")
    }

    pub fn settings_cancel_restore(self) -> &'static str {
        self.pick("Cancel", "Cancelar")
    }

    pub fn settings_import_path_label(self) -> &'static str {
        self.pick("Import from another folder", "Importar desde otra carpeta")
    }

    pub fn settings_import_path_placeholder(self) -> &'static str {
        self.pick(
            "Full path to a .json backup",
            "Ruta completa a una copia .json",
        )
    }

    pub fn settings_import_from_path(self) -> &'static str {
        self.pick("Import from path", "Importar desde ruta")
    }

    pub fn settings_import_hint(self) -> &'static str {
        self.pick(
            "Before restoring, Obriva saves the current data as a safety backup. You can also undo the restore with Ctrl+Z.",
            "Antes de restaurar, Obriva guarda los datos actuales como copia de seguridad. También puedes deshacer la restauración con Ctrl+Z.",
        )
    }

    pub fn settings_import_restored(self, file: &str, safety_backup: &str) -> String {
        match self.language {
            Language::En => format!(
                "Restored {file}. Previous data saved as {safety_backup}. Press Ctrl+Z to undo."
            ),
            Language::Es => format!(
                "Se restauró {file}. Los datos anteriores se guardaron como {safety_backup}. Presiona Ctrl+Z para deshacer."
            ),
        }
    }

    pub fn settings_import_failed(self, error: &crate::settings::BackupImportError) -> String {
        use crate::settings::BackupImportError as E;
        let detail = match (self.language, error) {
            (Language::En, E::ReadFailed(_)) => "the file could not be read".to_owned(),
            (Language::Es, E::ReadFailed(_)) => "no se pudo leer el archivo".to_owned(),
            (Language::En, E::InvalidJson(_)) => "the file is not valid JSON".to_owned(),
            (Language::Es, E::InvalidJson(_)) => "el archivo no es JSON válido".to_owned(),
            (Language::En, E::NotABackup) => "the file is not an Obriva backup".to_owned(),
            (Language::Es, E::NotABackup) => "el archivo no es una copia de Obriva".to_owned(),
            (Language::En, E::MissingArray(name)) => format!("the \"{name}\" list is missing"),
            (Language::Es, E::MissingArray(name)) => format!("falta la lista \"{name}\""),
            (Language::En, E::InvalidField(detail)) => format!("invalid data ({detail})"),
            (Language::Es, E::InvalidField(detail)) => format!("datos inválidos ({detail})"),
            (Language::En, E::DuplicateId { kind, id }) => {
                format!("duplicate {kind} id {id}")
            }
            (Language::Es, E::DuplicateId { kind, id }) => {
                format!("id {id} duplicado ({kind})")
            }
            (Language::En, E::DanglingReference { kind, id, parent }) => {
                format!("{kind} {id} references missing item {parent}")
            }
            (Language::Es, E::DanglingReference { kind, id, parent }) => {
                format!("{kind} {id} hace referencia al elemento inexistente {parent}")
            }
            (Language::En, E::SafetyBackupFailed(_)) => {
                "the safety backup could not be created, so nothing was changed".to_owned()
            }
            (Language::Es, E::SafetyBackupFailed(_)) => {
                "no se pudo crear la copia de seguridad previa, así que no se cambió nada"
                    .to_owned()
            }
        };
        match self.language {
            Language::En => format!("The backup could not be imported: {detail}."),
            Language::Es => format!("No se pudo importar la copia: {detail}."),
        }
    }

    pub fn settings_import_path_empty(self) -> &'static str {
        self.pick(
            "Enter the path of a .json backup first.",
            "Primero escribe la ruta de una copia .json.",
        )
    }

    pub fn settings_history(self) -> &'static str {
        self.pick("Undo & redo", "Deshacer y rehacer")
    }

    pub fn settings_history_hint(self) -> &'static str {
        self.pick(
            "Undo or redo changes to spaces, projects, tasks and restored backups. While typing in a text field, Ctrl+Z is left to the text field.",
            "Deshaz o rehaz cambios en entornos, proyectos, tareas y copias restauradas. Mientras escribes en un campo de texto, Ctrl+Z se deja al campo.",
        )
    }

    pub fn undo(self) -> &'static str {
        self.pick("Undo", "Deshacer")
    }

    pub fn redo(self) -> &'static str {
        self.pick("Redo", "Rehacer")
    }

    pub fn shortcut_undo(self) -> &'static str {
        self.pick("Undo the last change", "Deshacer el último cambio")
    }

    pub fn shortcut_redo(self) -> &'static str {
        self.pick(
            "Redo the last undone change",
            "Rehacer el último cambio deshecho",
        )
    }

    pub fn settings_about(self) -> &'static str {
        self.pick("About", "Acerca de")
    }

    pub fn settings_version(self) -> &'static str {
        self.pick("Version", "Versión")
    }

    /// The release notes in this language. They ship inside the executable.
    pub fn changelog(self) -> &'static [Release] {
        static EN: OnceLock<Vec<Release>> = OnceLock::new();
        static ES: OnceLock<Vec<Release>> = OnceLock::new();
        let parsed = match self.language {
            Language::En => &EN,
            Language::Es => &ES,
        };
        parsed.get_or_init(|| {
            changelog::parse(self.pick(
                include_str!("../../../CHANGELOG.md"),
                include_str!("../../../CHANGELOG.es.md"),
            ))
        })
    }

    pub fn changelog_title(self) -> &'static str {
        self.pick("What's new", "Novedades")
    }

    pub fn changelog_open(self) -> &'static str {
        self.pick("See what's new", "Ver novedades")
    }

    pub fn changelog_close(self) -> &'static str {
        self.pick("Got it", "Entendido")
    }

    pub fn support_title(self) -> &'static str {
        self.pick("Support Obriva", "Apoya a Obriva")
    }

    pub fn support_detail(self) -> &'static str {
        self.pick(
            "It is open source. A star, an idea or a bug report helps a lot.",
            "Es de código abierto. Una estrella, una idea o un reporte de error ayudan mucho.",
        )
    }

    pub fn support_star(self) -> &'static str {
        self.pick("Give a star", "Dar una estrella")
    }

    pub fn support_feedback(self) -> &'static str {
        self.pick("Feedback", "Comentarios")
    }

    pub fn support_contribute(self) -> &'static str {
        self.pick("Contribute", "Contribuir")
    }

    pub fn support_link_failed(self) -> &'static str {
        self.pick(
            "The browser could not be opened. Visit the address above to find the repository.",
            "No se pudo abrir el navegador. Visita la dirección de arriba para encontrar el repositorio.",
        )
    }

    pub fn settings_license(self) -> &'static str {
        self.pick("License", "Licencia")
    }

    pub fn settings_appearance(self) -> &'static str {
        self.pick("Appearance", "Apariencia")
    }

    pub fn settings_startup(self) -> &'static str {
        self.pick("Startup", "Inicio")
    }

    pub fn settings_language_hint(self) -> &'static str {
        self.pick(
            "The language of the whole interface.",
            "El idioma de toda la interfaz.",
        )
    }

    pub fn settings_theme_hint(self) -> &'static str {
        self.pick(
            "Light, dark, or the one your system uses.",
            "Claro, oscuro o el que usa tu sistema.",
        )
    }

    pub fn settings_startup_view_hint(self) -> &'static str {
        self.pick(
            "What you see when Obriva opens.",
            "Lo que ves al abrir Obriva.",
        )
    }

    pub fn settings_show_changelog(self) -> &'static str {
        self.pick("Show after an update", "Mostrar después de actualizar")
    }

    pub fn settings_show_changelog_hint(self) -> &'static str {
        self.pick(
            "Open the notes of each new version by themselves.",
            "Abre las notas de cada versión nueva automáticamente.",
        )
    }

    pub fn settings_changelog_open_hint(self) -> &'static str {
        self.pick(
            "Read what changed in each version.",
            "Lee lo que cambió en cada versión.",
        )
    }

    pub fn settings_defaults(self) -> &'static str {
        self.pick("Defaults", "Valores predeterminados")
    }

    pub fn settings_agenda_group(self) -> &'static str {
        self.pick("Agenda and reminders", "Agenda y recordatorios")
    }

    pub fn settings_default_board_hint(self) -> &'static str {
        self.pick(
            "How new projects start.",
            "Cómo empiezan los proyectos nuevos.",
        )
    }

    pub fn settings_default_priority_hint(self) -> &'static str {
        self.pick(
            "The priority given to new tasks.",
            "La prioridad que reciben las tareas nuevas.",
        )
    }

    pub fn settings_agenda_completed_hint(self) -> &'static str {
        self.pick("Show them from the start.", "Muéstralas desde el inicio.")
    }

    pub fn settings_task_reminder_hint(self) -> &'static str {
        self.pick(
            "A notification about your pending tasks at this hour.",
            "Un aviso sobre tus tareas pendientes a esta hora.",
        )
    }

    pub fn settings_mcp_group(self) -> &'static str {
        self.pick("MCP access", "Acceso por MCP")
    }

    pub fn settings_mcp_connect(self) -> &'static str {
        self.pick("Connect an assistant", "Conectar un asistente")
    }

    pub fn settings_mcp_connect_off(self) -> &'static str {
        self.pick(
            "Turn on access to get the configuration.",
            "Activa el acceso para obtener la configuración.",
        )
    }

    pub fn settings_backups(self) -> &'static str {
        self.pick("Backups", "Copias de seguridad")
    }

    pub fn settings_import(self) -> &'static str {
        self.pick("Import", "Importar")
    }

    pub fn settings_backup_manual(self) -> &'static str {
        self.pick("Manual backup", "Copia manual")
    }

    pub fn settings_backup_daily(self) -> &'static str {
        self.pick("Daily backup", "Copia diaria")
    }

    pub fn settings_backup_before_import(self) -> &'static str {
        self.pick("Before restoring", "Antes de restaurar")
    }

    pub fn settings_backup_before_delete(self) -> &'static str {
        self.pick(
            "Before an assistant deletion",
            "Antes de un borrado de un asistente",
        )
    }

    pub fn settings_changelog_history(self) -> &'static str {
        self.pick("Release notes", "Historial de versiones")
    }

    pub fn settings_history_name(self) -> &'static str {
        self.pick("Recent changes", "Cambios recientes")
    }

    pub fn changelog_silence(self) -> &'static str {
        self.pick("Don't show again", "No mostrar de nuevo")
    }

    pub fn update_tarea_error(self, error: UpdateTareaError) -> &'static str {
        match error {
            UpdateTareaError::EmptyTitle => self.pick(
                "Task title cannot be empty.",
                "El título de la tarea no puede estar vacío.",
            ),
            UpdateTareaError::InvalidDueDate => self.pick(
                "Due date must use YYYY-MM-DD format.",
                "La fecha límite debe tener el formato AAAA-MM-DD.",
            ),
            UpdateTareaError::NotFound => {
                self.pick("That task no longer exists.", "Esa tarea ya no existe.")
            }
        }
    }

    #[allow(dead_code)]
    pub fn kanban_column(self, column: KanbanColumn) -> &'static str {
        match (self.language, column) {
            (Language::En, KanbanColumn::Todo) => "To do",
            (Language::En, KanbanColumn::Doing) => "Doing",
            (Language::En, KanbanColumn::Done) => "Done",
            (Language::Es, KanbanColumn::Todo) => "Pendiente",
            (Language::Es, KanbanColumn::Doing) => "En curso",
            (Language::Es, KanbanColumn::Done) => "Hecho",
        }
    }

    pub fn sidebar_position(self, position: SidebarPosition) -> &'static str {
        match (self.language, position) {
            (Language::En, SidebarPosition::Left) => "Left",
            (Language::En, SidebarPosition::Right) => "Right",
            (Language::En, SidebarPosition::Top) => "Top",
            (Language::En, SidebarPosition::Bottom) => "Bottom",
            (Language::Es, SidebarPosition::Left) => "Izquierda",
            (Language::Es, SidebarPosition::Right) => "Derecha",
            (Language::Es, SidebarPosition::Top) => "Arriba",
            (Language::Es, SidebarPosition::Bottom) => "Abajo",
        }
    }

    pub fn create_entorno_error(self, error: CreateEntornoError) -> &'static str {
        match (self.language, error) {
            (Language::En, CreateEntornoError::EmptyName) => "The space name cannot be empty.",
            (Language::En, CreateEntornoError::DuplicateName) => {
                "A space with that name already exists."
            }
            (Language::En, CreateEntornoError::NotFound) => "That space no longer exists.",
            (Language::Es, _) => error.message(),
        }
    }

    pub fn create_proyecto_error(self, error: CreateProyectoError) -> &'static str {
        match (self.language, error) {
            (Language::En, CreateProyectoError::EmptyName) => "The project name cannot be empty.",
            (Language::En, CreateProyectoError::DuplicateName) => {
                "A project with that name already exists in this space."
            }
            (Language::En, CreateProyectoError::EntornoNotFound) => "That space no longer exists.",
            (Language::En, CreateProyectoError::NotFound) => "That project no longer exists.",
            (Language::Es, _) => error.message(),
        }
    }

    pub fn color_label(self) -> &'static str {
        match self.language {
            Language::En => "Color",
            Language::Es => "Color",
        }
    }

    pub fn icon_label(self) -> &'static str {
        match self.language {
            Language::En => "Icon",
            Language::Es => "Ícono",
        }
    }

    pub fn edit_entorno_title(self) -> &'static str {
        match self.language {
            Language::En => "Customize space",
            Language::Es => "Personalizar entorno",
        }
    }

    pub fn edit_proyecto_title(self) -> &'static str {
        match self.language {
            Language::En => "Customize project",
            Language::Es => "Personalizar proyecto",
        }
    }

    pub fn add_column(self) -> &'static str {
        match self.language {
            Language::En => "+ Add column",
            Language::Es => "+ Nueva columna",
        }
    }

    pub fn column_name_placeholder(self) -> &'static str {
        match self.language {
            Language::En => "Column name",
            Language::Es => "Nombre de columna",
        }
    }

    pub fn done_column_flag(self) -> &'static str {
        match self.language {
            Language::En => "Done column",
            Language::Es => "Columna completada",
        }
    }

    pub fn rename_column(self) -> &'static str {
        match self.language {
            Language::En => "Rename column",
            Language::Es => "Renombrar columna",
        }
    }

    pub fn move_column_left(self) -> &'static str {
        match self.language {
            Language::En => "Move left",
            Language::Es => "Mover a la izquierda",
        }
    }

    pub fn move_column_right(self) -> &'static str {
        match self.language {
            Language::En => "Move right",
            Language::Es => "Mover a la derecha",
        }
    }

    pub fn mark_done_column(self) -> &'static str {
        match self.language {
            Language::En => "Mark as Done column",
            Language::Es => "Marcar como completada",
        }
    }

    pub fn unmark_done_column(self) -> &'static str {
        match self.language {
            Language::En => "Unmark Done column",
            Language::Es => "Quitar marca completada",
        }
    }

    pub fn delete_column(self) -> &'static str {
        match self.language {
            Language::En => "Delete column",
            Language::Es => "Eliminar columna",
        }
    }

    pub fn add(self) -> &'static str {
        match self.language {
            Language::En => "Add",
            Language::Es => "Añadir",
        }
    }

    pub fn display_column_name(self, name: &str) -> &str {
        match (self.language, name) {
            (Language::Es, "To do") => "Pendiente",
            (Language::Es, "Doing") => "En curso",
            (Language::Es, "Done") => "Hecho",
            _ => name,
        }
    }

    pub fn move_to_column_name(self, name: &str) -> String {
        let display = self.display_column_name(name);
        match self.language {
            Language::En => format!("Move to {display}"),
            Language::Es => format!("Mover a {display}"),
        }
    }

    pub fn kanban_column_error(self, error: KanbanColumnError) -> &'static str {
        match (self.language, error) {
            (Language::En, KanbanColumnError::EmptyName) => "The column name cannot be empty.",
            (Language::En, KanbanColumnError::DuplicateName) => {
                "A column with that name already exists in this project."
            }
            (Language::En, KanbanColumnError::ProyectoNotFound) => "That project no longer exists.",
            (Language::En, KanbanColumnError::NotFound) => "That column no longer exists.",
            (Language::En, KanbanColumnError::LastColumn) => {
                "A project must keep at least one column."
            }
            (Language::Es, _) => error.message(),
        }
    }

    pub fn subtasks_label(self) -> &'static str {
        match self.language {
            Language::En => "Subtasks",
            Language::Es => "Subtareas",
        }
    }

    pub fn subtask_placeholder(self) -> &'static str {
        match self.language {
            Language::En => "Add a subtask…",
            Language::Es => "Añadir subtarea…",
        }
    }

    pub fn subtask_error(self, error: SubtareaError) -> &'static str {
        match (self.language, error) {
            (Language::En, SubtareaError::EmptyTitle) => "The subtask title cannot be empty.",
            (Language::En, SubtareaError::TareaNotFound) => "That task no longer exists.",
            (Language::En, SubtareaError::NotFound) => "That subtask no longer exists.",
            (Language::Es, _) => error.message(),
        }
    }

    pub fn create_tarea_error(self, error: CreateTareaError) -> &'static str {
        match (self.language, error) {
            (Language::En, CreateTareaError::EmptyTitle) => "The task title cannot be empty.",
            (Language::En, CreateTareaError::ProyectoNotFound) => "That project no longer exists.",
            (Language::En, CreateTareaError::NotFound) => "That task no longer exists.",
            (Language::Es, _) => error.message(),
        }
    }

    pub fn recurrence_label(self) -> &'static str {
        self.pick("Recurrence", "Recurrencia")
    }

    pub fn recurrence(self, recurrence: Recurrence) -> Cow<'static, str> {
        let simple = match recurrence {
            Recurrence::None => self.pick("None", "Ninguna"),
            Recurrence::Daily => self.pick("Daily", "Diaria"),
            Recurrence::Weekdays => self.pick("Weekdays", "Días laborables"),
            Recurrence::Weekly => self.pick("Weekly", "Semanal"),
            Recurrence::Monthly => self.pick("Monthly", "Mensual"),
            Recurrence::Every { count, unit } => {
                let unit = self.recurrence_unit(unit).to_lowercase();
                return format!("{} {count} {unit}", self.recurrence_every()).into();
            }
        };
        simple.into()
    }

    pub fn recurrence_every(self) -> &'static str {
        self.pick("Every", "Cada")
    }

    pub fn recurrence_unit(self, unit: RecurrenceUnit) -> &'static str {
        match unit {
            RecurrenceUnit::Days => self.pick("Days", "Días"),
            RecurrenceUnit::Weeks => self.pick("Weeks", "Semanas"),
            RecurrenceUnit::Months => self.pick("Months", "Meses"),
        }
    }

    pub fn recurrence_custom(self) -> &'static str {
        self.pick("Custom…", "Personalizada…")
    }

    // --- Command palette and quick capture ---

    pub fn palette_placeholder(self) -> &'static str {
        self.pick(
            "Search everything or run a command",
            "Busca en todo o ejecuta un comando",
        )
    }

    pub fn palette_no_results(self) -> &'static str {
        self.pick("Nothing found.", "Sin resultados.")
    }

    pub fn move_task_placeholder(self, title: &str) -> String {
        match self.language {
            Language::En => format!("Move “{title}” to…"),
            Language::Es => format!("Mover «{title}» a…"),
        }
    }

    pub fn search_kind(self, target: SearchTarget) -> &'static str {
        match target {
            SearchTarget::Entorno(_) => self.pick("Space", "Entorno"),
            SearchTarget::Proyecto(_) => self.pick("Project", "Proyecto"),
            SearchTarget::Tarea(_) => self.pick("Task", "Tarea"),
            SearchTarget::Cita(_) => self.pick("Appointment", "Cita"),
        }
    }

    pub fn archived_mark(self) -> &'static str {
        self.pick("Archived", "En archivo")
    }

    pub fn new_task(self) -> &'static str {
        self.pick("New task", "Nueva tarea")
    }

    pub fn new_proyecto(self) -> &'static str {
        self.pick("New project", "Nuevo proyecto")
    }

    pub fn quit_app(self) -> &'static str {
        self.pick("Quit Obriva", "Salir de Obriva")
    }

    pub fn project_label(self) -> &'static str {
        self.pick("Project", "Proyecto")
    }

    // --- Task actions and archive ---

    pub fn duplicate(self) -> &'static str {
        self.pick("Duplicate", "Duplicar")
    }

    pub fn move_to_proyecto(self) -> &'static str {
        self.pick("Move to project…", "Mover a otro proyecto…")
    }

    pub fn archive_completed(self, count: usize) -> String {
        match self.language {
            Language::En => format!("Archive completed ({count})"),
            Language::Es => format!("Archivar completadas ({count})"),
        }
    }

    pub fn archived_tareas(self, count: usize) -> String {
        match self.language {
            Language::En => format!("Archived tasks ({count})"),
            Language::Es => format!("Tareas archivadas ({count})"),
        }
    }

    pub fn back_to_board(self) -> &'static str {
        self.pick("← Back to the board", "← Volver al tablero")
    }

    pub fn no_archived_tareas(self) -> &'static str {
        self.pick(
            "This project has no archived tasks.",
            "Este proyecto no tiene tareas archivadas.",
        )
    }

    /// `date` comes already formatted.
    pub fn completed_on(self, date: Option<&str>) -> String {
        match (self.language, date) {
            (Language::En, Some(date)) => format!("Completed {date}"),
            (Language::En, None) => "Completed".to_owned(),
            (Language::Es, Some(date)) => format!("Completada el {date}"),
            (Language::Es, None) => "Completada".to_owned(),
        }
    }

    pub fn card_limit(self) -> &'static str {
        self.pick("Card limit", "Límite de tarjetas")
    }

    // --- Repeating appointments ---

    pub fn repeat_until_label(self) -> &'static str {
        self.pick("Repeat until (optional)", "Repetir hasta (opcional)")
    }

    pub fn reminder_label(self) -> &'static str {
        self.pick("Reminder", "Recordatorio")
    }

    /// `notice` in minutes before the start.
    pub fn reminder_option(self, notice: Option<u16>) -> String {
        match notice {
            None => self.pick("None", "Ninguno").to_owned(),
            Some(0) => self.pick("At the start", "Al empezar").to_owned(),
            Some(minutes) => {
                let time = self.duration(i64::from(minutes));
                match self.language {
                    Language::En => format!("{time} before"),
                    Language::Es => format!("{time} antes"),
                }
            }
        }
    }

    fn duration(self, minutes: i64) -> String {
        const DAY: i64 = 1440;
        if minutes >= DAY && minutes % DAY == 0 {
            let unit = if minutes == DAY {
                self.pick("day", "día")
            } else {
                self.pick("days", "días")
            };
            return format!("{} {unit}", minutes / DAY);
        }
        match (minutes / 60, minutes % 60) {
            (0, rest) => format!("{rest} min"),
            (hours, 0) => format!("{hours} h"),
            (hours, rest) => format!("{hours} h {rest} min"),
        }
    }

    pub fn save_series_title(self) -> &'static str {
        self.pick(
            "Change a repeating appointment",
            "Cambiar una cita que se repite",
        )
    }

    pub fn save_series_detail(self) -> &'static str {
        self.pick(
            "Apply the changes only to this date or to every repetition?",
            "¿Aplicar los cambios solo a esta fecha o a todas las repeticiones?",
        )
    }

    pub fn delete_series_detail(self, name: &str, date: &str) -> String {
        match self.language {
            Language::En => {
                format!("{name} repeats. Delete only {date} or every repetition?")
            }
            Language::Es => {
                format!("{name} se repite. ¿Eliminar solo la del {date} o todas las repeticiones?")
            }
        }
    }

    pub fn only_this_one(self) -> &'static str {
        self.pick("Only this one", "Solo esta")
    }

    pub fn whole_series(self) -> &'static str {
        self.pick("Whole series", "Toda la serie")
    }

    // --- Notifications and tray ---

    pub fn reminder_starts(self, minutes_left: i64) -> String {
        match (self.language, minutes_left) {
            (_, 0) => self.pick("Starts now", "Empieza ahora").to_owned(),
            (_, left) if left < 0 => self.pick("Already started", "Ya empezó").to_owned(),
            (Language::En, left) => format!("Starts in {}", self.duration(left)),
            (Language::Es, left) => format!("Empieza en {}", self.duration(left)),
        }
    }

    pub fn reminder_tasks(self, today: usize, overdue: usize) -> String {
        let mut parts = Vec::new();
        if today > 0 {
            parts.push(self.summary_today(today));
        }
        if overdue > 0 {
            parts.push(self.summary_overdue(overdue));
        }
        format!("{}: {}", self.pick("Tasks", "Tareas"), parts.join(" · "))
    }

    pub fn tray_open(self) -> &'static str {
        self.pick("Open Obriva", "Abrir Obriva")
    }

    pub fn tray_hint_title(self) -> &'static str {
        self.pick("Obriva is still running", "Obriva sigue abierto")
    }

    pub fn tray_hint_detail(self) -> &'static str {
        self.pick(
            "It stays next to the clock to deliver your reminders. To close it completely, right-click its icon and choose Quit.",
            "Se queda junto al reloj para darte los recordatorios. Para cerrarlo del todo, haz clic derecho en su icono y elige Salir.",
        )
    }

    pub fn settings_task_reminder(self) -> &'static str {
        self.pick(
            "Daily reminder of due tasks",
            "Recordatorio diario de tareas",
        )
    }

    pub fn shortcut_palette(self) -> &'static str {
        self.pick(
            "Search everything and run commands",
            "Buscar en todo y ejecutar comandos",
        )
    }

    pub fn shortcut_capture(self) -> &'static str {
        self.pick(
            "Create a task from any view",
            "Crear una tarea desde cualquier vista",
        )
    }

    pub fn shortcut_navigate(self) -> &'static str {
        self.pick(
            "Move through tasks, or through days in the Calendar",
            "Moverse por las tareas, o por los días en el Calendario",
        )
    }

    pub fn space_key(self) -> &'static str {
        self.pick("Space", "Espacio")
    }

    pub fn shortcut_toggle(self) -> &'static str {
        self.pick(
            "Complete or reopen the highlighted task",
            "Completar o reabrir la tarea resaltada",
        )
    }

    pub fn citas_section(self) -> &'static str {
        match self.language {
            Language::Es => "Citas",
            Language::En => "Appointments",
        }
    }

    pub fn new_appointment(self) -> &'static str {
        match self.language {
            Language::Es => "+ Nueva cita",
            Language::En => "+ New appointment",
        }
    }

    pub fn new_appointment_title(self) -> &'static str {
        match self.language {
            Language::Es => "Nueva cita",
            Language::En => "New appointment",
        }
    }

    pub fn edit_appointment_title(self) -> &'static str {
        match self.language {
            Language::Es => "Editar cita",
            Language::En => "Edit appointment",
        }
    }

    pub fn appointment_title_placeholder(self) -> &'static str {
        match self.language {
            Language::Es => "Título de la cita",
            Language::En => "Appointment title",
        }
    }

    pub fn appointment_date_label(self) -> &'static str {
        match self.language {
            Language::Es => "Fecha",
            Language::En => "Date",
        }
    }

    pub fn appointment_start_label(self) -> &'static str {
        match self.language {
            Language::Es => "Inicio",
            Language::En => "Start",
        }
    }

    pub fn appointment_end_label(self) -> &'static str {
        match self.language {
            Language::Es => "Fin",
            Language::En => "End",
        }
    }

    pub fn appointment_location_label(self) -> &'static str {
        match self.language {
            Language::Es => "Ubicación (opcional)",
            Language::En => "Location (optional)",
        }
    }

    pub fn appointment_location_placeholder(self) -> &'static str {
        match self.language {
            Language::Es => "Sala, enlace o dirección",
            Language::En => "Room, link or address",
        }
    }

    pub fn appointment_space_label(self) -> &'static str {
        match self.language {
            Language::Es => "Entorno",
            Language::En => "Space",
        }
    }

    pub fn appointment_project_label(self) -> &'static str {
        match self.language {
            Language::Es => "Proyecto (opcional)",
            Language::En => "Project (optional)",
        }
    }

    pub fn appointment_no_project(self) -> &'static str {
        match self.language {
            Language::Es => "Sin proyecto",
            Language::En => "No project",
        }
    }

    pub fn appointment_color_label(self) -> &'static str {
        match self.language {
            Language::Es => "Color",
            Language::En => "Color",
        }
    }

    pub fn appointment_overlap_badge(self) -> &'static str {
        match self.language {
            Language::Es => "Solapada",
            Language::En => "Overlaps",
        }
    }

    pub fn appointment_count(self, count: usize) -> String {
        match (self.language, count) {
            (Language::Es, 1) => "1 cita".to_owned(),
            (Language::Es, n) => format!("{n} citas"),
            (Language::En, 1) => "1 appointment".to_owned(),
            (Language::En, n) => format!("{n} appointments"),
        }
    }

    pub fn cita_error(self, error: CitaError) -> &'static str {
        match (self.language, error) {
            (Language::En, CitaError::EmptyTitle) => "The appointment title cannot be empty.",
            (Language::En, CitaError::InvalidDate) => "Date must be a valid YYYY-MM-DD value.",
            (Language::En, CitaError::InvalidStartTime) => {
                "Start time must be in HH:MM format (00:00–23:59)."
            }
            (Language::En, CitaError::InvalidEndTime) => {
                "End time must be in HH:MM format (00:00–23:59)."
            }
            (Language::En, CitaError::EndBeforeOrEqualStart) => {
                "End time must be after start time."
            }
            (Language::En, CitaError::EntornoNotFound) => "That space no longer exists.",
            (Language::En, CitaError::ProyectoNotFound) => "That project no longer exists.",
            (Language::En, CitaError::ProyectoEntornoMismatch) => {
                "The selected project does not belong to this space."
            }
            (Language::En, CitaError::InvalidUntil) => {
                "The repetition must end on a YYYY-MM-DD date, on or after the appointment."
            }
            (Language::En, CitaError::NotFound) => "That appointment no longer exists.",
            (Language::Es, _) => error.message(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unknown_language_codes_fall_back_to_english() {
        assert_eq!(Language::resolve("en"), Language::En);
        assert_eq!(Language::resolve("EN-us"), Language::En);
        assert_eq!(Language::resolve("tr"), Language::En);
        assert_eq!(Language::resolve("de"), Language::En);
        assert_eq!(Language::resolve(""), Language::En);
    }

    #[test]
    fn spanish_codes_resolve_to_spanish() {
        assert_eq!(Language::resolve("es"), Language::Es);
        assert_eq!(Language::resolve("es-MX"), Language::Es);
        assert_eq!(Language::resolve("es_ES"), Language::Es);
    }

    #[test]
    fn assistant_settings_are_translated() {
        let en = Strings::new(Language::En);
        let es = Strings::new(Language::Es);
        let texts: [fn(Strings) -> &'static str; 8] = [
            Strings::settings_assistants,
            Strings::settings_mcp_access,
            Strings::settings_mcp_hint,
            Strings::settings_mcp_copy,
            Strings::settings_mcp_copy_hint,
            Strings::settings_mcp_copied,
            Strings::settings_mcp_copy_failed,
            Strings::settings_mcp_still_allowed,
        ];
        for text in texts {
            assert_ne!(text(en), text(es));
        }
        // The warning names the option to choose.
        for s in [en, es] {
            assert!(s.settings_mcp_still_allowed().contains(s.settings_off()));
        }
    }

    #[test]
    fn translates_desktop_strings() {
        let en = Strings::new(Language::En);
        let es = Strings::new(Language::Es);

        assert_eq!(en.app_name(), "Obriva");
        assert_eq!(es.app_name(), "Obriva");
        assert_eq!(en.entornos(), "Spaces");
        assert_eq!(es.entornos(), "Entornos");
        assert_eq!(en.create_tarea(), "Create task");
        assert_eq!(es.create_tarea(), "Crear tarea");
        assert_eq!(en.kanban_column(KanbanColumn::Todo), "To do");
        assert_eq!(es.kanban_column(KanbanColumn::Todo), "Pendiente");
        assert_eq!(en.agenda_nav(), "Today / Agenda");
        assert_eq!(es.agenda_nav(), "Hoy / Agenda");
        assert_eq!(en.agenda_bucket(AgendaBucket::ThisWeek), "This week");
        assert_eq!(es.agenda_bucket(AgendaBucket::ThisWeek), "Esta semana");
        assert_eq!(en.agenda_scope(AgendaScope::Next7Days), "Next 7 days");
        assert_eq!(es.agenda_scope(AgendaScope::Next7Days), "Próximos 7 días");
        assert_eq!(en.settings_nav(), "Settings");
        assert_eq!(es.settings_nav(), "Configuración");
        assert_eq!(
            es.settings_language_option(crate::settings::LanguageSetting::Spanish),
            "Español"
        );
        assert_eq!(
            en.settings_backup_saved("obriva-backup-1.json"),
            "Backup saved: obriva-backup-1.json"
        );
        assert_eq!(en.display_column_name("To do"), "To do");
        assert_eq!(es.display_column_name("To do"), "Pendiente");
        assert_eq!(es.display_column_name("Review"), "Review");
        assert_eq!(en.move_to_column_name("Review"), "Move to Review");
        assert_eq!(es.move_to_column_name("Done"), "Mover a Hecho");
        assert_eq!(en.add_column(), "+ Add column");
        assert_eq!(es.add_column(), "+ Nueva columna");
        assert_eq!(en.subtasks_label(), "Subtasks");
        assert_eq!(es.subtasks_label(), "Subtareas");
        assert_eq!(en.task_detail_title(), "Task");
        assert_eq!(es.task_detail_title(), "Tarea");
        assert_eq!(en.complete_task(), "Complete");
        assert_eq!(es.reopen_task(), "Reabrir");
        assert_eq!(en.close(), "Close");
        assert_eq!(es.task_status_archived(), "Archivada");
    }

    #[test]
    fn short_dates_are_localized_and_hide_the_current_year() {
        let en = Strings::new(Language::En);
        let es = Strings::new(Language::Es);
        assert_eq!(en.short_date("2026-12-28", "2026-12-01"), "Dec 28");
        assert_eq!(es.short_date("2026-12-28", "2026-12-01"), "28 dic");
        assert_eq!(en.short_date("2027-01-05", "2026-12-01"), "Jan 5 2027");
        assert_eq!(es.short_date("2027-01-05", "2026-12-01"), "5 ene 2027");
        assert_eq!(es.short_date("mañana", "2026-12-01"), "mañana");
    }

    #[test]
    fn agenda_summary_agrees_in_number() {
        let en = Strings::new(Language::En);
        let es = Strings::new(Language::Es);
        assert_eq!(es.summary_overdue(1), "1 vencida");
        assert_eq!(es.summary_overdue(2), "2 vencidas");
        assert_eq!(es.summary_upcoming(1), "1 próxima");
        assert_eq!(es.summary_citas_today(1), "1 cita hoy");
        assert_eq!(en.summary_citas_today(2), "2 appointments today");
        assert_eq!(en.summary_unscheduled(3), "3 without a date");
    }

    #[test]
    fn recurrence_strings_are_localized_in_spanish_and_english() {
        let es = Strings::new(Language::Es);
        let en = Strings::new(Language::En);
        assert_eq!(es.recurrence_label(), "Recurrencia");
        assert_eq!(en.recurrence_label(), "Recurrence");
        assert_eq!(es.recurrence(Recurrence::None), "Ninguna");
        assert_eq!(en.recurrence(Recurrence::None), "None");
        assert_eq!(es.recurrence(Recurrence::Daily), "Diaria");
        assert_eq!(en.recurrence(Recurrence::Daily), "Daily");
        assert_eq!(es.recurrence(Recurrence::Weekdays), "Días laborables");
        assert_eq!(en.recurrence(Recurrence::Weekdays), "Weekdays");
        assert_eq!(es.recurrence(Recurrence::Weekly), "Semanal");
        assert_eq!(en.recurrence(Recurrence::Weekly), "Weekly");
        assert_eq!(es.recurrence(Recurrence::Monthly), "Mensual");
        assert_eq!(en.recurrence(Recurrence::Monthly), "Monthly");
        let fortnight = Recurrence::every(2, RecurrenceUnit::Weeks);
        assert_eq!(es.recurrence(fortnight), "Cada 2 semanas");
        assert_eq!(en.recurrence(fortnight), "Every 2 weeks");
    }

    #[test]
    fn reminder_times_are_readable() {
        let en = Strings::new(Language::En);
        let es = Strings::new(Language::Es);
        assert_eq!(es.reminder_option(None), "Ninguno");
        assert_eq!(es.reminder_option(Some(0)), "Al empezar");
        assert_eq!(es.reminder_option(Some(15)), "15 min antes");
        assert_eq!(en.reminder_option(Some(60)), "1 h before");
        assert_eq!(es.reminder_option(Some(1440)), "1 día antes");
        assert_eq!(es.reminder_starts(90), "Empieza en 1 h 30 min");
        assert_eq!(en.reminder_starts(0), "Starts now");
        assert_eq!(es.reminder_starts(-3), "Ya empezó");
        assert_eq!(es.reminder_tasks(2, 1), "Tareas: 2 para hoy · 1 vencida");
        assert_eq!(en.reminder_tasks(0, 3), "Tasks: 3 overdue");
    }

    #[test]
    fn cita_strings_are_localized_in_spanish_and_english() {
        let es = Strings::new(Language::Es);
        let en = Strings::new(Language::En);
        assert_eq!(es.citas_section(), "Citas");
        assert_eq!(en.citas_section(), "Appointments");
        assert_eq!(es.appointment_count(1), "1 cita");
        assert_eq!(es.appointment_count(3), "3 citas");
        assert_eq!(en.appointment_count(1), "1 appointment");
        assert_eq!(en.appointment_count(2), "2 appointments");
        assert_ne!(
            es.cita_error(CitaError::EndBeforeOrEqualStart),
            en.cita_error(CitaError::EndBeforeOrEqualStart)
        );
        assert_eq!(en.delete_appointment(), "Delete appointment");
        assert_eq!(es.delete_appointment(), "Eliminar cita");
        assert_eq!(
            en.delete_appointment_detail("Standup"),
            "The appointment Standup will be deleted."
        );
        assert_eq!(
            es.delete_appointment_detail("Standup"),
            "Se eliminará la cita Standup."
        );
    }
}
