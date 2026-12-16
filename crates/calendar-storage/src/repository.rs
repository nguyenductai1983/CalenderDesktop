use crate::db::NoteStore;
use crate::error::StorageError;
use calendar_core::models::build_month_grid;
use calendar_core::{
    convert_solar_to_lunar, normalize_vietnamese, MonthGrid, Note, NoteDraft, NoteFilter,
    NoteSummary, NoteUpdate, VIETNAM_TIMEZONE,
};
use chrono::{Datelike, Local, NaiveDate};
use rusqlite::{params, Row};
use std::collections::HashMap;

fn parse_solar_date(date_str: &str) -> Result<NaiveDate, StorageError> {
    NaiveDate::parse_from_str(date_str, "%Y-%m-%d")
        .map_err(|_| StorageError::InvalidDate(date_str.to_string()))
}

fn map_note_row(row: &Row<'_>) -> rusqlite::Result<Note> {
    Ok(Note {
        id: row.get(0)?,
        title: row.get(1)?,
        content: row.get(2)?,
        solar_date: row.get(3)?,
        is_lunar_recurring: row.get::<_, i64>(4)? != 0,
        lunar_day: row.get::<_, Option<u32>>(5)?,
        lunar_month: row.get::<_, Option<u32>>(6)?,
        is_leap_month: row.get::<_, i64>(7)? != 0,
        color_tag: row.get(8)?,
        is_pinned: row.get::<_, i64>(9)? != 0,
        created_at: row.get(10)?,
        updated_at: row.get(11)?,
    })
}

const SELECT_NOTE_COLS: &str = "
    id, title, content, solar_date,
    is_lunar_recurring, lunar_day, lunar_month, is_leap_month,
    color_tag, is_pinned, created_at, updated_at
";

impl NoteStore {
    pub fn create_note(&self, draft: &NoteDraft) -> Result<Note, StorageError> {
        let title = draft.title.trim();
        if title.is_empty() {
            return Err(StorageError::EmptyTitle);
        }
        let date = parse_solar_date(&draft.solar_date)?;
        let lunar = convert_solar_to_lunar(date.day(), date.month(), date.year(), VIETNAM_TIMEZONE);
        let now = Local::now().to_rfc3339();
        let color = if draft.color_tag.trim().is_empty() {
            "blue"
        } else {
            draft.color_tag.trim()
        };
        let search_norm = normalize_vietnamese(&format!("{} {}", title, draft.content));

        self.conn.execute(
            "INSERT INTO notes (
                title, content, solar_date,
                is_lunar_recurring, lunar_day, lunar_month, is_leap_month,
                color_tag, is_pinned, search_normalized, created_at, updated_at
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)",
            params![
                title,
                draft.content.trim_end(),
                draft.solar_date,
                if draft.is_lunar_recurring { 1 } else { 0 },
                lunar.day,
                lunar.month,
                if lunar.is_leap { 1 } else { 0 },
                color,
                if draft.is_pinned { 1 } else { 0 },
                search_norm,
                now,
                now,
            ],
        )?;

        let id = self.conn.last_insert_rowid();
        self.get_note(id)
    }

    pub fn get_note(&self, id: i64) -> Result<Note, StorageError> {
        let sql = format!("SELECT {SELECT_NOTE_COLS} FROM notes WHERE id = ?1");
        let mut stmt = self.conn.prepare(&sql)?;
        let mut rows = stmt.query_map(params![id], map_note_row)?;
        match rows.next() {
            Some(row) => Ok(row?),
            None => Err(StorageError::NotFound(id)),
        }
    }

    pub fn update_note(&self, update: &NoteUpdate) -> Result<Note, StorageError> {
        let title = update.title.trim();
        if title.is_empty() {
            return Err(StorageError::EmptyTitle);
        }
        let date = parse_solar_date(&update.solar_date)?;
        let lunar = convert_solar_to_lunar(date.day(), date.month(), date.year(), VIETNAM_TIMEZONE);
        let now = Local::now().to_rfc3339();
        let color = if update.color_tag.trim().is_empty() {
            "blue"
        } else {
            update.color_tag.trim()
        };
        let search_norm = normalize_vietnamese(&format!("{} {}", title, update.content));

        let affected = self.conn.execute(
            "UPDATE notes SET
                title = ?1,
                content = ?2,
                solar_date = ?3,
                is_lunar_recurring = ?4,
                lunar_day = ?5,
                lunar_month = ?6,
                is_leap_month = ?7,
                color_tag = ?8,
                is_pinned = ?9,
                search_normalized = ?10,
                updated_at = ?11
             WHERE id = ?12",
            params![
                title,
                update.content.trim_end(),
                update.solar_date,
                if update.is_lunar_recurring { 1 } else { 0 },
                lunar.day,
                lunar.month,
                if lunar.is_leap { 1 } else { 0 },
                color,
                if update.is_pinned { 1 } else { 0 },
                search_norm,
                now,
                update.id,
            ],
        )?;

        if affected == 0 {
            return Err(StorageError::NotFound(update.id));
        }

        self.get_note(update.id)
    }

    pub fn delete_note(&self, id: i64) -> Result<(), StorageError> {
        let affected = self
            .conn
            .execute("DELETE FROM notes WHERE id = ?1", params![id])?;
        if affected == 0 {
            return Err(StorageError::NotFound(id));
        }
        Ok(())
    }

    pub fn toggle_pin(&self, id: i64) -> Result<Note, StorageError> {
        let now = Local::now().to_rfc3339();
        let affected = self.conn.execute(
            "UPDATE notes SET is_pinned = CASE WHEN is_pinned = 0 THEN 1 ELSE 0 END, updated_at = ?1 WHERE id = ?2",
            params![now, id],
        )?;
        if affected == 0 {
            return Err(StorageError::NotFound(id));
        }
        self.get_note(id)
    }

    /// Lấy toàn bộ ghi chú của một ngày (bao gồm cả ghi chú gắn trực tiếp ngày dương lịch
    /// và ghi chú lặp lại hằng năm theo ngày âm lịch trùng với ngày đó)
    pub fn notes_for_date(&self, solar_date: &str) -> Result<Vec<Note>, StorageError> {
        let date = parse_solar_date(solar_date)?;
        let lunar = convert_solar_to_lunar(date.day(), date.month(), date.year(), VIETNAM_TIMEZONE);

        let sql = format!(
            "SELECT {SELECT_NOTE_COLS} FROM notes
             WHERE solar_date = ?1
                OR (is_lunar_recurring = 1 AND lunar_month = ?2 AND lunar_day = ?3 AND is_leap_month = ?4)
             ORDER BY is_pinned DESC, updated_at DESC, id DESC"
        );
        let mut stmt = self.conn.prepare(&sql)?;
        let rows = stmt.query_map(
            params![
                solar_date,
                lunar.month,
                lunar.day,
                if lunar.is_leap { 1 } else { 0 }
            ],
            map_note_row,
        )?;
        let mut out = Vec::new();
        for r in rows {
            out.push(r?);
        }
        Ok(out)
    }

    /// Tạo lưới lịch tháng kèm số lượng & màu chỉ báo ghi chú trên từng ô ngày
    pub fn month_grid_with_notes(
        &self,
        year: i32,
        month: u32,
        today: NaiveDate,
    ) -> Result<MonthGrid, StorageError> {
        let mut grid = build_month_grid(year, month, today)
            .ok_or_else(|| StorageError::InvalidDate(format!("{year:04}-{month:02}-01")))?;

        let start_date = grid.days.first().map(|d| d.solar_date.clone()).unwrap_or_default();
        let end_date = grid.days.last().map(|d| d.solar_date.clone()).unwrap_or_default();

        // 1. Lấy các ghi chú trực tiếp trong phạm vi 42 ngày
        let mut direct_map: HashMap<String, Vec<(i64, String)>> = HashMap::new();
        {
            let mut stmt = self.conn.prepare(
                "SELECT id, solar_date, color_tag FROM notes
                 WHERE solar_date >= ?1 AND solar_date <= ?2
                 ORDER BY is_pinned DESC, id DESC",
            )?;
            let rows = stmt.query_map(params![start_date, end_date], |row| {
                Ok((
                    row.get::<_, i64>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                ))
            })?;
            for r in rows {
                let (id, sdate, color) = r?;
                direct_map.entry(sdate).or_default().push((id, color));
            }
        }

        // 2. Lấy các ghi chú lặp lại hằng năm theo Âm lịch
        let mut lunar_recurring: Vec<(i64, u32, u32, bool, String)> = Vec::new();
        {
            let mut stmt = self.conn.prepare(
                "SELECT id, lunar_month, lunar_day, is_leap_month, color_tag FROM notes
                 WHERE is_lunar_recurring = 1 AND lunar_month IS NOT NULL AND lunar_day IS NOT NULL",
            )?;
            let rows = stmt.query_map([], |row| {
                Ok((
                    row.get::<_, i64>(0)?,
                    row.get::<_, u32>(1)?,
                    row.get::<_, u32>(2)?,
                    row.get::<_, i64>(3)? != 0,
                    row.get::<_, String>(4)?,
                ))
            })?;
            for r in rows {
                lunar_recurring.push(r?);
            }
        }

        for day in &mut grid.days {
            let mut seen_ids = Vec::new();
            let mut colors = Vec::new();

            if let Some(entries) = direct_map.get(&day.solar_date) {
                for (id, color) in entries {
                    seen_ids.push(*id);
                    if !colors.contains(color) && colors.len() < 4 {
                        colors.push(color.clone());
                    }
                }
            }

            for (id, lm, ld, leap, color) in &lunar_recurring {
                if *lm == day.lunar.month
                    && *ld == day.lunar.day
                    && *leap == day.lunar.is_leap
                    && !seen_ids.contains(id)
                {
                    seen_ids.push(*id);
                    if !colors.contains(color) && colors.len() < 4 {
                        colors.push(color.clone());
                    }
                }
            }

            day.note_count = seen_ids.len();
            day.note_colors = colors;
        }

        Ok(grid)
    }

    /// Tìm kiếm & xem lại tất cả ghi chú (hỗ trợ tiếng Việt không dấu, lọc theo nhãn, tháng/năm, ghim)
    pub fn search_notes(&self, filter: &NoteFilter) -> Result<Vec<Note>, StorageError> {
        let mut clauses: Vec<String> = Vec::new();
        let mut bind_values: Vec<String> = Vec::new();

        if let Some(q) = &filter.query {
            let norm = normalize_vietnamese(q.trim());
            for token in norm.split_whitespace() {
                clauses.push("search_normalized LIKE ?".to_string());
                bind_values.push(format!("%{token}%"));
            }
        }

        if let Some(tag) = &filter.color_tag {
            if !tag.trim().is_empty() && tag != "all" {
                clauses.push("color_tag = ?".to_string());
                bind_values.push(tag.trim().to_string());
            }
        }

        if let Some(year) = filter.year {
            let prefix = match filter.month {
                Some(month) => format!("{year:04}-{month:02}-%"),
                None => format!("{year:04}-%"),
            };
            clauses.push("solar_date LIKE ?".to_string());
            bind_values.push(prefix);
        }

        if filter.pinned_only {
            clauses.push("is_pinned = 1".to_string());
        }

        let where_sql = if clauses.is_empty() {
            String::new()
        } else {
            format!("WHERE {}", clauses.join(" AND "))
        };

        let sql = format!(
            "SELECT {SELECT_NOTE_COLS} FROM notes {where_sql}
             ORDER BY is_pinned DESC, solar_date DESC, updated_at DESC, id DESC"
        );

        let mut stmt = self.conn.prepare(&sql)?;
        let params_refs: Vec<&dyn rusqlite::ToSql> = bind_values
            .iter()
            .map(|v| v as &dyn rusqlite::ToSql)
            .collect();
        let rows = stmt.query_map(params_refs.as_slice(), map_note_row)?;

        let mut results = Vec::new();
        for r in rows {
            results.push(r?);
        }
        Ok(results)
    }

    pub fn summary(&self) -> Result<NoteSummary, StorageError> {
        let total: usize = self
            .conn
            .query_row("SELECT COUNT(*) FROM notes", [], |r| r.get(0))?;
        let pinned: usize = self.conn.query_row(
            "SELECT COUNT(*) FROM notes WHERE is_pinned = 1",
            [],
            |r| r.get(0),
        )?;
        let lunar_recurring: usize = self.conn.query_row(
            "SELECT COUNT(*) FROM notes WHERE is_lunar_recurring = 1",
            [],
            |r| r.get(0),
        )?;
        Ok(NoteSummary {
            total_notes: total,
            pinned_notes: pinned,
            lunar_recurring_notes: lunar_recurring,
        })
    }

    pub fn get_setting(&self, key: &str) -> Result<Option<String>, StorageError> {
        let mut stmt = self
            .conn
            .prepare("SELECT value FROM app_settings WHERE key = ?1")?;
        let mut rows = stmt.query_map(params![key], |row| row.get::<_, String>(0))?;
        match rows.next() {
            Some(val) => Ok(Some(val?)),
            None => Ok(None),
        }
    }

    pub fn set_setting(&self, key: &str, value: &str) -> Result<(), StorageError> {
        self.conn.execute(
            "INSERT INTO app_settings (key, value) VALUES (?1, ?2)
             ON CONFLICT(key) DO UPDATE SET value = excluded.value",
            params![key, value],
        )?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_crud_and_vietnamese_search() {
        let store = NoteStore::open_in_memory().unwrap();
        let created = store
            .create_note(&NoteDraft {
                title: "Họp giao ban đầu tuần".into(),
                content: "Kiểm tra tiến độ dự án công ty quý IV".into(),
                solar_date: "2026-12-16".into(),
                is_lunar_recurring: false,
                color_tag: "blue".into(),
                is_pinned: true,
            })
            .unwrap();

        assert_eq!(created.title, "Họp giao ban đầu tuần");
        assert!(created.is_pinned);

        // Tìm kiếm không dấu tiếng Việt
        let found = store
            .search_notes(&NoteFilter {
                query: Some("hop dau tuan".into()),
                ..Default::default()
            })
            .unwrap();
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].id, created.id);

        // Cập nhật ghi chú
        let updated = store
            .update_note(&NoteUpdate {
                id: created.id,
                title: "Họp tổng kết năm".into(),
                content: "Báo cáo doanh thu".into(),
                solar_date: "2026-12-16".into(),
                is_lunar_recurring: false,
                color_tag: "red".into(),
                is_pinned: false,
            })
            .unwrap();
        assert_eq!(updated.color_tag, "red");
        assert!(!updated.is_pinned);

        // Xóa ghi chú
        store.delete_note(created.id).unwrap();
        assert!(store.notes_for_date("2026-12-16").unwrap().is_empty());
    }

    #[test]
    fn test_lunar_recurring_note_across_years() {
        let store = NoteStore::open_in_memory().unwrap();
        // Tạo ghi chú ngày Mùng 1 Tết 2025 (29/01/2025) lặp theo Âm lịch
        store
            .create_note(&NoteDraft {
                title: "Chúc Tết đầu năm".into(),
                content: "Gửi lời chúc Tết toàn thể nhân viên".into(),
                solar_date: "2025-01-29".into(),
                is_lunar_recurring: true,
                color_tag: "amber".into(),
                is_pinned: true,
            })
            .unwrap();

        // Kiểm tra năm 2026: Mùng 1 Tết là 17/02/2026 -> phải tự động hiện ghi chú lặp Âm lịch!
        let notes_2026 = store.notes_for_date("2026-02-17").unwrap();
        assert_eq!(notes_2026.len(), 1);
        assert_eq!(notes_2026[0].title, "Chúc Tết đầu năm");

        // Kiểm tra month_grid_with_notes cho tháng 2/2026
        let today = NaiveDate::from_ymd_opt(2026, 2, 17).unwrap();
        let grid = store.month_grid_with_notes(2026, 2, today).unwrap();
        let tet_day = grid
            .days
            .iter()
            .find(|d| d.solar_date == "2026-02-17")
            .unwrap();
        assert_eq!(tet_day.note_count, 1);
        assert_eq!(tet_day.note_colors, vec!["amber"]);
    }
}
