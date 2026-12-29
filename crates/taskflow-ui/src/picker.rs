//! State of the date and time pickers shown under a field. The text of the
//! field stays the source of truth, so it can always be typed by hand.

use taskflow_core::{CalendarMonth, TimeOfDay};

/// Minutes offered by the time picker.
pub const MINUTES: [u8; 4] = [0, 15, 30, 45];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DateField {
    TaskDue,
    Capture,
    CitaDate,
    CitaUntil,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimeField {
    CitaStart,
    CitaEnd,
}

/// The open picker. Only one can be open at a time.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Picker {
    Date {
        field: DateField,
        month: CalendarMonth,
    },
    Time(TimeField),
}

impl Picker {
    /// Opens on the month of `current`, or of `today` when it is not a date.
    pub fn date(field: DateField, current: &str, today: &str) -> Self {
        let month = CalendarMonth::from_iso_date(current.trim())
            .or_else(|| CalendarMonth::from_iso_date(today))
            .unwrap_or_else(CalendarMonth::current);
        Self::Date { field, month }
    }

    /// Month shown for `field`, when its picker is the open one.
    pub fn month_of(self, field: DateField) -> Option<CalendarMonth> {
        match self {
            Self::Date { field: open, month } if open == field => Some(month),
            _ => None,
        }
    }

    pub fn is_time(self, field: TimeField) -> bool {
        self == Self::Time(field)
    }

    pub fn turn_month(&mut self, forward: bool) {
        if let Self::Date { month, .. } = self {
            *month = if forward { month.next() } else { month.prev() };
        }
    }
}

/// `value` with another hour. The minutes stay, or start at zero.
pub fn with_hour(value: &str, hour: u8) -> String {
    let minute = TimeOfDay::parse(value.trim()).map_or(0, TimeOfDay::minute);
    format!("{hour:02}:{minute:02}")
}

/// `value` with other minutes. The hour stays, or is nine in the morning.
pub fn with_minute(value: &str, minute: u8) -> String {
    let hour = TimeOfDay::parse(value.trim()).map_or(9, TimeOfDay::hour);
    format!("{hour:02}:{minute:02}")
}

/// End time that keeps the duration after the start moves. `None` when any of
/// the three is not a time yet or the duration no longer fits in the day.
pub fn shifted_end(old_start: &str, new_start: &str, end: &str) -> Option<String> {
    let minutes = |value: &str| TimeOfDay::parse(value.trim()).map(|t| t.minutes_since_midnight());
    let duration = minutes(end)?.checked_sub(minutes(old_start)?)?;
    let end = minutes(new_start)?.checked_add(duration)?;
    TimeOfDay::new(u8::try_from(end / 60).ok()?, (end % 60) as u8).map(TimeOfDay::format)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opens_on_the_month_of_the_field_and_turns_pages() {
        let mut picker = Picker::date(DateField::TaskDue, " 2026-12-31 ", "2026-06-01");
        assert_eq!(
            picker.month_of(DateField::TaskDue),
            CalendarMonth::new(2026, 12)
        );
        assert_eq!(picker.month_of(DateField::CitaDate), None);
        picker.turn_month(true);
        assert_eq!(
            picker.month_of(DateField::TaskDue),
            CalendarMonth::new(2027, 1)
        );

        let typed = Picker::date(DateField::CitaUntil, "2026-1", "2026-06-01");
        assert_eq!(
            typed.month_of(DateField::CitaUntil),
            CalendarMonth::new(2026, 6)
        );
        assert!(Picker::Time(TimeField::CitaEnd).is_time(TimeField::CitaEnd));
        assert!(!typed.is_time(TimeField::CitaEnd));
    }

    #[test]
    fn hour_and_minutes_change_separately() {
        assert_eq!(with_hour("09:45", 14), "14:45");
        assert_eq!(with_hour("", 7), "07:00");
        assert_eq!(with_minute("14:00", 30), "14:30");
        assert_eq!(with_minute("later", 15), "09:15");
    }

    #[test]
    fn moving_the_start_keeps_the_duration() {
        assert_eq!(
            shifted_end("09:00", "11:15", "10:30").as_deref(),
            Some("12:45")
        );
        assert_eq!(shifted_end("09:00", "23:30", "10:00"), None);
        assert_eq!(shifted_end("09:00", "10:00", "08:00"), None);
        assert_eq!(shifted_end("09:00", "1", "10:00"), None);
    }
}
