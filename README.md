# Lịch Việt & Ghi chú (Windows Desktop - Rust)

Ứng dụng máy tính bàn Windows hỗ trợ **Dương lịch**, **Âm lịch Việt Nam (UTC+7)**, **Can Chi**, **ngày lễ Việt Nam**, **quản lý ghi chú lưu trữ bằng SQLite**, **chế độ kép Ghim nền Desktop ↔ Cửa sổ đầy đủ**, **System Tray (khay hệ thống)** và **tự khởi động cùng Windows**.

## Tính năng nổi bật

- **Dương lịch & Âm lịch Việt Nam chuẩn (UTC+7)**: Thuật toán thiên văn Hồ Ngọc Đức viết thuần Rust, Can Chi ngày/tháng/năm, đánh dấu Mùng 1, ngày Rằm, tháng nhuận, đủ 5 ngày Tết Nguyên Đán (Giao thừa 29/30 Tết đến Mùng 4) và Ngày Văn hóa Việt Nam (24/11).
- **Đồng bộ Ngày lễ từ GitHub (Hybrid Offline-First)**: Mặc định chạy offline 100% với bộ ngày lễ chuẩn Việt Nam; hỗ trợ cấu hình 1 URL tệp JSON trên GitHub (xem mẫu tại [data/holidays.json](data/holidays.json)) để tự động đồng bộ lịch nghỉ bù, hoán đổi ngày làm việc và sự kiện riêng của công ty — tự lưu cache trong SQLite để không lỗi khi mất mạng.
- **Quản lý ghi chú & xem lại**: Thêm/sửa/xóa/ghim nhiều ghi chú trên một ngày, hỗ trợ **lặp lại hằng năm theo ngày Âm lịch**, tìm kiếm tiếng Việt có dấu & không dấu, sao lưu/khôi phục JSON.
- **Chế độ kép linh hoạt**:
  - **Chế độ Cửa sổ đầy đủ**: Hiển thị trên thanh Taskbar, có tab *Xem lại ghi chú*, bộ lọc và quản lý sao lưu.
  - **Chế độ Ghim trên màn hình nền (Desktop Widget)**: Không viền, nền kính mờ chỉnh được độ trong suốt (35%–100%), ẩn khỏi Taskbar, nằm dưới các cửa sổ làm việc và **không bị ẩn khi bấm `Win + D`**, kéo thả vị trí tự do kèm nút **Khóa vị trí** (tự nhớ vị trí & kích thước sau mỗi lần mở máy).
- **Icon khay hệ thống (System Tray góc phải Taskbar)**:
  - Click trái: Mở nhanh / thu gọn cửa sổ.
  - Click phải: Chuyển đổi nhanh **Ghim nền Desktop ↔ Cửa sổ đầy đủ**, **Khóa vị trí**, bật/tắt **Tự khởi động cùng Windows**, ẩn xuống khay hoặc thoát hoàn toàn.
  - Bấm nút `X` trên cửa sổ sẽ tự thu gọn chạy nền ở khay hệ thống.

## Kiến trúc dự án

- `crates/calendar-core`: Lõi thuần Rust chứa thuật toán chuyển đổi Dương ↔ Âm (UTC+7), Can Chi, ngày lễ VN, chuẩn hóa tìm kiếm tiếng Việt không dấu.
- `crates/calendar-storage`: Lưu trữ cục bộ bằng **SQLite (`rusqlite` bundled)**, migrations, tìm kiếm, lặp ghi chú Âm lịch, Export/Import JSON.
- `apps/desktop`: Ứng dụng Desktop **Tauri v2** (backend Rust + Win32 API desktop pinning & Registry Startup + System Tray + frontend thuần 100% offline).

## Dữ liệu ghi chú lưu ở đâu?

- **Ưu tiên nằm ngay trong thư mục chương trình**: `<thư_mục_chứa_exe>\data\notes.db` (dễ copy cả thư mục sang máy khác hoặc USB mà giữ trọn toàn bộ ghi chú và cài đặt).
- **Tự động dự phòng**: nếu cài vào thư mục hệ thống chỉ đọc như `C:\Program Files`, app tự lưu tại `%APPDATA%\Nguyen Tai\CalenderDesktop\data\notes.db` để không bao giờ lỗi phân quyền.
- Bản sao lưu thủ công khi nhấn **Sao lưu**: lưu tự động tại thư mục `data\backups\` cạnh tệp `notes.db` và tải thêm tệp `.json` ra máy.

## Chạy kiểm thử & Biên dịch

```bash
# Chạy toàn bộ Unit Tests
cargo test --workspace

# Chạy thử trên máy phát triển
cargo run -p calender-desktop

# Cross-compile trực tiếp sang Windows 64-bit (.exe) từ Linux
cargo build -p calender-desktop --target x86_64-pc-windows-gnu --release
# Kết quả: target/x86_64-pc-windows-gnu/release/calender-desktop.exe
```

Hoặc đóng gói bộ cài `.msi` / NSIS `.exe` trực tiếp trên Windows:
```powershell
cargo install tauri-cli --version "^2" --locked
cd apps\desktop\src-tauri
cargo tauri build
```

## Phát hành bản cập nhật tự động qua GitHub Releases

Mỗi khi bạn có phiên bản mới cần phát hành cho nhân viên công ty:
```bash
git add .
git commit -m "Release v0.2.0"
git push
git tag v0.2.0
git push origin v0.2.0
```
- **GitHub Actions** ([build-windows.yml](.github/workflows/build-windows.yml)) tự động đồng bộ số phiên bản theo tag `v0.2.0`, chạy Unit Test, build bộ cài Windows (`.msi`, NSIS `setup.exe`, bản portable `.exe`) và tạo **GitHub Release** mới nhất.
- Ứng dụng trên máy nhân viên sẽ tự kiểm tra bản mới và hiển thị thanh thông báo **⬇ Tải & Cài đặt ngay** (giữ nguyên toàn bộ dữ liệu ghi chú trong `%APPDATA%`).
