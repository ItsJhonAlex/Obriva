//! Responsive breakpoints. Every width and height is in logical pixels and is
//! compared after dividing by the text scale, so 150 % text behaves like a
//! smaller window.

/// Longest comfortable width for task lists.
pub const READING_WIDTH: f32 = 820.0;
/// Longest comfortable width for Settings.
pub const SETTINGS_WIDTH: f32 = 720.0;
/// Width of the selected-day panel when it sits next to the month.
pub const DAY_PANEL_WIDTH: f32 = 320.0;

const CALENDAR_SIDE_MIN_WIDTH: f32 = 920.0;
const CALENDAR_MIN_CELL_HEIGHT: f32 = 64.0;
/// Month title, filters, weekday names and the gaps between them.
const CALENDAR_CHROME_HEIGHT: f32 = 150.0;
const CALENDAR_DAY_NUMBER_HEIGHT: f32 = 36.0;
const CALENDAR_PREVIEW_HEIGHT: f32 = 18.0;
const CALENDAR_MAX_PREVIEWS: usize = 5;

const KANBAN_COLUMN_MIN_WIDTH: f32 = 224.0;
const KANBAN_COLUMN_GAP: f32 = 12.0;

const TIGHT_CONTENT_WIDTH: f32 = 560.0;

/// Space available to the current view, already without its padding.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Viewport {
    pub width: f32,
    pub height: f32,
    /// Text scale, 1.0 at 100 %.
    pub scale: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CalendarLayout {
    /// Month on the left, selected day on the right. Each cell lists up to
    /// `previews` items.
    Side { previews: usize },
    /// Compact month with colour dots, selected day below.
    Stacked,
}

impl Viewport {
    /// Viewport of a content panel of the given outer size.
    pub fn of_panel(width: f32, height: f32, scale: f32) -> Self {
        let (vertical, horizontal) = content_padding(width);
        Self {
            width: (width - horizontal * 2.0).max(0.0),
            height: (height - vertical * 2.0).max(0.0),
            scale: scale.max(0.1),
        }
    }

    /// Width measured in 100 % text pixels.
    pub fn relative_width(self) -> f32 {
        self.width / self.scale
    }

    /// True when at least `width` logical pixels fit at the current text size.
    pub fn fits(self, width: f32) -> bool {
        self.relative_width() >= width
    }

    pub fn calendar(self, weeks: usize) -> CalendarLayout {
        let grid = self.height / self.scale - CALENDAR_CHROME_HEIGHT;
        let cell = grid / weeks.max(1) as f32;
        if !self.fits(CALENDAR_SIDE_MIN_WIDTH) || cell < CALENDAR_MIN_CELL_HEIGHT {
            return CalendarLayout::Stacked;
        }
        let previews = ((cell - CALENDAR_DAY_NUMBER_HEIGHT) / CALENDAR_PREVIEW_HEIGHT) as usize;
        CalendarLayout::Side {
            previews: previews.clamp(1, CALENDAR_MAX_PREVIEWS),
        }
    }

    /// True when the columns do not fit side by side and the board scrolls.
    pub fn kanban_scrolls(self, columns: usize) -> bool {
        let columns = columns.max(1) as f32;
        let needed = columns * KANBAN_COLUMN_MIN_WIDTH + (columns - 1.0) * KANBAN_COLUMN_GAP;
        !self.fits(needed)
    }
}

/// Vertical and horizontal padding of the content panel.
pub fn content_padding(panel_width: f32) -> (f32, f32) {
    if panel_width < TIGHT_CONTENT_WIDTH {
        (16.0, 16.0)
    } else {
        (24.0, 28.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn viewport(width: f32, height: f32) -> Viewport {
        Viewport {
            width,
            height,
            scale: 1.0,
        }
    }

    #[test]
    fn default_window_uses_the_compact_calendar() {
        let panel = Viewport::of_panel(758.0, 680.0, 1.0);
        assert_eq!(panel.width, 702.0);
        assert_eq!(panel.calendar(5), CalendarLayout::Stacked);
    }

    #[test]
    fn wide_window_places_the_day_beside_the_month() {
        assert!(matches!(
            viewport(1200.0, 800.0).calendar(5),
            CalendarLayout::Side { previews } if previews >= 3
        ));
        assert_eq!(viewport(919.0, 800.0).calendar(5), CalendarLayout::Stacked);
    }

    #[test]
    fn short_windows_do_not_squash_the_month() {
        assert_eq!(viewport(1200.0, 400.0).calendar(6), CalendarLayout::Stacked);
    }

    #[test]
    fn six_week_months_list_fewer_items_per_day() {
        let previews = |weeks| match viewport(1200.0, 760.0).calendar(weeks) {
            CalendarLayout::Side { previews } => previews,
            CalendarLayout::Stacked => 0,
        };
        assert!(previews(6) <= previews(5));
        assert!(previews(6) >= 1);
    }

    #[test]
    fn larger_text_behaves_like_a_smaller_window() {
        let mut large = viewport(1000.0, 900.0);
        assert!(matches!(large.calendar(5), CalendarLayout::Side { .. }));
        large.scale = 1.5;
        assert_eq!(large.calendar(5), CalendarLayout::Stacked);
    }

    #[test]
    fn kanban_scrolls_only_when_columns_do_not_fit() {
        assert!(!viewport(702.0, 600.0).kanban_scrolls(3));
        assert!(viewport(702.0, 600.0).kanban_scrolls(4));
        assert!(!viewport(1200.0, 600.0).kanban_scrolls(5));
        assert!(!viewport(300.0, 600.0).kanban_scrolls(0));
    }

    #[test]
    fn narrow_panels_use_tighter_padding() {
        assert_eq!(content_padding(400.0), (16.0, 16.0));
        assert_eq!(content_padding(800.0), (24.0, 28.0));
    }
}
