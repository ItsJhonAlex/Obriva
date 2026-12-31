use std::fmt;

use crate::date::{add_days, is_valid_iso_date};
use crate::entorno::EntornoId;
use crate::proyecto::ProyectoId;
use crate::reminder::MAX_REMINDER_MINUTES;
use crate::style::AccentColor;
use crate::tarea::Recurrence;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct CitaId(u64);

impl CitaId {
    pub const fn new(value: u64) -> Self {
        Self(value)
    }

    pub const fn get(self) -> u64 {
        self.0
    }
}

impl fmt::Display for CitaId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// Validated 24-hour clock time (`00:00`–`23:59`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct TimeOfDay {
    hour: u8,
    minute: u8,
}

impl TimeOfDay {
    pub const fn new(hour: u8, minute: u8) -> Option<Self> {
        if hour < 24 && minute < 60 {
            Some(Self { hour, minute })
        } else {
            None
        }
    }

    /// Parses a strict `HH:MM` string (24-hour clock, `00:00`–`23:59`).
    pub fn parse(value: &str) -> Option<Self> {
        let trimmed = value.trim();
        let bytes = trimmed.as_bytes();
        if bytes.len() != 5 || bytes[2] != b':' {
            return None;
        }
        if !bytes[0].is_ascii_digit()
            || !bytes[1].is_ascii_digit()
            || !bytes[3].is_ascii_digit()
            || !bytes[4].is_ascii_digit()
        {
            return None;
        }
        let hour: u8 = trimmed[0..2].parse().ok()?;
        let minute: u8 = trimmed[3..5].parse().ok()?;
        Self::new(hour, minute)
    }

    pub const fn hour(self) -> u8 {
        self.hour
    }

    pub const fn minute(self) -> u8 {
        self.minute
    }

    pub fn format(self) -> String {
        format!("{:02}:{:02}", self.hour, self.minute)
    }

    pub const fn minutes_since_midnight(self) -> u16 {
        (self.hour as u16) * 60 + (self.minute as u16)
    }
}

impl fmt::Display for TimeOfDay {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:02}:{:02}", self.hour, self.minute)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CitaError {
    EmptyTitle,
    InvalidDate,
    InvalidStartTime,
    InvalidEndTime,
    EndBeforeOrEqualStart,
    EntornoNotFound,
    ProyectoNotFound,
    ProyectoEntornoMismatch,
    InvalidUntil,
    NotFound,
}

impl CitaError {
    pub fn message(self) -> &'static str {
        match self {
            Self::EmptyTitle => "El título de la cita no puede estar vacío.",
            Self::InvalidDate => "La fecha debe tener formato AAAA-MM-DD y ser válida.",
            Self::InvalidStartTime => "La hora de inicio debe tener formato HH:MM (00:00–23:59).",
            Self::InvalidEndTime => "La hora de fin debe tener formato HH:MM (00:00–23:59).",
            Self::EndBeforeOrEqualStart => {
                "La hora de fin debe ser posterior a la hora de inicio."
            }
            Self::EntornoNotFound => "Ese entorno ya no existe.",
            Self::ProyectoNotFound => "Ese proyecto ya no existe.",
            Self::ProyectoEntornoMismatch => {
                "El proyecto seleccionado no pertenece a este entorno."
            }
            Self::InvalidUntil => {
                "La repetición debe terminar en una fecha AAAA-MM-DD igual o posterior a la cita."
            }
            Self::NotFound => "Esa cita ya no existe.",
        }
    }
}

/// Input payload used to create or update a timed appointment.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CitaDetails {
    pub entorno_id: EntornoId,
    pub proyecto_id: Option<ProyectoId>,
    pub title: String,
    pub date: String,
    pub start_time: String,
    pub end_time: String,
    pub location: String,
    pub notes: String,
    pub color: AccentColor,
    pub schedule: CitaSchedule,
}

/// How an appointment repeats and when to remind about it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CitaSchedule {
    pub recurrence: Recurrence,
    /// Last date the series can reach. Only used when it repeats.
    pub until: Option<String>,
    /// Minutes of notice before the start. `Some(0)` reminds at the start.
    pub reminder: Option<u16>,
}

impl CitaSchedule {
    fn normalized(self) -> Self {
        Self {
            until: self.until.filter(|_| self.recurrence.is_recurring()),
            recurrence: self.recurrence,
            reminder: self
                .reminder
                .map(|minutes| minutes.min(MAX_REMINDER_MINUTES)),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cita {
    id: CitaId,
    entorno_id: EntornoId,
    proyecto_id: Option<ProyectoId>,
    title: String,
    date: String,
    start_time: TimeOfDay,
    end_time: TimeOfDay,
    location: String,
    notes: String,
    color: AccentColor,
    schedule: CitaSchedule,
    /// Dates of the series that were deleted or edited on their own.
    excluded: Vec<String>,
}

impl Cita {
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn new(
        id: CitaId,
        entorno_id: EntornoId,
        proyecto_id: Option<ProyectoId>,
        title: String,
        date: String,
        start_time: TimeOfDay,
        end_time: TimeOfDay,
        location: String,
        notes: String,
        color: AccentColor,
    ) -> Self {
        Self {
            id,
            entorno_id,
            proyecto_id,
            title,
            date,
            start_time,
            end_time,
            location,
            notes,
            color,
            schedule: CitaSchedule::default(),
            excluded: Vec::new(),
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn restore(
        id: CitaId,
        entorno_id: EntornoId,
        proyecto_id: Option<ProyectoId>,
        title: String,
        date: String,
        start_time: TimeOfDay,
        end_time: TimeOfDay,
        location: String,
        notes: String,
        color: AccentColor,
    ) -> Self {
        Self {
            id,
            entorno_id,
            proyecto_id,
            title: title.trim().to_owned(),
            date: date.trim().to_owned(),
            start_time,
            end_time,
            location: location.trim().to_owned(),
            notes: notes.trim().to_owned(),
            color,
            schedule: CitaSchedule::default(),
            excluded: Vec::new(),
        }
    }

    /// Adds the stored repetition and reminder to a restored appointment.
    /// Dates that are not valid are dropped.
    pub fn with_schedule(mut self, mut schedule: CitaSchedule, excluded: Vec<String>) -> Self {
        schedule.until = schedule.until.filter(|date| is_valid_iso_date(date));
        self.schedule = schedule.normalized();
        self.excluded = excluded
            .into_iter()
            .filter(|date| is_valid_iso_date(date))
            .collect();
        self.excluded.sort();
        self.excluded.dedup();
        self
    }

    pub fn schedule(&self) -> &CitaSchedule {
        &self.schedule
    }

    pub fn recurrence(&self) -> Recurrence {
        self.schedule.recurrence
    }

    pub fn is_recurring(&self) -> bool {
        self.schedule.recurrence.is_recurring()
    }

    /// Last date of the series, when it has one.
    pub fn until(&self) -> Option<&str> {
        self.schedule.until.as_deref()
    }

    /// Minutes of notice before the start.
    pub fn reminder(&self) -> Option<u16> {
        self.schedule.reminder
    }

    pub fn excluded(&self) -> &[String] {
        &self.excluded
    }

    /// Dates in `from..=to` on which the appointment takes place.
    pub fn occurrences_between(&self, from: &str, to: &str) -> Vec<String> {
        let to = self.until().map_or(to, |until| to.min(until));
        let mut dates = self.schedule.recurrence.occurrences(&self.date, from, to);
        dates.retain(|date| self.excluded.binary_search(date).is_err());
        dates
    }

    pub fn occurs_on(&self, date: &str) -> bool {
        !self.occurrences_between(date, date).is_empty()
    }

    /// First date on or after `from` on which the appointment takes place.
    pub fn next_occurrence(&self, from: &str) -> Option<String> {
        if !self.is_recurring() {
            let skipped = self.excluded.binary_search(&self.date).is_ok();
            return (self.date.as_str() >= from && !skipped).then(|| self.date.clone());
        }
        // The longest gap is 99 months. Look a month ahead first, since almost
        // every series repeats sooner than that.
        let mut start = from.max(self.date.as_str()).to_owned();
        for span in [31, 366, 3660, 36_600] {
            if self.until().is_some_and(|until| start.as_str() > until) {
                return None;
            }
            let end = add_days(&start, span)?;
            if let Some(date) = self.occurrences_between(&start, &end).into_iter().next() {
                return Some(date);
            }
            start = end;
        }
        None
    }

    pub(crate) fn exclude(&mut self, date: &str) {
        if let Err(index) = self
            .excluded
            .binary_search_by(|excluded| excluded.as_str().cmp(date))
        {
            self.excluded.insert(index, date.to_owned());
        }
    }

    /// Moves the last date of the series along with it.
    pub(crate) fn shift_until(&mut self, days: i64) {
        if let Some(until) = &self.schedule.until {
            self.schedule.until = add_days(until, days);
        }
    }

    /// Moves the skipped dates along with the series.
    pub(crate) fn shift_excluded(&mut self, days: i64) {
        self.excluded = self
            .excluded
            .iter()
            .filter_map(|date| add_days(date, days))
            .collect();
    }

    pub(crate) fn set_schedule(&mut self, schedule: CitaSchedule) {
        self.schedule = schedule.normalized();
        if !self.is_recurring() {
            self.excluded.clear();
        }
    }

    pub fn id(&self) -> CitaId {
        self.id
    }

    pub fn entorno_id(&self) -> EntornoId {
        self.entorno_id
    }

    pub fn proyecto_id(&self) -> Option<ProyectoId> {
        self.proyecto_id
    }

    pub fn title(&self) -> &str {
        &self.title
    }

    pub fn date(&self) -> &str {
        &self.date
    }

    pub fn start_time(&self) -> TimeOfDay {
        self.start_time
    }

    pub fn end_time(&self) -> TimeOfDay {
        self.end_time
    }

    pub fn time_range(&self) -> String {
        format!("{}–{}", self.start_time, self.end_time)
    }

    pub fn location(&self) -> &str {
        &self.location
    }

    pub fn notes(&self) -> &str {
        &self.notes
    }

    pub fn color(&self) -> AccentColor {
        self.color
    }

    /// True when both appointments fall on the same date and their half-open
    /// time intervals `[start, end)` intersect.
    pub fn overlaps(&self, other: &Cita) -> bool {
        self.date == other.date && self.overlaps_in_time(other)
    }

    /// Same check for two appointments already known to share the day.
    pub fn overlaps_in_time(&self, other: &Cita) -> bool {
        self.start_time < other.end_time && other.start_time < self.end_time
    }

    /// Case-insensitive substring match against title, location, and notes.
    pub fn matches_query(&self, query: &str) -> bool {
        let needle = query.trim().to_lowercase();
        if needle.is_empty() {
            return true;
        }
        self.title.to_lowercase().contains(&needle)
            || self.location.to_lowercase().contains(&needle)
            || self.notes.to_lowercase().contains(&needle)
    }

    pub(crate) fn clear_proyecto(&mut self) {
        self.proyecto_id = None;
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn update(
        &mut self,
        entorno_id: EntornoId,
        proyecto_id: Option<ProyectoId>,
        title: String,
        date: String,
        start_time: TimeOfDay,
        end_time: TimeOfDay,
        location: String,
        notes: String,
        color: AccentColor,
    ) {
        self.entorno_id = entorno_id;
        self.proyecto_id = proyecto_id;
        self.title = title;
        self.date = date;
        self.start_time = start_time;
        self.end_time = end_time;
        self.location = location;
        self.notes = notes;
        self.color = color;
    }
}

pub(crate) fn validate_cita_fields(
    details: &CitaDetails,
) -> Result<(String, String, TimeOfDay, TimeOfDay, String, String), CitaError> {
    let title = details.title.trim();
    if title.is_empty() {
        return Err(CitaError::EmptyTitle);
    }

    let date = details.date.trim();
    if !is_valid_iso_date(date) {
        return Err(CitaError::InvalidDate);
    }

    let start = TimeOfDay::parse(&details.start_time).ok_or(CitaError::InvalidStartTime)?;
    let end = TimeOfDay::parse(&details.end_time).ok_or(CitaError::InvalidEndTime)?;
    if end <= start {
        return Err(CitaError::EndBeforeOrEqualStart);
    }

    if details.schedule.recurrence.is_recurring()
        && let Some(until) = details.schedule.until.as_deref()
        && (!is_valid_iso_date(until) || until < date)
    {
        return Err(CitaError::InvalidUntil);
    }

    Ok((
        title.to_owned(),
        date.to_owned(),
        start,
        end,
        details.location.trim().to_owned(),
        details.notes.trim().to_owned(),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_valid_times_and_rejects_invalid_ones() {
        assert_eq!(TimeOfDay::parse("00:00"), TimeOfDay::new(0, 0));
        assert_eq!(TimeOfDay::parse("09:30"), TimeOfDay::new(9, 30));
        assert_eq!(TimeOfDay::parse(" 23:59 "), TimeOfDay::new(23, 59));
        assert_eq!(TimeOfDay::parse("09:30").unwrap().format(), "09:30");
        assert_eq!(TimeOfDay::parse("09:30").unwrap().minutes_since_midnight(), 570);

        for bad in ["", "9:30", "24:00", "12:60", "12:5", "ab:cd", "12-30", "12:30:00"] {
            assert!(TimeOfDay::parse(bad).is_none(), "should reject {bad:?}");
        }
    }

    #[test]
    fn time_of_day_orders_chronologically() {
        let a = TimeOfDay::new(8, 45).unwrap();
        let b = TimeOfDay::new(9, 0).unwrap();
        let c = TimeOfDay::new(9, 15).unwrap();
        assert!(a < b);
        assert!(b < c);
    }

    #[test]
    fn overlap_detection_handles_adjacent_and_intersecting_intervals() {
        let e = EntornoId::new(1);
        let mk = |id, date: &str, s, e_t| {
            Cita::restore(
                CitaId::new(id),
                e,
                None,
                "Event".to_owned(),
                date.to_owned(),
                TimeOfDay::parse(s).unwrap(),
                TimeOfDay::parse(e_t).unwrap(),
                String::new(),
                String::new(),
                AccentColor::Default,
            )
        };
        let a = mk(1, "2026-12-27", "09:00", "10:00");
        let b = mk(2, "2026-12-27", "09:30", "10:30");
        let adjacent = mk(3, "2026-12-27", "10:00", "11:00");
        let other_day = mk(4, "2026-12-28", "09:30", "10:30");

        assert!(a.overlaps(&b));
        assert!(b.overlaps(&a));
        assert!(!a.overlaps(&adjacent));
        assert!(!adjacent.overlaps(&a));
        assert!(!a.overlaps(&other_day));
    }

    #[test]
    fn a_series_honors_its_end_and_its_skipped_dates() {
        let cita = Cita::restore(
            CitaId::new(1),
            EntornoId::new(1),
            None,
            "Standup".to_owned(),
            "2026-12-07".to_owned(),
            TimeOfDay::parse("09:00").unwrap(),
            TimeOfDay::parse("09:30").unwrap(),
            String::new(),
            String::new(),
            AccentColor::Default,
        )
        .with_schedule(
            CitaSchedule {
                recurrence: Recurrence::every(2, crate::tarea::RecurrenceUnit::Weeks),
                until: Some("2027-01-18".to_owned()),
                reminder: None,
            },
            vec!["2026-12-21".to_owned(), "nope".to_owned()],
        );

        assert_eq!(
            cita.occurrences_between("2026-12-01", "2027-03-01"),
            ["2026-12-07", "2027-01-04", "2027-01-18"]
        );
        assert!(!cita.occurs_on("2026-12-21"));
        assert_eq!(
            cita.next_occurrence("2026-12-08").as_deref(),
            Some("2027-01-04")
        );
        assert_eq!(cita.next_occurrence("2027-01-19"), None);
    }

    #[test]
    fn a_one_time_appointment_honors_a_skipped_date() {
        let mut cita = Cita::restore(
            CitaId::new(1),
            EntornoId::new(1),
            None,
            "Dentist".to_owned(),
            "2026-12-07".to_owned(),
            TimeOfDay::parse("09:00").unwrap(),
            TimeOfDay::parse("09:30").unwrap(),
            String::new(),
            String::new(),
            AccentColor::Default,
        );
        assert_eq!(
            cita.next_occurrence("2026-12-07").as_deref(),
            Some("2026-12-07")
        );
        cita.exclude("2026-12-07");
        assert_eq!(cita.next_occurrence("2026-12-07"), None);
        assert!(!cita.occurs_on("2026-12-07"));
    }
}
