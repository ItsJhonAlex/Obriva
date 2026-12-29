use taskflow_core::{CalendarMonth, ProyectoId, add_days, today_iso};

use crate::navigation::Direction;

/// UI state of the monthly Calendar view.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CalendarState {
    open: bool,
    visible_month: CalendarMonth,
    selected_date: String,
    show_completed: bool,
    quick_add_draft: String,
    quick_add_project: Option<ProyectoId>,
    quick_add_error: Option<String>,
}

impl Default for CalendarState {
    fn default() -> Self {
        let today = today_iso();
        Self {
            open: false,
            visible_month: CalendarMonth::from_iso_date(&today)
                .unwrap_or_else(CalendarMonth::current),
            selected_date: today,
            show_completed: false,
            quick_add_draft: String::new(),
            quick_add_project: None,
            quick_add_error: None,
        }
    }
}

impl CalendarState {
    pub fn is_open(&self) -> bool {
        self.open
    }

    /// Opens the calendar on `today`.
    pub fn open(&mut self, today: &str) {
        self.open = true;
        self.go_to_today(today);
    }

    pub fn close(&mut self) {
        self.open = false;
        self.quick_add_error = None;
    }

    pub fn visible_month(&self) -> CalendarMonth {
        self.visible_month
    }

    pub fn selected_date(&self) -> &str {
        &self.selected_date
    }

    pub fn prev_month(&mut self) {
        self.visible_month = self.visible_month.prev();
        self.sync_selected_date_to_visible_month();
    }

    pub fn next_month(&mut self) {
        self.visible_month = self.visible_month.next();
        self.sync_selected_date_to_visible_month();
    }

    fn sync_selected_date_to_visible_month(&mut self) {
        let day = taskflow_core::parse_iso_date(&self.selected_date)
            .map(|(_, _, day)| day)
            .unwrap_or(1);
        let month = self.visible_month;
        let max_day = taskflow_core::month_length(month.year, u32::from(month.month));
        let clamped = day.min(max_day);
        self.selected_date =
            taskflow_core::format_iso_date(month.year, u32::from(month.month), clamped);
    }

    /// Selects `today` and shows its month.
    pub fn go_to_today(&mut self, today: &str) {
        if let Some(month) = CalendarMonth::from_iso_date(today) {
            self.selected_date = today.to_owned();
            self.visible_month = month;
            self.quick_add_error = None;
        }
    }

    /// Selects a day; days of adjacent months switch the visible month.
    pub fn select_date(&mut self, iso_date: &str) {
        if let Some(month) = CalendarMonth::from_iso_date(iso_date) {
            self.selected_date = iso_date.to_owned();
            self.visible_month = month;
            self.quick_add_error = None;
        }
    }

    /// Moves the selected day, one week for up and down.
    pub fn step_day(&mut self, direction: Direction) {
        let days = match direction {
            Direction::Up => -7,
            Direction::Down => 7,
            Direction::Left => -1,
            Direction::Right => 1,
        };
        if let Some(date) = add_days(&self.selected_date, days) {
            self.select_date(&date);
        }
    }

    pub fn show_completed(&self) -> bool {
        self.show_completed
    }

    pub fn toggle_show_completed(&mut self) {
        self.show_completed = !self.show_completed;
    }

    pub fn quick_add_draft(&self) -> &str {
        &self.quick_add_draft
    }

    pub fn set_quick_add_draft(&mut self, draft: impl Into<String>) {
        self.quick_add_draft = draft.into();
        self.quick_add_error = None;
    }

    pub fn clear_quick_add_draft(&mut self) {
        self.quick_add_draft.clear();
        self.quick_add_error = None;
    }

    pub fn quick_add_project(&self) -> Option<ProyectoId> {
        self.quick_add_project
    }

    pub fn set_quick_add_project(&mut self, project: Option<ProyectoId>) {
        self.quick_add_project = project;
        self.quick_add_error = None;
    }

    /// Resolves the quick-add target: the picked project, otherwise the active
    /// project, otherwise the first available project.
    pub fn quick_add_target(
        &self,
        active: Option<ProyectoId>,
        available: &[ProyectoId],
    ) -> Option<ProyectoId> {
        if let Some(picked) = self.quick_add_project
            && available.contains(&picked)
        {
            return Some(picked);
        }
        if let Some(active) = active
            && available.contains(&active)
        {
            return Some(active);
        }
        available.first().copied()
    }

    pub fn quick_add_error(&self) -> Option<&str> {
        self.quick_add_error.as_deref()
    }

    pub fn set_quick_add_error(&mut self, error: impl Into<String>) {
        self.quick_add_error = Some(error.into());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use taskflow_core::is_valid_iso_date;

    #[test]
    fn opens_and_closes_the_calendar() {
        let mut state = CalendarState::default();
        assert!(!state.is_open());
        assert!(is_valid_iso_date(state.selected_date()));
        assert_eq!(
            CalendarMonth::from_iso_date(state.selected_date()),
            Some(state.visible_month())
        );
        state.open("2026-12-27");
        assert!(state.is_open());
        assert_eq!(state.selected_date(), "2026-12-27");
        assert_eq!(state.visible_month(), CalendarMonth::new(2026, 12).unwrap());
        state.close();
        assert!(!state.is_open());
    }

    #[test]
    fn opening_the_calendar_jumps_to_today() {
        let mut state = CalendarState::default();
        state.select_date("2026-11-03");
        state.open("2026-12-27");
        assert_eq!(state.selected_date(), "2026-12-27");
        assert_eq!(state.visible_month(), CalendarMonth::new(2026, 12).unwrap());
    }

    #[test]
    fn navigates_months_across_year_boundaries() {
        let mut state = CalendarState::default();
        state.select_date("2026-12-15");
        state.next_month();
        assert_eq!(state.visible_month(), CalendarMonth::new(2027, 1).unwrap());
        assert_eq!(state.selected_date(), "2027-01-15");
        state.prev_month();
        state.prev_month();
        assert_eq!(state.visible_month(), CalendarMonth::new(2026, 11).unwrap());
        state.next_month();
        assert_eq!(state.visible_month(), CalendarMonth::new(2026, 12).unwrap());
    }

    #[test]
    fn jumps_back_to_today() {
        let mut state = CalendarState::default();
        state.select_date("2025-03-10");
        state.next_month();
        state.go_to_today("2026-12-27");
        assert_eq!(state.selected_date(), "2026-12-27");
        assert_eq!(state.visible_month(), CalendarMonth::new(2026, 12).unwrap());
    }

    #[test]
    fn selecting_adjacent_month_day_switches_visible_month() {
        let mut state = CalendarState::default();
        state.select_date("2026-12-15");
        state.select_date("2027-01-02");
        assert_eq!(state.selected_date(), "2027-01-02");
        assert_eq!(state.visible_month(), CalendarMonth::new(2027, 1).unwrap());
        state.select_date("2026-11-30");
        assert_eq!(state.visible_month(), CalendarMonth::new(2026, 11).unwrap());
        // Invalid dates are ignored.
        state.select_date("2026-02-30");
        assert_eq!(state.selected_date(), "2026-11-30");
    }

    #[test]
    fn arrows_move_the_selected_day_across_months() {
        let mut state = CalendarState::default();
        state.select_date("2026-12-28");
        state.step_day(Direction::Down);
        assert_eq!(state.selected_date(), "2027-01-04");
        assert_eq!(state.visible_month(), CalendarMonth::new(2027, 1).unwrap());
        state.step_day(Direction::Up);
        state.step_day(Direction::Left);
        assert_eq!(state.selected_date(), "2026-12-27");
        state.step_day(Direction::Right);
        assert_eq!(state.selected_date(), "2026-12-28");
    }

    #[test]
    fn completed_toggle_and_draft_reset() {
        let mut state = CalendarState::default();
        assert!(!state.show_completed());
        state.toggle_show_completed();
        assert!(state.show_completed());
        state.set_quick_add_draft("Buy milk");
        state.set_quick_add_error("empty");
        assert_eq!(state.quick_add_error(), Some("empty"));
        state.set_quick_add_draft("Buy bread");
        assert_eq!(state.quick_add_error(), None);
        state.clear_quick_add_draft();
        assert_eq!(state.quick_add_draft(), "");
    }

    #[test]
    fn quick_add_target_prefers_picked_then_active_then_first() {
        let p1 = ProyectoId::new(1);
        let p2 = ProyectoId::new(2);
        let p3 = ProyectoId::new(3);
        let available = [p1, p2, p3];
        let mut state = CalendarState::default();

        assert_eq!(state.quick_add_target(Some(p2), &available), Some(p2));
        assert_eq!(state.quick_add_target(None, &available), Some(p1));
        assert_eq!(state.quick_add_target(None, &[]), None);

        state.set_quick_add_project(Some(p3));
        assert_eq!(state.quick_add_project(), Some(p3));
        assert_eq!(state.quick_add_target(Some(p2), &available), Some(p3));
        assert_eq!(state.quick_add_target(Some(p2), &[p1, p2]), Some(p2));
        assert_eq!(state.quick_add_target(Some(p3), &[p1, p2]), Some(p1));
    }
}
