//! A day in a named calendar system.
//!
//! Pattern: Value object – a checked day: it exists in its system and has a date in the shared date type, so
//! both conversions are total.

use std::fmt;
use std::str::FromStr;

use fs_kernel_types::Date;
use fs_kernel_types::coded::Coded;

use crate::{CalendarCode, CalendarSystem, Fields, SystemMonth};

/// A day of a calendar system, as that system counts it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct SystemDate {
    system: CalendarSystem,
    fields: Fields,
    gregorian: Date,
}

impl SystemDate {
    /// A day that exists in `system`.
    ///
    /// # Errors
    /// [`CalendarCode::NoSuchDate`] for day 0, a day past the end of its month, a month that the year does not have
    /// (a leap month in a common year, month 13 outside the Coptic and Ethiopic calendars);
    /// [`CalendarCode::OutOfRange`] if the day lies outside the years 0000 to 9999 of the shared date type.
    pub fn new(
        system: CalendarSystem,
        year: i32,
        month: SystemMonth,
        day: u8,
    ) -> Result<Self, Coded<CalendarCode>> {
        let fields = Fields::new(year, month, day);
        let gregorian = system.system().day_of(fields)?;
        Ok(Self {
            system,
            fields,
            gregorian,
        })
    }

    /// The day of that Gregorian date in `system`.
    ///
    /// # Errors
    /// [`CalendarCode::OutOfRange`] if the system cannot count that day.
    pub fn from_gregorian(system: CalendarSystem, date: Date) -> Result<Self, Coded<CalendarCode>> {
        let fields = system.system().fields_of(date)?;
        Ok(Self {
            system,
            fields,
            gregorian: date,
        })
    }

    /// The same day in another system.
    ///
    /// # Errors
    /// [`CalendarCode::OutOfRange`] if that system cannot count the day.
    pub fn in_system(&self, system: CalendarSystem) -> Result<Self, Coded<CalendarCode>> {
        Self::from_gregorian(system, self.gregorian)
    }

    /// The Gregorian date of this day.
    #[must_use]
    pub fn to_gregorian(&self) -> Date {
        self.gregorian
    }

    /// The system this day is counted in.
    #[must_use]
    pub fn system(&self) -> CalendarSystem {
        self.system
    }

    /// The year in the system's extended numbering.
    #[must_use]
    pub fn year(&self) -> i32 {
        self.fields.year()
    }

    /// The month.
    #[must_use]
    pub fn month(&self) -> SystemMonth {
        self.fields.month()
    }

    /// The day of the month, from 1.
    #[must_use]
    pub fn day(&self) -> u8 {
        self.fields.day()
    }
}

impl fmt::Display for SystemDate {
    /// `year-month-day` with `L` after a leap month, then the keyword: `5787-04-05 hebrew`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let leap = if self.month().is_leap() { "L" } else { "" };
        write!(
            f,
            "{:04}-{:02}{leap}-{:02} {}",
            self.year(),
            self.month().number(),
            self.day(),
            self.system
        )
    }
}

impl FromStr for SystemDate {
    type Err = Coded<CalendarCode>;

    /// Reads the written form that `Display` makes: `5787-04L-05 hebrew`. Digits only, exactly one `-` between the
    /// three numbers (a leading `-` is the sign of the year), `L` straight after the month for a leap month, one space,
    /// the keyword of a registered system, and the text must be exactly what `Display` writes for that day (no other
    /// spelling of the same day). The day must exist in that system, as for [`SystemDate::new`].
    ///
    /// # Errors
    /// [`CalendarCode::DateText`] for any other shape; [`CalendarCode::UnknownSystem`] for a keyword the registry does
    /// not have; [`CalendarCode::MonthNumber`], [`CalendarCode::NoSuchDate`] and [`CalendarCode::OutOfRange`] as for
    /// [`SystemDate::new`].
    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let bad = || CalendarCode::DateText.failure();
        let (numbers, keyword) = text.split_once(' ').ok_or_else(bad)?;
        if keyword.is_empty() || keyword.bytes().any(|b| b.is_ascii_whitespace()) {
            return Err(bad());
        }
        let (negative, unsigned) = match numbers.strip_prefix('-') {
            Some(rest) => (true, rest),
            None => (false, numbers),
        };
        let mut parts = unsigned.split('-');
        let (Some(year), Some(month), Some(day), None) =
            (parts.next(), parts.next(), parts.next(), parts.next())
        else {
            return Err(bad());
        };
        let (month, leap) = match month.strip_suffix('L') {
            Some(digits) => (digits, true),
            None => (month, false),
        };
        let year = digits(year, 6).ok_or_else(bad)?;
        let year = i32::try_from(year).map_err(|_| bad())?;
        let month = u8::try_from(digits(month, 3).ok_or_else(bad)?)
            .map_err(|_| CalendarCode::MonthNumber.failure())?;
        let day = u8::try_from(digits(day, 3).ok_or_else(bad)?)
            .map_err(|_| CalendarCode::NoSuchDate.failure())?;
        let month = if leap {
            SystemMonth::leap(month)?
        } else {
            SystemMonth::new(month)?
        };
        let system = CalendarSystem::parse(keyword)?;
        let value = Self::new(system, if negative { -year } else { year }, month, day)?;
        // One value, one spelling: `2026-1-25` or `02026-12-25` are not what `Display` writes.
        if value.to_string() == text {
            Ok(value)
        } else {
            Err(bad())
        }
    }
}

/// A non-empty run of at most `longest` ASCII digits, as a number.
fn digits(text: &str, longest: usize) -> Option<u32> {
    if text.is_empty() || text.len() > longest || !text.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    text.parse().ok()
}
