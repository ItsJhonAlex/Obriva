use iced::widget::{
    button, checkbox, column, container, mouse_area, rich_text, row, scrollable, space, span, text,
    text_input,
};
use iced::{Border, Color, Element, Fill, Length};
use taskflow_core::{Proyecto, Tarea, TaskBoard};

use super::dialogs::create_tarea_form;
use super::kanban::kanban_board;
use super::panels::TaskPanel;
use super::search::{progress_bar, search_filter_bar, task_badges};
use crate::message::Message;
use crate::theme::*;

pub(super) fn project_title_header<'a>(proyecto: &'a Proyecto) -> Element<'a, Message> {
    let mut header = row([]).spacing(8).align_y(iced::Center);
    if !proyecto.color().is_default() {
        header = header.push(color_dot(accent_swatch(proyecto.color()), 10.0));
    }
    if let Some(icon) = proyecto.icon() {
        let icon_color = if proyecto.color().is_default() {
            text_color()
        } else {
            accent_swatch(proyecto.color())
        };
        header = header.push(text(icon).size(scaled(19.0)).color(icon_color));
    }
    header = header.push(text(proyecto.name()).size(scaled(22.0)).color(text_color()));
    header = header.push(
        button(text("✎").size(scaled(13.0)).color(muted()))
            .padding([3, 7])
            .on_press(Message::StartEditActiveProyecto)
            .style(|_, status| menu_button_style(Color::TRANSPARENT, status)),
    );
    let archived = proyecto.is_archived();
    header = header.push(
        button(
            text(if archived {
                strings().unarchive_proyecto()
            } else {
                strings().archive_proyecto()
            })
            .size(scaled(11.5))
            .color(muted()),
        )
        .padding([3, 7])
        .on_press(Message::SetActiveProyectoArchived(!archived))
        .style(|_, status| menu_button_style(Color::TRANSPARENT, status)),
    );
    header.into()
}

/// Subtle banner shown above an archived project's board, with a one-click
/// restore action.
pub(super) fn archived_banner<'a>() -> Element<'a, Message> {
    container(
        row![
            text(strings().archived_proyecto())
                .size(scaled(12.5))
                .color(muted()),
            space().width(Fill),
            button(
                text(strings().unarchive_proyecto())
                    .size(scaled(12.0))
                    .color(text_color())
            )
            .padding([3, 9])
            .on_press(Message::SetActiveProyectoArchived(false))
            .style(|_, status| menu_button_style(selected_bg(), status)),
        ]
        .spacing(8)
        .align_y(iced::Center),
    )
    .width(Fill)
    .padding([6, 10])
    .style(|_| container::Style {
        background: Some(menu_bg().into()),
        border: Border {
            color: menu_border(),
            width: 1.0,
            radius: 6.0.into(),
        },
        ..container::Style::default()
    })
    .into()
}

/// Compact muted reorder button. Renders an empty placeholder of the same
/// size when the move is not available so rows stay aligned.
pub(super) fn reorder_button<'a>(
    label: &'static str,
    id: taskflow_core::TareaId,
    delta: isize,
    enabled: bool,
) -> Element<'a, Message> {
    if !enabled {
        return space().width(Length::Fixed(20.0)).into();
    }
    button(text(label).size(scaled(11.0)).color(muted()))
        .padding([1, 4])
        .on_press(Message::MoveTareaOrder(id, delta))
        .style(|_, status| menu_button_style(Color::TRANSPARENT, status))
        .into()
}

pub(super) fn task_board<'a>(
    proyecto: &'a Proyecto,
    tareas: TaskPanel<'a>,
) -> Element<'a, Message> {
    match tareas.board {
        TaskBoard::Checklist => checklist_board(proyecto, tareas),
        TaskBoard::Kanban => kanban_board(proyecto, tareas),
    }
}

pub(super) fn board_tabs(current: TaskBoard) -> Element<'static, Message> {
    row![
        board_tab(strings().checklist(), TaskBoard::Checklist, current),
        board_tab(strings().kanban(), TaskBoard::Kanban, current),
    ]
    .spacing(6)
    .into()
}

pub(super) fn board_tab(
    label: &'static str,
    board: TaskBoard,
    current: TaskBoard,
) -> Element<'static, Message> {
    let selected = board == current;
    button(text(label).size(scaled(13.0)).color(text_color()))
        .padding([6, 10])
        .on_press(Message::SelectTaskBoard(board))
        .style(move |_, status| {
            menu_button_style(
                if selected {
                    selected_bg()
                } else {
                    Color::TRANSPARENT
                },
                status,
            )
        })
        .into()
}

pub(super) fn checklist_board<'a>(
    proyecto: &'a Proyecto,
    tareas: TaskPanel<'a>,
) -> Element<'a, Message> {
    let all_items = tareas.of_selected_proyecto();
    let items = tareas.filtered_of_selected_proyecto();

    let list: Element<'_, Message> = if all_items.is_empty() {
        text(strings().empty_proyecto_tareas())
            .size(scaled(14.0))
            .color(muted())
            .into()
    } else if items.is_empty() {
        text(strings().no_matching_tasks())
            .size(scaled(14.0))
            .color(muted())
            .into()
    } else {
        let reorder = !tareas.filter.is_active();
        let siblings = tareas.of_selected_proyecto();
        let mut list_col = column([]).spacing(4).width(Fill);
        for tarea in items {
            let pos = siblings.iter().position(|t| t.id() == tarea.id());
            let bounds = if reorder {
                pos.map(|pos| (pos > 0, pos + 1 < siblings.len()))
            } else {
                None
            };
            list_col = list_col.push(task_item_with_order(tarea, tareas, bounds));
            if tareas.editing == Some(tarea.id())
                && let Some(error) = tareas.edit_error
            {
                list_col = list_col.push(text(error).size(scaled(12.0)).color(danger()));
            }
        }
        list_col.into()
    };

    let mut board = column![project_title_header(proyecto)]
        .spacing(10)
        .width(Fill)
        .height(Fill);
    if proyecto.is_archived() {
        board = board.push(archived_banner());
    }
    let mut board = board
        .push(board_tabs(tareas.board))
        .push(search_filter_bar(tareas))
        .push(task_header())
        .push(scrollable(list).height(Fill).width(Fill));

    if tareas.creating {
        board = board.push(create_tarea_form(tareas));
    }

    board.into()
}

pub(super) fn task_header<'a>() -> Element<'a, Message> {
    row![
        text(strings().tareas()).size(scaled(12.0)).color(muted()),
        space().width(Fill),
        button(text("+").size(scaled(16.0)).color(text_color()))
            .padding([1, 7])
            .on_press(Message::StartCreateTarea)
            .style(|_, status| menu_button_style(Color::TRANSPARENT, status)),
    ]
    .spacing(8)
    .align_y(iced::Center)
    .width(Fill)
    .into()
}

pub(super) fn task_item<'a>(tarea: &'a Tarea, tareas: TaskPanel<'a>) -> Element<'a, Message> {
    task_item_with_order(tarea, tareas, None)
}

/// Checklist row. When order bounds are given, shows compact up/down buttons.
pub(super) fn task_item_with_order<'a>(
    tarea: &'a Tarea,
    tareas: TaskPanel<'a>,
    order_bounds: Option<(bool, bool)>,
) -> Element<'a, Message> {
    if tareas.editing == Some(tarea.id()) {
        return mouse_area(
            container(
                text_input(strings().tarea_title(), tareas.edit_draft)
                    .id(tareas.rename_input_id)
                    .on_input(Message::TareaRenameChanged)
                    .on_submit(Message::SaveTareaRename)
                    .padding(6)
                    .width(Fill),
            )
            .width(Fill)
            .padding([4, 6])
            .style(|_| container::Style {
                background: Some(menu_hover().into()),
                border: Border {
                    color: Color::TRANSPARENT,
                    width: 0.0,
                    radius: 6.0.into(),
                },
                ..container::Style::default()
            }),
        )
        .on_right_press(Message::OpenTareaItemMenu(tarea.id()))
        .into();
    }

    let id = tarea.id();
    let title_color = if tarea.done() { muted() } else { text_color() };

    let mut content_col = column![
        rich_text![
            span::<(), iced::Font>(tarea.title())
                .strikethrough(tarea.done())
                .color(title_color)
        ]
        .size(scaled(14.0))
    ]
    .spacing(4)
    .width(Fill);

    if let Some(badges) = task_badges(tarea, tareas.today) {
        content_col = content_col.push(badges);
    }
    if let Some((done, total)) = tarea.subtask_progress() {
        content_col = content_col.push(
            container(progress_bar(done, total, 4.0)).width(iced::Length::Fixed(140.0)),
        );
    }

    let edit_button = button(text(strings().edit()).size(scaled(11.5)).color(muted()))
        .padding([3, 7])
        .on_press(Message::OpenTaskEditor(id))
        .style(|_, status| menu_button_style(Color::TRANSPARENT, status));

    let mut row_content = row![
        checkbox(tarea.done()).on_toggle(move |_| Message::ToggleTarea(id)),
        content_col,
    ]
    .spacing(10)
    .align_y(iced::Center);
    if let Some((can_up, can_down)) = order_bounds {
        row_content = row_content
            .push(reorder_button("↑", id, -1, can_up))
            .push(reorder_button("↓", id, 1, can_down));
    }
    let row_content = row_content.push(edit_button);

    mouse_area(
        container(
            row_content
            .spacing(10)
            .align_y(iced::Center),
        )
        .width(Fill)
        .padding([6, 8])
        .style(|_| container::Style {
            background: Some(Color::TRANSPARENT.into()),
            border: Border {
                color: Color::TRANSPARENT,
                width: 0.0,
                radius: 6.0.into(),
            },
            ..container::Style::default()
        }),
    )
    .on_right_press(Message::OpenTareaItemMenu(id))
    .into()
}
