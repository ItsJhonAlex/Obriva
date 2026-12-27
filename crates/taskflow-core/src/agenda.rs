use crate::date::{add_days, is_valid_iso_date};
use crate::proyecto::ProyectoId;
use crate::style::AccentColor;
use crate::tarea::{KanbanColumn, Tarea, TaskBoard};
use crate::workspace::Workspace;

/// Time bucket of a task in the cross-project agenda.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AgendaBucket {
    Overdue,
    Today,
    Tomorrow,
    /// Due between 2 and 7 days from today.
    ThisWeek,
    /// Due more than 7 days from today.
    Later,
    Unscheduled,
}

impl AgendaBucket {
    pub const ALL: [Self; 6] = [
        Self::Overdue,
        Self::Today,
        Self::Tomorrow,
        Self::ThisWeek,
        Self::Later,
        Self::Unscheduled,
    ];

    pub fn index(self) -> usize {
        match self {
            Self::Overdue => 0,
            Self::Today => 1,
            Self::Tomorrow => 2,
            Self::ThisWeek => 3,
            Self::Later => 4,
            Self::Unscheduled => 5,
        }
    }
}

/// Which buckets the agenda view shows.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum AgendaScope {
    /// Every task with a due date (overdue through later).
    #[default]
    AllUpcoming,
    TodayAndOverdue,
    /// Today through 7 days from today.
    Next7Days,
    Unscheduled,
}

impl AgendaScope {
    pub const ALL: [Self; 4] = [
        Self::AllUpcoming,
        Self::TodayAndOverdue,
        Self::Next7Days,
        Self::Unscheduled,
    ];

    pub fn includes(self, bucket: AgendaBucket) -> bool {
        match self {
            Self::AllUpcoming => bucket != AgendaBucket::Unscheduled,
            Self::TodayAndOverdue => {
                matches!(bucket, AgendaBucket::Overdue | AgendaBucket::Today)
            }
            Self::Next7Days => matches!(
                bucket,
                AgendaBucket::Today | AgendaBucket::Tomorrow | AgendaBucket::ThisWeek
            ),
            Self::Unscheduled => bucket == AgendaBucket::Unscheduled,
        }
    }
}

/// Classifies a due date into an agenda bucket relative to `today`.
pub fn agenda_bucket(due_date: Option<&str>, today: &str) -> AgendaBucket {
    let Some(due) = due_date.map(str::trim).filter(|due| is_valid_iso_date(due)) else {
        return AgendaBucket::Unscheduled;
    };
    if !is_valid_iso_date(today) {
        return AgendaBucket::Unscheduled;
    }
    if due < today {
        return AgendaBucket::Overdue;
    }
    if due == today {
        return AgendaBucket::Today;
    }
    if add_days(today, 1).is_some_and(|tomorrow| due == tomorrow) {
        return AgendaBucket::Tomorrow;
    }
    if add_days(today, 7).is_some_and(|week_end| due <= week_end.as_str()) {
        return AgendaBucket::ThisWeek;
    }
    AgendaBucket::Later
}

/// Whether a task counts as completed using its standalone fields: checked
/// checklist items and Kanban cards in a Done column.
/// Prefer `Workspace::is_tarea_completed` when custom columns may be present.
pub fn tarea_is_completed(tarea: &Tarea) -> bool {
    match tarea.board() {
        TaskBoard::Checklist => tarea.done(),
        TaskBoard::Kanban => tarea.column() == Some(KanbanColumn::Done),
    }
}

/// A task shown in the agenda together with the project it belongs to.
#[derive(Debug, Clone, Copy)]
pub struct AgendaItem<'a> {
    pub tarea: &'a Tarea,
    pub project_id: ProyectoId,
    pub project_name: &'a str,
    pub project_color: AccentColor,
    pub project_icon: Option<&'a str>,
    pub bucket: AgendaBucket,
    pub completed: bool,
}

#[derive(Debug, Clone)]
pub struct AgendaGroup<'a> {
    pub bucket: AgendaBucket,
    pub items: Vec<AgendaItem<'a>>,
}

/// Open-task counts across all projects.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct AgendaCounts {
    pub overdue: usize,
    pub today: usize,
    /// Open tasks due tomorrow or later.
    pub upcoming: usize,
    pub unscheduled: usize,
}

impl AgendaCounts {
    /// Open tasks that need attention today (overdue + due today).
    pub fn attention(self) -> usize {
        self.overdue + self.today
    }
}

fn compare_items(a: &AgendaItem<'_>, b: &AgendaItem<'_>) -> std::cmp::Ordering {
    a.completed
        .cmp(&b.completed)
        .then_with(|| a.tarea.due_date().cmp(&b.tarea.due_date()))
        .then_with(|| b.tarea.priority().cmp(&a.tarea.priority()))
        .then_with(|| a.tarea.id().get().cmp(&b.tarea.id().get()))
}

impl Workspace {
    /// Whether a task counts as completed in this workspace, honoring custom
    /// Kanban column `is_done` flags.
    pub fn is_tarea_completed(&self, tarea: &Tarea) -> bool {
        match tarea.board() {
            TaskBoard::Checklist => tarea.done(),
            TaskBoard::Kanban => {
                if let Some(col_id) = tarea.column_id()
                    && let Some(col) = self.kanban_column(col_id)
                {
                    return col.is_done();
                }
                tarea.column() == Some(KanbanColumn::Done)
            }
        }
    }

    /// Every task that is visible in its project (tasks of the project's
    /// current board), with its agenda bucket.
    pub fn agenda_items(&self, today: &str) -> Vec<AgendaItem<'_>> {
        let mut items = Vec::new();
        for proyecto in self.proyectos().iter().filter(|proyecto| !proyecto.is_archived()) {
            for tarea in self.tareas_of_board(proyecto.id(), proyecto.board()) {
                items.push(AgendaItem {
                    tarea,
                    project_id: proyecto.id(),
                    project_name: proyecto.name(),
                    project_color: proyecto.color(),
                    project_icon: proyecto.icon(),
                    bucket: agenda_bucket(tarea.due_date(), today),
                    completed: self.is_tarea_completed(tarea),
                });
            }
        }
        items
    }

    /// Groups agenda items into non-empty buckets, honoring the scope, the
    /// completed toggle and an optional extra predicate (e.g. search filters).
    pub fn agenda_groups<'a>(
        &'a self,
        today: &str,
        scope: AgendaScope,
        show_completed: bool,
        keep: impl Fn(&Tarea) -> bool,
    ) -> Vec<AgendaGroup<'a>> {
        let mut groups: Vec<AgendaGroup<'a>> = AgendaBucket::ALL
            .into_iter()
            .filter(|bucket| scope.includes(*bucket))
            .map(|bucket| AgendaGroup {
                bucket,
                items: Vec::new(),
            })
            .collect();

        for item in self.agenda_items(today) {
            if !scope.includes(item.bucket) || (item.completed && !show_completed) {
                continue;
            }
            if !keep(item.tarea) {
                continue;
            }
            if let Some(group) = groups.iter_mut().find(|group| group.bucket == item.bucket) {
                group.items.push(item);
            }
        }

        for group in &mut groups {
            group.items.sort_by(compare_items);
        }
        groups.retain(|group| !group.items.is_empty());
        groups
    }

    /// Counts open agenda tasks across all projects.
    pub fn agenda_counts(&self, today: &str) -> AgendaCounts {
        let mut counts = AgendaCounts::default();
        for item in self.agenda_items(today) {
            if item.completed {
                continue;
            }
            match item.bucket {
                AgendaBucket::Overdue => counts.overdue += 1,
                AgendaBucket::Today => counts.today += 1,
                AgendaBucket::Tomorrow | AgendaBucket::ThisWeek | AgendaBucket::Later => {
                    counts.upcoming += 1;
                }
                AgendaBucket::Unscheduled => counts.unscheduled += 1,
            }
        }
        counts
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tarea::{Priority, TareaDetails};

    struct Fixture {
        ws: Workspace,
        a: ProyectoId,
        b: ProyectoId,
    }

    fn fixture() -> Fixture {
        let mut ws = Workspace::new();
        let e = ws.create_entorno("Personal").unwrap();
        let a = ws.create_proyecto(e, "Alpha").unwrap();
        let b = ws.create_proyecto(e, "Beta").unwrap();
        Fixture { ws, a, b }
    }

    fn add(
        ws: &mut Workspace,
        project: ProyectoId,
        title: &str,
        priority: Priority,
        due: Option<&str>,
    ) -> crate::tarea::TareaId {
        let id = ws.create_tarea(project, title).unwrap();
        ws.update_tarea(
            id,
            TareaDetails {
                title: title.into(),
                priority,
                due_date: due.map(str::to_owned),
                notes: String::new(),
                tags: Vec::new(),
            },
        )
        .unwrap();
        id
    }

    fn titles(groups: &[AgendaGroup<'_>]) -> Vec<(AgendaBucket, Vec<String>)> {
        groups
            .iter()
            .map(|group| {
                (
                    group.bucket,
                    group
                        .items
                        .iter()
                        .map(|item| item.tarea.title().to_owned())
                        .collect(),
                )
            })
            .collect()
    }

    #[test]
    fn buckets_dates_relative_to_today() {
        let today = "2026-12-27";
        assert_eq!(agenda_bucket(None, today), AgendaBucket::Unscheduled);
        assert_eq!(agenda_bucket(Some(""), today), AgendaBucket::Unscheduled);
        assert_eq!(agenda_bucket(Some("bad"), today), AgendaBucket::Unscheduled);
        assert_eq!(
            agenda_bucket(Some("2026-12-01"), today),
            AgendaBucket::Overdue
        );
        assert_eq!(
            agenda_bucket(Some("2026-12-26"), today),
            AgendaBucket::Overdue
        );
        assert_eq!(
            agenda_bucket(Some("2026-12-27"), today),
            AgendaBucket::Today
        );
        assert_eq!(
            agenda_bucket(Some("2026-12-28"), today),
            AgendaBucket::Tomorrow
        );
        assert_eq!(
            agenda_bucket(Some("2026-12-29"), today),
            AgendaBucket::ThisWeek
        );
        assert_eq!(
            agenda_bucket(Some("2027-01-03"), today),
            AgendaBucket::ThisWeek
        );
        assert_eq!(
            agenda_bucket(Some("2027-01-04"), today),
            AgendaBucket::Later
        );
    }

    #[test]
    fn buckets_cross_month_year_and_leap_boundaries() {
        assert_eq!(
            agenda_bucket(Some("2027-01-01"), "2026-12-31"),
            AgendaBucket::Tomorrow
        );
        assert_eq!(
            agenda_bucket(Some("2027-01-07"), "2026-12-31"),
            AgendaBucket::ThisWeek
        );
        assert_eq!(
            agenda_bucket(Some("2027-01-08"), "2026-12-31"),
            AgendaBucket::Later
        );
        assert_eq!(
            agenda_bucket(Some("2026-12-31"), "2027-01-01"),
            AgendaBucket::Overdue
        );
        assert_eq!(
            agenda_bucket(Some("2024-03-01"), "2024-02-29"),
            AgendaBucket::Tomorrow
        );
        assert_eq!(
            agenda_bucket(Some("2024-03-07"), "2024-02-29"),
            AgendaBucket::ThisWeek
        );
        assert_eq!(
            agenda_bucket(Some("2024-03-08"), "2024-02-29"),
            AgendaBucket::Later
        );
        assert_eq!(
            agenda_bucket(Some("2025-03-01"), "2025-02-28"),
            AgendaBucket::Tomorrow
        );
        assert_eq!(
            agenda_bucket(Some("2026-02-01"), "2026-01-31"),
            AgendaBucket::Tomorrow
        );
    }

    #[test]
    fn groups_tasks_across_projects_with_project_context() {
        let Fixture { mut ws, a, b } = fixture();
        let today = "2026-12-27";
        add(&mut ws, a, "late", Priority::None, Some("2026-12-20"));
        add(&mut ws, b, "due today", Priority::None, Some(today));
        add(&mut ws, a, "no date", Priority::None, None);

        let groups = ws.agenda_groups(today, AgendaScope::AllUpcoming, false, |_| true);
        assert_eq!(
            titles(&groups),
            vec![
                (AgendaBucket::Overdue, vec!["late".to_owned()]),
                (AgendaBucket::Today, vec!["due today".to_owned()]),
            ]
        );
        let overdue = &groups[0].items[0];
        assert_eq!(overdue.project_id, a);
        assert_eq!(overdue.project_name, "Alpha");
        assert_eq!(groups[1].items[0].project_name, "Beta");

        let unscheduled = ws.agenda_groups(today, AgendaScope::Unscheduled, false, |_| true);
        assert_eq!(
            titles(&unscheduled),
            vec![(AgendaBucket::Unscheduled, vec!["no date".to_owned()])]
        );
    }

    #[test]
    fn sorts_by_due_date_then_priority_then_creation() {
        let Fixture { mut ws, a, b } = fixture();
        let today = "2026-12-27";
        add(&mut ws, a, "jan 2 low", Priority::Low, Some("2027-01-02"));
        add(
            &mut ws,
            b,
            "dec 30 none",
            Priority::None,
            Some("2026-12-30"),
        );
        add(
            &mut ws,
            a,
            "jan 2 urgent first",
            Priority::Urgent,
            Some("2027-01-02"),
        );
        add(
            &mut ws,
            b,
            "jan 2 urgent second",
            Priority::Urgent,
            Some("2027-01-02"),
        );
        add(&mut ws, a, "jan 2 high", Priority::High, Some("2027-01-02"));

        let groups = ws.agenda_groups(today, AgendaScope::AllUpcoming, false, |_| true);
        assert_eq!(
            titles(&groups),
            vec![(
                AgendaBucket::ThisWeek,
                vec![
                    "dec 30 none".to_owned(),
                    "jan 2 urgent first".to_owned(),
                    "jan 2 urgent second".to_owned(),
                    "jan 2 high".to_owned(),
                    "jan 2 low".to_owned(),
                ]
            )]
        );
    }

    #[test]
    fn sorts_unscheduled_by_priority_then_creation() {
        let Fixture { mut ws, a, b } = fixture();
        add(&mut ws, a, "none", Priority::None, None);
        add(&mut ws, b, "high", Priority::High, None);
        add(&mut ws, a, "medium", Priority::Medium, None);

        let groups = ws.agenda_groups("2026-12-27", AgendaScope::Unscheduled, false, |_| true);
        assert_eq!(
            titles(&groups),
            vec![(
                AgendaBucket::Unscheduled,
                vec!["high".to_owned(), "medium".to_owned(), "none".to_owned()]
            )]
        );
    }

    #[test]
    fn hides_completed_tasks_unless_requested_and_sorts_them_last() {
        let Fixture { mut ws, a, .. } = fixture();
        let today = "2026-12-27";
        let done = add(&mut ws, a, "done today", Priority::Urgent, Some(today));
        add(&mut ws, a, "open today", Priority::Low, Some(today));
        ws.toggle_tarea(done).unwrap();

        let hidden = ws.agenda_groups(today, AgendaScope::AllUpcoming, false, |_| true);
        assert_eq!(
            titles(&hidden),
            vec![(AgendaBucket::Today, vec!["open today".to_owned()])]
        );

        let shown = ws.agenda_groups(today, AgendaScope::AllUpcoming, true, |_| true);
        assert_eq!(
            titles(&shown),
            vec![(
                AgendaBucket::Today,
                vec!["open today".to_owned(), "done today".to_owned()]
            )]
        );
        assert!(shown[0].items[1].completed);
    }

    #[test]
    fn kanban_done_column_counts_as_completed() {
        let mut ws = Workspace::new();
        let e = ws.create_entorno("Work").unwrap();
        let p = ws.create_proyecto(e, "Board").unwrap();
        ws.set_proyecto_board(p, TaskBoard::Kanban).unwrap();
        let open = ws
            .create_kanban_tarea(p, "doing", KanbanColumn::Doing)
            .unwrap();
        let done = ws
            .create_kanban_tarea(p, "finished", KanbanColumn::Done)
            .unwrap();
        // A checklist task left over from before switching boards is not visible.
        ws.create_tarea(p, "hidden checklist").unwrap();

        let items = ws.agenda_items("2026-12-27");
        assert_eq!(items.len(), 2);
        assert!(
            !items
                .iter()
                .find(|i| i.tarea.id() == open)
                .unwrap()
                .completed
        );
        assert!(
            items
                .iter()
                .find(|i| i.tarea.id() == done)
                .unwrap()
                .completed
        );

        let counts = ws.agenda_counts("2026-12-27");
        assert_eq!(counts.unscheduled, 1);
    }

    #[test]
    fn scopes_select_the_right_buckets() {
        let Fixture { mut ws, a, .. } = fixture();
        let today = "2026-12-27";
        add(&mut ws, a, "overdue", Priority::None, Some("2026-12-26"));
        add(&mut ws, a, "today", Priority::None, Some("2026-12-27"));
        add(&mut ws, a, "tomorrow", Priority::None, Some("2026-12-28"));
        add(&mut ws, a, "week", Priority::None, Some("2027-01-03"));
        add(&mut ws, a, "later", Priority::None, Some("2027-01-04"));
        add(&mut ws, a, "none", Priority::None, None);

        let buckets = |scope| {
            ws.agenda_groups(today, scope, false, |_| true)
                .iter()
                .map(|group| group.bucket)
                .collect::<Vec<_>>()
        };
        assert_eq!(
            buckets(AgendaScope::AllUpcoming),
            vec![
                AgendaBucket::Overdue,
                AgendaBucket::Today,
                AgendaBucket::Tomorrow,
                AgendaBucket::ThisWeek,
                AgendaBucket::Later,
            ]
        );
        assert_eq!(
            buckets(AgendaScope::TodayAndOverdue),
            vec![AgendaBucket::Overdue, AgendaBucket::Today]
        );
        assert_eq!(
            buckets(AgendaScope::Next7Days),
            vec![
                AgendaBucket::Today,
                AgendaBucket::Tomorrow,
                AgendaBucket::ThisWeek
            ]
        );
        assert_eq!(
            buckets(AgendaScope::Unscheduled),
            vec![AgendaBucket::Unscheduled]
        );
    }

    #[test]
    fn extra_predicate_filters_items() {
        let Fixture { mut ws, a, .. } = fixture();
        let today = "2026-12-27";
        add(&mut ws, a, "buy milk", Priority::None, Some(today));
        add(&mut ws, a, "call mom", Priority::None, Some(today));

        let groups = ws.agenda_groups(today, AgendaScope::AllUpcoming, false, |t| {
            t.title().contains("milk")
        });
        assert_eq!(
            titles(&groups),
            vec![(AgendaBucket::Today, vec!["buy milk".to_owned()])]
        );
    }

    #[test]
    fn counts_open_tasks_per_bucket() {
        let Fixture { mut ws, a, b } = fixture();
        let today = "2026-12-27";
        add(&mut ws, a, "overdue", Priority::None, Some("2026-12-01"));
        let done_overdue = add(
            &mut ws,
            b,
            "done overdue",
            Priority::None,
            Some("2026-12-02"),
        );
        ws.toggle_tarea(done_overdue).unwrap();
        add(&mut ws, b, "today", Priority::None, Some(today));
        add(&mut ws, a, "tomorrow", Priority::None, Some("2026-12-28"));
        add(&mut ws, a, "later", Priority::None, Some("2027-03-01"));
        add(&mut ws, b, "none", Priority::None, None);

        let counts = ws.agenda_counts(today);
        assert_eq!(
            counts,
            AgendaCounts {
                overdue: 1,
                today: 1,
                upcoming: 2,
                unscheduled: 1,
            }
        );
        assert_eq!(counts.attention(), 2);
        assert_eq!(
            Workspace::new().agenda_counts(today),
            AgendaCounts::default()
        );
    }
}
