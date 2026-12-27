use iced::widget::{
    button, column, container, mouse_area, pin, row, scrollable, space, text, text_input,
};
use iced::{Border, Color, Element, Fill, Length, mouse};
use taskflow_core::{KanbanColumnDef, KanbanColumnId, Proyecto, Tarea, TareaId};

use super::checklist::{archived_banner, board_tabs, project_title_header, reorder_button, task_item};
use super::dialogs::create_tarea_form;
use super::panels::TaskPanel;
use super::search::{progress_bar, search_filter_bar, task_badges};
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
    proyecto: &'a Proyecto,
    tareas: TaskPanel<'a>,
) -> Element<'a, Message> {
    let all_items = tareas.of_selected_proyecto();
    let items = tareas.filtered_of_selected_proyecto();
    let no_matches = !all_items.is_empty() && items.is_empty() && tareas.filter.is_active();
    let cols = tareas.columns_of_selected_proyecto();
    let use_horizontal_scroll = cols.len() > 3 || tareas.adding_column;
    let col_width = if use_horizontal_scroll {
        Length::Fixed(272.0)
    } else {
        Fill
    };

    let reorder = !tareas.filter.is_active();
    let mut columns_row = row([]).spacing(10).height(Fill);
    if !use_horizontal_scroll {
        columns_row = columns_row.width(Fill);
    }

    for (idx, col) in cols.iter().enumerate() {
        let prev_id = idx.checked_sub(1).map(|i| cols[i].id());
        let next_id = cols.get(idx + 1).map(|c| c.id());
        columns_row = columns_row.push(kanban_column(
            col,
            prev_id,
            next_id,
            &items,
            tareas,
            col_width,
            reorder,
        ));
    }

    if tareas.adding_column {
        columns_row = columns_row.push(add_column_panel(tareas));
    }

    let columns_view: Element<'a, Message> = if use_horizontal_scroll {
        scrollable(columns_row)
            .direction(scrollable::Direction::Horizontal(
                scrollable::Scrollbar::default(),
            ))
            .width(Fill)
            .height(Fill)
            .into()
    } else {
        columns_row.into()
    };

    let tabs_row = row![
        board_tabs(tareas.board),
        space().width(Fill),
        button(text(strings().add_column()).size(scaled(12.0)).color(text_color()))
            .padding([5, 10])
            .on_press(Message::StartAddKanbanColumn)
            .style(|_, status| menu_button_style(menu_bg(), status)),
    ]
    .spacing(8)
    .align_y(iced::Center)
    .width(Fill);

    let mut board = column![project_title_header(proyecto)]
        .spacing(10)
        .width(Fill)
        .height(Fill);
    if proyecto.is_archived() {
        board = board.push(archived_banner());
    }
    let mut board = board
        .push(tabs_row)
        .push(search_filter_bar(tareas))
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

    board = board.push(columns_view);
    board.into()
}

fn add_column_panel<'a>(tareas: TaskPanel<'a>) -> Element<'a, Message> {
    let mut form = column![
        text(strings().add_column()).size(scaled(12.0)).color(muted()),
        text_input(strings().column_name_placeholder(), tareas.new_column_name)
            .id(tareas.new_column_input_id)
            .on_input(Message::NewKanbanColumnNameChanged)
            .on_submit(Message::CreateKanbanColumn)
            .padding(7)
            .size(scaled(13.0))
            .width(Fill),
        button(
            text(if tareas.new_column_is_done {
                format!("✓ {}", strings().done_column_flag())
            } else {
                strings().done_column_flag().to_owned()
            })
            .size(scaled(12.0)),
        )
        .padding([4, 9])
        .on_press(Message::ToggleNewKanbanColumnDone)
        .style(move |_, status| pill_button_style(tareas.new_column_is_done, None, status)),
        row![
            button(text(strings().add()).size(scaled(12.0)))
                .padding([6, 12])
                .on_press(Message::CreateKanbanColumn)
                .style(|_, status| primary_button_style(status)),
            button(text(strings().cancel()).size(scaled(12.0)).color(muted()))
                .padding([6, 10])
                .on_press(Message::CancelAddKanbanColumn)
                .style(|_, status| menu_button_style(Color::TRANSPARENT, status)),
        ]
        .spacing(6),
    ]
    .spacing(8)
    .width(Fill);

    if let Some(err) = tareas.column_error {
        form = form.push(text(err).size(scaled(12.0)).color(danger()));
    }

    container(form)
        .width(Length::Fixed(240.0))
        .padding(10)
        .style(|_| container::Style {
            background: Some(menu_bg().into()),
            border: Border {
                color: menu_border(),
                width: 1.0,
                radius: 8.0.into(),
            },
            ..container::Style::default()
        })
        .into()
}

pub(super) fn kanban_column<'a>(
    col: &'a KanbanColumnDef,
    prev_col: Option<KanbanColumnId>,
    next_col: Option<KanbanColumnId>,
    items: &[&'a Tarea],
    tareas: TaskPanel<'a>,
    width: Length,
    reorder: bool,
) -> Element<'a, Message> {
    let col_id = col.id();
    let cards: Vec<&'a Tarea> = items
        .iter()
        .copied()
        .filter(|tarea| tarea.column_id() == Some(col_id))
        .collect();
    let card_count = cards.len();

    let list: Element<'_, Message> = if cards.is_empty() {
        text(strings().empty_kanban_column())
            .size(scaled(12.0))
            .color(muted())
            .into()
    } else {
        let mut list = column([]).spacing(6).width(Fill);
        let count = cards.len();
        for (card_index, tarea) in cards.into_iter().enumerate() {
            let bounds = reorder.then_some((card_index > 0, card_index + 1 < count));
            list = list.push(kanban_card(tarea, prev_col, next_col, tareas, bounds));
            if tareas.editing == Some(tarea.id())
                && let Some(error) = tareas.edit_error
            {
                list = list.push(text(error).size(scaled(12.0)).color(danger()));
            }
        }
        list.into()
    };

    let header: Element<'a, Message> = if tareas.editing_column == Some(col_id) {
        let mut edit_col = column![
            row![
                text_input(
                    strings().column_name_placeholder(),
                    tareas.column_rename_draft,
                )
                .id(tareas.column_rename_input_id)
                .on_input(Message::KanbanColumnRenameChanged)
                .on_submit(Message::SaveKanbanColumnRename)
                .padding([4, 7])
                .size(scaled(12.0))
                .width(Fill),
                button(text("✓").size(scaled(12.0)).color(text_color()))
                    .padding([3, 7])
                    .on_press(Message::SaveKanbanColumnRename)
                    .style(|_, status| menu_button_style(selected_bg(), status)),
                button(text("×").size(scaled(13.0)).color(muted()))
                    .padding([3, 6])
                    .on_press(Message::CancelRenameKanbanColumn)
                    .style(|_, status| menu_button_style(Color::TRANSPARENT, status)),
            ]
            .spacing(4)
            .align_y(iced::Center)
            .width(Fill)
        ]
        .spacing(4)
        .width(Fill);
        if let Some(err) = tareas.column_rename_error {
            edit_col = edit_col.push(text(err).size(scaled(11.0)).color(danger()));
        }
        edit_col.into()
    } else {
        let mut title_row = row![
            text(strings().display_column_name(col.name()))
                .size(scaled(12.0))
                .color(text_color()),
            text(format!("{card_count}"))
                .size(scaled(11.0))
                .color(muted()),
        ]
        .spacing(6)
        .align_y(iced::Center);
        if col.is_done() {
            title_row = title_row.push(text("✓").size(scaled(11.0)).color(accent_color()));
        }
        title_row = title_row
            .push(space().width(Fill))
            .push(
                button(text("+").size(scaled(15.0)).color(text_color()))
                    .padding([1, 6])
                    .on_press(Message::StartCreateKanbanTarea(col_id))
                    .style(|_, status| menu_button_style(Color::TRANSPARENT, status)),
            )
            .push(
                button(text("···").size(scaled(11.0)).color(muted()))
                    .padding([2, 6])
                    .on_press(Message::OpenKanbanColumnMenu(col_id))
                    .style(|_, status| menu_button_style(Color::TRANSPARENT, status)),
            )
            .width(Fill);
        title_row.into()
    };

    let mut body = column![header, scrollable(list).height(Fill).width(Fill)]
        .spacing(8)
        .width(Fill)
        .height(Fill);

    if tareas.creating && tareas.creating_column == Some(col_id) {
        body = body.push(create_tarea_form(tareas));
    }

    let hovered = tareas.dragging.is_some() && tareas.hover_column == Some(col_id);
    mouse_area(
        container(body)
            .width(width)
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
    .on_enter(Message::HoverKanbanColumn(col_id))
    .on_exit(Message::LeaveKanbanColumn(col_id))
    .into()
}

pub(super) fn kanban_card<'a>(
    tarea: &'a Tarea,
    prev_col: Option<KanbanColumnId>,
    next_col: Option<KanbanColumnId>,
    tareas: TaskPanel<'a>,
    order_bounds: Option<(bool, bool)>,
) -> Element<'a, Message> {
    if tareas.editing == Some(tarea.id()) {
        return task_item(tarea, tareas);
    }

    let id = tarea.id();
    let dragging = tareas.dragging == Some(id);

    let mut title_row = row![
        text(tarea.title())
            .size(scaled(13.0))
            .color(if dragging { muted() } else { text_color() })
            .width(Fill),
    ]
    .spacing(2)
    .align_y(iced::Center)
    .width(Fill);

    if let Some((can_up, can_down)) = order_bounds {
        title_row = title_row
            .push(reorder_button("↑", id, -1, can_up))
            .push(reorder_button("↓", id, 1, can_down));
    }

    if let Some(prev) = prev_col {
        title_row = title_row.push(
            button(text("‹").size(scaled(12.0)).color(muted()))
                .padding([1, 4])
                .on_press(Message::MoveKanbanTareaDirect(id, prev))
                .style(|_, status| menu_button_style(Color::TRANSPARENT, status)),
        );
    }
    if let Some(next) = next_col {
        title_row = title_row.push(
            button(text("›").size(scaled(12.0)).color(muted()))
                .padding([1, 4])
                .on_press(Message::MoveKanbanTareaDirect(id, next))
                .style(|_, status| menu_button_style(Color::TRANSPARENT, status)),
        );
    }
    title_row = title_row.push(
        button(text("···").size(scaled(11.0)).color(muted()))
            .padding([1, 5])
            .on_press(Message::OpenTaskEditor(id))
            .style(|_, status| menu_button_style(Color::TRANSPARENT, status)),
    );

    let mut card_body = column![title_row].spacing(6).width(Fill);
    if let Some(badges) = task_badges(tarea, tareas.today) {
        card_body = card_body.push(badges);
    }
    if let Some((done, total)) = tarea.subtask_progress() {
        card_body = card_body.push(progress_bar(done, total, 4.0));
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
