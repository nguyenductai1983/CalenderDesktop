use crate::db::NoteStore;
use crate::error::StorageError;
use calendar_core::models::build_month_grid_with_options;
use calendar_core::{
    convert_solar_to_lunar, normalize_vietnamese, DueReminder, MonthGrid, Note, NoteDraft,
    NoteFilter, NoteSummary, NoteUpdate, ReminderSettings, VIETNAM_TIMEZONE,
};
use chrono::{DateTime, Datelike, Duration, Local, NaiveDate};
use rusqlite::{params, Row};
use std::collections::{HashMap, HashSet};

fn parse_solar_date(date_str: &str) -> Result<NaiveDate, StorageError> {
    NaiveDate::parse_from_str(date_str, "%Y-%m-%d")
        .map_err(|_| StorageError::InvalidDate(date_str.to_string()))
}

pub fn normalize_reminder_time(raw: Option<&str>) -> Option<String> {
    let trimmed = raw?.trim();
    if trimmed.is_empty() {
        return None;
    }
    let mut parts = trimmed.split(':');
    let hh = parts.next()?.parse::<u32>().ok()?;
    let mm = parts.next()?.parse::<u32>().ok()?;
    if parts.next().is_some() || hh > 23 || mm > 59 {
        return None;
    }
    Some(format!("{hh:02}:{mm:02}"))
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
        reminder_enabled: row.get::<_, i64>(10)? != 0,
        reminder_time: row.get::<_, Option<String>>(11)?,
        remind_before_days: row.get::<_, u32>(12).unwrap_or(0),
        is_done: row.get::<_, i64>(13)? != 0,
        created_at: row.get(14)?,
        updated_at: row.get(15)?,
    })
}

const SELECT_NOTE_COLS: &str = "
    id, title, content, solar_date,
    is_lunar_recurring, lunar_day, lunar_month, is_leap_month,
    color_tag, is_pinned,
    reminder_enabled, reminder_time, remind_before_days, is_done,
    created_at, updated_at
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
        let reminder_time = normalize_reminder_time(draft.reminder_time.as_deref());
        let remind_before_days = draft.remind_before_days.min(7);

        self.conn.execute(
            "INSERT INTO notes (
                title, content, solar_date,
                is_lunar_recurring, lunar_day, lunar_month, is_leap_month,
                color_tag, is_pinned,
                reminder_enabled, reminder_time, remind_before_days, is_done,
                search_normalized, created_at, updated_at
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, 0, ?13, ?14, ?15)",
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
                if draft.reminder_enabled { 1 } else { 0 },
                reminder_time,
                remind_before_days,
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
        let reminder_time = normalize_reminder_time(update.reminder_time.as_deref());
        let remind_before_days = update.remind_before_days.min(7);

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
                reminder_enabled = ?10,
                reminder_time = ?11,
                remind_before_days = ?12,
                is_done = ?13,
                search_normalized = ?14,
                updated_at = ?15
             WHERE id = ?16",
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
                if update.reminder_enabled { 1 } else { 0 },
                reminder_time,
                remind_before_days,
                if update.is_done { 1 } else { 0 },
                search_norm,
                now,
                update.id,
            ],
        )?;

        if affected == 0 {
            return Err(StorageError::NotFound(update.id));
        }

        // Xóa trạng thái dismissed/snoozed của ngày hôm nay nếu người dùng vừa chỉnh sửa lịch nhắc
        let today_str = Local::now().date_naive().format("%Y-%m-%d").to_string();
        let _ = self.conn.execute(
            "DELETE FROM reminder_logs WHERE note_id = ?1 AND occurrence_date = ?2 AND status IN ('dismissed', 'snoozed')",
            params![update.id, today_str],
        );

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

    pub fn toggle_done(&self, id: i64) -> Result<Note, StorageError> {
        let now = Local::now().to_rfc3339();
        let affected = self.conn.execute(
            "UPDATE notes SET is_done = CASE WHEN is_done = 0 THEN 1 ELSE 0 END, updated_at = ?1 WHERE id = ?2",
            params![now, id],
        )?;
        if affected == 0 {
            return Err(StorageError::NotFound(id));
        }
        self.get_note(id)
    }

    pub fn get_reminder_settings(&self) -> ReminderSettings {
        let defaults = ReminderSettings::default();
        let enabled = self
            .get_setting("reminder_global_enabled")
            .ok()
            .flatten()
            .map(|v| v != "false")
            .unwrap_or(defaults.enabled);
        let default_time = self
            .get_setting("reminder_default_time")
            .ok()
            .flatten()
            .and_then(|v| normalize_reminder_time(Some(&v)))
            .unwrap_or(defaults.default_time);
        let sound_enabled = self
            .get_setting("reminder_sound")
            .ok()
            .flatten()
            .map(|v| v != "false")
            .unwrap_or(defaults.sound_enabled);
        let startup_popup = self
            .get_setting("reminder_on_startup")
            .ok()
            .flatten()
            .map(|v| v != "false")
            .unwrap_or(defaults.startup_popup);

        ReminderSettings {
            enabled,
            default_time,
            sound_enabled,
            startup_popup,
        }
    }

    pub fn save_reminder_settings(
        &self,
        settings: &ReminderSettings,
    ) -> Result<ReminderSettings, StorageError> {
        let clean_time =
            normalize_reminder_time(Some(&settings.default_time)).unwrap_or_else(|| "08:00".into());
        self.set_setting(
            "reminder_global_enabled",
            if settings.enabled { "true" } else { "false" },
        )?;
        self.set_setting("reminder_default_time", &clean_time)?;
        self.set_setting(
            "reminder_sound",
            if settings.sound_enabled { "true" } else { "false" },
        )?;
        self.set_setting(
            "reminder_on_startup",
            if settings.startup_popup { "true" } else { "false" },
        )?;
        Ok(self.get_reminder_settings())
    }

    fn get_reminder_log(
        &self,
        note_id: i64,
        date_key: &str,
    ) -> Result<Option<(String, Option<String>)>, StorageError> {
        let mut stmt = self.conn.prepare(
            "SELECT status, snooze_until FROM reminder_logs WHERE note_id = ?1 AND occurrence_date = ?2",
        )?;
        let mut rows = stmt.query_map(params![note_id, date_key], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, Option<String>>(1)?))
        })?;
        match rows.next() {
            Some(r) => Ok(Some(r?)),
            None => Ok(None),
        }
    }

    fn upsert_reminder_log(
        &self,
        note_id: i64,
        date_key: &str,
        status: &str,
        snooze_until: Option<&str>,
    ) -> Result<(), StorageError> {
        let now = Local::now().to_rfc3339();
        self.conn.execute(
            "INSERT INTO reminder_logs (note_id, occurrence_date, status, snooze_until, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5)
             ON CONFLICT(note_id, occurrence_date) DO UPDATE SET
                status = excluded.status,
                snooze_until = excluded.snooze_until,
                updated_at = excluded.updated_at",
            params![note_id, date_key, status, snooze_until, now],
        )?;
        Ok(())
    }

    /// Đóng nhắc nhở cho ngày hôm nay (không làm phiền lại trong ngày hôm nay)
    pub fn dismiss_reminder_for_day(
        &self,
        note_id: i64,
        today: NaiveDate,
    ) -> Result<(), StorageError> {
        let day_key = today.format("%Y-%m-%d").to_string();
        self.upsert_reminder_log(note_id, &day_key, "dismissed", None)
    }

    /// Hoãn nhắc nhở thêm `minutes` phút tính từ `now`
    pub fn snooze_reminder(
        &self,
        note_id: i64,
        now: DateTime<Local>,
        minutes: i64,
    ) -> Result<(), StorageError> {
        let clamped = minutes.clamp(1, 24 * 60);
        let until = (now + Duration::minutes(clamped)).to_rfc3339();
        let day_key = now.date_naive().format("%Y-%m-%d").to_string();
        self.upsert_reminder_log(note_id, &day_key, "snoozed", Some(&until))
    }

    /// Đánh dấu hoàn thành từ Popup nhắc nhở:
    /// - Ghi chú Dương lịch 1 lần: đặt `notes.is_done = 1`
    /// - Ghi chú lặp Âm lịch hằng năm: ghi nhận `done` cho kỳ `occurrence_date` năm nay để sang năm vẫn nhắc lại
    pub fn complete_reminder(
        &self,
        note_id: i64,
        occurrence_date: &str,
    ) -> Result<Note, StorageError> {
        let note = self.get_note(note_id)?;
        if note.is_lunar_recurring {
            self.upsert_reminder_log(note_id, occurrence_date, "done", None)?;
            let today_str = Local::now().date_naive().format("%Y-%m-%d").to_string();
            if today_str != occurrence_date {
                self.upsert_reminder_log(note_id, &today_str, "dismissed", None)?;
            }
            Ok(note)
        } else {
            let now = Local::now().to_rfc3339();
            self.conn.execute(
                "UPDATE notes SET is_done = 1, updated_at = ?1 WHERE id = ?2",
                params![now, note_id],
            )?;
            self.upsert_reminder_log(note_id, occurrence_date, "done", None)?;
            self.get_note(note_id)
        }
    }

    /// Quét toàn bộ ghi chú đến hạn nhắc nhở tại thời điểm `now` (hỗ trợ Dương lịch, lặp Âm lịch & nhắc trước 0..7 ngày).
    /// Khi `startup_bypass_time = true` (lúc vừa mở máy & bật `startup_popup`), các ghi chú hôm nay không đặt giờ riêng sẽ nhắc ngay.
    pub fn due_reminders(
        &self,
        now: DateTime<Local>,
        startup_bypass_time: bool,
    ) -> Result<Vec<DueReminder>, StorageError> {
        let settings = self.get_reminder_settings();
        if !settings.enabled {
            return Ok(Vec::new());
        }

        let today = now.date_naive();
        let today_str = today.format("%Y-%m-%d").to_string();
        let now_hm = now.format("%H:%M").to_string();

        let mut seen_note_ids: HashSet<i64> = HashSet::new();
        let mut due_list: Vec<DueReminder> = Vec::new();

        for offset in 0..=7u32 {
            let target_date = today + Duration::days(offset as i64);
            let occ_str = target_date.format("%Y-%m-%d").to_string();
            let notes = self.notes_for_date(&occ_str)?;
            if notes.is_empty() {
                continue;
            }
            let lunar = convert_solar_to_lunar(
                target_date.day(),
                target_date.month(),
                target_date.year(),
                VIETNAM_TIMEZONE,
            );
            let lunar_label = lunar.short_label();

            for note in notes {
                if !note.reminder_enabled || note.is_done {
                    continue;
                }
                if offset > note.remind_before_days {
                    continue;
                }
                if seen_note_ids.contains(&note.id) {
                    continue;
                }

                // Kiểm tra đã hoàn thành kỳ sự kiện này chưa (quan trọng với ghi chú lặp Âm lịch)
                if let Some((occ_status, _)) = self.get_reminder_log(note.id, &occ_str)? {
                    if occ_status == "done" {
                        seen_note_ids.insert(note.id);
                        continue;
                    }
                }

                // Kiểm tra trạng thái của ngày hôm nay (dismissed / snoozed)
                let today_log = self.get_reminder_log(note.id, &today_str)?;
                let mut snooze_expired = false;
                if let Some((status, snooze_until)) = today_log {
                    if status == "dismissed" || status == "done" {
                        seen_note_ids.insert(note.id);
                        continue;
                    }
                    if status == "snoozed" {
                        if let Some(until_str) = snooze_until {
                            if let Ok(until_dt) = DateTime::parse_from_rfc3339(&until_str) {
                                if now < until_dt.with_timezone(&Local) {
                                    seen_note_ids.insert(note.id);
                                    continue;
                                } else {
                                    snooze_expired = true;
                                }
                            }
                        }
                    }
                }

                let effective_time = note
                    .reminder_time
                    .clone()
                    .unwrap_or_else(|| settings.default_time.clone());

                let should_trigger = if snooze_expired {
                    true
                } else if offset == 0
                    && startup_bypass_time
                    && settings.startup_popup
                    && note.reminder_time.is_none()
                {
                    true
                } else {
                    now_hm >= effective_time
                };

                if should_trigger {
                    seen_note_ids.insert(note.id);
                    due_list.push(DueReminder {
                        note,
                        occurrence_date: occ_str.clone(),
                        days_until: offset,
                        lunar_label: lunar_label.clone(),
                        effective_time,
                    });
                }
            }
        }

        due_list.sort_by(|a, b| {
            a.days_until
                .cmp(&b.days_until)
                .then_with(|| a.effective_time.cmp(&b.effective_time))
                .then_with(|| b.note.is_pinned.cmp(&a.note.is_pinned))
        });

        Ok(due_list)
    }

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

    pub fn month_grid_with_notes(
        &self,
        year: i32,
        month: u32,
        today: NaiveDate,
    ) -> Result<MonthGrid, StorageError> {
        let cached_holidays = self.cached_holiday_feed();
        let start_on_sunday = self
            .get_setting("week_start")
            .ok()
            .flatten()
            .map(|v| v == "sun")
            .unwrap_or(false);
        let mut grid = build_month_grid_with_options(
            year,
            month,
            today,
            cached_holidays.as_ref(),
            start_on_sunday,
        )
        .ok_or_else(|| StorageError::InvalidDate(format!("{year:04}-{month:02}-01")))?;

        let start_date = grid.days.first().map(|d| d.solar_date.clone()).unwrap_or_default();
        let end_date = grid.days.last().map(|d| d.solar_date.clone()).unwrap_or_default();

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
                reminder_enabled: true,
                reminder_time: Some("09:00".into()),
                remind_before_days: 0,
            })
            .unwrap();

        assert_eq!(created.title, "Họp giao ban đầu tuần");
        assert!(created.is_pinned);
        assert_eq!(created.reminder_time.as_deref(), Some("09:00"));

        let found = store
            .search_notes(&NoteFilter {
                query: Some("hop dau tuan".into()),
                ..Default::default()
            })
            .unwrap();
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].id, created.id);

        let updated = store
            .update_note(&NoteUpdate {
                id: created.id,
                title: "Họp tổng kết năm".into(),
                content: "Báo cáo doanh thu".into(),
                solar_date: "2026-12-16".into(),
                is_lunar_recurring: false,
                color_tag: "red".into(),
                is_pinned: false,
                reminder_enabled: true,
                reminder_time: Some("14:30".into()),
                remind_before_days: 1,
                is_done: false,
            })
            .unwrap();
        assert_eq!(updated.color_tag, "red");
        assert!(!updated.is_pinned);
        assert_eq!(updated.reminder_time.as_deref(), Some("14:30"));
        assert_eq!(updated.remind_before_days, 1);

        store.delete_note(created.id).unwrap();
        assert!(store.notes_for_date("2026-12-16").unwrap().is_empty());
    }

    #[test]
    fn test_lunar_recurring_note_across_years() {
        let store = NoteStore::open_in_memory().unwrap();
        store
            .create_note(&NoteDraft {
                title: "Chúc Tết đầu năm".into(),
                content: "Gửi lời chúc Tết toàn thể nhân viên".into(),
                solar_date: "2025-01-29".into(),
                is_lunar_recurring: true,
                color_tag: "amber".into(),
                is_pinned: true,
                reminder_enabled: true,
                reminder_time: None,
                remind_before_days: 1,
            })
            .unwrap();

        let notes_2026 = store.notes_for_date("2026-02-17").unwrap();
        assert_eq!(notes_2026.len(), 1);
        assert_eq!(notes_2026[0].title, "Chúc Tết đầu năm");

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

    #[test]
    fn test_due_reminders_time_early_snooze_and_done() {
        use chrono::TimeZone;

        let store = NoteStore::open_in_memory().unwrap();
        let note_timed = store
            .create_note(&NoteDraft {
                title: "Họp phòng kỹ thuật".into(),
                content: "Mang tài liệu kiến trúc".into(),
                solar_date: "2026-12-17".into(),
                is_lunar_recurring: false,
                color_tag: "purple".into(),
                is_pinned: false,
                reminder_enabled: true,
                reminder_time: Some("09:30".into()),
                remind_before_days: 0,
            })
            .unwrap();

        let note_early = store
            .create_note(&NoteDraft {
                title: "Ký hợp đồng năm mới".into(),
                content: "Chuẩn bị hồ sơ".into(),
                solar_date: "2026-12-18".into(),
                is_lunar_recurring: false,
                color_tag: "red".into(),
                is_pinned: true,
                reminder_enabled: true,
                reminder_time: None,
                remind_before_days: 1,
            })
            .unwrap();

        // Lúc 08:30 ngày 17/12: note_early (nhắc trước 1 ngày, giờ mặc định 08:00) đến hạn; note_timed (09:30) chưa đến hạn
        let dt_0830 = Local
            .with_ymd_and_hms(2026, 12, 17, 8, 30, 0)
            .single()
            .unwrap();
        let due1 = store.due_reminders(dt_0830, false).unwrap();
        assert_eq!(due1.len(), 1);
        assert_eq!(due1[0].note.id, note_early.id);
        assert_eq!(due1[0].days_until, 1);

        // Lúc 09:30: cả 2 ghi chú cùng đến hạn
        let dt_0930 = Local
            .with_ymd_and_hms(2026, 12, 17, 9, 30, 0)
            .single()
            .unwrap();
        let due2 = store.due_reminders(dt_0930, false).unwrap();
        assert_eq!(due2.len(), 2);

        // Hoãn note_timed 15 phút -> 09:40 chưa nhắc lại, 09:46 nhắc lại
        store.snooze_reminder(note_timed.id, dt_0930, 15).unwrap();
        let dt_0940 = Local
            .with_ymd_and_hms(2026, 12, 17, 9, 40, 0)
            .single()
            .unwrap();
        assert!(!store
            .due_reminders(dt_0940, false)
            .unwrap()
            .iter()
            .any(|d| d.note.id == note_timed.id));

        let dt_0946 = Local
            .with_ymd_and_hms(2026, 12, 17, 9, 46, 0)
            .single()
            .unwrap();
        assert!(store
            .due_reminders(dt_0946, false)
            .unwrap()
            .iter()
            .any(|d| d.note.id == note_timed.id));

        // Đánh dấu hoàn thành note_timed -> ngừng nhắc
        store.complete_reminder(note_timed.id, "2026-12-17").unwrap();
        assert!(!store
            .due_reminders(dt_0946, false)
            .unwrap()
            .iter()
            .any(|d| d.note.id == note_timed.id));

        // Đóng hôm nay cho note_early -> hết nhắc trong ngày 17, nhưng sang ngày 18 (đúng ngày) vẫn nhắc lại
        store
            .dismiss_reminder_for_day(note_early.id, dt_0946.date_naive())
            .unwrap();
        assert!(store.due_reminders(dt_0946, false).unwrap().is_empty());

        let dt_next_day = Local
            .with_ymd_and_hms(2026, 12, 18, 8, 5, 0)
            .single()
            .unwrap();
        let due_next = store.due_reminders(dt_next_day, false).unwrap();
        assert_eq!(due_next.len(), 1);
        assert_eq!(due_next[0].note.id, note_early.id);
        assert_eq!(due_next[0].days_until, 0);
    }

    #[test]
    fn test_legacy_db_migration_and_lunar_done_per_year() {
        use chrono::TimeZone;

        // Giả lập tệp notes.db bản cũ (chưa có cột reminder_*)
        let tmp = std::env::temp_dir().join(format!(
            "calender_desktop_legacy_mig_{}.db",
            std::process::id()
        ));
        let _ = std::fs::remove_file(&tmp);
        {
            let conn = rusqlite::Connection::open(&tmp).unwrap();
            conn.execute_batch(
                "CREATE TABLE notes (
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
                INSERT INTO notes (title, content, solar_date, is_lunar_recurring, lunar_day, lunar_month, is_leap_month, color_tag, is_pinned, search_normalized, created_at, updated_at)
                VALUES ('Giỗ tổ tiên', 'Chuẩn bị lễ', '2025-01-29', 1, 1, 1, 0, 'amber', 1, 'gio to tien', '2025-01-01T00:00:00Z', '2025-01-01T00:00:00Z');",
            )
            .unwrap();
        }

        // Mở bằng NoteStore mới -> tự nâng cấp schema không mất dữ liệu cũ
        let store = NoteStore::open(&tmp).unwrap();
        let notes = store.notes_for_date("2026-02-17").unwrap();
        assert_eq!(notes.len(), 1);
        assert!(notes[0].reminder_enabled);
        assert!(!notes[0].is_done);

        // Hoàn thành kỳ năm 2026 (2026-02-17) -> năm 2026 ngừng nhắc, năm 2027 (2027-02-06 = Mùng 1 Tết) vẫn tự nhắc lại!
        store.complete_reminder(notes[0].id, "2026-02-17").unwrap();
        let dt_2026 = Local
            .with_ymd_and_hms(2026, 2, 17, 9, 0, 0)
            .single()
            .unwrap();
        assert!(store.due_reminders(dt_2026, false).unwrap().is_empty());

        let dt_2027 = Local
            .with_ymd_and_hms(2027, 2, 6, 9, 0, 0)
            .single()
            .unwrap();
        let due_2027 = store.due_reminders(dt_2027, false).unwrap();
        assert_eq!(due_2027.len(), 1);
        assert_eq!(due_2027[0].occurrence_date, "2027-02-06");

        let _ = std::fs::remove_file(&tmp);
    }
}
