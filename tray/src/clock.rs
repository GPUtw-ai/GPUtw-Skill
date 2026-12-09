//! Calendar dates and the clock, behind a trait so expiry logic can be tested.

use std::fmt;
use std::time::{SystemTime, UNIX_EPOCH};
use windows_sys::Win32::Foundation::SYSTEMTIME;
use windows_sys::Win32::System::SystemInformation::{GetLocalTime, GetSystemTime};

const SECONDS_PER_DAY: i64 = 86_400;
const FILETIME_UNIX_EPOCH: u64 = 116_444_736_000_000_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Date {
    year: i32,
    month: u32,
    day: u32,
}

impl Date {
    pub const EPOCH: Date = Date {
        year: 1970,
        month: 1,
        day: 1,
    };

    pub fn new(year: i32, month: u32, day: u32) -> Option<Self> {
        let valid = (1..=9999).contains(&year)
            && (1..=12).contains(&month)
            && (1..=days_in_month(year, month)).contains(&day);
        valid.then_some(Self { year, month, day })
    }

    pub fn parse(text: &str) -> Option<Self> {
        let bytes = text.as_bytes();
        if bytes.len() != 10 || bytes[4] != b'-' || bytes[7] != b'-' {
            return None;
        }
        let year = i32::try_from(number(&text[0..4])?).ok()?;
        Self::new(year, number(&text[5..7])?, number(&text[8..10])?)
    }

    pub fn year(self) -> i32 {
        self.year
    }

    pub fn month(self) -> u32 {
        self.month
    }

    pub fn day(self) -> u32 {
        self.day
    }

    pub fn days_from_epoch(self) -> i64 {
        days_from_civil(
            i64::from(self.year),
            i64::from(self.month),
            i64::from(self.day),
        )
    }

    pub fn from_days(days: i64) -> Self {
        let (year, month, day) = civil_from_days(days);
        Self {
            year: year as i32,
            month: month as u32,
            day: day as u32,
        }
    }

    pub fn days_until(self, later: Date) -> i64 {
        later.days_from_epoch() - self.days_from_epoch()
    }
}

impl fmt::Display for Date {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "{:04}-{:02}-{:02}",
            self.year, self.month, self.day
        )
    }
}

pub trait Clock {
    /// Seconds since the Unix epoch.
    fn now(&self) -> u64;
    /// Today's date in the user's time zone.
    fn today(&self) -> Date;
    /// Local time minus UTC, in seconds.
    fn utc_offset(&self) -> i64;
}

pub struct SystemClock;

impl Clock for SystemClock {
    fn now(&self) -> u64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs()
    }

    fn today(&self) -> Date {
        let local = local_time();
        Date::new(
            i32::from(local.wYear),
            u32::from(local.wMonth),
            u32::from(local.wDay),
        )
        .unwrap_or(Date::EPOCH)
    }

    fn utc_offset(&self) -> i64 {
        let difference = seconds(&local_time()) - seconds(&utc_time());
        (difference + 30).div_euclid(60) * 60
    }
}

fn local_time() -> SYSTEMTIME {
    let mut time = SYSTEMTIME::default();
    unsafe { GetLocalTime(&mut time) };
    time
}

fn utc_time() -> SYSTEMTIME {
    let mut time = SYSTEMTIME::default();
    unsafe { GetSystemTime(&mut time) };
    time
}

fn seconds(time: &SYSTEMTIME) -> i64 {
    let days = Date::new(
        i32::from(time.wYear),
        u32::from(time.wMonth),
        u32::from(time.wDay),
    )
    .map_or(0, Date::days_from_epoch);
    days * SECONDS_PER_DAY
        + i64::from(time.wHour) * 3_600
        + i64::from(time.wMinute) * 60
        + i64::from(time.wSecond)
}

/// `yyyy-mm-dd HH:MM` in local time.
pub fn format_local(unix: u64, offset: i64) -> String {
    let local = unix as i64 + offset;
    let date = Date::from_days(local.div_euclid(SECONDS_PER_DAY));
    let seconds = local.rem_euclid(SECONDS_PER_DAY);
    format!("{date} {:02}:{:02}", seconds / 3_600, seconds % 3_600 / 60)
}

fn number(text: &str) -> Option<u32> {
    if text.bytes().all(|byte| byte.is_ascii_digit()) {
        text.parse().ok()
    } else {
        None
    }
}

fn days_in_month(year: i32, month: u32) -> u32 {
    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap => 29,
        2 => 28,
        _ => 0,
    }
}

/// Howard Hinnant's days-from-civil algorithm, counting from 1970-01-01.
fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let year = if month <= 2 { year - 1 } else { year };
    let era = year.div_euclid(400);
    let year_of_era = year - era * 400;
    let shifted_month = (month + 9) % 12;
    let day_of_year = (153 * shifted_month + 2) / 5 + day - 1;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    era * 146_097 + day_of_era - 719_468
}

fn civil_from_days(days: i64) -> (i64, i64, i64) {
    let days = days + 719_468;
    let era = days.div_euclid(146_097);
    let day_of_era = days - era * 146_097;
    let year_of_era =
        (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let shifted_month = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * shifted_month + 2) / 5 + 1;
    let month = if shifted_month < 10 {
        shifted_month + 3
    } else {
        shifted_month - 9
    };
    (year_of_era + era * 400 + i64::from(month <= 2), month, day)
}

/// Converts a FILETIME count of 100 ns intervals since 1601 to Unix seconds.
pub fn filetime_to_unix(filetime: u64) -> u64 {
    filetime.saturating_sub(FILETIME_UNIX_EPOCH) / 10_000_000
}

#[cfg(test)]
pub struct FixedClock {
    pub now: std::cell::Cell<u64>,
    pub today: std::cell::Cell<Date>,
}

#[cfg(test)]
impl FixedClock {
    pub fn at(today: Date) -> Self {
        Self {
            now: std::cell::Cell::new(today.days_from_epoch() as u64 * 86_400 + 43_200),
            today: std::cell::Cell::new(today),
        }
    }
}

#[cfg(test)]
impl Clock for FixedClock {
    fn now(&self) -> u64 {
        self.now.get()
    }

    fn today(&self) -> Date {
        self.today.get()
    }

    fn utc_offset(&self) -> i64 {
        0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dates_parse_strictly() {
        assert_eq!(Date::parse("2027-01-31").unwrap().to_string(), "2027-01-31");
        assert!(Date::parse("2028-02-29").is_some());
        for text in [
            "2026-02-29",
            "2026-13-01",
            "2026-1-01",
            "2026-01-1",
            "26-01-01",
            "2026/01/01",
            "abcd-01-01",
            "",
        ] {
            assert!(Date::parse(text).is_none(), "{text}");
        }
    }

    #[test]
    fn day_numbers_round_trip() {
        assert_eq!(Date::EPOCH.days_from_epoch(), 0);
        assert_eq!(Date::new(2000, 3, 1).unwrap().days_from_epoch(), 11_017);
        for days in (-1_000..40_000).step_by(37) {
            assert_eq!(Date::from_days(days).days_from_epoch(), days);
        }
    }

    #[test]
    fn days_until_counts_calendar_days() {
        let today = Date::new(2026, 12, 8).unwrap();
        assert_eq!(today.days_until(Date::new(2026, 12, 22).unwrap()), 14);
        assert_eq!(today.days_until(Date::new(2026, 12, 7).unwrap()), -1);
    }

    #[test]
    fn local_time_formatting_applies_the_offset() {
        assert_eq!(format_local(0, 8 * 3_600), "1970-01-01 08:00");
        assert_eq!(format_local(0, -3_600), "1969-12-31 23:00");
        assert_eq!(filetime_to_unix(FILETIME_UNIX_EPOCH + 10_000_000), 1);
    }
}
