use calendar_core::{DueReminder, Note};
use chrono::Local;
use serde::Serialize;
use tauri::{AppHandle, Emitter, LogicalSize, Manager, PhysicalPosition, WebviewUrl, WebviewWindowBuilder};

pub const REMINDER_WINDOW_LABEL: &str = "reminder-popup";

#[derive(Debug, Clone, Serialize)]
pub struct ReminderPopupPayload {
    pub reminders: Vec<DueReminder>,
    pub theme: String,
    pub sound_enabled: bool,
    pub is_test: bool,
    pub low_ram_mode: bool,
}

/// Tạo chữ ký đại diện cho danh sách nhắc nhở hiện hành để tránh phát chuông lặp lại mỗi 20 giây
pub fn build_signature(reminders: &[DueReminder]) -> String {
    reminders
        .iter()
        .map(|r| format!("{}:{}:{}", r.note.id, r.occurrence_date, r.effective_time))
        .collect::<Vec<_>>()
        .join("|")
}

/// Tạo một nhắc nhở mẫu để người dùng bấm "Thử thông báo" kiểm tra giao diện & âm thanh
pub fn build_sample_test_reminder() -> DueReminder {
    let now = Local::now();
    let today_str = now.date_naive().format("%Y-%m-%d").to_string();
    let time_str = now.format("%H:%M").to_string();
    DueReminder {
        note: Note {
            id: -1,
            title: "Thử nghiệm thông báo nhắc nhở Lịch Việt".to_string(),
            content: "Khi đến ngày hoặc đúng giờ có ghi chú, hộp nhắc nhở này sẽ tự nổi gọn ở góc màn hình mà không làm gián đoạn công việc.".to_string(),
            solar_date: today_str.clone(),
            is_lunar_recurring: false,
            lunar_day: None,
            lunar_month: None,
            is_leap_month: false,
            color_tag: "blue".to_string(),
            is_pinned: true,
            reminder_enabled: true,
            reminder_time: Some(time_str.clone()),
            remind_before_days: 0,
            is_done: false,
            created_at: now.to_rfc3339(),
            updated_at: now.to_rfc3339(),
        },
        occurrence_date: today_str,
        days_until: 0,
        lunar_label: "Hôm nay".to_string(),
        effective_time: time_str,
    }
}

fn calc_popup_height(count: usize) -> f64 {
    let n = count.max(1) as f64;
    (84.0 + n * 124.0).clamp(210.0, 470.0)
}

fn position_bottom_right(app: &AppHandle, width_logical: f64, height_logical: f64) -> Option<PhysicalPosition<i32>> {
    let monitor = app
        .get_webview_window("main")
        .and_then(|w| w.current_monitor().ok().flatten())
        .or_else(|| app.primary_monitor().ok().flatten())?;

    let scale = monitor.scale_factor().max(1.0);
    let m_pos = monitor.position();
    let m_size = monitor.size();

    let w_phys = (width_logical * scale).round() as i32;
    let h_phys = (height_logical * scale).round() as i32;
    let margin_right = (16.0 * scale).round() as i32;
    let margin_bottom = (58.0 * scale).round() as i32;

    let x = m_pos.x + (m_size.width as i32 - w_phys - margin_right).max(12);
    let y = m_pos.y + (m_size.height as i32 - h_phys - margin_bottom).max(12);
    Some(PhysicalPosition::new(x, y))
}

/// Mở mới hoặc cập nhật cửa sổ Popup nhắc nhở gọn ở góc dưới bên phải màn hình.
/// Lưu ý: Luôn gọi từ luồng nền (không gọi trực tiếp trong sync Tauri command) để tránh deadlock WebView2 trên Windows.
pub fn show_or_update_popup(app: &AppHandle, payload: &ReminderPopupPayload, browser_args: &str) {
    if payload.reminders.is_empty() {
        close_popup(app);
        return;
    }

    let width = 384.0;
    let height = calc_popup_height(payload.reminders.len());

    if let Some(win) = app.get_webview_window(REMINDER_WINDOW_LABEL) {
        let _ = win.set_size(LogicalSize::new(width, height));
        if let Some(pos) = position_bottom_right(app, width, height) {
            let _ = win.set_position(pos);
        }
        let _ = win.emit("reminder-data", payload);
        return;
    }

    let builder = WebviewWindowBuilder::new(
        app,
        REMINDER_WINDOW_LABEL,
        WebviewUrl::App("reminder.html".into()),
    )
    .title("Nhắc nhở Lịch Việt")
    .inner_size(width, height)
    .decorations(false)
    .transparent(!payload.low_ram_mode)
    .shadow(false)
    .resizable(false)
    .always_on_top(true)
    .skip_taskbar(true)
    .focused(false)
    .visible(false)
    .additional_browser_args(browser_args);

    if let Ok(win) = builder.build() {
        if let Some(pos) = position_bottom_right(app, width, height) {
            let _ = win.set_position(pos);
        }
        let _ = win.show();
        let _ = win.emit("reminder-data", payload);
    }
}

/// Đóng hoàn toàn cửa sổ Popup để giải phóng RAM khi không còn nhắc nhở nào
pub fn close_popup(app: &AppHandle) {
    if let Some(win) = app.get_webview_window(REMINDER_WINDOW_LABEL) {
        let _ = win.close();
        std::thread::spawn(|| {
            std::thread::sleep(std::time::Duration::from_millis(400));
            crate::platform::trim_process_memory_tree();
        });
    }
}
