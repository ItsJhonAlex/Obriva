use std::fmt;

pub const MIN_SIZE: f32 = 168.0;
pub const DEFAULT_SIZE: f32 = 260.0;
pub const COLLAPSED_SIZE: f32 = 56.0;
pub const DIVIDER_THICKNESS: f32 = 6.0;
pub const CONTENT_MIN_SIZE: f32 = 220.0;
pub const DEFAULT_WINDOW_WIDTH: f32 = 1024.0;
pub const DEFAULT_WINDOW_HEIGHT: f32 = 680.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SidebarPosition {
    Left,
    Right,
    Top,
    Bottom,
}

impl SidebarPosition {
    pub const ALL: [Self; 4] = [Self::Left, Self::Right, Self::Top, Self::Bottom];

    pub fn is_vertical_bar(self) -> bool {
        matches!(self, Self::Left | Self::Right)
    }

    pub fn shortcut_label(self) -> &'static str {
        match self {
            Self::Left => "Ctrl+Alt+←",
            Self::Right => "Ctrl+Alt+→",
            Self::Top => "Ctrl+Alt+↑",
            Self::Bottom => "Ctrl+Alt+↓",
        }
    }
}

impl fmt::Display for SidebarPosition {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Left => "Izquierda",
            Self::Right => "Derecha",
            Self::Top => "Arriba",
            Self::Bottom => "Abajo",
        })
    }
}

#[derive(Debug, Clone)]
pub struct Sidebar {
    pub position: SidebarPosition,
    pub expanded: bool,
    size: f32,
    pub window_width: f32,
    pub window_height: f32,
    pub dragging: bool,
}

impl Default for Sidebar {
    fn default() -> Self {
        Self {
            position: SidebarPosition::Left,
            expanded: true,
            size: DEFAULT_SIZE,
            window_width: DEFAULT_WINDOW_WIDTH,
            window_height: DEFAULT_WINDOW_HEIGHT,
            dragging: false,
        }
    }
}

impl Sidebar {
    pub fn visible_size(&self) -> f32 {
        if self.expanded {
            self.clamped_size()
        } else {
            COLLAPSED_SIZE
        }
    }

    pub fn stored_size(&self) -> f32 {
        self.size
    }

    /// Thickness of the line or resize handle between sidebar and content.
    pub fn divider_size(&self) -> f32 {
        if self.expanded {
            DIVIDER_THICKNESS
        } else {
            1.0
        }
    }

    /// Outer size (width, height) of the content panel next to the sidebar.
    pub fn content_size(&self) -> (f32, f32) {
        let taken = self.visible_size() + self.divider_size();
        if self.position.is_vertical_bar() {
            ((self.window_width - taken).max(0.0), self.window_height)
        } else {
            (self.window_width, (self.window_height - taken).max(0.0))
        }
    }

    pub fn restore(position: SidebarPosition, expanded: bool, size: f32) -> Self {
        let mut sidebar = Self {
            position,
            expanded,
            size,
            ..Self::default()
        };
        sidebar.size = sidebar.clamped_size();
        sidebar
    }

    pub fn toggle(&mut self) {
        self.expanded = !self.expanded;
        if !self.expanded {
            self.dragging = false;
        }
    }

    pub fn set_position(&mut self, position: SidebarPosition) {
        self.position = position;
        self.size = self.clamped_size();
        self.dragging = false;
    }

    pub fn set_window_size(&mut self, width: f32, height: f32) {
        self.window_width = width.max(1.0);
        self.window_height = height.max(1.0);
        self.size = self.clamped_size();
    }

    pub fn start_drag(&mut self) {
        if self.expanded {
            self.dragging = true;
        }
    }

    pub fn drag_to(&mut self, x: f32, y: f32) {
        if !self.dragging || !self.expanded {
            return;
        }

        let raw = match self.position {
            SidebarPosition::Left => x,
            SidebarPosition::Right => self.window_width - x,
            SidebarPosition::Top => y,
            SidebarPosition::Bottom => self.window_height - y,
        };

        self.size = self.clamp(raw);
    }

    pub fn stop_drag(&mut self) {
        self.dragging = false;
    }

    fn clamped_size(&self) -> f32 {
        self.clamp(self.size)
    }

    fn clamp(&self, size: f32) -> f32 {
        let max = self.max_size();
        size.clamp(MIN_SIZE.min(max), max)
    }

    fn max_size(&self) -> f32 {
        let axis = if self.position.is_vertical_bar() {
            self.window_width
        } else {
            self.window_height
        };

        (axis - CONTENT_MIN_SIZE - DIVIDER_THICKNESS).max(MIN_SIZE)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starts_expanded_on_the_left() {
        let sidebar = Sidebar::default();

        assert_eq!(sidebar.position, SidebarPosition::Left);
        assert!(sidebar.expanded);
        assert_eq!(sidebar.visible_size(), DEFAULT_SIZE);
    }

    #[test]
    fn toggle_collapses_and_restores_expanded_size() {
        let mut sidebar = Sidebar::default();
        sidebar.start_drag();
        sidebar.drag_to(300.0, 0.0);
        sidebar.stop_drag();

        sidebar.toggle();
        assert!(!sidebar.expanded);
        assert_eq!(sidebar.visible_size(), COLLAPSED_SIZE);

        sidebar.toggle();
        assert!(sidebar.expanded);
        assert_eq!(sidebar.visible_size(), 300.0);
    }

    #[test]
    fn drag_resizes_from_each_edge() {
        let mut sidebar = Sidebar::default();

        sidebar.start_drag();
        sidebar.drag_to(310.0, 40.0);
        assert_eq!(sidebar.visible_size(), 310.0);

        sidebar.set_position(SidebarPosition::Right);
        sidebar.start_drag();
        sidebar.drag_to(700.0, 40.0);
        assert_eq!(sidebar.visible_size(), 324.0);

        sidebar.set_position(SidebarPosition::Top);
        sidebar.start_drag();
        sidebar.drag_to(10.0, 210.0);
        assert_eq!(sidebar.visible_size(), 210.0);

        sidebar.set_position(SidebarPosition::Bottom);
        sidebar.start_drag();
        sidebar.drag_to(10.0, 430.0);
        assert_eq!(sidebar.visible_size(), 250.0);
    }

    #[test]
    fn clamp_keeps_sidebar_and_content_usable() {
        let mut sidebar = Sidebar::default();
        sidebar.start_drag();
        sidebar.drag_to(20.0, 0.0);
        assert_eq!(sidebar.visible_size(), MIN_SIZE);

        sidebar.drag_to(2000.0, 0.0);
        let max = DEFAULT_WINDOW_WIDTH - CONTENT_MIN_SIZE - DIVIDER_THICKNESS;
        assert_eq!(sidebar.visible_size(), max);
    }

    #[test]
    fn collapsed_sidebar_is_wide_enough_for_an_initial() {
        let mut sidebar = Sidebar::default();
        sidebar.toggle();

        assert!(sidebar.visible_size() >= 32.0);
    }

    #[test]
    fn content_size_excludes_sidebar_and_divider() {
        let mut sidebar = Sidebar::default();
        assert_eq!(
            sidebar.content_size(),
            (
                DEFAULT_WINDOW_WIDTH - DEFAULT_SIZE - DIVIDER_THICKNESS,
                DEFAULT_WINDOW_HEIGHT
            )
        );

        sidebar.toggle();
        assert_eq!(
            sidebar.content_size().0,
            DEFAULT_WINDOW_WIDTH - COLLAPSED_SIZE - 1.0
        );

        sidebar.toggle();
        sidebar.set_position(SidebarPosition::Top);
        let (width, height) = sidebar.content_size();
        assert_eq!(width, DEFAULT_WINDOW_WIDTH);
        assert!(height < DEFAULT_WINDOW_HEIGHT);
    }

    #[test]
    fn collapsed_sidebar_ignores_drag() {
        let mut sidebar = Sidebar::default();
        sidebar.toggle();
        sidebar.start_drag();
        sidebar.drag_to(400.0, 0.0);

        assert!(!sidebar.dragging);
        assert_eq!(sidebar.visible_size(), COLLAPSED_SIZE);
    }

    #[test]
    fn window_resize_reclamps_expanded_size() {
        let mut sidebar = Sidebar::default();
        sidebar.start_drag();
        sidebar.drag_to(500.0, 0.0);
        sidebar.stop_drag();

        sidebar.set_window_size(500.0, 400.0);
        let max = 500.0 - CONTENT_MIN_SIZE - DIVIDER_THICKNESS;
        assert_eq!(sidebar.visible_size(), max);
    }
}
