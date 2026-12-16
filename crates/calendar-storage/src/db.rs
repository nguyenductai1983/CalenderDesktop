use crate::error::StorageError;
use directories::ProjectDirs;
use rusqlite::Connection;
use std::fs;
use std::path::{Path, PathBuf};

pub struct NoteStore {
    pub(crate) conn: Connection,
    pub(crate) db_path: Option<PathBuf>,
}

/// Trả về đường dẫn chuẩn lưu trữ SQLite:
/// - Windows: `%APPDATA%\Company\CalenderDesktop\data\notes.db`
/// - Linux: `~/.local/share/calenderdesktop/notes.db`
pub fn default_db_path() -> Result<PathBuf, StorageError> {
    let dirs = ProjectDirs::from("com", "Company", "CalenderDesktop")
        .ok_or(StorageError::DataDirUnavailable)?;
    let data_dir = dirs.data_dir();
    fs::create_dir_all(data_dir)?;
    Ok(data_dir.join("notes.db"))
}

impl NoteStore {
    pub fn open_default() -> Result<Self, StorageError> {
        let path = default_db_path()?;
        Self::open(&path)
    }

    pub fn open(path: &Path) -> Result<Self, StorageError> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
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
