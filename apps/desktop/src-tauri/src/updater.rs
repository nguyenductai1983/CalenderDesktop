use directories::UserDirs;
use serde::{Deserialize, Serialize};
use std::fs::{self, File};
use std::io::copy;
use std::path::PathBuf;
use std::time::Duration;

pub const DEFAULT_GITHUB_REPO: &str = "nguyenductai1983/CalenderDesktop";
pub const CURRENT_APP_VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateInfo {
    pub current_version: String,
    pub latest_version: String,
    pub has_update: bool,
    pub release_name: String,
    pub release_notes: String,
    pub release_url: String,
    pub download_url: Option<String>,
    pub asset_name: Option<String>,
    pub published_at: Option<String>,
}

#[derive(Debug, Deserialize)]
struct GithubAsset {
    name: String,
    browser_download_url: String,
}

#[derive(Debug, Deserialize)]
struct GithubRelease {
    tag_name: String,
    name: Option<String>,
    body: Option<String>,
    html_url: String,
    published_at: Option<String>,
    #[serde(default)]
    assets: Vec<GithubAsset>,
}

fn parse_semver(raw: &str) -> Option<(u64, u64, u64)> {
    let cleaned = raw.trim().trim_start_matches(['v', 'V']);
    let main_part = cleaned.split(['-', '+']).next()?;
    let mut parts = main_part.split('.');
    let major = parts.next()?.parse::<u64>().ok()?;
    let minor = parts.next().unwrap_or("0").parse::<u64>().ok()?;
    let patch = parts.next().unwrap_or("0").parse::<u64>().ok()?;
    Some((major, minor, patch))
}

pub fn is_newer_version(latest_tag: &str, current: &str) -> bool {
    match (parse_semver(latest_tag), parse_semver(current)) {
        (Some(latest), Some(curr)) => latest > curr,
        _ => false,
    }
}

/// Chọn tệp cài đặt Windows phù hợp nhất trong danh sách assets của GitHub Release:
/// Ưu tiên: 1. Bộ cài NSIS (*setup*.exe) -> 2. Bộ cài .msi -> 3. Tệp chạy độc lập .exe
fn pick_best_windows_asset(assets: &[GithubAsset]) -> Option<&GithubAsset> {
    assets
        .iter()
        .find(|a| {
            let n = a.name.to_lowercase();
            n.ends_with(".exe") && (n.contains("setup") || n.contains("installer"))
        })
        .or_else(|| assets.iter().find(|a| a.name.to_lowercase().ends_with(".msi")))
        .or_else(|| assets.iter().find(|a| a.name.to_lowercase().ends_with(".exe")))
}

pub fn check_github_release(repo: &str) -> Result<UpdateInfo, String> {
    let repo_clean = repo.trim().trim_matches('/');
    if repo_clean.is_empty() || !repo_clean.contains('/') {
        return Err("Tên repository GitHub không hợp lệ (định dạng: owner/repo)".to_string());
    }

    let api_url = format!("https://api.github.com/repos/{repo_clean}/releases/latest");
    let client = reqwest::blocking::Client::builder()
        .timeout(Duration::from_secs(10))
        .user_agent(format!("LichVietNotes/{CURRENT_APP_VERSION}"))
        .build()
        .map_err(|e| format!("Không khởi tạo được kết nối kiểm tra cập nhật: {e}"))?;

    let resp = client
        .get(&api_url)
        .header("Accept", "application/vnd.github+json")
        .send()
        .map_err(|e| format!("Không kết nối được tới GitHub Releases: {e}"))?;

    if resp.status().as_u16() == 404 {
        return Ok(UpdateInfo {
            current_version: CURRENT_APP_VERSION.to_string(),
            latest_version: CURRENT_APP_VERSION.to_string(),
            has_update: false,
            release_name: "Chưa có bản Release trên GitHub".to_string(),
            release_notes: String::new(),
            release_url: format!("https://github.com/{repo_clean}/releases"),
            download_url: None,
            asset_name: None,
            published_at: None,
        });
    }

    if !resp.status().is_success() {
        return Err(format!(
            "GitHub API trả về mã lỗi HTTP {}",
            resp.status()
        ));
    }

    let body_text = resp
        .text()
        .map_err(|e| format!("Lỗi đọc dữ liệu từ GitHub Releases: {e}"))?;
    let release: GithubRelease = serde_json::from_str(&body_text)
        .map_err(|e| format!("Lỗi đọc thông tin bản phát hành từ GitHub: {e}"))?;

    let latest_clean = release
        .tag_name
        .trim()
        .trim_start_matches(['v', 'V'])
        .to_string();
    let has_update = is_newer_version(&release.tag_name, CURRENT_APP_VERSION);
    let best_asset = pick_best_windows_asset(&release.assets);

    Ok(UpdateInfo {
        current_version: CURRENT_APP_VERSION.to_string(),
        latest_version: latest_clean,
        has_update,
        release_name: release
            .name
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| release.tag_name.clone()),
        release_notes: release.body.unwrap_or_default(),
        release_url: release.html_url,
        download_url: best_asset.map(|a| a.browser_download_url.clone()),
        asset_name: best_asset.map(|a| a.name.clone()),
        published_at: release.published_at,
    })
}

/// Tải bộ cài cập nhật từ GitHub Release về thư mục Downloads của người dùng
pub fn download_release_asset(download_url: &str, asset_name: &str) -> Result<PathBuf, String> {
    if !download_url.starts_with("https://") {
        return Err("Chỉ cho phép tải bản cập nhật qua kết nối an toàn HTTPS".to_string());
    }

    let safe_name: String = asset_name
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_'))
        .collect();
    let file_name = if safe_name.is_empty() {
        "LichVietNotes-update.exe".to_string()
    } else {
        safe_name
    };

    let target_dir = UserDirs::new()
        .and_then(|u| u.download_dir().map(|p| p.to_path_buf()))
        .unwrap_or_else(std::env::temp_dir);
    fs::create_dir_all(&target_dir)
        .map_err(|e| format!("Không tạo được thư mục tải xuống: {e}"))?;
    let target_path = target_dir.join(file_name);

    let client = reqwest::blocking::Client::builder()
        .timeout(Duration::from_secs(120))
        .user_agent(format!("LichVietNotes/{CURRENT_APP_VERSION}"))
        .build()
        .map_err(|e| format!("Không khởi tạo được trình tải cập nhật: {e}"))?;

    let mut resp = client
        .get(download_url)
        .send()
        .map_err(|e| format!("Tải tệp cập nhật thất bại: {e}"))?;

    if !resp.status().is_success() {
        return Err(format!(
            "Không tải được tệp cập nhật (HTTP {})",
            resp.status()
        ));
    }

    let mut out_file = File::create(&target_path)
        .map_err(|e| format!("Không tạo được tệp tải xuống trên máy: {e}"))?;
    copy(&mut resp, &mut out_file)
        .map_err(|e| format!("Lỗi ghi tệp cập nhật: {e}"))?;

    Ok(target_path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_version_comparison() {
        assert!(is_newer_version("v0.2.0", "0.1.0"));
        assert!(is_newer_version("v1.0.0", "0.9.9"));
        assert!(is_newer_version("0.1.1", "0.1.0"));
        assert!(!is_newer_version("v0.1.0", "0.1.0"));
        assert!(!is_newer_version("v0.0.9", "0.1.0"));
    }

    #[test]
    fn test_pick_best_windows_asset() {
        let assets = vec![
            GithubAsset {
                name: "LichVietNotes-portable.exe".into(),
                browser_download_url: "https://example.com/portable.exe".into(),
            },
            GithubAsset {
                name: "Lich.Viet.Notes_0.2.0_x64_en-US.msi".into(),
                browser_download_url: "https://example.com/app.msi".into(),
            },
            GithubAsset {
                name: "Lich.Viet.Notes_0.2.0_x64-setup.exe".into(),
                browser_download_url: "https://example.com/setup.exe".into(),
            },
        ];
        let picked = pick_best_windows_asset(&assets).unwrap();
        assert_eq!(picked.name, "Lich.Viet.Notes_0.2.0_x64-setup.exe");
    }
}
