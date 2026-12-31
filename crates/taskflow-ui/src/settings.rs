//! Categories of the Settings page and how they are laid out.

use crate::layout::{SETTINGS_WIDTH, Viewport};

/// Width of the list of categories beside the page.
pub const NAV_WIDTH: f32 = 168.0;
pub const NAV_GAP: f32 = 24.0;
/// Narrowest page that still sits beside the categories.
const MIN_PAGE_BESIDE_NAV: f32 = 560.0;
/// Below this page width each control moves under its name.
const ROW_WIDTH: f32 = 520.0;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Category {
    #[default]
    General,
    Tasks,
    Assistants,
    Data,
    About,
}

impl Category {
    pub const ALL: [Self; 5] = [
        Self::General,
        Self::Tasks,
        Self::Assistants,
        Self::Data,
        Self::About,
    ];
}

/// Sizes are in pixels at 100 % text.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Layout {
    /// Categories beside the page, or above it as tabs.
    pub side_nav: bool,
    /// Controls to the right of their names, or under them.
    pub rows: bool,
    /// Widest the whole view gets.
    pub max_width: f32,
}

impl Layout {
    pub fn of(viewport: Viewport) -> Self {
        let nav = NAV_WIDTH + NAV_GAP;
        let side_nav = viewport.fits(nav + MIN_PAGE_BESIDE_NAV);
        let taken = if side_nav { nav } else { 0.0 };
        Self {
            side_nav,
            rows: viewport.fits(taken + ROW_WIDTH),
            max_width: taken + SETTINGS_WIDTH,
        }
    }
}

/// Splits `Ctrl+Y / Ctrl+Shift+Z` into alternatives of keys. `Ctrl+,` keeps
/// its comma.
pub fn key_combinations(shortcut: &str) -> Vec<Vec<&str>> {
    shortcut
        .split(" / ")
        .map(|keys| keys.split('+').map(str::trim).collect())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn layout(width: f32, scale: f32) -> Layout {
        Layout::of(Viewport {
            width,
            height: 600.0,
            scale,
        })
    }

    #[test]
    fn wide_views_list_categories_beside_the_page() {
        let wide = layout(1100.0, 1.0);
        assert!(wide.side_nav && wide.rows);
        assert_eq!(wide.max_width, NAV_WIDTH + NAV_GAP + SETTINGS_WIDTH);
    }

    #[test]
    fn narrower_views_use_tabs_and_then_stack_controls() {
        let medium = layout(700.0, 1.0);
        assert!(!medium.side_nav && medium.rows);
        assert_eq!(medium.max_width, SETTINGS_WIDTH);

        let narrow = layout(400.0, 1.0);
        assert!(!narrow.side_nav && !narrow.rows);
    }

    #[test]
    fn larger_text_needs_more_room() {
        assert!(!layout(1000.0, 1.5).side_nav);
    }

    #[test]
    fn shortcuts_split_into_keys() {
        assert_eq!(key_combinations("Ctrl+,"), [["Ctrl", ","]]);
        assert_eq!(
            key_combinations("Ctrl+Y / Ctrl+Shift+Z"),
            [vec!["Ctrl", "Y"], vec!["Ctrl", "Shift", "Z"]]
        );
        assert_eq!(key_combinations("Esc"), [["Esc"]]);
    }
}
