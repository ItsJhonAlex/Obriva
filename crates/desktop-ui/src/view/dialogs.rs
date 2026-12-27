use iced::widget::{button, column, container, mouse_area, row, space, text, text_input};
use iced::{Border, Color, Element, Fill, Length};

use super::panels::{EntornoPanel, ProjectPanel, TaskPanel};
use crate::message::Message;
use crate::theme::*;

pub(super) fn confirm_delete_backdrop<'a>() -> Element<'a, Message> {
    mouse_area(space().width(Fill).height(Fill))
        .on_press(Message::CancelDeleteEntorno)
        .on_right_press(Message::CancelDeleteEntorno)
        .into()
}

pub(super) fn confirm_delete_dialog(name: &str, proyecto_count: usize) -> Element<'_, Message> {
    let detail = strings().delete_entorno_detail(name, proyecto_count);

    container(
        container(
            column![
                text(strings().delete_entorno())
                    .size(scaled(16.0))
                    .color(text_color()),
                text(detail).size(scaled(13.0)).color(muted()),
                row![
                    button(
                        text(strings().cancel())
                            .size(scaled(13.0))
                            .color(text_color())
                    )
                    .padding([7, 12])
                    .on_press(Message::CancelDeleteEntorno)
                    .style(|_, status| menu_button_style(Color::TRANSPARENT, status)),
                    button(text(strings().delete()).size(scaled(13.0)).color(danger()))
                        .padding([7, 12])
                        .on_press(Message::ConfirmDeleteEntorno)
                        .style(|_, status| menu_button_style(Color::TRANSPARENT, status)),
                ]
                .spacing(8),
            ]
            .spacing(12)
            .width(Fill),
        )
        .width(Length::Fixed(320.0))
        .padding(16)
        .style(|_| container::Style {
            background: Some(menu_bg().into()),
            text_color: Some(text_color()),
            border: Border {
                color: menu_border(),
                width: 1.0,
                radius: 8.0.into(),
            },
            ..container::Style::default()
        }),
    )
    .width(Fill)
    .height(Fill)
    .center_x(Fill)
    .center_y(Fill)
    .into()
}

pub(super) fn create_entorno_form<'a>(entornos: EntornoPanel<'a>) -> Element<'a, Message> {
    let mut form = column![
        text_input(strings().entorno_name(), entornos.draft_name)
            .id(entornos.name_input_id)
            .on_input(Message::EntornoNameChanged)
            .on_submit(Message::CreateEntorno)
            .padding(8)
            .width(Fill),
        button(text(strings().create_entorno()).size(scaled(13.0)))
            .on_press(Message::CreateEntorno)
            .padding([8, 10])
            .width(Fill),
    ]
    .spacing(8)
    .width(Fill);

    if let Some(error) = entornos.error {
        form = form.push(text(error).size(scaled(12.0)).color(danger()));
    }

    form.into()
}

pub(super) fn create_proyecto_form<'a>(proyectos: ProjectPanel<'a>) -> Element<'a, Message> {
    let mut form = column![
        text_input(strings().proyecto_name(), proyectos.draft_name)
            .id(proyectos.name_input_id)
            .on_input(Message::ProyectoNameChanged)
            .on_submit(Message::CreateProyecto)
            .padding(8)
            .width(Fill),
        button(text(strings().create_proyecto()).size(scaled(13.0)))
            .on_press(Message::CreateProyecto)
            .padding([8, 10])
            .width(Fill),
    ]
    .spacing(8)
    .width(Fill);

    if let Some(error) = proyectos.error {
        form = form.push(text(error).size(scaled(12.0)).color(danger()));
    }

    form.into()
}

pub(super) fn create_tarea_form<'a>(tareas: TaskPanel<'a>) -> Element<'a, Message> {
    let mut form = column![
        text_input(strings().tarea_title(), tareas.draft_title)
            .id(tareas.title_input_id)
            .on_input(Message::TareaTitleChanged)
            .on_submit(Message::CreateTarea)
            .padding(8)
            .width(Fill),
        button(text(strings().create_tarea()).size(scaled(13.0)))
            .on_press(Message::CreateTarea)
            .padding([8, 10])
            .width(Fill),
    ]
    .spacing(8)
    .width(Fill);

    if let Some(error) = tareas.error {
        form = form.push(text(error).size(scaled(12.0)).color(danger()));
    }

    form.into()
}
