use iced::widget::{column, container, mouse_area, row, space, stack, text};
use iced::{Border, Element, Fill, Length, mouse};
use taskflow_ui::menu::ContextMenu;
use taskflow_ui::sidebar::{DIVIDER_THICKNESS, Sidebar, SidebarPosition};

use super::checklist;
use super::dialogs::{
    appearance_editor_backdrop, appearance_editor_dialog, cita_editor_backdrop, cita_editor_dialog,
    confirm_delete_backdrop, confirm_delete_cita_backdrop, confirm_delete_cita_dialog,
    confirm_delete_dialog, task_editor_backdrop, task_editor_dialog,
};
use super::kanban::kanban_drag_ghost;
use super::menus::{
    entorno_item_menu, entorno_menu, entorno_menu_backdrop, kanban_column_context_menu,
    kanban_column_menu_backdrop, lado_submenu, menu_backdrop, menu_panel, proyecto_context_menu,
    proyecto_item_menu_backdrop, tarea_context_menu, tarea_item_menu_backdrop,
};
pub use super::panels::{EntornoPanel, OverlayMenus, ProjectPanel, TaskPanel};
use super::sidebar::sidebar_panel;
use crate::message::Message;
use crate::theme::*;

pub fn main_layout<'a>(
    sidebar: &'a Sidebar,
    menu: Option<&'a ContextMenu>,
    entornos: EntornoPanel<'a>,
    proyectos: ProjectPanel<'a>,
    tareas: TaskPanel<'a>,
    menus: OverlayMenus,
    persist_error: Option<&'a str>,
) -> Element<'a, Message> {
    let sidebar_panel = sidebar_panel(sidebar, entornos, proyectos, tareas);
    let content = content_panel(entornos, proyectos, tareas, persist_error);

    let body: Element<'_, Message> = if sidebar.position.is_vertical_bar() {
        let divider = vertical_divider(sidebar);
        match sidebar.position {
            SidebarPosition::Left => row![sidebar_panel, divider, content]
                .width(Fill)
                .height(Fill)
                .into(),
            SidebarPosition::Right => row![content, divider, sidebar_panel]
                .width(Fill)
                .height(Fill)
                .into(),
            SidebarPosition::Top | SidebarPosition::Bottom => unreachable!(),
        }
    } else {
        let divider = horizontal_divider(sidebar);
        match sidebar.position {
            SidebarPosition::Top => column![sidebar_panel, divider, content]
                .width(Fill)
                .height(Fill)
                .into(),
            SidebarPosition::Bottom => column![content, divider, sidebar_panel]
                .width(Fill)
                .height(Fill)
                .into(),
            SidebarPosition::Left | SidebarPosition::Right => unreachable!(),
        }
    };

    let shell = container(body)
        .width(Fill)
        .height(Fill)
        .style(|_| container::Style {
            background: Some(content_bg().into()),
            text_color: Some(text_color()),
            ..container::Style::default()
        });

    if let Some((name, proyecto_count)) = entornos.confirm_delete {
        stack![
            shell,
            confirm_delete_backdrop(),
            confirm_delete_dialog(name, proyecto_count)
        ]
        .width(Fill)
        .height(Fill)
        .into()
    } else if let Some(title) = tareas.confirm_delete_cita {
        stack![
            shell,
            confirm_delete_cita_backdrop(),
            confirm_delete_cita_dialog(title)
        ]
        .width(Fill)
        .height(Fill)
        .into()
    } else if entornos.editing.is_some() {
        stack![
            shell,
            appearance_editor_backdrop(Message::CancelEditEntorno),
            appearance_editor_dialog(
                strings().edit_entorno_title(),
                strings().entorno_name(),
                entornos.rename_input_id,
                entornos.edit_draft,
                entornos.edit_color,
                entornos.edit_icon,
                entornos.edit_error,
                Message::EntornoRenameChanged,
                Message::EntornoEditColorChanged,
                Message::EntornoEditIconChanged,
                Message::SaveEntornoRename,
                Message::CancelEditEntorno,
            )
        ]
        .width(Fill)
        .height(Fill)
        .into()
    } else if proyectos.editing.is_some() {
        stack![
            shell,
            appearance_editor_backdrop(Message::CancelEditProyecto),
            appearance_editor_dialog(
                strings().edit_proyecto_title(),
                strings().proyecto_name(),
                proyectos.rename_input_id,
                proyectos.edit_draft,
                proyectos.edit_color,
                proyectos.edit_icon,
                proyectos.edit_error,
                Message::ProyectoRenameChanged,
                Message::ProyectoEditColorChanged,
                Message::ProyectoEditIconChanged,
                Message::SaveProyectoRename,
                Message::CancelEditProyecto,
            )
        ]
        .width(Fill)
        .height(Fill)
        .into()
    } else if let Some(editor) = tareas.task_editor {
        let subtareas = tareas
            .tareas
            .iter()
            .find(|t| t.id() == editor.id)
            .map(taskflow_core::Tarea::subtareas)
            .unwrap_or(&[]);
        stack![
            shell,
            task_editor_backdrop(),
            task_editor_dialog(
                editor,
                subtareas,
                tareas.editor_title_input_id,
                tareas.editor_tag_input_id,
            )
        ]
        .width(Fill)
        .height(Fill)
        .into()
    } else if let Some(editor) = tareas.cita_editor {
        stack![
            shell,
            cita_editor_backdrop(),
            cita_editor_dialog(
                editor,
                entornos.entornos,
                proyectos.proyectos,
                tareas.cita_title_input_id,
                tareas.cita_date_input_id,
                tareas.cita_start_input_id,
                tareas.cita_end_input_id,
                tareas.cita_location_input_id,
            )
        ]
        .width(Fill)
        .height(Fill)
        .into()
    } else if let Some(menu) = menu {
        let mut layers = stack![shell, menu_backdrop()];
        layers = layers.push(menu_panel(sidebar, menu));
        if menu.lado_open {
            layers = layers.push(lado_submenu(sidebar, menu));
        }
        layers.width(Fill).height(Fill).into()
    } else if entornos.menu_open {
        let mut layers = stack![
            shell,
            entorno_menu_backdrop(),
            entorno_menu(sidebar, entornos)
        ];
        if let Some((x, y)) = menus.entorno_item {
            layers = layers.push(entorno_item_menu(x, y));
        }
        layers.width(Fill).height(Fill).into()
    } else if let Some((x, y)) = menus.proyecto_item {
        stack![
            shell,
            proyecto_item_menu_backdrop(),
            proyecto_context_menu(x, y, menus.proyecto_menu_id, menus.proyecto_archived,)
        ]
        .width(Fill)
        .height(Fill)
        .into()
    } else if let Some((col_id, x, y)) = menus.kanban_column_menu {
        let project_cols = tareas.columns_of_selected_proyecto();
        stack![
            shell,
            kanban_column_menu_backdrop(),
            kanban_column_context_menu(x, y, col_id, &project_cols)
        ]
        .width(Fill)
        .height(Fill)
        .into()
    } else if let Some((x, y)) = menus.tarea_item {
        let project_cols = tareas.columns_of_selected_proyecto();
        stack![
            shell,
            tarea_item_menu_backdrop(),
            tarea_context_menu(
                x,
                y,
                menus.tarea_kanban_column,
                &project_cols,
                menus.tarea_order_bounds,
            )
        ]
        .width(Fill)
        .height(Fill)
        .into()
    } else if let Some(id) = tareas.dragging {
        stack![shell, kanban_drag_ghost(tareas, id)]
            .width(Fill)
            .height(Fill)
            .into()
    } else {
        shell.into()
    }
}

pub(super) fn vertical_divider(sidebar: &Sidebar) -> Element<'_, Message> {
    divider(sidebar, true)
}

pub(super) fn horizontal_divider(sidebar: &Sidebar) -> Element<'_, Message> {
    divider(sidebar, false)
}

pub(super) fn divider(sidebar: &Sidebar, vertical: bool) -> Element<'_, Message> {
    if !sidebar.expanded {
        return space()
            .width(if vertical { Length::Fixed(1.0) } else { Fill })
            .height(if vertical { Fill } else { Length::Fixed(1.0) })
            .into();
    }

    let color = if sidebar.dragging {
        divider_active()
    } else {
        divider_bg()
    };

    let handle = container(space())
        .width(if vertical {
            Length::Fixed(DIVIDER_THICKNESS)
        } else {
            Fill
        })
        .height(if vertical {
            Fill
        } else {
            Length::Fixed(DIVIDER_THICKNESS)
        })
        .style(move |_| container::Style {
            background: Some(color.into()),
            border: Border {
                color,
                width: 0.0,
                radius: 0.0.into(),
            },
            ..container::Style::default()
        });

    let interaction = if vertical {
        mouse::Interaction::ResizingHorizontally
    } else {
        mouse::Interaction::ResizingVertically
    };

    mouse_area(handle)
        .on_press(Message::StartSidebarResize)
        .interaction(interaction)
        .into()
}

pub(super) fn content_panel<'a>(
    entornos: EntornoPanel<'a>,
    proyectos: ProjectPanel<'a>,
    tareas: TaskPanel<'a>,
    persist_error: Option<&'a str>,
) -> Element<'a, Message> {
    let entorno = entornos
        .selected
        .and_then(|id| entornos.entornos.iter().find(|entorno| entorno.id() == id));
    let proyecto = proyectos.selected_proyecto();

    let body: Element<'_, Message> = match (entorno, proyecto) {
        _ if tareas.settings_open => super::settings::settings_view(tareas.settings),
        _ if tareas.calendar.state.is_open() => super::calendar::calendar_view(tareas.calendar),
        _ if tareas.agenda.state.is_open() => super::agenda::agenda_view(tareas.agenda),
        (_, Some(proyecto)) => checklist::task_board(proyecto, tareas),
        (Some(entorno), None) if proyectos.of_selected_entorno().is_empty() => column![
            text(entorno.name()).size(scaled(22.0)).color(text_color()),
            text(strings().empty_entorno_proyectos())
                .size(scaled(14.0))
                .color(muted()),
        ]
        .spacing(8)
        .into(),
        (Some(entorno), None) => column![
            text(entorno.name()).size(scaled(22.0)).color(text_color()),
            text(strings().select_proyecto())
                .size(scaled(14.0))
                .color(muted()),
        ]
        .spacing(8)
        .into(),
        (None, None) => column![
            text(strings().entornos())
                .size(scaled(22.0))
                .color(text_color()),
            text(strings().start_hint())
                .size(scaled(14.0))
                .color(muted()),
        ]
        .spacing(8)
        .into(),
    };

    let content: Element<'_, Message> = if let Some(error) = persist_error {
        column![text(error).size(scaled(13.0)).color(danger()), body]
            .spacing(12)
            .into()
    } else {
        body
    };

    container(content)
        .width(Fill)
        .height(Fill)
        .padding(20)
        .style(|_| container::Style {
            background: Some(content_bg().into()),
            text_color: Some(text_color()),
            ..container::Style::default()
        })
        .into()
}
