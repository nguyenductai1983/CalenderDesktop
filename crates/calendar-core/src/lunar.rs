use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use std::f64::consts::PI;

/// Múi giờ chuẩn Việt Nam (UTC+7)
pub const VIETNAM_TIMEZONE: f64 = 7.0;

const CAN: [&str; 10] = [
    "Giáp", "Ất", "Bính", "Đinh", "Mậu", "Kỷ", "Canh", "Tân", "Nhâm", "Quý",
];

const CHI: [&str; 12] = [
    "Tý", "Sửu", "Dần", "Mão", "Thìn", "Tỵ", "Ngọ", "Mùi", "Thân", "Dậu", "Tuất", "Hợi",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct LunarDate {
    pub day: u32,
    pub month: u32,
    pub year: i32,
    pub is_leap: bool,
}

impl LunarDate {
    pub fn short_label(&self) -> String {
        if self.day == 1 {
            if self.is_leap {
                format!("{}/{}N", self.day, self.month)
            } else {
                format!("{}/{}", self.day, self.month)
            }
        } else {
            format!("{}", self.day)
        }
    }

    pub fn full_label(&self) -> String {
        let leap = if self.is_leap { " (Nhuận)" } else { "" };
        format!(
            "Ngày {:02} tháng {:02}{} năm {} ({})",
            self.day,
            self.month,
            leap,
            self.year,
            can_chi_year(self.year)
        )
    }
}

/// Chuyển ngày Dương lịch sang số ngày Julius (Julian Day Number)
pub fn jd_from_date(dd: u32, mm: u32, yy: i32) -> i64 {
    let dd = dd as i64;
    let mm = mm as i64;
    let yy = yy as i64;
    let a = (14 - mm) / 12;
    let y = yy + 4800 - a;
    let m = mm + 12 * a - 3;
    let mut jd = dd + (153 * m + 2) / 5 + 365 * y + y / 4 - y / 100 + y / 400 - 32045;
    if jd < 2299161 {
        jd = dd + (153 * m + 2) / 5 + 365 * y + y / 4 - 32083;
    }
    jd
}

/// Chuyển số ngày Julius về (ngày, tháng, năm) Dương lịch
pub fn jd_to_date(jd: i64) -> (u32, u32, i32) {
    let (b, c) = if jd > 2299160 {
        let a = jd + 32044;
        let b = (4 * a + 3) / 146097;
        let c = a - (b * 146097) / 4;
        (b, c)
    } else {
        (0, jd + 32082)
    };
    let d = (4 * c + 3) / 1461;
    let e = c - (1461 * d) / 4;
    let m = (5 * e + 2) / 153;
    let day = (e - (153 * m + 2) / 5 + 1) as u32;
    let month = (m + 3 - 12 * (m / 10)) as u32;
    let year = (b * 100 + d - 4800 + m / 10) as i32;
    (day, month, year)
}

/// Tính thời điểm Sóc (New Moon) thứ k kể từ 1/1/1900 (thuật toán Jean Meeus / Hồ Ngọc Đức)
fn new_moon(k: i64) -> f64 {
    let kf = k as f64;
    let t = kf / 1236.85;
    let t2 = t * t;
    let t3 = t2 * t;
    let dr = PI / 180.0;

    let mut jd1 = 2415020.75933 + 29.53058868 * kf + 0.0001178 * t2 - 0.000000155 * t3;
    jd1 += 0.00033 * ((166.56 + 132.87 * t - 0.009173 * t2) * dr).sin();

    let m = 359.2242 + 29.10535608 * kf - 0.0000333 * t2 - 0.00000347 * t3;
    let mpr = 306.0253 + 385.81691806 * kf + 0.0107306 * t2 + 0.00001236 * t3;
    let f = 21.2964 + 390.67050646 * kf - 0.0016528 * t2 - 0.00000239 * t3;

    let mut c1 = (0.1734 - 0.000393 * t) * (m * dr).sin() + 0.0021 * (2.0 * dr * m).sin();
    c1 = c1 - 0.4068 * (mpr * dr).sin() + 0.0161 * (dr * 2.0 * mpr).sin();
    c1 -= 0.0004 * (dr * 3.0 * mpr).sin();
    c1 = c1 + 0.0104 * (dr * 2.0 * f).sin() - 0.0051 * (dr * (m + mpr)).sin();
    c1 = c1 - 0.0074 * (dr * (m - mpr)).sin() + 0.0004 * (dr * (2.0 * f + m)).sin();
    c1 = c1 - 0.0004 * (dr * (2.0 * f - m)).sin() - 0.0006 * (dr * (2.0 * f + mpr)).sin();
    c1 = c1 + 0.0010 * (dr * (2.0 * f - mpr)).sin() + 0.0005 * (dr * (2.0 * mpr + m)).sin();

    let delta_t = if t < -11.0 {
        0.001 + 0.000839 * t + 0.0002261 * t2 - 0.00000845 * t3 - 0.000000081 * t * t3
    } else {
        -0.000278 + 0.000265 * t + 0.000262 * t2
    };

    jd1 + c1 - delta_t
}

fn get_new_moon_day(k: i64, time_zone: f64) -> i64 {
    (new_moon(k) + 0.5 + time_zone / 24.0).floor() as i64
}

/// Kinh độ Mặt Trời (chia thành 12 cung 30 độ, trả về 0..11) tại thời điểm 00:00 múi giờ địa phương
fn get_sun_longitude(day_number: i64, time_zone: f64) -> i32 {
    let jdn = day_number as f64 - 0.5 - time_zone / 24.0;
    let t = (jdn - 2451545.0) / 36525.0;
    let t2 = t * t;
    let dr = PI / 180.0;

    let m = 357.52910 + 35999.05030 * t - 0.0001559 * t2 - 0.00000048 * t * t2;
    let l0 = 280.46645 + 36000.76983 * t + 0.0003032 * t2;
    let dl = (1.914600 - 0.004817 * t - 0.000014 * t2) * (dr * m).sin()
        + (0.019993 - 0.000101 * t) * (dr * 2.0 * m).sin()
        + 0.000290 * (dr * 3.0 * m).sin();

    let mut l = (l0 + dl) * dr;
    l -= PI * 2.0 * (l / (PI * 2.0)).floor();
    (l / PI * 6.0).floor() as i32
}

/// Tìm ngày bắt đầu tháng 11 Âm lịch (chứa Đông Chí) của năm yy
fn get_lunar_month_11(yy: i32, time_zone: f64) -> i64 {
    let off = jd_from_date(31, 12, yy) - 2415021;
    let k = (off as f64 / 29.530588853).floor() as i64;
    let mut nm = get_new_moon_day(k, time_zone);
    let sun_long = get_sun_longitude(nm, time_zone);
    if sun_long >= 9 {
        nm = get_new_moon_day(k - 1, time_zone);
    }
    nm
}

/// Xác định vị trí tháng nhuận kể từ tháng 11 Âm lịch (a11)
fn get_leap_month_offset(a11: i64, time_zone: f64) -> i32 {
    let k = ((a11 as f64 - 2415021.076998695) / 29.530588853 + 0.5).floor() as i64;
    let mut last = 0;
    let mut i: i64 = 1;
    let mut arc = get_sun_longitude(get_new_moon_day(k + i, time_zone), time_zone);
    while arc != last && i < 14 {
        last = arc;
        i += 1;
        arc = get_sun_longitude(get_new_moon_day(k + i, time_zone), time_zone);
    }
    (i - 1) as i32
}

/// Chuyển đổi ngày Dương lịch sang Âm lịch Việt Nam (mặc định múi giờ UTC+7)
pub fn convert_solar_to_lunar(dd: u32, mm: u32, yy: i32, time_zone: f64) -> LunarDate {
    let day_number = jd_from_date(dd, mm, yy);
    let k = ((day_number as f64 - 2415021.076998695) / 29.530588853).floor() as i64;
    let mut month_start = get_new_moon_day(k + 1, time_zone);
    if month_start > day_number {
        month_start = get_new_moon_day(k, time_zone);
    }

    let mut a11 = get_lunar_month_11(yy, time_zone);
    let mut b11 = a11;
    let lunar_year = if a11 >= month_start {
        a11 = get_lunar_month_11(yy - 1, time_zone);
        yy
    } else {
        b11 = get_lunar_month_11(yy + 1, time_zone);
        yy + 1
    };

    let lunar_day = (day_number - month_start + 1) as u32;
    let diff = ((month_start - a11) as f64 / 29.0).floor() as i32;
    let mut lunar_leap = false;
    let mut lunar_month = diff + 11;

    if b11 - a11 > 365 {
        let leap_month_diff = get_leap_month_offset(a11, time_zone);
        if diff >= leap_month_diff {
            lunar_month = diff + 10;
            if diff == leap_month_diff {
                lunar_leap = true;
            }
        }
    }

    if lunar_month > 12 {
        lunar_month -= 12;
    }
    let final_year = if lunar_month >= 11 && diff < 4 {
        lunar_year - 1
    } else {
        lunar_year
    };

    LunarDate {
        day: lunar_day,
        month: lunar_month as u32,
        year: final_year,
        is_leap: lunar_leap,
    }
}

/// Chuyển đổi ngày Âm lịch sang Dương lịch Việt Nam
pub fn convert_lunar_to_solar(
    lunar_day: u32,
    lunar_month: u32,
    lunar_year: i32,
    lunar_leap: bool,
    time_zone: f64,
) -> Option<NaiveDate> {
    let (a11, b11) = if lunar_month < 11 {
        (
            get_lunar_month_11(lunar_year - 1, time_zone),
            get_lunar_month_11(lunar_year, time_zone),
        )
    } else {
        (
            get_lunar_month_11(lunar_year, time_zone),
            get_lunar_month_11(lunar_year + 1, time_zone),
        )
    };

    let k = (0.5 + (a11 as f64 - 2415021.076998695) / 29.530588853).floor() as i64;
    let mut off = lunar_month as i32 - 11;
    if off < 0 {
        off += 12;
    }

    if b11 - a11 > 365 {
        let leap_off = get_leap_month_offset(a11, time_zone);
        let mut leap_month = leap_off - 2;
        if leap_month < 0 {
            leap_month += 12;
        }
        if lunar_leap && lunar_month as i32 != leap_month {
            return None;
        } else if lunar_leap || off >= leap_off {
            off += 1;
        }
    } else if lunar_leap {
        return None;
    }

    let month_start = get_new_moon_day(k + off as i64, time_zone);
    let (d, m, y) = jd_to_date(month_start + lunar_day as i64 - 1);
    NaiveDate::from_ymd_opt(y, m, d)
}

/// Can Chi của năm Âm lịch (vd: 2026 -> "Bính Ngọ")
pub fn can_chi_year(lunar_year: i32) -> String {
    let can_idx = (lunar_year + 6).rem_euclid(10) as usize;
    let chi_idx = (lunar_year + 8).rem_euclid(12) as usize;
    format!("{} {}", CAN[can_idx], CHI[chi_idx])
}

/// Can Chi của tháng Âm lịch
pub fn can_chi_month(lunar_year: i32, lunar_month: u32) -> String {
    let can_idx = (lunar_year * 12 + lunar_month as i32 + 3).rem_euclid(10) as usize;
    let chi_idx = (lunar_month as i32 + 1).rem_euclid(12) as usize;
    format!("{} {}", CAN[can_idx], CHI[chi_idx])
}

/// Can Chi của ngày dựa theo ngày Dương lịch
pub fn can_chi_day(dd: u32, mm: u32, yy: i32) -> String {
    let jd = jd_from_date(dd, mm, yy);
    let can_idx = (jd + 9).rem_euclid(10) as usize;
    let chi_idx = (jd + 1).rem_euclid(12) as usize;
    format!("{} {}", CAN[can_idx], CHI[chi_idx])
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Datelike;

    #[test]
    fn test_vietnamese_tet_dates() {
        // Tết Giáp Thìn: 10/02/2024
        assert_eq!(
            convert_solar_to_lunar(10, 2, 2024, VIETNAM_TIMEZONE),
            LunarDate {
                day: 1,
                month: 1,
                year: 2024,
                is_leap: false
            }
        );
        // Tết Ất Tỵ: 29/01/2025
        assert_eq!(
            convert_solar_to_lunar(29, 1, 2025, VIETNAM_TIMEZONE),
            LunarDate {
                day: 1,
                month: 1,
                year: 2025,
                is_leap: false
            }
        );
        // Tết Bính Ngọ: 17/02/2026
        assert_eq!(
            convert_solar_to_lunar(17, 2, 2026, VIETNAM_TIMEZONE),
            LunarDate {
                day: 1,
                month: 1,
                year: 2026,
                is_leap: false
            }
        );
        // Tết Đinh Mùi: 06/02/2027
        assert_eq!(
            convert_solar_to_lunar(6, 2, 2027, VIETNAM_TIMEZONE),
            LunarDate {
                day: 1,
                month: 1,
                year: 2027,
                is_leap: false
            }
        );
    }

    #[test]
    fn test_leap_months_vietnam() {
        // Năm 2023 nhuận tháng 2 Âm lịch: 22/03/2023 = 01/02 nhuận 2023
        assert_eq!(
            convert_solar_to_lunar(22, 3, 2023, VIETNAM_TIMEZONE),
            LunarDate {
                day: 1,
                month: 2,
                year: 2023,
                is_leap: true
            }
        );
        // Năm 2025 nhuận tháng 6 Âm lịch: 25/07/2025 = 01/06 nhuận 2025
        assert_eq!(
            convert_solar_to_lunar(25, 7, 2025, VIETNAM_TIMEZONE),
            LunarDate {
                day: 1,
                month: 6,
                year: 2025,
                is_leap: true
            }
        );
    }

    #[test]
    fn test_roundtrip_solar_lunar_solar() {
        let mut date = NaiveDate::from_ymd_opt(2020, 1, 1).unwrap();
        let end = NaiveDate::from_ymd_opt(2030, 12, 31).unwrap();
        while date <= end {
            let lunar = convert_solar_to_lunar(
                date.day(),
                date.month(),
                date.year(),
                VIETNAM_TIMEZONE,
            );
            let back = convert_lunar_to_solar(
                lunar.day,
                lunar.month,
                lunar.year,
                lunar.is_leap,
                VIETNAM_TIMEZONE,
            )
            .expect("roundtrip date must exist");
            assert_eq!(back, date, "Mismatch on {date} -> {lunar:?}");
            date = date.succ_opt().unwrap();
        }
    }

    #[test]
    fn test_can_chi() {
        assert_eq!(can_chi_year(2024), "Giáp Thìn");
        assert_eq!(can_chi_year(2025), "Ất Tỵ");
        assert_eq!(can_chi_year(2026), "Bính Ngọ");
        assert_eq!(can_chi_month(2024, 1), "Bính Dần");
        // 10/02/2024 (Mùng 1 Tết Giáp Thìn) là ngày Giáp Thìn
        assert_eq!(can_chi_day(10, 2, 2024), "Giáp Thìn");
    }
}
