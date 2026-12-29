//! Controls that replace typing: a month under a date field, a clock under a
//! time field, and the recurrence of a task or an appointment.

use iced::widget::{Row, button, column, container, row};
use iced::{Color, Element, Fill, Length};
use taskflow_core::{CalendarCell, Recurrence, RecurrenceUnit, TimeOfDay};
use taskflow_ui::picker::{DateField, MINUTES, Picker, TimeField};

use super::components::{Choice, caption, icon_button, label, pick, segmented, strong};
use crate::message::Message;
use crate::theme::*;

/// Side of a day, an hour or a group of minutes.
const CELL: f32 = 30.0;
const CELL_GAP: f32 = 2.0;
const DAYS_PER_WEEK: usize = 7;
const HOURS_PER_ROW: usize = 8;

/// Button beside a field that shows or hides its picker.
fn picker_button<'a>(glyph: &'static str, open: bool, message: Message) -> Element<'a, Message> {
    let glyph = label(glyph, BODY, text_color())
        .font(font_symbols())
        .line_height(1.0);
    button(container(glyph).center(scaled(20.0)))
        .padding(6)
        .on_press(message)
        .style(move |_, status| option_button(open, status))
        .into()
}

pub(super) fn date_button<'a>(field: DateField, picker: Option<Picker>) -> Element<'a, Message> {
    let open = picker.is_some_and(|picker| picker.month_of(field).is_some());
    picker_button("▦", open, Message::ToggleDatePicker(field))
}

pub(super) fn time_button<'a>(field: TimeField, picker: Option<Picker>) -> Element<'a, Message> {
    let open = picker.is_some_and(|picker| picker.is_time(field));
    picker_button("▾", open, Message::ToggleTimePicker(field))
}

fn cell<'a>(
    name: String,
    ink: Color,
    bold: bool,
    selected: bool,
    message: Message,
) -> Element<'a, Message> {
    let name = if bold {
        strong(name, META, ink)
    } else {
        label(name, META, ink)
    };
    button(container(name.line_height(1.0)).center(scaled(CELL)))
        .padding(0)
        .on_press(message)
        .style(move |_, status| {
            if selected {
                option_button(true, status)
            } else {
                ghost_button(Color::TRANSPARENT, RADIUS_CONTROL, status)
            }
        })
        .into()
}

fn cells<'a>(items: impl IntoIterator<Item = Element<'a, Message>>) -> Row<'a, Message> {
    row(items).spacing(CELL_GAP)
}

fn panel<'a>(content: impl Into<Element<'a, Message>>) -> Element<'a, Message> {
    container(content)
        .padding(10)
        .style(|_| well_style(RADIUS_MENU))
        .into()
}

fn day<'a>(day: CalendarCell, selected: &str, today: &str) -> Element<'a, Message> {
    let is_today = day.date == today;
    let is_selected = day.date == selected;
    let ink = if is_today {
        accent_ink()
    } else if day.in_month {
        text_color()
    } else {
        subtle()
    };
    cell(
        day.day.to_string(),
        ink,
        is_today,
        is_selected,
        Message::PickDate(day.date),
    )
}

/// Month of `field`, when its picker is the open one.
pub(super) fn date_panel<'a>(
    field: DateField,
    value: &str,
    picker: Option<Picker>,
    today: &str,
) -> Option<Element<'a, Message>> {
    let month = picker?.month_of(field)?;
    let s = strings();
    let selected = value.trim();

    let header = row![
        icon_button("‹", text_color(), Message::TurnPickerMonth(false)),
        container(strong(
            s.calendar_month_title(month.year, month.month),
            CONTROL,
            text_color()
        ))
        .center_x(Fill),
        icon_button("›", text_color(), Message::TurnPickerMonth(true)),
    ]
    .align_y(iced::Center);
    let weekdays = s.calendar_weekdays().into_iter().map(|name| {
        container(label(name, MICRO, muted()))
            .center_x(Length::Fixed(scaled(CELL)))
            .into()
    });
    let mut grid = column![header, cells(weekdays)].spacing(CELL_GAP);
    let mut days = month.grid_cells().into_iter();
    loop {
        let week: Vec<_> = days
            .by_ref()
            .take(DAYS_PER_WEEK)
            .map(|cell| day(cell, selected, today))
            .collect();
        if week.is_empty() {
            break;
        }
        grid = grid.push(cells(week));
    }

    let week = DAYS_PER_WEEK as f32;
    let width = scaled(CELL) * week + CELL_GAP * (week - 1.0);
    Some(panel(grid.width(Length::Fixed(width))))
}

/// Hours and minutes for the text of a time field.
pub(super) fn time_panel<'a>(value: &str) -> Element<'a, Message> {
    let current = TimeOfDay::parse(value.trim());
    let hours: Vec<u8> = (0..24).collect();
    let hours = hours.chunks(HOURS_PER_ROW).map(|chunk| {
        cells(chunk.iter().map(|&hour| {
            let selected = current.is_some_and(|time| time.hour() == hour);
            let name = format!("{hour:02}");
            cell(name, text_color(), false, selected, Message::PickHour(hour))
        }))
        .into()
    });
    let minutes = cells(MINUTES.into_iter().map(|minute| {
        let selected = current.is_some_and(|time| time.minute() == minute);
        let name = format!(":{minute:02}");
        let message = Message::PickMinute(minute);
        cell(name, text_color(), false, selected, message)
    }));
    panel(column![column(hours).spacing(CELL_GAP), minutes].spacing(8))
}

/// The usual recurrences in a list, and "every N days, weeks or months".
pub(super) fn recurrence_control<'a>(
    current: Recurrence,
    on_change: fn(Recurrence) -> Message,
) -> Element<'a, Message> {
    let s = strings();
    let custom = match current {
        Recurrence::Every { .. } => current,
        _ => Recurrence::every(2, RecurrenceUnit::Weeks),
    };
    let options = Recurrence::ALL
        .into_iter()
        .map(|recurrence| Choice::new(recurrence, s.recurrence(recurrence)))
        .chain([Choice::new(custom, s.recurrence_custom())])
        .collect();
    let list = pick(options, Some(current), "", false, on_change);
    let Recurrence::Every { count, unit } = current else {
        return list;
    };

    // "Every 1" is one of the usual ones.
    let fewer = (count > 2).then(|| count - 1);
    let more = (count < Recurrence::MAX_COUNT).then(|| count + 1);
    let step = |glyph: &'static str, count: Option<u8>| {
        stepper(
            glyph,
            count.map(|count| on_change(Recurrence::every(count, unit))),
        )
    };
    let units = segmented(RecurrenceUnit::ALL.into_iter().map(|option| {
        (
            s.recurrence_unit(option),
            option == unit,
            on_change(Recurrence::every(count, option)),
        )
    }));
    let every = row![
        caption(s.recurrence_every()),
        step("−", fewer),
        strong(count.to_string(), CONTROL, text_color()),
        step("+", more),
        units,
    ]
    .spacing(6)
    .align_y(iced::Center);
    column![list, every].spacing(8).into()
}

/// One end of a "− 3 +" control. `None` disables it.
pub(super) fn stepper<'a>(glyph: &'static str, message: Option<Message>) -> Element<'a, Message> {
    let ink = if message.is_some() {
        text_color()
    } else {
        subtle()
    };
    // The message given first is replaced right away.
    icon_button(glyph, ink, Message::CloseOverlays)
        .on_press_maybe(message)
        .into()
}
