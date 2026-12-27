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
    let detail = match proyecto_count {
        0 => format!("Se eliminará el entorno {name}."),
        1 => format!("Se eliminará el entorno {name} y su proyecto."),
        count => format!("Se eliminará el entorno {name} y sus {count} proyectos."),
    };

    container(
        container(
            column![
                text("Eliminar entorno").size(16).color(TEXT),
                text(detail).size(13).color(MUTED),
                row![
                    button(text("Cancelar").size(13).color(TEXT))
                        .padding([7, 12])
                        .on_press(Message::CancelDeleteEntorno)
                        .style(|_, status| menu_button_style(Color::TRANSPARENT, status)),
                    button(text("Eliminar").size(13).color(DANGER))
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
            background: Some(MENU_BG.into()),
            text_color: Some(TEXT),
            border: Border {
                color: MENU_BORDER,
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
        text_input("Nombre del entorno", entornos.draft_name)
            .id(entornos.name_input_id)
            .on_input(Message::EntornoNameChanged)
            .on_submit(Message::CreateEntorno)
            .padding(8)
            .width(Fill),
        button(text("Crear entorno").size(13))
            .on_press(Message::CreateEntorno)
            .padding([8, 10])
            .width(Fill),
    ]
    .spacing(8)
    .width(Fill);

    if let Some(error) = entornos.error {
        form = form.push(text(error).size(12).color(DANGER));
    }

    form.into()
}

pub(super) fn create_proyecto_form<'a>(proyectos: ProjectPanel<'a>) -> Element<'a, Message> {
    let mut form = column![
        text_input("Nombre del proyecto", proyectos.draft_name)
            .id(proyectos.name_input_id)
            .on_input(Message::ProyectoNameChanged)
            .on_submit(Message::CreateProyecto)
            .padding(8)
            .width(Fill),
        button(text("Crear proyecto").size(13))
            .on_press(Message::CreateProyecto)
            .padding([8, 10])
            .width(Fill),
    ]
    .spacing(8)
    .width(Fill);

    if let Some(error) = proyectos.error {
        form = form.push(text(error).size(12).color(DANGER));
    }

    form.into()
}

pub(super) fn create_tarea_form<'a>(tareas: TaskPanel<'a>) -> Element<'a, Message> {
    let mut form = column![
        text_input("Título de la tarea", tareas.draft_title)
            .id(tareas.title_input_id)
            .on_input(Message::TareaTitleChanged)
            .on_submit(Message::CreateTarea)
            .padding(8)
            .width(Fill),
        button(text("Crear tarea").size(13))
            .on_press(Message::CreateTarea)
            .padding([8, 10])
            .width(Fill),
    ]
    .spacing(8)
    .width(Fill);

    if let Some(error) = tareas.error {
        form = form.push(text(error).size(12).color(DANGER));
    }

    form.into()
}
