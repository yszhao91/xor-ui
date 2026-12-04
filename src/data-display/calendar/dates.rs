//! 原所有者的dates职责；复用同一模型和执行合同。
use super::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct CalendarDate {
    pub year: i32,
    pub month: u8,
    pub day: u8,
}

impl CalendarDate {
    pub const fn new(year: i32, month: u8, day: u8) -> Self {
        Self { year, month, day }
    }

    pub fn clamped(year: i32, month: u8, day: u8) -> Self {
        let month = month.clamp(1, 12);
        let day = day.clamp(1, days_in_month(year, month));
        Self { year, month, day }
    }
}

pub(super) fn is_leap_year(year: i32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}

pub(super) fn days_in_month(year: i32, month: u8) -> u8 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if is_leap_year(year) => 29,
        2 => 28,
        _ => 30,
    }
}

pub(super) fn weekday_monday0(year: i32, month: u8, day: u8) -> u8 {
    let table = [0, 3, 2, 5, 0, 3, 5, 1, 4, 6, 2, 4];
    let mut y = year;
    if month < 3 {
        y -= 1;
    }
    let sunday0 = (y + y / 4 - y / 100 + y / 400 + table[(month - 1) as usize] + day as i32) % 7;
    ((sunday0 + 6) % 7) as u8
}

pub(super) fn add_months(year: i32, month: u8, delta: i32) -> (i32, u8) {
    let base = year * 12 + month as i32 - 1 + delta;
    let year = base.div_euclid(12);
    let month = base.rem_euclid(12) + 1;
    (year, month as u8)
}

pub(super) fn add_days(mut date: CalendarDate, delta: i32) -> CalendarDate {
    if delta > 0 {
        for _ in 0..delta {
            date.day += 1;
            if date.day > days_in_month(date.year, date.month) {
                date.day = 1;
                let (year, month) = add_months(date.year, date.month, 1);
                date.year = year;
                date.month = month;
            }
        }
    } else {
        for _ in delta..0 {
            if date.day > 1 {
                date.day -= 1;
            } else {
                let (year, month) = add_months(date.year, date.month, -1);
                date.year = year;
                date.month = month;
                date.day = days_in_month(year, month);
            }
        }
    }
    date
}
