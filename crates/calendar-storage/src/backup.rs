use crate::db::NoteStore;
use crate::error::StorageError;
use calendar_core::{normalize_vietnamese, Note, NoteFilter};
use chrono::{Local, NaiveDate};
use rusqlite::params;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackupPayload {
    pub version: u32,
    pub exported_at: String,
    pub notes: Vec<Note>,
}

impl NoteStore {
    pub fn export_json(&self) -> Result<String, StorageError> {
        let notes = self.search_notes(&NoteFilter::default())?;
        let payload = BackupPayload {
            version: 1,
            exported_at: Local::now().to_rfc3339(),
            notes,
        };
        Ok(serde_json::to_string_pretty(&payload)?)
    }

    pub fn import_json(
        &mut self,
        json_content: &str,
        replace_existing: bool,
    ) -> Result<usize, StorageError> {
        let payload: BackupPayload = serde_json::from_str(json_content)?;
        let tx = self.conn.transaction()?;

        if replace_existing {
            tx.execute("DELETE FROM notes", [])?;
        }

        let mut imported = 0usize;
        for note in &payload.notes {
            let title = note.title.trim();
            if title.is_empty() {
                continue;
            }
            let search_norm = normalize_vietnamese(&format!("{} {}", title, note.content));

            if !replace_existing {
                let exists: i64 = tx.query_row(
                    "SELECT COUNT(*) FROM notes WHERE title = ?1 AND solar_date = ?2 AND content = ?3",
                    params![title, note.solar_date, note.content],
                    |r| r.get(0),
                )?;
                if exists > 0 {
                    continue;
                }
            }

            tx.execute(
                "INSERT INTO notes (
                    title, content, solar_date,
                    is_lunar_recurring, lunar_day, lunar_month, is_leap_month,
                    color_tag, is_pinned,
                    reminder_enabled, reminder_time, remind_before_days, is_done,
                    search_normalized, created_at, updated_at
                ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16)",
                params![
                    title,
                    note.content,
                    note.solar_date,
                    if note.is_lunar_recurring { 1 } else { 0 },
                    note.lunar_day,
                    note.lunar_month,
                    if note.is_leap_month { 1 } else { 0 },
                    note.color_tag,
                    if note.is_pinned { 1 } else { 0 },
                    if note.reminder_enabled { 1 } else { 0 },
                    note.reminder_time,
                    note.remind_before_days.min(7),
                    if note.is_done { 1 } else { 0 },
                    search_norm,
                    note.created_at,
                    note.updated_at,
                ],
            )?;
            imported += 1;
        }

        tx.commit()?;
        Ok(imported)
    }

    /// Tự động sao lưu định kỳ mỗi ngày 1 bản JSON vào thư mục `backups/` cạnh `notes.db`
    /// và tự dọn các bản cũ để chỉ giữ tối đa `keep_max` bản gần nhất (mặc định 7 bản).
    pub fn run_daily_auto_backup(
        &self,
        today: NaiveDate,
        keep_max: usize,
    ) -> Result<Option<PathBuf>, StorageError> {
        let Some(db_path) = self.db_path() else {
            return Ok(None);
        };
        let Some(parent) = db_path.parent() else {
            return Ok(None);
        };
        if self.summary()?.total_notes == 0 {
            return Ok(None);
        }

        let backup_dir = parent.join("backups");
        let filename = format!("auto-backup-{}.json", today.format("%Y-%m-%d"));
        let target = backup_dir.join(&filename);
        if target.exists() {
            return Ok(None);
        }

        fs::create_dir_all(&backup_dir)?;
        let json = self.export_json()?;
        fs::write(&target, json)?;

        if keep_max > 0 {
            let mut auto_files: Vec<PathBuf> = fs::read_dir(&backup_dir)?
                .filter_map(Result::ok)
                .map(|e| e.path())
                .filter(|p| {
                    p.file_name()
                        .and_then(|n| n.to_str())
                        .map(|s| s.starts_with("auto-backup-") && s.ends_with(".json"))
                        .unwrap_or(false)
                })
                .collect();
            auto_files.sort();
            if auto_files.len() > keep_max {
                let to_remove = auto_files.len() - keep_max;
                for old in auto_files.into_iter().take(to_remove) {
                    let _ = fs::remove_file(old);
                }
            }
        }

        Ok(Some(target))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use calendar_core::NoteDraft;

    #[test]
    fn test_export_and_import_json() {
        let store1 = NoteStore::open_in_memory().unwrap();
        store1
            .create_note(&NoteDraft {
                title: "Sao lưu kiểm thử".into(),
                content: "Nội dung tiếng Việt đầy đủ dấu".into(),
                solar_date: "2026-12-16".into(),
                is_lunar_recurring: false,
                color_tag: "green".into(),
                is_pinned: false,
                reminder_enabled: true,
                reminder_time: Some("09:30".into()),
                remind_before_days: 1,
            })
            .unwrap();

        let json = store1.export_json().unwrap();

        let mut store2 = NoteStore::open_in_memory().unwrap();
        let count = store2.import_json(&json, false).unwrap();
        assert_eq!(count, 1);

        let count_dup = store2.import_json(&json, false).unwrap();
        assert_eq!(count_dup, 0);

        let notes = store2.notes_for_date("2026-12-16").unwrap();
        assert_eq!(notes.len(), 1);
        assert_eq!(notes[0].title, "Sao lưu kiểm thử");
    }

    #[test]
    fn test_daily_auto_backup_rotation() {
        let tmp_dir = std::env::temp_dir().join(format!(
            "calender_desktop_autobackup_{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&tmp_dir);
        let db_path = tmp_dir.join("notes.db");
        let store = NoteStore::open(&db_path).unwrap();

        let d1 = NaiveDate::from_ymd_opt(2026, 12, 17).unwrap();
        // Chưa có ghi chú -> không tạo file backup rỗng
        assert!(store.run_daily_auto_backup(d1, 2).unwrap().is_none());

        store
            .create_note(&NoteDraft {
                title: "Ghi chú mẫu".into(),
                content: "Dữ liệu quan trọng".into(),
                solar_date: "2026-12-17".into(),
                is_lunar_recurring: false,
                color_tag: "blue".into(),
                is_pinned: false,
                reminder_enabled: true,
                reminder_time: None,
                remind_before_days: 0,
            })
            .unwrap();

        // Ngày 17 tạo mới; gọi lại trong cùng ngày 17 sẽ bỏ qua (None)
        assert!(store.run_daily_auto_backup(d1, 2).unwrap().is_some());
        assert!(store.run_daily_auto_backup(d1, 2).unwrap().is_none());

        // Tạo tiếp ngày 18 & 19 với keep_max = 2 -> tự xóa ngày 17, chỉ giữ 18 & 19
        let d2 = NaiveDate::from_ymd_opt(2026, 12, 18).unwrap();
        let d3 = NaiveDate::from_ymd_opt(2026, 12, 19).unwrap();
        assert!(store.run_daily_auto_backup(d2, 2).unwrap().is_some());
        assert!(store.run_daily_auto_backup(d3, 2).unwrap().is_some());

        let backup_dir = tmp_dir.join("backups");
        assert!(!backup_dir.join("auto-backup-2026-12-17.json").exists());
        assert!(backup_dir.join("auto-backup-2026-12-18.json").exists());
        assert!(backup_dir.join("auto-backup-2026-12-19.json").exists());

        let _ = fs::remove_dir_all(&tmp_dir);
    }
}
