use iced::widget::{button, column, container, mouse_area, pin, row, scrollable, space, stack};
use iced::{Border, Element, Fill, Length, Padding, mouse};
use taskflow_core::{KanbanColumnDef, KanbanColumnId, Proyecto, Tarea, TareaId};

use super::checklist::{archive_bar, board_header, rename_row, reorder_actions};
use super::components::{
    Due, caption, edit_action, error_text, field, icon_button, label, meta_line, outline, primary,
    quiet, ring, scroll_x, strong, task_meta, with_hover_actions,
};
use super::dialogs::create_tarea_form;
use super::drag_handle::DragHandle;
use super::panels::TaskPanel;
use super::search::search_filter_bar;
use crate::app::{KANBAN_BOARD_ID, kanban_column_scroll_id};
use crate::message::Message;
use crate::theme::*;

/// Height of the place to drop a card at the end of a column.
const END_ZONE_HEIGHT: f32 = 120.0;
const COLUMN_WIDTH: f32 = 264.0;
const COLUMN_GAP: f32 = 12.0;
/// How much accent a card shows right after being dropped.
const SETTLE_STRENGTH: f32 = 0.32;

/// The dragged card follows the pointer above everything else.
pub(super) fn kanban_drag_ghost<'a>(tareas: TaskPanel<'a>, id: TareaId) -> Element<'a, Message> {
    let title = tareas
        .tareas
        .iter()
        .find(|tarea| tarea.id() == id)
        .map(Tarea::title)
        .unwrap_or("");

    pin(container(label(title, BODY, text_color()))
        .max_width(scaled(COLUMN_WIDTH - 16.0))
        .padding([11, 12])
        .style(|_| floating_style(RADIUS_CONTROL)))
    .x(tareas.cursor.x + 12.0)
    .y(tareas.cursor.y + 12.0)
    .into()
}

pub(super) fn kanban_board<'a>(
    proyecto: &'a Proyecto,
    tareas: TaskPanel<'a>,
) -> Element<'a, Message> {
    let s = strings();
    let items = tareas.filtered_of_selected_proyecto();
    let no_matches =
        tareas.filter.is_active() && items.is_empty() && !tareas.of_selected_proyecto().is_empty();
    let columns = tareas.columns_of_selected_proyecto();
    let shown = columns.len() + usize::from(tareas.adding_column);
    let scrolls = tareas.viewport.kanban_scrolls(shown);
    let width = if scrolls {
        Length::Fixed(scaled(COLUMN_WIDTH))
    } else {
        Fill
    };

    let mut board_row = row([]).spacing(COLUMN_GAP).height(Fill);
    for (index, column) in columns.iter().enumerate() {
        let neighbours = Neighbours {
            previous: index.checked_sub(1).map(|index| columns[index].id()),
            next: columns.get(index + 1).map(|column| column.id()),
        };
        board_row = board_row.push(kanban_column(
            index, column, neighbours, &items, tareas, width,
        ));
    }
    if tareas.adding_column {
        board_row = board_row.push(add_column_panel(tareas, width));
    }
    let board_view: Element<'a, Message> = if scrolls {
        // Room below the columns for the scroll bar.
        scroll_x(container(board_row).padding(Padding::ZERO.bottom(12)))
            .id(KANBAN_BOARD_ID)
            .on_scroll(|viewport| Message::KanbanViewport(None, viewport.bounds()))
            .height(Fill)
            .into()
    } else {
        board_row.width(Fill).into()
    };

    let add_column = outline(s.add_column(), Message::StartAddKanbanColumn).into();
    let mut board = column![
        board_header(proyecto, tareas, add_column),
        search_filter_bar(tareas),
    ]
    .push(archive_bar(tareas))
    .spacing(16)
    .width(Fill)
    .height(Fill);
    if no_matches {
        board = board.push(caption(s.no_matching_tasks()));
    }
    board.push(board_view).into()
}

fn add_column_panel<'a>(tareas: TaskPanel<'a>, width: Length) -> Element<'a, Message> {
    let s = strings();
    let is_done = tareas.new_column_is_done;
    let mut form = column![
        field(s.column_name_placeholder(), tareas.new_column_name)
            .id(tareas.new_column_input_id)
            .on_input(Message::NewKanbanColumnNameChanged)
            .on_submit(Message::CreateKanbanColumn),
        button(
            row![
                ring(if is_done { 1.0 } else { 0.0 }, None, 16.0),
                label(s.done_column_flag(), CONTROL, text_color()),
            ]
            .spacing(8)
            .align_y(iced::Center),
        )
        .width(Fill)
        .padding([6, 8])
        .on_press(Message::ToggleNewKanbanColumnDone)
        .style(|_, status| ghost_button(iced::Color::TRANSPARENT, RADIUS_CONTROL, status)),
        row![
            primary(s.add(), Message::CreateKanbanColumn),
            quiet(s.cancel(), muted(), Message::CancelAddKanbanColumn),
        ]
        .spacing(6),
    ]
    .spacing(8);
    if let Some(error) = tareas.column_error {
        form = form.push(error_text(error));
    }

    container(form)
        .width(width)
        .padding(12)
        .style(|_| well_style(RADIUS_PANEL))
        .into()
}

/// Columns next to the one being drawn.
#[derive(Clone, Copy)]
struct Neighbours {
    previous: Option<KanbanColumnId>,
    next: Option<KanbanColumnId>,
}

fn column_rename<'a>(tareas: TaskPanel<'a>) -> Element<'a, Message> {
    let mut form = column![
        row![
            field(
                strings().column_name_placeholder(),
                tareas.column_rename_draft
            )
            .id(tareas.column_rename_input_id)
            .padding([5, 8])
            .on_input(Message::KanbanColumnRenameChanged)
            .on_submit(Message::SaveKanbanColumnRename),
            icon_button("✓", accent_ink(), Message::SaveKanbanColumnRename),
            icon_button("×", muted(), Message::CancelRenameKanbanColumn),
        ]
        .spacing(4)
        .align_y(iced::Center)
    ]
    .spacing(4);
    if let Some(error) = tareas.column_rename_error {
        form = form.push(error_text(error));
    }
    form.into()
}

/// `shown` are the cards that pass the filter and `total` all of them: the
/// limit is about the work in the column, not about what is on screen.
fn column_title<'a>(
    column: &'a KanbanColumnDef,
    shown: usize,
    total: usize,
) -> Element<'a, Message> {
    let id = column.id();
    let count = match column.limit() {
        Some(limit) => format!("{total}/{limit}"),
        None => shown.to_string(),
    };
    let count = if column.is_over_limit(total) {
        strong(count, META, danger())
    } else {
        caption(count)
    };
    let mut title = row![].spacing(8).align_y(iced::Center);
    if column.is_done() {
        title = title.push(ring(1.0, None, 14.0));
    }
    title
        .push(strong(
            strings().display_column_name(column.name()),
            CONTROL,
            text_color(),
        ))
        .push(count)
        .push(space().width(Fill))
        .push(
            row![
                icon_button("+", text_color(), Message::StartCreateKanbanTarea(id)),
                icon_button("···", muted(), Message::OpenKanbanColumnMenu(id)),
            ]
            .spacing(2),
        )
        .into()
}

fn kanban_column<'a>(
    position: usize,
    column_def: &'a KanbanColumnDef,
    neighbours: Neighbours,
    items: &[&'a Tarea],
    tareas: TaskPanel<'a>,
    width: Length,
) -> Element<'a, Message> {
    let id = column_def.id();
    let cards: Vec<&'a Tarea> = items
        .iter()
        .copied()
        .filter(|tarea| tarea.column_id() == Some(id))
        .collect();
    let count = cards.len();

    let header = if tareas.editing_column == Some(id) {
        column_rename(tareas)
    } else {
        let total = tareas
            .of_selected_proyecto()
            .into_iter()
            .filter(|tarea| tarea.column_id() == Some(id))
            .count();
        column_title(column_def, count, total)
    };

    let reorder = !tareas.filter.is_active();
    let slot_hover = tareas.dragging.is_some() && reorder;
    let others = cards
        .iter()
        .filter(|tarea| Some(tarea.id()) != tareas.dragging)
        .count();
    let preview = (slot_hover && tareas.hover_column == Some(id))
        .then(|| tareas.hover_index.unwrap_or(others));
    let mut list = column([]).spacing(8).width(Fill);
    if cards.is_empty() {
        if preview == Some(0) {
            list = list.push(insert_gap());
        }
        let empty = container(label(strings().empty_kanban_column(), META, subtle()))
            .center_x(Fill)
            .padding([16, 0]);
        let empty: Element<'a, Message> = if slot_hover {
            mouse_area(empty.height(scaled(END_ZONE_HEIGHT)))
                .on_enter(Message::HoverKanbanSlot {
                    column: id,
                    index: 0,
                })
                .on_move(move |_| Message::HoverKanbanSlot {
                    column: id,
                    index: 0,
                })
                .into()
        } else {
            empty.into()
        };
        list = list.push(empty);
    }
    let mut seen = 0;
    for (index, tarea) in cards.iter().copied().enumerate() {
        let is_dragged = tareas.dragging == Some(tarea.id());
        if !is_dragged && preview == Some(seen) {
            list = list.push(insert_gap());
        }
        let bounds = if reorder {
            (index > 0, index + 1 < count)
        } else {
            (false, false)
        };
        list = list.push(kanban_card(
            tarea,
            column_def.is_done(),
            neighbours,
            tareas,
            bounds,
            &cards,
            id,
        ));
        if tareas.editing == Some(tarea.id())
            && let Some(error) = tareas.edit_error
        {
            list = list.push(error_text(error));
        }
        if !is_dragged {
            seen += 1;
        }
    }
    if !cards.is_empty() && preview == Some(others) {
        list = list.push(insert_gap());
    }
    if slot_hover && !cards.is_empty() {
        list = list.push(
            mouse_area(space().width(Fill).height(scaled(END_ZONE_HEIGHT)))
                .on_enter(Message::HoverKanbanSlot {
                    column: id,
                    index: others,
                })
                .on_move(move |_| Message::HoverKanbanSlot {
                    column: id,
                    index: others,
                }),
        );
    }

    // The scroll area clips shadows, so the cards keep a small inner margin
    // that the column padding gives back: 8 px on every side in total.
    let cards = scrollable(container(list).padding(Padding {
        top: 2.0,
        right: 6.0,
        bottom: 6.0,
        left: 4.0,
    }))
    .direction(scrollable::Direction::Vertical(
        scrollable::Scrollbar::new().width(4).scroller_width(4),
    ))
    .id(kanban_column_scroll_id(position))
    // Always attached: it only reports an area when something changes.
    .on_scroll(move |viewport| Message::KanbanViewport(Some(position), viewport.bounds()))
    .style(scroll_style)
    .width(Fill)
    .height(Fill);

    let mut body = column![container(header).padding([0, 6])].spacing(6);
    if tareas.creating && tareas.creating_column == Some(id) {
        body = body.push(container(create_tarea_form(tareas)).padding([0, 4]));
    }

    let is_target = tareas.dragging.is_some() && tareas.hover_column == Some(id);
    mouse_area(
        container(body.push(cards))
            .width(width)
            .height(Fill)
            .padding(Padding {
                top: 8.0,
                right: 2.0,
                bottom: 4.0,
                left: 4.0,
            })
            .style(move |_| {
                let mut style = well_style(RADIUS_PANEL);
                if is_target {
                    style.border = Border {
                        color: accent_mark(),
                        width: 2.0,
                        radius: RADIUS_PANEL.into(),
                    };
                }
                style
            }),
    )
    .on_enter(Message::HoverKanbanColumn(id))
    .on_exit(Message::LeaveKanbanColumn(id))
    .into()
}

fn insert_gap<'a>() -> Element<'a, Message> {
    container(space().width(Fill).height(2))
        .width(Fill)
        .style(|_| container::Style {
            background: Some(accent_mark().into()),
            border: Border {
                radius: 1.0.into(),
                ..Border::default()
            },
            ..container::Style::default()
        })
        .into()
}

fn slot_index(cards: &[&Tarea], dragged: Option<TareaId>, card: TareaId, after: bool) -> usize {
    let others: Vec<TareaId> = cards
        .iter()
        .map(|tarea| tarea.id())
        .filter(|id| Some(*id) != dragged)
        .collect();
    if Some(card) == dragged {
        return cards
            .iter()
            .take_while(|tarea| tarea.id() != card)
            .filter(|tarea| Some(tarea.id()) != dragged)
            .count();
    }
    let pos = others.iter().position(|id| *id == card).unwrap_or(0);
    if after { pos + 1 } else { pos }
}

fn kanban_card<'a>(
    tarea: &'a Tarea,
    in_done_column: bool,
    neighbours: Neighbours,
    tareas: TaskPanel<'a>,
    order_bounds: (bool, bool),
    cards: &[&'a Tarea],
    column: KanbanColumnId,
) -> Element<'a, Message> {
    if tareas.editing == Some(tarea.id()) {
        return rename_row(tarea, tareas);
    }

    let id = tarea.id();
    // The card is in the air: its place stays as a sunken gap of equal size.
    let dragging = tareas.dragging == Some(id);
    let highlighted = tareas.highlighted == Some(id);
    let ink = if dragging {
        faded(muted(), 0.6)
    } else {
        text_color()
    };
    let mut content = column![label(tarea.title(), BODY, ink).width(Fill)].spacing(6);
    let meta = task_meta(tarea, tareas.today, Due::of(in_done_column));
    if !meta.is_empty() {
        content = content.push(meta_line(meta));
    }
    let background = tinted_card(
        accent_color(),
        SETTLE_STRENGTH * tareas.motion.settle_tint(id),
    );
    let base = container(content)
        .width(Fill)
        .padding([11, 12])
        .style(move |_| {
            let mut style = if dragging {
                well_style(RADIUS_CONTROL)
            } else {
                card_style(background)
            };
            if highlighted {
                style.border.color = accent_mark();
                style.border.width = 1.5;
            }
            style
        });

    // Nothing pops up under the pointer while another card is being dragged.
    let actions = if tareas.dragging.is_some() {
        Vec::new()
    } else {
        let mut actions = reorder_actions(id, order_bounds);
        if let Some(previous) = neighbours.previous {
            let message = Message::MoveKanbanTareaDirect(id, previous);
            actions.push(icon_button("‹", muted(), message).into());
        }
        if let Some(next) = neighbours.next {
            let message = Message::MoveKanbanTareaDirect(id, next);
            actions.push(icon_button("›", muted(), message).into());
        }
        actions.push(edit_action(id));
        // They cover much of the card, so it can also be dragged from them.
        let actions = row(actions).spacing(2).align_y(iced::Center);
        vec![DragHandle::new(actions, Message::StartKanbanDrag(id)).into()]
    };

    let card = mouse_area(with_hover_actions(base, actions, true))
        .on_press(Message::PressKanbanCard(id))
        .on_right_press(Message::OpenTareaItemMenu(id))
        .interaction(if dragging {
            mouse::Interaction::Grabbing
        } else {
            mouse::Interaction::Grab
        });

    if tareas.dragging.is_some() && !tareas.filter.is_active() {
        let before = slot_index(cards, tareas.dragging, id, false);
        let after = slot_index(cards, tareas.dragging, id, true);
        let half = |index: usize| {
            mouse_area(space().width(Fill).height(Fill))
                .on_enter(Message::HoverKanbanSlot { column, index })
                .on_move(move |_| Message::HoverKanbanSlot { column, index })
        };
        stack![
            card,
            column![half(before), half(after)].width(Fill).height(Fill),
        ]
        .width(Fill)
        .into()
    } else {
        card.into()
    }
}
