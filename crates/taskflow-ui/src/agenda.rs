use taskflow_core::{AgendaBucket, AgendaScope, ProyectoId};

/// UI state of the cross-project Today / Agenda view.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgendaState {
    open: bool,
    scope: AgendaScope,
    show_completed: bool,
    collapsed: [bool; 6],
    quick_title: String,
    quick_project: Option<ProyectoId>,
    quick_error: Option<String>,
}

impl Default for AgendaState {
    fn default() -> Self {
        Self {
            open: false,
            scope: AgendaScope::AllUpcoming,
            show_completed: false,
            collapsed: [false; 6],
            quick_title: String::new(),
            quick_project: None,
            quick_error: None,
        }
    }
}

impl AgendaState {
    pub fn is_open(&self) -> bool {
        self.open
    }

    pub fn open(&mut self) {
        self.open = true;
    }

    pub fn close(&mut self) {
        self.open = false;
        self.quick_error = None;
    }

    pub fn scope(&self) -> AgendaScope {
        self.scope
    }

    pub fn set_scope(&mut self, scope: AgendaScope) {
        self.scope = scope;
    }

    pub fn show_completed(&self) -> bool {
        self.show_completed
    }

    pub fn toggle_show_completed(&mut self) {
        self.show_completed = !self.show_completed;
    }

    pub fn is_collapsed(&self, bucket: AgendaBucket) -> bool {
        self.collapsed[bucket.index()]
    }

    pub fn toggle_collapsed(&mut self, bucket: AgendaBucket) {
        let slot = &mut self.collapsed[bucket.index()];
        *slot = !*slot;
    }

    pub fn quick_title(&self) -> &str {
        &self.quick_title
    }

    pub fn set_quick_title(&mut self, title: impl Into<String>) {
        self.quick_title = title.into();
        self.quick_error = None;
    }

    pub fn clear_quick_title(&mut self) {
        self.quick_title.clear();
        self.quick_error = None;
    }

    /// Project explicitly picked for quick-add, if it still exists.
    pub fn quick_project(&self) -> Option<ProyectoId> {
        self.quick_project
    }

    pub fn set_quick_project(&mut self, project: Option<ProyectoId>) {
        self.quick_project = project;
        self.quick_error = None;
    }

    /// Resolves the quick-add target: the picked project, otherwise the active
    /// project, otherwise the first available project.
    pub fn quick_add_target(
        &self,
        active: Option<ProyectoId>,
        available: &[ProyectoId],
    ) -> Option<ProyectoId> {
        if let Some(picked) = self.quick_project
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

    pub fn quick_error(&self) -> Option<&str> {
        self.quick_error.as_deref()
    }

    pub fn set_quick_error(&mut self, error: impl Into<String>) {
        self.quick_error = Some(error.into());
    }
}

/// Target due date when quickly rescheduling a task from the agenda.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RescheduleTarget {
    Today,
    Tomorrow,
}

impl RescheduleTarget {
    pub fn day_offset(self) -> i64 {
        match self {
            Self::Today => 0,
            Self::Tomorrow => 1,
        }
    }
}

/// Quick triage action offered on an agenda row, if any.
pub fn quick_reschedule_for(bucket: AgendaBucket, completed: bool) -> Option<RescheduleTarget> {
    if completed {
        return None;
    }
    match bucket {
        AgendaBucket::Overdue | AgendaBucket::Unscheduled => Some(RescheduleTarget::Today),
        AgendaBucket::Today => Some(RescheduleTarget::Tomorrow),
        AgendaBucket::Tomorrow | AgendaBucket::ThisWeek | AgendaBucket::Later => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opens_and_closes_the_agenda() {
        let mut state = AgendaState::default();
        assert!(!state.is_open());
        state.open();
        assert!(state.is_open());
        state.close();
        assert!(!state.is_open());
    }

    #[test]
    fn scope_and_completed_toggle_change_state() {
        let mut state = AgendaState::default();
        assert_eq!(state.scope(), AgendaScope::AllUpcoming);
        state.set_scope(AgendaScope::Next7Days);
        assert_eq!(state.scope(), AgendaScope::Next7Days);
        assert!(!state.show_completed());
        state.toggle_show_completed();
        assert!(state.show_completed());
        state.toggle_show_completed();
        assert!(!state.show_completed());
    }

    #[test]
    fn groups_collapse_independently() {
        let mut state = AgendaState::default();
        state.toggle_collapsed(AgendaBucket::Later);
        assert!(state.is_collapsed(AgendaBucket::Later));
        assert!(!state.is_collapsed(AgendaBucket::Today));
        state.toggle_collapsed(AgendaBucket::Later);
        assert!(!state.is_collapsed(AgendaBucket::Later));
    }

    #[test]
    fn quick_add_target_prefers_picked_then_active_then_first() {
        let p1 = ProyectoId::new(1);
        let p2 = ProyectoId::new(2);
        let p3 = ProyectoId::new(3);
        let available = [p1, p2, p3];
        let mut state = AgendaState::default();

        assert_eq!(state.quick_add_target(Some(p2), &available), Some(p2));
        assert_eq!(state.quick_add_target(None, &available), Some(p1));
        assert_eq!(state.quick_add_target(None, &[]), None);

        state.set_quick_project(Some(p3));
        assert_eq!(state.quick_add_target(Some(p2), &available), Some(p3));
        // A picked project that no longer exists falls back.
        assert_eq!(state.quick_add_target(Some(p2), &[p1, p2]), Some(p2));
        // An active project that is not available falls back to the first.
        assert_eq!(state.quick_add_target(Some(p3), &[p1, p2]), Some(p1));
    }

    #[test]
    fn quick_title_and_error_reset() {
        let mut state = AgendaState::default();
        state.set_quick_title("Buy milk");
        state.set_quick_error("empty");
        assert_eq!(state.quick_error(), Some("empty"));
        state.set_quick_title("Buy bread");
        assert_eq!(state.quick_error(), None);
        state.clear_quick_title();
        assert_eq!(state.quick_title(), "");
    }

    #[test]
    fn quick_reschedule_offers_triage_actions() {
        assert_eq!(
            quick_reschedule_for(AgendaBucket::Overdue, false),
            Some(RescheduleTarget::Today)
        );
        assert_eq!(
            quick_reschedule_for(AgendaBucket::Today, false),
            Some(RescheduleTarget::Tomorrow)
        );
        assert_eq!(
            quick_reschedule_for(AgendaBucket::Unscheduled, false),
            Some(RescheduleTarget::Today)
        );
        assert_eq!(quick_reschedule_for(AgendaBucket::Tomorrow, false), None);
        assert_eq!(quick_reschedule_for(AgendaBucket::Overdue, true), None);
        assert_eq!(RescheduleTarget::Today.day_offset(), 0);
        assert_eq!(RescheduleTarget::Tomorrow.day_offset(), 1);
    }
}
