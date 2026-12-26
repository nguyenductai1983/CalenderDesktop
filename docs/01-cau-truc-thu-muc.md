# 01. Cấu trúc Thư mục & Tập tin (Cargo Workspace)

Một trong những điểm mạnh nhất của **Rust** là công cụ quản lý dự án tích hợp sẵn tên là **Cargo**. Thay vì nhồi nhét toàn bộ code vào một thư mục duy nhất khó bảo trì, dự án này sử dụng mô hình **Cargo Workspace** chia làm **3 crate (gói độc lập)** rõ ràng.

---

## 1. Ẩn dụ đời thực để dễ hình dung kiến trúc 3 tầng

Hãy tưởng tượng ứng dụng như một **nhà hàng**:

1. **`crates/calendar-core` (Nhà bếp / Bộ não tính toán):**
   - Chỉ làm nhiệm vụ tính toán thuần túy: đổi ngày Dương ↔ Âm, tính Can Chi, ngày Hoàng Đạo, ghép ngày lễ, bỏ dấu tiếng Việt.
   - **Không biết gì về giao diện, Windows hay ổ cứng.** Nhờ vậy cực kỳ dễ kiểm thử (Unit Test chạy trong 0.04 giây!) và có thể tái sử dụng cho Web/Android/CLI sau này.
2. **`crates/calendar-storage` (Nhà kho & Thủ kho SQLite):**
   - Chuyên quản lý đọc/ghi dữ liệu vào tệp `notes.db` (ghi chú, nhắc nhở, lịch sử hoãn/đóng, cache ngày lễ, sao lưu JSON).
   - Không phụ thuộc vào giao diện Tauri.
3. **`apps/desktop` (Phòng phục vụ & Cửa sổ Windows):**
   - Kết hợp `calendar-core` + `calendar-storage` với **Tauri v2**, **Win32 API** (ghim nền Desktop, khay hệ thống, khởi động cùng Windows) và **Frontend HTML/CSS/JS** để tương tác với người dùng.

---

## 2. Sơ đồ phụ thuộc giữa các gói (Crates)

```mermaid
flowchart TD
    WS["Cargo.toml (Workspace Root)"]
    APP["apps/desktop/src-tauri<br/>(calender-desktop binary)"]
    STO["crates/calendar-storage<br/>(Thư viện SQLite + Backup)"]
    CORE["crates/calendar-core<br/>(Thư viện Lịch Âm + Hoàng Đạo)"]

    WS --> CORE
    WS --> STO
    WS --> APP
    APP --> STO
    APP --> CORE
    STO --> CORE
```

> **Quy tắc vàng:** Mũi tên chỉ đi **một chiều** từ trên xuống dưới (`desktop` → `storage` → `core`). `calendar-core` không bao giờ phụ thuộc ngược vào `desktop`, giúp mã nguồn sạch và biên dịch cực nhanh.

---

## 3. Cây thư mục đầy đủ của dự án

```text
CalenderDesktop/
├── Cargo.toml                         # Cấu hình Workspace gốc, phiên bản chung & dependencies dùng chung
├── Cargo.lock                         # Khóa chính xác phiên bản thư viện để build nhất quán mọi máy
├── README.md                          # Trang giới thiệu tổng quan dự án
├── CHANGELOG.md                       # Nhật ký tính năng mới (nhúng thẳng vào hộp thoại "Có gì mới")
├── release.sh                         # Script phát hành 1 lệnh trên Linux/macOS/Git Bash
├── release.bat                        # Script phát hành 1 lệnh trên Windows
│
├── data/
│   └── holidays.json                  # Dữ liệu mẫu JSON đồng bộ ngày lễ công ty / lịch nghỉ bù
│
├── docs/                              # Bộ tài liệu kiến trúc & tự học Rust (bạn đang đọc!)
│   ├── README.md
│   ├── 01-cau-truc-thu-muc.md
│   ├── 02-phan-tich-tinh-nang-va-flowchart.md
│   ├── 03-hoc-rust-tu-du-an-nay.md
│   └── 04-huong-dan-phat-hanh-release.md
│
├── .github/
│   └── workflows/
│       └── build-windows.yml          # CI/CD GitHub Actions tự test, build .msi / NSIS .exe & tạo Release
│
├── crates/
│   ├── calendar-core/                 # [TẦNG 1] Lõi logic thuần Rust (không phụ thuộc OS/UI)
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs                 # Khai báo module & re-export API công khai của crate
│   │       ├── lunar.rs               # Thuật toán Hồ Ngọc Đức đổi Dương ↔ Âm (UTC+7), Can Chi
│   │       ├── almanac.rs             # Tính Hoàng Đạo/Hắc Đạo (12 Thần Sát), 12 Trực, 6 Giờ tốt
│   │       ├── holidays.rs            # Ngày lễ chuẩn Việt Nam (5 ngày Tết, 24/11...) + trộn JSON remote
│   │       ├── models.rs              # Các struct dữ liệu chuẩn: CalendarDay, Note, DueReminder...
│   │       └── text.rs                # Chuẩn hóa tiếng Việt không dấu để tìm kiếm nhanh
│   │
│   └── calendar-storage/              # [TẦNG 2] Lưu trữ cục bộ SQLite (rusqlite bundled)
│       ├── Cargo.toml
│       └── src/
│           ├── lib.rs                 # Export NoteStore, BackupPayload, HolidaySyncStatus
│           ├── db.rs                  # Chọn đường dẫn Portable-First, mở SQLite & tự migration schema
│           ├── repository.rs          # CRUD ghi chú, tìm kiếm, lặp Âm lịch, truy vấn nhắc nhở & snooze
│           ├── holidays.rs            # Lưu cache JSON ngày lễ trong SQLite & kiểm tra chu kỳ 12h
│           ├── backup.rs              # Xuất / Nhập tệp sao lưu ghi chú định dạng JSON
│           └── error.rs               # Định nghĩa kiểu lỗi chuẩn StorageError (dùng thiserror)
│
└── apps/
    └── desktop/                       # [TẦNG 3] Ứng dụng Desktop Windows (Tauri v2)
        ├── frontend/                  # Giao diện thuần HTML/CSS/JS (100% offline, không cần Node build)
        │   ├── index.html             # Cửa sổ chính (Lịch tháng, Chi tiết ngày, Ghi chú, Cài đặt, Modals)
        │   ├── styles.css             # Hệ thống màu Sáng/Tối, chế độ trong suốt 1%-100%, responsive 768p
        │   ├── app.js                 # Logic UI, gọi Tauri invoke() và lắng nghe event từ Rust
        │   ├── reminder.html          # Cửa sổ Popup nhắc nhở riêng nổi góc dưới bên phải màn hình
        │   ├── reminder.css           # Giao diện thẻ nhắc nhở (đồng bộ Sáng/Tối)
        │   ├── reminder.js            # Logic Popup nhắc nhở + tổng hợp chuông nhẹ Web Audio API
        │   └── images/
        │       └── zodiac/            # 12 tranh màu nước SVG 12 Con Giáp Việt Nam (01-ty.svg..12-hoi.svg)
        │
        └── src-tauri/                 # Phần Rust điều khiển cửa sổ & tương tác Hệ điều hành Windows
            ├── Cargo.toml             # Khai báo phụ thuộc Tauri v2, windows-sys, reqwest, single-instance
            ├── build.rs               # Script build chuẩn của Tauri (nhúng icon & manifest Windows)
            ├── tauri.conf.json        # Cấu hình cửa sổ (visible: false, transparent), nhà phát hành Nguyen Tai
            ├── capabilities/
            │   └── default.json       # Cấp quyền IPC/Event cho 2 cửa sổ: "main" và "reminder-popup"
            ├── icons/                 # Bộ icon ứng dụng (.ico, .png)
            ├── nsis/
            │   └── hooks.nsh          # Hook NSIS tự tắt calender-desktop.exe trước khi cài đè/gỡ cài đặt
            └── src/
                ├── main.rs            # Điểm khởi chạy: Setup, Tray, Single-Instance, toàn bộ Tauri Commands
                ├── platform.rs        # Win32 API: ghim Progman, tắt DWM transition, Registry Startup, mở file
                ├── reminder.rs        # Quản lý cửa sổ Popup nhắc nhở góc dưới phải & mẫu thử thông báo
                ├── day_icon.rs        # Tự vẽ ảnh RGBA 64x64 hiển thị số ngày hiện tại (1–31) cho Taskbar/Tray
                └── updater.rs         # Kiểm tra GitHub Releases API, so sánh semver và tải bộ cài về Downloads
```

---

## 4. Bảng tra cứu nhanh: Muốn sửa gì thì mở file nào?

| Bạn muốn thay đổi / học về... | Mở tập tin |
| :--- | :--- |
| Thuật toán đổi ngày Âm lịch, Can Chi | `crates/calendar-core/src/lunar.rs` |
| Ngày Hoàng Đạo, 12 Trực, Giờ tốt, Nguyệt Kỵ | `crates/calendar-core/src/almanac.rs` |
| Danh sách ngày nghỉ lễ mặc định Việt Nam | `crates/calendar-core/src/holidays.rs` |
| Cấu trúc dữ liệu `Note`, `CalendarDay`, `DueReminder` | `crates/calendar-core/src/models.rs` |
| Đường dẫn lưu `notes.db` & nâng cấp bảng SQLite | `crates/calendar-storage/src/db.rs` |
| Lệnh SQL thêm/sửa/xóa ghi chú & lọc nhắc nhở | `crates/calendar-storage/src/repository.rs` |
| Ghim cửa sổ xuống nền Desktop, khởi động cùng Windows | `apps/desktop/src-tauri/src/platform.rs` |
| Vẽ icon số ngày hôm nay (1–31) bằng Rust thuần | `apps/desktop/src-tauri/src/day_icon.rs` |
| Vòng lặp nền, System Tray, cầu nối lệnh IPC Frontend ↔ Rust | `apps/desktop/src-tauri/src/main.rs` |
| Màu sắc, độ trong suốt, bố cục lịch & ghi chú | `apps/desktop/frontend/styles.css` & `index.html` |
| Hành vi tương tác trên màn hình chính | `apps/desktop/frontend/app.js` |
| Giao diện & tiếng chuông hộp thoại nhắc nhở | `apps/desktop/frontend/reminder.html` / `.css` / `.js` |

---

👉 **Tiếp theo:** Đọc **[02 — Phân tích tính năng & Sơ đồ Flowchart](02-phan-tich-tinh-nang-va-flowchart.md)** để xem cách mọi bộ phận phối hợp với nhau khi ứng dụng chạy!
