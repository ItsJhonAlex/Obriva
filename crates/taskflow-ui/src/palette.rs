//! State of the command palette: what was typed and which row is selected.
//! The rows themselves come from the desktop shell.

use taskflow_core::TareaId;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PaletteMode {
    /// Commands plus a search over the whole workspace.
    Search,
    /// Pick the project that receives a task.
    MoveTarea(TareaId),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Palette {
    mode: PaletteMode,
    query: String,
    selected: usize,
}

impl Palette {
    pub fn new(mode: PaletteMode) -> Self {
        Self {
            mode,
            query: String::new(),
            selected: 0,
        }
    }

    pub fn mode(&self) -> PaletteMode {
        self.mode
    }

    pub fn query(&self) -> &str {
        &self.query
    }

    /// New text means new rows, so the best match is selected again.
    pub fn set_query(&mut self, query: impl Into<String>) {
        self.query = query.into();
        self.selected = 0;
    }

    /// Selected row among `rows`, or `None` when there are none.
    pub fn selected(&self, rows: usize) -> Option<usize> {
        (rows > 0).then(|| self.selected.min(rows - 1))
    }

    /// Moves the selection by one row and wraps around the ends.
    pub fn step(&mut self, down: bool, rows: usize) {
        let Some(current) = self.selected(rows) else {
            return;
        };
        self.selected = match (down, current) {
            (true, current) => (current + 1) % rows,
            (false, 0) => rows - 1,
            (false, current) => current - 1,
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selection_wraps_and_survives_a_shorter_list() {
        let mut palette = Palette::new(PaletteMode::Search);
        assert_eq!(palette.selected(0), None);
        palette.step(true, 0);
        assert_eq!(palette.selected(3), Some(0));

        palette.step(false, 3);
        assert_eq!(palette.selected(3), Some(2));
        assert_eq!(palette.selected(2), Some(1));
        palette.step(true, 3);
        assert_eq!(palette.selected(3), Some(0));
    }

    #[test]
    fn typing_goes_back_to_the_best_match() {
        let mut palette = Palette::new(PaletteMode::MoveTarea(TareaId::new(7)));
        palette.step(true, 5);
        palette.set_query("casa");
        assert_eq!(palette.query(), "casa");
        assert_eq!(palette.selected(5), Some(0));
        assert_eq!(palette.mode(), PaletteMode::MoveTarea(TareaId::new(7)));
    }
}
