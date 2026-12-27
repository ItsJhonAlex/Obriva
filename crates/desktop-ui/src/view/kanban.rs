use iced::widget::{button, column, container, mouse_area, pin, row, scrollable, space, text};
use iced::{Border, Color, Element, Fill, mouse};
use taskflow_core::{KanbanColumn, Tarea, TareaId};

use super::checklist::{board_tabs, task_item};
use super::dialogs::create_tarea_form;
use super::panels::TaskPanel;
use super::search::{search_filter_bar, task_badges};
use crate::message::Message;
use crate::theme::*;

pub(super) fn kanban_drag_ghost<'a>(tareas: TaskPanel<'a>, id: TareaId) -> Element<'a, Message> {
    let title = tareas
        .tareas
        .iter()
        .find(|tarea| tarea.id() == id)
        .map(Tarea::title)
        .unwrap_or("");

    pin(
        container(text(title).size(scaled(13.0)).color(text_color()))
            .padding([8, 10])
            .style(|_| container::Style {
                background: Some(selected_bg().into()),
                border: Border {
                    color: menu_border(),
                    width: 1.0,
                    radius: 6.0.into(),
                },
                ..container::Style::default()
            }),
    )
    .x(tareas.cursor.x + 12.0)
    .y(tareas.cursor.y + 12.0)
    .into()
}

pub(super) fn kanban_board<'a>(
    proyecto_name: &'a str,
    tareas: TaskPanel<'a>,
) -> Element<'a, Message> {
    let all_items = tareas.of_selected_proyecto();
    let items = tareas.filtered_of_selected_proyecto();
    let no_matches = !all_items.is_empty() && items.is_empty() && tareas.filter.is_active();

    let mut columns = row([]).spacing(10).width(Fill).height(Fill);
    for column in KanbanColumn::ALL {
        columns = columns.push(kanban_column(column, &items, tareas));
    }

    let mut board = column![
        text(proyecto_name).size(scaled(22.0)).color(text_color()),
        board_tabs(tareas.board),
        search_filter_bar(tareas),
    ]
    .spacing(10)
    .width(Fill)
    .height(Fill);

    if no_matches {
        board = board.push(
            text(strings().no_matching_tasks())
                .size(scaled(13.0))
                .color(muted()),
        );
    }

    board = board.push(columns);
    board.into()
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
        text(strings().empty_kanban_column())
            .size(scaled(12.0))
            .color(muted())
            .into()
    } else {
        let mut list = column([]).spacing(6).width(Fill);
        for tarea in cards {
            list = list.push(kanban_card(tarea, tareas));
            if tareas.editing == Some(tarea.id())
                && let Some(error) = tareas.edit_error
            {
                list = list.push(text(error).size(scaled(12.0)).color(danger()));
            }
        }
        list.into()
    };

    let mut body = column![
        row![
            text(strings().kanban_column(kanban_col))
                .size(scaled(12.0))
                .color(muted()),
            space().width(Fill),
            button(text("+").size(scaled(16.0)).color(text_color()))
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
                background: Some(if hovered { menu_hover() } else { menu_bg() }.into()),
                border: Border {
                    color: if hovered {
                        selected_bg()
                    } else {
                        menu_border()
                    },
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

    let id = tarea.id();
    let dragging = tareas.dragging == Some(id);

    let title_row = row![
        text(tarea.title())
            .size(scaled(13.0))
            .color(if dragging { muted() } else { text_color() })
            .width(Fill),
        button(text("···").size(scaled(11.0)).color(muted()))
            .padding([1, 5])
            .on_press(Message::OpenTaskEditor(id))
            .style(|_, status| menu_button_style(Color::TRANSPARENT, status)),
    ]
    .spacing(4)
    .align_y(iced::Center)
    .width(Fill);

    let mut card_body = column![title_row].spacing(6).width(Fill);
    if let Some(badges) = task_badges(tarea, tareas.today) {
        card_body = card_body.push(badges);
    }

    mouse_area(
        container(card_body)
            .width(Fill)
            .padding([8, 10])
            .style(move |_| container::Style {
                background: Some(if dragging { menu_hover() } else { content_bg() }.into()),
                border: Border {
                    color: menu_border(),
                    width: 1.0,
                    radius: 6.0.into(),
                },
                ..container::Style::default()
            }),
    )
    .on_press(Message::StartKanbanDrag(id))
    .on_right_press(Message::OpenTareaItemMenu(id))
    .interaction(if dragging {
        mouse::Interaction::Grabbing
    } else {
        mouse::Interaction::Grab
    })
    .into()
}
