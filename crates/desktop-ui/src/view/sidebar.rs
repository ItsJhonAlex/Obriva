use iced::widget::{
    button, column, container, mouse_area, row, scrollable, space, text, text_input,
};
use iced::{Border, Color, Element, Fill, Length};
use taskflow_core::Proyecto;
use taskflow_ui::sidebar::Sidebar;

use super::dialogs::create_proyecto_form;
use super::panels::{EntornoPanel, ProjectPanel};
use crate::message::Message;
use crate::theme::*;

pub(super) fn sidebar_panel<'a>(
    sidebar: &'a Sidebar,
    entornos: EntornoPanel<'a>,
    proyectos: ProjectPanel<'a>,
) -> Element<'a, Message> {
    let size = sidebar.visible_size();
    let (width, height) = if sidebar.position.is_vertical_bar() {
        (Length::Fixed(size), Fill)
    } else {
        (Fill, Length::Fixed(size))
    };

    let content: Element<'_, Message> = if sidebar.expanded {
        expanded_sidebar(sidebar, entornos, proyectos)
    } else {
        collapsed_sidebar(sidebar, entornos)
    };

    let panel = container(content)
        .width(width)
        .height(height)
        .padding(if sidebar.expanded { 12 } else { 0 })
        .style(|_| container::Style {
            background: Some(sidebar_bg().into()),
            text_color: Some(text_color()),
            ..container::Style::default()
        });

    mouse_area(panel)
        .on_right_press(Message::OpenSidebarMenu)
        .into()
}

pub(super) fn expanded_sidebar<'a>(
    sidebar: &'a Sidebar,
    entornos: EntornoPanel<'a>,
    proyectos: ProjectPanel<'a>,
) -> Element<'a, Message> {
    let switcher = entorno_switcher(entornos, true);
    let body = column![
        text(strings().app_name())
            .size(scaled(18.0))
            .color(text_color()),
        project_section(proyectos),
    ]
    .spacing(10)
    .width(Fill)
    .height(Fill);

    if sidebar.position.is_vertical_bar() {
        column![body, footer_divider(true), switcher]
            .spacing(8)
            .width(Fill)
            .height(Fill)
            .into()
    } else {
        row![body, footer_divider(false), switcher]
            .spacing(12)
            .align_y(iced::Center)
            .width(Fill)
            .height(Fill)
            .into()
    }
}

pub(super) fn collapsed_sidebar<'a>(
    sidebar: &Sidebar,
    entornos: EntornoPanel<'a>,
) -> Element<'a, Message> {
    let name = entornos.current_name();
    let initial = name
        .chars()
        .next()
        .unwrap_or('?')
        .to_uppercase()
        .to_string();
    let avatar = entorno_avatar(initial);

    if sidebar.position.is_vertical_bar() {
        container(avatar)
            .width(Fill)
            .height(Fill)
            .align_x(iced::Center)
            .padding([8, 0])
            .into()
    } else {
        container(avatar)
            .width(Fill)
            .height(Fill)
            .align_y(iced::Center)
            .padding([0, 8])
            .into()
    }
}

pub(super) fn footer_divider(vertical: bool) -> Element<'static, Message> {
    container(space())
        .width(if vertical { Fill } else { Length::Fixed(1.0) })
        .height(if vertical { Length::Fixed(1.0) } else { Fill })
        .style(|_| container::Style {
            background: Some(divider_bg().into()),
            ..container::Style::default()
        })
        .into()
}

pub(super) fn entorno_switcher<'a>(
    entornos: EntornoPanel<'a>,
    expanded: bool,
) -> Element<'a, Message> {
    let name = entornos.current_name();
    let initial = name
        .chars()
        .next()
        .unwrap_or('?')
        .to_uppercase()
        .to_string();

    let content: Element<'_, Message> = if expanded {
        row![
            entorno_avatar(initial),
            text(name).size(scaled(13.0)).color(text_color()),
            space().width(Fill),
            text(if entornos.menu_open { "▾" } else { "▴" })
                .size(scaled(12.0))
                .color(muted()),
        ]
        .spacing(8)
        .align_y(iced::Center)
        .into()
    } else {
        entorno_avatar(initial)
    };

    button(content)
        .width(if expanded { Fill } else { Length::Shrink })
        .padding(if expanded { [8, 8] } else { [4, 2] })
        .on_press(Message::ToggleEntornoMenu)
        .style(|_, status| menu_button_style(Color::TRANSPARENT, status))
        .into()
}

pub(super) fn entorno_avatar(initial: String) -> Element<'static, Message> {
    container(text(initial).size(scaled(12.0)).color(text_color()))
        .width(Length::Fixed(22.0))
        .height(Length::Fixed(22.0))
        .center_x(Length::Fixed(22.0))
        .center_y(Length::Fixed(22.0))
        .style(|_| container::Style {
            background: Some(selected_bg().into()),
            text_color: Some(text_color()),
            border: Border {
                color: Color::TRANSPARENT,
                width: 0.0,
                radius: 6.0.into(),
            },
            ..container::Style::default()
        })
        .into()
}

pub(super) fn project_section<'a>(proyectos: ProjectPanel<'a>) -> Element<'a, Message> {
    let items = proyectos.of_selected_entorno();
    let list: Element<'_, Message> = if proyectos.selected_entorno.is_none() {
        text(strings().select_or_create_entorno())
            .size(scaled(13.0))
            .color(muted())
            .into()
    } else if items.is_empty() {
        text(strings().proyectos_will_appear())
            .size(scaled(13.0))
            .color(muted())
            .into()
    } else {
        let mut column = column([]).spacing(2).width(Fill);
        for proyecto in items {
            column = column.push(project_item(proyecto, proyectos));
            if proyectos.editing == Some(proyecto.id())
                && let Some(error) = proyectos.edit_error
            {
                column = column.push(text(error).size(scaled(12.0)).color(danger()));
            }
        }
        column.into()
    };

    let mut section = column![project_header(proyectos), list]
        .spacing(8)
        .width(Fill);

    if proyectos.selected_entorno.is_some() && proyectos.creating {
        section = section.push(create_proyecto_form(proyectos));
    }

    scrollable(section).height(Fill).width(Fill).into()
}

pub(super) fn project_header<'a>(proyectos: ProjectPanel<'a>) -> Element<'a, Message> {
    let mut header = row![
        text(strings().proyectos())
            .size(scaled(12.0))
            .color(muted()),
        space().width(Fill),
    ]
    .spacing(8)
    .align_y(iced::Center)
    .width(Fill);

    if proyectos.selected_entorno.is_some() {
        header = header.push(
            button(text("+").size(scaled(16.0)).color(text_color()))
                .padding([1, 7])
                .on_press(Message::StartCreateProyecto)
                .style(|_, status| menu_button_style(Color::TRANSPARENT, status)),
        );
    }

    header.into()
}

pub(super) fn project_item<'a>(
    proyecto: &'a Proyecto,
    proyectos: ProjectPanel<'a>,
) -> Element<'a, Message> {
    let is_selected = proyectos.selected == Some(proyecto.id());

    if proyectos.editing == Some(proyecto.id()) {
        return mouse_area(
            container(
                text_input(strings().proyecto_name(), proyectos.edit_draft)
                    .id(proyectos.rename_input_id)
                    .on_input(Message::ProyectoRenameChanged)
                    .on_submit(Message::SaveProyectoRename)
                    .padding(6)
                    .width(Fill),
            )
            .width(Fill)
            .padding([4, 6])
            .style(move |_| container::Style {
                background: Some(
                    if is_selected {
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
        .on_right_press(Message::OpenProyectoItemMenu(proyecto.id()))
        .into();
    }

    mouse_area(
        button(text(proyecto.name()).size(scaled(13.0)).color(text_color()))
            .width(Fill)
            .padding([6, 8])
            .on_press(Message::SelectProyecto(proyecto.id()))
            .style(move |_, status| {
                menu_button_style(
                    if is_selected {
                        selected_bg()
                    } else {
                        Color::TRANSPARENT
                    },
                    status,
                )
            }),
    )
    .on_right_press(Message::OpenProyectoItemMenu(proyecto.id()))
    .into()
}
