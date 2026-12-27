use iced::widget::{
    button, column, container, mouse_area, opaque, row, space, text, text_editor, text_input,
};
use taskflow_core::Priority;

use crate::app::TaskEditor;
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
pub(super) fn task_editor_backdrop<'a>() -> Element<'a, Message> {
    mouse_area(
        container(space().width(Fill).height(Fill)).style(|_| container::Style {
            background: Some(Color::from_rgba(0.0, 0.0, 0.0, 0.45).into()),
            ..container::Style::default()
        }),
    )
    .on_press(Message::CloseTaskEditor)
    .on_right_press(Message::CloseTaskEditor)
    .into()
}

pub(super) fn task_editor_dialog<'a>(
    editor: &'a TaskEditor,
    title_input_id: &'static str,
    tag_input_id: &'static str,
) -> Element<'a, Message> {
    let priority_pills: Vec<Element<'a, Message>> = Priority::ALL
        .into_iter()
        .map(|priority| {
            let selected = editor.priority == priority;
            let tint = (priority != Priority::None).then(|| priority_color(priority));
            button(text(strings().priority(priority)).size(scaled(12.0)))
                .padding([4, 10])
                .on_press(Message::TaskEditorPriorityChanged(priority))
                .style(move |_, status| pill_button_style(selected, tint, status))
                .into()
        })
        .collect();

    let due_row = row![
        text_input(strings().due_date_placeholder(), &editor.due_date)
            .on_input(Message::TaskEditorDueDateChanged)
            .on_submit(Message::SaveTaskEditor)
            .padding([6, 8])
            .size(scaled(13.0))
            .width(Fill),
        button(text(strings().today()).size(scaled(12.0)).color(text_color()))
            .padding([6, 9])
            .on_press(Message::TaskEditorSetDueToday)
            .style(|_, status| menu_button_style(content_bg(), status)),
        button(text(strings().tomorrow()).size(scaled(12.0)).color(text_color()))
            .padding([6, 9])
            .on_press(Message::TaskEditorSetDueTomorrow)
            .style(|_, status| menu_button_style(content_bg(), status)),
        button(text(strings().clear_filters()).size(scaled(12.0)).color(muted()))
            .padding([6, 9])
            .on_press(Message::TaskEditorClearDue)
            .style(|_, status| menu_button_style(Color::TRANSPARENT, status)),
    ]
    .spacing(6)
    .align_y(iced::Center)
    .width(Fill);

    let tag_input_row = row![
        text_input(strings().tag_placeholder(), &editor.tag_input)
            .id(tag_input_id)
            .on_input(Message::TaskEditorTagInputChanged)
            .on_submit(Message::TaskEditorAddTag)
            .padding([6, 8])
            .size(scaled(13.0))
            .width(Fill),
        button(text("+").size(scaled(14.0)).color(text_color()))
            .padding([5, 10])
            .on_press(Message::TaskEditorAddTag)
            .style(|_, status| menu_button_style(content_bg(), status)),
    ]
    .spacing(6)
    .align_y(iced::Center)
    .width(Fill);

    let mut tags_section = column![
        text(strings().tags_label()).size(scaled(12.0)).color(muted()),
        tag_input_row,
    ]
    .spacing(6)
    .width(Fill);

    if !editor.tags.is_empty() {
        let chips: Vec<Element<'a, Message>> = editor
            .tags
            .iter()
            .map(|tag| {
                let tag_clone = tag.clone();
                button(
                    text(format!("#{tag} ×"))
                        .size(scaled(11.5))
                        .color(text_color()),
                )
                .padding([3, 8])
                .on_press(Message::TaskEditorRemoveTag(tag_clone))
                .style(|_, status| pill_button_style(true, Some(accent_color()), status))
                .into()
            })
            .collect();
        tags_section = tags_section.push(row(chips).spacing(6).wrap());
    }

    let notes_editor = text_editor(&editor.notes)
        .placeholder(strings().notes_placeholder())
        .on_action(Message::TaskEditorNotesAction)
        .height(Length::Fixed(110.0))
        .padding(8);

    let mut form = column![
        text(strings().edit_task()).size(scaled(16.0)).color(text_color()),
        column![
            text(strings().tarea_title()).size(scaled(12.0)).color(muted()),
            text_input(strings().tarea_title(), &editor.title)
                .id(title_input_id)
                .on_input(Message::TaskEditorTitleChanged)
                .on_submit(Message::SaveTaskEditor)
                .padding([7, 9])
                .size(scaled(13.5))
                .width(Fill),
        ]
        .spacing(4)
        .width(Fill),
        column![
            text(strings().priority_label()).size(scaled(12.0)).color(muted()),
            row(priority_pills).spacing(6).wrap(),
        ]
        .spacing(6)
        .width(Fill),
        column![
            text(strings().due_date_label()).size(scaled(12.0)).color(muted()),
            due_row,
        ]
        .spacing(6)
        .width(Fill),
        tags_section,
        column![
            text(strings().notes_label()).size(scaled(12.0)).color(muted()),
            notes_editor,
        ]
        .spacing(6)
        .width(Fill),
    ]
    .spacing(12)
    .width(Fill);

    if let Some(error) = editor.error.as_deref() {
        form = form.push(text(error).size(scaled(12.0)).color(danger()));
    }

    form = form.push(
        row![
            space().width(Fill),
            button(text(strings().cancel()).size(scaled(13.0)).color(text_color()))
                .padding([7, 14])
                .on_press(Message::CloseTaskEditor)
                .style(|_, status| menu_button_style(Color::TRANSPARENT, status)),
            button(text(strings().save()).size(scaled(13.0)).color(accent_text()))
                .padding([7, 16])
                .on_press(Message::SaveTaskEditor)
                .style(|_, status| primary_button_style(status)),
        ]
        .spacing(8)
        .align_y(iced::Center),
    );

    let dialog = opaque(
        container(form)
            .width(Length::Fixed(460.0))
            .padding(18)
            .style(|_| container::Style {
                background: Some(menu_bg().into()),
                text_color: Some(text_color()),
                border: Border {
                    color: menu_border(),
                    width: 1.0,
                    radius: 10.0.into(),
                },
                ..container::Style::default()
            }),
    );

    container(dialog)
        .width(Fill)
        .height(Fill)
        .center_x(Fill)
        .center_y(Fill)
        .into()
}
