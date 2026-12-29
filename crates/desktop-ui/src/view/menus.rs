use std::borrow::Cow;

use iced::widget::{button, column, container, mouse_area, opaque, pin, row, space};
use iced::{Color, Element, Fill, Length};
use taskflow_core::{Entorno, KanbanColumnDef};
use taskflow_ui::menu::{
    ContextMenu, ENTORNO_ITEM_HEIGHT, ENTORNO_ITEM_MENU_WIDTH, ENTORNO_MENU_WIDTH,
    KANBAN_COLUMN_MENU_WIDTH, MENU_WIDTH, SUBMENU_WIDTH, TASK_ITEM_MENU_WIDTH,
    capped_entorno_menu_height, entorno_menu_list_height, entorno_menu_origin,
    kanban_column_menu_origin, task_item_menu_origin,
};
use taskflow_ui::sidebar::{Sidebar, SidebarPosition};

use super::agenda::quick_add_projects;
use super::components::{caption, error_text, label, scroll, strong};
use super::dialogs::create_entorno_form;
use super::panels::{EntornoPanel, TaskPanel};
use super::pickers::stepper;
use super::sidebar::{entorno_avatar, entorno_badge_label};
use crate::app::{KanbanColumnMenu, TareaItemMenu};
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

pub(super) fn tarea_context_menu<'a>(
    sidebar: &Sidebar,
    menu: TareaItemMenu,
    tareas: TaskPanel<'a>,
) -> Element<'a, Message> {
    let s = strings();
    let id = menu.id;
    let workspace = tareas.workspace();
    let Some(tarea) = workspace.tarea(id) else {
        return space().into();
    };

    let mut actions = vec![
        menu_action(s.edit(), "", Message::StartEditTarea),
        menu_action(s.duplicate(), "", Message::DuplicateTarea(id)),
    ];
    let other_projects = quick_add_projects(workspace)
        .iter()
        .any(|(proyecto, _)| *proyecto != tarea.proyecto_id());
    if other_projects {
        let message = Message::OpenMoveTarea(id);
        actions.push(menu_action(s.move_to_proyecto(), "", message));
    }
    if workspace.is_tarea_completed(tarea) {
        let message = Message::SetTareaArchived(id, true);
        actions.push(menu_action(s.archive_proyecto(), "", message));
    }
    let (can_up, can_down) = workspace.tarea_order_bounds(id).unwrap_or((false, false));
    if can_up {
        let message = Message::MoveMenuTareaOrder(-1);
        actions.push(menu_action(s.move_task_up(), "↑", message));
    }
    if can_down {
        let message = Message::MoveMenuTareaOrder(1);
        actions.push(menu_action(s.move_task_down(), "↓", message));
    }
    if let Some(current) = tarea.column_id() {
        for column in tareas.columns_of_selected_proyecto() {
            if column.id() != current {
                actions.push(menu_action(
                    s.move_to_column_name(column.name()),
                    "",
                    Message::MoveKanbanTarea(column.id()),
                ));
            }
        }
    }
    actions.push(delete_action(s.delete(), Message::DeleteTarea));

    let origin = task_item_menu_origin(
        menu.x,
        menu.y,
        actions.len(),
        sidebar.window_width,
        sidebar.window_height,
    );
    menu_surface(column(actions).spacing(2), TASK_ITEM_MENU_WIDTH, origin)
}

pub(super) fn kanban_column_context_menu<'a>(
    sidebar: &Sidebar,
    menu: KanbanColumnMenu,
    tareas: TaskPanel<'a>,
) -> Element<'a, Message> {
    let s = strings();
    let id = menu.id;
    let columns = tareas.columns_of_selected_proyecto();
    let Some(position) = columns.iter().position(|column| column.id() == id) else {
        return space().into();
    };
    let is_done = columns[position].is_done();

    let mut actions = vec![menu_action(
        s.rename_column(),
        "",
        Message::StartRenameKanbanColumn,
    )];
    if position > 0 {
        let message = Message::MoveKanbanColumn(id, -1);
        actions.push(menu_action(s.move_column_left(), "", message));
    }
    if position + 1 < columns.len() {
        let message = Message::MoveKanbanColumn(id, 1);
        actions.push(menu_action(s.move_column_right(), "", message));
    }
    actions.push(menu_action(
        if is_done {
            s.unmark_done_column()
        } else {
            s.mark_done_column()
        },
        if is_done { "✓" } else { "" },
        Message::ToggleKanbanColumnDone(id),
    ));
    let cards = tareas
        .of_selected_proyecto()
        .iter()
        .filter(|tarea| tarea.column_id() == Some(id))
        .count();
    actions.push(limit_row(columns[position], cards));
    if columns.len() > 1 {
        let message = Message::DeleteKanbanColumn(id);
        actions.push(delete_action(s.delete_column(), message));
    }

    let origin = kanban_column_menu_origin(
        menu.x,
        menu.y,
        actions.len(),
        sidebar.window_width,
        sidebar.window_height,
    );
    menu_surface(column(actions).spacing(2), KANBAN_COLUMN_MENU_WIDTH, origin)
}

/// Card limit of a column. A new one starts at the cards it already has, and
/// going below one removes it.
fn limit_row<'a>(column: &KanbanColumnDef, cards: usize) -> Element<'a, Message> {
    let id = column.id();
    let limit = column.limit();
    let fewer = limit.map(|limit| Some(limit - 1).filter(|limit| *limit > 0));
    let more = match limit {
        Some(limit) => limit.saturating_add(1),
        None => u16::try_from(cards.max(1)).unwrap_or(u16::MAX),
    };
    let value = limit.map_or_else(|| "—".to_owned(), |limit| limit.to_string());
    container(
        row![
            label(strings().card_limit(), CONTROL, text_color()).width(Fill),
            stepper(
                "−",
                fewer.map(|limit| Message::SetKanbanColumnLimit(id, limit))
            ),
            strong(value, CONTROL, text_color()),
            stepper("+", Some(Message::SetKanbanColumnLimit(id, Some(more)))),
        ]
        .spacing(4)
        .align_y(iced::Center),
    )
    .padding(iced::Padding::from([2, 4]).left(10))
    .into()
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
