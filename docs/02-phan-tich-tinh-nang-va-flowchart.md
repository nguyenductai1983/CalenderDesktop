# 02. Phân tích Tính năng & Sơ đồ Flowchart

Tài liệu này phân tích chi tiết cách hoạt động của 7 nhóm tính năng chính trong **Lịch Việt & Ghi chú**, minh họa trực quan bằng các sơ đồ **Flowchart**, **Sequence Diagram** và **ER Diagram (Cơ sở dữ liệu)** để người mới có thể nhìn rõ toàn bộ luồng chạy từ lúc mở app tới khi tắt app.

---

## 1. Luồng khởi động ứng dụng êm ái (Không chớp cửa sổ)

Một vấn đề kinh điển của app Desktop là cửa sổ trắng bị chớp lên ở giữa màn hình rồi mới biến thành Widget trong suốt. Dự án giải quyết triệt để bằng quy trình **Khởi tạo ẩn → Dựng xong giao diện → Hiện dần êm ái**:

```mermaid
flowchart TD
    START(["Người dùng mở calender-desktop.exe"]) --> SI{"Single-Instance Check<br/>Đã có tiến trình đang chạy?"}
    SI -->|Có| FOCUS["Gọi cửa sổ cũ hiện lên trước<br/>& Thoát tiến trình mới"]
    SI -->|Không| DB["Mở SQLite (Portable-First:<br/>exe_dir/data/notes.db -> fallback %APPDATA%)"]
    DB --> MIG["Tự động Migration bảng notes & reminder_logs"]
    MIG --> TRAY["Dựng System Tray & vẽ Icon số ngày hôm nay (1-31)"]
    TRAY --> MODE{"Đọc window_mode trong SQLite"}

    MODE -->|"desktop (Ghim nền)"| CFG_D["Cửa sổ vẫn đang ẨN (visible: false):<br/>- Bỏ viền, bỏ bóng, skip_taskbar<br/>- Đặt tọa độ & kích thước đã lưu<br/>- Ghim Progman + HWND_BOTTOM + Tắt DWM pop-in"]
    MODE -->|"window (Cửa sổ)"| CFG_W["Cửa sổ vẫn đang ẨN:<br/>- Bật viền, bóng, hiện Taskbar<br/>- Tự căn kích thước theo màn hình (hỗ trợ 768p)"]

    CFG_D --> BG["Khởi chạy 4 luồng nền siêu nhẹ:<br/>1. Đổi ngày lúc 00:00 (30s)<br/>2. Quét nhắc nhở (20s)<br/>3. Đồng bộ ngày lễ GitHub (nếu quá 12h)<br/>4. Kiểm tra bản mới GitHub (sau 2s)"]
    CFG_W --> BG

    BG --> FE["Frontend app.js tải get_app_info()<br/>Áp dụng Theme, Độ trong suốt, Lịch tháng"]
    FE --> REVEAL["Frontend gọi invoke('reveal_main_window')<br/>rồi bật class app-ready (fade-in 200ms)"]
    REVEAL --> READY(["Hiển thị mượt mà, không chớp khung!"])
```

---

## 2. Luồng giao tiếp Frontend ↔ Tauri IPC ↔ Rust ↔ SQLite

Trong Tauri v2, **JavaScript không bao giờ truy cập trực tiếp vào ổ cứng hay Windows API**. Mọi yêu cầu đều đi qua cầu nối **IPC (`invoke`)** an toàn tới các hàm Rust được gắn nhãn `#[tauri::command]`:

```mermaid
sequenceDiagram
    actor User as Người dùng
    participant UI as Frontend (app.js)
    participant IPC as Tauri IPC Bridge
    participant Rust as Backend (main.rs)
    participant Core as calendar-core
    participant DB as calendar-storage (SQLite)

    User->>UI: Nhấn chọn ngày 17/12/2026 và bấm "Lưu ghi chú"
    UI->>IPC: invoke("create_note", { draft })
    IPC->>Rust: Gọi fn create_note(draft, app, state)
    Rust->>DB: Khóa Mutex NoteStore -> create_note(&draft)
    DB->>Core: convert_solar_to_lunar(17, 12, 2026, +7)
    Core-->>DB: Trả về ngày Âm lịch (09/11)
    DB->>Core: normalize_vietnamese(title + content)
    Core-->>DB: Chuỗi không dấu để tìm kiếm nhanh
    DB-->>Rust: INSERT vào bảng notes -> Trả về Note mới
    Rust->>Rust: evaluate_and_dispatch_reminders() (kiểm tra đến hạn ngay)
    Rust-->>IPC: Serialize Note -> JSON
    IPC-->>UI: Trả về đối tượng Note
    UI->>UI: Vẽ lại lưới lịch (chấm màu) & danh sách ghi chú
```

---

## 3. Phân tích 7 nhóm tính năng cốt lõi

### 3.1. Lịch Dương – Âm Việt Nam & Ngày Hoàng Đạo (`calendar-core`)
- **Chuyển đổi Dương ↔ Âm (Hồ Ngọc Đức, UTC+7):**
  - Tính Julian Day Number (`jd_from_date`), tính thời điểm Sóc (New Moon) và Trung Khí (Sun Longitude) chuẩn theo múi giờ Việt Nam `UTC+7` (khác với múi giờ `UTC+8` của lịch Trung Quốc nên tránh sai lệch ngày Mùng 1/Tết).
- **Can Chi & Ngày Tốt / Xấu (`almanac.rs`):**
  - Can Chi đầy đủ cho Ngày, Tháng, Năm.
  - **12 Thần Sát (Hoàng Đạo / Hắc Đạo):** Dựa vào Địa Chi ngày theo tháng Âm lịch (6 sao tốt: Thanh Long, Minh Đường, Kim Quỹ, Bảo Quang, Ngọc Đường, Tư Mệnh; 6 sao xấu: Thiên Hình, Chu Tước, Bạch Hổ, Thiên Lao, Nguyên Vũ, Câu Trần).
  - **12 Trực** (Kiến, Trừ, Mãn, Bình, Định, Chấp, Phá, Nguy, Thành, Thu, Khai, Bế) kèm gợi ý việc nên làm / nên tránh.
  - **6 Giờ Hoàng Đạo** theo Địa Chi ngày + cảnh báo **Nguyệt Kỵ** (mùng 5, 14, 23 ÂL) và **Tam Nương** (mùng 3, 7, 13, 18, 22, 27 ÂL).
- **Ngày lễ Việt Nam (`holidays.rs`):**
  - Đủ 5 ngày Tết Nguyên Đán (từ **Giao thừa 29/30 Tết** đến **Mùng 4**), Giỗ Tổ Hùng Vương (10/03 ÂL), Ngày Văn hóa Việt Nam (24/11), cùng các ngày lễ quốc gia & văn hóa truyền thống.

### 3.2. Ghi chú & Nhắc nhở tự động (`repository.rs` + `reminder.rs`)
- Lưu toàn bộ vào SQLite cục bộ, hỗ trợ tìm kiếm tiếng Việt **có dấu và không dấu** (nhờ lưu sẵn cột `search_normalized`).
- Hỗ trợ **lặp hằng năm theo Âm lịch**: truy vấn so khớp đồng thời `solar_date = ?` HOẶC `(is_lunar_recurring = 1 AND lunar_month = ? AND lunar_day = ? AND is_leap_month = ?)`.
- **Flowchart Engine nhắc nhở chạy ngầm (mỗi 20 giây):**

```mermaid
flowchart TD
    TICK["Vòng lặp nền Rust (mỗi 20 giây)"] --> EN{"reminder_global_enabled?"}
    EN -->|Tắt| WAIT["Ngủ 20 giây"]
    EN -->|Bật| SCAN["Quét offset = 0..7 ngày tới<br/>(Khớp cả Dương lịch & lặp Âm lịch)"]
    SCAN --> FILTER{"Kiểm tra từng ghi chú:<br/>- reminder_enabled = 1 & is_done = 0<br/>- offset <= remind_before_days<br/>- Chưa dismissed hôm nay & chưa done kỳ này"}
    FILTER -->|Bị loại| NEXT["Bỏ qua ghi chú"]
    FILTER -->|Hợp lệ| SNOOZE{"Đang trong trạng thái Snooze?"}
    SNOOZE -->|"Có & now < snooze_until"| NEXT
    SNOOZE -->|"Có & now >= snooze_until"| DUE["Đưa vào danh sách ĐẾN HẠN"]
    SNOOZE -->|Không| TIME{"now_HH:MM >= effective_time<br/>(hoặc nhắc đầu ngày lúc mở app)?"}
    TIME -->|Chưa tới giờ| NEXT
    TIME -->|Đã tới giờ| DUE
    DUE --> SIG{"Danh sách mới khác<br/>chữ ký lần báo trước?"}
    SIG -->|Giống hệt| WAIT
    SIG -->|Có mục mới| POPUP["Mở/Cập nhật Popup góc dưới phải<br/>(always_on_top, không cướp focus)<br/>+ Chuông Web Audio + Tooltip Tray"]
    POPUP --> ACT{"Thao tác người dùng"}
    ACT -->|"✓ Đã xong"| DONE["Dương lịch: is_done = 1<br/>Âm lịch lặp: log done năm nay"]
    ACT -->|"⏰ 15p / 1h"| SNZ["Ghi snooze_until vào reminder_logs"]
    ACT -->|"Mở xem"| JUMP["Mở cửa sổ chính & nhảy tới ngày"]
    ACT -->|"Đóng"| DIS["Ghi dismissed cho hôm nay<br/>& Đóng Popup giải phóng RAM"]
```

### 3.3. Chế độ kép Ghim màn hình nền (Desktop Widget) ↔ Cửa sổ đầy đủ
- **Kỹ thuật ghim nền Win32 API (`platform.rs`)** mà không phá vỡ WebView2 hay bộ gõ tiếng Việt (UniKey/EVKey):

```mermaid
flowchart LR
    W["Cửa sổ Tauri WebviewWindow"] --> P1["FindWindowW('Progman')"]
    P1 --> P2["SetWindowLongPtrW(GWLP_HWNDPARENT, progman)<br/>-> Không bị ẩn khi bấm Win + D"]
    P2 --> P3["SetWindowPos(HWND_BOTTOM, SWP_NOACTIVATE)<br/>-> Luôn nằm dưới cửa sổ làm việc khác"]
    P3 --> P4["DwmSetWindowAttribute(TRANSITIONS_FORCEDISABLED = 1)<br/>-> Tắt khung chớp pop-in của Windows"]
    P4 --> P5["CSS: Độ rõ 1%-100% + Tắt backdrop-filter khi < 20%<br/>-> Chữ sắc nét 1:1 trực tiếp trên hình nền"]
```

### 3.4. Icon động hiển thị số ngày hiện tại (`day_icon.rs`)
- Không dùng 31 file PNG cồng kềnh: Rust tự vẽ trực tiếp mảng pixel `RGBA 64×64` trong bộ nhớ RAM (nền giấy lịch trắng bo góc, đầu đỏ rực kèm 2 lỗ ghim và font nét dày sắc nét cho số `1`–`31`).
- Cập nhật đồng thời lên **Taskbar (`window.set_icon`)** và **System Tray (`tray.set_icon`)**, có luồng nền theo dõi `00:00` để tự lật sang ngày mới.

### 3.5. Đồng bộ Ngày lễ Hybrid Offline-First (`holidays.rs`)

```mermaid
flowchart TD
    REQ["Cần hiển thị ngày lễ của 1 ngày"] --> BUILTIN["Bộ ngày lễ chuẩn VN tích hợp sẵn trong code"]
    REQ --> CACHE{"Có cache JSON hợp lệ<br/>trong bảng app_settings?"}
    CACHE -->|Không| OUT["Trả về danh sách ngày lễ chuẩn VN (100% Offline)"]
    CACHE -->|Có| MERGE["Gộp & ghi đè theo quy tắc từ JSON<br/>(Nghỉ bù, hoán đổi ngày làm việc, sự kiện công ty)"]
    MERGE --> OUT

    SYNC["Cập nhật dữ liệu mới"] --> AUTO["Tự đồng bộ từ GitHub Raw URL<br/>(sau mỗi 12 giờ nếu có mạng)"]
    SYNC --> MANUAL["Hoặc bấm 'Nhập từ tệp...'<br/>chọn holidays.json trực tiếp (Offline)"]
    AUTO --> SAVE[("Lưu vào SQLite Cache")]
    MANUAL --> SAVE
```

### 3.6. Cập nhật tự động & Tự đóng app an toàn (`updater.rs` + `hooks.nsh`)

```mermaid
flowchart TD
    CHK["Kiểm tra GitHub Releases API<br/>(/releases/latest)"] --> CMP{"So sánh Semver:<br/>latest > current?"}
    CMP -->|Không| END1(["Đang là bản mới nhất"])
    CMP -->|Có| BADGE["Hiện huy hiệu xanh 'Có bản mới'<br/>cạnh số phiên bản trên thanh tiêu đề"]
    BADGE --> CLICK["Người dùng bấm 'Tải & Cài đặt ngay'"]
    CLICK --> DL["Tải bộ cài ưu tiên:<br/>1. NSIS setup.exe -> 2. .msi -> 3. portable.exe<br/>lưu vào thư mục Downloads"]
    DL --> LAUNCH["launch_installer_after_exit():<br/>Đặt lịch mở bộ cài sau ~1 giây"]
    LAUNCH --> EXIT["Đặt is_quitting = true & gọi app.exit(0)<br/>sau 300ms để nhả khóa .exe / SQLite"]
    EXIT --> NSIS["Bộ cài NSIS chạy NSIS_HOOK_PREINSTALL:<br/>taskkill /F /IM calender-desktop.exe (phòng hờ)"]
    NSIS --> INST["Ghi đè phiên bản mới<br/>(Giữ nguyên toàn bộ notes.db!)"]
    INST --> WN["Lần mở đầu sau khi nâng cấp:<br/>Tự hiện hộp thoại 'Có gì mới' đọc từ CHANGELOG.md"]
```

---

## 4. Thiết kế Cơ sở dữ liệu SQLite (`notes.db`)

Ứng dụng chỉ dùng **1 tệp SQLite duy nhất** ở chế độ `WAL` (Write-Ahead Logging) gồm 3 bảng gọn nhẹ:

```mermaid
erDiagram
    notes ||--o{ reminder_logs : "theo dõi trạng thái nhắc"

    notes {
        INTEGER id PK
        TEXT title
        TEXT content
        TEXT solar_date "YYYY-MM-DD"
        INTEGER is_lunar_recurring "0 hoặc 1"
        INTEGER lunar_day "1..30"
        INTEGER lunar_month "1..12"
        INTEGER is_leap_month "0 hoặc 1"
        TEXT color_tag "blue|red|purple|green|amber"
        INTEGER is_pinned "0 hoặc 1"
        INTEGER reminder_enabled "0 hoặc 1 (mặc định 1)"
        TEXT reminder_time "HH:MM hoặc NULL"
        INTEGER remind_before_days "0, 1, 3"
        INTEGER is_done "0 hoặc 1"
        TEXT search_normalized "Tiếng Việt không dấu"
        TEXT created_at "RFC3339"
        TEXT updated_at "RFC3339"
    }

    reminder_logs {
        INTEGER note_id PK,FK
        TEXT occurrence_date PK "YYYY-MM-DD"
        TEXT status "dismissed|snoozed|done"
        TEXT snooze_until "RFC3339 hoặc NULL"
        TEXT updated_at "RFC3339"
    }

    app_settings {
        TEXT key PK "theme, window_mode, desktop_opacity, bg_key, last_seen_version..."
        TEXT value "Giá trị cấu hình hoặc cache JSON ngày lễ"
    }
```

---

👉 **Tiếp theo:** Đọc **[03 — Học ngôn ngữ Rust thực chiến từ dự án này](03-hoc-rust-tu-du-an-nay.md)** để khám phá từng cú pháp và tư duy đặc trưng của Rust qua chính code bạn đang có trên tay!
