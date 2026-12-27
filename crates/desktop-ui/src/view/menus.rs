use iced::widget::{
    button, column, container, mouse_area, pin, row, scrollable, space, text, text_input,
};
use iced::{Border, Color, Element, Fill, Length};
use taskflow_core::{Entorno, KanbanColumn};
use taskflow_ui::menu::{
    ContextMenu, ENTORNO_ITEM_HEIGHT, ENTORNO_ITEM_MENU_WIDTH, ENTORNO_MENU_WIDTH,
    KANBAN_ITEM_MENU_WIDTH, MENU_WIDTH, SUBMENU_WIDTH, capped_entorno_menu_height,
    entorno_menu_list_height, entorno_menu_origin,
};
use taskflow_ui::sidebar::{Sidebar, SidebarPosition};

use super::dialogs::create_entorno_form;
use super::panels::EntornoPanel;
use super::sidebar::entorno_avatar;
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
    let initial = entorno
        .name()
        .chars()
        .next()
        .unwrap_or('?')
        .to_uppercase()
        .to_string();

    if panel.editing == Some(entorno.id()) {
        return mouse_area(
            container(
                row![
                    entorno_avatar(initial),
                    text_input(strings().entorno_name(), panel.edit_draft)
                        .id(panel.rename_input_id)
                        .on_input(Message::EntornoRenameChanged)
                        .on_submit(Message::SaveEntornoRename)
                        .padding(6)
                        .width(Fill),
                ]
                .spacing(8)
                .align_y(iced::Center),
            )
            .width(Fill)
            .padding([4, 6])
            .style(move |_| container::Style {
                background: Some(
                    if selected {
                        selected_bg()
                    } else {
                        menu_hover()
                    }
                    .into(),
                ),
                border: Border {
                    color: Color::TRANSPARENT,
                    width: 0.0,
                    radius: 6.0.into(),
                },
                ..container::Style::default()
            }),
        )
        .on_right_press(Message::OpenEntornoItemMenu(entorno.id()))
        .into();
    }

    mouse_area(
        button(
            row![
                entorno_avatar(initial),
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

pub(super) fn proyecto_context_menu(x: f32, y: f32) -> Element<'static, Message> {
    item_context_menu(x, y, Message::StartEditProyecto, Message::DeleteProyecto)
}

pub(super) fn tarea_context_menu(
    x: f32,
    y: f32,
    kanban_column: Option<KanbanColumn>,
) -> Element<'static, Message> {
    let Some(current) = kanban_column else {
        return item_context_menu(x, y, Message::StartEditTarea, Message::DeleteTarea);
    };

    let mut actions =
        column![menu_action(strings().edit(), "", Message::StartEditTarea)].spacing(2);
    for column in KanbanColumn::ALL {
        if column != current {
            actions = actions.push(menu_action(
                strings().move_to_column(column),
                "",
                Message::MoveKanbanTarea(column),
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
