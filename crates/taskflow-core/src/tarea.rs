use crate::date::{
    DueStatus, add_days, add_months_on_day, classify_due_date, is_valid_iso_date, parse_iso_date,
    weekday_from_ymd,
};
use crate::kanban::KanbanColumnId;
use crate::proyecto::ProyectoId;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Priority {
    #[default]
    None = 0,
    Low = 1,
    Medium = 2,
    High = 3,
    Urgent = 4,
}

impl Priority {
    pub const ALL: [Self; 5] = [
        Self::None,
        Self::Low,
        Self::Medium,
        Self::High,
        Self::Urgent,
    ];

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn from_u8(value: u8) -> Self {
        match value {
            1 => Self::Low,
            2 => Self::Medium,
            3 => Self::High,
            4 => Self::Urgent,
            _ => Self::None,
        }
    }

    pub fn as_key(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Low => "low",
            Self::Medium => "medium",
            Self::High => "high",
            Self::Urgent => "urgent",
        }
    }

    pub fn from_key(value: &str) -> Self {
        match value.trim().to_ascii_lowercase().as_str() {
            "low" => Self::Low,
            "medium" => Self::Medium,
            "high" => Self::High,
            "urgent" => Self::Urgent,
            _ => Self::None,
        }
    }
}

pub fn normalize_tags<I, S>(tags: I) -> Vec<String>
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    let mut normalized = Vec::new();
    for raw in tags {
        let cleaned = raw.as_ref().trim().trim_start_matches('#').trim();
        if cleaned.is_empty() {
            continue;
        }
        let lower = cleaned.to_lowercase();
        if !normalized
            .iter()
            .any(|existing: &String| existing.to_lowercase() == lower)
        {
            normalized.push(cleaned.to_owned());
        }
    }
    normalized
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum Recurrence {
    #[default]
    None,
    Daily,
    Weekdays,
    Weekly,
    Monthly,
}

impl Recurrence {
    pub const ALL: [Self; 5] = [
        Self::None,
        Self::Daily,
        Self::Weekdays,
        Self::Weekly,
        Self::Monthly,
    ];

    pub fn is_recurring(self) -> bool {
        !matches!(self, Self::None)
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Daily => "daily",
            Self::Weekdays => "weekdays",
            Self::Weekly => "weekly",
            Self::Monthly => "monthly",
        }
    }

    pub fn parse(value: &str) -> Self {
        match value.trim().to_ascii_lowercase().as_str() {
            "daily" => Self::Daily,
            "weekdays" => Self::Weekdays,
            "weekly" => Self::Weekly,
            "monthly" => Self::Monthly,
            _ => Self::None,
        }
    }

    pub fn next_due_date(self, current_due: Option<&str>, today: &str) -> Option<String> {
        self.next_due_date_on_day(current_due, today, None)
    }

    pub fn next_due_date_on_day(
        self,
        current_due: Option<&str>,
        today: &str,
        monthly_day: Option<u8>,
    ) -> Option<String> {
        if !self.is_recurring() {
            return None;
        }
        let mut next = self.step_due_date(current_due, today, monthly_day)?;
        let today = today.trim();
        while is_valid_iso_date(today) && next.as_str() <= today {
            next = self.step_due_date(Some(&next), today, monthly_day)?;
        }
        Some(next)
    }

    fn step_due_date(
        self,
        current_due: Option<&str>,
        today: &str,
        monthly_day: Option<u8>,
    ) -> Option<String> {
        let base = current_due
            .map(str::trim)
            .filter(|d| is_valid_iso_date(d))
            .or_else(|| {
                let t = today.trim();
                is_valid_iso_date(t).then_some(t)
            })?;

        match self {
            Self::None => None,
            Self::Daily => add_days(base, 1),
            Self::Weekdays => {
                let mut next = add_days(base, 1)?;
                loop {
                    let (y, m, d) = parse_iso_date(&next)?;
                    // 0 = Mon .. 4 = Fri, 5 = Sat, 6 = Sun
                    if weekday_from_ymd(y, m, d) < 5 {
                        return Some(next);
                    }
                    next = add_days(&next, 1)?;
                }
            }
            Self::Weekly => add_days(base, 7),
            Self::Monthly => {
                let day = monthly_day
                    .map(u32::from)
                    .or_else(|| parse_iso_date(base).map(|(_, _, day)| day))?;
                add_months_on_day(base, 1, day)
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TareaDetails {
    pub title: String,
    pub priority: Priority,
    pub due_date: Option<String>,
    pub notes: String,
    pub tags: Vec<String>,
    pub recurrence: Recurrence,
}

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
pub struct SubtareaId(u64);

impl SubtareaId {
    pub fn new(value: u64) -> Self {
        Self(value)
    }

    pub fn get(self) -> u64 {
        self.0
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Subtarea {
    id: SubtareaId,
    title: String,
    done: bool,
}

impl Subtarea {
    pub fn restore(id: SubtareaId, title: String, done: bool) -> Self {
        Self { id, title, done }
    }

    pub fn id(&self) -> SubtareaId {
        self.id
    }

    pub fn title(&self) -> &str {
        &self.title
    }

    pub fn done(&self) -> bool {
        self.done
    }

    pub(crate) fn toggle(&mut self) {
        self.done = !self.done;
    }

    pub(crate) fn rename(&mut self, title: String) {
        self.title = title;
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SubtareaError {
    EmptyTitle,
    TareaNotFound,
    NotFound,
}

impl SubtareaError {
    pub fn message(self) -> &'static str {
        match self {
            Self::EmptyTitle => "El título de la subtarea no puede estar vacío.",
            Self::TareaNotFound => "Esa tarea ya no existe.",
            Self::NotFound => "Esa subtarea ya no existe.",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct TareaId(u64);

impl TareaId {
    pub fn new(value: u64) -> Self {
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
    column_id: Option<KanbanColumnId>,
    priority: Priority,
    due_date: Option<String>,
    notes: String,
    tags: Vec<String>,
    subtareas: Vec<Subtarea>,
    recurrence: Recurrence,
    recurrence_day: Option<u8>,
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

    pub(crate) fn kanban_in_column(
        id: TareaId,
        proyecto_id: ProyectoId,
        title: String,
        column: KanbanColumn,
        column_id: Option<KanbanColumnId>,
    ) -> Self {
        Self::restore_full(
            id,
            proyecto_id,
            title,
            TaskBoard::Kanban,
            false,
            column,
            column_id,
            Priority::None,
            None,
            String::new(),
            Vec::new(),
        )
    }

    pub fn restore(
        id: TareaId,
        proyecto_id: ProyectoId,
        title: String,
        board: TaskBoard,
        done: bool,
        column: KanbanColumn,
    ) -> Self {
        Self::restore_rich(
            id,
            proyecto_id,
            title,
            board,
            done,
            column,
            Priority::None,
            None,
            String::new(),
            Vec::new(),
        )
    }

    #[allow(clippy::too_many_arguments)]
    pub fn restore_rich(
        id: TareaId,
        proyecto_id: ProyectoId,
        title: String,
        board: TaskBoard,
        done: bool,
        column: KanbanColumn,
        priority: Priority,
        due_date: Option<String>,
        notes: String,
        tags: Vec<String>,
    ) -> Self {
        Self::restore_full(
            id,
            proyecto_id,
            title,
            board,
            done,
            column,
            None,
            priority,
            due_date,
            notes,
            tags,
        )
    }

    #[allow(clippy::too_many_arguments)]
    pub fn restore_full(
        id: TareaId,
        proyecto_id: ProyectoId,
        title: String,
        board: TaskBoard,
        done: bool,
        column: KanbanColumn,
        column_id: Option<KanbanColumnId>,
        priority: Priority,
        due_date: Option<String>,
        notes: String,
        tags: Vec<String>,
    ) -> Self {
        Self::restore_with_subtareas(
            id,
            proyecto_id,
            title,
            board,
            done,
            column,
            column_id,
            priority,
            due_date,
            notes,
            tags,
            Vec::new(),
        )
    }

    #[allow(clippy::too_many_arguments)]
    pub fn restore_with_subtareas(
        id: TareaId,
        proyecto_id: ProyectoId,
        title: String,
        board: TaskBoard,
        done: bool,
        column: KanbanColumn,
        column_id: Option<KanbanColumnId>,
        priority: Priority,
        due_date: Option<String>,
        notes: String,
        tags: Vec<String>,
        subtareas: Vec<Subtarea>,
    ) -> Self {
        Self::restore_with_recurrence(
            id,
            proyecto_id,
            title,
            board,
            done,
            column,
            column_id,
            priority,
            due_date,
            notes,
            tags,
            subtareas,
            Recurrence::None,
        )
    }

    #[allow(clippy::too_many_arguments)]
    pub fn restore_with_recurrence(
        id: TareaId,
        proyecto_id: ProyectoId,
        title: String,
        board: TaskBoard,
        done: bool,
        column: KanbanColumn,
        column_id: Option<KanbanColumnId>,
        priority: Priority,
        due_date: Option<String>,
        notes: String,
        tags: Vec<String>,
        subtareas: Vec<Subtarea>,
        recurrence: Recurrence,
    ) -> Self {
        let recurrence_day = monthly_anchor(recurrence, due_date.as_deref(), None);
        Self {
            id,
            proyecto_id,
            title,
            board,
            done,
            column,
            column_id: match board {
                TaskBoard::Kanban => column_id,
                TaskBoard::Checklist => None,
            },
            priority,
            due_date,
            notes,
            tags: normalize_tags(tags),
            subtareas,
            recurrence,
            recurrence_day,
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn restore_with_recurrence_day(
        id: TareaId,
        proyecto_id: ProyectoId,
        title: String,
        board: TaskBoard,
        done: bool,
        column: KanbanColumn,
        column_id: Option<KanbanColumnId>,
        priority: Priority,
        due_date: Option<String>,
        notes: String,
        tags: Vec<String>,
        subtareas: Vec<Subtarea>,
        recurrence: Recurrence,
        recurrence_day: Option<u8>,
    ) -> Self {
        let mut tarea = Self::restore_with_recurrence(
            id,
            proyecto_id,
            title,
            board,
            done,
            column,
            column_id,
            priority,
            due_date,
            notes,
            tags,
            subtareas,
            recurrence,
        );
        tarea.recurrence_day = monthly_anchor(recurrence, tarea.due_date.as_deref(), recurrence_day);
        tarea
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

    pub fn column_id(&self) -> Option<KanbanColumnId> {
        match self.board {
            TaskBoard::Kanban => self.column_id,
            TaskBoard::Checklist => None,
        }
    }

    pub fn priority(&self) -> Priority {
        self.priority
    }

    pub fn due_date(&self) -> Option<&str> {
        self.due_date.as_deref()
    }

    pub fn notes(&self) -> &str {
        &self.notes
    }

    pub fn tags(&self) -> &[String] {
        &self.tags
    }

    pub fn subtareas(&self) -> &[Subtarea] {
        &self.subtareas
    }

    pub fn recurrence(&self) -> Recurrence {
        self.recurrence
    }

    pub fn recurrence_day(&self) -> Option<u8> {
        self.recurrence_day
    }

    pub(crate) fn clear_recurrence(&mut self) {
        self.recurrence = Recurrence::None;
        self.recurrence_day = None;
    }

    pub fn subtask_progress(&self) -> Option<(usize, usize)> {
        if self.subtareas.is_empty() {
            return None;
        }
        let done = self.subtareas.iter().filter(|sub| sub.done()).count();
        Some((done, self.subtareas.len()))
    }

    pub(crate) fn subtareas_mut(&mut self) -> &mut Vec<Subtarea> {
        &mut self.subtareas
    }

    pub fn due_status(&self, today: &str) -> DueStatus {
        classify_due_date(self.due_date.as_deref(), today)
    }

    pub(crate) fn rename(&mut self, title: String) {
        self.title = title;
    }

    pub(crate) fn update_details(
        &mut self,
        title: String,
        priority: Priority,
        due_date: Option<String>,
        notes: String,
        tags: Vec<String>,
        recurrence: Recurrence,
    ) {
        self.title = title;
        self.priority = priority;
        self.due_date = due_date;
        self.notes = notes;
        self.tags = tags;
        self.recurrence = recurrence;
        self.recurrence_day = monthly_anchor(recurrence, self.due_date.as_deref(), None);
    }

    pub(crate) fn toggle(&mut self) {
        self.done = !self.done;
    }

    pub(crate) fn move_to_column(&mut self, column: KanbanColumn, column_id: Option<KanbanColumnId>) {
        self.column = column;
        self.column_id = column_id;
    }
}

fn monthly_anchor(
    recurrence: Recurrence,
    due_date: Option<&str>,
    stored: Option<u8>,
) -> Option<u8> {
    if recurrence != Recurrence::Monthly {
        return None;
    }
    stored.filter(|day| (1..=31).contains(day)).or_else(|| {
        due_date
            .and_then(parse_iso_date)
            .map(|(_, _, day)| day as u8)
    })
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
pub enum UpdateTareaError {
    EmptyTitle,
    InvalidDueDate,
    NotFound,
}

impl UpdateTareaError {
    pub fn message(self) -> &'static str {
        match self {
            Self::EmptyTitle => "El título de la tarea no puede estar vacío.",
            Self::InvalidDueDate => "La fecha límite debe tener el formato AAAA-MM-DD.",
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
