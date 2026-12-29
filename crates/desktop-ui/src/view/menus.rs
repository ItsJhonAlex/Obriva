use std::borrow::Cow;

use iced::widget::{Column, button, column, container, mouse_area, opaque, pin, row, space};
use iced::{Color, Element, Fill, Length};
use taskflow_core::{Entorno, KanbanColumnDef, KanbanColumnId};
use taskflow_ui::menu::{
    ContextMenu, ENTORNO_ITEM_HEIGHT, ENTORNO_ITEM_MENU_WIDTH, ENTORNO_MENU_WIDTH,
    KANBAN_ITEM_MENU_WIDTH, MENU_WIDTH, SUBMENU_WIDTH, capped_entorno_menu_height,
    entorno_menu_list_height, entorno_menu_origin,
};
use taskflow_ui::sidebar::{Sidebar, SidebarPosition};

use super::components::{caption, error_text, label, scroll, strong};
use super::dialogs::create_entorno_form;
use super::panels::EntornoPanel;
use super::sidebar::{entorno_avatar, entorno_badge_label};
use crate::message::Message;
use crate::theme::*;

/// Row corners, concentric with the menu around them.
const ROW_RADIUS: f32 = RADIUS_MENU - 6.0;

/// Invisible layer that closes the menu above it and stops the content below
/// from reacting to the pointer.
pub(super) fn backdrop<'a>(on_dismiss: Message) -> Element<'a, Message> {
    opaque(
        mouse_area(space().width(Fill).height(Fill))
            .on_press(on_dismiss.clone())
            .on_right_press(on_dismiss),
    )
}

fn menu_surface<'a>(
    content: impl Into<Element<'a, Message>>,
    width: f32,
    (x, y): (f32, f32),
) -> Element<'a, Message> {
    pin(opaque(
        container(content)
            .width(Length::Fixed(width))
            .padding(6)
            .style(|_| floating_style(RADIUS_MENU)),
    ))
    .x(x)
    .y(y)
    .into()
}

fn menu_row<'a>(
    name: impl Into<Cow<'a, str>>,
    color: Color,
    trailing: &'a str,
    message: Message,
) -> Element<'a, Message> {
    button(
        row![
            label(name, CONTROL, color).width(Fill),
            label(trailing, META, muted()),
        ]
        .align_y(iced::Center),
    )
    .width(Fill)
    .padding([7, 10])
    .on_press(message)
    .style(|_, status| ghost_button(Color::TRANSPARENT, ROW_RADIUS, status))
    .into()
}

fn menu_action<'a>(
    name: impl Into<Cow<'a, str>>,
    trailing: &'a str,
    message: Message,
) -> Element<'a, Message> {
    menu_row(name, text_color(), trailing, message)
}

fn delete_action<'a>(name: &'a str, message: Message) -> Element<'a, Message> {
    menu_row(name, danger(), "", message)
}

pub(super) fn entorno_menu<'a>(
    sidebar: &'a Sidebar,
    entornos: EntornoPanel<'a>,
) -> Element<'a, Message> {
    let s = strings();
    let count = entornos.entornos.len();
    let has_error = entornos.error.is_some();
    let editing = entornos.editing.is_some();
    let edit_error = entornos.edit_error.is_some();
    let height = capped_entorno_menu_height(
        count,
        entornos.creating,
        has_error,
        editing,
        edit_error,
        sidebar,
    );
    let list_height = entorno_menu_list_height(
        count,
        entornos.creating,
        has_error,
        editing,
        edit_error,
        sidebar,
    );

    let list: Element<'_, Message> = if entornos.entornos.is_empty() {
        container(caption(s.empty_entornos()))
            .padding([4, 10])
            .into()
    } else {
        let mut items = column([]).spacing(2).width(Fill);
        for entorno in entornos.entornos {
            items = items.push(entorno_menu_item(entorno, entornos));
            if entornos.editing == Some(entorno.id())
                && let Some(error) = entornos.edit_error
            {
                items = items.push(error_text(error));
            }
        }
        if count as f32 * ENTORNO_ITEM_HEIGHT > list_height {
            scroll(items).height(Length::Fixed(list_height)).into()
        } else {
            items.into()
        }
    };

    let mut content = column![
        container(caption(s.entornos())).padding([4, 10]),
        list,
        menu_action(
            format!("+  {}", s.new_entorno()),
            "",
            Message::StartCreateEntorno
        ),
    ]
    .spacing(4)
    .width(Fill);
    if entornos.creating {
        content = content.push(create_entorno_form(entornos));
    }

    menu_surface(
        content,
        ENTORNO_MENU_WIDTH,
        entorno_menu_origin(sidebar, height),
    )
}

fn entorno_menu_item<'a>(entorno: &'a Entorno, panel: EntornoPanel<'a>) -> Element<'a, Message> {
    let selected = panel.selected == Some(entorno.id());
    let badge = entorno_badge_label(entorno.name(), entorno.icon());
    let name = if selected {
        strong(entorno.name(), CONTROL, text_color())
    } else {
        label(entorno.name(), CONTROL, text_color())
    };

    mouse_area(
        button(
            row![
                entorno_avatar(badge, entorno.color()),
                name.width(Fill),
                label(if selected { "✓" } else { "" }, CONTROL, accent_ink()),
            ]
            .spacing(10)
            .align_y(iced::Center),
        )
        .width(Fill)
        .padding([6, 8])
        .on_press(Message::SelectEntorno(entorno.id()))
        .style(move |_, status| {
            let resting = if selected {
                selected_bg()
            } else {
                Color::TRANSPARENT
            };
            ghost_button(resting, ROW_RADIUS, status)
        }),
    )
    .on_right_press(Message::OpenEntornoItemMenu(entorno.id()))
    .into()
}

pub(super) fn entorno_item_menu(x: f32, y: f32) -> Element<'static, Message> {
    let s = strings();
    menu_surface(
        column![
            menu_action(s.edit(), "", Message::StartEditEntorno),
            delete_action(s.delete(), Message::DeleteEntorno),
        ]
        .spacing(2),
        ENTORNO_ITEM_MENU_WIDTH,
        (x, y),
    )
}

pub(super) fn proyecto_context_menu(
    x: f32,
    y: f32,
    id: Option<taskflow_core::ProyectoId>,
    archived: bool,
) -> Element<'static, Message> {
    let s = strings();
    let mut actions = column![menu_action(s.edit(), "", Message::StartEditProyecto)].spacing(2);
    if let Some(id) = id {
        actions = actions.push(menu_action(
            if archived {
                s.unarchive_proyecto()
            } else {
                s.archive_proyecto()
            },
            "",
            Message::SetProyectoArchived(id, !archived),
        ));
    }
    menu_surface(
        actions.push(delete_action(s.delete(), Message::DeleteProyecto)),
        ENTORNO_ITEM_MENU_WIDTH,
        (x, y),
    )
}

fn reorder_actions<'a>(
    mut actions: Column<'a, Message>,
    (can_up, can_down): (bool, bool),
) -> Column<'a, Message> {
    let s = strings();
    if can_up {
        actions = actions.push(menu_action(
            s.move_task_up(),
            "↑",
            Message::MoveMenuTareaOrder(-1),
        ));
    }
    if can_down {
        actions = actions.push(menu_action(
            s.move_task_down(),
            "↓",
            Message::MoveMenuTareaOrder(1),
        ));
    }
    actions
}

pub(super) fn tarea_context_menu<'a>(
    x: f32,
    y: f32,
    kanban_column: Option<KanbanColumnId>,
    project_columns: &[&'a KanbanColumnDef],
    order_bounds: (bool, bool),
) -> Element<'a, Message> {
    let s = strings();
    let mut actions = reorder_actions(
        column![menu_action(s.edit(), "", Message::StartEditTarea)].spacing(2),
        order_bounds,
    );
    if let Some(current) = kanban_column {
        for column in project_columns.iter().filter(|col| col.id() != current) {
            actions = actions.push(menu_action(
                s.move_to_column_name(column.name()),
                "",
                Message::MoveKanbanTarea(column.id()),
            ));
        }
    }
    menu_surface(
        actions.push(delete_action(s.delete(), Message::DeleteTarea)),
        if kanban_column.is_some() {
            KANBAN_ITEM_MENU_WIDTH
        } else {
            ENTORNO_ITEM_MENU_WIDTH
        },
        (x, y),
    )
}

pub(super) fn kanban_column_context_menu<'a>(
    x: f32,
    y: f32,
    col_id: KanbanColumnId,
    project_columns: &[&'a KanbanColumnDef],
) -> Element<'a, Message> {
    let s = strings();
    let Some(position) = project_columns.iter().position(|col| col.id() == col_id) else {
        return space().into();
    };
    let is_done = project_columns[position].is_done();
    let total = project_columns.len();

    let mut actions = column![menu_action(
        s.rename_column(),
        "",
        Message::StartRenameKanbanColumn,
    )]
    .spacing(2);
    if position > 0 {
        actions = actions.push(menu_action(
            s.move_column_left(),
            "",
            Message::MoveKanbanColumn(col_id, -1),
        ));
    }
    if position + 1 < total {
        actions = actions.push(menu_action(
            s.move_column_right(),
            "",
            Message::MoveKanbanColumn(col_id, 1),
        ));
    }
    actions = actions.push(menu_action(
        if is_done {
            s.unmark_done_column()
        } else {
            s.mark_done_column()
        },
        if is_done { "✓" } else { "" },
        Message::ToggleKanbanColumnDone(col_id),
    ));
    if total > 1 {
        actions = actions.push(delete_action(
            s.delete_column(),
            Message::DeleteKanbanColumn(col_id),
        ));
    }

    menu_surface(actions, KANBAN_ITEM_MENU_WIDTH + 30.0, (x, y))
}

pub(super) fn menu_panel<'a>(sidebar: &'a Sidebar, menu: &'a ContextMenu) -> Element<'a, Message> {
    let s = strings();
    let toggle = if sidebar.expanded {
        s.collapse()
    } else {
        s.expand()
    };
    menu_surface(
        column![
            menu_action(toggle, "Ctrl+B", Message::ToggleSidebar),
            lado_entry(menu.lado_open),
        ]
        .spacing(2),
        MENU_WIDTH,
        (menu.x, menu.y),
    )
}

pub(super) fn lado_submenu<'a>(
    sidebar: &'a Sidebar,
    menu: &'a ContextMenu,
) -> Element<'a, Message> {
    let items = SidebarPosition::ALL.map(|position| {
        let name = strings().sidebar_position(position);
        let name = if position == sidebar.position {
            format!("✓  {name}")
        } else {
            format!("     {name}")
        };
        menu_action(
            name,
            position.shortcut_label(),
            Message::SetSidebarPosition(position),
        )
    });
    menu_surface(
        column(items).spacing(2),
        SUBMENU_WIDTH,
        menu.submenu_origin(sidebar.window_width, sidebar.window_height),
    )
}

fn lado_entry(open: bool) -> Element<'static, Message> {
    mouse_area(
        button(
            row![
                label(strings().side(), CONTROL, text_color()).width(Fill),
                label("▸", CONTROL, muted()),
            ]
            .align_y(iced::Center),
        )
        .width(Fill)
        .padding([7, 10])
        .on_press(Message::OpenLadoSubmenu)
        .style(move |_, status| {
            let resting = if open { hover_bg() } else { Color::TRANSPARENT };
            ghost_button(resting, ROW_RADIUS, status)
        }),
    )
    .on_enter(Message::OpenLadoSubmenu)
    .into()
}
