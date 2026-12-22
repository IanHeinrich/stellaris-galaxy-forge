//! Dates on the game's calendar, whose years are twelve months of 30 days.
//!
//! A save writes a date as quoted text, `"2200.01.01"`, and a flag's date as the hours since
//! `-5070.07.21`. [`GameDate`] reads and writes the text, counts days and hours, and does the
//! arithmetic between two dates.

use std::fmt;
use std::str::FromStr;

use serde::de::Error as _;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use ts_rs::TS;

use crate::message::Message;

/// Days in each of the game's months and years.
pub const MONTH_DAYS: i64 = 30;
pub const YEAR_DAYS: i64 = 360;
/// The hour count of year 0's first day: `2200.01.01` is 62808000, the date of
/// `game_started` in both 4.x samples.
pub const FLAG_ORIGIN: i64 = 43_800_000;
const DAY_HOURS: i64 = 24;

/// One day of the game's calendar. Its text is the save's own, `2200.01.01`: the year without
/// leading zeros, `-` before a negative one, and two digits each of month and day. Text in any
/// other form is refused, so a date read and written again is the same bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, TS)]
#[ts(export, type = "string")]
pub struct GameDate {
    /// Days since `0.01.01`, negative before it.
    days: i64,
}

/// Text that is not a [`GameDate`].
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub struct DateError(String);

impl GameDate {
    /// 2200.01.01, the day the base game's `START_YEAR` define starts every galaxy on.
    pub const START: Self = Self {
        days: 2200 * YEAR_DAYS,
    };

    /// `None` for a month outside 1 to 12 or a day outside 1 to 30.
    pub fn new(year: i32, month: u32, day: u32) -> Option<Self> {
        if !(1..=12).contains(&month) || !(1..=30).contains(&day) {
            return None;
        }
        let days = i64::from(month - 1) * MONTH_DAYS + i64::from(day - 1);
        Some(Self {
            days: i64::from(year) * YEAR_DAYS + days,
        })
    }

    pub fn year(self) -> i64 {
        self.days.div_euclid(YEAR_DAYS)
    }

    /// 1 to 12.
    pub fn month(self) -> i64 {
        self.days.rem_euclid(YEAR_DAYS) / MONTH_DAYS + 1
    }

    /// 1 to 30.
    pub fn day(self) -> i64 {
        self.days.rem_euclid(MONTH_DAYS) + 1
    }

    /// Days since `0.01.01`, negative before it.
    pub fn days(self) -> i64 {
        self.days
    }

    /// The day's first hour as a save dates a flag: hours since `-5070.07.21`.
    pub fn hours(self) -> i64 {
        self.days * DAY_HOURS + FLAG_ORIGIN
    }

    /// The date `days` later, or earlier when negative; `None` past the years an `i32` holds.
    pub fn add_days(self, days: i64) -> Option<Self> {
        let date = Self {
            days: self.days.checked_add(days)?,
        };
        i32::try_from(date.year()).is_ok().then_some(date)
    }

    /// The same month and day `years` later, or earlier when negative; `None` past the years
    /// an `i32` holds.
    pub fn add_years(self, years: i64) -> Option<Self> {
        self.add_days(years.checked_mul(YEAR_DAYS)?)
    }

    /// Days from `earlier` to this date, negative when `earlier` is the later one.
    pub fn days_since(self, earlier: Self) -> i64 {
        self.days - earlier.days
    }

    /// Whole years from `earlier` to this date: 1 from 2200.01.01 to 2201.12.28. Negative when
    /// `earlier` is the later one by a year or more.
    pub fn years_since(self, earlier: Self) -> i64 {
        self.days_since(earlier) / YEAR_DAYS
    }
}

impl fmt::Display for GameDate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{:02}.{:02}", self.year(), self.month(), self.day())
    }
}

impl FromStr for GameDate {
    type Err = DateError;

    /// Reads the value alone, without the quotes a save puts round it.
    fn from_str(text: &str) -> Result<Self, DateError> {
        let read = || {
            let mut parts = text.split('.');
            let (year, month, day) = (parts.next()?, parts.next()?, parts.next()?);
            Self::new(year.parse().ok()?, month.parse().ok()?, day.parse().ok()?)
        };
        read()
            .filter(|date| date.to_string() == text)
            .ok_or_else(|| DateError(text.to_owned()))
    }
}

impl Serialize for GameDate {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}

impl<'de> Deserialize<'de> for GameDate {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer)?
            .parse()
            .map_err(D::Error::custom)
    }
}

impl DateError {
    pub fn message(&self) -> Message {
        Message::new("errors.not_a_date").arg("text", self.0.as_str())
    }
}

impl fmt::Display for DateError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.message().fmt(f)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn date(text: &str) -> GameDate {
        text.parse().unwrap_or_else(|e| panic!("{e}"))
    }

    #[test]
    fn a_date_reads_and_writes_as_the_same_text() {
        for text in [
            "2200.01.01",
            "2201.12.28",
            "0.01.01",
            "9999.01.01",
            "-1.12.30",
            "-5070.07.21",
            "-124416.06.28",
        ] {
            assert_eq!(date(text).to_string(), text);
        }
        assert_eq!(GameDate::START, date("2200.01.01"));
    }

    #[test]
    fn text_in_another_form_is_not_a_date() {
        for text in [
            "",
            "2200",
            "2200.01",
            "2200.1.1",
            "2200.13.01",
            "2200.00.01",
            "2200.01.31",
            "2200.01.00",
            "2200.01.01.01",
            "02200.01.01",
            "+2200.01.01",
            "-0.01.01",
            " 2200.01.01",
            "\"2200.01.01\"",
            "99999999999.01.01",
        ] {
            assert!(text.parse::<GameDate>().is_err(), "{text:?}");
        }
    }

    /// The hours each sample dates its flags by, and hour 0.
    #[test]
    fn a_dates_hours_are_the_ones_a_flag_holds() {
        for (text, hours) in [
            ("2200.01.01", 62_808_000),
            ("2201.03.25", 62_818_656),
            ("0.01.01", FLAG_ORIGIN),
            ("-5070.07.21", 0),
        ] {
            assert_eq!(date(text).hours(), hours, "{text}");
        }
    }

    #[test]
    fn dates_add_and_subtract_across_months_and_year_0() {
        assert_eq!(date("2200.01.30").add_days(1), Some(date("2200.02.01")));
        assert_eq!(date("0.01.01").add_days(-1), Some(date("-1.12.30")));
        assert_eq!(date("2201.12.28").days_since(date("2200.01.01")), 717);
        assert_eq!(date("2200.01.01").days_since(date("2201.12.28")), -717);
        assert_eq!(date("2200.01.01").add_days(i64::MAX), None);
        assert!(date("-1.12.30") < date("0.01.01"));
    }

    #[test]
    fn whole_years_count_from_the_same_month_and_day() {
        for (from, to, years) in [
            ("2200.01.01", "2201.12.28", 1),
            ("2200.06.15", "2230.06.14", 29),
            ("2200.06.15", "2230.06.15", 30),
            ("-10.01.01", "10.01.01", 20),
            ("2201.12.28", "2200.01.01", -1),
        ] {
            assert_eq!(date(to).years_since(date(from)), years, "{from} to {to}");
        }
        assert_eq!(date("2201.12.28").add_years(98), Some(date("2299.12.28")));
        assert_eq!(date("20.06.15").add_years(-30), Some(date("-10.06.15")));
        assert_eq!(date("2200.01.01").add_years(i64::MAX), None);
    }
}
