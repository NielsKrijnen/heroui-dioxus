pub fn is_leap_year(year: i32) -> bool {
    year % 4 == 0 && (year % 100 != 0 || year % 400 == 0)
}

pub fn get_extended_year(era: String, year: i32) -> i32 {
    if era == "BC" {
        1 - year
    } else {
        year
    }
}

pub fn from_extended_year(mut year: i32) -> (String, i32) {
    let mut era = "AD".to_string();
    if year <= 0 {
        era = "BC".to_string();
        year = 1 - year;
    }

    (era, year)
}

const DAYS_IN_MONTH_STANDARD: [i32; 12] = [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
const DAYS_IN_MONTH_LEAP_YEAR: [i32; 12] = [31, 29, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];