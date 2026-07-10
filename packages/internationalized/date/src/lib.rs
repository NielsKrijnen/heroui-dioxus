mod week_start_data;
mod calendars;
mod types;
mod calendar_date;

pub struct AnyCalendarDate {
    // calendar: Calendar,
    era: String,
    year: u32,
    month: u32,
    day: u32,
}

impl AnyCalendarDate {
    // pub fn calendar(&self) -> &Calendar {
    //     &self.calendar
    // }

    pub fn era(&self) -> &str {
        &self.era
    }

    pub fn year(&self) -> u32 {
        self.year
    }

    pub fn month(&self) -> u32 {
        self.month
    }

    pub fn day(&self) -> u32 {
        self.day
    }
}

/// Represents an amount of time in calendar-specific units, for use when performing arithmetic.
#[derive(Debug, Clone, Copy, Default)]
pub struct DateDuration {
    /// The number of years to add or subtract.
    pub years: Option<u32>,
    /// The number of months to add or subtract.
    pub months: Option<u32>,
    /// The number of weeks to add or subtract.
    pub weeks: Option<u32>,
    /// The number of days to add or subtract.
    pub days: Option<u32>,
}

/// Represents an amount of time, for use when performing arithmetic.
#[derive(Debug, Clone, Copy, Default)]
pub struct TimeDuration {
    /// The number of hours to add or subtract.
    pub hours: Option<u32>,
    /// The number of minutes to add or subtract.
    pub minutes: Option<u32>,
    /// The number of seconds to add or subtract.
    pub seconds: Option<u32>,
    /// The number of milliseconds to add or subtract.
    pub milliseconds: Option<u32>,
}

/// Represents an amount of time with both date and time components, for use when performing arithmetic.
#[derive(Debug, Clone, Copy, Default)]
pub struct DateTimeDuration {
    pub date: DateDuration,
    pub time: TimeDuration,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct DateFields<'a> {
    pub era: Option<&'a str>,
    pub year: Option<u32>,
    pub month: Option<u32>,
    pub day: Option<u32>,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct TimeFields {
    pub hour: Option<u32>,
    pub minute: Option<u32>,
    pub second: Option<u32>,
    pub millisecond: Option<u32>,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct CycleOptions {
    /// Whether to round the field value to the nearest interval of the amount.
    pub round: Option<bool>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HourCycle {
    H12,
    H24,
}

impl Default for HourCycle {
    fn default() -> Self {
        HourCycle::H24
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct CycleTimeOptions {
    pub base: CycleOptions,
    /// Whether to use 12 or 24 hour time. If 12 hour time is chosen, the resulting value
    /// will remain in the same day period as the original value (e.g. if the value is AM,
    /// the resulting value also be AM).
    pub hour_cycle: Option<HourCycle>,
}
