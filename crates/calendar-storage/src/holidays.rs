use crate::db::NoteStore;
use crate::error::StorageError;
use calendar_core::{normalize_github_raw_url, RemoteHolidayFeed};
use chrono::{DateTime, Duration, Local};
use serde::{Deserialize, Serialize};

const KEY_URL: &str = "holiday_sync_url";
const KEY_AUTO: &str = "holiday_sync_auto";
const KEY_CACHED_JSON: &str = "holiday_cached_json";
const KEY_LAST_SYNC: &str = "holiday_last_sync_at";
const KEY_LAST_ERROR: &str = "holiday_last_error";

/// URL mặc định trỏ tới tệp `data/holidays.json` trên GitHub repository của dự án
pub const DEFAULT_HOLIDAY_SYNC_URL: &str =
    "https://raw.githubusercontent.com/nguyenductai1983/CalenderDesktop/main/data/holidays.json";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HolidaySyncStatus {
    pub url: String,
    pub auto_sync: bool,
    pub cached_count: usize,
    pub source_name: Option<String>,
    pub feed_updated_at: Option<String>,
    pub last_sync_at: Option<String>,
    pub last_error: Option<String>,
    pub replace_defaults: bool,
}

impl NoteStore {
    pub fn cached_holiday_feed(&self) -> Option<RemoteHolidayFeed> {
        let raw = self.get_setting(KEY_CACHED_JSON).ok().flatten()?;
        if raw.trim().is_empty() {
            return None;
        }
        serde_json::from_str::<RemoteHolidayFeed>(&raw).ok()
    }

    pub fn get_holiday_sync_status(&self) -> Result<HolidaySyncStatus, StorageError> {
        // Nếu người dùng chưa từng cấu hình (None), dùng URL mặc định trên GitHub;
        // nếu người dùng chủ động xóa trống (Some("")), tôn trọng để trống.
        let url = match self.get_setting(KEY_URL)? {
            Some(saved) => saved,
            None => DEFAULT_HOLIDAY_SYNC_URL.to_string(),
        };
        let auto_sync = self
            .get_setting(KEY_AUTO)?
            .map(|v| v != "false")
            .unwrap_or(true);
        let last_sync_at = self.get_setting(KEY_LAST_SYNC)?.filter(|s| !s.is_empty());
        let last_error = self.get_setting(KEY_LAST_ERROR)?.filter(|s| !s.is_empty());
        let cached = self.cached_holiday_feed();

        Ok(HolidaySyncStatus {
            url,
            auto_sync,
            cached_count: cached.as_ref().map(|f| f.holidays.len()).unwrap_or(0),
            source_name: cached.as_ref().and_then(|f| f.source_name.clone()),
            feed_updated_at: cached.as_ref().and_then(|f| f.updated_at.clone()),
            last_sync_at,
            last_error,
            replace_defaults: cached.as_ref().map(|f| f.replace_defaults).unwrap_or(false),
        })
    }

    pub fn set_holiday_sync_config(
        &self,
        raw_url: &str,
        auto_sync: bool,
    ) -> Result<HolidaySyncStatus, StorageError> {
        let normalized = normalize_github_raw_url(raw_url);
        self.set_setting(KEY_URL, &normalized)?;
        self.set_setting(KEY_AUTO, if auto_sync { "true" } else { "false" })?;
        self.get_holiday_sync_status()
    }

    pub fn save_cached_holiday_feed(
        &self,
        raw_json: &str,
    ) -> Result<HolidaySyncStatus, StorageError> {
        let mut feed: RemoteHolidayFeed = serde_json::from_str(raw_json)?;
        feed.holidays.retain(|r| r.is_valid());
        let sanitized = serde_json::to_string(&feed)?;
        let now = Local::now().to_rfc3339();

        self.set_setting(KEY_CACHED_JSON, &sanitized)?;
        self.set_setting(KEY_LAST_SYNC, &now)?;
        self.set_setting(KEY_LAST_ERROR, "")?;
        self.get_holiday_sync_status()
    }

    pub fn record_holiday_sync_error(&self, message: &str) -> Result<HolidaySyncStatus, StorageError> {
        self.set_setting(KEY_LAST_ERROR, message)?;
        self.get_holiday_sync_status()
    }

    pub fn clear_cached_holiday_feed(&self) -> Result<HolidaySyncStatus, StorageError> {
        self.set_setting(KEY_CACHED_JSON, "")?;
        self.set_setting(KEY_LAST_SYNC, "")?;
        self.set_setting(KEY_LAST_ERROR, "")?;
        self.get_holiday_sync_status()
    }

    /// Trả về URL cần tự động đồng bộ ngầm nếu bật `auto_sync`, có URL hợp lệ,
    /// và đã quá 12 giờ kể từ lần đồng bộ thành công gần nhất (hoặc chưa đồng bộ lần nào).
    pub fn should_auto_sync_holidays(&self) -> Option<String> {
        let status = self.get_holiday_sync_status().ok()?;
        if !status.auto_sync || status.url.trim().is_empty() {
            return None;
        }
        if let Some(last) = &status.last_sync_at {
            if let Ok(dt) = DateTime::parse_from_rfc3339(last) {
                let elapsed = Local::now().signed_duration_since(dt.with_timezone(&Local));
                if elapsed < Duration::hours(12) {
                    return None;
                }
            }
        }
        Some(status.url)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveDate;

    #[test]
    fn test_holiday_cache_and_month_grid_merge() {
        let store = NoteStore::open_in_memory().unwrap();
        let cfg = store
            .set_holiday_sync_config(
                "https://github.com/company/cal/blob/main/data/holidays.json",
                true,
            )
            .unwrap();
        assert_eq!(
            cfg.url,
            "https://raw.githubusercontent.com/company/cal/main/data/holidays.json"
        );
        assert!(store.should_auto_sync_holidays().is_some());

        let json = r#"{
            "version": 1,
            "updated_at": "2026-12-16",
            "source_name": "Lịch Công ty 2026",
            "replace_defaults": false,
            "holidays": [
                { "name": "Nghỉ liền kề Quốc khánh", "solar_date": "2026-09-01", "kind": "public_holiday" },
                { "name": "Invalid rule without date", "kind": "company" }
            ]
        }"#;
        let status = store.save_cached_holiday_feed(json).unwrap();
        assert_eq!(status.cached_count, 1);
        assert_eq!(status.source_name.as_deref(), Some("Lịch Công ty 2026"));
        // Vừa đồng bộ xong -> chưa cần auto-sync ngay
        assert!(store.should_auto_sync_holidays().is_none());

        let today = NaiveDate::from_ymd_opt(2026, 9, 1).unwrap();
        let grid = store.month_grid_with_notes(2026, 9, today).unwrap();
        let sep1 = grid.days.iter().find(|d| d.solar_date == "2026-09-01").unwrap();
        assert!(sep1
            .holidays
            .iter()
            .any(|h| h.name == "Nghỉ liền kề Quốc khánh"));
        // Ngày 2/9 mặc định vẫn được giữ nguyên (replace_defaults = false)
        let sep2 = grid.days.iter().find(|d| d.solar_date == "2026-09-02").unwrap();
        assert!(sep2
            .holidays
            .iter()
            .any(|h| h.name == "Quốc khánh Việt Nam 2/9"));
    }
}
