use crate::lunar::{convert_solar_to_lunar, LunarDate, VIETNAM_TIMEZONE};
use chrono::{Datelike, NaiveDate};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HolidayKind {
    PublicHoliday,
    Company,
    Traditional,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Holiday {
    pub name: String,
    pub kind: HolidayKind,
    pub is_lunar: bool,
}

/// Quy tắc ngày lễ linh hoạt đọc từ tệp JSON trên GitHub (hoặc nội bộ):
/// Hỗ trợ 3 kiểu:
/// 1. Ngày cụ thể theo năm (`solar_date = "2026-09-01"`) — dùng cho nghỉ bù, hoán đổi, sự kiện riêng năm đó.
/// 2. Lặp hằng năm theo Dương lịch (`solar_month` + `solar_day`).
/// 3. Lặp hằng năm theo Âm lịch (`lunar_month` + `lunar_day`, tùy chọn `is_leap_month`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RemoteHolidayRule {
    pub name: String,
    #[serde(default = "default_public_kind")]
    pub kind: HolidayKind,
    #[serde(default)]
    pub solar_date: Option<String>,
    #[serde(default)]
    pub solar_month: Option<u32>,
    #[serde(default)]
    pub solar_day: Option<u32>,
    #[serde(default)]
    pub lunar_month: Option<u32>,
    #[serde(default)]
    pub lunar_day: Option<u32>,
    #[serde(default)]
    pub is_leap_month: bool,
}

fn default_public_kind() -> HolidayKind {
    HolidayKind::PublicHoliday
}

impl RemoteHolidayRule {
    pub fn is_valid(&self) -> bool {
        if self.name.trim().is_empty() {
            return false;
        }
        let has_exact = self
            .solar_date
            .as_deref()
            .and_then(|s| NaiveDate::parse_from_str(s, "%Y-%m-%d").ok())
            .is_some();
        let has_solar_recurring = matches!(
            (self.solar_month, self.solar_day),
            (Some(m), Some(d)) if (1..=12).contains(&m) && (1..=31).contains(&d)
        );
        let has_lunar_recurring = matches!(
            (self.lunar_month, self.lunar_day),
            (Some(m), Some(d)) if (1..=12).contains(&m) && (1..=30).contains(&d)
        );
        has_exact || has_solar_recurring || has_lunar_recurring
    }

    pub fn matches(
        &self,
        solar_date_str: &str,
        solar_day: u32,
        solar_month: u32,
        lunar: LunarDate,
    ) -> Option<Holiday> {
        if let Some(exact) = &self.solar_date {
            if exact == solar_date_str {
                return Some(Holiday {
                    name: self.name.trim().to_string(),
                    kind: self.kind,
                    is_lunar: false,
                });
            }
        }

        if let (Some(sm), Some(sd)) = (self.solar_month, self.solar_day) {
            if sm == solar_month && sd == solar_day {
                return Some(Holiday {
                    name: self.name.trim().to_string(),
                    kind: self.kind,
                    is_lunar: false,
                });
            }
        }

        if let (Some(lm), Some(ld)) = (self.lunar_month, self.lunar_day) {
            if lm == lunar.month && ld == lunar.day && self.is_leap_month == lunar.is_leap {
                return Some(Holiday {
                    name: self.name.trim().to_string(),
                    kind: self.kind,
                    is_lunar: true,
                });
            }
        }

        None
    }
}

/// Cấu trúc tệp `holidays.json` đồng bộ từ GitHub
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RemoteHolidayFeed {
    #[serde(default = "default_feed_version")]
    pub version: u32,
    #[serde(default)]
    pub updated_at: Option<String>,
    #[serde(default)]
    pub source_name: Option<String>,
    /// Nếu `true`: thay thế hoàn toàn bộ lễ mặc định. Mặc định `false` (gộp thêm vào bộ lễ chuẩn VN).
    #[serde(default)]
    pub replace_defaults: bool,
    #[serde(default)]
    pub holidays: Vec<RemoteHolidayRule>,
}

fn default_feed_version() -> u32 {
    1
}

/// Tự động chuyển đổi link GitHub dạng trang xem (`github.com/<user>/<repo>/blob/<branch>/<path>`)
/// sang link raw (`raw.githubusercontent.com/<user>/<repo>/<branch>/<path>`) để tải trực tiếp JSON.
pub fn normalize_github_raw_url(raw_input: &str) -> String {
    let trimmed = raw_input.trim();
    if let Some(rest) = trimmed
        .strip_prefix("https://github.com/")
        .or_else(|| trimmed.strip_prefix("http://github.com/"))
    {
        let parts: Vec<&str> = rest.splitn(5, '/').collect();
        if parts.len() == 5 && parts[2] == "blob" {
            return format!(
                "https://raw.githubusercontent.com/{}/{}/{}/{}",
                parts[0], parts[1], parts[3], parts[4]
            );
        }
    }
    trimmed.to_string()
}

/// Kiểm tra xem một ngày Dương lịch có phải là Đêm Giao thừa (29 hoặc 30 tháng Chạp - ngày cuối năm Âm lịch) hay không
fn is_lunar_new_years_eve(solar_day: u32, solar_month: u32, solar_year: i32) -> bool {
    let Some(date) = NaiveDate::from_ymd_opt(solar_year, solar_month, solar_day) else {
        return false;
    };
    let Some(next) = date.succ_opt() else {
        return false;
    };
    let next_lunar = convert_solar_to_lunar(next.day(), next.month(), next.year(), VIETNAM_TIMEZONE);
    next_lunar.month == 1 && next_lunar.day == 1 && !next_lunar.is_leap
}

/// Trả về danh sách ngày nghỉ lễ quốc gia & ngày lễ văn hóa/truyền thống mặc định Việt Nam (100% offline)
pub fn holidays_for_date(
    solar_day: u32,
    solar_month: u32,
    solar_year: i32,
    lunar: LunarDate,
) -> Vec<Holiday> {
    let mut list = Vec::new();

    match (solar_month, solar_day) {
        (1, 1) => list.push(Holiday {
            name: "Tết Dương lịch".into(),
            kind: HolidayKind::PublicHoliday,
            is_lunar: false,
        }),
        (2, 14) => list.push(Holiday {
            name: "Lễ Tình nhân (Valentine)".into(),
            kind: HolidayKind::Traditional,
            is_lunar: false,
        }),
        (2, 27) => list.push(Holiday {
            name: "Ngày Thầy thuốc Việt Nam".into(),
            kind: HolidayKind::Traditional,
            is_lunar: false,
        }),
        (3, 8) => list.push(Holiday {
            name: "Quốc tế Phụ nữ 8/3".into(),
            kind: HolidayKind::Traditional,
            is_lunar: false,
        }),
        (4, 30) => list.push(Holiday {
            name: "Ngày Giải phóng miền Nam 30/4".into(),
            kind: HolidayKind::PublicHoliday,
            is_lunar: false,
        }),
        (5, 1) => list.push(Holiday {
            name: "Quốc tế Lao động 1/5".into(),
            kind: HolidayKind::PublicHoliday,
            is_lunar: false,
        }),
        (6, 1) => list.push(Holiday {
            name: "Quốc tế Thiếu nhi 1/6".into(),
            kind: HolidayKind::Traditional,
            is_lunar: false,
        }),
        (6, 28) => list.push(Holiday {
            name: "Ngày Gia đình Việt Nam".into(),
            kind: HolidayKind::Traditional,
            is_lunar: false,
        }),
        (7, 27) => list.push(Holiday {
            name: "Ngày Thương binh - Liệt sĩ".into(),
            kind: HolidayKind::Traditional,
            is_lunar: false,
        }),
        (9, 2) => list.push(Holiday {
            name: "Quốc khánh Việt Nam 2/9".into(),
            kind: HolidayKind::PublicHoliday,
            is_lunar: false,
        }),
        (10, 13) => list.push(Holiday {
            name: "Ngày Doanh nhân Việt Nam".into(),
            kind: HolidayKind::Traditional,
            is_lunar: false,
        }),
        (10, 20) => list.push(Holiday {
            name: "Ngày Phụ nữ Việt Nam 20/10".into(),
            kind: HolidayKind::Traditional,
            is_lunar: false,
        }),
        (11, 20) => list.push(Holiday {
            name: "Ngày Nhà giáo Việt Nam 20/11".into(),
            kind: HolidayKind::Traditional,
            is_lunar: false,
        }),
        (11, 24) => list.push(Holiday {
            name: "Ngày Văn hóa Việt Nam 24/11".into(),
            kind: HolidayKind::PublicHoliday,
            is_lunar: false,
        }),
        (12, 22) => list.push(Holiday {
            name: "Ngày Thành lập QĐND Việt Nam".into(),
            kind: HolidayKind::Traditional,
            is_lunar: false,
        }),
        (12, 24) => list.push(Holiday {
            name: "Lễ Giáng sinh (Noel)".into(),
            kind: HolidayKind::Traditional,
            is_lunar: false,
        }),
        _ => {}
    }

    if is_lunar_new_years_eve(solar_day, solar_month, solar_year) {
        list.push(Holiday {
            name: format!("Giao thừa ({} Tết)", lunar.day),
            kind: HolidayKind::PublicHoliday,
            is_lunar: true,
        });
    }

    if !lunar.is_leap {
        match (lunar.month, lunar.day) {
            (1, 1) => list.push(Holiday {
                name: "Mùng 1 Tết Nguyên Đán".into(),
                kind: HolidayKind::PublicHoliday,
                is_lunar: true,
            }),
            (1, 2) => list.push(Holiday {
                name: "Mùng 2 Tết Nguyên Đán".into(),
                kind: HolidayKind::PublicHoliday,
                is_lunar: true,
            }),
            (1, 3) => list.push(Holiday {
                name: "Mùng 3 Tết Nguyên Đán".into(),
                kind: HolidayKind::PublicHoliday,
                is_lunar: true,
            }),
            (1, 4) => list.push(Holiday {
                name: "Mùng 4 Tết Nguyên Đán".into(),
                kind: HolidayKind::PublicHoliday,
                is_lunar: true,
            }),
            (1, 15) => list.push(Holiday {
                name: "Tết Nguyên Tiêu (Rằm tháng Giêng)".into(),
                kind: HolidayKind::Traditional,
                is_lunar: true,
            }),
            (3, 3) => list.push(Holiday {
                name: "Tết Hàn Thực".into(),
                kind: HolidayKind::Traditional,
                is_lunar: true,
            }),
            (3, 10) => list.push(Holiday {
                name: "Giỗ Tổ Hùng Vương".into(),
                kind: HolidayKind::PublicHoliday,
                is_lunar: true,
            }),
            (4, 15) => list.push(Holiday {
                name: "Lễ Phật Đản".into(),
                kind: HolidayKind::Traditional,
                is_lunar: true,
            }),
            (5, 5) => list.push(Holiday {
                name: "Tết Đoan Ngọ".into(),
                kind: HolidayKind::Traditional,
                is_lunar: true,
            }),
            (7, 15) => list.push(Holiday {
                name: "Lễ Vu Lan (Rằm tháng 7)".into(),
                kind: HolidayKind::Traditional,
                is_lunar: true,
            }),
            (8, 15) => list.push(Holiday {
                name: "Tết Trung Thu".into(),
                kind: HolidayKind::Traditional,
                is_lunar: true,
            }),
            (12, 23) => list.push(Holiday {
                name: "Ông Công Ông Táo".into(),
                kind: HolidayKind::Traditional,
                is_lunar: true,
            }),
            _ => {}
        }
    }

    list
}

/// Gộp danh sách ngày lễ mặc định offline với dữ liệu đồng bộ từ GitHub (Hybrid)
pub fn merge_holidays_for_date(
    solar_day: u32,
    solar_month: u32,
    solar_year: i32,
    lunar: LunarDate,
    remote: Option<&RemoteHolidayFeed>,
) -> Vec<Holiday> {
    let mut list = match remote {
        Some(feed) if feed.replace_defaults => Vec::new(),
        _ => holidays_for_date(solar_day, solar_month, solar_year, lunar),
    };

    if let Some(feed) = remote {
        let solar_date_str = format!("{solar_year:04}-{solar_month:02}-{solar_day:02}");
        for rule in &feed.holidays {
            if let Some(h) = rule.matches(&solar_date_str, solar_day, solar_month, lunar) {
                if let Some(existing) = list
                    .iter_mut()
                    .find(|x| x.name.eq_ignore_ascii_case(&h.name))
                {
                    *existing = h;
                } else {
                    list.push(h);
                }
            }
        }
    }

    list
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tet_five_days_and_eve() {
        // 5 ngày nghỉ Tết Nguyên Đán chuẩn: Giao thừa (29 hoặc 30 Tết) + Mùng 1..Mùng 4
        // Năm 2026: 16/02/2026 là Giao thừa (29 Tết), 17..20/02/2026 là Mùng 1..Mùng 4
        let eve_lunar = convert_solar_to_lunar(16, 2, 2026, VIETNAM_TIMEZONE);
        let eve_holidays = holidays_for_date(16, 2, 2026, eve_lunar);
        assert!(eve_holidays
            .iter()
            .any(|h| h.kind == HolidayKind::PublicHoliday && h.name == "Giao thừa (29 Tết)"));

        for (offset, expected_day) in (0..4u32).zip(1..=4u32) {
            let solar_day = 17 + offset;
            let lunar = convert_solar_to_lunar(solar_day, 2, 2026, VIETNAM_TIMEZONE);
            let list = holidays_for_date(solar_day, 2, 2026, lunar);
            assert!(
                list.iter().any(|h| {
                    h.kind == HolidayKind::PublicHoliday
                        && h.name == format!("Mùng {expected_day} Tết Nguyên Đán")
                }),
                "Thiếu Mùng {expected_day} Tết ngày {solar_day}/02/2026: {list:?}"
            );
        }

        // Ngày 21/02/2026 là Mùng 5 Tết -> không còn là ngày nghỉ lễ mặc định
        let day5_lunar = convert_solar_to_lunar(21, 2, 2026, VIETNAM_TIMEZONE);
        let day5_holidays = holidays_for_date(21, 2, 2026, day5_lunar);
        assert!(day5_holidays
            .iter()
            .all(|h| h.kind != HolidayKind::PublicHoliday));
    }

    #[test]
    fn test_vietnam_culture_day_nov_24() {
        let lunar = convert_solar_to_lunar(24, 11, 2026, VIETNAM_TIMEZONE);
        let list = holidays_for_date(24, 11, 2026, lunar);
        assert!(list.iter().any(|h| {
            h.kind == HolidayKind::PublicHoliday && h.name == "Ngày Văn hóa Việt Nam 24/11"
        }));
    }

    #[test]
    fn test_normalize_github_raw_url() {
        assert_eq!(
            normalize_github_raw_url(
                "https://github.com/myorg/calender/blob/main/data/holidays.json"
            ),
            "https://raw.githubusercontent.com/myorg/calender/main/data/holidays.json"
        );
        assert_eq!(
            normalize_github_raw_url(
                "https://raw.githubusercontent.com/myorg/calender/main/data/holidays.json"
            ),
            "https://raw.githubusercontent.com/myorg/calender/main/data/holidays.json"
        );
    }

    #[test]
    fn test_merge_remote_holiday_feed() {
        let feed: RemoteHolidayFeed = serde_json::from_str(
            r#"{
                "version": 1,
                "replace_defaults": false,
                "holidays": [
                    { "name": "Nghỉ liền kề Quốc khánh", "solar_date": "2026-09-01", "kind": "public_holiday" },
                    { "name": "Ngày thành lập Công ty", "solar_month": 8, "solar_day": 15, "kind": "company" },
                    { "name": "Khai xuân đầu năm", "lunar_month": 1, "lunar_day": 6, "kind": "company" }
                ]
            }"#,
        )
        .unwrap();

        let l1 = convert_solar_to_lunar(1, 9, 2026, VIETNAM_TIMEZONE);
        let h1 = merge_holidays_for_date(1, 9, 2026, l1, Some(&feed));
        assert!(h1.iter().any(|h| h.name == "Nghỉ liền kề Quốc khánh"));

        let l2 = convert_solar_to_lunar(15, 8, 2026, VIETNAM_TIMEZONE);
        let h2 = merge_holidays_for_date(15, 8, 2026, l2, Some(&feed));
        assert!(h2
            .iter()
            .any(|h| h.name == "Ngày thành lập Công ty" && h.kind == HolidayKind::Company));

        // 22/02/2026 là Mùng 6 Tết Bính Ngọ
        let l3 = convert_solar_to_lunar(22, 2, 2026, VIETNAM_TIMEZONE);
        let h3 = merge_holidays_for_date(22, 2, 2026, l3, Some(&feed));
        assert!(h3.iter().any(|h| h.name == "Khai xuân đầu năm"));
    }
}
