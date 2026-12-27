use iced::widget::{
    button, column, mouse_area, pin, row, scrollable, space, text,
};
use iced::{Color, Element, Fill, Length};
use taskflow_core::{Entorno, KanbanColumnDef, KanbanColumnId};
use taskflow_ui::menu::{
    ContextMenu, ENTORNO_ITEM_HEIGHT, ENTORNO_ITEM_MENU_WIDTH, ENTORNO_MENU_WIDTH,
    KANBAN_ITEM_MENU_WIDTH, MENU_WIDTH, SUBMENU_WIDTH, capped_entorno_menu_height,
    entorno_menu_list_height, entorno_menu_origin,
};
use taskflow_ui::sidebar::{Sidebar, SidebarPosition};

use super::dialogs::create_entorno_form;
use super::panels::EntornoPanel;
use super::sidebar::{entorno_avatar, entorno_badge_label};
use crate::message::Message;
use crate::theme::*;

pub(super) fn entorno_menu_backdrop<'a>() -> Element<'a, Message> {
    mouse_area(space().width(Fill).height(Fill))
        .on_press(Message::CloseEntornoMenu)
        .on_right_press(Message::CloseEntornoMenu)
        .into()
}

pub(super) fn entorno_menu<'a>(
    sidebar: &'a Sidebar,
    entornos: EntornoPanel<'a>,
) -> Element<'a, Message> {
    let height = capped_entorno_menu_height(
        entornos.entornos.len(),
        entornos.creating,
        entornos.error.is_some(),
        entornos.editing.is_some(),
        entornos.edit_error.is_some(),
        sidebar,
    );
    let list_height = entorno_menu_list_height(
        entornos.entornos.len(),
        entornos.creating,
        entornos.error.is_some(),
        entornos.editing.is_some(),
        entornos.edit_error.is_some(),
        sidebar,
    );
    let (x, y) = entorno_menu_origin(sidebar, height);

    let list: Element<'_, Message> = if entornos.entornos.is_empty() {
        text(strings().empty_entornos())
            .size(scaled(12.0))
            .color(muted())
            .into()
    } else {
        let mut items = column([]).spacing(2).width(Fill);
        for entorno in entornos.entornos {
            items = items.push(entorno_menu_item(entorno, entornos));
            if entornos.editing == Some(entorno.id())
                && let Some(error) = entornos.edit_error
            {
                items = items.push(text(error).size(scaled(12.0)).color(danger()));
            }
        }
        let natural = entornos.entornos.len() as f32 * ENTORNO_ITEM_HEIGHT;
        if natural > list_height {
            scrollable(items)
                .height(Length::Fixed(list_height))
                .width(Fill)
                .into()
        } else {
            items.into()
        }
    };

    let mut content = column![
        text(strings().entornos()).size(scaled(12.0)).color(muted()),
        list,
        button(
            row![
                text("+").size(scaled(14.0)).color(text_color()),
                text(strings().new_entorno())
                    .size(scaled(13.0))
                    .color(text_color()),
            ]
            .spacing(8)
            .align_y(iced::Center),
        )
        .width(Fill)
        .padding([7, 10])
        .on_press(Message::StartCreateEntorno)
        .style(|_, status| menu_button_style(Color::TRANSPARENT, status)),
    ]
    .spacing(8)
    .width(Fill);

    if entornos.creating {
        content = content.push(create_entorno_form(entornos));
    }

    pin(menu_surface(content, ENTORNO_MENU_WIDTH))
        .x(x)
        .y(y)
        .into()
}

pub(super) fn entorno_menu_item<'a>(
    entorno: &'a Entorno,
    panel: EntornoPanel<'a>,
) -> Element<'a, Message> {
    let selected = panel.selected == Some(entorno.id());
    let badge = entorno_badge_label(entorno.name(), entorno.icon());
    let color = entorno.color();

    mouse_area(
        button(
            row![
                entorno_avatar(badge, color),
                text(entorno.name()).size(scaled(13.0)).color(text_color()),
                space().width(Fill),
                text(if selected { "✓" } else { "" })
                    .size(scaled(13.0))
                    .color(text_color()),
            ]
            .spacing(8)
            .align_y(iced::Center),
        )
        .width(Fill)
        .padding([6, 8])
        .on_press(Message::SelectEntorno(entorno.id()))
        .style(move |_, status| {
            menu_button_style(
                if selected {
                    selected_bg()
                } else {
                    Color::TRANSPARENT
                },
                status,
            )
        }),
    )
    .on_right_press(Message::OpenEntornoItemMenu(entorno.id()))
    .into()
}

pub(super) fn entorno_item_menu(x: f32, y: f32) -> Element<'static, Message> {
    item_context_menu(x, y, Message::StartEditEntorno, Message::DeleteEntorno)
}

pub(super) fn proyecto_context_menu(
    x: f32,
    y: f32,
    id: Option<taskflow_core::ProyectoId>,
    archived: bool,
) -> Element<'static, Message> {
    let archive_action: Element<'static, Message> = match id {
        Some(id) => menu_action(
            if archived {
                strings().unarchive_proyecto()
            } else {
                strings().archive_proyecto()
            },
            "",
            Message::SetProyectoArchived(id, !archived),
        ),
        None => space().into(),
    };
    let panel = menu_surface(
        column![
            menu_action(strings().edit(), "", Message::StartEditProyecto),
            archive_action,
            button(
                row![text(strings().delete()).size(scaled(13.0)).color(danger())]
                    .align_y(iced::Center),
            )
            .width(Fill)
            .padding([7, 10])
            .on_press(Message::DeleteProyecto)
            .style(|_, status| menu_button_style(Color::TRANSPARENT, status)),
        ]
        .spacing(2),
        ENTORNO_ITEM_MENU_WIDTH,
    );

    pin(panel).x(x).y(y).into()
}

fn reorder_actions<'a>(
    actions: iced::widget::Column<'a, Message>,
    (can_up, can_down): (bool, bool),
) -> iced::widget::Column<'a, Message> {
    let mut actions = actions;
    if can_up {
        actions = actions.push(menu_action(
            strings().move_task_up(),
            "↑",
            Message::MoveMenuTareaOrder(-1),
        ));
    }
    if can_down {
        actions = actions.push(menu_action(
            strings().move_task_down(),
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
    let Some(current) = kanban_column else {
        let actions = reorder_actions(
            column![menu_action(strings().edit(), "", Message::StartEditTarea)].spacing(2),
            order_bounds,
        )
        .push(
            button(
                row![text(strings().delete()).size(scaled(13.0)).color(danger())]
                    .align_y(iced::Center),
            )
            .width(Fill)
            .padding([7, 10])
            .on_press(Message::DeleteTarea)
            .style(|_, status| menu_button_style(Color::TRANSPARENT, status)),
        );
        return pin(menu_surface(actions, ENTORNO_ITEM_MENU_WIDTH))
            .x(x)
            .y(y)
            .into();
    };

    let mut actions = reorder_actions(
        column![menu_action(strings().edit(), "", Message::StartEditTarea)].spacing(2),
        order_bounds,
    );
    for col in project_columns {
        if col.id() != current {
            actions = actions.push(menu_action_owned(
                strings().move_to_column_name(col.name()),
                "",
                Message::MoveKanbanTarea(col.id()),
            ));
        }
    }
    actions = actions.push(
        button(
            row![text(strings().delete()).size(scaled(13.0)).color(danger())].align_y(iced::Center),
        )
        .width(Fill)
        .padding([7, 10])
        .on_press(Message::DeleteTarea)
        .style(|_, status| menu_button_style(Color::TRANSPARENT, status)),
    );

    pin(menu_surface(actions, KANBAN_ITEM_MENU_WIDTH))
        .x(x)
        .y(y)
        .into()
}

pub(super) fn kanban_column_menu_backdrop<'a>() -> Element<'a, Message> {
    mouse_area(space().width(Fill).height(Fill))
        .on_press(Message::CloseKanbanColumnMenu)
        .on_right_press(Message::CloseKanbanColumnMenu)
        .into()
}

pub(super) fn kanban_column_context_menu<'a>(
    x: f32,
    y: f32,
    col_id: KanbanColumnId,
    project_columns: &[&'a KanbanColumnDef],
) -> Element<'a, Message> {
    let Some(pos) = project_columns.iter().position(|c| c.id() == col_id) else {
        return space().into();
    };
    let col = project_columns[pos];
    let total = project_columns.len();

    let mut actions = column![menu_action(
        strings().rename_column(),
        "",
        Message::StartRenameKanbanColumn,
    )]
    .spacing(2);

    if pos > 0 {
        actions = actions.push(menu_action(
            strings().move_column_left(),
            "",
            Message::MoveKanbanColumn(col_id, -1),
        ));
    }
    if pos + 1 < total {
        actions = actions.push(menu_action(
            strings().move_column_right(),
            "",
            Message::MoveKanbanColumn(col_id, 1),
        ));
    }

    let done_label = if col.is_done() {
        strings().unmark_done_column()
    } else {
        strings().mark_done_column()
    };
    actions = actions.push(menu_action(
        done_label,
        if col.is_done() { "✓" } else { "" },
        Message::ToggleKanbanColumnDone(col_id),
    ));

    if total > 1 {
        actions = actions.push(
            button(
                row![text(strings().delete_column()).size(scaled(13.0)).color(danger())]
                    .align_y(iced::Center),
            )
            .width(Fill)
            .padding([7, 10])
            .on_press(Message::DeleteKanbanColumn(col_id))
            .style(|_, status| menu_button_style(Color::TRANSPARENT, status)),
        );
    }

    pin(menu_surface(actions, KANBAN_ITEM_MENU_WIDTH + 30.0))
        .x(x)
        .y(y)
        .into()
}

pub(super) fn tarea_item_menu_backdrop<'a>() -> Element<'a, Message> {
    mouse_area(space().width(Fill).height(Fill))
        .on_press(Message::CloseTareaItemMenu)
        .on_right_press(Message::CloseTareaItemMenu)
        .into()
}

pub(super) fn item_context_menu(
    x: f32,
    y: f32,
    edit: Message,
    delete: Message,
) -> Element<'static, Message> {
    let panel = menu_surface(
        column![
            menu_action(strings().edit(), "", edit),
            button(
                row![text(strings().delete()).size(scaled(13.0)).color(danger())]
                    .align_y(iced::Center),
            )
            .width(Fill)
            .padding([7, 10])
            .on_press(delete)
            .style(|_, status| menu_button_style(Color::TRANSPARENT, status)),
        ]
        .spacing(2),
        ENTORNO_ITEM_MENU_WIDTH,
    );

    pin(panel).x(x).y(y).into()
}

pub(super) fn proyecto_item_menu_backdrop<'a>() -> Element<'a, Message> {
    mouse_area(space().width(Fill).height(Fill))
        .on_press(Message::CloseProyectoItemMenu)
        .on_right_press(Message::CloseProyectoItemMenu)
        .into()
}

pub(super) fn menu_backdrop<'a>() -> Element<'a, Message> {
    mouse_area(space().width(Fill).height(Fill))
        .on_press(Message::CloseSidebarMenu)
        .on_right_press(Message::CloseSidebarMenu)
        .into()
}

pub(super) fn menu_panel<'a>(sidebar: &'a Sidebar, menu: &'a ContextMenu) -> Element<'a, Message> {
    let toggle_label = if sidebar.expanded {
        strings().collapse()
    } else {
        strings().expand()
    };

    let panel = menu_surface(
        column![
            menu_action(toggle_label, "Ctrl+B", Message::ToggleSidebar),
            lado_entry(menu.lado_open),
        ]
        .spacing(2),
        MENU_WIDTH,
    );

    pin(panel).x(menu.x).y(menu.y).into()
}

pub(super) fn lado_submenu<'a>(
    sidebar: &'a Sidebar,
    menu: &'a ContextMenu,
) -> Element<'a, Message> {
    let (x, y) = menu.submenu_origin(sidebar.window_width, sidebar.window_height);
    let items = SidebarPosition::ALL.map(|position| {
        let selected = position == sidebar.position;
        let name = strings().sidebar_position(position);
        let label = if selected {
            format!("✓  {name}")
        } else {
            format!("    {name}")
        };

        menu_action_owned(
            label,
            position.shortcut_label(),
            Message::SetSidebarPosition(position),
        )
    });

    let panel = menu_surface(column(items).spacing(2), SUBMENU_WIDTH);
    pin(panel).x(x).y(y).into()
}

pub(super) fn lado_entry(open: bool) -> Element<'static, Message> {
    let background = if open {
        menu_hover()
    } else {
        Color::TRANSPARENT
    };

    mouse_area(
        button(
            row![
                text(strings().side())
                    .size(scaled(13.0))
                    .color(text_color()),
                space().width(Fill),
                text("▸").size(scaled(13.0)).color(muted()),
            ]
            .align_y(iced::Center),
        )
        .width(Fill)
        .padding([7, 10])
        .on_press(Message::OpenLadoSubmenu)
        .style(move |_, status| menu_button_style(background, status)),
    )
    .on_enter(Message::OpenLadoSubmenu)
    .into()
}

pub(super) fn menu_action<'a>(
    label: &'a str,
    shortcut: &'a str,
    message: Message,
) -> Element<'a, Message> {
    button(
        row![
            text(label).size(scaled(13.0)).color(text_color()),
            space().width(Fill),
            text(shortcut).size(scaled(12.0)).color(muted()),
        ]
        .align_y(iced::Center),
    )
    .width(Fill)
    .padding([7, 10])
    .on_press(message)
    .style(|_, status| menu_button_style(Color::TRANSPARENT, status))
    .into()
}

pub(super) fn menu_action_owned(
    label: String,
    shortcut: &'static str,
    message: Message,
) -> Element<'static, Message> {
    button(
        row![
            text(label).size(scaled(13.0)).color(text_color()),
            space().width(Fill),
            text(shortcut).size(scaled(12.0)).color(muted()),
        ]
        .align_y(iced::Center),
    )
    .width(Fill)
    .padding([7, 10])
    .on_press(message)
    .style(|_, status| menu_button_style(Color::TRANSPARENT, status))
    .into()
}
