//! Bounded undo / redo history for workspace snapshots.

/// Default maximum number of undo steps kept in memory.
pub const DEFAULT_HISTORY_CAPACITY: usize = 50;

/// Two stacks of snapshots: `undo` holds previous states, `redo` holds
/// states that were undone. Recording a new edit clears `redo`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct History<T> {
    undo: Vec<T>,
    redo: Vec<T>,
    capacity: usize,
}

impl<T> Default for History<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> History<T> {
    pub fn new() -> Self {
        Self::with_capacity(DEFAULT_HISTORY_CAPACITY)
    }

    /// A history that keeps at most `capacity` undo steps (at least one).
    pub fn with_capacity(capacity: usize) -> Self {
        Self {
            undo: Vec::new(),
            redo: Vec::new(),
            capacity: capacity.max(1),
        }
    }

    pub fn capacity(&self) -> usize {
        self.capacity
    }

    /// Records the state *before* an edit. Drops the oldest step when full and
    /// clears the redo stack, because the new edit branches off.
    pub fn record(&mut self, previous_state: T) {
        self.redo.clear();
        if self.undo.len() >= self.capacity {
            let excess = self.undo.len() + 1 - self.capacity;
            self.undo.drain(..excess);
        }
        self.undo.push(previous_state);
    }

    /// Returns the previous state, moving `current_state` onto the redo stack.
    pub fn undo(&mut self, current_state: T) -> Option<T> {
        let previous = self.undo.pop()?;
        self.redo.push(current_state);
        Some(previous)
    }

    /// Returns the next state, moving `current_state` onto the undo stack.
    pub fn redo(&mut self, current_state: T) -> Option<T> {
        let next = self.redo.pop()?;
        if self.undo.len() >= self.capacity {
            let excess = self.undo.len() + 1 - self.capacity;
            self.undo.drain(..excess);
        }
        self.undo.push(current_state);
        Some(next)
    }

    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }

    pub fn undo_len(&self) -> usize {
        self.undo.len()
    }

    pub fn redo_len(&self) -> usize {
        self.redo.len()
    }

    pub fn clear(&mut self) {
        self.undo.clear();
        self.redo.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starts_empty_with_default_capacity() {
        let history: History<i32> = History::new();
        assert!(!history.can_undo());
        assert!(!history.can_redo());
        assert_eq!(history.undo_len(), 0);
        assert_eq!(history.redo_len(), 0);
        assert_eq!(history.capacity(), DEFAULT_HISTORY_CAPACITY);
        assert_eq!(DEFAULT_HISTORY_CAPACITY, 50);
    }

    #[test]
    fn undo_and_redo_round_trip() {
        let mut history = History::new();
        history.record(0);
        history.record(1);
        assert_eq!(history.undo_len(), 2);

        assert_eq!(history.undo(2), Some(1));
        assert_eq!(history.undo(1), Some(0));
        assert_eq!(history.undo(0), None);
        assert_eq!(history.redo_len(), 2);

        assert_eq!(history.redo(0), Some(1));
        assert_eq!(history.redo(1), Some(2));
        assert_eq!(history.redo(2), None);
        assert!(history.can_undo());
        assert!(!history.can_redo());
    }

    #[test]
    fn capacity_drops_the_oldest_steps() {
        let mut history = History::with_capacity(3);
        for state in 0..5 {
            history.record(state);
        }
        assert_eq!(history.undo_len(), 3);
        assert_eq!(history.undo(5), Some(4));
        assert_eq!(history.undo(4), Some(3));
        assert_eq!(history.undo(3), Some(2));
        assert_eq!(history.undo(2), None);
    }

    #[test]
    fn new_edit_after_undo_clears_redo() {
        let mut history = History::new();
        history.record("a");
        assert_eq!(history.undo("b"), Some("a"));
        assert!(history.can_redo());

        history.record("a");
        assert!(!history.can_redo());
        assert_eq!(history.redo_len(), 0);
        assert_eq!(history.redo("c"), None);
    }

    #[test]
    fn clear_empties_both_stacks() {
        let mut history = History::new();
        history.record(1);
        history.record(2);
        history.undo(3);
        history.clear();
        assert!(!history.can_undo());
        assert!(!history.can_redo());
    }
}
