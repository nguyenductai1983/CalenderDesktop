# Lịch Việt & Ghi chú (Windows Desktop - Rust)

Ứng dụng máy tính bàn Windows hỗ trợ **Dương lịch**, **Âm lịch Việt Nam (UTC+7)**, **Can Chi**, **ngày lễ Việt Nam** và **quản lý ghi chú lưu trữ bền vững bằng SQLite**.

## Kiến trúc dự án

- `crates/calendar-core`: Lõi thuần Rust chứa thuật toán chuyển đổi Dương lịch ↔ Âm lịch Việt Nam (thuật toán thiên văn Hồ Ngọc Đức, múi giờ `+7`), Can Chi, ngày lễ Việt Nam và chuẩn hóa tìm kiếm tiếng Việt không dấu.
- `crates/calendar-storage`: Tầng lưu trữ cục bộ bằng **SQLite (`rusqlite` bundled)**, tự động tạo bảng/migration, tìm kiếm tiếng Việt không dấu, lặp ghi chú theo ngày Âm lịch và sao lưu/khôi phục JSON.
- `apps/desktop`: Ứng dụng Desktop **Tauri v2** (backend 100% Rust + giao diện HTML/CSS/JS thuần chạy trên WebView2 của Windows, hoạt động 100% offline, tương thích hoàn hảo bộ gõ UniKey/EVKey).

## Dữ liệu ghi chú lưu ở đâu?

- **Windows & Linux**: Lưu trực tiếp ngay trong thư mục chạy của ứng dụng (cùng thư mục chứa file thực thi `calender-desktop.exe` / `calender-desktop`): `<thư_mục_chạy>/notes.db`.
- Bản sao lưu thủ công khi nhấn **Sao lưu**: lưu tự động tại thư mục `backups/` ngay cạnh tệp `notes.db` và tải thêm tệp `.json` ra máy.

## Chạy kiểm thử (Unit Tests)

```bash
cargo test --workspace
```

## Chạy ứng dụng ở chế độ phát triển

```bash
cargo run -p calender-desktop
```

## Biên dịch sang Windows (`.exe` / `.msi`)

### Cách 1: Build trực tiếp trên Windows 10/11
```powershell
cargo build -p calender-desktop --release
# File chạy độc lập tại: target\release\calender-desktop.exe
```
Để đóng gói bộ cài `.msi` / `.exe` (NSIS):
```powershell
cargo install tauri-cli --version "^2" --locked
cd apps\desktop\src-tauri
cargo tauri build
```

### Cách 2: Cross-compile sang Windows `.exe` ngay từ Linux
Yêu cầu cài target `x86_64-pc-windows-gnu` và `mingw-w64`:
```bash
cargo build -p calender-desktop --target x86_64-pc-windows-gnu --release
# File chạy Windows nằm tại: target/x86_64-pc-windows-gnu/release/calender-desktop.exe
```

### Cách 3: Tự động build trên GitHub Actions
Workflow [.github/workflows/build-windows.yml](.github/workflows/build-windows.yml) tự động chạy test và xuất file `.exe`, `.msi`, và NSIS installer trên `windows-latest`.
