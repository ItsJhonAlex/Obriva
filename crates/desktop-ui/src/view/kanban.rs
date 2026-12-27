use iced::widget::{button, column, container, mouse_area, pin, row, scrollable, space, text};
use iced::{mouse, Border, Color, Element, Fill};
use taskflow_core::{KanbanColumn, Tarea, TareaId};

use super::checklist::{board_tabs, task_item};
use super::dialogs::create_tarea_form;
use super::panels::TaskPanel;
use crate::message::Message;
use crate::theme::*;

pub(super) fn kanban_drag_ghost<'a>(tareas: TaskPanel<'a>, id: TareaId) -> Element<'a, Message> {
    let title = tareas
        .tareas
        .iter()
        .find(|tarea| tarea.id() == id)
        .map(Tarea::title)
        .unwrap_or("");

    pin(container(text(title).size(13).color(TEXT))
        .padding([8, 10])
        .style(|_| container::Style {
            background: Some(SELECTED_BG.into()),
            border: Border {
                color: MENU_BORDER,
                width: 1.0,
                radius: 6.0.into(),
            },
            ..container::Style::default()
        }))
    .x(tareas.cursor.x + 12.0)
    .y(tareas.cursor.y + 12.0)
    .into()
}

pub(super) fn kanban_board<'a>(proyecto_name: &'a str, tareas: TaskPanel<'a>) -> Element<'a, Message> {
    let items = tareas.of_selected_proyecto();
    let mut columns = row([]).spacing(10).width(Fill).height(Fill);
    for column in KanbanColumn::ALL {
        columns = columns.push(kanban_column(column, &items, tareas));
    }

    column![
        text(proyecto_name).size(22).color(TEXT),
        board_tabs(tareas.board),
        columns,
    ]
    .spacing(12)
    .width(Fill)
    .height(Fill)
    .into()
}

pub(super) fn kanban_column<'a>(
    kanban_col: KanbanColumn,
    items: &[&'a Tarea],
    tareas: TaskPanel<'a>,
) -> Element<'a, Message> {
    let cards: Vec<&'a Tarea> = items
        .iter()
        .copied()
        .filter(|tarea| tarea.column() == Some(kanban_col))
        .collect();

    let list: Element<'_, Message> = if cards.is_empty() {
        text("Sin tareas").size(12).color(MUTED).into()
    } else {
        let mut list = column([]).spacing(6).width(Fill);
        for tarea in cards {
            list = list.push(kanban_card(tarea, tareas));
            if tareas.editing == Some(tarea.id())
                && let Some(error) = tareas.edit_error
            {
                list = list.push(text(error).size(12).color(DANGER));
            }
        }
        list.into()
    };

    let mut body = column![
        row![
            text(kanban_col.label()).size(12).color(MUTED),
            space().width(Fill),
            button(text("+").size(16).color(TEXT))
                .padding([1, 7])
                .on_press(Message::StartCreateKanbanTarea(kanban_col))
                .style(|_, status| menu_button_style(Color::TRANSPARENT, status)),
        ]
        .spacing(8)
        .align_y(iced::Center)
        .width(Fill),
        scrollable(list).height(Fill).width(Fill),
    ]
    .spacing(8)
    .width(Fill)
    .height(Fill);

    if tareas.creating && tareas.creating_column == Some(kanban_col) {
        body = body.push(create_tarea_form(tareas));
    }

    let hovered = tareas.dragging.is_some() && tareas.hover_column == Some(kanban_col);
    mouse_area(
        container(body)
            .width(Fill)
            .height(Fill)
            .padding(10)
            .style(move |_| container::Style {
                background: Some(if hovered { MENU_HOVER } else { MENU_BG }.into()),
                border: Border {
                    color: if hovered { SELECTED_BG } else { MENU_BORDER },
                    width: 1.0,
                    radius: 8.0.into(),
                },
                ..container::Style::default()
            }),
    )
    .on_enter(Message::HoverKanbanColumn(kanban_col))
    .on_exit(Message::LeaveKanbanColumn(kanban_col))
    .into()
}

pub(super) fn kanban_card<'a>(tarea: &'a Tarea, tareas: TaskPanel<'a>) -> Element<'a, Message> {
    if tareas.editing == Some(tarea.id()) {
        return task_item(tarea, tareas);
    }

    let dragging = tareas.dragging == Some(tarea.id());
    mouse_area(
        container(
            text(tarea.title())
                .size(13)
                .color(if dragging { MUTED } else { TEXT }),
        )
            .width(Fill)
            .padding([8, 10])
            .style(move |_| container::Style {
                background: Some(if dragging { MENU_HOVER } else { CONTENT_BG }.into()),
                border: Border {
                    color: MENU_BORDER,
                    width: 1.0,
                    radius: 6.0.into(),
                },
                ..container::Style::default()
            }),
    )
    .on_press(Message::StartKanbanDrag(tarea.id()))
    .on_right_press(Message::OpenTareaItemMenu(tarea.id()))
    .interaction(if dragging {
        mouse::Interaction::Grabbing
    } else {
        mouse::Interaction::Grab
    })
    .into()
}
