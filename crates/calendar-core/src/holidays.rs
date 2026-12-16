use crate::lunar::LunarDate;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HolidayKind {
    PublicHoliday,
    Traditional,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Holiday {
    pub name: String,
    pub kind: HolidayKind,
    pub is_lunar: bool,
}

/// Trả về danh sách ngày lễ Dương lịch & Âm lịch Việt Nam của một ngày bất kỳ
pub fn holidays_for_date(solar_day: u32, solar_month: u32, lunar: LunarDate) -> Vec<Holiday> {
    let mut list = Vec::new();

    // Ngày lễ Dương lịch Việt Nam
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
        (3, 8) => list.push(Holiday {
            name: "Quốc tế Phụ nữ 8/3".into(),
            kind: HolidayKind::Traditional,
            is_lunar: false,
        }),
        (4, 30) => list.push(Holiday {
            name: "Ngày Giải phóng miền Nam".into(),
            kind: HolidayKind::PublicHoliday,
            is_lunar: false,
        }),
        (5, 1) => list.push(Holiday {
            name: "Quốc tế Lao động 1/5".into(),
            kind: HolidayKind::PublicHoliday,
            is_lunar: false,
        }),
        (6, 1) => list.push(Holiday {
            name: "Quốc tế Thiếu nhi".into(),
            kind: HolidayKind::Traditional,
            is_lunar: false,
        }),
        (9, 2) => list.push(Holiday {
            name: "Quốc khánh Việt Nam 2/9".into(),
            kind: HolidayKind::PublicHoliday,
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
        (12, 24) => list.push(Holiday {
            name: "Lễ Giáng sinh (Noel)".into(),
            kind: HolidayKind::Traditional,
            is_lunar: false,
        }),
        _ => {}
    }

    // Ngày lễ Âm lịch Việt Nam (không áp dụng cho tháng nhuận)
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
