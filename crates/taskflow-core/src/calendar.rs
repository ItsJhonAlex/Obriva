use std::collections::BTreeMap;

use crate::cita::Cita;
use crate::date::{date_from_epoch, days_since_epoch, format_iso_date, month_length, parse_iso_date};
use crate::proyecto::ProyectoId;
use crate::style::AccentColor;
use crate::tarea::Tarea;
use crate::workspace::Workspace;

/// A month in the Gregorian calendar.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct CalendarMonth {
    pub year: i32,
    pub month: u8,
}

/// One day cell of a month grid (Monday-first weeks).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CalendarCell {
    pub date: String,
    pub day: u8,
    pub in_month: bool,
}

impl CalendarMonth {
    pub fn new(year: i32, month: u8) -> Option<Self> {
        if (1..=9999).contains(&year) && (1..=12).contains(&month) {
            Some(Self { year, month })
        } else {
            None
        }
    }

    /// Month containing the given ISO date.
    pub fn from_iso_date(value: &str) -> Option<Self> {
        let (year, month, _) = parse_iso_date(value)?;
        Some(Self {
            year,
            month: month as u8,
        })
    }

    /// Month containing today (same clock as `today_iso`).
    pub fn current() -> Self {
        Self::from_iso_date(&crate::date::today_iso()).unwrap_or(Self {
            year: 2026,
            month: 1,
        })
    }

    pub fn prev(self) -> Self {
        if self.month <= 1 {
            if self.year <= 1 {
                self
            } else {
                Self {
                    year: self.year - 1,
                    month: 12,
                }
            }
        } else {
            Self {
                year: self.year,
                month: self.month - 1,
            }
        }
    }

    pub fn next(self) -> Self {
        if self.month >= 12 {
            if self.year >= 9999 {
                self
            } else {
                Self {
                    year: self.year + 1,
                    month: 1,
                }
            }
        } else {
            Self {
                year: self.year,
                month: self.month + 1,
            }
        }
    }

    pub fn days_in_month(self) -> u8 {
        month_length(self.year, u32::from(self.month)) as u8
    }

    pub fn contains(self, iso_date: &str) -> bool {
        Self::from_iso_date(iso_date) == Some(self)
    }

    /// ISO date of `day` in this month, clamped to the month length.
    pub fn date_of(self, day: u8) -> String {
        let day = day.clamp(1, self.days_in_month().max(1));
        format_iso_date(self.year, u32::from(self.month), u32::from(day))
    }

    /// Weekday of a date: Monday = 0 .. Sunday = 6. Invalid dates return 0.
    pub fn weekday(year: i32, month: u8, day: u8) -> u8 {
        let days = days_since_epoch(year, u32::from(month), u32::from(day));
        // 1970-01-01 (day 0) was a Thursday (index 3).
        (days + 3).rem_euclid(7) as u8
    }

    /// Full Monday-Sunday weeks covering this month: 35 cells, or 42 when the
    /// month spills into a sixth week.
    pub fn grid_cells(&self) -> Vec<CalendarCell> {
        let leading = i64::from(Self::weekday(self.year, self.month, 1));
        let length = i64::from(self.days_in_month());
        let weeks = if leading + length > 35 { 6 } else { 5 };
        let start = days_since_epoch(self.year, u32::from(self.month), 1) - leading;
        (0..weeks * 7)
            .map(|offset| {
                let (year, month, day) = date_from_epoch(start + offset);
                CalendarCell {
                    date: format_iso_date(year, month, day),
                    day: day as u8,
                    in_month: year == self.year && month == u32::from(self.month),
                }
            })
            .collect()
    }
}

/// One date of a timed appointment shown on the calendar with its context.
#[derive(Debug, Clone)]
pub struct CalendarCita<'a> {
    pub cita: &'a Cita,
    /// Date of this occurrence; `cita.date()` is the start of the series.
    pub date: String,
    pub entorno_name: &'a str,
    pub project_name: Option<&'a str>,
    pub project_color: Option<AccentColor>,
    pub overlaps: bool,
}

fn compare_citas(a: &CalendarCita<'_>, b: &CalendarCita<'_>) -> std::cmp::Ordering {
    a.cita
        .start_time()
        .cmp(&b.cita.start_time())
        .then_with(|| a.cita.end_time().cmp(&b.cita.end_time()))
        .then_with(|| a.cita.id().get().cmp(&b.cita.id().get()))
}

/// Flags the appointments of one day that collide.
fn mark_overlaps(citas: &mut [CalendarCita<'_>]) {
    for i in 0..citas.len() {
        for j in (i + 1)..citas.len() {
            if citas[i].cita.overlaps_in_time(citas[j].cita) {
                citas[i].overlaps = true;
                citas[j].overlaps = true;
            }
        }
    }
}

/// A task shown on the calendar together with the project it belongs to.
#[derive(Debug, Clone, Copy)]
pub struct CalendarTask<'a> {
    pub tarea: &'a Tarea,
    pub project_id: ProyectoId,
    pub project_name: &'a str,
    pub project_color: AccentColor,
    pub project_icon: Option<&'a str>,
    pub completed: bool,
}

fn compare_tasks(a: &CalendarTask<'_>, b: &CalendarTask<'_>) -> std::cmp::Ordering {
    a.completed
        .cmp(&b.completed)
        .then_with(|| b.tarea.priority().cmp(&a.tarea.priority()))
        .then_with(|| a.tarea.id().get().cmp(&b.tarea.id().get()))
}

impl Workspace {
    /// Every task of the active projects that has a valid due date, on either
    /// board, with its project context.
    pub fn calendar_tasks(&self) -> Vec<CalendarTask<'_>> {
        let mut items = Vec::new();
        for proyecto in self.proyectos().iter().filter(|proyecto| !proyecto.is_archived()) {
            for tarea in self.tareas_of(proyecto.id()) {
                if !tarea.is_archived() && tarea.due_date().is_some_and(|due| parse_iso_date(due).is_some()) {
                    items.push(CalendarTask {
                        tarea,
                        project_id: proyecto.id(),
                        project_name: proyecto.name(),
                        project_color: proyecto.color(),
                        project_icon: proyecto.icon(),
                        completed: false,
                    });
                }
            }
        }
        items
    }

    /// Tasks due on `iso_date` across all projects, sorted with open tasks
    /// first, then by priority (highest first) and creation order.
    pub fn calendar_tasks_for_date<'a>(
        &'a self,
        iso_date: &str,
        show_completed: bool,
        keep: impl Fn(&Tarea) -> bool,
    ) -> Vec<CalendarTask<'a>> {
        let mut tasks: Vec<CalendarTask<'a>> = self
            .calendar_tasks()
            .into_iter()
            .filter(|item| item.tarea.due_date() == Some(iso_date))
            .map(|mut item| {
                item.completed = self.is_tarea_completed(item.tarea);
                item
            })
            .filter(|item| (show_completed || !item.completed) && keep(item.tarea))
            .collect();
        tasks.sort_by(compare_tasks);
        tasks
    }

    /// Tasks grouped by due date for every day shown in the month grid
    /// (including leading/trailing days of adjacent months).
    pub fn calendar_tasks_for_month<'a>(
        &'a self,
        month: CalendarMonth,
        show_completed: bool,
        keep: impl Fn(&Tarea) -> bool,
    ) -> BTreeMap<String, Vec<CalendarTask<'a>>> {
        let cells = month.grid_cells();
        let first = cells.first().map(|cell| cell.date.clone()).unwrap_or_default();
        let last = cells.last().map(|cell| cell.date.clone()).unwrap_or_default();
        let mut grouped: BTreeMap<String, Vec<CalendarTask<'a>>> = BTreeMap::new();
        for mut item in self.calendar_tasks() {
            let Some(due) = item.tarea.due_date() else {
                continue;
            };
            if due < first.as_str() || due > last.as_str() {
                continue;
            }
            item.completed = self.is_tarea_completed(item.tarea);
            if (item.completed && !show_completed) || !keep(item.tarea) {
                continue;
            }
            grouped.entry(due.to_owned()).or_default().push(item);
        }
        for tasks in grouped.values_mut() {
            tasks.sort_by(compare_tasks);
        }
        grouped
    }

    fn build_calendar_cita<'a>(&'a self, cita: &'a Cita, date: String) -> CalendarCita<'a> {
        let entorno_name = self
            .entorno(cita.entorno_id())
            .map(|e| e.name())
            .unwrap_or("");
        let proyecto = cita.proyecto_id().and_then(|id| self.proyecto(id));
        CalendarCita {
            cita,
            date,
            entorno_name,
            project_name: proyecto.map(|p| p.name()),
            project_color: proyecto.map(|p| p.color()),
            overlaps: false,
        }
    }

    /// Timed appointments on `iso_date` across the workspace, sorted
    /// chronologically by `(start_time, end_time, id)` with overlap flags set.
    pub fn calendar_citas_for_date<'a>(
        &'a self,
        iso_date: &str,
        keep: impl Fn(&Cita) -> bool,
    ) -> Vec<CalendarCita<'a>> {
        let mut citas: Vec<CalendarCita<'a>> = self
            .citas()
            .iter()
            .filter(|cita| cita.occurs_on(iso_date) && keep(cita))
            .map(|cita| self.build_calendar_cita(cita, iso_date.to_owned()))
            .collect();
        citas.sort_by(compare_citas);
        mark_overlaps(&mut citas);
        citas
    }

    /// Timed appointments grouped by date for every day shown in the month grid,
    /// sorted chronologically within each day with overlap flags set.
    pub fn calendar_citas_for_month<'a>(
        &'a self,
        month: CalendarMonth,
        keep: impl Fn(&Cita) -> bool,
    ) -> BTreeMap<String, Vec<CalendarCita<'a>>> {
        let cells = month.grid_cells();
        let first = cells.first().map(|cell| cell.date.clone()).unwrap_or_default();
        let last = cells.last().map(|cell| cell.date.clone()).unwrap_or_default();
        let mut grouped: BTreeMap<String, Vec<CalendarCita<'a>>> = BTreeMap::new();
        for cita in self.citas() {
            if !keep(cita) {
                continue;
            }
            for date in cita.occurrences_between(&first, &last) {
                grouped
                    .entry(date.clone())
                    .or_default()
                    .push(self.build_calendar_cita(cita, date));
            }
        }
        for citas in grouped.values_mut() {
            citas.sort_by(compare_citas);
            mark_overlaps(citas);
        }
        grouped
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tarea::{Priority, Recurrence, TareaDetails, TareaId};

    #[test]
    fn leap_years_change_february_length() {
        assert_eq!(CalendarMonth::new(2024, 2).unwrap().days_in_month(), 29);
        assert_eq!(CalendarMonth::new(2026, 2).unwrap().days_in_month(), 28);
        assert_eq!(CalendarMonth::new(2000, 2).unwrap().days_in_month(), 29);
        assert_eq!(CalendarMonth::new(1900, 2).unwrap().days_in_month(), 28);
        assert_eq!(CalendarMonth::new(2026, 4).unwrap().days_in_month(), 30);
        assert_eq!(CalendarMonth::new(2026, 12).unwrap().days_in_month(), 31);
        assert_eq!(CalendarMonth::new(2026, 13), None);
        assert_eq!(CalendarMonth::new(0, 1), None);
    }

    #[test]
    fn month_navigation_rolls_over_years() {
        let dec = CalendarMonth::new(2026, 12).unwrap();
        assert_eq!(dec.next(), CalendarMonth::new(2027, 1).unwrap());
        let jan = CalendarMonth::new(2027, 1).unwrap();
        assert_eq!(jan.prev(), CalendarMonth::new(2026, 12).unwrap());
        assert_eq!(
            CalendarMonth::new(2026, 6).unwrap().next(),
            CalendarMonth::new(2026, 7).unwrap()
        );
        assert_eq!(
            CalendarMonth::new(2026, 6).unwrap().prev(),
            CalendarMonth::new(2026, 5).unwrap()
        );
        let first = CalendarMonth::new(1, 1).unwrap();
        assert_eq!(first.prev(), first);
        let last = CalendarMonth::new(9999, 12).unwrap();
        assert_eq!(last.next(), last);
    }

    #[test]
    fn from_iso_date_reads_the_month() {
        assert_eq!(
            CalendarMonth::from_iso_date("2026-12-27"),
            CalendarMonth::new(2026, 12)
        );
        assert_eq!(CalendarMonth::from_iso_date("2026-02-30"), None);
        assert_eq!(CalendarMonth::from_iso_date("bad"), None);
        assert!(CalendarMonth::new(2026, 12).unwrap().contains("2026-12-01"));
        assert!(!CalendarMonth::new(2026, 12).unwrap().contains("2027-01-01"));
    }

    #[test]
    fn weekday_is_monday_based() {
        // 1970-01-01 was a Thursday.
        assert_eq!(CalendarMonth::weekday(1970, 1, 1), 3);
        // 2026-12-27 is a Sunday, 2026-12-28 a Monday.
        assert_eq!(CalendarMonth::weekday(2026, 12, 27), 6);
        assert_eq!(CalendarMonth::weekday(2026, 12, 28), 0);
        // 2024-02-29 was a Thursday.
        assert_eq!(CalendarMonth::weekday(2024, 2, 29), 3);
        // 2026-02-01 is a Sunday.
        assert_eq!(CalendarMonth::weekday(2026, 2, 1), 6);
        // 2021-02-01 was a Monday.
        assert_eq!(CalendarMonth::weekday(2021, 2, 1), 0);
    }

    #[test]
    fn grids_have_35_or_42_cells_of_full_weeks() {
        for year in [2021, 2024, 2026, 2027] {
            for month in 1..=12u8 {
                let m = CalendarMonth::new(year, month).unwrap();
                let cells = m.grid_cells();
                assert!(cells.len() == 35 || cells.len() == 42, "{year}-{month}");
                assert_eq!(
                    CalendarMonth::weekday(
                        cells[0].date[0..4].parse().unwrap(),
                        cells[0].date[5..7].parse().unwrap(),
                        cells[0].day
                    ),
                    0
                );
                let in_month = cells.iter().filter(|cell| cell.in_month).count();
                assert_eq!(in_month, usize::from(m.days_in_month()));
                assert_eq!(cells.iter().find(|c| c.in_month).unwrap().day, 1);
            }
        }
    }

    #[test]
    fn grid_shapes_for_known_months() {
        // February 2021 starts on Monday and has 28 days: padded to 5 weeks.
        let feb21 = CalendarMonth::new(2021, 2).unwrap().grid_cells();
        assert_eq!(feb21.len(), 35);
        assert_eq!(feb21[0].date, "2021-02-01");
        assert!(feb21[0].in_month);

        // December 2026 starts on Tuesday.
        let dec = CalendarMonth::new(2026, 12).unwrap().grid_cells();
        assert_eq!(dec.len(), 35);
        assert_eq!(dec[0].date, "2026-11-30");
        assert!(!dec[0].in_month);
        assert_eq!(dec[1].date, "2026-12-01");
        assert!(dec[1].in_month);
        assert_eq!(dec[34].date, "2027-01-03");

        // August 2026 starts on Saturday and has 31 days: six weeks.
        let aug = CalendarMonth::new(2026, 8).unwrap().grid_cells();
        assert_eq!(aug.len(), 42);
        assert_eq!(aug[0].date, "2026-07-27");

        // February 2026 starts on Sunday.
        let feb26 = CalendarMonth::new(2026, 2).unwrap().grid_cells();
        assert_eq!(feb26[0].date, "2026-01-26");
        assert_eq!(feb26.len(), 35);
    }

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
    ) -> TareaId {
        let id = ws.create_tarea(project, title).unwrap();
        ws.update_tarea(
            id,
            TareaDetails {
                title: title.into(),
                priority,
                due_date: due.map(str::to_owned),
                notes: String::new(),
                tags: Vec::new(),
                recurrence: Recurrence::None,
            },
        )
        .unwrap();
        id
    }

    fn titles(tasks: &[CalendarTask<'_>]) -> Vec<String> {
        tasks.iter().map(|t| t.tarea.title().to_owned()).collect()
    }

    #[test]
    fn groups_tasks_by_date_across_projects() {
        let Fixture { mut ws, a, b } = fixture();
        add(&mut ws, a, "alpha", Priority::None, Some("2026-12-10"));
        add(&mut ws, b, "beta", Priority::None, Some("2026-12-10"));
        add(&mut ws, b, "other day", Priority::None, Some("2026-12-11"));
        add(&mut ws, a, "leading", Priority::None, Some("2026-11-30"));
        add(&mut ws, a, "far", Priority::None, Some("2027-03-01"));
        add(&mut ws, a, "no date", Priority::None, None);

        let month = CalendarMonth::new(2026, 12).unwrap();
        let grouped = ws.calendar_tasks_for_month(month, false, |_| true);
        let keys: Vec<&str> = grouped.keys().map(String::as_str).collect();
        assert_eq!(keys, vec!["2026-11-30", "2026-12-10", "2026-12-11"]);
        assert_eq!(titles(&grouped["2026-12-10"]), vec!["alpha", "beta"]);
        let beta = &grouped["2026-12-10"][1];
        assert_eq!(beta.project_id, b);
        assert_eq!(beta.project_name, "Beta");

        let day = ws.calendar_tasks_for_date("2026-12-10", false, |_| true);
        assert_eq!(titles(&day), vec!["alpha", "beta"]);
        assert!(ws.calendar_tasks_for_date("2026-12-12", false, |_| true).is_empty());
    }

    #[test]
    fn switching_boards_keeps_tasks_in_calendar_and_agenda() {
        use crate::TaskBoard;

        let Fixture { mut ws, a, .. } = fixture();
        let day = "2026-12-10";
        add(&mut ws, a, "rent", Priority::None, Some(day));
        let card = ws
            .create_kanban_tarea(a, "card", crate::KanbanColumn::Todo)
            .unwrap();
        ws.update_tarea(
            card,
            TareaDetails {
                title: "card".into(),
                priority: Priority::None,
                due_date: Some(day.into()),
                notes: String::new(),
                tags: Vec::new(),
                recurrence: Recurrence::None,
            },
        )
        .unwrap();

        for board in [TaskBoard::Kanban, TaskBoard::Checklist] {
            ws.set_proyecto_board(a, board).unwrap();
            assert_eq!(
                titles(&ws.calendar_tasks_for_date(day, false, |_| true)),
                vec!["rent", "card"]
            );
            assert_eq!(ws.agenda_counts(day).today, 2);
        }

        // Completing works on the board of each task, not on the visible one.
        ws.toggle_tarea_completion_on(card, day).unwrap();
        assert_eq!(ws.agenda_counts(day).today, 1);

        ws.set_proyecto_archived(a, true).unwrap();
        assert!(ws.calendar_tasks().is_empty());
        assert_eq!(ws.agenda_counts(day).today, 0);
    }

    #[test]
    fn sorts_open_first_then_priority_then_creation() {
        let Fixture { mut ws, a, b } = fixture();
        let done = add(&mut ws, a, "done urgent", Priority::Urgent, Some("2026-12-10"));
        ws.toggle_tarea(done).unwrap();
        add(&mut ws, a, "low", Priority::Low, Some("2026-12-10"));
        add(&mut ws, b, "urgent", Priority::Urgent, Some("2026-12-10"));
        add(&mut ws, b, "none first", Priority::None, Some("2026-12-10"));
        add(&mut ws, a, "none second", Priority::None, Some("2026-12-10"));

        let day = ws.calendar_tasks_for_date("2026-12-10", true, |_| true);
        assert_eq!(
            titles(&day),
            vec!["urgent", "low", "none first", "none second", "done urgent"]
        );
        let open_only = ws.calendar_tasks_for_date("2026-12-10", false, |_| true);
        assert_eq!(open_only.len(), 4);
        let month = ws.calendar_tasks_for_month(CalendarMonth::new(2026, 12).unwrap(), false, |_| true);
        assert_eq!(month["2026-12-10"].len(), 4);
    }

    #[test]
    fn predicate_filters_calendar_tasks() {
        let Fixture { mut ws, a, .. } = fixture();
        add(&mut ws, a, "buy milk", Priority::None, Some("2026-12-10"));
        add(&mut ws, a, "call mom", Priority::None, Some("2026-12-10"));
        let day = ws.calendar_tasks_for_date("2026-12-10", false, |t| t.title().contains("milk"));
        assert_eq!(titles(&day), vec!["buy milk"]);
        let month = ws.calendar_tasks_for_month(CalendarMonth::new(2026, 12).unwrap(), false, |t| {
            t.title().contains("mom")
        });
        assert_eq!(titles(&month["2026-12-10"]), vec!["call mom"]);
    }

    #[test]
    fn calendar_citas_group_sort_chronologically_and_mark_overlaps() {
        let Fixture { mut ws, a, .. } = fixture();
        let e = ws.entornos()[0].id();
        ws.add_cita(crate::CitaDetails {
            entorno_id: e,
            proyecto_id: Some(a),
            title: "Afternoon review".to_owned(),
            date: "2026-12-10".to_owned(),
            start_time: "14:00".to_owned(),
            end_time: "15:00".to_owned(),
            location: "Room B".to_owned(),
            notes: String::new(),
            color: AccentColor::Blue,
            schedule: crate::CitaSchedule::default(),
        })
        .unwrap();
        ws.add_cita(crate::CitaDetails {
            entorno_id: e,
            proyecto_id: None,
            title: "Morning standup".to_owned(),
            date: "2026-12-10".to_owned(),
            start_time: "09:00".to_owned(),
            end_time: "10:00".to_owned(),
            location: String::new(),
            notes: String::new(),
            color: AccentColor::Green,
            schedule: crate::CitaSchedule::default(),
        })
        .unwrap();
        ws.add_cita(crate::CitaDetails {
            entorno_id: e,
            proyecto_id: None,
            title: "Client call".to_owned(),
            date: "2026-12-10".to_owned(),
            start_time: "09:30".to_owned(),
            end_time: "10:30".to_owned(),
            location: "Zoom".to_owned(),
            notes: String::new(),
            color: AccentColor::Red,
            schedule: crate::CitaSchedule::default(),
        })
        .unwrap();

        let day = ws.calendar_citas_for_date("2026-12-10", |_| true);
        let day_titles: Vec<&str> = day.iter().map(|c| c.cita.title()).collect();
        assert_eq!(
            day_titles,
            vec!["Morning standup", "Client call", "Afternoon review"]
        );
        assert!(day[0].overlaps);
        assert!(day[1].overlaps);
        assert!(!day[2].overlaps);
        assert_eq!(day[2].project_name, Some("Alpha"));

        let month = ws.calendar_citas_for_month(CalendarMonth::new(2026, 12).unwrap(), |_| true);
        assert_eq!(month["2026-12-10"].len(), 3);
    }
}
