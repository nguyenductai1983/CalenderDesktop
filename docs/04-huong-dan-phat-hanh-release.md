# 04. Hướng dẫn Tạo bản Release & Phát hành cho người dùng

Tài liệu này hướng dẫn từng bước quy trình **kiểm thử, cập nhật nhật ký, đóng gói và phát hành phiên bản mới** lên **GitHub Releases** để người dùng cuối nhận thông báo cập nhật tự động ngay trên phần mềm.

---

## 1. Sơ đồ quy trình phát hành tự động (CI/CD)

```mermaid
flowchart TD
    A["1. Hoàn tất code & Cập nhật CHANGELOG.md"] --> B["2. Kiểm tra nhanh tại máy<br/>(node --check + cargo test --workspace)"]
    B --> C["3. Chạy 1 lệnh phát hành:<br/>./release.sh 0.3.9 (hoặc release.bat 0.3.9)"]
    C --> D["Script tự động làm 5 việc:<br/>- Sửa version trong Cargo.toml & tauri.conf.json<br/>- Đồng bộ Cargo.lock (cargo update -w --offline)<br/>- git add . && git commit<br/>- git push nhánh main<br/>- Tạo tag v0.3.9 & git push origin v0.3.9"]
    D --> E["4. GitHub Actions (windows-latest) tự kích hoạt<br/>(.github/workflows/build-windows.yml)"]
    E --> F["Chạy cargo test --workspace<br/>+ cargo tauri build (MSVC chuẩn Windows)"]
    F --> G["5. Tự tạo GitHub Release mới nhất kèm 3 tệp:<br/>- LichVietNotes-portable.exe (1 file, không cần DLL)<br/>- Lich Viet Notes_X.Y.Z_x64-setup.exe (NSIS)<br/>- Lich Viet Notes_X.Y.Z_x64_en-US.msi (MSI)"]
    G --> H["6. Máy người dùng tự nhận thông báo 'Có bản mới':<br/>- Bản Portable: tự thay thế tại chỗ & tự mở lại<br/>- Bản Cài đặt: tự đóng app cũ & mở setup.exe"]
```

---

## 2. Quy trình phát hành chuẩn (4 bước)

### Bước 1 — Cập nhật `CHANGELOG.md` *(Rất quan trọng)*
Mở [CHANGELOG.md](../CHANGELOG.md) ở thư mục gốc và thêm mục cho phiên bản sắp phát hành (ví dụ `## [v0.3.9] - YYYY-MM-DD *(Bản mới nhất)*`).
- Lý do: Nội dung `CHANGELOG.md` được **nhúng trực tiếp vào file `.exe`** lúc biên dịch (`include_str!`), nên người dùng sẽ đọc đúng nội dung này trong hộp thoại **Có gì mới & Tính năng nổi bật** ngay khi nâng cấp xong.

### Bước 2 — Chạy kiểm thử tự động trước khi đẩy code
Mở terminal tại thư mục gốc dự án (`/home/tai/Shared/DEVApp/CalenderDesktop`) và chạy:
```bash
node --check apps/desktop/frontend/app.js
node --check apps/desktop/frontend/reminder.js
cargo test --workspace
```
Đảm bảo toàn bộ Unit Test báo `ok` và không có lỗi cú pháp JavaScript.

### Bước 3 — Chạy script phát hành tự động (`release.sh` / `release.bat`)
Quy ước đặt số phiên bản theo chuẩn **SemVer (`X.Y.Z`)**:
- Tăng **`Z`** (`0.3.8 → 0.3.9`): sửa lỗi, tối ưu nhỏ.
- Tăng **`Y`** (`0.3.9 → 0.4.0`): thêm tính năng lớn mới.
- Tăng **`X`** (`0.x.x → 1.0.0`): bản phát hành chính thức ổn định lớn.

Chạy lệnh tương ứng hệ điều hành của bạn:
```bash
# Trên Linux / macOS / Git Bash
./release.sh 0.3.9

# Hoặc kèm lời nhắn commit tùy chỉnh
./release.sh 0.3.9 "Sửa lỗi lưu ghi chú & cập nhật tài liệu release"
```
```bat
:: Trên Windows Command Prompt
release.bat 0.3.9
```

> **Lưu ý:** Nếu lần đầu chạy `./release.sh` báo `Permission denied`, cấp quyền thực thi một lần duy nhất: `chmod +x release.sh`.

### Bước 4 — Theo dõi GitHub Actions & kiểm tra Release
1. Mở trang theo dõi tiến trình build (~4–6 phút trên `windows-latest`):
   `https://github.com/nguyenductai1983/CalenderDesktop/actions`
2. Khi dấu tích xanh hoàn tất, mở trang phát hành:
   `https://github.com/nguyenductai1983/CalenderDesktop/releases`
3. Kiểm tra đủ 3 tệp đính kèm trong bản Release mới:
   - **`LichVietNotes-portable.exe`** — Khuyên gửi cho nhân viên muốn chép chạy ngay (build bằng `msvc`, **không cần `WebView2Loader.dll`**, dung lượng ~6–8 MB, hỗ trợ **tự cập nhật tại chỗ**).
   - **`Lich Viet Notes_X.Y.Z_x64-setup.exe`** — Bộ cài NSIS chuẩn Windows (tự tạo shortcut Start Menu/Desktop, có hook `hooks.nsh` tự tắt app cũ trước khi cài đè).
   - **`Lich Viet Notes_X.Y.Z_x64_en-US.msi`** — Bộ cài gói Windows Installer cho triển khai hàng loạt (IT/GPO).

---

## 3. Phân biệt bản test trên Linux (GNU) vs bản phát hành trên GitHub (MSVC)

| Tiêu chí | Build test từ Linux (`x86_64-pc-windows-gnu`) | Bản phát hành từ GitHub Actions (`x86_64-pc-windows-msvc`) |
| :--- | :--- | :--- |
| **Mục đích** | Biên dịch nhanh (~30 giây) để test thử ngay trên máy | Bản chính thức gửi cho toàn bộ người dùng cuối |
| **Cần `WebView2Loader.dll`?** | **Có** (MinGW link động) | **Không** (MSVC nhúng tĩnh `WebView2LoaderStatic.lib`) |
| **Đóng gói bộ cài `.msi` / `setup.exe`** | Chỉ ra file `.exe` đơn lẻ | Đủ cả `portable.exe`, `setup.exe` (NSIS) và `.msi` |
| **Dung lượng file `.exe`** | ~8 MB (đã bật `[profile.release]`) | ~6–7 MB |

**Lệnh build test nhanh trên Linux** *(nhớ `touch main.rs` nếu chỉ sửa HTML/CSS/JS hoặc `CHANGELOG.md` để Tauri đóng gói lại tài nguyên mới)*:
```bash
touch apps/desktop/src-tauri/src/main.rs
cargo build -p calender-desktop --target x86_64-pc-windows-gnu --release
cp ./target/x86_64-pc-windows-gnu/release/calender-desktop.exe /home/tai/Shared/calender-desktop.exe
```

---

## 4. Xử lý các lỗi thường gặp khi phát hành

### 4.1. Git hỏi đăng nhập / Device Activation mỗi lần push
Chuyển remote từ HTTPS sang **SSH** (sau khi đã thêm SSH Public Key vào GitHub Settings → SSH and GPG keys):
```bash
git remote set-url origin git@github.com:nguyenductai1983/CalenderDesktop.git
ssh -T git@github.com
```

### 4.2. Báo lỗi `Tag 'v0.3.9' đã tồn tại`
- **Khuyên dùng:** Chọn số phiên bản mới cao hơn (ví dụ `0.3.10`) để không gây xung đột lịch sử trên máy người dùng đã tải bản cũ.
- Chỉ xóa tag cũ nếu bản đó chưa gửi cho ai và GitHub Actions vừa bị lỗi giữa chừng:
  ```bash
  git tag -d v0.3.9
  git push origin :refs/tags/v0.3.9
  ```

### 4.3. Build lại nhưng giao diện HTML/CSS/JS hoặc `CHANGELOG.md` vẫn là bản cũ
Cargo không tự phát hiện thay đổi trong file tĩnh được nhúng qua macro `tauri::generate_context!()` / `include_str!`. Hãy chạy `touch apps/desktop/src-tauri/src/main.rs` trước khi `cargo build`.

### 4.4. Test thử bản `.exe` mới trên Windows nhưng vẫn thấy app cũ
Ứng dụng có chế độ **Single-Instance** (chỉ cho phép 1 phiên bản chạy cùng lúc) và thu gọn xuống khay hệ thống khi bấm `X`. Trước khi mở bản `.exe` mới để test, hãy bấm chuột phải vào icon lịch dưới **System Tray** → chọn **Thoát hoàn toàn**.
