#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct DateTimeParts {
    pub year: i32,
    pub month: u32, // 1..=12
    pub day: u32,   // 1..=31
    pub hour24: u32,
    pub minute: u32,
}

impl Default for DateTimeParts {
    fn default() -> Self {
        Self {
            year: 2026,
            month: 12,
            day: 20,
            hour24: 14,
            minute: 30,
        }
    }
}

impl DateTimeParts {
    pub fn hour12(self) -> u32 {
        let h = self.hour24 % 12;
        if h == 0 { 12 } else { h }
    }

    pub fn period(self) -> &'static str {
        if self.hour24 >= 12 { "PM" } else { "AM" }
    }

    pub fn with_12h(mut self, hour12: u32, minute: u32, period: &str) -> Self {
        let h12 = hour12.clamp(1, 12);
        self.hour24 = if period.eq_ignore_ascii_case("PM") {
            if h12 == 12 { 12 } else { h12 + 12 }
        } else if h12 == 12 {
            0
        } else {
            h12
        };
        self.minute = minute.min(59);
        self
    }

    pub fn to_iso_string(self) -> String {
        format!(
            "{:04}-{:02}-{:02}T{:02}:{:02}:00Z",
            self.year, self.month, self.day, self.hour24, self.minute
        )
    }

    pub fn format_date_short(self) -> String {
        let m_idx = (self.month.clamp(1, 12) - 1) as usize;
        format!("{} {}, {:04}", MONTH_NAMES_SHORT[m_idx], self.day, self.year)
    }

    pub fn format_time_12h(self) -> String {
        format!("{:02}:{:02} {}", self.hour12(), self.minute, self.period())
    }

    pub fn format_combined(self) -> String {
        format!(
            "{:02}/{:02}/{:04} {}",
            self.month,
            self.day,
            self.year,
            self.format_time_12h()
        )
    }
}

pub const MONTH_NAMES_LONG: [&str; 12] = [
    "January", "February", "March", "April", "May", "June", "July", "August", "September",
    "October", "November", "December",
];

pub const MONTH_NAMES_SHORT: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

pub const WEEKDAY_SHORT: [&str; 7] = ["Su", "Mo", "Tu", "We", "Th", "Fr", "Sa"];
pub const HOURS_12: [u32; 12] = [12, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11];

pub fn is_leap_year(year: i32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || (year % 400 == 0)
}

pub fn days_in_month(year: i32, month: u32) -> u32 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => if is_leap_year(year) { 29 } else { 28 },
        _ => 30,
    }
}

/// Returns day of week (0 = Sunday .. 6 = Saturday) via Sakamoto's formula.
pub fn weekday_sunday0(mut year: i32, month: u32, day: u32) -> u32 {
    const T: [i32; 12] = [0, 3, 2, 5, 0, 3, 5, 1, 4, 6, 2, 4];
    let m = month.clamp(1, 12) as usize;
    if m < 3 {
        year -= 1;
    }
    let w = (year + year / 4 - year / 100 + year / 400 + T[m - 1] + day as i32) % 7;
    w.rem_euclid(7) as u32
}

pub fn step_month(year: i32, month: u32, delta: i32) -> (i32, u32) {
    let total = year * 12 + (month as i32 - 1) + delta;
    let next_year = total.div_euclid(12);
    let next_month = (total.rem_euclid(12) + 1) as u32;
    (next_year, next_month)
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct CalendarCell {
    pub year: i32,
    pub month: u32,
    pub day: u32,
    pub in_current_month: bool,
}

pub fn build_month_grid(year: i32, month: u32) -> Vec<CalendarCell> {
    let m = month.clamp(1, 12);
    let first_wd = weekday_sunday0(year, m, 1);
    let curr_days = days_in_month(year, m);
    let (prev_y, prev_m) = step_month(year, m, -1);
    let prev_days = days_in_month(prev_y, prev_m);
    let (next_y, next_m) = step_month(year, m, 1);

    let mut cells = Vec::with_capacity(42);
    for i in (0..first_wd).rev() {
        cells.push(CalendarCell {
            year: prev_y,
            month: prev_m,
            day: prev_days - i,
            in_current_month: false,
        });
    }
    for d in 1..=curr_days {
        cells.push(CalendarCell {
            year,
            month: m,
            day: d,
            in_current_month: true,
        });
    }
    let mut next_d = 1;
    while cells.len() < 42 {
        cells.push(CalendarCell {
            year: next_y,
            month: next_m,
            day: next_d,
            in_current_month: false,
        });
        next_d += 1;
    }
    cells
}

pub fn parse_iso_parts(iso: &str) -> DateTimeParts {
    let trimmed = iso.trim();
    if trimmed.len() < 10 {
        return DateTimeParts::default();
    }
    let year = trimmed.get(0..4).and_then(|s| s.parse::<i32>().ok());
    let month = trimmed.get(5..7).and_then(|s| s.parse::<u32>().ok());
    let day = trimmed.get(8..10).and_then(|s| s.parse::<u32>().ok());
    let hour24 = trimmed.get(11..13).and_then(|s| s.parse::<u32>().ok()).unwrap_or(14);
    let minute = trimmed.get(14..16).and_then(|s| s.parse::<u32>().ok()).unwrap_or(30);

    match (year, month, day) {
        (Some(y), Some(m), Some(d)) if (1..=12).contains(&m) && (1..=31).contains(&d) => {
            DateTimeParts {
                year: y,
                month: m,
                day: d.min(days_in_month(y, m)),
                hour24: hour24.min(23),
                minute: minute.min(59),
            }
        }
        _ => DateTimeParts::default(),
    }
}
