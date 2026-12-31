//! Building blocks shared by every surface: text, the Aro ring, controls and
//! rows. Views compose these instead of styling widgets one by one.

use std::borrow::Cow;
use std::fmt;

use iced::widget::text::Span;
use iced::widget::{
    Button, Scrollable, Text, TextInput, button, column, container, hover, pick_list, rich_text,
    row, scrollable, space, span, text, text_input,
};
use iced::{Color, Element, Fill, Font, Length, Padding, Pixels, border};
use taskflow_core::{DueStatus, Priority, Tarea, TareaId};
use taskflow_ui::ring as ring_geometry;

use crate::message::Message;
use crate::motion::Motion;
use crate::theme::*;

/// Diameter of the ring in task rows.
pub(super) const RING: f32 = 18.0;

// --- Text ----------------------------------------------------------------

/// The only way views create text, so the host font and size always apply.
pub(super) fn label<'a>(content: impl Into<Cow<'a, str>>, size: f32, color: Color) -> Text<'a> {
    text(content.into())
        .size(scaled(size))
        .color(color)
        .font(font())
}

pub(super) fn strong<'a>(content: impl Into<Cow<'a, str>>, size: f32, color: Color) -> Text<'a> {
    label(content, size, color).font(font_strong())
}

pub(super) fn page_title<'a>(content: impl Into<Cow<'a, str>>) -> Text<'a> {
    strong(content, TITLE, text_color())
}

pub(super) fn section_title<'a>(content: impl Into<Cow<'a, str>>) -> Text<'a> {
    strong(content, SECTION, text_color())
}

pub(super) fn caption<'a>(content: impl Into<Cow<'a, str>>) -> Text<'a> {
    label(content, META, muted())
}

pub(super) fn error_text<'a>(content: impl Into<Cow<'a, str>>) -> Text<'a> {
    label(content, META, danger())
}

/// Task title. Completed titles are muted and struck through.
pub(super) fn task_title<'a>(title: &'a str, done: bool, size: f32) -> Element<'a, Message> {
    let color = if done { muted() } else { text_color() };
    rich_text([span::<(), Font>(title).strikethrough(done).color(color)])
        .font(font())
        .size(scaled(size))
        .into()
}

/// Title that opens something when pressed.
pub(super) fn linked_title<'a>(
    title: &'a str,
    done: bool,
    size: f32,
    message: Message,
) -> Element<'a, Message> {
    iced::widget::mouse_area(task_title(title, done, size))
        .on_press(message)
        .interaction(iced::mouse::Interaction::Pointer)
        .into()
}

/// Field with its name above.
pub(super) fn labeled<'a>(
    name: impl Into<Cow<'a, str>>,
    control: impl Into<Element<'a, Message>>,
) -> Element<'a, Message> {
    column![caption(name), control.into()]
        .spacing(6)
        .width(Fill)
        .into()
}

// --- Meta line -----------------------------------------------------------

/// One piece of the quiet line under a title.
pub(super) struct Meta<'a> {
    mark: Option<Color>,
    text: Cow<'a, str>,
    color: Color,
    link: Option<Message>,
}

impl<'a> Meta<'a> {
    pub(super) fn new(text: impl Into<Cow<'a, str>>) -> Self {
        Self {
            mark: None,
            text: text.into(),
            color: muted(),
            link: None,
        }
    }

    /// Colour goes on the mark; the text stays neutral.
    pub(super) fn marked(mut self, mark: Color) -> Self {
        self.mark = Some(mark);
        self
    }

    pub(super) fn colored(mut self, color: Color) -> Self {
        self.color = color;
        self
    }

    pub(super) fn linked(mut self, message: Message) -> Self {
        self.link = Some(message);
        self
    }
}

pub(super) fn meta_line<'a>(items: Vec<Meta<'a>>) -> Element<'a, Message> {
    let mut spans: Vec<Span<'a, Message, Font>> = Vec::with_capacity(items.len() * 3);
    for item in items {
        if !spans.is_empty() {
            spans.push(span("  ·  ").color(subtle()));
        }
        if let Some(mark) = item.mark {
            spans.push(span("●  ").color(mark).size(scaled(META - 3.0)));
        }
        spans.push(span(item.text).color(item.color).link_maybe(item.link));
    }
    rich_text(spans)
        .on_link_click(|message| message)
        .font(font())
        .size(scaled(META))
        // Absolute, so the smaller mark does not make its line shorter.
        .line_height(Pixels(scaled(META) * 1.3))
        .into()
}

/// How the meta line of a task shows its due date.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Due {
    /// The surrounding list already says it.
    Hidden,
    /// Only the date: a finished task is no longer late.
    Plain,
    /// The date and whether it is overdue or for today.
    Status,
}

impl Due {
    pub(super) fn of(completed: bool) -> Self {
        if completed { Self::Plain } else { Self::Status }
    }
}

/// Priority, due date, recurrence, tags, subtasks and notes of a task.
pub(super) fn task_meta<'a>(tarea: &'a Tarea, today: &str, due: Due) -> Vec<Meta<'a>> {
    let s = strings();
    let mut items = Vec::new();
    if tarea.priority() != Priority::None {
        items
            .push(Meta::new(s.priority(tarea.priority())).marked(priority_color(tarea.priority())));
    }
    if let Some(date) = tarea.due_date().filter(|_| due != Due::Hidden) {
        let status = match due {
            Due::Status => tarea.due_status(today),
            Due::Hidden | Due::Plain => DueStatus::None,
        };
        let date = s.short_date(date, today);
        let text = match status {
            DueStatus::Overdue => format!("{} {date}", s.due_status_short(status)),
            DueStatus::Today => s.today().to_owned(),
            DueStatus::Upcoming | DueStatus::None => date,
        };
        items.push(Meta::new(text).colored(due_color(status)));
    }
    if tarea.recurrence().is_recurring() {
        items.push(Meta::new(format!("↻ {}", s.recurrence(tarea.recurrence()))));
    }
    for tag in tarea.tags() {
        items.push(Meta::new(format!("#{tag}")));
    }
    if let Some((done, total)) = tarea.subtask_progress() {
        items.push(Meta::new(format!("{done}/{total}")));
    }
    if !tarea.notes().is_empty() {
        items.push(Meta::new(s.has_notes_badge()));
    }
    items
}

// --- Ring ----------------------------------------------------------------

/// The Aro ring. `fill` is 0 while pending and 1 when done; in between it is
/// closing. Finished subtasks show as a centre dot.
pub(super) fn ring<'a>(
    fill: f32,
    progress: Option<(usize, usize)>,
    diameter: f32,
) -> Element<'a, Message> {
    let outer = scaled(diameter);
    let dot = progress.map_or(0.0, |(done, total)| {
        ring_geometry::progress_diameter(ring_geometry::inner_diameter(outer), done, total)
    });
    let disc = ring_geometry::fill_diameter(dot, outer, fill);
    let stroke = if fill > 0.0 || dot > 0.0 {
        accent_mark()
    } else {
        subtle()
    };

    // The check only appears once the disc is large enough to hold it.
    let check: Element<'a, Message> = if fill > 0.6 {
        text("✓")
            .size(outer * 0.66)
            .line_height(1.0)
            .font(font_strong())
            .color(faded(on_accent_mark(), (fill - 0.6) / 0.4))
            .into()
    } else {
        space().into()
    };

    container(
        container(check)
            .center(Length::Fixed(disc))
            .style(move |_| fill_style(accent_mark(), disc / 2.0)),
    )
    .center(Length::Fixed(outer))
    .style(move |_| container::Style {
        border: border::rounded(outer / 2.0)
            .color(stroke)
            .width(ring_geometry::RING_STROKE),
        ..container::Style::default()
    })
    .into()
}

/// Ring that completes or reopens a task.
pub(super) fn ring_toggle<'a>(
    fill: f32,
    progress: Option<(usize, usize)>,
    message: Message,
) -> Element<'a, Message> {
    button(ring(fill, progress, RING))
        .padding(5)
        .on_press(message)
        .style(|_, status| ghost_button(Color::TRANSPARENT, scaled(RING), status))
        .into()
}

/// Ring with its centre marked: the sign of "today" in the navigation.
pub(super) fn today_mark<'a>(color: Color, diameter: f32) -> Element<'a, Message> {
    let outer = scaled(diameter);
    container(dot(color, outer * 0.36))
        .center(Length::Fixed(outer))
        .style(move |_| container::Style {
            border: border::rounded(outer / 2.0)
                .color(color)
                .width(ring_geometry::RING_STROKE),
            ..container::Style::default()
        })
        .into()
}

/// The Obriva logo, redrawn from `assets/obriva.svg`. It keeps its own
/// colours in every theme.
pub(super) fn logo<'a>(size: f32) -> Element<'a, Message> {
    // Measures of the 256 px drawing.
    let unit = scaled(size) / 256.0;
    let cyan = Color::from_rgb8(0x3C, 0xF8, 0xFC);
    let lines = [
        (84.0, Color::from_rgb8(0xE8, 0xFF, 0xFD)),
        (62.0, Color::from_rgb8(0x9B, 0xED, 0xEA)),
        (44.0, cyan),
    ]
    .map(|(width, color)| {
        container(space())
            .width(width * unit)
            .height(12.0 * unit)
            .style(move |_| fill_style(color, 6.0 * unit))
            .into()
    });
    let ring = container(column(lines).spacing(12.0 * unit))
        .center(158.0 * unit)
        .style(move |_| container::Style {
            border: border::rounded(79.0 * unit).color(cyan).width(18.0 * unit),
            ..container::Style::default()
        });
    let background = iced::gradient::Linear::new(iced::Radians(2.4))
        .add_stop(0.0, Color::from_rgb8(0x12, 0x34, 0x3A))
        .add_stop(1.0, Color::from_rgb8(0x0B, 0x1C, 0x22));
    container(ring)
        .center(256.0 * unit)
        .style(move |_| container::Style {
            background: Some(background.into()),
            border: border::rounded(56.0 * unit),
            ..container::Style::default()
        })
        .into()
}

/// Solid coloured dot for projects and spaces.
pub(super) fn dot<'a>(color: Color, size: f32) -> Element<'a, Message> {
    container(space())
        .width(Length::Fixed(size))
        .height(Length::Fixed(size))
        .style(move |_| fill_style(color, size / 2.0))
        .into()
}

/// Thin vertical bar that carries a colour.
pub(super) fn bar<'a>(color: Color, height: impl Into<Length>) -> Element<'a, Message> {
    container(space())
        .width(Length::Fixed(3.0))
        .height(height)
        .style(move |_| fill_style(color, 1.5))
        .into()
}

pub(super) fn hairline<'a>(vertical: bool) -> Element<'a, Message> {
    let (width, height) = if vertical {
        (Length::Fixed(1.0), Fill)
    } else {
        (Fill, Length::Fixed(1.0))
    };
    container(space())
        .width(width)
        .height(height)
        .style(|_| fill_style(divider_bg(), 0.0))
        .into()
}

// --- Icons ---------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Icon {
    Settings,
    Tasks,
    Assistant,
    Data,
    Info,
    Star,
    Feedback,
    Code,
    External,
    Copy,
    Folder,
    Refresh,
    Undo,
    Redo,
}

/// Icon that takes the colour of its button unless one is set.
pub(super) fn icon<'a>(icon: Icon, size: f32) -> Text<'a> {
    let (windows, other) = match icon {
        Icon::Settings => ("\u{E713}", "⚙"),
        Icon::Tasks => ("\u{E9D5}", "✓"),
        Icon::Assistant => ("\u{E99A}", "☺"),
        Icon::Data => ("\u{E74E}", "▤"),
        Icon::Info => ("\u{E946}", "ⓘ"),
        Icon::Star => ("\u{E735}", "★"),
        Icon::Feedback => ("\u{E8BD}", "✎"),
        Icon::Code => ("\u{E943}", "‹›"),
        Icon::External => ("\u{E8A7}", "↗"),
        Icon::Copy => ("\u{E8C8}", "⧉"),
        Icon::Folder => ("\u{E8B7}", "▭"),
        Icon::Refresh => ("\u{E72C}", "↻"),
        Icon::Undo => ("\u{E7A7}", "↶"),
        Icon::Redo => ("\u{E7A6}", "↷"),
    };
    text(if cfg!(windows) { windows } else { other })
        .size(scaled(size))
        .line_height(1.0)
        .font(font_icons())
}

// --- Buttons -------------------------------------------------------------

fn with_icon<'a>(glyph: Text<'a>, content: Text<'a>) -> Element<'a, Message> {
    row![glyph, content].spacing(8).align_y(iced::Center).into()
}

/// Highlighted action beside a primary one.
pub(super) fn accent_action<'a>(
    glyph: Icon,
    content: &'a str,
    message: Message,
) -> Button<'a, Message> {
    button(with_icon(
        icon(glyph, CONTROL).color(accent_mark()),
        action_label(content),
    ))
    .padding([7, 12])
    .on_press(message)
    .style(|_, status| accent_button(status))
}

/// [`outline`] with an icon before the text.
pub(super) fn outline_action<'a>(
    glyph: Icon,
    content: &'a str,
    message: impl Into<Option<Message>>,
) -> Button<'a, Message> {
    button(with_icon(
        icon(glyph, CONTROL),
        text(content).size(scaled(CONTROL)).font(font()),
    ))
    .padding([7, 12])
    .on_press_maybe(message.into())
    .style(|_, status| outline_button(status))
}

/// [`quiet`] with an icon before the text.
pub(super) fn quiet_action<'a>(
    glyph: Icon,
    content: &'a str,
    color: Color,
    message: Message,
) -> Button<'a, Message> {
    button(with_icon(
        icon(glyph, CONTROL).color(color),
        label(content, CONTROL, color),
    ))
    .padding([7, 10])
    .on_press(message)
    .style(|_, status| ghost_button(Color::TRANSPARENT, RADIUS_CONTROL, status))
}

/// Square button with a single glyph.
pub(super) fn icon_button<'a>(
    glyph: impl Into<Cow<'a, str>>,
    color: Color,
    message: Message,
) -> Button<'a, Message> {
    let glyph = label(glyph, BODY, color)
        .font(font_symbols())
        .line_height(1.0);
    button(container(glyph).center(scaled(26.0)))
        .padding(0)
        .on_press(message)
        .style(|_, status| ghost_button(Color::TRANSPARENT, RADIUS_CONTROL - 2.0, status))
}

fn action_label<'a>(content: impl Into<Cow<'a, str>>) -> Text<'a> {
    text(content.into())
        .size(scaled(CONTROL))
        .font(font_strong())
}

/// The one main action of a surface.
pub(super) fn primary<'a>(
    content: impl Into<Cow<'a, str>>,
    message: Message,
) -> Button<'a, Message> {
    button(action_label(content))
        .padding([7, 14])
        .on_press(message)
        .style(|_, status| primary_button(status))
}

pub(super) fn destructive<'a>(
    content: impl Into<Cow<'a, str>>,
    message: Message,
) -> Button<'a, Message> {
    button(action_label(content))
        .padding([7, 14])
        .on_press(message)
        .style(|_, status| danger_button(status))
}

/// Secondary action. Passing `None` disables it.
pub(super) fn outline<'a>(
    content: impl Into<Cow<'a, str>>,
    message: impl Into<Option<Message>>,
) -> Button<'a, Message> {
    button(text(content.into()).size(scaled(CONTROL)).font(font()))
        .padding([7, 12])
        .on_press_maybe(message.into())
        .style(|_, status| outline_button(status))
}

/// Quiet action that only shows a surface when hovered.
pub(super) fn quiet<'a>(
    content: impl Into<Cow<'a, str>>,
    color: Color,
    message: Message,
) -> Button<'a, Message> {
    button(label(content, CONTROL, color))
        .padding([7, 10])
        .on_press(message)
        .style(|_, status| ghost_button(Color::TRANSPARENT, RADIUS_CONTROL, status))
}

// --- Choices -------------------------------------------------------------

/// Two to four exclusive options side by side.
pub(super) fn segmented<'a>(
    options: impl IntoIterator<Item = (&'a str, bool, Message)>,
) -> Element<'a, Message> {
    let options = options.into_iter().map(|(name, selected, message)| {
        let font = if selected { font_strong() } else { font() };
        button(text(name).size(scaled(CONTROL)).font(font))
            .padding([5, 12])
            .on_press(message)
            .style(move |_, status| segment_button(selected, status))
            .into()
    });
    container(row(options).spacing(2))
        .padding(3)
        .style(|_| well_style(RADIUS_CONTROL + 1.0))
        .into()
}

/// Option of a [`pick`] list, compared by value and shown by label.
#[derive(Debug, Clone)]
pub(super) struct Choice<T> {
    value: T,
    label: String,
}

impl<T> Choice<T> {
    pub(super) fn new(value: T, label: impl Into<String>) -> Self {
        Self {
            value,
            label: label.into(),
        }
    }
}

impl<T> fmt::Display for Choice<T> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.label)
    }
}

impl<T: PartialEq> PartialEq for Choice<T> {
    fn eq(&self, other: &Self) -> bool {
        self.value == other.value
    }
}

/// Drop-down list. `active` highlights a filter that is narrowing the view.
pub(super) fn pick<'a, T: Clone + PartialEq + 'a>(
    options: Vec<Choice<T>>,
    selected: Option<T>,
    placeholder: &'static str,
    active: bool,
    on_select: impl Fn(T) -> Message + 'a,
) -> Element<'a, Message> {
    let selected =
        selected.and_then(|value| options.iter().find(|option| option.value == value).cloned());
    pick_list(options, selected, move |choice: Choice<T>| {
        on_select(choice.value)
    })
    .placeholder(placeholder)
    .font(font())
    .text_size(scaled(CONTROL))
    .padding([7, 10])
    .style(move |_, status| pick_style(active, status))
    .menu_style(pick_menu_style)
    .into()
}

// --- Inputs and containers -----------------------------------------------

pub(super) fn field<'a>(placeholder: &str, value: &str) -> TextInput<'a, Message> {
    text_input(placeholder, value)
        .font(font())
        .size(scaled(CONTROL))
        .padding([8, 10])
        .width(Fill)
        .style(input_style)
}

fn scrollbar() -> scrollable::Scrollbar {
    scrollable::Scrollbar::new().width(6).scroller_width(6)
}

/// Vertical scroll area with room for the bar on the right.
pub(super) fn scroll<'a>(content: impl Into<Element<'a, Message>>) -> Scrollable<'a, Message> {
    scrollable(
        container(content)
            .width(Fill)
            .padding(Padding::ZERO.right(12)),
    )
    .direction(scrollable::Direction::Vertical(scrollbar()))
    .width(Fill)
    .style(scroll_style)
}

pub(super) fn scroll_x<'a>(content: impl Into<Element<'a, Message>>) -> Scrollable<'a, Message> {
    scrollable(content)
        .direction(scrollable::Direction::Horizontal(scrollbar()))
        .width(Fill)
        .style(scroll_style)
}

/// Shows `actions` at the end of a row only while the pointer is over it. The
/// same actions stay available from the context menu.
pub(super) fn with_hover_actions<'a>(
    base: impl Into<Element<'a, Message>>,
    actions: Vec<Element<'a, Message>>,
    align_bottom: bool,
) -> Element<'a, Message> {
    if actions.is_empty() {
        return base.into();
    }
    let toolbar = container(row(actions).spacing(2).align_y(iced::Center))
        .padding(2)
        .style(|_| floating_toolbar_style());
    let overlay = container(toolbar)
        .width(Fill)
        .height(Fill)
        // On a card the toolbar sits lower, clear of the title.
        .padding(if align_bottom { [3, 4] } else { [6, 6] })
        .align_right(Fill)
        .style(|_| fill_style(hover_bg(), RADIUS_CONTROL));
    hover(
        base,
        if align_bottom {
            overlay.align_bottom(Fill)
        } else {
            overlay.center_y(Fill)
        },
    )
}

/// Task as a row: ring, title and one quiet line. Shared by the checklist,
/// Agenda and Calendar.
pub(super) struct TaskRow<'a> {
    pub tarea: &'a Tarea,
    pub completed: bool,
    /// The keyboard is on this task.
    pub highlighted: bool,
    pub motion: &'a Motion,
    pub on_toggle: Message,
    pub meta: Vec<Meta<'a>>,
    /// Button that is always visible at the end of the row.
    pub trailing: Option<Element<'a, Message>>,
    /// Buttons that only show while the pointer is over the row.
    pub actions: Vec<Element<'a, Message>>,
}

pub(super) fn task_row<'a>(task: TaskRow<'a>) -> Element<'a, Message> {
    let id = task.tarea.id();
    let mut details = column![linked_title(
        task.tarea.title(),
        task.completed,
        BODY,
        Message::OpenTaskDetail(id)
    )]
    .spacing(3)
    .width(Fill);
    if !task.meta.is_empty() {
        details = details.push(meta_line(task.meta));
    }
    let content = row![
        ring_toggle(
            task.motion.ring_fill(id, task.completed),
            task.tarea.subtask_progress(),
            task.on_toggle
        ),
        details,
    ]
    .push(task.trailing)
    .spacing(8)
    .align_y(iced::Center);

    let highlighted = task.highlighted;
    with_hover_actions(
        container(content)
            .width(Fill)
            .padding(6)
            .style(move |_| highlight_style(highlighted)),
        task.actions,
        false,
    )
}

/// Outline of the task the keyboard is on.
pub(super) fn highlight_style(highlighted: bool) -> container::Style {
    let color = if highlighted {
        accent_mark()
    } else {
        Color::TRANSPARENT
    };
    container::Style {
        border: border::rounded(RADIUS_CONTROL).color(color).width(1.5),
        ..container::Style::default()
    }
}

/// Opens the full editor of a task.
pub(super) fn edit_action<'a>(id: TareaId) -> Element<'a, Message> {
    icon_button("✎", muted(), Message::OpenTaskEditor(id)).into()
}

/// Friendly empty state built around an open ring.
pub(super) fn empty_state<'a>(
    title: impl Into<Cow<'a, str>>,
    hint: Option<&'a str>,
) -> Element<'a, Message> {
    let mut content = column![
        ring(0.0, None, 36.0),
        label(title, BODY, text_color()).center()
    ]
    .spacing(12)
    .align_x(iced::Center);
    if let Some(hint) = hint {
        content = content.push(caption(hint).center());
    }
    container(content)
        .width(Fill)
        .padding([48, 16])
        .center_x(Fill)
        .into()
}
