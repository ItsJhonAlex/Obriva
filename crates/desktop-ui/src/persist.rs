use taskflow_core::Workspace;
use taskflow_store::UiPrefs;
use taskflow_ui::sidebar::{Sidebar, SidebarPosition};

#[derive(Debug, Clone, PartialEq)]
pub struct PersistSnapshot {
    pub workspace: Workspace,
    pub prefs: UiPrefs,
}

pub fn sidebar_position_key(position: SidebarPosition) -> &'static str {
    match position {
        SidebarPosition::Left => "Left",
        SidebarPosition::Right => "Right",
        SidebarPosition::Top => "Top",
        SidebarPosition::Bottom => "Bottom",
    }
}

pub fn sidebar_position_from_key(value: &str) -> SidebarPosition {
    match value {
        "Right" => SidebarPosition::Right,
        "Top" => SidebarPosition::Top,
        "Bottom" => SidebarPosition::Bottom,
        _ => SidebarPosition::Left,
    }
}

pub fn snapshot(
    workspace: &Workspace,
    selected_entorno: Option<taskflow_core::EntornoId>,
    selected_proyecto: Option<taskflow_core::ProyectoId>,
    sidebar: &Sidebar,
) -> PersistSnapshot {
    PersistSnapshot {
        workspace: workspace.clone(),
        prefs: UiPrefs {
            selected_entorno,
            selected_proyecto,
            sidebar_position: sidebar_position_key(sidebar.position).to_owned(),
            sidebar_expanded: sidebar.expanded,
            sidebar_size: sidebar.stored_size(),
            // The app adds what it keeps outside the sidebar and selection.
            ..UiPrefs::default()
        },
    }
}

pub fn should_write(
    live_cursor_move: bool,
    current: &PersistSnapshot,
    last_persisted: &PersistSnapshot,
) -> bool {
    !live_cursor_move && current != last_persisted
}

#[cfg(test)]
mod tests {
    use super::*;
    use taskflow_core::Workspace;
    use taskflow_ui::sidebar::Sidebar;

    fn empty_snapshot() -> PersistSnapshot {
        snapshot(&Workspace::new(), None, None, &Sidebar::default())
    }

    #[test]
    fn skips_writes_when_only_the_cursor_moved() {
        let last = empty_snapshot();
        let mut sidebar = Sidebar::default();
        sidebar.start_drag();
        sidebar.drag_to(300.0, 0.0);
        let current = snapshot(&Workspace::new(), None, None, &sidebar);

        assert_ne!(current, last);
        assert!(!should_write(true, &current, &last));
        assert!(should_write(false, &current, &last));
    }

    #[test]
    fn skips_writes_when_persisted_state_is_unchanged() {
        let snapshot = empty_snapshot();
        assert!(!should_write(false, &snapshot, &snapshot));
    }

    #[test]
    fn writes_when_rich_task_fields_change() {
        let mut workspace = Workspace::new();
        let e = workspace.create_entorno("Personal").unwrap();
        let p = workspace.create_proyecto(e, "Obriva").unwrap();
        let t = workspace.create_tarea(p, "Task").unwrap();
        let last = snapshot(&workspace, Some(e), Some(p), &Sidebar::default());

        workspace
            .update_tarea(
                t,
                taskflow_core::TareaDetails {
                    title: "Task".into(),
                    priority: taskflow_core::Priority::High,
                    due_date: Some("2026-12-31".into()),
                    notes: "Important".into(),
                    tags: vec!["work".into()],
                    recurrence: taskflow_core::Recurrence::None,
                },
            )
            .unwrap();
        let current = snapshot(&workspace, Some(e), Some(p), &Sidebar::default());
        assert!(should_write(false, &current, &last));
    }

    #[test]
    fn writes_when_workspace_data_changes() {
        let last = empty_snapshot();
        let mut workspace = Workspace::new();
        workspace.create_entorno("Personal").unwrap();
        let current = snapshot(&workspace, None, None, &Sidebar::default());

        assert!(should_write(false, &current, &last));
    }

    #[test]
    fn writes_when_appearance_or_custom_columns_change() {
        let mut workspace = Workspace::new();
        let e = workspace.create_entorno("Personal").unwrap();
        let p = workspace.create_proyecto(e, "Obriva").unwrap();
        let last = snapshot(&workspace, Some(e), Some(p), &Sidebar::default());

        workspace
            .set_proyecto_appearance(p, taskflow_core::AccentColor::Purple, Some("★".into()))
            .unwrap();
        let after_style = snapshot(&workspace, Some(e), Some(p), &Sidebar::default());
        assert!(should_write(false, &after_style, &last));

        workspace.add_kanban_column(p, "QA", false).unwrap();
        let after_col = snapshot(&workspace, Some(e), Some(p), &Sidebar::default());
        assert!(should_write(false, &after_col, &after_style));
    }

    #[test]
    fn writes_when_subtareas_change() {
        let mut workspace = Workspace::new();
        let e = workspace.create_entorno("Work").unwrap();
        let p = workspace.create_proyecto(e, "Obriva").unwrap();
        let t = workspace.create_tarea(p, "Ship").unwrap();
        let last = snapshot(&workspace, Some(e), Some(p), &Sidebar::default());

        let s = workspace.create_subtarea(t, "Tests").unwrap();
        let after_add = snapshot(&workspace, Some(e), Some(p), &Sidebar::default());
        assert!(should_write(false, &after_add, &last));

        workspace.toggle_subtarea(t, s).unwrap();
        let after_toggle = snapshot(&workspace, Some(e), Some(p), &Sidebar::default());
        assert!(should_write(false, &after_toggle, &after_add));
    }
}
