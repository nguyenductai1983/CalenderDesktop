use crate::lunar::{jd_from_date, LunarDate};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DayQuality {
    /// Ngày Hoàng Đạo / Tốt
    Good,
    /// Ngày Bình thường (ví dụ Hoàng Đạo nhưng gặp Nguyệt Kỵ / Tam Nương)
    Neutral,
    /// Ngày Hắc Đạo / Xấu
    Bad,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DayAlmanac {
    /// true = Ngày Hoàng Đạo, false = Ngày Hắc Đạo
    pub is_hoang_dao: bool,
    /// Tên sao trong 12 Thần Sát (vd: "Thanh Long", "Kim Quỹ", "Bạch Hổ"...)
    pub star_name: String,
    /// Đánh giá tổng hợp: good | neutral | bad
    pub quality: DayQuality,
    /// Nhãn ngắn hiển thị (vd: "Ngày Tốt · Hoàng Đạo", "Ngày Xấu · Hắc Đạo")
    pub quality_label: String,
    /// Tên Trực trong 12 Trực (vd: "Trực Thành", "Trực Khai"...)
    pub truc_name: String,
    /// Danh sách 6 khung Giờ Hoàng Đạo trong ngày (vd: "Tý (23-1h)")
    pub hoang_dao_hours: Vec<String>,
    /// Việc nên làm ngắn gọn
    pub should_do: String,
    /// Việc nên tránh ngắn gọn
    pub should_avoid: String,
    /// Ghi chú ngày kỵ dân gian nếu có (Nguyệt Kỵ, Tam Nương)
    pub special_warnings: Vec<String>,
}

const THAN_SAT: [(&str, bool); 12] = [
    ("Thanh Long", true),
    ("Minh Đường", true),
    ("Thiên Hình", false),
    ("Chu Tước", false),
    ("Kim Quỹ", true),
    ("Kim Đường", true),
    ("Bạch Hổ", false),
    ("Ngọc Đường", true),
    ("Thiên Lao", false),
    ("Nguyên Vũ", false),
    ("Tư Mệnh", true),
    ("Câu Trận", false),
];

/// 12 Trực: (Tên, Tốt hay không, Việc nên làm, Việc nên tránh)
const TWELVE_TRUC: [(&str, bool, &str, &str); 12] = [
    (
        "Trực Kiến",
        true,
        "Xuất hành, nhận chức, gặp gỡ đối tác, khởi đầu kế hoạch mới",
        "Động thổ, đào đất, cưới hỏi lớn",
    ),
    (
        "Trực Trừ",
        true,
        "Dọn dẹp, chữa bệnh, giải quyết tồn đọng, cắt bỏ việc cũ",
        "Khai trương lớn, ký kết vay mượn",
    ),
    (
        "Trực Mãn",
        true,
        "Khai trương, ký hợp đồng, nhập kho, mở rộng kinh doanh",
        "Kiện tụng, tranh chấp, nhậm chức",
    ),
    (
        "Trực Bình",
        true,
        "Giao dịch thường ngày, sửa chữa nhỏ, hòa giải, gặp mặt",
        "Khởi công lớn, đầu tư mạo hiểm",
    ),
    (
        "Trực Định",
        true,
        "Ký kết thỏa thuận, cưới hỏi, giao dịch, bàn chuyện lâu dài",
        "Kiện tụng, xuất hành xa gấp gáp",
    ),
    (
        "Trực Chấp",
        true,
        "Khởi tạo, xây dựng, tuyển dụng, lập kế hoạch tài chính",
        "Xuất kho lớn, di chuyển chỗ ở",
    ),
    (
        "Trực Phá",
        false,
        "Phá dỡ công trình cũ, thanh lý đồ cũ, chữa bệnh",
        "Khai trương, ký hợp đồng quan trọng, cưới hỏi",
    ),
    (
        "Trực Nguy",
        false,
        "Cúng lễ, cầu an, xử lý giấy tờ nội bộ, làm việc thận trọng",
        "Đi xa, leo cao, đầu tư lớn, khởi công",
    ),
    (
        "Trực Thành",
        true,
        "Khai trương, ký hợp đồng, giao dịch, cưới hỏi, xuất hành",
        "Kiện tụng, tranh chấp pháp lý",
    ),
    (
        "Trực Thu",
        true,
        "Thu hồi công nợ, nhập kho, chốt sổ, tổng kết doanh thu",
        "Khởi công lớn, mở rộng chi tiêu mới",
    ),
    (
        "Trực Khai",
        true,
        "Khai trương, ký kết, xuất hành, khởi đầu dự án mới, gặp khách",
        "Động thổ lớn, việc tang lễ",
    ),
    (
        "Trực Bế",
        false,
        "Sửa chữa nhỏ, kiểm kê, lưu trữ hồ sơ, nghỉ ngơi tĩnh dưỡng",
        "Khai trương, ký hợp đồng lớn, xuất hành xa",
    ),
];

const HOUR_LABELS: [&str; 12] = [
    "Tý (23-1h)",
    "Sửu (1-3h)",
    "Dần (3-5h)",
    "Mão (5-7h)",
    "Thìn (7-9h)",
    "Tỵ (9-11h)",
    "Ngọ (11-13h)",
    "Mùi (13-15h)",
    "Thân (15-17h)",
    "Dậu (17-19h)",
    "Tuất (19-21h)",
    "Hợi (21-23h)",
];

/// Bảng 6 giờ Hoàng Đạo theo cặp Địa Chi ngày:
/// 0: Tý/Ngọ, 1: Sửu/Mùi, 2: Dần/Thân, 3: Mão/Dậu, 4: Thìn/Tuất, 5: Tỵ/Hợi
const HOANG_DAO_HOURS_BY_CHI_MOD6: [[usize; 6]; 6] = [
    [0, 1, 3, 6, 8, 9],   // Tý, Ngọ
    [2, 3, 5, 8, 10, 11], // Sửu, Mùi
    [0, 1, 4, 5, 7, 10],  // Dần, Thân
    [0, 2, 3, 6, 7, 9],   // Mão, Dậu
    [2, 4, 5, 8, 9, 11],  // Thìn, Tuất
    [1, 4, 6, 7, 10, 11], // Tỵ, Hợi
];

/// Tính thông tin Ngày Tốt Xấu, Hoàng Đạo / Hắc Đạo, 12 Trực và Giờ Hoàng Đạo theo Lịch Vạn Niên Việt Nam
pub fn almanac_for_date(
    solar_day: u32,
    solar_month: u32,
    solar_year: i32,
    lunar: LunarDate,
) -> DayAlmanac {
    let jd = jd_from_date(solar_day, solar_month, solar_year);
    // Địa Chi của ngày: 0=Tý, 1=Sửu, ..., 11=Hợi
    let day_chi = (jd + 1).rem_euclid(12) as usize;

    // 1. Tính 12 Thần Sát (Hoàng Đạo / Hắc Đạo) theo tháng Âm lịch
    let start_chi = (((lunar.month.saturating_sub(1)) % 6) * 2) as usize;
    let star_idx = (day_chi + 12 - start_chi) % 12;
    let (star_name, is_hoang_dao) = THAN_SAT[star_idx];

    // 2. Tính 12 Trực (tháng 1 Âm lịch = tháng Dần = chi 2)
    let month_chi = ((lunar.month + 1) % 12) as usize;
    let truc_idx = (day_chi + 12 - month_chi) % 12;
    let (truc_name, truc_good, should_do, should_avoid) = TWELVE_TRUC[truc_idx];

    // 3. Tính 6 Giờ Hoàng Đạo trong ngày
    let hours_indices = HOANG_DAO_HOURS_BY_CHI_MOD6[day_chi % 6];
    let hoang_dao_hours = hours_indices
        .iter()
        .map(|&idx| HOUR_LABELS[idx].to_string())
        .collect();

    // 4. Kiểm tra ngày kỵ dân gian (Nguyệt Kỵ: 5, 14, 23 ÂL; Tam Nương: 3, 7, 13, 18, 22, 27 ÂL)
    let mut special_warnings = Vec::new();
    if matches!(lunar.day, 5 | 14 | 23) {
        special_warnings.push("Ngày Nguyệt Kỵ (mùng 5, 14, 23 ÂL)".to_string());
    }
    if matches!(lunar.day, 3 | 7 | 13 | 18 | 22 | 27) {
        special_warnings.push("Ngày Tam Nương".to_string());
    }

    // 5. Tổng hợp đánh giá Ngày Tốt / Bình thường / Ngày Xấu
    let has_warning = !special_warnings.is_empty();
    let (quality, quality_label) = if is_hoang_dao && truc_good && !has_warning {
        (DayQuality::Good, format!("Ngày Tốt · Hoàng Đạo ({star_name})"))
    } else if is_hoang_dao {
        (
            DayQuality::Neutral,
            format!("Hoàng Đạo ({star_name}) · Bình hòa"),
        )
    } else if !truc_good || has_warning {
        (DayQuality::Bad, format!("Ngày Xấu · Hắc Đạo ({star_name})"))
    } else {
        (DayQuality::Neutral, format!("Hắc Đạo ({star_name}) · Bình thường"))
    };

    DayAlmanac {
        is_hoang_dao,
        star_name: star_name.to_string(),
        quality,
        quality_label,
        truc_name: truc_name.to_string(),
        hoang_dao_hours,
        should_do: should_do.to_string(),
        should_avoid: should_avoid.to_string(),
        special_warnings,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lunar::{convert_solar_to_lunar, VIETNAM_TIMEZONE};

    #[test]
    fn test_hoang_dao_month_1_vietnam() {
        // 10/02/2024 là Mùng 1 Tết Giáp Thìn -> ngày Giáp Thìn (chi = Thìn = 4), tháng 1 Âm lịch
        // Tháng 1 khởi Thanh Long tại Tý (0) -> Thìn (4) là Kim Quỹ (Hoàng Đạo)
        let lunar = convert_solar_to_lunar(10, 2, 2024, VIETNAM_TIMEZONE);
        let alm = almanac_for_date(10, 2, 2024, lunar);
        assert!(alm.is_hoang_dao);
        assert_eq!(alm.star_name, "Kim Quỹ");
        assert_eq!(alm.hoang_dao_hours.len(), 6);
        assert_eq!(alm.hoang_dao_hours[0], "Dần (3-5h)");
        assert_eq!(alm.truc_name, "Trực Mãn");
        assert_eq!(alm.quality, DayQuality::Good);
    }

    #[test]
    fn test_tam_nuong_and_nguyet_ky_warnings() {
        // Mùng 5 Tết 2024: 14/02/2024 -> ngày Nguyệt Kỵ
        let l5 = convert_solar_to_lunar(14, 2, 2024, VIETNAM_TIMEZONE);
        let a5 = almanac_for_date(14, 2, 2024, l5);
        assert!(a5.special_warnings.iter().any(|w| w.contains("Nguyệt Kỵ")));

        // Mùng 3 Tết 2024: 12/02/2024 -> ngày Tam Nương
        let l3 = convert_solar_to_lunar(12, 2, 2024, VIETNAM_TIMEZONE);
        let a3 = almanac_for_date(12, 2, 2024, l3);
        assert!(a3.special_warnings.iter().any(|w| w.contains("Tam Nương")));
    }
}
