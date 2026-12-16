use crate::holidays::{holidays_for_date, Holiday};
use crate::lunar::{
    can_chi_day, can_chi_month, can_chi_year, convert_solar_to_lunar, LunarDate, VIETNAM_TIMEZONE,
};
use chrono::{Datelike, NaiveDate, Weekday};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CalendarDay {
    /// Định dạng YYYY-MM-DD
    pub solar_date: String,
    pub solar_day: u32,
    pub solar_month: u32,
    pub solar_year: i32,
    pub weekday_vi: String,
    pub is_current_month: bool,
    pub is_today: bool,
    pub is_weekend: bool,
    pub lunar: LunarDate,
    pub lunar_short: String,
    pub lunar_full: String,
    pub can_chi_day: String,
    pub can_chi_month: String,
    pub can_chi_year: String,
    pub holidays: Vec<Holiday>,
    pub note_count: usize,
    pub note_colors: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MonthGrid {
    pub year: i32,
    pub month: u32,
    pub days: Vec<CalendarDay>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Note {
    pub id: i64,
    pub title: String,
    pub content: String,
    /// Ngày dương lịch YYYY-MM-DD mà ghi chú được tạo
    pub solar_date: String,
    /// Nếu true: ghi chú hiển thị lặp lại hằng năm theo ngày Âm lịch
    pub is_lunar_recurring: bool,
    pub lunar_day: Option<u32>,
    pub lunar_month: Option<u32>,
    pub is_leap_month: bool,
    pub color_tag: String,
    pub is_pinned: bool,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NoteDraft {
    pub title: String,
    pub content: String,
    pub solar_date: String,
    pub is_lunar_recurring: bool,
    pub color_tag: String,
    pub is_pinned: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NoteUpdate {
    pub id: i64,
    pub title: String,
    pub content: String,
    pub solar_date: String,
    pub is_lunar_recurring: bool,
    pub color_tag: String,
    pub is_pinned: bool,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct NoteFilter {
    pub query: Option<String>,
    pub color_tag: Option<String>,
    pub year: Option<i32>,
    pub month: Option<u32>,
    pub pinned_only: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NoteSummary {
    pub total_notes: usize,
    pub pinned_notes: usize,
    pub lunar_recurring_notes: usize,
}

pub fn weekday_vietnamese(weekday: Weekday) -> &'static str {
    match weekday {
        Weekday::Mon => "Thứ Hai",
        Weekday::Tue => "Thứ Ba",
        Weekday::Wed => "Thứ Tư",
        Weekday::Thu => "Thứ Năm",
        Weekday::Fri => "Thứ Sáu",
        Weekday::Sat => "Thứ Bảy",
        Weekday::Sun => "Chủ Nhật",
    }
}

/// Tạo đối tượng CalendarDay đầy đủ thông tin Dương lịch + Âm lịch + Can Chi + Lễ
pub fn build_calendar_day(
    date: NaiveDate,
    is_current_month: bool,
    today: NaiveDate,
) -> CalendarDay {
    let lunar = convert_solar_to_lunar(date.day(), date.month(), date.year(), VIETNAM_TIMEZONE);
    let holidays = holidays_for_date(date.day(), date.month(), lunar);
    let is_weekend = matches!(date.weekday(), Weekday::Sat | Weekday::Sun);

    CalendarDay {
        solar_date: date.format("%Y-%m-%d").to_string(),
        solar_day: date.day(),
        solar_month: date.month(),
        solar_year: date.year(),
        weekday_vi: weekday_vietnamese(date.weekday()).to_string(),
        is_current_month,
        is_today: date == today,
        is_weekend,
        lunar_short: lunar.short_label(),
        lunar_full: lunar.full_label(),
        can_chi_day: can_chi_day(date.day(), date.month(), date.year()),
        can_chi_month: can_chi_month(lunar.year, lunar.month),
        can_chi_year: can_chi_year(lunar.year),
        lunar,
        holidays,
        note_count: 0,
        note_colors: Vec::new(),
    }
}

/// Tạo lưới lịch 42 ô (6 tuần x 7 ngày, bắt đầu từ Thứ Hai)
pub fn build_month_grid(year: i32, month: u32, today: NaiveDate) -> Option<MonthGrid> {
    let first_day = NaiveDate::from_ymd_opt(year, month, 1)?;
    let offset_from_mon = first_day.weekday().num_days_from_monday() as i64;
    let start_date = first_day - chrono::Duration::days(offset_from_mon);

    let mut days = Vec::with_capacity(42);
    for i in 0..42 {
        let d = start_date + chrono::Duration::days(i);
        let in_month = d.year() == year && d.month() == month;
        days.push(build_calendar_day(d, in_month, today));
    }

    Some(MonthGrid { year, month, days })
}
