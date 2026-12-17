use tauri::image::Image;

const ICON_SIZE: u32 = 64;

/// Bảng bitmap 5x7 nét đậm chuẩn, đọc rõ ngay cả khi Windows thu nhỏ xuống 16x16 ở System Tray
const DIGITS_5X7: [[u8; 7]; 10] = [
    // 0
    [
        0b01110,
        0b11011,
        0b11011,
        0b11011,
        0b11011,
        0b11011,
        0b01110,
    ],
    // 1
    [
        0b00110,
        0b01110,
        0b11110,
        0b00110,
        0b00110,
        0b00110,
        0b11111,
    ],
    // 2
    [
        0b01110,
        0b11011,
        0b00011,
        0b00110,
        0b01100,
        0b11000,
        0b11111,
    ],
    // 3
    [
        0b11110,
        0b00011,
        0b00011,
        0b01110,
        0b00011,
        0b00011,
        0b11110,
    ],
    // 4
    [
        0b00110,
        0b01110,
        0b11010,
        0b11010,
        0b11111,
        0b00010,
        0b00010,
    ],
    // 5
    [
        0b11111,
        0b11000,
        0b11110,
        0b00011,
        0b00011,
        0b11011,
        0b01110,
    ],
    // 6
    [
        0b01110,
        0b11000,
        0b11110,
        0b11011,
        0b11011,
        0b11011,
        0b01110,
    ],
    // 7
    [
        0b11111,
        0b00011,
        0b00110,
        0b01100,
        0b01100,
        0b01100,
        0b01100,
    ],
    // 8
    [
        0b01110,
        0b11011,
        0b11011,
        0b01110,
        0b11011,
        0b11011,
        0b01110,
    ],
    // 9
    [
        0b01110,
        0b11011,
        0b11011,
        0b01111,
        0b00011,
        0b00011,
        0b01110,
    ],
];

fn set_pixel(buf: &mut [u8], x: u32, y: u32, rgba: [u8; 4]) {
    if x >= ICON_SIZE || y >= ICON_SIZE {
        return;
    }
    let idx = ((y * ICON_SIZE + x) * 4) as usize;
    buf[idx..idx + 4].copy_from_slice(&rgba);
}

fn draw_digit(buf: &mut [u8], digit: usize, start_x: u32, start_y: u32, scale: u32, color: [u8; 4]) {
    let rows = DIGITS_5X7[digit.min(9)];
    for (row_idx, &bits) in rows.iter().enumerate() {
        for col_idx in 0..5u32 {
            let bit_on = (bits >> (4 - col_idx)) & 1 == 1;
            if bit_on {
                let px = start_x + col_idx * scale;
                let py = start_y + (row_idx as u32) * scale;
                for dy in 0..scale {
                    for dx in 0..scale {
                        set_pixel(buf, px + dx, py + dy, color);
                    }
                }
            }
        }
    }
}

/// Tạo dữ liệu ảnh RGBA 64x64 hình tờ lịch Việt Nam hiển thị đúng số ngày (1..=31)
pub fn render_day_icon_rgba(day: u32) -> Vec<u8> {
    let day = day.clamp(1, 31);
    let mut buf = vec![0u8; (ICON_SIZE * ICON_SIZE * 4) as usize];
    let size_f = ICON_SIZE as f32;
    let radius = 11.5f32;
    let header_h = 19u32;

    for y in 0..ICON_SIZE {
        for x in 0..ICON_SIZE {
            let xf = x as f32 + 0.5;
            let yf = y as f32 + 0.5;

            // Tính khoảng cách bo góc tròn để khử răng cưa mượt
            let dx = (radius - xf).max(xf - (size_f - radius)).max(0.0);
            let dy = (radius - yf).max(yf - (size_f - radius)).max(0.0);
            let dist = (dx * dx + dy * dy).sqrt();
            if dist > radius + 0.5 {
                continue;
            }

            let alpha_edge = if dist > radius - 0.8 {
                (((radius + 0.5 - dist) / 1.3).clamp(0.0, 1.0) * 255.0) as u8
            } else {
                255
            };

            let is_outer_border = dist > radius - 1.8
                || x <= 1
                || x >= ICON_SIZE - 2
                || y <= 1
                || y >= ICON_SIZE - 2;

            let (r, g, b) = if y < header_h {
                // Dải đầu tờ lịch đỏ son Việt Nam chuyển sắc nhẹ
                let t = y as f32 / header_h as f32;
                let r = (232.0 - t * 32.0) as u8;
                let g = (44.0 - t * 14.0) as u8;
                let b = (44.0 - t * 14.0) as u8;
                (r, g, b)
            } else if is_outer_border {
                // Viền xám mảnh giúp tờ lịch nền trắng vẫn nổi rõ trên Taskbar Windows sáng
                (148, 163, 184)
            } else if y == header_h {
                (185, 28, 28)
            } else {
                // Thân tờ lịch trắng sáng tinh tế
                let t = (y - header_h) as f32 / (ICON_SIZE - header_h) as f32;
                let shade = (255.0 - t * 9.0) as u8;
                (shade, shade, (255.0 - t * 4.0) as u8)
            };

            set_pixel(&mut buf, x, y, [r, g, b, alpha_edge]);
        }
    }

    // Vẽ 2 lỗ khuy lịch vàng kem tinh tế trên phần đầu đỏ
    for &(cx, cy) in &[(18.5f32, 9.5f32), (45.5f32, 9.5f32)] {
        for y in 5..15 {
            for x in 13..51 {
                let d2 = (x as f32 + 0.5 - cx).powi(2) + (y as f32 + 0.5 - cy).powi(2);
                if d2 <= 3.1 * 3.1 {
                    set_pixel(&mut buf, x, y, [254, 243, 199, 255]);
                }
            }
        }
    }

    // Vẽ số ngày đậm sắc nét chính giữa phần thân trắng (y = 20..62)
    let ink = [15, 23, 42, 255]; // Slate 900 đậm sắc nét
    if day < 10 {
        let scale = 5;
        let digit_w = 5 * scale;
        let digit_h = 7 * scale;
        let start_x = (ICON_SIZE - digit_w) / 2;
        let start_y = header_h + 1 + (ICON_SIZE - header_h - 3 - digit_h) / 2;
        draw_digit(&mut buf, day as usize, start_x, start_y, scale, ink);
    } else {
        let scale = 4;
        let digit_w = 5 * scale;
        let digit_h = 7 * scale;
        let gap = 4;
        let total_w = digit_w * 2 + gap;
        let start_x = (ICON_SIZE - total_w) / 2;
        let start_y = header_h + 1 + (ICON_SIZE - header_h - 3 - digit_h) / 2;
        let tens = (day / 10) as usize;
        let ones = (day % 10) as usize;
        draw_digit(&mut buf, tens, start_x, start_y, scale, ink);
        draw_digit(&mut buf, ones, start_x + digit_w + gap, start_y, scale, ink);
    }

    buf
}

/// Trả về `tauri::image::Image` sẵn sàng gán cho Window Taskbar & System Tray
pub fn build_day_icon(day: u32) -> Image<'static> {
    Image::new_owned(render_day_icon_rgba(day), ICON_SIZE, ICON_SIZE)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_render_all_days_1_to_31() {
        for d in 1..=31 {
            let rgba = render_day_icon_rgba(d);
            assert_eq!(rgba.len(), (ICON_SIZE * ICON_SIZE * 4) as usize);
            // Góc ngoài cùng (0,0) phải trong suốt do bo góc
            assert_eq!(rgba[3], 0);
            // Phải có điểm mực số màu tối (#0f172a) trên thân lịch
            let dark_pixels = rgba
                .chunks_exact(4)
                .filter(|p| p[0] == 15 && p[1] == 23 && p[2] == 42 && p[3] == 255)
                .count();
            assert!(dark_pixels > 100, "Day {d} should have visible digit ink pixels");
        }
    }
}
