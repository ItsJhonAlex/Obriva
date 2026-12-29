use taskflow_core::{
    AgendaBucket, AgendaScope, CitaError, CreateEntornoError, CreateProyectoError,
    CreateTareaError, DueFilter, DueStatus, KanbanColumn, KanbanColumnError, Priority, Recurrence,
    SubtareaError, UpdateTareaError,
};
use taskflow_ui::sidebar::SidebarPosition;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Language {
    En,
    Es,
    Ko,
}

impl Language {
    pub fn resolve(code: &str) -> Self {
        let normalized = code.trim().to_ascii_lowercase().replace('_', "-");
        if normalized == "system" {
            return Self::from_system();
        }
        if normalized == "es" || normalized.starts_with("es-") {
            Self::Es
        } else if normalized == "ko" || normalized.starts_with("ko-") {
            Self::Ko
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

    fn pick(self, en: &'static str, es: &'static str, ko: &'static str) -> &'static str {
        match self.language {
            Language::En => en,
            Language::Es => es,
            Language::Ko => ko,
        }
    }

    pub fn app_name(self) -> &'static str {
        "Obriva"
    }

    pub fn no_entorno(self) -> &'static str {
        self.pick("No space", "Sin entorno", "공간 없음")
    }

    pub fn entornos(self) -> &'static str {
        self.pick("Spaces", "Entornos", "공간")
    }

    pub fn proyectos(self) -> &'static str {
        self.pick("Projects", "Proyectos", "프로젝트")
    }

    pub fn checklist(self) -> &'static str {
        self.pick("Checklist", "Checklist", "체크리스트")
    }

    pub fn kanban(self) -> &'static str {
        self.pick("Kanban", "Kanban", "칸반")
    }

    pub fn empty_entornos(self) -> &'static str {
        self.pick(
            "There are no spaces yet.",
            "Aún no hay entornos.",
            "아직 공간이 없습니다.",
        )
    }

    pub fn new_entorno(self) -> &'static str {
        self.pick("New space", "Nuevo entorno", "새 공간")
    }

    pub fn entorno_name(self) -> &'static str {
        self.pick("Space name", "Nombre del entorno", "공간 이름")
    }

    pub fn create_entorno(self) -> &'static str {
        self.pick("Create space", "Crear entorno", "공간 만들기")
    }

    pub fn proyecto_name(self) -> &'static str {
        self.pick("Project name", "Nombre del proyecto", "프로젝트 이름")
    }

    pub fn create_proyecto(self) -> &'static str {
        self.pick("Create project", "Crear proyecto", "프로젝트 만들기")
    }

    pub fn tarea_title(self) -> &'static str {
        self.pick("Task title", "Título de la tarea", "작업 제목")
    }

    pub fn create_tarea(self) -> &'static str {
        self.pick("Create task", "Crear tarea", "작업 만들기")
    }

    pub fn edit(self) -> &'static str {
        self.pick("Edit", "Editar", "편집")
    }

    pub fn archive_proyecto(self) -> &'static str {
        self.pick("Archive", "Archivar", "보관")
    }

    pub fn unarchive_proyecto(self) -> &'static str {
        self.pick("Unarchive", "Restaurar", "보관 해제")
    }

    pub fn archived_proyecto(self) -> &'static str {
        self.pick("Archived project", "Proyecto archivado", "보관된 프로젝트")
    }

    pub fn archived_section(self, count: usize) -> String {
        match self.language {
            Language::En => format!("Archived ({count})"),
            Language::Ko => format!("보관됨 ({count})"),
            Language::Es => format!("Archivados ({count})"),
        }
    }

    pub fn move_task_up(self) -> &'static str {
        self.pick("Move up", "Subir", "위로 이동")
    }

    pub fn move_task_down(self) -> &'static str {
        self.pick("Move down", "Bajar", "아래로 이동")
    }

    pub fn delete(self) -> &'static str {
        self.pick("Delete", "Eliminar", "삭제")
    }

    pub fn cancel(self) -> &'static str {
        self.pick("Cancel", "Cancelar", "취소")
    }

    pub fn collapse(self) -> &'static str {
        self.pick("Collapse", "Contraer", "접기")
    }

    pub fn expand(self) -> &'static str {
        self.pick("Expand", "Extender", "펼치기")
    }

    pub fn side(self) -> &'static str {
        self.pick("Side", "Lado", "위치")
    }

    pub fn delete_entorno(self) -> &'static str {
        self.pick("Delete space", "Eliminar entorno", "공간 삭제")
    }

    pub fn delete_appointment(self) -> &'static str {
        self.pick("Delete appointment", "Eliminar cita", "일정 삭제")
    }

    pub fn delete_appointment_detail(self, name: &str) -> String {
        match self.language {
            Language::En => format!("The appointment {name} will be deleted."),
            Language::Ko => format!("일정 {name}을(를) 삭제합니다."),
            Language::Es => format!("Se eliminará la cita {name}."),
        }
    }

    pub fn empty_proyecto_tareas(self) -> &'static str {
        self.pick(
            "This project has no tasks yet.",
            "Este proyecto todavía no tiene tareas.",
            "이 프로젝트에는 아직 작업이 없습니다.",
        )
    }

    pub fn empty_kanban_column(self) -> &'static str {
        self.pick("No tasks", "Sin tareas", "작업 없음")
    }

    pub fn empty_entorno_proyectos(self) -> &'static str {
        self.pick(
            "This space has no projects yet.",
            "Este entorno todavía no tiene proyectos.",
            "이 공간에는 아직 프로젝트가 없습니다.",
        )
    }

    pub fn select_proyecto(self) -> &'static str {
        self.pick(
            "Select a project in this space.",
            "Selecciona un proyecto de este entorno.",
            "이 공간에서 프로젝트를 선택하세요.",
        )
    }

    pub fn start_hint(self) -> &'static str {
        self.pick(
            "Create a space such as Personal, Work, or Couple to get started.",
            "Crea un entorno como Personal, Trabajo o Pareja para empezar.",
            "개인, 업무, 커플 등의 공간을 만들어 시작하세요.",
        )
    }

    pub fn select_or_create_entorno(self) -> &'static str {
        self.pick(
            "Select or create a space to see its projects.",
            "Selecciona o crea un entorno para ver sus proyectos.",
            "공간을 선택하거나 만들어 프로젝트를 확인하세요.",
        )
    }

    pub fn proyectos_will_appear(self) -> &'static str {
        self.pick(
            "Projects in this space will appear here.",
            "Los proyectos de este entorno aparecerán aquí.",
            "이 공간의 프로젝트가 여기에 표시됩니다.",
        )
    }

    pub fn select_entorno_for_proyecto(self) -> &'static str {
        self.pick(
            "Select a space to create a project.",
            "Selecciona un entorno para crear un proyecto.",
            "프로젝트를 만들 공간을 선택하세요.",
        )
    }

    pub fn select_proyecto_for_tarea(self) -> &'static str {
        self.pick(
            "Select a project to create a task.",
            "Selecciona un proyecto para crear una tarea.",
            "작업을 만들 프로젝트를 선택하세요.",
        )
    }

    pub fn persist_load_failed(self) -> &'static str {
        self.pick(
            "Saved data could not be loaded. Started empty.",
            "No se pudieron cargar los datos guardados. Se inició vacío.",
            "저장된 데이터를 불러오지 못했습니다. 빈 상태로 시작했습니다.",
        )
    }

    pub fn persist_save_failed(self) -> &'static str {
        self.pick(
            "Changes could not be saved.",
            "No se pudieron guardar los cambios.",
            "변경 사항을 저장하지 못했습니다.",
        )
    }

    pub fn delete_entorno_detail(self, name: &str, proyecto_count: usize) -> String {
        match (self.language, proyecto_count) {
            (Language::En, 0) => format!("The space {name} will be deleted."),
            (Language::Ko, 0) => format!("공간 {name}을(를) 삭제합니다."),
            (Language::En, 1) => format!("The space {name} and its project will be deleted."),
            (Language::Ko, 1) => format!("공간 {name}과(와) 해당 프로젝트를 삭제합니다."),
            (Language::En, count) => {
                format!("The space {name} and its {count} projects will be deleted.")
            }
            (Language::Ko, count) => {
                format!("공간 {name}과(와) 해당 프로젝트 {count}개를 삭제합니다.")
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
            (Language::Ko, KanbanColumn::Todo) => "할 일로 이동",
            (Language::En, KanbanColumn::Doing) => "Move to Doing",
            (Language::Ko, KanbanColumn::Doing) => "진행 중으로 이동",
            (Language::En, KanbanColumn::Done) => "Move to Done",
            (Language::Ko, KanbanColumn::Done) => "완료로 이동",
            (Language::Es, KanbanColumn::Todo) => "Mover a Pendiente",
            (Language::Es, KanbanColumn::Doing) => "Mover a En curso",
            (Language::Es, KanbanColumn::Done) => "Mover a Hecho",
        }
    }

    pub fn search_placeholder(self) -> &'static str {
        self.pick(
            "Search tasks... (Ctrl+K)",
            "Buscar tareas... (Ctrl+K)",
            "작업 검색... (Ctrl+K)",
        )
    }

    pub fn clear_filters(self) -> &'static str {
        self.pick("Clear", "Limpiar", "지우기")
    }

    pub fn any_priority(self) -> &'static str {
        self.pick("Any priority", "Cualquier prioridad", "모든 우선순위")
    }

    pub fn any_tag(self) -> &'static str {
        self.pick("Any tag", "Cualquier etiqueta", "모든 태그")
    }

    pub fn no_matching_tasks(self) -> &'static str {
        self.pick(
            "No tasks match the current search or filters.",
            "Ninguna tarea coincide con la búsqueda o filtros actuales.",
            "검색 조건 또는 필터와 일치하는 작업이 없습니다.",
        )
    }

    pub fn edit_task(self) -> &'static str {
        self.pick("Edit task", "Editar tarea", "작업 편집")
    }

    pub fn save(self) -> &'static str {
        self.pick("Save", "Guardar", "저장")
    }

    pub fn priority_label(self) -> &'static str {
        self.pick("Priority", "Prioridad", "우선순위")
    }

    pub fn priority(self, priority: Priority) -> &'static str {
        match priority {
            Priority::None => self.pick("None", "Ninguna", "없음"),
            Priority::Low => self.pick("Low", "Baja", "낮음"),
            Priority::Medium => self.pick("Medium", "Media", "보통"),
            Priority::High => self.pick("High", "Alta", "높음"),
            Priority::Urgent => self.pick("Urgent", "Urgente", "긴급"),
        }
    }

    pub fn due_date_label(self) -> &'static str {
        self.pick("Due date", "Fecha límite", "마감일")
    }

    pub fn due_date_placeholder(self) -> &'static str {
        self.pick("YYYY-MM-DD", "AAAA-MM-DD", "YYYY-MM-DD")
    }

    pub fn today(self) -> &'static str {
        self.pick("Today", "Hoy", "오늘")
    }

    pub fn tomorrow(self) -> &'static str {
        self.pick("Tomorrow", "Mañana", "내일")
    }

    pub fn due_filter(self, filter: DueFilter) -> &'static str {
        match filter {
            DueFilter::All => self.pick("Any date", "Cualquier fecha", "모든 날짜"),
            DueFilter::Overdue => self.pick("Overdue", "Vencidas", "기한 초과"),
            DueFilter::Today => self.pick("Today", "Hoy", "오늘"),
            DueFilter::Upcoming => self.pick("Upcoming", "Próximas", "예정"),
            DueFilter::HasDueDate => self.pick("With date", "Con fecha", "날짜 지정됨"),
        }
    }

    pub fn due_status_short(self, status: DueStatus) -> &'static str {
        match status {
            DueStatus::Overdue => self.pick("Overdue", "Vencida", "기한 초과"),
            DueStatus::Today => self.pick("Today", "Hoy", "오늘"),
            DueStatus::Upcoming | DueStatus::None => "",
        }
    }

    pub fn tags_label(self) -> &'static str {
        self.pick("Tags", "Etiquetas", "태그")
    }

    pub fn tag_placeholder(self) -> &'static str {
        self.pick(
            "Add tag and press Enter",
            "Agregar etiqueta y presionar Enter",
            "태그를 추가하고 Enter 키를 누르세요",
        )
    }

    pub fn notes_label(self) -> &'static str {
        self.pick("Notes", "Notas", "메모")
    }

    pub fn notes_placeholder(self) -> &'static str {
        self.pick(
            "Add notes or details...",
            "Agrega notas o detalles...",
            "메모 또는 세부 정보 추가...",
        )
    }

    pub fn has_notes_badge(self) -> &'static str {
        self.pick("Notes", "Notas", "메모")
    }

    pub fn calendar_nav(self) -> &'static str {
        self.pick("Calendar", "Calendario", "캘린더")
    }

    /// Localized "Month Year" title, e.g. "December 2026" / "Diciembre 2026".
    pub fn calendar_month_title(self, year: i32, month: u8) -> String {
        let name = match month {
            1 => self.pick("January", "Enero", "1월"),
            2 => self.pick("February", "Febrero", "2월"),
            3 => self.pick("March", "Marzo", "3월"),
            4 => self.pick("April", "Abril", "4월"),
            5 => self.pick("May", "Mayo", "5월"),
            6 => self.pick("June", "Junio", "6월"),
            7 => self.pick("July", "Julio", "7월"),
            8 => self.pick("August", "Agosto", "8월"),
            9 => self.pick("September", "Septiembre", "9월"),
            10 => self.pick("October", "Octubre", "10월"),
            11 => self.pick("November", "Noviembre", "11월"),
            _ => self.pick("December", "Diciembre", "12월"),
        };
        if self.language == Language::Ko {
            format!("{year}년 {name}")
        } else {
            format!("{name} {year}")
        }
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
            Language::Ko => format!("{month}월 {day}일"),
        };
        if taskflow_core::parse_iso_date(today).is_some_and(|(current, _, _)| current == year) {
            date
        } else {
            if self.language == Language::Ko {
                format!("{year}년 {date}")
            } else {
                format!("{date} {year}")
            }
        }
    }

    /// Weekday headers, Monday first.
    pub fn calendar_weekdays(self) -> [&'static str; 7] {
        match self.language {
            Language::En => ["M", "T", "W", "T", "F", "S", "S"],
            Language::Es => ["L", "M", "X", "J", "V", "S", "D"],
            Language::Ko => ["월", "화", "수", "목", "금", "토", "일"],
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
            0 => self.pick("Monday", "Lunes", "월요일"),
            1 => self.pick("Tuesday", "Martes", "화요일"),
            2 => self.pick("Wednesday", "Miércoles", "수요일"),
            3 => self.pick("Thursday", "Jueves", "목요일"),
            4 => self.pick("Friday", "Viernes", "금요일"),
            5 => self.pick("Saturday", "Sábado", "토요일"),
            _ => self.pick("Sunday", "Domingo", "일요일"),
        };
        match self.language {
            Language::Ko => format!("{year}년 {month}월 {day}일 {weekday_name}"),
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
            (Language::Ko, 1) => "작업 1개".to_owned(),
            (Language::En, n) => format!("{n} tasks"),
            (Language::Ko, n) => format!("작업 {n}개"),
            (Language::Es, 1) => "1 tarea".to_owned(),
            (Language::Es, n) => format!("{n} tareas"),
        }
    }

    pub fn calendar_empty_day(self) -> &'static str {
        self.pick(
            "No tasks due on this day.",
            "No hay tareas para este día.",
            "이 날짜에 마감하는 작업이 없습니다.",
        )
    }

    pub fn calendar_quick_add_placeholder(self) -> &'static str {
        self.pick(
            "Add a task for this day",
            "Agrega una tarea para este día",
            "이 날짜의 작업 추가",
        )
    }

    pub fn calendar_quick_add(self) -> &'static str {
        self.pick("Add", "Agregar", "추가")
    }

    pub fn shortcut_calendar(self) -> &'static str {
        self.pick(
            "Open or close the Calendar",
            "Abrir o cerrar el Calendario",
            "캘린더 열기 또는 닫기",
        )
    }

    pub fn agenda_nav(self) -> &'static str {
        self.pick("Today / Agenda", "Hoy / Agenda", "오늘 / 일정")
    }

    // Pieces of the Agenda summary, e.g. "2 vencidas · 3 para hoy".

    pub fn summary_overdue(self, count: usize) -> String {
        match (self.language, count) {
            (Language::En, n) => format!("{n} overdue"),
            (Language::Ko, n) => format!("기한 초과 {n}개"),
            (Language::Es, 1) => "1 vencida".to_owned(),
            (Language::Es, n) => format!("{n} vencidas"),
        }
    }

    pub fn summary_today(self, count: usize) -> String {
        match self.language {
            Language::En => format!("{count} due today"),
            Language::Ko => format!("오늘 마감 {count}개"),
            Language::Es => format!("{count} para hoy"),
        }
    }

    pub fn summary_citas_today(self, count: usize) -> String {
        if self.language == Language::Ko {
            return format!("오늘 일정 {count}개");
        }
        format!(
            "{} {}",
            self.appointment_count(count),
            self.pick("today", "hoy", "오늘")
        )
    }

    pub fn summary_upcoming(self, count: usize) -> String {
        match (self.language, count) {
            (Language::En, n) => format!("{n} upcoming"),
            (Language::Ko, n) => format!("예정 {n}개"),
            (Language::Es, 1) => "1 próxima".to_owned(),
            (Language::Es, n) => format!("{n} próximas"),
        }
    }

    pub fn summary_unscheduled(self, count: usize) -> String {
        match self.language {
            Language::En => format!("{count} without a date"),
            Language::Ko => format!("날짜 미지정 {count}개"),
            Language::Es => format!("{count} sin fecha"),
        }
    }

    pub fn summary_clear(self) -> &'static str {
        self.pick("Nothing pending", "Nada pendiente", "대기 중인 작업 없음")
    }

    pub fn agenda_scope(self, scope: AgendaScope) -> &'static str {
        match scope {
            AgendaScope::AllUpcoming => {
                self.pick("All upcoming", "Todas las próximas", "모든 예정 작업")
            }
            AgendaScope::TodayAndOverdue => {
                self.pick("Today & overdue", "Hoy y vencidas", "오늘 및 기한 초과")
            }
            AgendaScope::Next7Days => self.pick("Next 7 days", "Próximos 7 días", "다음 7일"),
            AgendaScope::Unscheduled => self.pick("Unscheduled", "Sin fecha", "날짜 미지정"),
        }
    }

    pub fn agenda_bucket(self, bucket: AgendaBucket) -> &'static str {
        match bucket {
            AgendaBucket::Overdue => self.pick("Overdue", "Vencidas", "기한 초과"),
            AgendaBucket::Today => self.pick("Today", "Hoy", "오늘"),
            AgendaBucket::Tomorrow => self.pick("Tomorrow", "Mañana", "내일"),
            AgendaBucket::ThisWeek => self.pick("This week", "Esta semana", "이번 주"),
            AgendaBucket::Later => self.pick("Later", "Más adelante", "나중에"),
            AgendaBucket::Unscheduled => self.pick("Unscheduled", "Sin fecha", "날짜 미지정"),
        }
    }

    pub fn agenda_show_completed(self) -> &'static str {
        self.pick("Show completed", "Mostrar completadas", "완료된 작업 표시")
    }

    pub fn agenda_hide_completed(self) -> &'static str {
        self.pick(
            "Hide completed",
            "Ocultar completadas",
            "완료된 작업 숨기기",
        )
    }

    pub fn agenda_quick_add_placeholder(self) -> &'static str {
        self.pick(
            "Add a task for today and press Enter",
            "Agrega una tarea para hoy y presiona Enter",
            "오늘의 작업을 추가하고 Enter 키를 누르세요",
        )
    }

    pub fn agenda_quick_add(self) -> &'static str {
        self.pick("Add for today", "Agregar para hoy", "오늘 작업 추가")
    }

    pub fn agenda_add_to(self) -> &'static str {
        self.pick("Add to", "Agregar a", "추가 위치")
    }

    pub fn agenda_no_projects(self) -> &'static str {
        self.pick(
            "Create a project first to add tasks.",
            "Crea primero un proyecto para agregar tareas.",
            "작업을 추가하려면 먼저 프로젝트를 만드세요.",
        )
    }

    pub fn agenda_empty(self) -> &'static str {
        self.pick(
            "Nothing scheduled here. Enjoy the clear agenda!",
            "No hay nada programado aquí. ¡Agenda despejada!",
            "여기에 예정된 작업이 없습니다. 여유로운 일정을 즐기세요!",
        )
    }

    pub fn settings_nav(self) -> &'static str {
        self.pick("Settings", "Configuración", "설정")
    }

    pub fn settings_title(self) -> &'static str {
        self.pick("Settings", "Configuración", "설정")
    }

    pub fn settings_general(self) -> &'static str {
        self.pick(
            "General & appearance",
            "General y apariencia",
            "일반 및 모양",
        )
    }

    pub fn settings_language(self) -> &'static str {
        self.pick("Language", "Idioma", "언어")
    }

    pub fn settings_language_option(
        self,
        option: crate::settings::LanguageSetting,
    ) -> &'static str {
        match option {
            crate::settings::LanguageSetting::FollowLook => {
                self.pick("Automatic", "Automático", "자동")
            }
            crate::settings::LanguageSetting::English => "English",
            crate::settings::LanguageSetting::Spanish => "Español",
            crate::settings::LanguageSetting::Korean => "한국어",
        }
    }

    pub fn settings_theme(self) -> &'static str {
        self.pick("Theme", "Tema", "테마")
    }

    pub fn settings_theme_option(self, option: crate::settings::ThemeSettingPref) -> &'static str {
        match option {
            crate::settings::ThemeSettingPref::FollowLook => {
                self.pick("Automatic", "Automático", "자동")
            }
            crate::settings::ThemeSettingPref::Light => self.pick("Light", "Claro", "라이트"),
            crate::settings::ThemeSettingPref::Dark => self.pick("Dark", "Oscuro", "다크"),
        }
    }

    pub fn settings_look_active_note(self) -> &'static str {
        self.pick("A look.json (rustyfiles look) is active. \"Automatic\" uses it; the other options override it.", "Hay un look.json (look de rustyfiles) activo. \"Automático\" lo usa; las otras opciones lo reemplazan.", "look.json(RustyFiles 모양 설정)이 활성화되어 있습니다. \"자동\"은 이 설정을 사용하고, 다른 옵션은 이 설정을 재정의합니다.")
    }

    pub fn settings_startup_view(self) -> &'static str {
        self.pick("Startup view", "Vista al iniciar", "시작 화면")
    }

    pub fn settings_startup_option(self, option: crate::settings::StartupView) -> &'static str {
        match option {
            crate::settings::StartupView::LastProject => self.pick(
                "Last opened project",
                "Último proyecto abierto",
                "마지막으로 연 프로젝트",
            ),
            crate::settings::StartupView::Agenda => {
                self.pick("Today / Agenda", "Hoy / Agenda", "오늘 / 일정")
            }
            crate::settings::StartupView::Calendar => self.pick("Calendar", "Calendario", "캘린더"),
        }
    }

    pub fn settings_tasks(self) -> &'static str {
        self.pick("Tasks & agenda", "Tareas y agenda", "작업 및 일정")
    }

    pub fn settings_default_board(self) -> &'static str {
        self.pick(
            "Default board for new projects",
            "Tablero predeterminado para proyectos nuevos",
            "새 프로젝트의 기본 보드",
        )
    }

    pub fn settings_default_priority(self) -> &'static str {
        self.pick(
            "Default priority for new tasks",
            "Prioridad predeterminada para tareas nuevas",
            "새 작업의 기본 우선순위",
        )
    }

    pub fn settings_agenda_completed(self) -> &'static str {
        self.pick(
            "Show completed tasks in Agenda by default",
            "Mostrar tareas completadas en la Agenda por defecto",
            "일정에서 완료된 작업을 기본적으로 표시",
        )
    }

    pub fn settings_on(self) -> &'static str {
        self.pick("On", "Activado", "켜기")
    }

    pub fn settings_off(self) -> &'static str {
        self.pick("Off", "Desactivado", "끄기")
    }

    pub fn settings_data(self) -> &'static str {
        self.pick(
            "Data & backups",
            "Datos y copias de seguridad",
            "데이터 및 백업",
        )
    }

    pub fn settings_open_tasks(self) -> &'static str {
        self.pick("Open tasks", "Tareas abiertas", "미완료 작업")
    }

    pub fn settings_completed_tasks(self) -> &'static str {
        self.pick("Completed tasks", "Tareas completadas", "완료된 작업")
    }

    pub fn settings_database(self) -> &'static str {
        self.pick("Database", "Base de datos", "데이터베이스")
    }

    pub fn settings_open_folder(self) -> &'static str {
        self.pick("Open folder", "Abrir carpeta", "폴더 열기")
    }

    pub fn settings_create_backup(self) -> &'static str {
        self.pick("Create JSON backup", "Crear copia JSON", "JSON 백업 만들기")
    }

    pub fn settings_backup_saved(self, file: &str) -> String {
        match self.language {
            Language::En => format!("Backup saved: {file}"),
            Language::Ko => format!("백업 저장됨: {file}"),
            Language::Es => format!("Copia de seguridad guardada: {file}"),
        }
    }

    pub fn settings_backup_failed(self) -> &'static str {
        self.pick(
            "The backup could not be created.",
            "No se pudo crear la copia de seguridad.",
            "백업을 만들지 못했습니다.",
        )
    }

    pub fn settings_open_folder_failed(self) -> &'static str {
        self.pick(
            "The data folder could not be opened.",
            "No se pudo abrir la carpeta de datos.",
            "데이터 폴더를 열지 못했습니다.",
        )
    }

    pub fn settings_save_failed(self) -> &'static str {
        self.pick(
            "Settings could not be saved.",
            "No se pudo guardar la configuración.",
            "설정을 저장하지 못했습니다.",
        )
    }

    pub fn settings_shortcuts(self) -> &'static str {
        self.pick("Keyboard shortcuts", "Atajos de teclado", "키보드 단축키")
    }

    pub fn shortcut_search(self) -> &'static str {
        self.pick(
            "Search and filter tasks",
            "Buscar y filtrar tareas",
            "작업 검색 및 필터링",
        )
    }

    pub fn shortcut_agenda(self) -> &'static str {
        self.pick(
            "Open Today / Agenda",
            "Abrir Hoy / Agenda",
            "오늘 / 일정 열기",
        )
    }

    pub fn shortcut_settings(self) -> &'static str {
        self.pick("Open Settings", "Abrir Configuración", "설정 열기")
    }

    pub fn shortcut_sidebar(self) -> &'static str {
        self.pick(
            "Collapse or expand the sidebar",
            "Contraer o extender la barra lateral",
            "사이드바 접기 또는 펼치기",
        )
    }

    pub fn shortcut_sidebar_position(self) -> &'static str {
        self.pick(
            "Move the sidebar to that side",
            "Mover la barra lateral a ese lado",
            "사이드바를 해당 위치로 이동",
        )
    }

    pub fn shortcut_escape(self) -> &'static str {
        self.pick(
            "Close dialogs and menus, clear filters, leave Settings",
            "Cerrar diálogos y menús, limpiar filtros, salir de Configuración",
            "대화 상자 및 메뉴 닫기, 필터 지우기, 설정 나가기",
        )
    }

    pub fn shortcut_enter(self) -> &'static str {
        self.pick(
            "Confirm the current input",
            "Confirmar la entrada actual",
            "현재 입력 확정",
        )
    }

    pub fn settings_backups_found(self) -> &'static str {
        self.pick("Saved backups", "Copias guardadas", "저장된 백업")
    }

    pub fn settings_refresh_backups(self) -> &'static str {
        self.pick("Refresh", "Actualizar", "새로 고침")
    }

    pub fn settings_no_backups(self) -> &'static str {
        self.pick(
            "No backups in the backups folder yet.",
            "Todavía no hay copias en la carpeta de respaldos.",
            "백업 폴더에 아직 백업이 없습니다.",
        )
    }

    pub fn settings_restore(self) -> &'static str {
        self.pick("Restore", "Restaurar", "복원")
    }

    pub fn settings_restore_question(self) -> &'static str {
        self.pick(
            "Replace current data with this backup?",
            "¿Reemplazar los datos actuales con esta copia?",
            "현재 데이터를 이 백업으로 교체하시겠습니까?",
        )
    }

    pub fn settings_confirm_restore(self) -> &'static str {
        self.pick("Confirm restore", "Confirmar restauración", "복원 확인")
    }

    pub fn settings_cancel_restore(self) -> &'static str {
        self.pick("Cancel", "Cancelar", "취소")
    }

    pub fn settings_import_path_label(self) -> &'static str {
        self.pick(
            "Import a backup from any folder",
            "Importar una copia desde cualquier carpeta",
            "다른 폴더에서 백업 가져오기",
        )
    }

    pub fn settings_import_path_placeholder(self) -> &'static str {
        self.pick(
            "Full path to a .json backup",
            "Ruta completa a una copia .json",
            ".json 백업의 전체 경로",
        )
    }

    pub fn settings_import_from_path(self) -> &'static str {
        self.pick(
            "Import from path",
            "Importar desde ruta",
            "경로에서 가져오기",
        )
    }

    pub fn settings_import_hint(self) -> &'static str {
        self.pick("Before restoring, Obriva saves the current data as a safety backup. You can also undo the restore with Ctrl+Z.", "Antes de restaurar, Obriva guarda los datos actuales como copia de seguridad. También puedes deshacer la restauración con Ctrl+Z.", "복원하기 전에 Obriva가 현재 데이터를 안전 백업으로 저장합니다. Ctrl+Z로 복원을 실행 취소할 수도 있습니다.")
    }

    pub fn settings_import_restored(self, file: &str, safety_backup: &str) -> String {
        match self.language {
            Language::En => format!(
                "Restored {file}. Previous data saved as {safety_backup}. Press Ctrl+Z to undo."
            ),
            Language::Ko => format!(
                "{file} 복원 완료. 이전 데이터를 {safety_backup}에 저장했습니다. 실행 취소하려면 Ctrl+Z를 누르세요."
            ),
            Language::Es => format!(
                "Se restauró {file}. Los datos anteriores se guardaron como {safety_backup}. Presiona Ctrl+Z para deshacer."
            ),
        }
    }

    fn korean_backup_field_error(error: &crate::settings::BackupFieldError) -> String {
        use crate::settings::BackupFieldReason as R;
        let key = error.field.as_deref().unwrap_or("");
        let reason = match error.reason {
            R::MissingOrInvalid => format!("\"{key}\" 필드가 없거나 올바르지 않습니다"),
            R::Text => format!("\"{key}\" 필드는 텍스트여야 합니다"),
            R::Boolean => format!("\"{key}\" 필드는 true 또는 false여야 합니다"),
            R::Array => format!("\"{key}\" 필드는 배열이어야 합니다"),
            R::Object => "객체가 필요합니다".to_owned(),
            R::Number => format!("\"{key}\" 필드는 숫자여야 합니다"),
            R::DateFormat => format!("\"{key}\" 필드는 YYYY-MM-DD 형식이어야 합니다"),
            R::TextList => format!("\"{key}\" 필드는 텍스트 목록이어야 합니다"),
            R::List => format!("\"{key}\" 필드는 목록이어야 합니다"),
            R::NonEmpty => format!("\"{key}\" 필드는 비워 둘 수 없습니다"),
            R::Invalid => format!("\"{key}\" 필드가 올바르지 않습니다"),
            R::EndAfterStart => "\"end_time\"은 \"start_time\"보다 늦어야 합니다".to_owned(),
        };
        match &error.context {
            Some(context) => format!("{context}: {reason}"),
            None => reason,
        }
    }

    fn korean_backup_kind(kind: &str) -> &str {
        match kind {
            "space" => "공간",
            "project" => "프로젝트",
            "column" => "열",
            "task" => "작업",
            "subtask" => "하위 작업",
            "appointment" => "일정",
            _ => kind,
        }
    }

    pub fn settings_import_failed(self, error: &crate::settings::BackupImportError) -> String {
        use crate::settings::BackupImportError as E;
        let detail = match (self.language, error) {
            (Language::En, E::ReadFailed(_)) => "the file could not be read".to_owned(),
            (Language::Ko, E::ReadFailed(_)) => "파일을 읽지 못했습니다".to_owned(),
            (Language::Es, E::ReadFailed(_)) => "no se pudo leer el archivo".to_owned(),
            (Language::En, E::InvalidJson(_)) => "the file is not valid JSON".to_owned(),
            (Language::Ko, E::InvalidJson(_)) => "올바른 JSON 파일이 아닙니다".to_owned(),
            (Language::Es, E::InvalidJson(_)) => "el archivo no es JSON válido".to_owned(),
            (Language::En, E::NotABackup) => "the file is not an Obriva backup".to_owned(),
            (Language::Ko, E::NotABackup) => "Obriva 백업 파일이 아닙니다".to_owned(),
            (Language::Es, E::NotABackup) => "el archivo no es una copia de Obriva".to_owned(),
            (Language::En, E::MissingArray(name)) => format!("the \"{name}\" list is missing"),
            (Language::Ko, E::MissingArray(name)) => format!("\"{name}\" 목록이 없습니다"),
            (Language::Es, E::MissingArray(name)) => format!("falta la lista \"{name}\""),
            (Language::En, E::InvalidField(detail)) => format!("invalid data ({detail})"),
            (Language::Ko, E::InvalidField(detail)) => {
                format!("잘못된 데이터({})", Self::korean_backup_field_error(detail))
            }
            (Language::Es, E::InvalidField(detail)) => format!("datos inválidos ({detail})"),
            (Language::En, E::DuplicateId { kind, id }) => {
                format!("duplicate {kind} id {id}")
            }
            (Language::Ko, E::DuplicateId { kind, id }) => {
                format!("{} ID {id} 중복", Self::korean_backup_kind(kind))
            }
            (Language::Es, E::DuplicateId { kind, id }) => {
                format!("id {id} duplicado ({kind})")
            }
            (Language::En, E::DanglingReference { kind, id, parent }) => {
                format!("{kind} {id} references missing item {parent}")
            }
            (Language::Ko, E::DanglingReference { kind, id, parent }) => {
                format!(
                    "{} {id}이(가) 존재하지 않는 항목 {parent}을(를) 참조합니다",
                    Self::korean_backup_kind(kind)
                )
            }
            (Language::Es, E::DanglingReference { kind, id, parent }) => {
                format!("{kind} {id} hace referencia al elemento inexistente {parent}")
            }
            (Language::En, E::SafetyBackupFailed(_)) => {
                "the safety backup could not be created, so nothing was changed".to_owned()
            }
            (Language::Ko, E::SafetyBackupFailed(_)) => {
                "안전 백업을 만들지 못해 아무것도 변경하지 않았습니다".to_owned()
            }
            (Language::Es, E::SafetyBackupFailed(_)) => {
                "no se pudo crear la copia de seguridad previa, así que no se cambió nada"
                    .to_owned()
            }
        };
        match self.language {
            Language::En => format!("The backup could not be imported: {detail}."),
            Language::Ko => format!("백업을 가져오지 못했습니다: {detail}."),
            Language::Es => format!("No se pudo importar la copia: {detail}."),
        }
    }

    pub fn settings_import_path_empty(self) -> &'static str {
        self.pick(
            "Enter the path of a .json backup first.",
            "Primero escribe la ruta de una copia .json.",
            "먼저 .json 백업의 경로를 입력하세요.",
        )
    }

    pub fn settings_history(self) -> &'static str {
        self.pick(
            "Undo & redo",
            "Deshacer y rehacer",
            "실행 취소 및 다시 실행",
        )
    }

    pub fn settings_history_hint(self) -> &'static str {
        self.pick("Undo or redo changes to spaces, projects, tasks and restored backups. While typing in a text field, Ctrl+Z is left to the text field.", "Deshaz o rehaz cambios en entornos, proyectos, tareas y copias restauradas. Mientras escribes en un campo de texto, Ctrl+Z se deja al campo.", "공간, 프로젝트, 작업 및 백업 복원의 변경 사항을 실행 취소하거나 다시 실행합니다. 텍스트 필드에 입력 중에는 Ctrl+Z가 해당 필드에 적용됩니다.")
    }

    pub fn undo(self) -> &'static str {
        self.pick("Undo", "Deshacer", "실행 취소")
    }

    pub fn redo(self) -> &'static str {
        self.pick("Redo", "Rehacer", "다시 실행")
    }

    pub fn shortcut_undo(self) -> &'static str {
        self.pick(
            "Undo the last change",
            "Deshacer el último cambio",
            "마지막 변경 사항 실행 취소",
        )
    }

    pub fn shortcut_redo(self) -> &'static str {
        self.pick(
            "Redo the last undone change",
            "Rehacer el último cambio deshecho",
            "마지막 실행 취소한 변경 사항 다시 실행",
        )
    }

    pub fn settings_about(self) -> &'static str {
        self.pick("About", "Acerca de", "정보")
    }

    pub fn settings_version(self) -> &'static str {
        self.pick("Version", "Versión", "버전")
    }

    pub fn settings_license(self) -> &'static str {
        self.pick("License", "Licencia", "라이선스")
    }

    pub fn settings_repository(self) -> &'static str {
        self.pick("Repository", "Repositorio", "저장소")
    }

    pub fn update_tarea_error(self, error: UpdateTareaError) -> &'static str {
        match error {
            UpdateTareaError::EmptyTitle => self.pick(
                "Task title cannot be empty.",
                "El título de la tarea no puede estar vacío.",
                "작업 제목은 비워 둘 수 없습니다.",
            ),
            UpdateTareaError::InvalidDueDate => self.pick(
                "Due date must use YYYY-MM-DD format.",
                "La fecha límite debe tener el formato AAAA-MM-DD.",
                "마감일은 YYYY-MM-DD 형식이어야 합니다.",
            ),
            UpdateTareaError::NotFound => self.pick(
                "That task no longer exists.",
                "Esa tarea ya no existe.",
                "해당 작업이 더 이상 존재하지 않습니다.",
            ),
        }
    }

    #[allow(dead_code)]
    pub fn kanban_column(self, column: KanbanColumn) -> &'static str {
        match (self.language, column) {
            (Language::En, KanbanColumn::Todo) => "To do",
            (Language::Ko, KanbanColumn::Todo) => "할 일",
            (Language::En, KanbanColumn::Doing) => "Doing",
            (Language::Ko, KanbanColumn::Doing) => "진행 중",
            (Language::En, KanbanColumn::Done) => "Done",
            (Language::Ko, KanbanColumn::Done) => "완료",
            (Language::Es, KanbanColumn::Todo) => "Pendiente",
            (Language::Es, KanbanColumn::Doing) => "En curso",
            (Language::Es, KanbanColumn::Done) => "Hecho",
        }
    }

    pub fn sidebar_position(self, position: SidebarPosition) -> &'static str {
        match (self.language, position) {
            (Language::En, SidebarPosition::Left) => "Left",
            (Language::Ko, SidebarPosition::Left) => "왼쪽",
            (Language::En, SidebarPosition::Right) => "Right",
            (Language::Ko, SidebarPosition::Right) => "오른쪽",
            (Language::En, SidebarPosition::Top) => "Top",
            (Language::Ko, SidebarPosition::Top) => "위",
            (Language::En, SidebarPosition::Bottom) => "Bottom",
            (Language::Ko, SidebarPosition::Bottom) => "아래",
            (Language::Es, SidebarPosition::Left) => "Izquierda",
            (Language::Es, SidebarPosition::Right) => "Derecha",
            (Language::Es, SidebarPosition::Top) => "Arriba",
            (Language::Es, SidebarPosition::Bottom) => "Abajo",
        }
    }

    pub fn create_entorno_error(self, error: CreateEntornoError) -> &'static str {
        match (self.language, error) {
            (Language::En, CreateEntornoError::EmptyName) => "The space name cannot be empty.",
            (Language::Ko, CreateEntornoError::EmptyName) => "공간 이름은 비워 둘 수 없습니다.",
            (Language::En, CreateEntornoError::DuplicateName) => {
                "A space with that name already exists."
            }
            (Language::Ko, CreateEntornoError::DuplicateName) => {
                "같은 이름의 공간이 이미 존재합니다."
            }
            (Language::En, CreateEntornoError::NotFound) => "That space no longer exists.",
            (Language::Ko, CreateEntornoError::NotFound) => {
                "해당 공간이 더 이상 존재하지 않습니다."
            }
            (Language::Es, _) => error.message(),
        }
    }

    pub fn create_proyecto_error(self, error: CreateProyectoError) -> &'static str {
        match (self.language, error) {
            (Language::En, CreateProyectoError::EmptyName) => "The project name cannot be empty.",
            (Language::Ko, CreateProyectoError::EmptyName) => {
                "프로젝트 이름은 비워 둘 수 없습니다."
            }
            (Language::En, CreateProyectoError::DuplicateName) => {
                "A project with that name already exists in this space."
            }
            (Language::Ko, CreateProyectoError::DuplicateName) => {
                "이 공간에 같은 이름의 프로젝트가 이미 존재합니다."
            }
            (Language::En, CreateProyectoError::EntornoNotFound) => "That space no longer exists.",
            (Language::Ko, CreateProyectoError::EntornoNotFound) => {
                "해당 공간이 더 이상 존재하지 않습니다."
            }
            (Language::En, CreateProyectoError::NotFound) => "That project no longer exists.",
            (Language::Ko, CreateProyectoError::NotFound) => {
                "해당 프로젝트가 더 이상 존재하지 않습니다."
            }
            (Language::Es, _) => error.message(),
        }
    }

    pub fn color_label(self) -> &'static str {
        match self.language {
            Language::En => "Color",
            Language::Ko => "색상",
            Language::Es => "Color",
        }
    }

    pub fn icon_label(self) -> &'static str {
        match self.language {
            Language::En => "Icon",
            Language::Ko => "아이콘",
            Language::Es => "Ícono",
        }
    }

    pub fn edit_entorno_title(self) -> &'static str {
        match self.language {
            Language::En => "Customize space",
            Language::Ko => "공간 사용자 지정",
            Language::Es => "Personalizar entorno",
        }
    }

    pub fn edit_proyecto_title(self) -> &'static str {
        match self.language {
            Language::En => "Customize project",
            Language::Ko => "프로젝트 사용자 지정",
            Language::Es => "Personalizar proyecto",
        }
    }

    pub fn add_column(self) -> &'static str {
        match self.language {
            Language::En => "+ Add column",
            Language::Ko => "+ 열 추가",
            Language::Es => "+ Nueva columna",
        }
    }

    pub fn column_name_placeholder(self) -> &'static str {
        match self.language {
            Language::En => "Column name",
            Language::Ko => "열 이름",
            Language::Es => "Nombre de columna",
        }
    }

    pub fn done_column_flag(self) -> &'static str {
        match self.language {
            Language::En => "Done column",
            Language::Ko => "완료 열",
            Language::Es => "Columna completada",
        }
    }

    pub fn rename_column(self) -> &'static str {
        match self.language {
            Language::En => "Rename column",
            Language::Ko => "열 이름 바꾸기",
            Language::Es => "Renombrar columna",
        }
    }

    pub fn move_column_left(self) -> &'static str {
        match self.language {
            Language::En => "Move left",
            Language::Ko => "왼쪽으로 이동",
            Language::Es => "Mover a la izquierda",
        }
    }

    pub fn move_column_right(self) -> &'static str {
        match self.language {
            Language::En => "Move right",
            Language::Ko => "오른쪽으로 이동",
            Language::Es => "Mover a la derecha",
        }
    }

    pub fn mark_done_column(self) -> &'static str {
        match self.language {
            Language::En => "Mark as Done column",
            Language::Ko => "완료 열로 지정",
            Language::Es => "Marcar como completada",
        }
    }

    pub fn unmark_done_column(self) -> &'static str {
        match self.language {
            Language::En => "Unmark Done column",
            Language::Ko => "완료 열 지정 해제",
            Language::Es => "Quitar marca completada",
        }
    }

    pub fn delete_column(self) -> &'static str {
        match self.language {
            Language::En => "Delete column",
            Language::Ko => "열 삭제",
            Language::Es => "Eliminar columna",
        }
    }

    pub fn add(self) -> &'static str {
        match self.language {
            Language::En => "Add",
            Language::Ko => "추가",
            Language::Es => "Añadir",
        }
    }

    pub fn display_column_name(self, name: &str) -> &str {
        match (self.language, name) {
            (Language::Es, "To do") => "Pendiente",
            (Language::Es, "Doing") => "En curso",
            (Language::Es, "Done") => "Hecho",
            (Language::Ko, "To do") => "할 일",
            (Language::Ko, "Doing") => "진행 중",
            (Language::Ko, "Done") => "완료",
            _ => name,
        }
    }

    pub fn move_to_column_name(self, name: &str) -> String {
        let display = self.display_column_name(name);
        match self.language {
            Language::En => format!("Move to {display}"),
            Language::Ko => format!("{display}(으)로 이동"),
            Language::Es => format!("Mover a {display}"),
        }
    }

    pub fn kanban_column_error(self, error: KanbanColumnError) -> &'static str {
        match (self.language, error) {
            (Language::En, KanbanColumnError::EmptyName) => "The column name cannot be empty.",
            (Language::Ko, KanbanColumnError::EmptyName) => "열 이름은 비워 둘 수 없습니다.",
            (Language::En, KanbanColumnError::DuplicateName) => {
                "A column with that name already exists in this project."
            }
            (Language::Ko, KanbanColumnError::DuplicateName) => {
                "이 프로젝트에 같은 이름의 열이 이미 존재합니다."
            }
            (Language::En, KanbanColumnError::ProyectoNotFound) => "That project no longer exists.",
            (Language::Ko, KanbanColumnError::ProyectoNotFound) => {
                "해당 프로젝트가 더 이상 존재하지 않습니다."
            }
            (Language::En, KanbanColumnError::NotFound) => "That column no longer exists.",
            (Language::Ko, KanbanColumnError::NotFound) => "해당 열이 더 이상 존재하지 않습니다.",
            (Language::En, KanbanColumnError::LastColumn) => {
                "A project must keep at least one column."
            }
            (Language::Ko, KanbanColumnError::LastColumn) => {
                "프로젝트에 열을 하나 이상 유지해야 합니다."
            }
            (Language::Es, _) => error.message(),
        }
    }

    pub fn subtasks_label(self) -> &'static str {
        match self.language {
            Language::En => "Subtasks",
            Language::Ko => "하위 작업",
            Language::Es => "Subtareas",
        }
    }

    pub fn subtask_placeholder(self) -> &'static str {
        match self.language {
            Language::En => "Add a subtask…",
            Language::Ko => "하위 작업 추가…",
            Language::Es => "Añadir subtarea…",
        }
    }

    pub fn subtask_error(self, error: SubtareaError) -> &'static str {
        match (self.language, error) {
            (Language::En, SubtareaError::EmptyTitle) => "The subtask title cannot be empty.",
            (Language::Ko, SubtareaError::EmptyTitle) => "하위 작업 제목은 비워 둘 수 없습니다.",
            (Language::En, SubtareaError::TareaNotFound) => "That task no longer exists.",
            (Language::Ko, SubtareaError::TareaNotFound) => {
                "해당 작업이 더 이상 존재하지 않습니다."
            }
            (Language::En, SubtareaError::NotFound) => "That subtask no longer exists.",
            (Language::Ko, SubtareaError::NotFound) => {
                "해당 하위 작업이 더 이상 존재하지 않습니다."
            }
            (Language::Es, _) => error.message(),
        }
    }

    pub fn create_tarea_error(self, error: CreateTareaError) -> &'static str {
        match (self.language, error) {
            (Language::En, CreateTareaError::EmptyTitle) => "The task title cannot be empty.",
            (Language::Ko, CreateTareaError::EmptyTitle) => "작업 제목은 비워 둘 수 없습니다.",
            (Language::En, CreateTareaError::ProyectoNotFound) => "That project no longer exists.",
            (Language::Ko, CreateTareaError::ProyectoNotFound) => {
                "해당 프로젝트가 더 이상 존재하지 않습니다."
            }
            (Language::En, CreateTareaError::NotFound) => "That task no longer exists.",
            (Language::Ko, CreateTareaError::NotFound) => "해당 작업이 더 이상 존재하지 않습니다.",
            (Language::Es, _) => error.message(),
        }
    }

    pub fn recurrence_label(self) -> &'static str {
        self.pick("Recurrence", "Recurrencia", "반복")
    }

    pub fn recurrence(self, recurrence: Recurrence) -> &'static str {
        match recurrence {
            Recurrence::None => self.pick("None", "Ninguna", "없음"),
            Recurrence::Daily => self.pick("Daily", "Diaria", "매일"),
            Recurrence::Weekdays => self.pick("Weekdays", "Días laborables", "평일"),
            Recurrence::Weekly => self.pick("Weekly", "Semanal", "매주"),
            Recurrence::Monthly => self.pick("Monthly", "Mensual", "매월"),
        }
    }

    pub fn citas_section(self) -> &'static str {
        match self.language {
            Language::Es => "Citas",
            Language::En => "Appointments",
            Language::Ko => "일정",
        }
    }

    pub fn new_appointment(self) -> &'static str {
        match self.language {
            Language::Es => "+ Nueva cita",
            Language::En => "+ New appointment",
            Language::Ko => "+ 새 일정",
        }
    }

    pub fn new_appointment_title(self) -> &'static str {
        match self.language {
            Language::Es => "Nueva cita",
            Language::En => "New appointment",
            Language::Ko => "새 일정",
        }
    }

    pub fn edit_appointment_title(self) -> &'static str {
        match self.language {
            Language::Es => "Editar cita",
            Language::En => "Edit appointment",
            Language::Ko => "일정 편집",
        }
    }

    pub fn appointment_title_placeholder(self) -> &'static str {
        match self.language {
            Language::Es => "Título de la cita",
            Language::En => "Appointment title",
            Language::Ko => "일정 제목",
        }
    }

    pub fn appointment_date_label(self) -> &'static str {
        match self.language {
            Language::Es => "Fecha",
            Language::En => "Date",
            Language::Ko => "날짜",
        }
    }

    pub fn appointment_start_label(self) -> &'static str {
        match self.language {
            Language::Es => "Inicio",
            Language::En => "Start",
            Language::Ko => "시작",
        }
    }

    pub fn appointment_end_label(self) -> &'static str {
        match self.language {
            Language::Es => "Fin",
            Language::En => "End",
            Language::Ko => "종료",
        }
    }

    pub fn appointment_location_label(self) -> &'static str {
        match self.language {
            Language::Es => "Ubicación (opcional)",
            Language::En => "Location (optional)",
            Language::Ko => "위치(선택 사항)",
        }
    }

    pub fn appointment_location_placeholder(self) -> &'static str {
        match self.language {
            Language::Es => "Sala, enlace o dirección",
            Language::En => "Room, link or address",
            Language::Ko => "회의실, 링크 또는 주소",
        }
    }

    pub fn appointment_space_label(self) -> &'static str {
        match self.language {
            Language::Es => "Entorno",
            Language::En => "Space",
            Language::Ko => "공간",
        }
    }

    pub fn appointment_project_label(self) -> &'static str {
        match self.language {
            Language::Es => "Proyecto (opcional)",
            Language::En => "Project (optional)",
            Language::Ko => "프로젝트(선택 사항)",
        }
    }

    pub fn appointment_no_project(self) -> &'static str {
        match self.language {
            Language::Es => "Sin proyecto",
            Language::En => "No project",
            Language::Ko => "프로젝트 없음",
        }
    }

    pub fn appointment_color_label(self) -> &'static str {
        match self.language {
            Language::Es => "Color",
            Language::En => "Color",
            Language::Ko => "색상",
        }
    }

    pub fn appointment_overlap_badge(self) -> &'static str {
        match self.language {
            Language::Es => "Solapada",
            Language::En => "Overlaps",
            Language::Ko => "겹침",
        }
    }

    pub fn appointment_count(self, count: usize) -> String {
        match (self.language, count) {
            (Language::Es, 1) => "1 cita".to_owned(),
            (Language::Es, n) => format!("{n} citas"),
            (Language::En, 1) => "1 appointment".to_owned(),
            (Language::Ko, 1) => "일정 1개".to_owned(),
            (Language::En, n) => format!("{n} appointments"),
            (Language::Ko, n) => format!("일정 {n}개"),
        }
    }

    pub fn cita_error(self, error: CitaError) -> &'static str {
        match (self.language, error) {
            (Language::En, CitaError::EmptyTitle) => "The appointment title cannot be empty.",
            (Language::Ko, CitaError::EmptyTitle) => "일정 제목은 비워 둘 수 없습니다.",
            (Language::En, CitaError::InvalidDate) => "Date must be a valid YYYY-MM-DD value.",
            (Language::Ko, CitaError::InvalidDate) => "날짜는 올바른 YYYY-MM-DD 형식이어야 합니다.",
            (Language::En, CitaError::InvalidStartTime) => {
                "Start time must be in HH:MM format (00:00–23:59)."
            }
            (Language::Ko, CitaError::InvalidStartTime) => {
                "시작 시간은 HH:MM 형식(00:00~23:59)이어야 합니다."
            }
            (Language::En, CitaError::InvalidEndTime) => {
                "End time must be in HH:MM format (00:00–23:59)."
            }
            (Language::Ko, CitaError::InvalidEndTime) => {
                "종료 시간은 HH:MM 형식(00:00~23:59)이어야 합니다."
            }
            (Language::En, CitaError::EndBeforeOrEqualStart) => {
                "End time must be after start time."
            }
            (Language::Ko, CitaError::EndBeforeOrEqualStart) => {
                "종료 시간은 시작 시간보다 늦어야 합니다."
            }
            (Language::En, CitaError::EntornoNotFound) => "That space no longer exists.",
            (Language::Ko, CitaError::EntornoNotFound) => "해당 공간이 더 이상 존재하지 않습니다.",
            (Language::En, CitaError::ProyectoNotFound) => "That project no longer exists.",
            (Language::Ko, CitaError::ProyectoNotFound) => {
                "해당 프로젝트가 더 이상 존재하지 않습니다."
            }
            (Language::En, CitaError::ProyectoEntornoMismatch) => {
                "The selected project does not belong to this space."
            }
            (Language::Ko, CitaError::ProyectoEntornoMismatch) => {
                "선택한 프로젝트가 이 공간에 속하지 않습니다."
            }
            (Language::En, CitaError::NotFound) => "That appointment no longer exists.",
            (Language::Ko, CitaError::NotFound) => "해당 일정이 더 이상 존재하지 않습니다.",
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
    fn korean_backup_validation_localizes_reasons_and_preserves_paths() {
        let ko = Strings::new(Language::Ko);
        let en = Strings::new(Language::En);
        let malformed = r#"{"entornos":[{"id":"wrong"}],"proyectos":[],"tareas":[]}"#;
        let error = crate::settings::parse_json_backup(malformed).unwrap_err();
        assert_eq!(
            ko.settings_import_failed(&error),
            "백업을 가져오지 못했습니다: 잘못된 데이터(entornos[0]: \"id\" 필드가 없거나 올바르지 않습니다)."
        );
        assert_eq!(
            en.settings_import_failed(&error),
            "The backup could not be imported: invalid data (entornos[0]: missing or invalid \"id\")."
        );
        let malformed = r#"{"entornos":[],"proyectos":[],"tareas":[],"citas":"wrong"}"#;
        let error = crate::settings::parse_json_backup(malformed).unwrap_err();
        assert!(
            ko.settings_import_failed(&error)
                .contains("\"citas\" 필드는 배열이어야 합니다")
        );

        let duplicate = crate::settings::BackupImportError::DuplicateId {
            kind: "space",
            id: 7,
        };
        assert!(
            ko.settings_import_failed(&duplicate)
                .contains("공간 ID 7 중복")
        );
        let dangling = crate::settings::BackupImportError::DanglingReference {
            kind: "appointment",
            id: 4,
            parent: 9,
        };
        assert!(ko.settings_import_failed(&dangling).contains("일정 4"));
    }

    #[test]
    fn every_backup_field_reason_from_real_json_has_a_korean_message() {
        use crate::settings::{BackupFieldReason as R, BackupImportError as E};
        use serde_json::{Value, json};

        let base = json!({
            "entornos": [{"id":1,"name":"Work"}],
            "proyectos": [{"id":2,"entorno_id":1,"name":"Project"}],
            "tareas": [{"id":3,"proyecto_id":2,"title":"Task"}],
            "kanban_columns": [{"id":5,"proyecto_id":2,"name":"Column"}],
            "citas": [{"id":4,"entorno_id":1,"title":"Meeting","date":"2026-12-29",
                       "start_time":"09:00","end_time":"10:00"}]
        });
        let mut cases = Vec::new();
        fn add(
            cases: &mut Vec<(Value, R, &'static str)>,
            base: &Value,
            path: &str,
            value: Value,
            reason: R,
            phrase: &'static str,
        ) {
            let mut malformed = base.clone();
            *malformed.pointer_mut(path).unwrap() = value;
            cases.push((malformed, reason, phrase));
        }
        add(
            &mut cases,
            &base,
            "/entornos/0/id",
            json!("wrong"),
            R::MissingOrInvalid,
            "필드가 없거나 올바르지 않습니다",
        );
        // Add optional fields first for pointer_mut to reach them.
        let mut malformed = base.clone();
        malformed["entornos"][0]["color"] = json!(42);
        cases.push((malformed, R::Text, "필드는 텍스트여야 합니다"));
        let mut malformed = base.clone();
        malformed["proyectos"][0]["archived"] = json!("yes");
        cases.push((malformed, R::Boolean, "필드는 true 또는 false여야 합니다"));
        add(
            &mut cases,
            &base,
            "/citas",
            json!("wrong"),
            R::Array,
            "배열이어야 합니다",
        );
        add(
            &mut cases,
            &base,
            "/entornos/0",
            json!(42),
            R::Object,
            "객체가 필요합니다",
        );
        let mut malformed = base.clone();
        malformed["kanban_columns"][0]["position"] = json!("wrong");
        cases.push((malformed, R::Number, "숫자여야 합니다"));
        let mut malformed = base.clone();
        malformed["tareas"][0]["due_date"] = json!("not-a-date");
        cases.push((malformed, R::DateFormat, "YYYY-MM-DD 형식이어야 합니다"));
        let mut malformed = base.clone();
        malformed["tareas"][0]["tags"] = json!([42]);
        cases.push((malformed, R::TextList, "텍스트 목록이어야 합니다"));
        let mut malformed = base.clone();
        malformed["tareas"][0]["tags"] = json!("wrong");
        cases.push((malformed, R::List, "목록이어야 합니다"));
        add(
            &mut cases,
            &base,
            "/citas/0/title",
            json!(" "),
            R::NonEmpty,
            "비워 둘 수 없습니다",
        );
        add(
            &mut cases,
            &base,
            "/citas/0/date",
            json!("bad-date"),
            R::Invalid,
            "필드가 올바르지 않습니다",
        );
        add(
            &mut cases,
            &base,
            "/citas/0/end_time",
            json!("08:00"),
            R::EndAfterStart,
            "보다 늦어야 합니다",
        );

        let ko = Strings::new(Language::Ko);
        for (malformed, expected, phrase) in cases {
            let error = crate::settings::parse_json_backup(&malformed.to_string()).unwrap_err();
            let E::InvalidField(detail) = &error else {
                panic!("unexpected error: {error:?}")
            };
            assert_eq!(detail.reason, expected);
            assert!(ko.settings_import_failed(&error).contains(phrase));
        }
    }

    #[test]
    fn korean_locale_and_dynamic_labels() {
        for code in ["ko", "KO-KR", "ko_KR", " ko-kr "] {
            assert_eq!(Language::resolve(code), Language::Ko);
        }
        let ko = Strings::new(Language::Ko);
        assert_eq!(
            ko.settings_language_option(crate::settings::LanguageSetting::Korean),
            "한국어"
        );
        assert_eq!(ko.entornos(), "공간");
        assert_eq!(ko.create_tarea(), "작업 만들기");
        assert_eq!(ko.calendar_month_title(2026, 12), "2026년 12월");
        assert_eq!(ko.short_date("2026-12-28", "2026-12-01"), "12월 28일");
        assert_eq!(ko.short_date("2027-01-05", "2026-12-01"), "2027년 1월 5일");
        assert_eq!(
            ko.calendar_day_heading("2026-12-27"),
            "2026년 12월 27일 일요일"
        );
        assert_eq!(
            ko.calendar_weekdays(),
            ["월", "화", "수", "목", "금", "토", "일"]
        );
        assert_eq!(ko.appointment_count(2), "일정 2개");
        assert_eq!(ko.summary_citas_today(1), "오늘 일정 1개");
        assert_eq!(ko.display_column_name("Done"), "완료");
        assert_eq!(ko.display_column_name("Review"), "Review");
        assert!(ko.delete_entorno_detail("Work", 2).contains("2개"));
        assert!(
            ko.settings_backup_saved("backup.json")
                .contains("backup.json")
        );
        assert_eq!(
            ko.cita_error(CitaError::EndBeforeOrEqualStart),
            "종료 시간은 시작 시간보다 늦어야 합니다."
        );
    }

    #[test]
    fn spanish_codes_resolve_to_spanish() {
        assert_eq!(Language::resolve("es"), Language::Es);
        assert_eq!(Language::resolve("es-MX"), Language::Es);
        assert_eq!(Language::resolve("es_ES"), Language::Es);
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
