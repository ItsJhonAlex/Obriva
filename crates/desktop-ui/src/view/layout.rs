use iced::widget::{column, container, mouse_area, row, space, stack, text};
use iced::{mouse, Border, Element, Fill, Length};
use taskflow_ui::menu::ContextMenu;
use taskflow_ui::sidebar::{Sidebar, SidebarPosition, DIVIDER_THICKNESS};

use super::checklist;
use super::dialogs::{confirm_delete_backdrop, confirm_delete_dialog};
use super::kanban::kanban_drag_ghost;
use super::menus::{
    entorno_item_menu, entorno_menu, entorno_menu_backdrop, menu_backdrop, menu_panel,
    proyecto_context_menu, proyecto_item_menu_backdrop, tarea_context_menu, tarea_item_menu_backdrop,
    lado_submenu,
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
    let sidebar_panel = sidebar_panel(sidebar, entornos, proyectos);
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
            background: Some(CONTENT_BG.into()),
            text_color: Some(TEXT),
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
            proyecto_context_menu(x, y)
        ]
        .width(Fill)
        .height(Fill)
        .into()
    } else if let Some((x, y)) = menus.tarea_item {
        stack![
            shell,
            tarea_item_menu_backdrop(),
            tarea_context_menu(x, y, menus.tarea_kanban_column)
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
            .width(if vertical {
                Length::Fixed(1.0)
            } else {
                Fill
            })
            .height(if vertical {
                Fill
            } else {
                Length::Fixed(1.0)
            })
            .into();
    }

    let color = if sidebar.dragging {
        DIVIDER_ACTIVE
    } else {
        DIVIDER_BG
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
        (_, Some(proyecto)) => checklist::task_board(proyecto.name(), tareas),
        (Some(entorno), None) if proyectos.of_selected_entorno().is_empty() => column![
            text(entorno.name()).size(22).color(TEXT),
            text("Este entorno todavía no tiene proyectos.")
                .size(14)
                .color(MUTED),
        ]
        .spacing(8)
        .into(),
        (Some(entorno), None) => column![
            text(entorno.name()).size(22).color(TEXT),
            text("Selecciona un proyecto de este entorno.")
                .size(14)
                .color(MUTED),
        ]
        .spacing(8)
        .into(),
        (None, None) => column![
            text("Entornos").size(22).color(TEXT),
            text("Crea un entorno como Personal, Trabajo o Pareja para empezar.")
                .size(14)
                .color(MUTED),
        ]
        .spacing(8)
        .into(),
    };

    let content: Element<'_, Message> = if let Some(error) = persist_error {
        column![text(error).size(13).color(DANGER), body]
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
            background: Some(CONTENT_BG.into()),
            text_color: Some(TEXT),
            ..container::Style::default()
        })
        .into()
}
