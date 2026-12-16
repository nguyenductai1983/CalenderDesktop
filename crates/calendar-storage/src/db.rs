use crate::error::StorageError;
use rusqlite::Connection;
use std::fs;
use std::path::{Path, PathBuf};

pub struct NoteStore {
    pub(crate) conn: Connection,
    pub(crate) db_path: Option<PathBuf>,
}

/// Trả về đường dẫn lưu trữ SQLite ngay tại thư mục chứa tệp thực thi đang chạy
/// (dự phòng sang thư mục làm việc hiện tại nếu không lấy được đường dẫn tệp thực thi):
/// - `<thư_mục_chạy>/notes.db`
pub fn default_db_path() -> Result<PathBuf, StorageError> {
    let app_dir = std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(Path::to_path_buf))
        .or_else(|| std::env::current_dir().ok())
        .ok_or(StorageError::DataDirUnavailable)?;

    fs::create_dir_all(&app_dir)?;
    Ok(app_dir.join("notes.db"))
}

impl NoteStore {
    pub fn open_default() -> Result<Self, StorageError> {
        let path = default_db_path()?;
        Self::open(&path)
    }

    pub fn open(path: &Path) -> Result<Self, StorageError> {
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                fs::create_dir_all(parent)?;
            }
        }
        let conn = Connection::open(path)?;
        let store = Self {
            conn,
            db_path: Some(path.to_path_buf()),
        };
        store.configure_and_migrate()?;
        Ok(store)
    }

    pub fn open_in_memory() -> Result<Self, StorageError> {
        let conn = Connection::open_in_memory()?;
        let store = Self {
            conn,
            db_path: None,
        };
        store.configure_and_migrate()?;
        Ok(store)
    }

    pub fn db_path(&self) -> Option<&Path> {
        self.db_path.as_deref()
    }

    fn configure_and_migrate(&self) -> Result<(), StorageError> {
        self.conn.execute_batch(
            "
            PRAGMA journal_mode = WAL;
            PRAGMA synchronous = NORMAL;
            PRAGMA foreign_keys = ON;

            CREATE TABLE IF NOT EXISTS notes (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                title TEXT NOT NULL,
                content TEXT NOT NULL DEFAULT '',
                solar_date TEXT NOT NULL,
                is_lunar_recurring INTEGER NOT NULL DEFAULT 0,
                lunar_day INTEGER,
                lunar_month INTEGER,
                is_leap_month INTEGER NOT NULL DEFAULT 0,
                color_tag TEXT NOT NULL DEFAULT 'blue',
                is_pinned INTEGER NOT NULL DEFAULT 0,
                search_normalized TEXT NOT NULL DEFAULT '',
                created_at TEXT NOT NULL,
                updated_at TEXT NOT NULL
            );

            CREATE INDEX IF NOT EXISTS idx_notes_solar_date
                ON notes (solar_date);

            CREATE INDEX IF NOT EXISTS idx_notes_lunar_recurring
                ON notes (is_lunar_recurring, lunar_month, lunar_day);

            CREATE TABLE IF NOT EXISTS app_settings (
                key TEXT PRIMARY KEY,
                value TEXT NOT NULL
            );
            ",
        )?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_db_path_is_in_executable_dir() {
        let db_path = default_db_path().unwrap();
        let expected_dir = std::env::current_exe()
            .unwrap()
            .parent()
            .unwrap()
            .to_path_buf();

        assert_eq!(db_path, expected_dir.join("notes.db"));
    }
}
