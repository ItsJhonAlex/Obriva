use crate::sidebar::{Sidebar, SidebarPosition};

pub const MENU_WIDTH: f32 = 228.0;
pub const SUBMENU_WIDTH: f32 = 236.0;
pub const MENU_HEIGHT: f32 = 84.0;
pub const SUBMENU_HEIGHT: f32 = 148.0;
pub const ENTORNO_MENU_WIDTH: f32 = 268.0;
pub const ENTORNO_ITEM_MENU_WIDTH: f32 = 168.0;
pub const ENTORNO_ITEM_MENU_HEIGHT: f32 = 76.0;
pub const TASK_ITEM_MENU_WIDTH: f32 = 208.0;
pub const KANBAN_COLUMN_MENU_WIDTH: f32 = 232.0;
/// Project context menu with Edit, Archive/Restore and Delete.
pub const PROYECTO_ITEM_MENU_HEIGHT: f32 = 110.0;
/// One action of a context menu with the gap below it.
const ITEM_MENU_ROW_HEIGHT: f32 = 33.0;
const ITEM_MENU_CHROME: f32 = 12.0;
const MENU_MARGIN: f32 = 8.0;
const SUBMENU_GAP: f32 = 4.0;
const ENTORNO_SWITCHER_HEIGHT: f32 = 72.0;
pub const ENTORNO_ITEM_HEIGHT: f32 = 36.0;
const ENTORNO_MENU_CHROME: f32 = 42.0;
/// Name field, colour row, two icon rows, button and the gaps between them.
const ENTORNO_FORM_HEIGHT: f32 = 184.0;

#[derive(Debug, Clone, Copy)]
pub struct ContextMenu {
    pub x: f32,
    pub y: f32,
    pub lado_open: bool,
}

impl ContextMenu {
    pub fn open_at(x: f32, y: f32, window_width: f32, window_height: f32) -> Self {
        let (x, y) = clamp_origin(x, y, MENU_WIDTH, MENU_HEIGHT, window_width, window_height);
        Self {
            x,
            y,
            lado_open: false,
        }
    }

    pub fn submenu_origin(&self, window_width: f32, window_height: f32) -> (f32, f32) {
        let open_right =
            self.x + MENU_WIDTH + SUBMENU_GAP + SUBMENU_WIDTH + MENU_MARGIN <= window_width;
        let x = if open_right {
            self.x + MENU_WIDTH + SUBMENU_GAP
        } else {
            self.x - SUBMENU_WIDTH - SUBMENU_GAP
        };

        clamp_origin(
            x,
            self.y,
            SUBMENU_WIDTH,
            SUBMENU_HEIGHT,
            window_width,
            window_height,
        )
    }
}

pub fn entorno_menu_height(
    entorno_count: usize,
    creating: bool,
    has_error: bool,
    editing: bool,
    edit_error: bool,
) -> f32 {
    let list_rows = entorno_count.max(1) as f32;
    let form = if creating {
        ENTORNO_FORM_HEIGHT + if has_error { 26.0 } else { 0.0 }
    } else {
        0.0
    };
    let rename_error = if editing && edit_error { 22.0 } else { 0.0 };

    ENTORNO_MENU_CHROME
        + list_rows * ENTORNO_ITEM_HEIGHT
        + ENTORNO_ITEM_HEIGHT
        + form
        + rename_error
}

pub fn entorno_item_menu_origin(
    x: f32,
    y: f32,
    window_width: f32,
    window_height: f32,
) -> (f32, f32) {
    item_menu_origin(
        x,
        y,
        ENTORNO_ITEM_MENU_WIDTH,
        ENTORNO_ITEM_MENU_HEIGHT,
        window_width,
        window_height,
    )
}

pub fn proyecto_item_menu_origin(
    x: f32,
    y: f32,
    window_width: f32,
    window_height: f32,
) -> (f32, f32) {
    item_menu_origin(
        x,
        y,
        ENTORNO_ITEM_MENU_WIDTH,
        PROYECTO_ITEM_MENU_HEIGHT,
        window_width,
        window_height,
    )
}

/// Context menu of a task with `rows` actions.
pub fn task_item_menu_origin(
    x: f32,
    y: f32,
    rows: usize,
    window_width: f32,
    window_height: f32,
) -> (f32, f32) {
    item_menu_origin(
        x,
        y,
        TASK_ITEM_MENU_WIDTH,
        ITEM_MENU_CHROME + rows as f32 * ITEM_MENU_ROW_HEIGHT,
        window_width,
        window_height,
    )
}

/// Context menu of a Kanban column with `rows` actions.
pub fn kanban_column_menu_origin(
    x: f32,
    y: f32,
    rows: usize,
    window_width: f32,
    window_height: f32,
) -> (f32, f32) {
    item_menu_origin(
        x,
        y,
        KANBAN_COLUMN_MENU_WIDTH,
        ITEM_MENU_CHROME + rows as f32 * ITEM_MENU_ROW_HEIGHT,
        window_width,
        window_height,
    )
}

fn item_menu_origin(
    x: f32,
    y: f32,
    width: f32,
    height: f32,
    window_width: f32,
    window_height: f32,
) -> (f32, f32) {
    clamp_origin(x, y, width, height, window_width, window_height)
}

pub fn capped_entorno_menu_height(
    entorno_count: usize,
    creating: bool,
    has_error: bool,
    editing: bool,
    edit_error: bool,
    sidebar: &Sidebar,
) -> f32 {
    let uncapped = entorno_menu_height(entorno_count, creating, has_error, editing, edit_error);
    uncapped.min(entorno_menu_max_height(sidebar))
}

pub fn entorno_menu_list_height(
    entorno_count: usize,
    creating: bool,
    has_error: bool,
    editing: bool,
    edit_error: bool,
    sidebar: &Sidebar,
) -> f32 {
    let natural = entorno_count.max(1) as f32 * ENTORNO_ITEM_HEIGHT;
    let chrome =
        entorno_menu_height(entorno_count, creating, has_error, editing, edit_error) - natural;
    let available = capped_entorno_menu_height(
        entorno_count,
        creating,
        has_error,
        editing,
        edit_error,
        sidebar,
    ) - chrome;

    natural.min(available.max(ENTORNO_ITEM_HEIGHT))
}

fn entorno_menu_max_height(sidebar: &Sidebar) -> f32 {
    let reserved = if sidebar.position.is_vertical_bar() {
        ENTORNO_SWITCHER_HEIGHT
    } else {
        sidebar.visible_size()
    };

    (sidebar.window_height - reserved - MENU_MARGIN * 2.0).max(120.0)
}

pub fn entorno_menu_origin(sidebar: &Sidebar, menu_height: f32) -> (f32, f32) {
    let sidebar_size = sidebar.visible_size();
    let (x, y) = match sidebar.position {
        SidebarPosition::Left => (
            MENU_MARGIN,
            sidebar.window_height - ENTORNO_SWITCHER_HEIGHT - menu_height - MENU_MARGIN,
        ),
        SidebarPosition::Right => (
            sidebar.window_width - sidebar_size + MENU_MARGIN,
            sidebar.window_height - ENTORNO_SWITCHER_HEIGHT - menu_height - MENU_MARGIN,
        ),
        SidebarPosition::Top => (
            sidebar.window_width - ENTORNO_MENU_WIDTH - MENU_MARGIN,
            sidebar_size + MENU_MARGIN,
        ),
        SidebarPosition::Bottom => (
            sidebar.window_width - ENTORNO_MENU_WIDTH - MENU_MARGIN,
            sidebar.window_height - sidebar_size - menu_height - MENU_MARGIN,
        ),
    };

    clamp_origin(
        x,
        y,
        ENTORNO_MENU_WIDTH,
        menu_height,
        sidebar.window_width,
        sidebar.window_height,
    )
}

fn clamp_origin(
    x: f32,
    y: f32,
    width: f32,
    height: f32,
    window_width: f32,
    window_height: f32,
) -> (f32, f32) {
    let max_x = (window_width - width - MENU_MARGIN).max(MENU_MARGIN);
    let max_y = (window_height - height - MENU_MARGIN).max(MENU_MARGIN);

    (x.clamp(MENU_MARGIN, max_x), y.clamp(MENU_MARGIN, max_y))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_menu_inside_the_window() {
        let menu = ContextMenu::open_at(1000.0, 660.0, 1024.0, 680.0);

        assert!(menu.x + MENU_WIDTH <= 1024.0);
        assert!(menu.y + MENU_HEIGHT <= 680.0);
        assert!(menu.x >= MENU_MARGIN);
        assert!(menu.y >= MENU_MARGIN);
    }

    #[test]
    fn opens_submenu_to_the_left_when_needed() {
        let menu = ContextMenu {
            x: 800.0,
            y: 40.0,
            lado_open: true,
        };
        let (x, _) = menu.submenu_origin(1024.0, 680.0);

        assert!(x + SUBMENU_WIDTH <= menu.x);
    }

    #[test]
    fn places_entorno_menu_above_the_left_switcher() {
        let sidebar = Sidebar::default();
        let height = entorno_menu_height(2, false, false, false, false);
        let (x, y) = entorno_menu_origin(&sidebar, height);

        assert_eq!(x, MENU_MARGIN);
        assert!(y + height <= sidebar.window_height - ENTORNO_SWITCHER_HEIGHT);
        assert!(y >= MENU_MARGIN);
    }

    #[test]
    fn caps_entorno_menu_height_when_there_are_many_entornos() {
        let sidebar = Sidebar::default();
        let uncapped = entorno_menu_height(24, false, false, false, false);
        let capped = capped_entorno_menu_height(24, false, false, false, false, &sidebar);
        let (_, y) = entorno_menu_origin(&sidebar, capped);

        assert!(uncapped > sidebar.window_height);
        assert!(capped < uncapped);
        assert!(capped <= sidebar.window_height - ENTORNO_SWITCHER_HEIGHT - MENU_MARGIN * 2.0);
        assert!(y + capped <= sidebar.window_height - ENTORNO_SWITCHER_HEIGHT);
        assert!(y >= MENU_MARGIN);
    }
}
