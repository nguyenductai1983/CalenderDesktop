use crate::almanac::{almanac_for_date, DayAlmanac};
use crate::holidays::{merge_holidays_for_date, Holiday, RemoteHolidayFeed};
use crate::lunar::{
    can_chi_day, can_chi_month, can_chi_year, convert_solar_to_lunar, LunarDate, VIETNAM_TIMEZONE,
};
use chrono::{Datelike, NaiveDate, Weekday};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CalendarDay {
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
    pub almanac: DayAlmanac,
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

fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Note {
    pub id: i64,
    pub title: String,
    pub content: String,
    pub solar_date: String,
    pub is_lunar_recurring: bool,
    pub lunar_day: Option<u32>,
    pub lunar_month: Option<u32>,
    pub is_leap_month: bool,
    pub color_tag: String,
    pub is_pinned: bool,
    #[serde(default = "default_true")]
    pub reminder_enabled: bool,
    #[serde(default)]
    pub reminder_time: Option<String>,
    #[serde(default)]
    pub remind_before_days: u32,
    #[serde(default)]
    pub is_done: bool,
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
    #[serde(default = "default_true")]
    pub reminder_enabled: bool,
    #[serde(default)]
    pub reminder_time: Option<String>,
    #[serde(default)]
    pub remind_before_days: u32,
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
    #[serde(default = "default_true")]
    pub reminder_enabled: bool,
    #[serde(default)]
    pub reminder_time: Option<String>,
    #[serde(default)]
    pub remind_before_days: u32,
    #[serde(default)]
    pub is_done: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DueReminder {
    pub note: Note,
    /// Ngày diễn ra sự kiện (YYYY-MM-DD)
    pub occurrence_date: String,
    /// Số ngày còn lại tới sự kiện (0 = hôm nay, 1 = ngày mai, ...)
    pub days_until: u32,
    /// Nhãn Âm lịch ngắn của ngày sự kiện (vd "15/07")
    pub lunar_label: String,
    /// Giờ nhắc hiệu lực ("HH:MM")
    pub effective_time: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReminderSettings {
    pub enabled: bool,
    pub default_time: String,
    pub sound_enabled: bool,
    pub startup_popup: bool,
}

impl Default for ReminderSettings {
    fn default() -> Self {
        Self {
            enabled: true,
            default_time: "08:00".to_string(),
            sound_enabled: true,
            startup_popup: true,
        }
    }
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

pub fn build_calendar_day(
    date: NaiveDate,
    is_current_month: bool,
    today: NaiveDate,
) -> CalendarDay {
    build_calendar_day_with_feed(date, is_current_month, today, None)
}

pub fn build_calendar_day_with_feed(
    date: NaiveDate,
    is_current_month: bool,
    today: NaiveDate,
    remote_holidays: Option<&RemoteHolidayFeed>,
) -> CalendarDay {
    let lunar = convert_solar_to_lunar(date.day(), date.month(), date.year(), VIETNAM_TIMEZONE);
    let almanac = almanac_for_date(date.day(), date.month(), date.year(), lunar);
    let holidays =
        merge_holidays_for_date(date.day(), date.month(), date.year(), lunar, remote_holidays);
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
        almanac,
        lunar,
        holidays,
        note_count: 0,
        note_colors: Vec::new(),
    }
}

pub fn build_month_grid(year: i32, month: u32, today: NaiveDate) -> Option<MonthGrid> {
    build_month_grid_with_options(year, month, today, None, false)
}

pub fn build_month_grid_with_feed(
    year: i32,
    month: u32,
    today: NaiveDate,
    remote_holidays: Option<&RemoteHolidayFeed>,
) -> Option<MonthGrid> {
    build_month_grid_with_options(year, month, today, remote_holidays, false)
}

pub fn build_month_grid_with_options(
    year: i32,
    month: u32,
    today: NaiveDate,
    remote_holidays: Option<&RemoteHolidayFeed>,
    start_on_sunday: bool,
) -> Option<MonthGrid> {
    let first_day = NaiveDate::from_ymd_opt(year, month, 1)?;
    let offset = if start_on_sunday {
        first_day.weekday().num_days_from_sunday() as i64
    } else {
        first_day.weekday().num_days_from_monday() as i64
    };
    let start_date = first_day - chrono::Duration::days(offset);

    let mut days = Vec::with_capacity(42);
    for i in 0..42 {
        let d = start_date + chrono::Duration::days(i);
        let in_month = d.year() == year && d.month() == month;
        days.push(build_calendar_day_with_feed(
            d,
            in_month,
            today,
            remote_holidays,
        ));
    }

    Some(MonthGrid { year, month, days })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_month_grid_start_monday_vs_sunday() {
        let today = NaiveDate::from_ymd_opt(2026, 12, 22).unwrap();
        let grid_mon = build_month_grid_with_options(2026, 12, today, None, false).unwrap();
        assert_eq!(grid_mon.days.len(), 42);
        assert_eq!(grid_mon.days[0].weekday_vi, "Thứ Hai");
        assert_eq!(grid_mon.days[6].weekday_vi, "Chủ Nhật");

        let grid_sun = build_month_grid_with_options(2026, 12, today, None, true).unwrap();
        assert_eq!(grid_sun.days.len(), 42);
        assert_eq!(grid_sun.days[0].weekday_vi, "Chủ Nhật");
        assert_eq!(grid_sun.days[1].weekday_vi, "Thứ Hai");
        assert_eq!(grid_sun.days[6].weekday_vi, "Thứ Bảy");
    }
}
