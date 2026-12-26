# Lịch Việt & Ghi chú (Windows Desktop - Rust)

Ứng dụng máy tính bàn Windows gọn nhẹ, chạy **100% offline** viết bằng **Rust (`Tauri v2` + `SQLite`)**, hỗ trợ **Dương lịch – Âm lịch Việt Nam (UTC+7)**, **Ngày Hoàng Đạo / Giờ tốt**, **Quản lý & Nhắc nhở ghi chú tự động**, **Hình nền 12 Con Giáp**, **Chế độ kép Ghim màn hình nền ↔ Cửa sổ đầy đủ** và **Cập nhật tự động qua GitHub Releases**.

> 📋 Xem chi tiết các tính năng mới và lịch sử cập nhật tại **[CHANGELOG.md](CHANGELOG.md)** *(What's New)*.
> 📚 Tài liệu **Kiến trúc, Flowchart & Cẩm nang tự học Rust cho người mới** tại **[docs/README.md](docs/README.md)**.

---

## Tính năng nổi bật

### 1. Lịch Dương – Âm Việt Nam & Ngày Tốt Xấu (UTC+7)
- **Thuật toán thiên văn Hồ Ngọc Đức** viết thuần Rust: chuẩn xác múi giờ Việt Nam (UTC+7), đầy đủ Can Chi ngày/tháng/năm, tháng nhuận, đánh dấu nổi bật Mùng 1 và ngày Rằm.
- **Ngày lễ Việt Nam đầy đủ**: Đủ 5 ngày Tết Nguyên Đán (từ Giao thừa 29/30 Tết đến Mùng 4), Giỗ Tổ Hùng Vương, Ngày Văn hóa Việt Nam (24/11) và các ngày lễ văn hóa – truyền thống; có khối xem nhanh **Ngày lễ trong tháng**.
- **Xem Ngày Hoàng Đạo – Hắc Đạo**: Tự động tra cứu **12 Thần Sát**, **12 Trực**, **6 Giờ Hoàng Đạo trong ngày**, gợi ý việc nên làm / nên tránh và cảnh báo **Nguyệt Kỵ / Tam Nương**.
- **Quy ước màu thứ trực quan**: Thứ 2 xanh dương, Thứ 7 màu cam, Chủ Nhật & Ngày nghỉ lễ màu đỏ.

### 2. Quản lý Ghi chú & Nhắc nhở tự động (Note Reminder)
- **Ghi chú đa năng theo ngày**: Thêm/sửa/xóa/ghim, phân loại theo 5 nhãn màu, đánh dấu **✓ Đã xong**, hỗ trợ **lặp lại hằng năm theo ngày Âm lịch** (ngày giỗ, lễ cúng, sinh nhật).
- **Nhắc nhở tự động khi đến ngày / đúng giờ**:
  - Đặt giờ nhắc cụ thể (`HH:MM`) hoặc dùng giờ nhắc mặc định đầu ngày (`08:00`), tùy chọn **nhắc trước 1 ngày / 3 ngày** cho các sự kiện quan trọng & ngày Âm lịch.
  - **Popup nhắc nhở nổi gọn góc dưới phải màn hình** (đồng bộ Sáng/Tối, không cướp con trỏ gõ phím, phát chuông nhẹ offline tùy chọn) với nút **✓ Đã xong**, **⏰ Hoãn 15p / 1h**, **Mở xem** và **Thử thông báo** trong cài đặt.
- **Cửa sổ con soạn ghi chú thoáng rộng**: Dùng chung hộp thoại nổi cho cả Cửa sổ thường lẫn Ghim nền, hỗ trợ **đổi ngày trực tiếp** khi dời lịch và phím tắt **`Ctrl + Enter`** lưu nhanh.
- **Tự động sao lưu ngầm & Tìm kiếm nhanh**: Nhấn `Ctrl+F` (hoặc `Ctrl+K`) tìm kiếm tiếng Việt có dấu và không dấu; tự động sao lưu ngầm 1 bản/ngày (giữ 7 bản gần nhất trong `data\backups\`), có nút **Mở thư mục dữ liệu** và xuất/nhập `.json` thủ công.

### 3. Chế độ kép linh hoạt & Giao diện cá nhân hóa
- **Chế độ Cửa sổ đầy đủ**: Tối ưu cho cả màn hình laptop `1366×768`, tích hợp màn hình **Lịch** (hỗ trợ đổi đầu tuần **`T2 → CN` ↔ `CN → T7`**, tô nền dịu cuối tuần) cùng nút **`⚙ Cài đặt`**.
- **Chế độ Tiết kiệm RAM (tùy chọn trong `⚙ Cài đặt`)**: Cho phép tắt hoàn toàn tiến trình WebView2 GPU & hiệu ứng trong suốt (tự khởi động lại 1 chạm) cho máy cấu hình 4–8 GB RAM.
- **Chế độ Ghim trên màn hình nền (Desktop Widget)**:
  - Không viền, chỉnh độ rõ/trong suốt sâu từ **1%–100%** sắc nét không mờ chữ, khởi động êm ái không chớp khung cửa sổ.
  - Nằm sát màn hình nền, **không bị ẩn khi bấm `Win + D`**, giữ nguyên khả năng gõ tiếng Việt (UniKey/EVKey), có hộp soạn ghi chú nổi rộng rãi, khóa/mở kéo thả và tự nhớ vị trí – kích thước.
- **Hình nền 12 Con Giáp Việt Nam** *(Mão = Mèo, Sửu = Trâu)*: 12 tranh màu nước SVG tích hợp sẵn (tự chọn theo năm Âm lịch) hoặc tải ảnh tùy chỉnh từ máy tính, hỗ trợ chế độ **Sáng / Tối**.

### 4. Tích hợp sâu với Windows
- **Icon động hiển thị số ngày hiện tại (`1`–`31`)** trên cả thanh **Taskbar** và khay **System Tray**, tự đổi sang ngày mới ngay sau `00:00`.
- **Chỉ cho phép 1 phiên bản chạy (Single Instance)**: Mở lại file `.exe` sẽ tự gọi cửa sổ đang chạy lên thay vì mở trùng.
- **System Tray & Tự khởi động cùng Windows**: Click trái mở nhanh, click phải chuyển chế độ / khóa vị trí / đồng bộ / thoát hoàn toàn; bấm nút `X` tự thu gọn chạy nền.
- **Đồng bộ Ngày lễ Hybrid (GitHub JSON + Offline)**: Tự động đồng bộ lịch nghỉ bù/sự kiện công ty từ URL GitHub ([data/holidays.json](data/holidays.json)) hoặc nhập thủ công từ tệp `.json` offline, lưu cache trong SQLite.

---

## Kiến trúc dự án

- `crates/calendar-core`: Lõi thuần Rust chứa thuật toán chuyển đổi Dương ↔ Âm (UTC+7), Can Chi, Hoàng Đạo / 12 Trực / Giờ tốt, ngày lễ Việt Nam, model ghi chú/nhắc nhở và chuẩn hóa tìm kiếm tiếng Việt không dấu.
- `crates/calendar-storage`: Lưu trữ cục bộ bằng **SQLite (`rusqlite` bundled)**, tự động migration tương thích ngược, quản lý ghi chú & lịch sử nhắc nhở (`reminder_logs`), cache ngày lễ và Export/Import JSON.
- `apps/desktop`: Ứng dụng Desktop **Tauri v2** (backend Rust + Win32 API desktop pinning, DWM, Registry Startup + Icon động RGBA + Engine nhắc nhở chạy ngầm + System Tray + frontend HTML/CSS/JS thuần 100% offline).

---

## Dữ liệu ghi chú lưu ở đâu?

- **Ưu tiên chế độ Portable (ngay trong thư mục chương trình)**: `<thư_mục_chứa_exe>\data\notes.db` — dễ copy cả thư mục sang máy khác hoặc USB mà giữ trọn toàn bộ ghi chú và cài đặt.
- **Tự động dự phòng**: Nếu cài vào thư mục hệ thống chỉ đọc (như `C:\Program Files`), app tự lưu tại `%APPDATA%\%username%\CalenderDesktop\data\notes.db` (tự động kế thừa nếu có tệp dữ liệu từ bản cũ).
- **Sao lưu thủ công**: Lưu tự động trong `data\backups\` cạnh tệp `notes.db` đồng thời tải tệp `.json` ra máy.

---

## Chạy kiểm thử & Biên dịch

```bash
# Chạy toàn bộ Unit Tests (calendar-core, calendar-storage, calender-desktop)
cargo test --workspace

# Chạy thử trên máy phát triển
cargo run -p calender-desktop

# Cross-compile trực tiếp sang Windows 64-bit (.exe) từ Linux
cargo build -p calender-desktop --target x86_64-pc-windows-gnu --release
# Kết quả: target/x86_64-pc-windows-gnu/release/calender-desktop.exe
```

Hoặc đóng gói bộ cài Windows `.msi` / NSIS `.exe` trực tiếp trên Windows:
```powershell
cargo install tauri-cli --version "^2" --locked
cd apps\desktop\src-tauri
cargo tauri build
```

---

## Phát hành bản cập nhật tự động qua GitHub Releases

> Xem hướng dẫn đầy đủ từng bước, quy ước đặt phiên bản và xử lý lỗi tại **[docs/04-huong-dan-phat-hanh-release.md](docs/04-huong-dan-phat-hanh-release.md)**.

Sử dụng sẵn script phát hành nhanh (tự cập nhật phiên bản trong `Cargo.toml`, `Cargo.lock`, `tauri.conf.json`, commit, tag và push):

```bash
# Trên Linux / macOS / Git Bash
./release.sh 0.3.9

# Hoặc trên Windows Command Prompt
release.bat 0.3.9
```

- **GitHub Actions** ([build-windows.yml](.github/workflows/build-windows.yml)) tự động chạy Unit Test, đóng gói bộ cài Windows (`.msi`, NSIS `setup.exe` kèm hook tự tắt app đang chạy, bản Portable `.exe` không cần DLL) và tạo **GitHub Release** mới nhất.
- Ứng dụng trên máy người dùng tự kiểm tra bản mới: **bản Portable tự thay thế tại chỗ & khởi động lại ngay** không cần trình cài đặt; **bản Cài đặt tự thoát app cũ và mở bộ cài**, giữ nguyên toàn bộ ghi chú.
