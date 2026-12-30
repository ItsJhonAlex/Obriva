//! Parameters of every tool. The same types describe the tools to the
//! assistant (JSON Schema) and travel between the server and the app, so the
//! comments on the fields are what the assistant reads.

use schemars::JsonSchema;
use serde::{Deserialize, Deserializer, Serialize};
use taskflow_core::{AccentColor, Priority, Recurrence, TaskBoard};

use crate::error::{OpError, invalid};

/// One tool call, for example
/// `{"tool": "get_task", "arguments": {"task_id": 3}}`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "tool", content = "arguments", rename_all = "snake_case")]
pub enum Operation {
    GetOverview,
    ListTasks(ListTasks),
    GetTask(GetTask),
    ListAppointments(ListAppointments),
    Search(Search),
    CreateSpace(CreateSpace),
    UpdateSpace(UpdateSpace),
    DeleteSpace(DeleteSpace),
    CreateProject(CreateProject),
    UpdateProject(UpdateProject),
    DeleteProject(DeleteProject),
    CreateColumn(CreateColumn),
    UpdateColumn(UpdateColumn),
    DeleteColumn(DeleteColumn),
    CreateTask(CreateTask),
    UpdateTask(UpdateTask),
    CompleteTask(CompleteTask),
    MoveTask(MoveTask),
    DeleteTask(DeleteTask),
    AddSubtask(AddSubtask),
    UpdateSubtask(UpdateSubtask),
    DeleteSubtask(DeleteSubtask),
    CreateAppointment(CreateAppointment),
    UpdateAppointment(UpdateAppointment),
    DeleteAppointment(DeleteAppointment),
}

impl Operation {
    /// Whether it only reads.
    pub fn reads(&self) -> bool {
        matches!(
            self,
            Self::GetOverview
                | Self::ListTasks(_)
                | Self::GetTask(_)
                | Self::ListAppointments(_)
                | Self::Search(_)
        )
    }

    /// Whether it needs a backup first.
    pub fn deletes(&self) -> bool {
        matches!(
            self,
            Self::DeleteSpace(_)
                | Self::DeleteProject(_)
                | Self::DeleteColumn(_)
                | Self::DeleteTask(_)
                | Self::DeleteSubtask(_)
                | Self::DeleteAppointment(_)
        )
    }
}

/// A field of an edit: absent leaves it as it is, `null` clears it.
pub type Clearable<T> = Option<Option<T>>;

/// Tells `null` apart from an absent field, which serde alone does not.
fn clearable<'de, D, T>(deserializer: D) -> Result<Clearable<T>, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de>,
{
    Option::deserialize(deserializer).map(Some)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[schemars(inline)]
pub enum Color {
    Default,
    Blue,
    Indigo,
    Purple,
    Pink,
    Red,
    Orange,
    Amber,
    Green,
    Teal,
}

impl From<Color> for AccentColor {
    fn from(color: Color) -> Self {
        match color {
            Color::Default => Self::Default,
            Color::Blue => Self::Blue,
            Color::Indigo => Self::Indigo,
            Color::Purple => Self::Purple,
            Color::Pink => Self::Pink,
            Color::Red => Self::Red,
            Color::Orange => Self::Orange,
            Color::Amber => Self::Amber,
            Color::Green => Self::Green,
            Color::Teal => Self::Teal,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[schemars(inline)]
pub enum TaskPriority {
    None,
    Low,
    Medium,
    High,
    Urgent,
}

impl From<TaskPriority> for Priority {
    fn from(priority: TaskPriority) -> Self {
        match priority {
            TaskPriority::None => Self::None,
            TaskPriority::Low => Self::Low,
            TaskPriority::Medium => Self::Medium,
            TaskPriority::High => Self::High,
            TaskPriority::Urgent => Self::Urgent,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[schemars(inline)]
pub enum Board {
    Checklist,
    Kanban,
}

impl From<Board> for TaskBoard {
    fn from(board: Board) -> Self {
        match board {
            Board::Checklist => Self::Checklist,
            Board::Kanban => Self::Kanban,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[schemars(inline)]
pub enum TaskStatus {
    Open,
    Completed,
    All,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[schemars(inline)]
pub enum Due {
    Overdue,
    Today,
    Upcoming,
    Scheduled,
    Unscheduled,
}

/// Unlike the domain, which reads anything unknown as "does not repeat", this
/// reports it.
pub(crate) fn parse_recurrence(text: &str) -> Result<Recurrence, OpError> {
    let clean = text.trim().to_ascii_lowercase();
    let parsed = Recurrence::parse(&clean);
    // `every:1:weeks` is stored as `weekly`.
    let is_single = clean.starts_with("every:1:") && parsed.is_recurring();
    if parsed.key() == clean || is_single {
        Ok(parsed)
    } else {
        Err(invalid(format!(
            "recurrence {text:?} is not valid. Use none, daily, weekdays, weekly, monthly or \
             every:N:days, every:N:weeks, every:N:months with N from 1 to {}.",
            Recurrence::MAX_COUNT
        )))
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ListTasks {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub space_id: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub project_id: Option<u64>,
    /// Only the cards of this Kanban column.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub column_id: Option<u64>,
    /// Defaults to open, or to all when archived is true.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<TaskStatus>,
    /// Exact tag, ignoring case.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tag: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub priority: Option<TaskPriority>,
    /// Upcoming means after today; scheduled means with any due date.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub due: Option<Due>,
    /// True lists only archived tasks and the tasks of archived projects,
    /// which are left out otherwise.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub archived: Option<bool>,
    /// Defaults to 100. The most is 500.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct GetTask {
    pub task_id: u64,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ListAppointments {
    /// First date, as YYYY-MM-DD. Defaults to today.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from: Option<String>,
    /// Last date, included, as YYYY-MM-DD. Defaults to six days after from. At
    /// most a year after it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub to: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub space_id: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub project_id: Option<u64>,
    /// Defaults to 100. The most is 500.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Search {
    /// Words to find in titles, notes, tags, subtasks and places. Accents and
    /// case are ignored, and every word must match.
    pub query: String,
    /// Defaults to 100. The most is 500.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CreateSpace {
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color: Option<Color>,
    /// One symbol, such as ★. At most 4 characters are kept.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct UpdateSpace {
    pub space_id: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color: Option<Color>,
    /// One symbol, such as ★. Null removes it.
    #[serde(default, deserialize_with = "clearable")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schemars(with = "Option<String>")]
    pub icon: Clearable<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DeleteSpace {
    pub space_id: u64,
    /// Leave it out first: nothing is deleted and the answer says what would be
    /// lost, with a code. After the user agrees, send that code here.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub confirmation: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CreateProject {
    pub space_id: u64,
    pub name: String,
    /// Defaults to checklist.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub board: Option<Board>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color: Option<Color>,
    /// One symbol, such as ★. At most 4 characters are kept.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct UpdateProject {
    pub project_id: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Which board the project shows. Existing tasks stay on the board they
    /// are in.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub board: Option<Board>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color: Option<Color>,
    /// One symbol, such as ★. Null removes it.
    #[serde(default, deserialize_with = "clearable")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schemars(with = "Option<String>")]
    pub icon: Clearable<String>,
    /// Archived projects keep their tasks but leave the agenda and calendar.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub archived: Option<bool>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DeleteProject {
    pub project_id: u64,
    /// Leave it out first: nothing is deleted and the answer says what would be
    /// lost, with a code. After the user agrees, send that code here.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub confirmation: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CreateColumn {
    pub project_id: u64,
    pub name: String,
    /// Whether the cards in it count as completed. Defaults to false.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub done: Option<bool>,
    /// Warn when the column holds more cards than this.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u16>,
    /// Place from the left, starting at 0. Defaults to the last one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub position: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct UpdateColumn {
    pub column_id: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Whether the cards in it count as completed. Changing it completes or
    /// reopens the cards it holds.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub done: Option<bool>,
    /// Warn when the column holds more cards than this. Null removes it.
    #[serde(default, deserialize_with = "clearable")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schemars(with = "Option<u16>")]
    pub limit: Clearable<u16>,
    /// Place from the left, starting at 0.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub position: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DeleteColumn {
    pub column_id: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CreateTask {
    pub project_id: u64,
    pub title: String,
    /// Only for Kanban projects. Defaults to the first open column.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub column_id: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub priority: Option<TaskPriority>,
    /// As YYYY-MM-DD.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub due_date: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<String>>,
    /// none, daily, weekdays, weekly, monthly, or every:N:days, every:N:weeks,
    /// every:N:months. Completing the task creates the next one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recurrence: Option<String>,
    /// Titles of its subtasks, in order.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subtasks: Option<Vec<String>>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct UpdateTask {
    pub task_id: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// Replaces the notes. Null clears them.
    #[serde(default, deserialize_with = "clearable")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schemars(with = "Option<String>")]
    pub notes: Clearable<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub priority: Option<TaskPriority>,
    /// As YYYY-MM-DD. Null clears it.
    #[serde(default, deserialize_with = "clearable")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schemars(with = "Option<String>")]
    pub due_date: Clearable<String>,
    /// Replaces every tag. Null clears them.
    #[serde(default, deserialize_with = "clearable")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schemars(with = "Option<Vec<String>>")]
    pub tags: Clearable<Vec<String>>,
    /// none, daily, weekdays, weekly, monthly, or every:N:days, every:N:weeks,
    /// every:N:months. Null stops the repetition.
    #[serde(default, deserialize_with = "clearable")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schemars(with = "Option<String>")]
    pub recurrence: Clearable<String>,
    /// Only completed tasks can be archived.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub archived: Option<bool>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CompleteTask {
    pub task_id: u64,
    /// Defaults to true. False reopens the task.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub completed: Option<bool>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct MoveTask {
    pub task_id: u64,
    /// Project to move it to. Defaults to the one it is in.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub project_id: Option<u64>,
    /// Kanban column of that project.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub column_id: Option<u64>,
    /// Place in its column or checklist, starting at 0.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub position: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DeleteTask {
    pub task_id: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct AddSubtask {
    pub task_id: u64,
    pub title: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct UpdateSubtask {
    pub task_id: u64,
    pub subtask_id: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub done: Option<bool>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DeleteSubtask {
    pub task_id: u64,
    pub subtask_id: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CreateAppointment {
    /// Can be left out when project_id is sent.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub space_id: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub project_id: Option<u64>,
    pub title: String,
    /// As YYYY-MM-DD.
    pub date: String,
    /// As HH:MM, 24-hour clock.
    pub start_time: String,
    /// As HH:MM, later than start_time on the same day.
    pub end_time: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub location: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color: Option<Color>,
    /// none, daily, weekdays, weekly, monthly, or every:N:days, every:N:weeks,
    /// every:N:months.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recurrence: Option<String>,
    /// Last date of the repetition, as YYYY-MM-DD.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub until: Option<String>,
    /// Minutes of notice before it starts; 0 reminds at the start.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reminder_minutes: Option<u16>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct UpdateAppointment {
    pub appointment_id: u64,
    /// For one that repeats: change only the one on this date (YYYY-MM-DD),
    /// which becomes a separate appointment.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub occurrence: Option<String>,
    /// For one that repeats: true changes every date.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub series: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub space_id: Option<u64>,
    /// Null unlinks it from its project.
    #[serde(default, deserialize_with = "clearable")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schemars(with = "Option<u64>")]
    pub project_id: Clearable<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// New date, as YYYY-MM-DD. With series, the new first date: the others
    /// move by the same number of days.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date: Option<String>,
    /// As HH:MM, 24-hour clock.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_time: Option<String>,
    /// As HH:MM, later than start_time on the same day.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_time: Option<String>,
    /// Null clears it.
    #[serde(default, deserialize_with = "clearable")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schemars(with = "Option<String>")]
    pub location: Clearable<String>,
    /// Replaces the notes. Null clears them.
    #[serde(default, deserialize_with = "clearable")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schemars(with = "Option<String>")]
    pub notes: Clearable<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color: Option<Color>,
    /// none, daily, weekdays, weekly, monthly, or every:N:days, every:N:weeks,
    /// every:N:months. Null stops the repetition. Not with occurrence.
    #[serde(default, deserialize_with = "clearable")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schemars(with = "Option<String>")]
    pub recurrence: Clearable<String>,
    /// Last date of the repetition, as YYYY-MM-DD. Null repeats without end.
    /// Not with occurrence.
    #[serde(default, deserialize_with = "clearable")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schemars(with = "Option<String>")]
    pub until: Clearable<String>,
    /// Minutes of notice before it starts; 0 reminds at the start. Null turns
    /// the reminder off.
    #[serde(default, deserialize_with = "clearable")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schemars(with = "Option<u16>")]
    pub reminder_minutes: Clearable<u16>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DeleteAppointment {
    pub appointment_id: u64,
    /// For one that repeats: delete only the one on this date (YYYY-MM-DD).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub occurrence: Option<String>,
    /// For one that repeats: true deletes every date.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub series: Option<bool>,
}
