use crate::types::Calendar;

pub struct CalendarDate {
    calendar: Box<dyn Calendar>,
    era: String,
    year: i32,
    month: i32,
    day: i32
}

impl CalendarDate {
    // pub fn new(year: i32, month: i32, day: i32) -> Self {
    //     Self {
    //         calendar: Box::new(),
    //         era: String::new(),
    //         year,
    //         month,
    //         day
    //     }
    // }

    pub fn calendar(&self) -> &dyn Calendar {
        self.calendar.as_ref()
    }

    pub fn era(&self) -> &String {
        &self.era
    }

    pub fn year(&self) -> i32 {
        self.year
    }

    pub fn month(&self) -> i32 {
        self.month
    }

    pub fn day(&self) -> i32 {
        self.day
    }

    // pub fn copy(&self) -> Self {
    //     if !self.era.is_empty() {
    //         Self {}
    //     } else {
    //         Self {}
    //     }
    // }
}