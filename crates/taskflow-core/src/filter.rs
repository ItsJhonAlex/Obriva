use crate::date::DueStatus;
use crate::tarea::{Priority, Tarea};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum DueFilter {
    #[default]
    All,
    Overdue,
    Today,
    Upcoming,
    HasDueDate,
}

impl DueFilter {
    pub const ALL: [Self; 5] = [
        Self::All,
        Self::Overdue,
        Self::Today,
        Self::Upcoming,
        Self::HasDueDate,
    ];
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TaskFilter {
    pub query: String,
    pub priority: Option<Priority>,
    pub due: DueFilter,
    pub tag: Option<String>,
}

impl TaskFilter {
    pub fn is_active(&self) -> bool {
        !self.query.trim().is_empty()
            || self.priority.is_some()
            || self.due != DueFilter::All
            || self.tag.is_some()
    }

    pub fn clear(&mut self) {
        self.query.clear();
        self.priority = None;
        self.due = DueFilter::All;
        self.tag = None;
    }

    pub fn matches(&self, tarea: &Tarea, today: &str) -> bool {
        if let Some(priority) = self.priority
            && tarea.priority() != priority
        {
            return false;
        }

        if let Some(tag_filter) = self.tag.as_deref() {
            let needle = tag_filter.trim().to_lowercase();
            if !needle.is_empty()
                && !tarea
                    .tags()
                    .iter()
                    .any(|tag| tag.to_lowercase() == needle)
            {
                return false;
            }
        }

        match self.due {
            DueFilter::All => {}
            DueFilter::HasDueDate => {
                if tarea.due_date().is_none() {
                    return false;
                }
            }
            DueFilter::Overdue => {
                if tarea.due_status(today) != DueStatus::Overdue {
                    return false;
                }
            }
            DueFilter::Today => {
                if tarea.due_status(today) != DueStatus::Today {
                    return false;
                }
            }
            DueFilter::Upcoming => {
                if tarea.due_status(today) != DueStatus::Upcoming {
                    return false;
                }
            }
        }

        let query = self.query.trim().to_lowercase();
        if !query.is_empty() {
            let in_title = tarea.title().to_lowercase().contains(&query);
            let in_notes = tarea.notes().to_lowercase().contains(&query);
            let in_tags = tarea
                .tags()
                .iter()
                .any(|tag| tag.to_lowercase().contains(&query));
            if !in_title && !in_notes && !in_tags {
                return false;
            }
        }

        true
    }
}

pub fn collect_tags(tareas: &[&Tarea]) -> Vec<String> {
    let mut tags: Vec<String> = Vec::new();
    for tarea in tareas {
        for tag in tarea.tags() {
            let lower = tag.to_lowercase();
            if !tags.iter().any(|existing| existing.to_lowercase() == lower) {
                tags.push(tag.clone());
            }
        }
    }
    tags.sort_by_key(|tag| tag.to_lowercase());
    tags
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Workspace;
    use crate::tarea::{Recurrence, TareaDetails};

    #[test]
    fn filters_by_query_priority_due_and_tag() {
        let mut ws = Workspace::new();
        let e = ws.create_entorno("Personal").unwrap();
        let p = ws.create_proyecto(e, "Obriva").unwrap();

        let t1 = ws.create_tarea(p, "Fix SQLite migration").unwrap();
        ws.update_tarea(
            t1,
            TareaDetails {
                title: "Fix SQLite migration".into(),
                priority: Priority::Urgent,
                due_date: Some("2026-12-26".into()),
                notes: "Check user_version pragma".into(),
                tags: vec!["Backend".into(), "db".into()],
                recurrence: Recurrence::None,
            },
        )
        .unwrap();

        let t2 = ws.create_tarea(p, "Design filter bar").unwrap();
        ws.update_tarea(
            t2,
            TareaDetails {
                title: "Design filter bar".into(),
                priority: Priority::Medium,
                due_date: Some("2026-12-27".into()),
                notes: "Compact chips in iced".into(),
                tags: vec!["UI".into()],
                recurrence: Recurrence::None,
            },
        )
        .unwrap();

        let t3 = ws.create_tarea(p, "Write release notes").unwrap();
        ws.update_tarea(
            t3,
            TareaDetails {
                title: "Write release notes".into(),
                priority: Priority::Low,
                due_date: Some("2026-12-30".into()),
                notes: String::new(),
                tags: vec!["docs".into()],
                recurrence: Recurrence::None,
            },
        )
        .unwrap();

        let today = "2026-12-27";
        let tareas = ws.tareas_of(p);

        let by_notes = TaskFilter {
            query: "PRAGMA".into(),
            ..TaskFilter::default()
        };
        assert_eq!(
            tareas
                .iter()
                .filter(|t| by_notes.matches(t, today))
                .map(|t| t.id())
                .collect::<Vec<_>>(),
            vec![t1]
        );

        let by_tag = TaskFilter {
            tag: Some("ui".into()),
            ..TaskFilter::default()
        };
        assert_eq!(
            tareas
                .iter()
                .filter(|t| by_tag.matches(t, today))
                .map(|t| t.id())
                .collect::<Vec<_>>(),
            vec![t2]
        );

        let by_overdue = TaskFilter {
            due: DueFilter::Overdue,
            ..TaskFilter::default()
        };
        assert_eq!(
            tareas
                .iter()
                .filter(|t| by_overdue.matches(t, today))
                .map(|t| t.id())
                .collect::<Vec<_>>(),
            vec![t1]
        );

        let by_priority = TaskFilter {
            priority: Some(Priority::Low),
            ..TaskFilter::default()
        };
        assert_eq!(
            tareas
                .iter()
                .filter(|t| by_priority.matches(t, today))
                .map(|t| t.id())
                .collect::<Vec<_>>(),
            vec![t3]
        );

        assert_eq!(collect_tags(&tareas), vec!["Backend", "db", "docs", "UI"]);
    }
}
