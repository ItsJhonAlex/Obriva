use std::fmt;

use crate::date::is_valid_iso_date;
use crate::entorno::EntornoId;
use crate::proyecto::ProyectoId;
use crate::style::AccentColor;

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
        self.date == other.date
            && self.start_time < other.end_time
            && other.start_time < self.end_time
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
}
