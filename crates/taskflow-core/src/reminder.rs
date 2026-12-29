//! Which reminders are due. Delivering them is up to the desktop shell.

use crate::cita::Cita;
use crate::date::{DueStatus, date_of_stamp, minute_stamp};
use crate::tarea::Tarea;
use crate::workspace::Workspace;

/// Longest notice an appointment can ask for: one week.
pub const MAX_REMINDER_MINUTES: u16 = 7 * 1440;

/// An appointment that is about to start.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CitaReminder<'a> {
    pub cita: &'a Cita,
    pub date: String,
    /// Minutes left until it starts. Negative when it has already started.
    pub minutes_left: i64,
}

impl Workspace {
    /// Appointment reminders that became due after `after` and up to `now`
    /// (both from `minute_stamp`). Appointments that already ended are left
    /// out, so waking the computer does not announce the past.
    pub fn cita_reminders(&self, after: i64, now: i64) -> Vec<CitaReminder<'_>> {
        let mut due = Vec::new();
        for cita in self.citas() {
            let Some(notice) = cita.reminder().map(i64::from) else {
                continue;
            };
            let first = date_of_stamp(after);
            let last = date_of_stamp(now + notice);
            for date in cita.occurrences_between(&first, &last) {
                let stamp = |time: crate::cita::TimeOfDay| {
                    minute_stamp(&date, time.minutes_since_midnight())
                };
                let (Some(start), Some(end)) = (stamp(cita.start_time()), stamp(cita.end_time()))
                else {
                    continue;
                };
                let fires = start - notice;
                if fires > after && fires <= now && end > now {
                    due.push(CitaReminder {
                        cita,
                        minutes_left: start - now,
                        date,
                    });
                }
            }
        }
        due.sort_by_key(|reminder| (reminder.minutes_left, reminder.cita.id()));
        due
    }

    /// Open tasks of the active projects that are due today or overdue, the
    /// most urgent first.
    pub fn tareas_to_remind(&self, today: &str) -> Vec<&Tarea> {
        let mut tareas: Vec<&Tarea> = self
            .agenda_items(today)
            .into_iter()
            .filter(|item| {
                !item.completed
                    && matches!(
                        item.tarea.due_status(today),
                        DueStatus::Today | DueStatus::Overdue
                    )
            })
            .map(|item| item.tarea)
            .collect();
        tareas.sort_by_key(|tarea| {
            (
                tarea.due_status(today) != DueStatus::Today,
                std::cmp::Reverse(tarea.priority()),
                tarea.id().get(),
            )
        });
        tareas
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cita::{CitaDetails, CitaSchedule};
    use crate::style::AccentColor;
    use crate::tarea::Recurrence;

    fn at(date: &str, hour: u16, minute: u16) -> i64 {
        minute_stamp(date, hour * 60 + minute).unwrap()
    }

    fn workspace(schedule: CitaSchedule) -> Workspace {
        let mut ws = Workspace::new();
        let entorno_id = ws.create_entorno("Trabajo").unwrap();
        ws.add_cita(CitaDetails {
            entorno_id,
            proyecto_id: None,
            title: "Standup".into(),
            date: "2026-12-28".into(),
            start_time: "00:10".into(),
            end_time: "00:40".into(),
            location: String::new(),
            notes: String::new(),
            color: AccentColor::Default,
            schedule,
        })
        .unwrap();
        ws
    }

    #[test]
    fn a_reminder_fires_once_even_across_midnight_and_in_every_repetition() {
        let ws = workspace(CitaSchedule {
            recurrence: Recurrence::Weekly,
            until: None,
            reminder: Some(15),
        });
        for eve in ["2026-12-27", "2027-01-03"] {
            let fires = at(eve, 23, 55);
            assert!(ws.cita_reminders(fires - 2, fires - 1).is_empty());
            let due = ws.cita_reminders(fires - 1, fires);
            assert_eq!(due.len(), 1, "{eve}");
            assert_eq!(due[0].minutes_left, 15);
            assert!(ws.cita_reminders(fires, fires + 1).is_empty());
        }
    }

    #[test]
    fn a_late_check_announces_what_is_still_on_and_skips_the_past() {
        let ws = workspace(CitaSchedule {
            reminder: Some(15),
            ..CitaSchedule::default()
        });
        let slept_since = at("2026-12-27", 20, 0);
        let due = ws.cita_reminders(slept_since, at("2026-12-28", 0, 20));
        assert_eq!(due.len(), 1);
        assert_eq!(due[0].minutes_left, -10);
        assert!(
            ws.cita_reminders(slept_since, at("2026-12-28", 9, 0))
                .is_empty()
        );
        assert!(
            workspace(CitaSchedule::default())
                .cita_reminders(slept_since, at("2026-12-28", 0, 0))
                .is_empty()
        );
    }
}
