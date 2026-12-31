#[cfg(not(windows))]
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DueStatus {
    None,
    Overdue,
    Today,
    Upcoming,
}

pub fn is_valid_iso_date(value: &str) -> bool {
    parse_iso_date(value).is_some()
}

pub fn parse_iso_date(value: &str) -> Option<(i32, u32, u32)> {
    let bytes = value.as_bytes();
    if bytes.len() != 10 || bytes[4] != b'-' || bytes[7] != b'-' {
        return None;
    }

    let year: i32 = value[0..4].parse().ok()?;
    let month: u32 = value[5..7].parse().ok()?;
    let day: u32 = value[8..10].parse().ok()?;

    if !(1..=9999).contains(&year) || !(1..=12).contains(&month) {
        return None;
    }

    let max_day = days_in_month(year, month);
    if day < 1 || day > max_day {
        return None;
    }

    Some((year, month, day))
}

pub fn format_iso_date(year: i32, month: u32, day: u32) -> String {
    format!("{year:04}-{month:02}-{day:02}")
}

pub fn today_iso() -> String {
    local_now().0
}

/// Local date and minutes since midnight.
pub fn local_now() -> (String, u16) {
    let (date, minutes, _) = local_now_seconds();
    (date, minutes)
}

/// Local date, minutes since midnight and seconds, read in one step.
pub fn local_now_seconds() -> (String, u16, u8) {
    #[cfg(windows)]
    {
        #[repr(C)]
        struct LocalSystemTime {
            year: u16,
            month: u16,
            day_of_week: u16,
            day: u16,
            hour: u16,
            minute: u16,
            second: u16,
            milliseconds: u16,
        }

        #[link(name = "kernel32")]
        unsafe extern "system" {
            fn GetLocalTime(lp_system_time: *mut LocalSystemTime);
        }

        let mut now = LocalSystemTime {
            year: 0,
            month: 0,
            day_of_week: 0,
            day: 0,
            hour: 0,
            minute: 0,
            second: 0,
            milliseconds: 0,
        };
        unsafe { GetLocalTime(&mut now) };
        (
            format_iso_date(i32::from(now.year), u32::from(now.month), u32::from(now.day)),
            now.hour * 60 + now.minute,
            now.second.min(59) as u8,
        )
    }
    #[cfg(not(windows))]
    {
        let secs = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|duration| duration.as_secs() as i64)
            .unwrap_or(0);
        let days = secs.div_euclid(86_400);
        let (year, month, day) = civil_from_days(days);
        (
            format_iso_date(year, month, day),
            (secs.rem_euclid(86_400) / 60) as u16,
            secs.rem_euclid(60) as u8,
        )
    }
}

/// Minutes since 1970-01-01 00:00 for a local date and time, so two moments
/// can be compared across midnight.
pub fn minute_stamp(iso_date: &str, minutes: u16) -> Option<i64> {
    let (year, month, day) = parse_iso_date(iso_date)?;
    Some(days_from_civil(year, month, day) * 1440 + i64::from(minutes))
}

/// Local date of a `minute_stamp`.
pub fn date_of_stamp(stamp: i64) -> String {
    let (year, month, day) = civil_from_days(stamp.div_euclid(1440));
    format_iso_date(year, month, day)
}

/// Days from `from` to `to`; negative when `to` is earlier.
pub fn days_between(from: &str, to: &str) -> Option<i64> {
    let (from_year, from_month, from_day) = parse_iso_date(from)?;
    let (year, month, day) = parse_iso_date(to)?;
    Some(days_from_civil(year, month, day) - days_from_civil(from_year, from_month, from_day))
}

pub fn add_days(iso_date: &str, delta_days: i64) -> Option<String> {
    let (year, month, day) = parse_iso_date(iso_date)?;
    let shifted = days_from_civil(year, month, day) + delta_days;
    let (new_year, new_month, new_day) = civil_from_days(shifted);
    if !(1..=9999).contains(&new_year) {
        return None;
    }
    Some(format_iso_date(new_year, new_month, new_day))
}

/// Returns the ISO weekday for a civil date: 0 = Monday .. 6 = Sunday.
pub fn weekday_from_ymd(year: i32, month: u32, day: u32) -> u32 {
    // 1970-01-01 (days_from_civil == 0) was a Thursday (index 3 when Monday == 0).
    (days_from_civil(year, month, day) + 3).rem_euclid(7) as u32
}

/// Shifts an ISO date by `delta_months`, clamping the day to the target month's length
/// (e.g. 2026-01-31 + 1 month -> 2026-02-28, 2028-01-31 + 1 month -> 2028-02-29).
pub fn add_months_clamped(iso_date: &str, delta_months: i32) -> Option<String> {
    let (_, _, day) = parse_iso_date(iso_date)?;
    add_months_on_day(iso_date, delta_months, day)
}

/// Shifts an ISO date by `delta_months` and places the result on `day`,
/// clamping to the target month's length.
pub fn add_months_on_day(iso_date: &str, delta_months: i32, day: u32) -> Option<String> {
    let (year, month, _) = parse_iso_date(iso_date)?;
    let total_months = (year - 1) * 12 + (month as i32 - 1) + delta_months;
    if total_months < 0 {
        return None;
    }
    let new_year = total_months / 12 + 1;
    let new_month = (total_months % 12 + 1) as u32;
    if !(1..=9999).contains(&new_year) {
        return None;
    }
    let max_day = days_in_month(new_year, new_month);
    let new_day = day.clamp(1, max_day);
    Some(format_iso_date(new_year, new_month, new_day))
}

pub fn classify_due_date(due_date: Option<&str>, today: &str) -> DueStatus {
    let Some(due) = due_date else {
        return DueStatus::None;
    };
    if !is_valid_iso_date(due) || !is_valid_iso_date(today) {
        return DueStatus::None;
    }
    if due < today {
        DueStatus::Overdue
    } else if due == today {
        DueStatus::Today
    } else {
        DueStatus::Upcoming
    }
}

fn is_leap_year(year: i32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}

fn days_in_month(year: i32, month: u32) -> u32 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if is_leap_year(year) => 29,
        2 => 28,
        _ => 0,
    }
}

pub fn month_length(year: i32, month: u32) -> u32 {
    days_in_month(year, month)
}

pub(crate) fn days_since_epoch(year: i32, month: u32, day: u32) -> i64 {
    days_from_civil(year, month, day)
}

pub(crate) fn date_from_epoch(days: i64) -> (i32, u32, u32) {
    civil_from_days(days)
}

// Howard Hinnant's civil calendar algorithms (exact proleptic Gregorian calendar).
fn days_from_civil(year: i32, month: u32, day: u32) -> i64 {
    let y = i64::from(year) - if month <= 2 { 1 } else { 0 };
    let era = y.div_euclid(400);
    let yoe = (y - era * 400) as u64;
    let m = u64::from(month);
    let d = u64::from(day);
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe as i64 - 719_468
}

fn civil_from_days(days: i64) -> (i32, u32, u32) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = (y + if m <= 2 { 1 } else { 0 }) as i32;
    (year, m as u32, d as u32)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_iso_dates_including_leap_years() {
        assert!(is_valid_iso_date("2026-12-27"));
        assert!(is_valid_iso_date("2024-02-29"));
        assert!(is_valid_iso_date("2000-02-29"));
        assert!(!is_valid_iso_date("2025-02-29"));
        assert!(!is_valid_iso_date("1900-02-29"));
        assert!(!is_valid_iso_date("2026-13-01"));
        assert!(!is_valid_iso_date("2026-04-31"));
        assert!(!is_valid_iso_date("2026-4-01"));
        assert!(!is_valid_iso_date("not-a-date"));
    }

    #[test]
    fn adds_days_across_month_and_year_boundaries() {
        assert_eq!(add_days("2026-12-31", 1).as_deref(), Some("2027-01-01"));
        assert_eq!(add_days("2024-02-28", 1).as_deref(), Some("2024-02-29"));
        assert_eq!(add_days("2025-02-28", 1).as_deref(), Some("2025-03-01"));
        assert_eq!(add_days("2026-01-01", -1).as_deref(), Some("2025-12-31"));
    }

    #[cfg(windows)]
    #[test]
    fn today_iso_uses_the_local_calendar_date() {
        #[repr(C)]
        struct SystemTime {
            year: u16,
            month: u16,
            day_of_week: u16,
            day: u16,
            hour: u16,
            minute: u16,
            second: u16,
            milliseconds: u16,
        }

        #[link(name = "kernel32")]
        unsafe extern "system" {
            fn GetLocalTime(lp_system_time: *mut SystemTime);
        }

        let mut now = SystemTime {
            year: 0,
            month: 0,
            day_of_week: 0,
            day: 0,
            hour: 0,
            minute: 0,
            second: 0,
            milliseconds: 0,
        };
        unsafe { GetLocalTime(&mut now) };
        let local = format_iso_date(i32::from(now.year), u32::from(now.month), u32::from(now.day));
        assert_eq!(today_iso(), local);
    }

    #[test]
    fn classifies_due_dates_relative_to_today() {
        let today = "2026-12-27";
        assert_eq!(classify_due_date(None, today), DueStatus::None);
        assert_eq!(
            classify_due_date(Some("2026-12-26"), today),
            DueStatus::Overdue
        );
        assert_eq!(
            classify_due_date(Some("2026-12-27"), today),
            DueStatus::Today
        );
        assert_eq!(
            classify_due_date(Some("2026-12-28"), today),
            DueStatus::Upcoming
        );
    }
}
