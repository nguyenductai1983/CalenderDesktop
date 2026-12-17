use crate::db::NoteStore;
use crate::error::StorageError;
use calendar_core::{normalize_vietnamese, Note, NoteFilter};
use chrono::Local;
use rusqlite::params;
use serde::{Deserialize, Serialize};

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
}
