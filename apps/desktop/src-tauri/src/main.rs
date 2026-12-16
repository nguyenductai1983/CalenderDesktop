#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use calendar_core::models::build_calendar_day;
use calendar_core::{
    CalendarDay, MonthGrid, Note, NoteDraft, NoteFilter, NoteSummary, NoteUpdate,
};
use calendar_storage::NoteStore;
use chrono::{Local, NaiveDate};
use serde::Serialize;
use std::fs;
use std::path::PathBuf;
use std::sync::Mutex;
use tauri::State;

struct AppState {
    store: Mutex<NoteStore>,
}

#[derive(Debug, Serialize)]
struct DayDetailsResponse {
    day: CalendarDay,
    notes: Vec<Note>,
}

#[derive(Debug, Serialize)]
struct AppInfo {
    today: String,
    db_path: String,
    theme: String,
}

#[derive(Debug, Serialize)]
struct BackupFileResult {
    file_path: String,
    json_content: String,
}

fn lock_store<'a>(state: &'a State<'_, AppState>) -> Result<std::sync::MutexGuard<'a, NoteStore>, String> {
    state
        .store
        .lock()
        .map_err(|_| "Không thể truy cập cơ sở dữ liệu (lock poisoned)".to_string())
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

    Ok(AppInfo {
        today,
        db_path,
        theme,
    })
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
    let mut day = build_calendar_day(date, true, today);
    day.note_count = notes.len();
    for n in &notes {
        if !day.note_colors.contains(&n.color_tag) && day.note_colors.len() < 4 {
            day.note_colors.push(n.color_tag.clone());
        }
    }
    Ok(DayDetailsResponse { day, notes })
}

#[tauri::command]
fn create_note(draft: NoteDraft, state: State<'_, AppState>) -> Result<Note, String> {
    let store = lock_store(&state)?;
    store.create_note(&draft).map_err(|e| e.to_string())
}

#[tauri::command]
fn update_note(update: NoteUpdate, state: State<'_, AppState>) -> Result<Note, String> {
    let store = lock_store(&state)?;
    store.update_note(&update).map_err(|e| e.to_string())
}

#[tauri::command]
fn delete_note(id: i64, state: State<'_, AppState>) -> Result<(), String> {
    let store = lock_store(&state)?;
    store.delete_note(id).map_err(|e| e.to_string())
}

#[tauri::command]
fn toggle_pin_note(id: i64, state: State<'_, AppState>) -> Result<Note, String> {
    let store = lock_store(&state)?;
    store.toggle_pin(id).map_err(|e| e.to_string())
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
            let backup_dir = if parent.as_os_str().is_empty() {
                PathBuf::from("backups")
            } else {
                parent.join("backups")
            };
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

fn main() {
    let store = NoteStore::open_default()
        .expect("Không thể khởi tạo cơ sở dữ liệu SQLite cục bộ");

    tauri::Builder::default()
        .manage(AppState {
            store: Mutex::new(store),
        })
        .invoke_handler(tauri::generate_handler![
            get_app_info,
            set_theme,
            get_month_grid,
            get_day_details,
            create_note,
            update_note,
            delete_note,
            toggle_pin_note,
            search_notes,
            get_summary,
            export_notes_backup,
            import_notes_backup,
        ])
        .run(tauri::generate_context!())
        .expect("Lỗi khởi chạy ứng dụng Lịch Việt & Ghi chú");
}
