use iced::widget::{column, container, mouse_area, row};
use iced::{Element, Fill};
use taskflow_core::{Proyecto, Tarea, TaskBoard};
use taskflow_ui::layout::READING_WIDTH;

use super::components::{
    Due, TaskRow, caption, dot, edit_action, empty_state, error_text, field, icon_button, label,
    outline, page_title, primary, quiet, scroll, segmented, task_meta, task_row,
};
use super::dialogs::create_tarea_form;
use super::kanban::kanban_board;
use super::panels::TaskPanel;
use super::search::search_filter_bar;
use crate::message::Message;
use crate::theme::*;

/// Below this width the board controls move under the project title.
const HEADER_ROW_WIDTH: f32 = 600.0;

pub(super) fn task_board<'a>(
    proyecto: &'a Proyecto,
    tareas: TaskPanel<'a>,
) -> Element<'a, Message> {
    match tareas.board {
        TaskBoard::Checklist => checklist_board(proyecto, tareas),
        TaskBoard::Kanban => kanban_board(proyecto, tareas),
    }
}

/// Project name with its mark, and the controls of the current board.
pub(super) fn board_header<'a>(
    proyecto: &'a Proyecto,
    tareas: TaskPanel<'a>,
    action: Element<'a, Message>,
) -> Element<'a, Message> {
    let s = strings();
    let color = proyecto.color();
    let mut title = row![].spacing(10).align_y(iced::Center).width(Fill);
    if let Some(icon) = proyecto.icon() {
        let ink = if color.is_default() {
            muted()
        } else {
            accent_swatch(color)
        };
        title = title.push(label(icon, TITLE - 4.0, ink));
    } else if !color.is_default() {
        title = title.push(dot(accent_swatch(color), 12.0));
    }
    let archived = proyecto.is_archived();
    let title = title
        .push(page_title(proyecto.name()))
        .push(icon_button("✎", muted(), Message::StartEditActiveProyecto))
        .push(quiet(
            if archived {
                s.unarchive_proyecto()
            } else {
                s.archive_proyecto()
            },
            subtle(),
            Message::SetActiveProyectoArchived(!archived),
        ));

    let tabs = segmented([
        (
            s.checklist(),
            tareas.board == TaskBoard::Checklist,
            Message::SelectTaskBoard(TaskBoard::Checklist),
        ),
        (
            s.kanban(),
            tareas.board == TaskBoard::Kanban,
            Message::SelectTaskBoard(TaskBoard::Kanban),
        ),
    ]);
    let controls = row![tabs, action].spacing(8).align_y(iced::Center);

    let header: Element<'a, Message> = if tareas.viewport.fits(HEADER_ROW_WIDTH) {
        row![title, controls]
            .spacing(12)
            .align_y(iced::Center)
            .into()
    } else {
        column![title, controls].spacing(10).into()
    };
    if archived {
        column![header, archived_banner()].spacing(12).into()
    } else {
        header
    }
}

/// Quiet banner above an archived project, with a one-click restore.
fn archived_banner<'a>() -> Element<'a, Message> {
    let s = strings();
    container(
        row![
            caption(s.archived_proyecto()).width(Fill),
            outline(
                s.unarchive_proyecto(),
                Message::SetActiveProyectoArchived(false)
            ),
        ]
        .spacing(8)
        .align_y(iced::Center),
    )
    .width(Fill)
    .padding([6, 12])
    .style(|_| well_style(RADIUS_CONTROL))
    .into()
}

/// Buttons that move a task among its siblings, only for the moves available.
pub(super) fn reorder_actions<'a>(
    id: taskflow_core::TareaId,
    (can_up, can_down): (bool, bool),
) -> Vec<Element<'a, Message>> {
    let mut actions: Vec<Element<'a, Message>> = Vec::new();
    if can_up {
        actions.push(icon_button("↑", muted(), Message::MoveTareaOrder(id, -1)).into());
    }
    if can_down {
        actions.push(icon_button("↓", muted(), Message::MoveTareaOrder(id, 1)).into());
    }
    actions
}

fn checklist_board<'a>(proyecto: &'a Proyecto, tareas: TaskPanel<'a>) -> Element<'a, Message> {
    let s = strings();
    let siblings = tareas.of_selected_proyecto();
    let items = tareas.filtered_of_selected_proyecto();

    let list: Element<'_, Message> = if siblings.is_empty() {
        empty_state(s.empty_proyecto_tareas(), None)
    } else if items.is_empty() {
        empty_state(s.no_matching_tasks(), None)
    } else {
        // Moving a task among filtered rows would jump over hidden ones.
        let reorder = !tareas.filter.is_active();
        let mut list = column([]).spacing(2).width(Fill);
        for tarea in items {
            let bounds = siblings
                .iter()
                .position(|sibling| sibling.id() == tarea.id())
                .filter(|_| reorder)
                .map(|index| (index > 0, index + 1 < siblings.len()));
            list = list.push(checklist_row(
                tarea,
                tareas,
                bounds.unwrap_or((false, false)),
            ));
            if tareas.editing == Some(tarea.id())
                && let Some(error) = tareas.edit_error
            {
                list = list.push(error_text(error));
            }
        }
        list.into()
    };

    let create = primary(s.create_tarea(), Message::StartCreateTarea).into();
    let mut board = column![
        board_header(proyecto, tareas, create),
        search_filter_bar(tareas),
    ]
    .spacing(16)
    .width(Fill)
    .height(Fill);
    if tareas.creating {
        board = board.push(
            container(create_tarea_form(tareas))
                .padding(12)
                .style(|_| well_style(RADIUS_MENU)),
        );
    }

    container(board.push(scroll(list).height(Fill)))
        .max_width(scaled(READING_WIDTH))
        .into()
}

/// Inline rename used by both boards.
pub(super) fn rename_row<'a>(tarea: &'a Tarea, tareas: TaskPanel<'a>) -> Element<'a, Message> {
    mouse_area(
        field(strings().tarea_title(), tareas.edit_draft)
            .id(tareas.rename_input_id)
            .on_input(Message::TareaRenameChanged)
            .on_submit(Message::SaveTareaRename),
    )
    .on_right_press(Message::OpenTareaItemMenu(tarea.id()))
    .into()
}

fn checklist_row<'a>(
    tarea: &'a Tarea,
    tareas: TaskPanel<'a>,
    order_bounds: (bool, bool),
) -> Element<'a, Message> {
    if tareas.editing == Some(tarea.id()) {
        return rename_row(tarea, tareas);
    }

    let id = tarea.id();
    let mut actions = reorder_actions(id, order_bounds);
    actions.push(edit_action(id));

    mouse_area(task_row(TaskRow {
        tarea,
        completed: tarea.done(),
        motion: tareas.motion,
        on_toggle: Message::ToggleTarea(id),
        meta: task_meta(tarea, tareas.today, Due::of(tarea.done())),
        trailing: None,
        actions,
    }))
    .on_right_press(Message::OpenTareaItemMenu(id))
    .into()
}
