use crate::error::StorageError;
use directories::ProjectDirs;
use rusqlite::Connection;
use std::fs;
use std::path::{Path, PathBuf};

pub struct NoteStore {
    pub(crate) conn: Connection,
    pub(crate) db_path: Option<PathBuf>,
}

/// Đường dẫn dự phòng trong `%APPDATA%` (chỉ dùng khi thư mục chương trình bị chỉ đọc, ví dụ `C:\Program Files`)
fn fallback_appdata_db_path() -> Result<PathBuf, StorageError> {
    let dirs = ProjectDirs::from("com", "Nguyen Tai", "CalenderDesktop")
        .ok_or(StorageError::DataDirUnavailable)?;
    let data_dir = dirs.data_dir();
    fs::create_dir_all(data_dir)?;
    Ok(data_dir.join("notes.db"))
}

/// Đường dẫn `%APPDATA%` cũ (`Company`) để tự động di chuyển dữ liệu nếu người dùng nâng cấp từ bản trước
fn legacy_company_appdata_db_path() -> Option<PathBuf> {
    let dirs = ProjectDirs::from("com", "Company", "CalenderDesktop")?;
    Some(dirs.data_dir().join("notes.db"))
}

/// Kiểm tra có quyền ghi tệp trong thư mục `dir` hay không
fn is_dir_writable(dir: &Path) -> bool {
    if fs::create_dir_all(dir).is_err() {
        return false;
    }
    let probe = dir.join(".write_probe.tmp");
    match fs::OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .open(&probe)
    {
        Ok(_) => {
            let _ = fs::remove_file(&probe);
            true
        }
        Err(_) => false,
    }
}

/// Xác định đường dẫn lưu trữ SQLite theo chế độ Portable-First:
/// 1. Ưu tiên lưu ngay trong thư mục chứa chương trình: `<thư_mục_chương_trình>/data/notes.db`
///    (nếu thư mục chương trình chưa có `notes.db` nhưng `%APPDATA%` có bản cũ thì tự copy sang để giữ nguyên ghi chú).
/// 2. Nếu thư mục chương trình không có quyền ghi (vd cài đặt ở `C:\Program Files`),
///    tự động dự phòng sang `%APPDATA%\Nguyen Tai\CalenderDesktop\data\notes.db` để không bao giờ lỗi.
pub fn default_db_path() -> Result<PathBuf, StorageError> {
    if let Ok(exe_path) = std::env::current_exe() {
        if let Some(exe_dir) = exe_path.parent() {
            let local_data_dir = exe_dir.join("data");
            if is_dir_writable(&local_data_dir) {
                let local_db = local_data_dir.join("notes.db");
                if !local_db.exists() {
                    if let Ok(appdata_db) = fallback_appdata_db_path() {
                        if appdata_db.exists() && appdata_db != local_db {
                            let _ = fs::copy(&appdata_db, &local_db);
                        }
                    }
                    if !local_db.exists() {
                        if let Some(legacy_db) = legacy_company_appdata_db_path() {
                            if legacy_db.exists() && legacy_db != local_db {
                                let _ = fs::copy(&legacy_db, &local_db);
                            }
                        }
                    }
                }
                return Ok(local_db);
            }
        }
    }

    let appdata_db = fallback_appdata_db_path()?;
    if !appdata_db.exists() {
        if let Some(legacy_db) = legacy_company_appdata_db_path() {
            if legacy_db.exists() && legacy_db != appdata_db {
                let _ = fs::copy(&legacy_db, &appdata_db);
            }
        }
    }
    Ok(appdata_db)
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
                reminder_enabled INTEGER NOT NULL DEFAULT 1,
                reminder_time TEXT,
                remind_before_days INTEGER NOT NULL DEFAULT 0,
                is_done INTEGER NOT NULL DEFAULT 0,
                search_normalized TEXT NOT NULL DEFAULT '',
                created_at TEXT NOT NULL,
                updated_at TEXT NOT NULL
            );

            CREATE INDEX IF NOT EXISTS idx_notes_solar_date
                ON notes (solar_date);

            CREATE INDEX IF NOT EXISTS idx_notes_lunar_recurring
                ON notes (is_lunar_recurring, lunar_month, lunar_day);

            CREATE TABLE IF NOT EXISTS reminder_logs (
                note_id INTEGER NOT NULL,
                occurrence_date TEXT NOT NULL,
                status TEXT NOT NULL,
                snooze_until TEXT,
                updated_at TEXT NOT NULL,
                PRIMARY KEY (note_id, occurrence_date),
                FOREIGN KEY (note_id) REFERENCES notes(id) ON DELETE CASCADE
            );

            CREATE TABLE IF NOT EXISTS app_settings (
                key TEXT PRIMARY KEY,
                value TEXT NOT NULL
            );
            ",
        )?;
        self.migrate_notes_reminder_columns()?;
        Ok(())
    }

    /// Tự động nâng cấp bảng `notes` cũ (từ phiên bản trước) bằng cách thêm các cột nhắc nhở nếu thiếu
    fn migrate_notes_reminder_columns(&self) -> Result<(), StorageError> {
        let mut stmt = self.conn.prepare("PRAGMA table_info(notes)")?;
        let existing_cols: Vec<String> = stmt
            .query_map([], |row| row.get::<_, String>(1))?
            .filter_map(Result::ok)
            .collect();

        let migrations = [
            (
                "reminder_enabled",
                "ALTER TABLE notes ADD COLUMN reminder_enabled INTEGER NOT NULL DEFAULT 1",
            ),
            (
                "reminder_time",
                "ALTER TABLE notes ADD COLUMN reminder_time TEXT",
            ),
            (
                "remind_before_days",
                "ALTER TABLE notes ADD COLUMN remind_before_days INTEGER NOT NULL DEFAULT 0",
            ),
            (
                "is_done",
                "ALTER TABLE notes ADD COLUMN is_done INTEGER NOT NULL DEFAULT 0",
            ),
        ];

        for (col, sql) in migrations {
            if !existing_cols.iter().any(|c| c == col) {
                self.conn.execute(sql, [])?;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_open_in_local_program_subdir() {
        let tmp_dir = std::env::temp_dir().join(format!(
            "calender_desktop_test_{}",
            std::process::id()
        ));
        let data_dir = tmp_dir.join("data");
        assert!(is_dir_writable(&data_dir));
        let db_file = data_dir.join("notes.db");

        let store = NoteStore::open(&db_file).unwrap();
        assert_eq!(store.db_path(), Some(db_file.as_path()));
        assert!(db_file.exists());

        let _ = fs::remove_dir_all(&tmp_dir);
    }
}
