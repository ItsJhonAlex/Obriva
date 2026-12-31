use crate::date::{
    DueStatus, add_days, add_months_on_day, classify_due_date, date_from_epoch, days_since_epoch,
    format_iso_date, is_valid_iso_date, parse_iso_date, weekday_from_ymd,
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
pub enum RecurrenceUnit {
    Days,
    #[default]
    Weeks,
    Months,
}

impl RecurrenceUnit {
    pub const ALL: [Self; 3] = [Self::Days, Self::Weeks, Self::Months];

    fn as_key(self) -> &'static str {
        match self {
            Self::Days => "days",
            Self::Weeks => "weeks",
            Self::Months => "months",
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum Recurrence {
    #[default]
    None,
    Daily,
    Weekdays,
    Weekly,
    Monthly,
    /// Every `count` units. Build it with [`Recurrence::every`], which turns
    /// "every 1 week" into `Weekly`.
    Every {
        count: u8,
        unit: RecurrenceUnit,
    },
}

impl Recurrence {
    pub const ALL: [Self; 5] = [
        Self::None,
        Self::Daily,
        Self::Weekdays,
        Self::Weekly,
        Self::Monthly,
    ];

    pub const MAX_COUNT: u8 = 99;

    /// Repeats every `count` units, clamped to `1..=MAX_COUNT`.
    pub fn every(count: u8, unit: RecurrenceUnit) -> Self {
        match (count.clamp(1, Self::MAX_COUNT), unit) {
            (1, RecurrenceUnit::Days) => Self::Daily,
            (1, RecurrenceUnit::Weeks) => Self::Weekly,
            (1, RecurrenceUnit::Months) => Self::Monthly,
            (count, unit) => Self::Every { count, unit },
        }
    }

    pub fn is_recurring(self) -> bool {
        !matches!(self, Self::None)
    }

    /// Text stored in the database and in backups.
    pub fn key(self) -> String {
        match self {
            Self::None => "none".to_owned(),
            Self::Daily => "daily".to_owned(),
            Self::Weekdays => "weekdays".to_owned(),
            Self::Weekly => "weekly".to_owned(),
            Self::Monthly => "monthly".to_owned(),
            Self::Every { count, unit } => format!("every:{count}:{}", unit.as_key()),
        }
    }

    pub fn parse(value: &str) -> Self {
        let value = value.trim().to_ascii_lowercase();
        match value.as_str() {
            "daily" => Self::Daily,
            "weekdays" => Self::Weekdays,
            "weekly" => Self::Weekly,
            "monthly" => Self::Monthly,
            _ => Self::parse_every(&value).unwrap_or(Self::None),
        }
    }

    fn parse_every(value: &str) -> Option<Self> {
        let (count, unit) = value.strip_prefix("every:")?.split_once(':')?;
        let count: u8 = count.parse().ok().filter(|count| *count > 0)?;
        let unit = RecurrenceUnit::ALL
            .into_iter()
            .find(|candidate| candidate.as_key() == unit)?;
        Some(Self::every(count, unit))
    }

    /// Dates of the series that starts on `start` and fall in `from..=to`.
    /// The start always belongs to its own series.
    pub fn occurrences(self, start: &str, from: &str, to: &str) -> Vec<String> {
        let (Some(first), Some(from), Some(to)) =
            (epoch_day(start), epoch_day(from), epoch_day(to))
        else {
            return Vec::new();
        };
        let from = from.max(first);
        let every_days = |step: i64| -> Vec<String> {
            let mut day = first + (from - first + step - 1).div_euclid(step) * step;
            let mut dates = Vec::new();
            while day <= to {
                dates.push(iso_from_epoch_day(day));
                day += step;
            }
            dates
        };
        match self {
            Self::None => {
                if from == first && first <= to {
                    vec![iso_from_epoch_day(first)]
                } else {
                    Vec::new()
                }
            }
            Self::Daily => every_days(1),
            Self::Weekly => every_days(7),
            Self::Every {
                count,
                unit: RecurrenceUnit::Days,
            } => every_days(i64::from(count.max(1))),
            Self::Every {
                count,
                unit: RecurrenceUnit::Weeks,
            } => every_days(7 * i64::from(count.max(1))),
            // 1970-01-01 was a Thursday, so 0 = Monday .. 6 = Sunday.
            Self::Weekdays => (from..=to)
                .filter(|day| *day == first || (day + 3).rem_euclid(7) < 5)
                .map(iso_from_epoch_day)
                .collect(),
            Self::Monthly => monthly_occurrences(start, 1, from, to),
            Self::Every {
                count,
                unit: RecurrenceUnit::Months,
            } => monthly_occurrences(start, i32::from(count.max(1)), from, to),
        }
    }

    fn repeats_on_a_month_day(self) -> bool {
        matches!(
            self,
            Self::Monthly
                | Self::Every {
                    unit: RecurrenceUnit::Months,
                    ..
                }
        )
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

        let months = |count: i32| {
            let day = monthly_day
                .map(u32::from)
                .or_else(|| parse_iso_date(base).map(|(_, _, day)| day))?;
            add_months_on_day(base, count, day)
        };

        match self {
            Self::None => None,
            Self::Daily => add_days(base, 1),
            Self::Every { count, unit } => {
                let count = count.max(1);
                match unit {
                    RecurrenceUnit::Days => add_days(base, i64::from(count)),
                    RecurrenceUnit::Weeks => add_days(base, 7 * i64::from(count)),
                    RecurrenceUnit::Months => months(i32::from(count)),
                }
            }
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
            Self::Monthly => months(1),
        }
    }
}

fn epoch_day(iso_date: &str) -> Option<i64> {
    let (year, month, day) = parse_iso_date(iso_date.trim())?;
    Some(days_since_epoch(year, month, day))
}

fn iso_from_epoch_day(day: i64) -> String {
    let (year, month, day) = date_from_epoch(day);
    format_iso_date(year, month, day)
}

/// Every `step` months on the day of `start`, clamped to short months. Always
/// counts from the start, so a series on the 31st returns to the 31st.
fn monthly_occurrences(start: &str, step: i32, from: i64, to: i64) -> Vec<String> {
    let Some((first_year, first_month, day)) = parse_iso_date(start.trim()) else {
        return Vec::new();
    };
    let (from_year, from_month, _) = date_from_epoch(from);
    let months = (from_year - first_year) * 12 + from_month as i32 - first_month as i32;
    let mut offset = (months.max(0) / step) * step;
    let mut dates = Vec::new();
    while let Some(date) = add_months_on_day(start.trim(), offset, day) {
        let Some(epoch) = epoch_day(&date).filter(|epoch| *epoch <= to) else {
            break;
        };
        if epoch >= from {
            dates.push(date);
        }
        offset += step;
    }
    dates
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
    completed_on: Option<String>,
    archived: bool,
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
            completed_on: None,
            archived: false,
        }
    }

    /// Adds the stored completion date and archived flag to a restored task.
    /// Tasks completed before Obriva kept the date have none.
    pub fn with_completion(mut self, completed_on: Option<String>, archived: bool) -> Self {
        self.completed_on = completed_on.filter(|date| is_valid_iso_date(date));
        self.archived = archived;
        self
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

    /// Local date on which the task was completed, when known.
    pub fn completed_on(&self) -> Option<&str> {
        self.completed_on.as_deref()
    }

    /// Archived tasks are completed work kept out of every list.
    pub fn is_archived(&self) -> bool {
        self.archived
    }

    pub(crate) fn set_completed_on(&mut self, completed_on: Option<String>) {
        self.completed_on = completed_on;
    }

    pub(crate) fn set_archived(&mut self, archived: bool) {
        self.archived = archived;
    }

    /// Hands the task over to another project, keeping the rest of its data.
    pub(crate) fn move_to_proyecto(
        &mut self,
        proyecto_id: ProyectoId,
        board: TaskBoard,
        done: bool,
        column: KanbanColumn,
        column_id: Option<KanbanColumnId>,
    ) {
        self.proyecto_id = proyecto_id;
        self.board = board;
        self.done = done;
        self.column = column;
        self.column_id = column_id;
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
        // A task of the 31st can be due on February 28. Only a new due date
        // chooses another day of the month.
        let kept_day = self
            .recurrence_day
            .filter(|_| self.due_date == due_date);
        self.title = title;
        self.priority = priority;
        self.due_date = due_date;
        self.notes = notes;
        self.tags = tags;
        self.recurrence = recurrence;
        self.recurrence_day = monthly_anchor(recurrence, self.due_date.as_deref(), kept_day);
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
    if !recurrence.repeats_on_a_month_day() {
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
pub enum ArchiveTareaError {
    NotFound,
    NotCompleted,
}

impl ArchiveTareaError {
    pub fn message(self) -> &'static str {
        match self {
            Self::NotFound => "Esa tarea ya no existe.",
            Self::NotCompleted => "Solo se archivan tareas completadas.",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MoveTareaError {
    NotFound,
    WrongBoard,
    Archived,
}

impl MoveTareaError {
    pub fn message(self) -> &'static str {
        match self {
            Self::NotFound => "Esa tarea ya no existe.",
            Self::WrongBoard => "Esa tarea no pertenece al Kanban.",
            Self::Archived => "Esa tarea está archivada.",
        }
    }
}
