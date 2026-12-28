//! Pure Gregorian calendar date utilities for ISO-8601 storage and US display formatting.

use std::time::{SystemTime, UNIX_EPOCH};

/// A validated Gregorian calendar date with a 4-digit year (`1000..=9999`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CalendarDate {
    pub year: i32,
    pub month: u8,
    pub day: u8,
}

/// Returns `true` if `year` is a Gregorian leap year.
pub const fn is_leap_year(year: i32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || (year % 400 == 0)
}

/// Returns the number of days in the given Gregorian `month` (`1..=12`) of `year`.
pub const fn days_in_month(year: i32, month: u8) -> u8 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if is_leap_year(year) => 29,
        2 => 28,
        _ => 0,
    }
}

/// Returns the English name for a 1-based month (`1..=12`).
pub const fn month_name(month: u8) -> &'static str {
    match month {
        1 => "January",
        2 => "February",
        3 => "March",
        4 => "April",
        5 => "May",
        6 => "June",
        7 => "July",
        8 => "August",
        9 => "September",
        10 => "October",
        11 => "November",
        12 => "December",
        _ => "",
    }
}

/// Returns the day of the week (`0` = Sunday .. `6` = Saturday) for a valid Gregorian date.
///
/// Uses Tomohiko Sakamoto's algorithm.
pub const fn weekday_sunday_zero(year: i32, month: u8, day: u8) -> u8 {
    const OFFSETS: [i32; 12] = [0, 3, 2, 5, 0, 3, 5, 1, 4, 6, 2, 4];
    let y = if month < 3 { year - 1 } else { year };
    let offset = OFFSETS[(month - 1) as usize];
    ((y + y / 4 - y / 100 + y / 400 + offset + day as i32).rem_euclid(7)) as u8
}

/// Returns the previous `(year, month)`, clamped to `(1000, 1)`.
pub const fn prev_month(year: i32, month: u8) -> (i32, u8) {
    if month <= 1 {
        if year <= 1000 {
            (1000, 1)
        } else {
            (year - 1, 12)
        }
    } else {
        (year, month - 1)
    }
}

/// Returns the next `(year, month)`, clamped to `(9999, 12)`.
pub const fn next_month(year: i32, month: u8) -> (i32, u8) {
    if month >= 12 {
        if year >= 9999 {
            (9999, 12)
        } else {
            (year + 1, 1)
        }
    } else {
        (year, month + 1)
    }
}

/// Converts days since Unix epoch (`1970-01-01`) to a Gregorian date using
/// Howard Hinnant's `civil_from_days` algorithm.
fn civil_from_days(days: i64) -> Option<CalendarDate> {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = if m <= 2 { y + 1 } else { y };
    let year_i32 = i32::try_from(year).ok()?;
    let month_u8 = u8::try_from(m).ok()?;
    let day_u8 = u8::try_from(d).ok()?;
    CalendarDate::new(year_i32, month_u8, day_u8)
}

/// Returns the current UTC calendar date, falling back to `2026-01-01` if the clock precedes epoch.
pub fn today_utc() -> CalendarDate {
    let fallback = CalendarDate {
        year: 2026,
        month: 1,
        day: 1,
    };
    let Ok(duration) = SystemTime::now().duration_since(UNIX_EPOCH) else {
        return fallback;
    };
    let days = (duration.as_secs() / 86_400) as i64;
    civil_from_days(days).unwrap_or(fallback)
}

impl CalendarDate {
    /// Constructs a validated `CalendarDate` with `year` in `1000..=9999`.
    pub const fn new(year: i32, month: u8, day: u8) -> Option<Self> {
        if year < 1000 || year > 9999 {
            return None;
        }
        if month < 1 || month > 12 {
            return None;
        }
        let max_day = days_in_month(year, month);
        if day < 1 || day > max_day {
            return None;
        }
        Some(Self { year, month, day })
    }

    /// Parses an exact ISO-8601 `YYYY-MM-DD` date after trimming whitespace.
    pub fn parse_iso(raw: &str) -> Option<Self> {
        let trimmed = raw.trim();
        let bytes = trimmed.as_bytes();
        if bytes.len() != 10 || bytes[4] != b'-' || bytes[7] != b'-' {
            return None;
        }
        if !bytes[0..4].iter().all(u8::is_ascii_digit)
            || !bytes[5..7].iter().all(u8::is_ascii_digit)
            || !bytes[8..10].iter().all(u8::is_ascii_digit)
        {
            return None;
        }
        let year: i32 = trimmed[0..4].parse().ok()?;
        let month: u8 = trimmed[5..7].parse().ok()?;
        let day: u8 = trimmed[8..10].parse().ok()?;
        Self::new(year, month, day)
    }

    /// Formats the date as canonical ISO-8601 `YYYY-MM-DD`.
    pub fn format_iso(self) -> String {
        format!("{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }

    /// Parses a US date (`M/D/YYYY`, `MM/D/YYYY`, `M/DD/YYYY`, or `MM/DD/YYYY`) after trimming.
    pub fn parse_us(raw: &str) -> Option<Self> {
        let trimmed = raw.trim();
        let mut parts = trimmed.split('/');
        let month_str = parts.next()?;
        let day_str = parts.next()?;
        let year_str = parts.next()?;
        if parts.next().is_some() {
            return None;
        }
        if !(1..=2).contains(&month_str.len())
            || !(1..=2).contains(&day_str.len())
            || year_str.len() != 4
        {
            return None;
        }
        if !month_str.bytes().all(|b| b.is_ascii_digit())
            || !day_str.bytes().all(|b| b.is_ascii_digit())
            || !year_str.bytes().all(|b| b.is_ascii_digit())
        {
            return None;
        }
        let month: u8 = month_str.parse().ok()?;
        let day: u8 = day_str.parse().ok()?;
        let year: i32 = year_str.parse().ok()?;
        Self::new(year, month, day)
    }

    /// Formats the date as `MM/DD/YYYY`.
    pub fn format_us(self) -> String {
        format!("{:02}/{:02}/{:04}", self.month, self.day, self.year)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn leap_years_and_days_in_month() {
        assert!(is_leap_year(2000));
        assert!(is_leap_year(2024));
        assert!(!is_leap_year(1900));
        assert!(!is_leap_year(2025));

        assert_eq!(days_in_month(2024, 2), 29);
        assert_eq!(days_in_month(2025, 2), 28);
        assert_eq!(days_in_month(2000, 2), 29);
        assert_eq!(days_in_month(1900, 2), 28);
        assert_eq!(days_in_month(2026, 1), 31);
        assert_eq!(days_in_month(2026, 4), 30);
        assert_eq!(days_in_month(2026, 0), 0);
        assert_eq!(days_in_month(2026, 13), 0);
    }

    #[test]
    fn parse_and_format_iso_and_us() {
        let date = CalendarDate::parse_iso(" 2024-02-29 ").expect("leap day");
        assert_eq!(date.format_iso(), "2024-02-29");
        assert_eq!(date.format_us(), "02/29/2024");

        assert_eq!(
            CalendarDate::parse_us("6/5/2026"),
            CalendarDate::new(2026, 6, 5)
        );
        assert_eq!(
            CalendarDate::parse_us("06/5/2026"),
            CalendarDate::new(2026, 6, 5)
        );
        assert_eq!(
            CalendarDate::parse_us("6/05/2026"),
            CalendarDate::new(2026, 6, 5)
        );
        assert_eq!(
            CalendarDate::parse_us("06/05/2026"),
            CalendarDate::new(2026, 6, 5)
        );
        assert_eq!(
            CalendarDate::parse_us("6/5/2026").expect("us").format_us(),
            "06/05/2026"
        );

        for bad_iso in [
            "",
            "2026-2-05",
            "2026-02-5",
            "2026-02-29",
            "2026-13-01",
            "2026-00-01",
            "2026-01-00",
            "0999-12-31",
            "2026/02/05",
            "abcd-ef-gh",
        ] {
            assert_eq!(CalendarDate::parse_iso(bad_iso), None, "bad ISO: {bad_iso}");
        }

        for bad_us in [
            "",
            "02/29/2025",
            "13/01/2026",
            "00/01/2026",
            "01/00/2026",
            "01/32/2026",
            "01/01/26",
            "01/01/0999",
            "2026-01-01",
            "1/2/3/4",
            "001/01/2026",
        ] {
            assert_eq!(CalendarDate::parse_us(bad_us), None, "bad US: {bad_us}");
        }
    }

    #[test]
    fn weekday_and_month_navigation() {
        // Known dates: 1970-01-01 Thursday (4), 2024-02-29 Thursday (4), 2026-12-28 Monday (1).
        assert_eq!(weekday_sunday_zero(1970, 1, 1), 4);
        assert_eq!(weekday_sunday_zero(2024, 2, 29), 4);
        assert_eq!(weekday_sunday_zero(2026, 12, 28), 1);

        assert_eq!(prev_month(2026, 1), (2025, 12));
        assert_eq!(prev_month(1000, 1), (1000, 1));
        assert_eq!(next_month(2026, 12), (2027, 1));
        assert_eq!(next_month(9999, 12), (9999, 12));

        assert_eq!(civil_from_days(0), CalendarDate::new(1970, 1, 1));
        assert_eq!(civil_from_days(19_782), CalendarDate::new(2024, 2, 29));
        let _ = today_utc();
    }
}
