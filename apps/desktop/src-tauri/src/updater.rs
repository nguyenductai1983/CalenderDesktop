use directories::UserDirs;
use serde::{Deserialize, Serialize};
use std::fs::{self, File};
use std::io::{copy, Read, Write};
use std::path::{Path, PathBuf};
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
    /// True khi đang chạy bản Portable và có tệp portable.exe để tự thay thế tại chỗ (không cần trình cài đặt)
    pub is_portable_update: bool,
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

fn is_dir_writable(dir: &Path) -> bool {
    let probe = dir.join(".update_write_probe.tmp");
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

/// Kiểm tra ứng dụng hiện tại có đang chạy ở chế độ Portable hay không:
/// - Không có `uninstall.exe` (do bộ cài NSIS tạo ra) nằm cùng thư mục
/// - Không nằm trong thư mục cài đặt hệ thống (`Program Files`, `AppData\Local\Programs`)
/// - Thư mục chứa file `.exe` có quyền ghi để thay thế tại chỗ
pub fn is_portable_install() -> bool {
    let Ok(exe_path) = std::env::current_exe() else {
        return false;
    };
    let Some(exe_dir) = exe_path.parent() else {
        return false;
    };

    if exe_dir.join("uninstall.exe").exists() {
        return false;
    }

    let lower_path = exe_dir.to_string_lossy().to_lowercase();
    if lower_path.contains("\\program files")
        || lower_path.contains("/program files")
        || lower_path.contains("\\appdata\\local\\programs")
    {
        return false;
    }

    is_dir_writable(exe_dir)
}

/// Dọn tệp tạm `.new` còn sót lại nếu lần cập nhật Portable trước đó bị gián đoạn
pub fn cleanup_stale_update_files() {
    if let Ok(exe_path) = std::env::current_exe() {
        let staged = staged_portable_path(&exe_path);
        if staged.exists() {
            let _ = fs::remove_file(staged);
        }
    }
}

fn staged_portable_path(current_exe: &Path) -> PathBuf {
    let mut os = current_exe.as_os_str().to_os_string();
    os.push(".new");
    PathBuf::from(os)
}

fn is_installer_exe_name(lower_name: &str) -> bool {
    lower_name.contains("setup") || lower_name.contains("installer")
}

/// Chọn tệp Windows phù hợp nhất trong danh sách assets của GitHub Release:
/// - Nếu đang chạy Portable (`prefer_portable = true`): ưu tiên `*portable*.exe` -> `.exe` không phải setup -> fallback bộ cài.
/// - Nếu là bản cài đặt (`prefer_portable = false`): ưu tiên NSIS (`*setup*.exe`) -> `.msi` -> `.exe`.
/// Trả về `(asset, is_portable_binary)`.
fn pick_best_windows_asset(
    assets: &[GithubAsset],
    prefer_portable: bool,
) -> (Option<&GithubAsset>, bool) {
    if prefer_portable {
        if let Some(portable) = assets.iter().find(|a| {
            let n = a.name.to_lowercase();
            n.ends_with(".exe") && n.contains("portable")
        }) {
            return (Some(portable), true);
        }
        if let Some(standalone) = assets.iter().find(|a| {
            let n = a.name.to_lowercase();
            n.ends_with(".exe") && !is_installer_exe_name(&n)
        }) {
            return (Some(standalone), true);
        }
    }

    let installer = assets
        .iter()
        .find(|a| {
            let n = a.name.to_lowercase();
            n.ends_with(".exe") && is_installer_exe_name(&n)
        })
        .or_else(|| assets.iter().find(|a| a.name.to_lowercase().ends_with(".msi")))
        .or_else(|| assets.iter().find(|a| a.name.to_lowercase().ends_with(".exe")));

    (installer, false)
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
            is_portable_update: false,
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
    let prefer_portable = is_portable_install();
    let (best_asset, is_portable_update) =
        pick_best_windows_asset(&release.assets, prefer_portable);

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
        is_portable_update,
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

/// Kiểm tra tệp tải về đúng chuẩn Windows PE (.exe) bằng 2 byte đầu "MZ" và dung lượng hợp lệ
fn validate_windows_pe_file(path: &Path) -> Result<(), String> {
    let meta = fs::metadata(path).map_err(|e| format!("Không đọc được tệp cập nhật: {e}"))?;
    if meta.len() < 500_000 {
        return Err("Tệp cập nhật tải về quá nhỏ hoặc bị lỗi mạng".to_string());
    }
    let mut f = File::open(path).map_err(|e| format!("Không mở được tệp cập nhật: {e}"))?;
    let mut magic = [0u8; 2];
    f.read_exact(&mut magic)
        .map_err(|e| format!("Không đọc được tiêu đề tệp thực thi: {e}"))?;
    if &magic != b"MZ" {
        return Err("Tệp tải về không phải định dạng .exe hợp lệ của Windows".to_string());
    }
    Ok(())
}

/// Tải tệp Portable `.exe` mới vào ngay cạnh tệp `.exe` hiện tại (`<tên>.exe.new`)
/// để sẵn sàng thay thế tại chỗ sau khi app thoát, không cần chạy trình cài đặt.
pub fn download_portable_update_file(download_url: &str) -> Result<(PathBuf, PathBuf), String> {
    if !download_url.starts_with("https://") {
        return Err("Chỉ cho phép tải bản cập nhật qua kết nối an toàn HTTPS".to_string());
    }

    let current_exe = std::env::current_exe()
        .map_err(|e| format!("Không xác định được vị trí tệp chương trình hiện tại: {e}"))?;
    let staged_path = staged_portable_path(&current_exe);

    let client = reqwest::blocking::Client::builder()
        .timeout(Duration::from_secs(120))
        .user_agent(format!("LichVietNotes/{CURRENT_APP_VERSION}"))
        .build()
        .map_err(|e| format!("Không khởi tạo được trình tải cập nhật: {e}"))?;

    let mut resp = client
        .get(download_url)
        .send()
        .map_err(|e| format!("Tải bản Portable mới thất bại: {e}"))?;

    if !resp.status().is_success() {
        return Err(format!(
            "Không tải được bản Portable mới (HTTP {})",
            resp.status()
        ));
    }

    {
        let mut out_file = File::create(&staged_path)
            .map_err(|e| format!("Không có quyền ghi tệp tạm cạnh chương trình: {e}"))?;
        copy(&mut resp, &mut out_file)
            .map_err(|e| format!("Lỗi ghi tệp cập nhật Portable: {e}"))?;
        out_file
            .flush()
            .map_err(|e| format!("Lỗi hoàn tất ghi tệp cập nhật: {e}"))?;
    }

    if let Err(err) = validate_windows_pe_file(&staged_path) {
        let _ = fs::remove_file(&staged_path);
        return Err(err);
    }

    Ok((current_exe, staged_path))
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
                browser_download_url: "https://github.com/nguyenductai1983/CalenderDesktop/releases".into(),
            },
            GithubAsset {
                name: "Lich.Viet.Notes_0.2.0_x64_en-US.msi".into(),
                browser_download_url: "https://github.com/nguyenductai1983/CalenderDesktop/releases".into(),
            },
            GithubAsset {
                name: "Lich.Viet.Notes_0.2.0_x64-setup.exe".into(),
                browser_download_url: "https://github.com/nguyenductai1983/CalenderDesktop/releases".into(),
            },
        ];
        // Chế độ bản cài đặt: ưu tiên setup.exe
        let (picked_inst, is_port_inst) = pick_best_windows_asset(&assets, false);
        assert_eq!(picked_inst.unwrap().name, "Lich.Viet.Notes_0.2.0_x64-setup.exe");
        assert!(!is_port_inst);

        // Chế độ Portable: ưu tiên LichVietNotes-portable.exe để tự cập nhật tại chỗ
        let (picked_port, is_port_flag) = pick_best_windows_asset(&assets, true);
        assert_eq!(picked_port.unwrap().name, "LichVietNotes-portable.exe");
        assert!(is_port_flag);
    }
}
