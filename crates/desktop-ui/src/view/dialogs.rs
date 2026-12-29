use iced::widget::{
    button, checkbox, column, container, mouse_area, opaque, rich_text, row, scrollable, space,
    span, text, text_editor, text_input,
};
use taskflow_core::{AccentColor, PRESET_ICONS, Priority, Recurrence, Subtarea};

use crate::app::{CitaEditor, TaskEditor};
use iced::{Border, Color, Element, Fill, Length};

use super::panels::{EntornoPanel, ProjectPanel, TaskPanel};
use super::search::progress_bar;
use crate::message::Message;
use crate::theme::*;

pub(super) fn confirm_delete_backdrop<'a>() -> Element<'a, Message> {
    mouse_area(space().width(Fill).height(Fill))
        .on_press(Message::CancelDeleteEntorno)
        .on_right_press(Message::CancelDeleteEntorno)
        .into()
}

pub(super) fn confirm_delete_cita_backdrop<'a>() -> Element<'a, Message> {
    mouse_area(space().width(Fill).height(Fill))
        .on_press(Message::CancelDeleteCita)
        .on_right_press(Message::CancelDeleteCita)
        .into()
}

pub(super) fn confirm_delete_cita_dialog(title: &str) -> Element<'_, Message> {
    let detail = strings().delete_appointment_detail(title);

    container(
        container(
            column![
                text(strings().delete_appointment())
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
                    .on_press(Message::CancelDeleteCita)
                    .style(|_, status| menu_button_style(Color::TRANSPARENT, status)),
                    button(text(strings().delete()).size(scaled(13.0)).color(danger()))
                        .padding([7, 12])
                        .on_press(Message::ConfirmDeleteCita)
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

pub(super) fn color_swatch_picker<'a>(
    selected: AccentColor,
    on_select: fn(AccentColor) -> Message,
) -> Element<'a, Message> {
    let mut first_row = row([]).spacing(6).align_y(iced::Center);
    let mut second_row = row([]).spacing(6).align_y(iced::Center);
    for (idx, color) in AccentColor::ALL.into_iter().enumerate() {
        let is_selected = color == selected;
        let swatch = accent_swatch(color);
        let btn = button(color_dot(swatch, 14.0))
            .padding(3)
            .on_press(on_select(color))
            .style(move |_, status| {
                let bg = if is_selected {
                    selected_bg()
                } else if matches!(status, button::Status::Hovered | button::Status::Pressed) {
                    menu_hover()
                } else {
                    Color::TRANSPARENT
                };
                button::Style {
                    background: Some(bg.into()),
                    text_color: text_color(),
                    border: Border {
                        color: if is_selected { swatch } else { menu_border() },
                        width: if is_selected { 1.5 } else { 1.0 },
                        radius: 12.0.into(),
                    },
                    ..button::Style::default()
                }
            });
        if idx < 5 {
            first_row = first_row.push(btn);
        } else {
            second_row = second_row.push(btn);
        }
    }
    column![first_row, second_row].spacing(5).into()
}

pub(super) fn icon_picker<'a>(
    selected: Option<&'a str>,
    on_select: fn(Option<String>) -> Message,
) -> Element<'a, Message> {
    let none_selected = selected.is_none();
    let mut r1 = row([button(text("∅").size(scaled(12.0)))
        .padding([3, 7])
        .on_press(on_select(None))
        .style(move |_, status| pill_button_style(none_selected, None, status))
        .into()])
    .spacing(4)
    .align_y(iced::Center);
    let mut r2 = row([]).spacing(4).align_y(iced::Center);

    for (idx, icon) in PRESET_ICONS.iter().enumerate() {
        let is_selected = selected == Some(*icon);
        let btn: Element<'a, Message> = button(text(*icon).size(scaled(12.0)))
            .padding([3, 7])
            .on_press(on_select(Some((*icon).to_owned())))
            .style(move |_, status| pill_button_style(is_selected, None, status))
            .into();
        if idx < 6 {
            r1 = r1.push(btn);
        } else {
            r2 = r2.push(btn);
        }
    }
    column![r1, r2].spacing(4).into()
}

pub(super) fn create_entorno_form<'a>(entornos: EntornoPanel<'a>) -> Element<'a, Message> {
    let mut form = column![
        text_input(strings().entorno_name(), entornos.draft_name)
            .id(entornos.name_input_id)
            .on_input(Message::EntornoNameChanged)
            .on_submit(Message::CreateEntorno)
            .padding(8)
            .width(Fill),
        color_swatch_picker(entornos.draft_color, Message::EntornoColorChanged),
        icon_picker(entornos.draft_icon, Message::EntornoIconChanged),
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
        color_swatch_picker(proyectos.draft_color, Message::ProyectoColorChanged),
        icon_picker(proyectos.draft_icon, Message::ProyectoIconChanged),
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

pub(super) fn appearance_editor_backdrop<'a>(on_cancel: Message) -> Element<'a, Message> {
    mouse_area(
        container(space().width(Fill).height(Fill)).style(|_| container::Style {
            background: Some(Color::from_rgba(0.0, 0.0, 0.0, 0.45).into()),
            ..container::Style::default()
        }),
    )
    .on_press(on_cancel.clone())
    .on_right_press(on_cancel)
    .into()
}

#[allow(clippy::too_many_arguments)]
pub(super) fn appearance_editor_dialog<'a>(
    title: &'static str,
    placeholder: &'static str,
    input_id: &'static str,
    name: &'a str,
    color: AccentColor,
    icon: Option<&'a str>,
    error: Option<&'a str>,
    on_name: fn(String) -> Message,
    on_color: fn(AccentColor) -> Message,
    on_icon: fn(Option<String>) -> Message,
    on_save: Message,
    on_cancel: Message,
) -> Element<'a, Message> {
    let mut body = column![
        text(title).size(scaled(16.0)).color(text_color()),
        text_input(placeholder, name)
            .id(input_id)
            .on_input(on_name)
            .on_submit(on_save.clone())
            .padding(8)
            .width(Fill),
        column![
            text(strings().color_label())
                .size(scaled(12.0))
                .color(muted()),
            color_swatch_picker(color, on_color),
        ]
        .spacing(6),
        column![
            text(strings().icon_label())
                .size(scaled(12.0))
                .color(muted()),
            icon_picker(icon, on_icon),
        ]
        .spacing(6),
    ]
    .spacing(12)
    .width(Fill);

    if let Some(err) = error {
        body = body.push(text(err).size(scaled(12.0)).color(danger()));
    }

    body = body.push(
        row![
            space().width(Fill),
            button(
                text(strings().cancel())
                    .size(scaled(13.0))
                    .color(text_color())
            )
            .padding([7, 12])
            .on_press(on_cancel)
            .style(|_, status| menu_button_style(Color::TRANSPARENT, status)),
            button(text(strings().save()).size(scaled(13.0)))
                .padding([7, 14])
                .on_press(on_save)
                .style(|_, status| primary_button_style(status)),
        ]
        .spacing(8)
        .align_y(iced::Center),
    );

    container(opaque(
        container(body)
            .width(Length::Fixed(340.0))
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
    ))
    .width(Fill)
    .height(Fill)
    .center_x(Fill)
    .center_y(Fill)
    .into()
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
    subtareas: &'a [Subtarea],
    title_input_id: &'static str,
    tag_input_id: &'static str,
) -> Element<'a, Message> {
    let recurrence_pills: Vec<Element<'a, Message>> = Recurrence::ALL
        .into_iter()
        .map(|recurrence| {
            let selected = editor.recurrence == recurrence;
            let tint = recurrence.is_recurring().then(accent_color);
            button(text(strings().recurrence(recurrence)).size(scaled(12.0)))
                .padding([4, 10])
                .on_press(Message::TaskEditorRecurrenceChanged(recurrence))
                .style(move |_, status| pill_button_style(selected, tint, status))
                .into()
        })
        .collect();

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
        button(
            text(strings().today())
                .size(scaled(12.0))
                .color(text_color())
        )
        .padding([6, 9])
        .on_press(Message::TaskEditorSetDueToday)
        .style(|_, status| menu_button_style(content_bg(), status)),
        button(
            text(strings().tomorrow())
                .size(scaled(12.0))
                .color(text_color())
        )
        .padding([6, 9])
        .on_press(Message::TaskEditorSetDueTomorrow)
        .style(|_, status| menu_button_style(content_bg(), status)),
        button(
            text(strings().clear_filters())
                .size(scaled(12.0))
                .color(muted())
        )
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
        text(strings().tags_label())
            .size(scaled(12.0))
            .color(muted()),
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
        .height(Length::Fixed(96.0))
        .padding(8);

    let total_subs = subtareas.len();
    let done_subs = subtareas.iter().filter(|s| s.done()).count();
    let mut sub_header = row![
        text(strings().subtasks_label())
            .size(scaled(12.0))
            .color(muted()),
    ]
    .spacing(8)
    .align_y(iced::Center)
    .width(Fill);
    if total_subs > 0 {
        let count_color = if done_subs == total_subs {
            accent_swatch(AccentColor::Green)
        } else {
            accent_color()
        };
        sub_header = sub_header.push(space().width(Fill)).push(
            text(format!("{done_subs}/{total_subs}"))
                .size(scaled(11.5))
                .color(count_color),
        );
    }

    let mut subtasks_section = column![sub_header].spacing(6).width(Fill);
    if total_subs > 0 {
        subtasks_section = subtasks_section.push(progress_bar(done_subs, total_subs, 5.0));
        let mut sub_list = column([]).spacing(4).width(Fill);
        for (idx, sub) in subtareas.iter().enumerate() {
            let sub_id = sub.id();
            let title_color = if sub.done() { muted() } else { text_color() };
            let mut sub_row = row![
                checkbox(sub.done())
                    .size(15.0)
                    .on_toggle(move |_| Message::TaskEditorToggleSubtask(sub_id)),
                rich_text![
                    span::<(), iced::Font>(sub.title())
                        .strikethrough(sub.done())
                        .color(title_color)
                ]
                .size(scaled(13.0))
                .width(Fill),
            ]
            .spacing(6)
            .align_y(iced::Center)
            .width(Fill);

            if idx > 0 {
                sub_row = sub_row.push(
                    button(text("↑").size(scaled(11.0)).color(muted()))
                        .padding([2, 5])
                        .on_press(Message::TaskEditorMoveSubtask(sub_id, -1))
                        .style(|_, status| menu_button_style(Color::TRANSPARENT, status)),
                );
            }
            if idx + 1 < total_subs {
                sub_row = sub_row.push(
                    button(text("↓").size(scaled(11.0)).color(muted()))
                        .padding([2, 5])
                        .on_press(Message::TaskEditorMoveSubtask(sub_id, 1))
                        .style(|_, status| menu_button_style(Color::TRANSPARENT, status)),
                );
            }
            sub_row = sub_row.push(
                button(text("×").size(scaled(12.0)).color(danger()))
                    .padding([2, 6])
                    .on_press(Message::TaskEditorDeleteSubtask(sub_id))
                    .style(|_, status| menu_button_style(Color::TRANSPARENT, status)),
            );

            sub_list = sub_list.push(container(sub_row).width(Fill).padding([4, 6]).style(|_| {
                container::Style {
                    background: Some(content_bg().into()),
                    border: Border {
                        color: menu_border(),
                        width: 1.0,
                        radius: 6.0.into(),
                    },
                    ..container::Style::default()
                }
            }));
        }
        subtasks_section = subtasks_section.push(sub_list);
    }

    let subtask_input_row = row![
        text_input(strings().subtask_placeholder(), &editor.subtask_input)
            .id(crate::app::TASK_EDITOR_SUBTASK_ID)
            .on_input(Message::TaskEditorSubtaskInputChanged)
            .on_submit(Message::TaskEditorAddSubtask)
            .padding([6, 8])
            .size(scaled(13.0))
            .width(Fill),
        button(text("+").size(scaled(14.0)).color(text_color()))
            .padding([5, 10])
            .on_press(Message::TaskEditorAddSubtask)
            .style(|_, status| menu_button_style(content_bg(), status)),
    ]
    .spacing(6)
    .align_y(iced::Center)
    .width(Fill);
    subtasks_section = subtasks_section.push(subtask_input_row);

    let fields = column![
        column![
            text(strings().tarea_title())
                .size(scaled(12.0))
                .color(muted()),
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
            text(strings().priority_label())
                .size(scaled(12.0))
                .color(muted()),
            row(priority_pills).spacing(6).wrap(),
        ]
        .spacing(6)
        .width(Fill),
        column![
            text(strings().due_date_label())
                .size(scaled(12.0))
                .color(muted()),
            due_row,
        ]
        .spacing(6)
        .width(Fill),
        column![
            text(strings().recurrence_label())
                .size(scaled(12.0))
                .color(muted()),
            row(recurrence_pills).spacing(6).wrap(),
        ]
        .spacing(6)
        .width(Fill),
        tags_section,
        subtasks_section,
        column![
            text(strings().notes_label())
                .size(scaled(12.0))
                .color(muted()),
            notes_editor,
        ]
        .spacing(6)
        .width(Fill),
    ]
    .spacing(12)
    .width(Fill);

    let mut form = column![
        text(strings().edit_task())
            .size(scaled(16.0))
            .color(text_color()),
        scrollable(fields).height(Length::Shrink).width(Fill),
    ]
    .spacing(12)
    .width(Fill);

    if let Some(error) = editor.error.as_deref() {
        form = form.push(text(error).size(scaled(12.0)).color(danger()));
    }

    form = form.push(
        row![
            space().width(Fill),
            button(
                text(strings().cancel())
                    .size(scaled(13.0))
                    .color(text_color())
            )
            .padding([7, 14])
            .on_press(Message::CloseTaskEditor)
            .style(|_, status| menu_button_style(Color::TRANSPARENT, status)),
            button(
                text(strings().save())
                    .size(scaled(13.0))
                    .color(accent_text())
            )
            .padding([7, 16])
            .on_press(Message::SaveTaskEditor)
            .style(|_, status| primary_button_style(status)),
        ]
        .spacing(8)
        .align_y(iced::Center),
    );

    let dialog = opaque(
        container(form)
            .width(Length::Fixed(480.0))
            .max_height(600.0)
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

pub(super) fn cita_editor_backdrop<'a>() -> Element<'a, Message> {
    mouse_area(
        container(space())
            .width(Fill)
            .height(Fill)
            .style(|_| container::Style {
                background: Some(Color::from_rgba(0.0, 0.0, 0.0, 0.35).into()),
                ..container::Style::default()
            }),
    )
    .on_press(Message::CloseCitaEditor)
    .into()
}

#[allow(clippy::too_many_arguments)]
pub(super) fn cita_editor_dialog<'a>(
    editor: &'a CitaEditor,
    entornos: &'a [taskflow_core::Entorno],
    proyectos: &'a [taskflow_core::Proyecto],
    title_input_id: &'static str,
    date_input_id: &'static str,
    start_input_id: &'static str,
    end_input_id: &'static str,
    location_input_id: &'static str,
) -> Element<'a, Message> {
    let heading = if editor.editing_id.is_some() {
        strings().edit_appointment_title()
    } else {
        strings().new_appointment_title()
    };

    let date_row = row![
        text_input(strings().due_date_placeholder(), &editor.date)
            .id(date_input_id)
            .on_input(Message::CitaEditorDateChanged)
            .on_submit(Message::SaveCitaEditor)
            .padding([6, 8])
            .size(scaled(13.0))
            .width(Fill),
        button(
            text(strings().today())
                .size(scaled(12.0))
                .color(text_color())
        )
        .padding([6, 9])
        .on_press(Message::CitaEditorSetDateToday)
        .style(|_, status| menu_button_style(content_bg(), status)),
        button(
            text(strings().tomorrow())
                .size(scaled(12.0))
                .color(text_color()),
        )
        .padding([6, 9])
        .on_press(Message::CitaEditorSetDateTomorrow)
        .style(|_, status| menu_button_style(content_bg(), status)),
    ]
    .spacing(6)
    .align_y(iced::Center)
    .width(Fill);

    let time_row = row![
        column![
            text(strings().appointment_start_label())
                .size(scaled(12.0))
                .color(muted()),
            text_input("09:00", &editor.start_time)
                .id(start_input_id)
                .on_input(Message::CitaEditorStartTimeChanged)
                .on_submit(Message::SaveCitaEditor)
                .padding([6, 8])
                .size(scaled(13.0))
                .width(Fill),
        ]
        .spacing(4)
        .width(Fill),
        column![
            text(strings().appointment_end_label())
                .size(scaled(12.0))
                .color(muted()),
            text_input("10:00", &editor.end_time)
                .id(end_input_id)
                .on_input(Message::CitaEditorEndTimeChanged)
                .on_submit(Message::SaveCitaEditor)
                .padding([6, 8])
                .size(scaled(13.0))
                .width(Fill),
        ]
        .spacing(4)
        .width(Fill),
    ]
    .spacing(8)
    .width(Fill);

    let mut form = column![
        row![
            text(heading).size(scaled(17.0)).color(text_color()),
            space().width(Fill),
            button(text("×").size(scaled(16.0)).color(muted()))
                .padding([2, 8])
                .on_press(Message::CloseCitaEditor)
                .style(|_, status| menu_button_style(Color::TRANSPARENT, status)),
        ]
        .align_y(iced::Center)
        .width(Fill),
        text_input(strings().appointment_title_placeholder(), &editor.title)
            .id(title_input_id)
            .on_input(Message::CitaEditorTitleChanged)
            .on_submit(Message::SaveCitaEditor)
            .padding([8, 10])
            .size(scaled(14.0))
            .width(Fill),
        column![
            text(strings().appointment_date_label())
                .size(scaled(12.0))
                .color(muted()),
            date_row,
        ]
        .spacing(4)
        .width(Fill),
        time_row,
        column![
            text(strings().appointment_location_label())
                .size(scaled(12.0))
                .color(muted()),
            text_input(
                strings().appointment_location_placeholder(),
                &editor.location
            )
            .id(location_input_id)
            .on_input(Message::CitaEditorLocationChanged)
            .on_submit(Message::SaveCitaEditor)
            .padding([6, 8])
            .size(scaled(13.0))
            .width(Fill),
        ]
        .spacing(4)
        .width(Fill),
    ]
    .spacing(10)
    .width(Fill);

    if entornos.len() > 1 {
        let space_pills: Vec<Element<'a, Message>> = entornos
            .iter()
            .map(|entorno| {
                let selected = editor.entorno_id == entorno.id();
                let tint = accent_swatch(entorno.color());
                button(text(entorno.name()).size(scaled(11.5)))
                    .padding([3, 8])
                    .on_press(Message::CitaEditorEntornoChanged(entorno.id()))
                    .style(move |_, status| pill_button_style(selected, Some(tint), status))
                    .into()
            })
            .collect();
        form = form.push(
            column![
                text(strings().appointment_space_label())
                    .size(scaled(12.0))
                    .color(muted()),
                row(space_pills).spacing(5).wrap(),
            ]
            .spacing(4)
            .width(Fill),
        );
    }

    let active_projects: Vec<&taskflow_core::Proyecto> = proyectos
        .iter()
        .filter(|p| p.entorno_id() == editor.entorno_id && !p.is_archived())
        .collect();
    if !active_projects.is_empty() {
        let mut pills: Vec<Element<'a, Message>> = vec![
            button(text(strings().appointment_no_project()).size(scaled(11.5)))
                .padding([3, 8])
                .on_press(Message::CitaEditorProyectoChanged(None))
                .style(move |_, status| {
                    pill_button_style(editor.proyecto_id.is_none(), Some(accent_color()), status)
                })
                .into(),
        ];
        for proyecto in active_projects {
            let selected = editor.proyecto_id == Some(proyecto.id());
            let tint = accent_swatch(proyecto.color());
            pills.push(
                button(text(proyecto.name()).size(scaled(11.5)))
                    .padding([3, 8])
                    .on_press(Message::CitaEditorProyectoChanged(Some(proyecto.id())))
                    .style(move |_, status| pill_button_style(selected, Some(tint), status))
                    .into(),
            );
        }
        form = form.push(
            column![
                text(strings().appointment_project_label())
                    .size(scaled(12.0))
                    .color(muted()),
                row(pills).spacing(5).wrap(),
            ]
            .spacing(4)
            .width(Fill),
        );
    }

    form = form.push(
        column![
            text(strings().appointment_color_label())
                .size(scaled(12.0))
                .color(muted()),
            color_swatch_picker(editor.color, Message::CitaEditorColorChanged),
        ]
        .spacing(4)
        .width(Fill),
    );

    let notes_editor = text_editor(&editor.notes)
        .placeholder(strings().notes_placeholder())
        .on_action(Message::CitaEditorNotesAction)
        .height(Length::Fixed(scaled(84.0)))
        .size(scaled(13.0));
    form = form.push(
        column![
            text(strings().notes_label())
                .size(scaled(12.0))
                .color(muted()),
            notes_editor,
        ]
        .spacing(4)
        .width(Fill),
    );

    if let Some(error) = &editor.error {
        form = form.push(text(error).size(scaled(12.0)).color(danger()));
    }

    let mut actions = row([]).spacing(8).align_y(iced::Center).width(Fill);
    if editor.editing_id.is_some() {
        actions = actions.push(
            button(text(strings().delete()).size(scaled(12.5)).color(danger()))
                .padding([7, 12])
                .on_press(Message::DeleteCitaEditor)
                .style(|_, status| menu_button_style(Color::TRANSPARENT, status)),
        );
    }
    actions = actions
        .push(space().width(Fill))
        .push(
            button(
                text(strings().cancel())
                    .size(scaled(12.5))
                    .color(text_color()),
            )
            .padding([7, 12])
            .on_press(Message::CloseCitaEditor)
            .style(|_, status| menu_button_style(content_bg(), status)),
        )
        .push(
            button(
                text(strings().save())
                    .size(scaled(12.5))
                    .color(accent_text()),
            )
            .padding([7, 14])
            .on_press(Message::SaveCitaEditor)
            .style(|_, status| primary_button_style(status)),
        );
    form = form.push(actions);

    let card = container(scrollable(form).height(Length::Shrink))
        .width(Length::Fixed(scaled(500.0)))
        .max_height(scaled(620.0))
        .padding(18)
        .style(|_| container::Style {
            background: Some(menu_bg().into()),
            border: Border {
                color: menu_border(),
                width: 1.0,
                radius: 10.0.into(),
            },
            ..container::Style::default()
        });

    container(card)
        .width(Fill)
        .height(Fill)
        .center_x(Fill)
        .center_y(Fill)
        .padding(16)
        .into()
}
