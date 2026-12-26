#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod day_icon;
mod platform;
mod reminder;
mod updater;

use calendar_core::models::build_calendar_day_with_feed;
use calendar_core::{
    convert_solar_to_lunar, normalize_github_raw_url, CalendarDay, MonthGrid, Note, NoteDraft,
    NoteFilter, NoteSummary, NoteUpdate, ReminderSettings, VIETNAM_TIMEZONE,
};
use calendar_storage::{HolidaySyncStatus, NoteStore};
use chrono::{Datelike, Local, NaiveDate};
use serde::Serialize;
use std::fs;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::time::Duration;
use tauri::menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{
    AppHandle, Emitter, LogicalSize, Manager, PhysicalPosition, PhysicalSize, State, WebviewUrl,
    WebviewWindow, WebviewWindowBuilder, WindowEvent, Wry,
};

const CHANGELOG_MD: &str = include_str!("../../../../CHANGELOG.md");

const WEBVIEW_ARGS_NORMAL: &str = "--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection,Translate,MediaRouter,OptimizationHints,InterestFeedContentSuggestions --disable-background-networking --disable-component-update --disable-extensions --disable-sync --disable-default-apps --disable-domain-reliability --disable-gpu-shader-disk-cache --disable-gpu-rasterization --disable-accelerated-2d-canvas --disable-accelerated-video-decode --disable-gpu-memory-buffer-video-frames --disable-direct-composition-video-overlays --disable-webgl --disable-webgl2 --disable-3d-apis --renderer-process-limit=1 --js-flags=--max-old-space-size=48";

const WEBVIEW_ARGS_LOW_RAM: &str = "--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection,Translate,MediaRouter,OptimizationHints,InterestFeedContentSuggestions --disable-background-networking --disable-component-update --disable-extensions --disable-sync --disable-default-apps --disable-domain-reliability --disable-gpu --disable-gpu-compositing --disable-gpu-shader-disk-cache --disable-gpu-rasterization --disable-accelerated-2d-canvas --disable-accelerated-video-decode --disable-webgl --disable-webgl2 --disable-3d-apis --renderer-process-limit=1 --js-flags=--max-old-space-size=32";

fn browser_args_for_mode(low_ram: bool) -> &'static str {
    if low_ram {
        WEBVIEW_ARGS_LOW_RAM
    } else {
        WEBVIEW_ARGS_NORMAL
    }
}

fn spawn_evaluate_reminders(app: &AppHandle, startup_bypass_time: bool, force_show: bool) {
    let app_clone = app.clone();
    std::thread::spawn(move || {
        evaluate_and_dispatch_reminders(&app_clone, startup_bypass_time, force_show);
    });
}

fn spawn_refresh_popup(app: &AppHandle) {
    let app_clone = app.clone();
    std::thread::spawn(move || {
        refresh_active_popup_after_action(&app_clone);
    });
}

struct TrayChecks {
    desktop_mode: CheckMenuItem<Wry>,
    locked: CheckMenuItem<Wry>,
    autostart: CheckMenuItem<Wry>,
}

struct AppState {
    store: Mutex<NoteStore>,
    is_quitting: AtomicBool,
    geometry_ready: AtomicBool,
    window_revealed: AtomicBool,
    tray_checks: Mutex<Option<TrayChecks>>,
    current_popup: Mutex<Option<reminder::ReminderPopupPayload>>,
    last_reminder_sig: Mutex<String>,
}

#[derive(Debug, Clone, Serialize)]
struct DesktopState {
    /// "window" (cửa sổ đầy đủ) hoặc "desktop" (ghim trên màn hình nền)
    mode: String,
    /// Độ mờ nền khi ở chế độ desktop (0.35..=1.0)
    opacity: f64,
    /// Khóa vị trí & kích thước khi ở chế độ desktop
    locked: bool,
    /// Tự khởi động cùng Windows
    autostart: bool,
    /// Hiện khung ghi chú bên phải khi ở chế độ desktop
    show_notes_in_desktop: bool,
}

#[derive(Debug, Serialize)]
struct DayDetailsResponse {
    day: CalendarDay,
    notes: Vec<Note>,
}

#[derive(Debug, Clone, Serialize)]
struct BackgroundState {
    /// "none" | "auto" | "01-ty".."12-hoi" | "custom"
    bg_key: String,
    /// Độ đậm hình nền (0.12..=0.85)
    bg_opacity: f64,
    /// Data URL nếu chọn ảnh tùy chỉnh từ máy tính
    custom_data_url: Option<String>,
}

#[derive(Debug, Serialize)]
struct AppInfo {
    today: String,
    db_path: String,
    theme: String,
    app_version: String,
    github_repo: String,
    desktop: DesktopState,
    background: BackgroundState,
    holiday_sync: HolidaySyncStatus,
    reminder_settings: ReminderSettings,
    show_whats_new: bool,
    low_ram_mode: bool,
    /// "mon" (T2 -> CN) hoặc "sun" (CN -> T7)
    week_start: String,
}

fn read_low_ram_mode(store: &NoteStore) -> bool {
    store
        .get_setting("low_ram_mode")
        .ok()
        .flatten()
        .map(|v| v == "true")
        .unwrap_or(false)
}

#[derive(Debug, Serialize)]
struct BackupFileResult {
    file_path: String,
    json_content: String,
}

fn lock_store<'a>(
    state: &'a State<'_, AppState>,
) -> Result<std::sync::MutexGuard<'a, NoteStore>, String> {
    state
        .store
        .lock()
        .map_err(|_| "Không thể truy cập cơ sở dữ liệu (lock poisoned)".to_string())
}

fn read_background_state(store: &NoteStore) -> BackgroundState {
    let bg_key = store
        .get_setting("bg_key")
        .ok()
        .flatten()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| "auto".to_string());
    let bg_opacity = store
        .get_setting("bg_opacity")
        .ok()
        .flatten()
        .and_then(|v| v.parse::<f64>().ok())
        .map(|v| v.clamp(0.03, 1.0))
        .unwrap_or(0.05);
    let custom_data_url = store
        .get_setting("bg_custom_data")
        .ok()
        .flatten()
        .filter(|s| !s.trim().is_empty());

    BackgroundState {
        bg_key,
        bg_opacity,
        custom_data_url,
    }
}

fn read_desktop_state(store: &NoteStore) -> DesktopState {
    let mode = store
        .get_setting("window_mode")
        .ok()
        .flatten()
        .filter(|m| m == "desktop" || m == "window")
        .unwrap_or_else(|| "window".to_string());

    let opacity = store
        .get_setting("desktop_opacity")
        .ok()
        .flatten()
        .and_then(|v| v.parse::<f64>().ok())
        .map(|v| v.clamp(0.01, 1.0))
        .unwrap_or(0.55);

    let locked = store
        .get_setting("desktop_locked")
        .ok()
        .flatten()
        .map(|v| v == "true")
        .unwrap_or(false);

    let show_notes_in_desktop = store
        .get_setting("desktop_show_notes")
        .ok()
        .flatten()
        .map(|v| v != "false")
        .unwrap_or(true);

    let autostart = platform::is_autostart_enabled();

    DesktopState {
        mode,
        opacity,
        locked,
        autostart,
        show_notes_in_desktop,
    }
}

fn sync_tray_and_frontend(app: &AppHandle, desktop: &DesktopState) {
    if let Some(state) = app.try_state::<AppState>() {
        if let Ok(guard) = state.tray_checks.lock() {
            if let Some(checks) = guard.as_ref() {
                let _ = checks.desktop_mode.set_checked(desktop.mode == "desktop");
                let _ = checks.locked.set_checked(desktop.locked);
                let _ = checks.autostart.set_checked(desktop.autostart);
            }
        }
    }
    let _ = app.emit("desktop-state-changed", desktop);
}

fn preferred_normal_window_size(window: &WebviewWindow) -> LogicalSize<f64> {
    if let Ok(Some(monitor)) = window.current_monitor() {
        let scale = monitor.scale_factor().max(1.0);
        let screen_w = monitor.size().width as f64 / scale;
        let screen_h = monitor.size().height as f64 / scale;
        let target_w = (screen_w - 64.0).clamp(860.0, 1120.0);
        let target_h = (screen_h - 88.0).clamp(560.0, 680.0);
        return LogicalSize::new(target_w, target_h);
    }
    LogicalSize::new(1080.0, 660.0)
}

fn save_desktop_geometry(store: &NoteStore, window: &WebviewWindow) {
    if let Ok(pos) = window.outer_position() {
        let _ = store.set_setting("desktop_x", &pos.x.to_string());
        let _ = store.set_setting("desktop_y", &pos.y.to_string());
    }
    if let Ok(size) = window.outer_size() {
        if size.width >= 380 && size.height >= 320 {
            let _ = store.set_setting("desktop_w", &size.width.to_string());
            let _ = store.set_setting("desktop_h", &size.height.to_string());
        }
    }
}

fn reveal_window_for_mode(app: &AppHandle, window: &WebviewWindow) {
    let mode = app
        .try_state::<AppState>()
        .and_then(|s| s.store.lock().ok().map(|st| read_desktop_state(&st).mode))
        .unwrap_or_else(|| "window".to_string());

    if mode == "desktop" {
        let _ = window.set_skip_taskbar(true);
        platform::apply_desktop_pinning(window, true);
        let _ = window.show();
        platform::apply_desktop_pinning(window, true);
        let _ = window.set_skip_taskbar(true);
    } else {
        if window.is_minimized().unwrap_or(false) {
            let _ = window.unminimize();
        }
        let _ = window.show();
        let _ = window.set_focus();
    }
}

fn configure_window_mode(
    app: &AppHandle,
    window: &WebviewWindow,
    target_mode: &str,
    reveal: bool,
) -> Result<DesktopState, String> {
    let state = app.state::<AppState>();
    let normalized_mode = if target_mode == "desktop" {
        "desktop"
    } else {
        "window"
    };

    let (desktop_state, saved_geo) = {
        let store = state
            .store
            .lock()
            .map_err(|_| "Không thể truy cập cơ sở dữ liệu".to_string())?;
        let current_mode = store
            .get_setting("window_mode")
            .ok()
            .flatten()
            .unwrap_or_else(|| "window".to_string());

        if current_mode == "desktop" && normalized_mode == "window" && reveal {
            save_desktop_geometry(&store, window);
        }

        store
            .set_setting("window_mode", normalized_mode)
            .map_err(|e| e.to_string())?;

        let dx = store
            .get_setting("desktop_x")
            .ok()
            .flatten()
            .and_then(|v| v.parse::<i32>().ok());
        let dy = store
            .get_setting("desktop_y")
            .ok()
            .flatten()
            .and_then(|v| v.parse::<i32>().ok());
        let dw = store
            .get_setting("desktop_w")
            .ok()
            .flatten()
            .and_then(|v| v.parse::<u32>().ok());
        let dh = store
            .get_setting("desktop_h")
            .ok()
            .flatten()
            .and_then(|v| v.parse::<u32>().ok());

        (read_desktop_state(&store), (dx, dy, dw, dh))
    };

    // Khi đổi chế độ lúc đang hiển thị, ẩn tạm để thay đổi viền/kích thước/vị trí không bị giật khung
    if reveal && window.is_visible().unwrap_or(false) {
        let _ = window.hide();
    }

    if normalized_mode == "desktop" {
        if window.is_maximized().unwrap_or(false) {
            let _ = window.unmaximize();
        }
        if window.is_minimized().unwrap_or(false) {
            let _ = window.unminimize();
        }
        let _ = window.set_decorations(false);
        let _ = window.set_shadow(false);
        let _ = window.set_skip_taskbar(true);
        let _ = window.set_always_on_bottom(true);
        let _ = window.set_resizable(!desktop_state.locked);

        let (dx, dy, dw, dh) = saved_geo;
        match (dw, dh) {
            (Some(w), Some(h)) if w >= 400 && h >= 340 => {
                let _ = window.set_size(PhysicalSize::new(w, h));
            }
            _ => {
                let default_w = if desktop_state.show_notes_in_desktop {
                    780.0
                } else {
                    480.0
                };
                let _ = window.set_size(LogicalSize::new(default_w, 480.0));
            }
        }

        if let (Some(x), Some(y)) = (dx, dy) {
            let _ = window.set_position(PhysicalPosition::new(x, y));
        } else if let Ok(Some(monitor)) = window.current_monitor() {
            let m_size = monitor.size();
            let w_size = window
                .outer_size()
                .unwrap_or(PhysicalSize::new(820, 520));
            let margin = 28i32;
            let x = (m_size.width as i32 - w_size.width as i32 - margin).max(16);
            let y = margin;
            let _ = window.set_position(PhysicalPosition::new(x, y));
        }

        platform::apply_desktop_pinning(window, true);
        if reveal {
            let _ = window.show();
            platform::apply_desktop_pinning(window, true);
            let _ = window.set_skip_taskbar(true);
            // Trả ngay Working Set RAM dư thừa từ chế độ cửa sổ đầy đủ sau khi chuyển sang Ghim nền
            std::thread::spawn(|| {
                std::thread::sleep(Duration::from_millis(600));
                platform::trim_process_memory_tree();
            });
        }
    } else {
        platform::apply_desktop_pinning(window, false);
        let _ = window.set_always_on_bottom(false);
        let _ = window.set_skip_taskbar(false);
        let _ = window.set_decorations(true);
        let _ = window.set_shadow(true);
        let _ = window.set_resizable(true);
        let _ = window.set_size(preferred_normal_window_size(window));
        let _ = window.center();
        if reveal {
            if window.is_minimized().unwrap_or(false) {
                let _ = window.unminimize();
            }
            let _ = window.show();
            let _ = window.set_focus();
        }
    }

    sync_tray_and_frontend(app, &desktop_state);
    Ok(desktop_state)
}

fn apply_window_mode(
    app: &AppHandle,
    window: &WebviewWindow,
    target_mode: &str,
) -> Result<DesktopState, String> {
    configure_window_mode(app, window, target_mode, true)
}

#[tauri::command]
fn get_app_info(state: State<'_, AppState>) -> Result<AppInfo, String> {
    let store = lock_store(&state)?;
    let today = Local::now().date_naive().format("%Y-%m-%d").to_string();
    let db_path = store
        .db_path()
        .map(|p| p.display().to_string())
        .unwrap_or_else(|| "in-memory".to_string());
    let theme = store
        .get_setting("theme")
        .map_err(|e| e.to_string())?
        .unwrap_or_else(|| "light".to_string());
    let desktop = read_desktop_state(&store);
    let background = read_background_state(&store);
    let holiday_sync = store.get_holiday_sync_status().map_err(|e| e.to_string())?;
    let reminder_settings = store.get_reminder_settings();
    let low_ram_mode = read_low_ram_mode(&store);
    let week_start = store
        .get_setting("week_start")
        .ok()
        .flatten()
        .filter(|v| v == "sun" || v == "mon")
        .unwrap_or_else(|| "mon".to_string());
    let last_seen = store.get_setting("last_seen_version").ok().flatten();
    let show_whats_new = match last_seen.as_deref() {
        Some(prev) => prev != updater::CURRENT_APP_VERSION,
        None => {
            let _ = store.set_setting("last_seen_version", updater::CURRENT_APP_VERSION);
            false
        }
    };

    Ok(AppInfo {
        today,
        db_path,
        theme,
        app_version: updater::CURRENT_APP_VERSION.to_string(),
        github_repo: updater::DEFAULT_GITHUB_REPO.to_string(),
        desktop,
        background,
        holiday_sync,
        reminder_settings,
        show_whats_new,
        low_ram_mode,
        week_start,
    })
}

#[tauri::command]
fn get_changelog() -> String {
    CHANGELOG_MD.to_string()
}

#[tauri::command]
fn mark_whats_new_seen(state: State<'_, AppState>) -> Result<(), String> {
    let store = lock_store(&state)?;
    store
        .set_setting("last_seen_version", updater::CURRENT_APP_VERSION)
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn set_low_ram_mode(
    enabled: bool,
    restart_now: bool,
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<bool, String> {
    {
        let store = lock_store(&state)?;
        store
            .set_setting("low_ram_mode", if enabled { "true" } else { "false" })
            .map_err(|e| e.to_string())?;
    }

    if restart_now {
        platform::relaunch_self_after_exit()?;
        state.is_quitting.store(true, Ordering::SeqCst);
        let app_clone = app.clone();
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(300));
            app_clone.exit(0);
        });
    }

    Ok(enabled)
}

#[tauri::command]
fn set_week_start(week_start: String, state: State<'_, AppState>) -> Result<String, String> {
    let store = lock_store(&state)?;
    let normalized = if week_start == "sun" { "sun" } else { "mon" };
    store
        .set_setting("week_start", normalized)
        .map_err(|e| e.to_string())?;
    Ok(normalized.to_string())
}

#[tauri::command]
fn set_theme(theme: String, state: State<'_, AppState>) -> Result<(), String> {
    let store = lock_store(&state)?;
    let normalized = if theme == "dark" { "dark" } else { "light" };
    store
        .set_setting("theme", normalized)
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn set_background_settings(
    bg_key: String,
    bg_opacity: f64,
    custom_data_url: Option<String>,
    state: State<'_, AppState>,
) -> Result<BackgroundState, String> {
    let store = lock_store(&state)?;
    let clamped = bg_opacity.clamp(0.03, 1.0);
    store
        .set_setting("bg_key", bg_key.trim())
        .map_err(|e| e.to_string())?;
    store
        .set_setting("bg_opacity", &format!("{clamped:.2}"))
        .map_err(|e| e.to_string())?;
    if let Some(data_url) = custom_data_url {
        if data_url.len() > 6 * 1024 * 1024 {
            return Err("Ảnh nền tùy chỉnh quá lớn (tối đa ~4 MB)".to_string());
        }
        store
            .set_setting("bg_custom_data", &data_url)
            .map_err(|e| e.to_string())?;
    }
    Ok(read_background_state(&store))
}

#[tauri::command]
fn set_window_mode(
    mode: String,
    app: AppHandle,
    window: WebviewWindow,
) -> Result<DesktopState, String> {
    apply_window_mode(&app, &window, &mode)
}

#[tauri::command]
fn set_desktop_opacity(
    opacity: f64,
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<DesktopState, String> {
    let clamped = opacity.clamp(0.01, 1.0);
    let desktop = {
        let store = lock_store(&state)?;
        store
            .set_setting("desktop_opacity", &format!("{clamped:.2}"))
            .map_err(|e| e.to_string())?;
        read_desktop_state(&store)
    };
    sync_tray_and_frontend(&app, &desktop);
    Ok(desktop)
}

#[tauri::command]
fn set_desktop_locked(
    locked: bool,
    app: AppHandle,
    window: WebviewWindow,
    state: State<'_, AppState>,
) -> Result<DesktopState, String> {
    let desktop = {
        let store = lock_store(&state)?;
        store
            .set_setting("desktop_locked", if locked { "true" } else { "false" })
            .map_err(|e| e.to_string())?;
        read_desktop_state(&store)
    };
    if desktop.mode == "desktop" {
        let _ = window.set_resizable(!locked);
    }
    sync_tray_and_frontend(&app, &desktop);
    Ok(desktop)
}

#[tauri::command]
fn set_desktop_show_notes(
    show: bool,
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<DesktopState, String> {
    let desktop = {
        let store = lock_store(&state)?;
        store
            .set_setting("desktop_show_notes", if show { "true" } else { "false" })
            .map_err(|e| e.to_string())?;
        read_desktop_state(&store)
    };
    sync_tray_and_frontend(&app, &desktop);
    Ok(desktop)
}

#[tauri::command]
fn set_autostart(
    enabled: bool,
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<DesktopState, String> {
    platform::set_autostart_enabled(enabled)?;
    let desktop = {
        let store = lock_store(&state)?;
        read_desktop_state(&store)
    };
    sync_tray_and_frontend(&app, &desktop);
    Ok(desktop)
}

#[tauri::command]
fn reveal_main_window(app: AppHandle, window: WebviewWindow) {
    if let Some(state) = app.try_state::<AppState>() {
        if state.window_revealed.swap(true, Ordering::SeqCst) {
            return;
        }
    }
    reveal_window_for_mode(&app, &window);
}

#[tauri::command]
fn hide_to_tray(window: WebviewWindow) -> Result<(), String> {
    window.hide().map_err(|e| e.to_string())?;
    std::thread::spawn(|| {
        std::thread::sleep(Duration::from_millis(250));
        platform::trim_process_memory_tree();
    });
    Ok(())
}

#[tauri::command]
fn quit_app(app: AppHandle) {
    if let Some(state) = app.try_state::<AppState>() {
        state.is_quitting.store(true, Ordering::SeqCst);
    }
    app.exit(0);
}

#[tauri::command]
fn start_window_drag(window: WebviewWindow, state: State<'_, AppState>) -> Result<(), String> {
    let locked = {
        let store = lock_store(&state)?;
        read_desktop_state(&store).locked
    };
    if !locked {
        window.start_dragging().map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[tauri::command]
fn get_month_grid(year: i32, month: u32, state: State<'_, AppState>) -> Result<MonthGrid, String> {
    let store = lock_store(&state)?;
    let today = Local::now().date_naive();
    store
        .month_grid_with_notes(year, month, today)
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn get_day_details(
    solar_date: String,
    state: State<'_, AppState>,
) -> Result<DayDetailsResponse, String> {
    let store = lock_store(&state)?;
    let date = NaiveDate::parse_from_str(&solar_date, "%Y-%m-%d")
        .map_err(|_| format!("Ngày không hợp lệ: {solar_date}"))?;
    let today = Local::now().date_naive();
    let notes = store
        .notes_for_date(&solar_date)
        .map_err(|e| e.to_string())?;
    let cached_holidays = store.cached_holiday_feed();
    let mut day = build_calendar_day_with_feed(date, true, today, cached_holidays.as_ref());
    day.note_count = notes.len();
    for n in &notes {
        if !day.note_colors.contains(&n.color_tag) && day.note_colors.len() < 4 {
            day.note_colors.push(n.color_tag.clone());
        }
    }
    Ok(DayDetailsResponse { day, notes })
}

#[tauri::command]
fn create_note(
    draft: NoteDraft,
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<Note, String> {
    let note = {
        let store = lock_store(&state)?;
        store.create_note(&draft).map_err(|e| e.to_string())?
    };
    // Chạy kiểm tra nhắc nhở trên luồng nền riêng (KHÔNG tạo WebviewWindow đồng bộ trên main thread gây deadlock Windows)
    spawn_evaluate_reminders(&app, false, false);
    Ok(note)
}

#[tauri::command]
fn update_note(
    update: NoteUpdate,
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<Note, String> {
    let note = {
        let store = lock_store(&state)?;
        store.update_note(&update).map_err(|e| e.to_string())?
    };
    spawn_evaluate_reminders(&app, false, false);
    Ok(note)
}

#[tauri::command]
fn delete_note(id: i64, app: AppHandle, state: State<'_, AppState>) -> Result<(), String> {
    {
        let store = lock_store(&state)?;
        store.delete_note(id).map_err(|e| e.to_string())?;
    }
    spawn_refresh_popup(&app);
    Ok(())
}

#[tauri::command]
fn toggle_pin_note(id: i64, state: State<'_, AppState>) -> Result<Note, String> {
    let store = lock_store(&state)?;
    store.toggle_pin(id).map_err(|e| e.to_string())
}

#[tauri::command]
fn toggle_done_note(
    id: i64,
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<Note, String> {
    let note = {
        let store = lock_store(&state)?;
        store.toggle_done(id).map_err(|e| e.to_string())?
    };
    spawn_refresh_popup(&app);
    let _ = app.emit("notes-updated", ());
    Ok(note)
}

#[tauri::command]
fn get_reminder_settings(state: State<'_, AppState>) -> Result<ReminderSettings, String> {
    let store = lock_store(&state)?;
    Ok(store.get_reminder_settings())
}

#[tauri::command]
fn save_reminder_settings(
    settings: ReminderSettings,
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<ReminderSettings, String> {
    let saved = {
        let store = lock_store(&state)?;
        store
            .save_reminder_settings(&settings)
            .map_err(|e| e.to_string())?
    };
    if !saved.enabled {
        reminder::close_popup(&app);
        if let Ok(mut sig) = state.last_reminder_sig.lock() {
            sig.clear();
        }
        if let Ok(mut cur) = state.current_popup.lock() {
            *cur = None;
        }
    } else {
        spawn_evaluate_reminders(&app, false, false);
    }
    Ok(saved)
}

#[tauri::command]
fn get_reminder_popup_data(
    state: State<'_, AppState>,
) -> Option<reminder::ReminderPopupPayload> {
    state.current_popup.lock().ok().and_then(|g| g.clone())
}

#[tauri::command]
fn snooze_reminder(
    note_id: i64,
    minutes: i64,
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<(), String> {
    if note_id < 0 {
        // Nhắc nhở thử nghiệm
        if let Ok(mut cur) = state.current_popup.lock() {
            *cur = None;
        }
        reminder::close_popup(&app);
        return Ok(());
    }
    {
        let store = lock_store(&state)?;
        store
            .snooze_reminder(note_id, Local::now(), minutes)
            .map_err(|e| e.to_string())?;
    }
    spawn_refresh_popup(&app);
    Ok(())
}

#[tauri::command]
fn dismiss_reminder(
    note_id: i64,
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<(), String> {
    if note_id < 0 {
        if let Ok(mut cur) = state.current_popup.lock() {
            *cur = None;
        }
        reminder::close_popup(&app);
        return Ok(());
    }
    {
        let store = lock_store(&state)?;
        store
            .dismiss_reminder_for_day(note_id, Local::now().date_naive())
            .map_err(|e| e.to_string())?;
    }
    spawn_refresh_popup(&app);
    Ok(())
}

#[tauri::command]
fn dismiss_all_reminders(app: AppHandle, state: State<'_, AppState>) -> Result<(), String> {
    let ids: Vec<i64> = state
        .current_popup
        .lock()
        .ok()
        .and_then(|g| g.as_ref().map(|p| p.reminders.iter().map(|r| r.note.id).collect()))
        .unwrap_or_default();

    let today = Local::now().date_naive();
    {
        let store = lock_store(&state)?;
        for id in ids {
            if id >= 0 {
                let _ = store.dismiss_reminder_for_day(id, today);
            }
        }
    }
    if let Ok(mut cur) = state.current_popup.lock() {
        *cur = None;
    }
    if let Ok(mut sig) = state.last_reminder_sig.lock() {
        sig.clear();
    }
    reminder::close_popup(&app);
    update_tray_tooltip_count(&app, 0);
    Ok(())
}

#[tauri::command]
fn complete_reminder_note(
    note_id: i64,
    occurrence_date: String,
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<(), String> {
    if note_id < 0 {
        if let Ok(mut cur) = state.current_popup.lock() {
            *cur = None;
        }
        reminder::close_popup(&app);
        return Ok(());
    }
    {
        let store = lock_store(&state)?;
        store
            .complete_reminder(note_id, &occurrence_date)
            .map_err(|e| e.to_string())?;
    }
    let _ = app.emit("notes-updated", ());
    spawn_refresh_popup(&app);
    Ok(())
}

#[tauri::command]
fn test_reminder_popup(app: AppHandle, state: State<'_, AppState>) -> Result<(), String> {
    let (theme, sound_enabled, low_ram_mode) = {
        let store = lock_store(&state)?;
        let theme = store
            .get_setting("theme")
            .ok()
            .flatten()
            .unwrap_or_else(|| "light".to_string());
        let sound_enabled = store.get_reminder_settings().sound_enabled;
        let low_ram_mode = read_low_ram_mode(&store);
        (theme, sound_enabled, low_ram_mode)
    };
    let payload = reminder::ReminderPopupPayload {
        reminders: vec![reminder::build_sample_test_reminder()],
        theme,
        sound_enabled,
        is_test: true,
        low_ram_mode,
    };
    if let Ok(mut cur) = state.current_popup.lock() {
        *cur = Some(payload.clone());
    }
    let app_clone = app.clone();
    std::thread::spawn(move || {
        reminder::show_or_update_popup(
            &app_clone,
            &payload,
            browser_args_for_mode(payload.low_ram_mode),
        );
    });
    Ok(())
}

#[tauri::command]
fn focus_note_date(solar_date: String, app: AppHandle) -> Result<(), String> {
    if let Some(window) = app.get_webview_window("main") {
        let mode = app
            .try_state::<AppState>()
            .and_then(|s| s.store.lock().ok().map(|st| read_desktop_state(&st).mode))
            .unwrap_or_else(|| "window".to_string());

        if mode == "desktop" {
            let _ = apply_window_mode(&app, &window, "window");
        } else {
            if window.is_minimized().unwrap_or(false) {
                let _ = window.unminimize();
            }
            let _ = window.show();
            let _ = window.set_focus();
        }
        let _ = app.emit("focus-date", solar_date);
    }
    Ok(())
}

#[tauri::command]
fn search_notes(filter: NoteFilter, state: State<'_, AppState>) -> Result<Vec<Note>, String> {
    let store = lock_store(&state)?;
    store.search_notes(&filter).map_err(|e| e.to_string())
}

#[tauri::command]
fn get_summary(state: State<'_, AppState>) -> Result<NoteSummary, String> {
    let store = lock_store(&state)?;
    store.summary().map_err(|e| e.to_string())
}

#[tauri::command]
fn export_notes_backup(state: State<'_, AppState>) -> Result<BackupFileResult, String> {
    let store = lock_store(&state)?;
    let json_content = store.export_json().map_err(|e| e.to_string())?;

    let mut file_path_str = String::new();
    if let Some(db_path) = store.db_path() {
        if let Some(parent) = db_path.parent() {
            let backup_dir = parent.join("backups");
            fs::create_dir_all(&backup_dir).map_err(|e| e.to_string())?;
            let filename = format!(
                "lich-viet-backup-{}.json",
                Local::now().format("%Y%m%d-%H%M%S")
            );
            let backup_path = backup_dir.join(filename);
            fs::write(&backup_path, &json_content).map_err(|e| e.to_string())?;
            file_path_str = backup_path.display().to_string();
        }
    }

    Ok(BackupFileResult {
        file_path: file_path_str,
        json_content,
    })
}

#[tauri::command]
fn import_notes_backup(
    json_content: String,
    replace_existing: bool,
    state: State<'_, AppState>,
) -> Result<usize, String> {
    let mut store = lock_store(&state)?;
    store
        .import_json(&json_content, replace_existing)
        .map_err(|e| e.to_string())
}

fn fetch_holidays_json(raw_url: &str) -> Result<String, String> {
    let url = normalize_github_raw_url(raw_url);
    if !(url.starts_with("https://") || url.starts_with("http://")) {
        return Err("URL phải bắt đầu bằng https:// hoặc http://".to_string());
    }

    let client = reqwest::blocking::Client::builder()
        .timeout(Duration::from_secs(10))
        .user_agent("LichVietNotes/0.1")
        .build()
        .map_err(|e| format!("Không khởi tạo được kết nối mạng: {e}"))?;

    let response = client
        .get(&url)
        .send()
        .map_err(|e| format!("Không tải được từ GitHub (kiểm tra mạng/URL): {e}"))?;

    if !response.status().is_success() {
        return Err(format!(
            "Máy chủ GitHub trả về mã lỗi HTTP {}",
            response.status()
        ));
    }

    let body = response
        .text()
        .map_err(|e| format!("Lỗi đọc nội dung JSON: {e}"))?;
    if body.len() > 2 * 1024 * 1024 {
        return Err("Tệp JSON vượt quá giới hạn an toàn 2 MB".to_string());
    }
    Ok(body)
}

fn run_holiday_sync_blocking(
    app: &AppHandle,
    override_url: Option<String>,
) -> Result<HolidaySyncStatus, String> {
    let target_url = {
        let state = app.state::<AppState>();
        let store = state
            .store
            .lock()
            .map_err(|_| "Không thể truy cập cơ sở dữ liệu".to_string())?;
        match override_url {
            Some(u) if !u.trim().is_empty() => {
                let normalized = normalize_github_raw_url(&u);
                let auto_sync = store
                    .get_holiday_sync_status()
                    .map(|s| s.auto_sync)
                    .unwrap_or(true);
                let _ = store.set_holiday_sync_config(&normalized, auto_sync);
                normalized
            }
            _ => store
                .get_holiday_sync_status()
                .map_err(|e| e.to_string())?
                .url,
        }
    };

    if target_url.trim().is_empty() {
        return Err("Chưa cấu hình URL JSON trên GitHub".to_string());
    }

    match fetch_holidays_json(&target_url) {
        Ok(json_body) => {
            let status = {
                let state = app.state::<AppState>();
                let store = state
                    .store
                    .lock()
                    .map_err(|_| "Không thể truy cập cơ sở dữ liệu".to_string())?;
                match store.save_cached_holiday_feed(&json_body) {
                    Ok(st) => st,
                    Err(e) => {
                        let msg = format!("Tệp JSON không hợp lệ: {e}");
                        let _ = store.record_holiday_sync_error(&msg);
                        return Err(msg);
                    }
                }
            };
            let _ = app.emit("holidays-synced", &status);
            Ok(status)
        }
        Err(err_msg) => {
            if let Some(state) = app.try_state::<AppState>() {
                if let Ok(store) = state.store.lock() {
                    if let Ok(st) = store.record_holiday_sync_error(&err_msg) {
                        let _ = app.emit("holidays-synced", &st);
                    }
                }
            }
            Err(err_msg)
        }
    }
}

#[tauri::command]
fn get_holiday_sync_status(state: State<'_, AppState>) -> Result<HolidaySyncStatus, String> {
    let store = lock_store(&state)?;
    store.get_holiday_sync_status().map_err(|e| e.to_string())
}

#[tauri::command]
fn save_holiday_sync_config(
    url: String,
    auto_sync: bool,
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<HolidaySyncStatus, String> {
    let status = {
        let store = lock_store(&state)?;
        store
            .set_holiday_sync_config(&url, auto_sync)
            .map_err(|e| e.to_string())?
    };
    let _ = app.emit("holidays-synced", &status);
    Ok(status)
}

#[tauri::command]
async fn sync_holidays_now(
    url: Option<String>,
    app: AppHandle,
) -> Result<HolidaySyncStatus, String> {
    let app_clone = app.clone();
    tauri::async_runtime::spawn_blocking(move || run_holiday_sync_blocking(&app_clone, url))
        .await
        .map_err(|e| format!("Lỗi tác vụ đồng bộ: {e}"))?
}

#[tauri::command]
fn import_holidays_json(
    json_content: String,
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<HolidaySyncStatus, String> {
    let status = {
        let store = lock_store(&state)?;
        store
            .save_cached_holiday_feed(&json_content)
            .map_err(|e| format!("Tệp JSON ngày lễ không hợp lệ: {e}"))?
    };
    let _ = app.emit("holidays-synced", &status);
    Ok(status)
}

#[tauri::command]
fn clear_holiday_cache(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<HolidaySyncStatus, String> {
    let status = {
        let store = lock_store(&state)?;
        store
            .clear_cached_holiday_feed()
            .map_err(|e| e.to_string())?
    };
    let _ = app.emit("holidays-synced", &status);
    Ok(status)
}

#[tauri::command]
async fn check_app_update(app: AppHandle) -> Result<updater::UpdateInfo, String> {
    let info = tauri::async_runtime::spawn_blocking(|| {
        updater::check_github_release(updater::DEFAULT_GITHUB_REPO)
    })
    .await
    .map_err(|e| format!("Lỗi tác vụ kiểm tra cập nhật: {e}"))??;

    if info.has_update {
        let _ = app.emit("app-update-available", &info);
    }
    Ok(info)
}

#[tauri::command]
async fn download_and_install_update(
    download_url: String,
    asset_name: String,
    is_portable: Option<bool>,
    app: AppHandle,
) -> Result<String, String> {
    let lower_name = asset_name.to_lowercase();
    let asset_looks_like_installer = lower_name.ends_with(".msi")
        || lower_name.contains("setup")
        || lower_name.contains("installer");
    let use_portable_swap =
        is_portable.unwrap_or_else(updater::is_portable_install) && !asset_looks_like_installer;

    let result_msg = if use_portable_swap {
        let (current_exe, staged_exe) = tauri::async_runtime::spawn_blocking(move || {
            updater::download_portable_update_file(&download_url)
        })
        .await
        .map_err(|e| format!("Lỗi tác vụ tải bản cập nhật Portable: {e}"))??;

        let cur_str = current_exe.display().to_string();
        let new_str = staged_exe.display().to_string();
        platform::apply_portable_self_update_after_exit(&cur_str, &new_str)?;
        format!("portable:{cur_str}")
    } else {
        let saved_path = tauri::async_runtime::spawn_blocking(move || {
            updater::download_release_asset(&download_url, &asset_name)
        })
        .await
        .map_err(|e| format!("Lỗi tác vụ tải bản cập nhật: {e}"))??;

        let path_str = saved_path.display().to_string();
        // Khởi chạy bộ cài sau độ trễ ~1s và tự đóng hoàn toàn chương trình hiện tại
        // để nhả khóa tệp .exe / SQLite / single-instance trước khi cài đè phiên bản mới.
        platform::launch_installer_after_exit(&path_str)?;
        path_str
    };

    if let Some(state) = app.try_state::<AppState>() {
        state.is_quitting.store(true, Ordering::SeqCst);
    }
    let app_clone = app.clone();
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(300));
        app_clone.exit(0);
    });

    Ok(result_msg)
}

#[tauri::command]
fn open_data_folder(state: State<'_, AppState>) -> Result<String, String> {
    let dir_path = {
        let store = lock_store(&state)?;
        store
            .db_path()
            .and_then(|p| p.parent())
            .map(|p| p.to_path_buf())
            .ok_or_else(|| "Không xác định được thư mục chứa cơ sở dữ liệu".to_string())?
    };
    fs::create_dir_all(&dir_path).map_err(|e| e.to_string())?;
    let path_str = dir_path.display().to_string();
    platform::open_path_or_url(&path_str)?;
    Ok(path_str)
}

#[tauri::command]
fn open_external_url(url: String) -> Result<(), String> {
    if !(url.starts_with("https://") || url.starts_with("http://")) {
        return Err("URL không hợp lệ".to_string());
    }
    platform::open_path_or_url(&url)
}

fn setup_tray(app: &AppHandle, initial: &DesktopState) -> tauri::Result<()> {
    let item_open_window = MenuItem::with_id(
        app,
        "tray_open_window",
        "Mở cửa sổ Lịch đầy đủ",
        true,
        None::<&str>,
    )?;
    let item_desktop_mode = CheckMenuItem::with_id(
        app,
        "tray_toggle_desktop",
        "Ghim trên màn hình nền (Desktop Widget)",
        true,
        initial.mode == "desktop",
        None::<&str>,
    )?;
    let item_lock = CheckMenuItem::with_id(
        app,
        "tray_toggle_lock",
        "Khóa vị trí kéo thả trên nền",
        true,
        initial.locked,
        None::<&str>,
    )?;
    let sep1 = PredefinedMenuItem::separator(app)?;
    let item_sync_holidays = MenuItem::with_id(
        app,
        "tray_sync_holidays",
        "Đồng bộ ngày lễ từ GitHub",
        true,
        None::<&str>,
    )?;
    let item_check_update = MenuItem::with_id(
        app,
        "tray_check_update",
        "Kiểm tra cập nhật phiên bản mới",
        true,
        None::<&str>,
    )?;
    let item_autostart = CheckMenuItem::with_id(
        app,
        "tray_toggle_autostart",
        "Tự khởi động cùng Windows",
        true,
        initial.autostart,
        None::<&str>,
    )?;
    let sep2 = PredefinedMenuItem::separator(app)?;
    let item_hide = MenuItem::with_id(
        app,
        "tray_hide",
        "Ẩn xuống khay hệ thống",
        true,
        None::<&str>,
    )?;
    let item_quit = MenuItem::with_id(
        app,
        "tray_quit",
        "Thoát hoàn toàn",
        true,
        None::<&str>,
    )?;

    let menu = Menu::with_items(
        app,
        &[
            &item_open_window,
            &item_desktop_mode,
            &item_lock,
            &sep1,
            &item_sync_holidays,
            &item_check_update,
            &item_autostart,
            &sep2,
            &item_hide,
            &item_quit,
        ],
    )?;

    if let Some(state) = app.try_state::<AppState>() {
        if let Ok(mut guard) = state.tray_checks.lock() {
            *guard = Some(TrayChecks {
                desktop_mode: item_desktop_mode,
                locked: item_lock,
                autostart: item_autostart,
            });
        }
    }

    let today = Local::now().date_naive();
    let icon = day_icon::build_day_icon(today.day());
    let tooltip = build_today_tooltip(today);

    TrayIconBuilder::with_id("main-tray")
        .icon(icon)
        .tooltip(&tooltip)
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| {
            let Some(window) = app.get_webview_window("main") else {
                return;
            };
            match event.id().as_ref() {
                "tray_open_window" => {
                    let _ = apply_window_mode(app, &window, "window");
                }
                "tray_toggle_desktop" => {
                    let current = {
                        let state = app.state::<AppState>();
                        state
                            .store
                            .lock()
                            .map(|s| read_desktop_state(&s).mode)
                            .unwrap_or_else(|_| "window".to_string())
                    };
                    let next = if current == "desktop" {
                        "window"
                    } else {
                        "desktop"
                    };
                    let _ = apply_window_mode(app, &window, next);
                }
                "tray_toggle_lock" => {
                    let desktop = {
                        let state = app.state::<AppState>();
                        let Ok(store) = state.store.lock() else {
                            return;
                        };
                        let next_locked = !read_desktop_state(&store).locked;
                        let _ = store.set_setting(
                            "desktop_locked",
                            if next_locked { "true" } else { "false" },
                        );
                        read_desktop_state(&store)
                    };
                    if desktop.mode == "desktop" {
                        let _ = window.set_resizable(!desktop.locked);
                    }
                    sync_tray_and_frontend(app, &desktop);
                }
                "tray_sync_holidays" => {
                    let app_clone = app.clone();
                    std::thread::spawn(move || {
                        let _ = run_holiday_sync_blocking(&app_clone, None);
                    });
                }
                "tray_check_update" => {
                    let app_clone = app.clone();
                    std::thread::spawn(move || {
                        if let Ok(info) =
                            updater::check_github_release(updater::DEFAULT_GITHUB_REPO)
                        {
                            let _ = app_clone.emit("app-update-checked", &info);
                            if info.has_update {
                                let _ = app_clone.emit("app-update-available", &info);
                            }
                        }
                    });
                }
                "tray_toggle_autostart" => {
                    let next = !platform::is_autostart_enabled();
                    let _ = platform::set_autostart_enabled(next);
                    let desktop = {
                        let state = app.state::<AppState>();
                        let Ok(store) = state.store.lock() else {
                            return;
                        };
                        read_desktop_state(&store)
                    };
                    sync_tray_and_frontend(app, &desktop);
                }
                "tray_hide" => {
                    let _ = window.hide();
                    std::thread::spawn(|| {
                        std::thread::sleep(Duration::from_millis(250));
                        platform::trim_process_memory_tree();
                    });
                }
                "tray_quit" => {
                    let state = app.state::<AppState>();
                    state.is_quitting.store(true, Ordering::SeqCst);
                    app.exit(0);
                }
                _ => {}
            }
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                let app = tray.app_handle();
                if let Some(window) = app.get_webview_window("main") {
                    let visible = window.is_visible().unwrap_or(false);
                    if !visible {
                        let _ = window.unminimize();
                        let _ = window.show();
                        let _ = window.set_focus();
                    } else {
                        let mode = {
                            let state = app.state::<AppState>();
                            state
                                .store
                                .lock()
                                .map(|s| read_desktop_state(&s).mode)
                                .unwrap_or_else(|_| "window".to_string())
                        };
                        if mode == "desktop" {
                            // Ở chế độ widget nền: click trái tray sẽ mở nhanh cửa sổ đầy đủ để dễ ghi chú
                            let _ = apply_window_mode(app, &window, "window");
                        } else if window.is_focused().unwrap_or(false) {
                            let _ = window.hide();
                        } else {
                            let _ = window.unminimize();
                            let _ = window.show();
                            let _ = window.set_focus();
                        }
                    }
                }
            }
        })
        .build(app)?;

    Ok(())
}

fn build_today_tooltip(date: NaiveDate) -> String {
    let lunar = convert_solar_to_lunar(date.day(), date.month(), date.year(), VIETNAM_TIMEZONE);
    let leap = if lunar.is_leap { "N" } else { "" };
    format!(
        "Lịch Việt · Hôm nay {:02}/{:02}/{} (ÂL {:02}/{:02}{})",
        date.day(),
        date.month(),
        date.year(),
        lunar.day,
        lunar.month,
        leap
    )
}

fn build_today_tooltip_with_reminders(date: NaiveDate, due_count: usize) -> String {
    let base = build_today_tooltip(date);
    if due_count > 0 {
        format!("{base} · {due_count} nhắc nhở")
    } else {
        base
    }
}

fn update_tray_tooltip_count(app: &AppHandle, due_count: usize) {
    if let Some(tray) = app.tray_by_id("main-tray") {
        let today = Local::now().date_naive();
        let _ = tray.set_tooltip(Some(build_today_tooltip_with_reminders(today, due_count)));
    }
}

/// Quét các ghi chú đến hạn và bật Popup khi có nhắc nhở mới (hoặc hết hạn hoãn)
fn evaluate_and_dispatch_reminders(
    app: &AppHandle,
    startup_bypass_time: bool,
    force_show: bool,
) {
    let Some(state) = app.try_state::<AppState>() else {
        return;
    };

    let (due, theme, sound_enabled, low_ram_mode) = {
        let Ok(store) = state.store.lock() else {
            return;
        };
        let due = store
            .due_reminders(Local::now(), startup_bypass_time)
            .unwrap_or_default();
        let theme = store
            .get_setting("theme")
            .ok()
            .flatten()
            .unwrap_or_else(|| "light".to_string());
        let sound_enabled = store.get_reminder_settings().sound_enabled;
        let low_ram_mode = read_low_ram_mode(&store);
        (due, theme, sound_enabled, low_ram_mode)
    };

    update_tray_tooltip_count(app, due.len());

    if due.is_empty() {
        let is_test_open = state
            .current_popup
            .lock()
            .ok()
            .and_then(|g| g.as_ref().map(|p| p.is_test))
            .unwrap_or(false);
        if !is_test_open {
            if let Ok(mut sig) = state.last_reminder_sig.lock() {
                sig.clear();
            }
            if let Ok(mut cur) = state.current_popup.lock() {
                *cur = None;
            }
            reminder::close_popup(app);
        }
        return;
    }

    let sig = reminder::build_signature(&due);
    let should_open = {
        let Ok(mut prev) = state.last_reminder_sig.lock() else {
            return;
        };
        if force_show || *prev != sig {
            *prev = sig;
            true
        } else {
            false
        }
    };

    if should_open {
        let payload = reminder::ReminderPopupPayload {
            reminders: due,
            theme,
            sound_enabled,
            is_test: false,
            low_ram_mode,
        };
        if let Ok(mut cur) = state.current_popup.lock() {
            *cur = Some(payload.clone());
        }
        reminder::show_or_update_popup(app, &payload, browser_args_for_mode(payload.low_ram_mode));
    }
}

/// Cập nhật lại Popup ngay lập tức sau khi người dùng bấm Hoãn / Đóng / Đã xong trên từng mục
fn refresh_active_popup_after_action(app: &AppHandle) {
    let Some(state) = app.try_state::<AppState>() else {
        return;
    };

    let (due, theme, sound_enabled, low_ram_mode) = {
        let Ok(store) = state.store.lock() else {
            return;
        };
        let due = store.due_reminders(Local::now(), true).unwrap_or_default();
        let theme = store
            .get_setting("theme")
            .ok()
            .flatten()
            .unwrap_or_else(|| "light".to_string());
        let sound_enabled = store.get_reminder_settings().sound_enabled;
        let low_ram_mode = read_low_ram_mode(&store);
        (due, theme, sound_enabled, low_ram_mode)
    };

    update_tray_tooltip_count(app, due.len());

    if due.is_empty() {
        if let Ok(mut sig) = state.last_reminder_sig.lock() {
            sig.clear();
        }
        if let Ok(mut cur) = state.current_popup.lock() {
            *cur = None;
        }
        reminder::close_popup(app);
        return;
    }

    let sig = reminder::build_signature(&due);
    if let Ok(mut prev) = state.last_reminder_sig.lock() {
        *prev = sig;
    }
    let payload = reminder::ReminderPopupPayload {
        reminders: due,
        theme,
        // Không phát lại chuông khi người dùng vừa thao tác bớt 1 mục trên popup
        sound_enabled: false,
        is_test: false,
        low_ram_mode,
    };
    let _ = sound_enabled;
    if let Ok(mut cur) = state.current_popup.lock() {
        *cur = Some(payload.clone());
    }
    if app
        .get_webview_window(reminder::REMINDER_WINDOW_LABEL)
        .is_some()
    {
        reminder::show_or_update_popup(app, &payload, browser_args_for_mode(payload.low_ram_mode));
    }
}

/// Cập nhật đồng thời icon số ngày hiện tại lên cả thanh Taskbar (Window) lẫn khay System Tray
fn apply_today_icon(app: &AppHandle, date: NaiveDate) {
    let icon = day_icon::build_day_icon(date.day());
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.set_icon(icon.clone());
    }
    if let Some(tray) = app.tray_by_id("main-tray") {
        let _ = tray.set_icon(Some(icon));
        let _ = tray.set_tooltip(Some(build_today_tooltip(date)));
    }
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            // Khi người dùng mở thêm lần thứ 2: không tạo bản sao, mà hiện & đưa cửa sổ đang chạy lên trước
            if let Some(window) = app.get_webview_window("main") {
                let is_visible = window.is_visible().unwrap_or(false);
                if !is_visible {
                    let _ = window.unminimize();
                    let _ = window.show();
                    let _ = window.set_focus();
                } else {
                    let mode = app
                        .try_state::<AppState>()
                        .and_then(|s| s.store.lock().ok().map(|st| read_desktop_state(&st).mode))
                        .unwrap_or_else(|| "window".to_string());
                    if mode == "desktop" {
                        let _ = apply_window_mode(app, &window, "window");
                    } else {
                        let _ = window.unminimize();
                        let _ = window.show();
                        let _ = window.set_focus();
                    }
                }
            }
        }))
        .setup(|app| {
            updater::cleanup_stale_update_files();
            let store = NoteStore::open_default()
                .expect("Không thể khởi tạo cơ sở dữ liệu SQLite cục bộ");
            let initial_desktop = read_desktop_state(&store);
            let initial_low_ram = read_low_ram_mode(&store);
            let startup_sync_url = store.should_auto_sync_holidays();

            app.manage(AppState {
                store: Mutex::new(store),
                is_quitting: AtomicBool::new(false),
                geometry_ready: AtomicBool::new(false),
                window_revealed: AtomicBool::new(false),
                tray_checks: Mutex::new(None),
                current_popup: Mutex::new(None),
                last_reminder_sig: Mutex::new(String::new()),
            });

            // Tạo động cửa sổ "main" để áp dụng đúng cờ WebView2 & transparent theo Chế độ Tiết kiệm RAM
            let browser_args = if initial_low_ram {
                WEBVIEW_ARGS_LOW_RAM
            } else {
                WEBVIEW_ARGS_NORMAL
            };
            let main_window = WebviewWindowBuilder::new(
                app,
                "main",
                WebviewUrl::App("index.html".into()),
            )
            .title("Lịch Việt & Ghi chú")
            .inner_size(1080.0, 660.0)
            .min_inner_size(420.0, 360.0)
            .resizable(true)
            .transparent(!initial_low_ram)
            .decorations(false)
            .shadow(false)
            .skip_taskbar(true)
            .visible(false)
            .center()
            .additional_browser_args(browser_args)
            .build()?;

            setup_tray(app.handle(), &initial_desktop)?;
            let initial_today = Local::now().date_naive();
            apply_today_icon(app.handle(), initial_today);

            // Cấu hình sẵn toàn bộ kiểu cửa sổ/widget ở trạng thái ẩn để KHÔNG chớp khung khi khởi động;
            // cửa sổ sẽ chỉ hiện mượt khi frontend render xong (gọi lệnh reveal_main_window).
            let _ = configure_window_mode(app.handle(), &main_window, &initial_desktop.mode, false);
            if let Some(state) = app.try_state::<AppState>() {
                state.geometry_ready.store(true, Ordering::SeqCst);
            }
            // Dự phòng an toàn: nếu sau 2.5s frontend chưa gọi reveal_main_window thì tự hiển thị
            {
                let app_handle = app.handle().clone();
                std::thread::spawn(move || {
                    std::thread::sleep(Duration::from_millis(2500));
                    if let Some(state) = app_handle.try_state::<AppState>() {
                        if !state.window_revealed.swap(true, Ordering::SeqCst) {
                            if let Some(window) = app_handle.get_webview_window("main") {
                                reveal_window_for_mode(&app_handle, &window);
                            }
                        }
                    }
                });
            }
            // Theo dõi qua 00:00 sang ngày mới: tự đổi số trên icon Taskbar + System Tray + báo UI cập nhật ô Hôm nay
            {
                let app_handle = app.handle().clone();
                std::thread::spawn(move || {
                    let mut last_date = initial_today;
                    loop {
                        std::thread::sleep(Duration::from_secs(30));
                        let now_date = Local::now().date_naive();
                        if now_date != last_date {
                            last_date = now_date;
                            apply_today_icon(&app_handle, now_date);
                            let _ = app_handle.emit(
                                "day-changed",
                                now_date.format("%Y-%m-%d").to_string(),
                            );
                        }
                    }
                });
            }
            // Đồng bộ ngầm ngày lễ từ GitHub nếu đã cấu hình & quá 12h (không làm chậm khởi động)
            if startup_sync_url.is_some() {
                let app_handle = app.handle().clone();
                std::thread::spawn(move || {
                    let _ = run_holiday_sync_blocking(&app_handle, None);
                });
            }
            // Vòng lặp ngầm kiểm tra ghi chú đến hạn nhắc nhở (kiểm tra lần đầu sau 3s, sau đó mỗi 20s)
            {
                let app_handle = app.handle().clone();
                std::thread::spawn(move || {
                    std::thread::sleep(Duration::from_secs(3));
                    evaluate_and_dispatch_reminders(&app_handle, true, false);
                    loop {
                        std::thread::sleep(Duration::from_secs(20));
                        evaluate_and_dispatch_reminders(&app_handle, false, false);
                    }
                });
            }
            // Thu gọn Working Set RAM sau khi khởi động xong (10s) và định kỳ mỗi 10 phút khi chạy nền
            std::thread::spawn(|| {
                std::thread::sleep(Duration::from_secs(10));
                platform::trim_process_memory_tree();
                loop {
                    std::thread::sleep(Duration::from_secs(600));
                    platform::trim_process_memory_tree();
                }
            });
            // Tự động sao lưu ngầm mỗi ngày 1 bản JSON (giữ 7 bản gần nhất) sau khi mở app 5 giây (0ms ảnh hưởng khởi động)
            {
                let app_handle = app.handle().clone();
                std::thread::spawn(move || {
                    std::thread::sleep(Duration::from_secs(5));
                    if let Some(state) = app_handle.try_state::<AppState>() {
                        if let Ok(store) = state.store.lock() {
                            let _ = store.run_daily_auto_backup(Local::now().date_naive(), 7);
                        }
                    }
                });
            }
            // Kiểm tra ngầm phiên bản mới trên GitHub Releases (sau 2 giây, không làm chậm khởi động)
            {
                let app_handle = app.handle().clone();
                std::thread::spawn(move || {
                    std::thread::sleep(Duration::from_secs(2));
                    if let Ok(info) = updater::check_github_release(updater::DEFAULT_GITHUB_REPO) {
                        if info.has_update {
                            let _ = app_handle.emit("app-update-available", &info);
                        }
                    }
                });
            }
            Ok(())
        })
        .on_window_event(|window, event| {
            if window.label() != "main" {
                return;
            }
            match event {
                WindowEvent::CloseRequested { api, .. } => {
                    let state = window.state::<AppState>();
                    if !state.is_quitting.load(Ordering::SeqCst) {
                        api.prevent_close();
                        let _ = window.hide();
                        std::thread::spawn(|| {
                            std::thread::sleep(Duration::from_millis(250));
                            platform::trim_process_memory_tree();
                        });
                    }
                }
                WindowEvent::Moved(_) | WindowEvent::Resized(_) => {
                    let state = window.state::<AppState>();
                    if !state.geometry_ready.load(Ordering::SeqCst) {
                        return;
                    }
                    if let Ok(store) = state.store.lock() {
                        if read_desktop_state(&store).mode == "desktop" {
                            if let Some(wv) = window.app_handle().get_webview_window("main") {
                                save_desktop_geometry(&store, &wv);
                            }
                        }
                    };
                }
                _ => {}
            }
        })
        .invoke_handler(tauri::generate_handler![
            get_app_info,
            get_changelog,
            mark_whats_new_seen,
            set_low_ram_mode,
            set_week_start,
            set_theme,
            set_background_settings,
            set_window_mode,
            set_desktop_opacity,
            set_desktop_locked,
            set_desktop_show_notes,
            set_autostart,
            reveal_main_window,
            hide_to_tray,
            quit_app,
            start_window_drag,
            get_month_grid,
            get_day_details,
            create_note,
            update_note,
            delete_note,
            toggle_pin_note,
            toggle_done_note,
            get_reminder_settings,
            save_reminder_settings,
            get_reminder_popup_data,
            snooze_reminder,
            dismiss_reminder,
            dismiss_all_reminders,
            complete_reminder_note,
            test_reminder_popup,
            focus_note_date,
            search_notes,
            get_summary,
            export_notes_backup,
            import_notes_backup,
            get_holiday_sync_status,
            save_holiday_sync_config,
            sync_holidays_now,
            import_holidays_json,
            clear_holiday_cache,
            check_app_update,
            download_and_install_update,
            open_data_folder,
            open_external_url,
        ])
        .run(tauri::generate_context!())
        .expect("Lỗi khởi chạy ứng dụng Lịch Việt & Ghi chú");
}
