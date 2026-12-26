# 03. Học ngôn ngữ Rust thực chiến từ dự án này

Nếu bạn mới làm quen với **Rust** (hoặc chuyển sang từ JavaScript, Python, C#, Java, C++), cách học nhanh nhất là **đọc và sửa một dự án thật đang chạy được**. Dưới đây là **10 khái niệm cốt lõi nhất của Rust** được giải thích thật ngắn gọn, gắn trực tiếp với mã nguồn trong dự án **Lịch Việt & Ghi chú**.

---

## Bài 1: `Cargo.toml` — Quản lý gói & Workspace

Rust dùng **Cargo** làm cả trình quản lý thư viện (như `npm`/`pip`) lẫn trình biên dịch/chạy test.

Mở [Cargo.toml](../Cargo.toml) ở thư mục gốc:
```toml
[workspace]
members = [
    "crates/calendar-core",
    "crates/calendar-storage",
    "apps/desktop/src-tauri",
]
resolver = "2"

[workspace.package]
version = "0.3.2"
edition = "2021"
authors = ["Nguyen Tai"]
```
- **Điểm hay cho người mới:** Các thư viện dùng chung như `serde`, `chrono`, `rusqlite` được khai báo phiên bản ở `[workspace.dependencies]`, còn các crate con chỉ cần viết `chrono.workspace = true` để tránh lệch phiên bản.
- **4 lệnh Cargo dùng hằng ngày:**
  - `cargo check` — kiểm tra lỗi biên dịch siêu nhanh (chưa tạo file `.exe`).
  - `cargo test --workspace` — chạy toàn bộ 21 bài kiểm thử tự động.
  - `cargo run -p calender-desktop` — biên dịch & chạy thử ứng dụng.
  - `cargo build --release` — biên dịch bản tối ưu tốc độ và dung lượng.

---

## Bài 2: `struct`, `enum` & `#[derive(...)]`

Rust **không dùng `class` kế thừa** như Java/C#, mà dùng `struct` (chứa dữ liệu) + `impl` (chứa hàm xử lý) + `enum` (tập hợp các trường hợp hữu hạn).

Ví dụ thực tế trong [crates/calendar-core/src/models.rs](../crates/calendar-core/src/models.rs):
```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Note {
    pub id: i64,
    pub title: String,
    pub reminder_time: Option<String>, // Có thể có giờ nhắc hoặc không (None)
    #[serde(default = "default_true")]
    pub reminder_enabled: bool,
    pub is_done: bool,
}
```
Và `enum` trong [crates/calendar-core/src/holidays.rs](../crates/calendar-core/src/holidays.rs):
```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HolidayKind {
    PublicHoliday, // Ngày nghỉ lễ quốc gia (màu đỏ)
    Traditional,   // Ngày lễ văn hóa / truyền thống
    Company,       // Sự kiện riêng của công ty
}
```
- `#[derive(Debug, Clone, Serialize, Deserialize)]`: Nhờ thư viện `serde`, Rust **tự sinh code** chuyển đổi `Note` ↔ JSON khi gửi qua lại giữa Backend Rust và Frontend JS mà bạn không cần viết 1 dòng parse JSON thủ công nào!
- `#[serde(default)]`: Khi đọc file backup JSON bản cũ chưa có cột `is_done`, Rust tự điền `false` thay vì báo lỗi.

---

## Bài 3: Không có `null` — Làm quen với `Option<T>`, `Result<T, E>` và dấu `?`

Lỗi phổ biến nhất trong JavaScript/Java/C# là `Cannot read property of undefined` hoặc `NullPointerException`. **Rust loại bỏ hoàn toàn `null`** bằng 2 kiểu chuẩn:

1. **`Option<T>`** — Một giá trị **có thể có (`Some(x)`) hoặc không (`None`)**:
   - Ví dụ trong [repository.rs](../crates/calendar-storage/src/repository.rs): `reminder_time: Option<String>`.
   - Bạn **bắt buộc** phải xử lý trường hợp `None` (dùng `.unwrap_or(...)`, `if let Some(t) = ...`, hoặc `match`), nếu quên thì trình biên dịch báo lỗi ngay trước khi chạy!

2. **`Result<T, E>`** — Một thao tác **có thể thành công (`Ok(value)`) hoặc thất bại (`Err(error)`)**:
   - Xem ví dụ đọc tệp JSON hoặc ghi SQLite trong [db.rs](../crates/calendar-storage/src/db.rs):
   ```rust
   pub fn open(path: &Path) -> Result<Self, StorageError> {
       if let Some(parent) = path.parent() {
           fs::create_dir_all(parent)?; // Nếu lỗi quyền ghi -> trả Err ngay!
       }
       let conn = Connection::open(path)?;
       let store = Self { conn, db_path: Some(path.to_path_buf()) };
       store.configure_and_migrate()?;
       Ok(store)
   }
   ```
   - **Dấu `?` (try operator)** ở cuối dòng là "phép màu" giúp code Rust gọn sạch: nếu hàm trả về `Ok(val)` thì lấy `val` chạy tiếp; nếu `Err(e)` thì tự động thoát hàm và trả lỗi lên cấp trên!

---

## Bài 4: Ownership & Borrowing (`&T`, `&mut T`, `move`)

Đây là khái niệm nổi tiếng nhất của Rust giúp **không cần Garbage Collector mà vẫn an toàn bộ nhớ 100%**. Hãy nhớ 3 quy tắc ngắn gọn:
1. Mỗi giá trị có **đúng 1 chủ sở hữu (owner)**.
2. Khi bạn truyền `&x` (**mượn chỉ đọc — immutable borrow**), nhiều nơi có thể đọc cùng lúc nhưng không ai được sửa.
3. Khi bạn truyền `&mut x` (**mượn để sửa — mutable borrow**), tại một thời điểm chỉ có **duy nhất 1 nơi** được quyền sửa.

Xem ví dụ thật trong [main.rs](../apps/desktop/src-tauri/src/main.rs) khi tạo luồng chạy nền kiểm tra nhắc nhở:
```rust
let app_handle = app.handle().clone(); // Tạo bản sao nhẹ (Arc) để chuyển vào thread mới
std::thread::spawn(move || {           // Từ khóa `move` chuyển quyền sở hữu app_handle vào luồng nền
    std::thread::sleep(Duration::from_secs(3));
    evaluate_and_dispatch_reminders(&app_handle, true, false); // Mượn `&app_handle` để dùng nhiều lần
});
```
- Nếu bạn quên `.clone()` hoặc không dùng `move`, trình biên dịch Rust sẽ giải thích ngay lý do vì luồng nền có thể sống lâu hơn hàm `setup()`.

---

## Bài 5: Đa luồng an toàn với `Mutex<T>` và `AtomicBool`

Trong ứng dụng Desktop này, có tới **5 luồng chạy song song**:
- Luồng giao diện chính (UI / IPC commands)
- Luồng theo dõi đổi ngày `00:00`
- Luồng quét nhắc nhở mỗi `20s`
- Luồng đồng bộ ngày lễ từ GitHub
- Luồng kiểm tra bản cập nhật mới

Làm sao 5 luồng cùng dùng chung kết nối SQLite `NoteStore` mà không bị xung đột bộ nhớ (Data Race)? Xem `AppState` trong [main.rs](../apps/desktop/src-tauri/src/main.rs):
```rust
struct AppState {
    store: Mutex<NoteStore>,            // Khóa độc quyền: mỗi lần chỉ 1 luồng được dùng SQLite
    is_quitting: AtomicBool,            // Cờ true/false siêu nhanh, an toàn đa luồng không cần Mutex
    geometry_ready: AtomicBool,
    window_revealed: AtomicBool,
    ...
}
```
- **Lưu ý quan trọng khi dùng `Mutex`:** Luôn thu nhỏ phạm vi `{ let store = lock_store(&state)?; ... }` trong một khối dấu ngoặc nhọn `{ }` để **tự động mở khóa (Drop)** càng sớm càng tốt, tránh giữ khóa khi đang gọi mạng hoặc gọi lệnh UI!

---

## Bài 6: Pattern Matching (`match` và `if let`)

`match` giống `switch-case` nhưng mạnh hơn gấp nhiều lần: nó **ép bạn phải xử lý đủ mọi trường hợp** (Exhaustive Checking).

Xem cách xử lý sự kiện bấm menu khay hệ thống trong [main.rs](../apps/desktop/src-tauri/src/main.rs):
```rust
match event.id().as_ref() {
    "tray_open_window" => { let _ = apply_window_mode(app, &window, "window"); }
    "tray_toggle_desktop" => { /* chuyển đổi chế độ ghim nền */ }
    "tray_quit" => {
        state.is_quitting.store(true, Ordering::SeqCst);
        app.exit(0);
    }
    _ => {} // Nhánh mặc định bắt mọi trường hợp còn lại
}
```
Và khi chỉ quan tâm 1 trường hợp duy nhất, dùng `if let` cho gọn:
```rust
if let Some(window) = app.get_webview_window("main") {
    let _ = window.show();
}
```

---

## Bài 7: Biên dịch đa nền tảng `#[cfg(windows)]` & `unsafe` FFI

Dự án của chúng ta có thể **biên dịch và chạy Unit Test ngay trên Linux**, đồng thời **cross-compile sang file `.exe` cho Windows**! Bí quyết nằm ở thuộc tính `#[cfg(...)]` trong [platform.rs](../apps/desktop/src-tauri/src/platform.rs):

```rust
#[cfg(windows)]
pub fn apply_desktop_pinning(window: &WebviewWindow, pinned_to_desktop: bool) {
    use windows_sys::Win32::UI::WindowsAndMessaging::{FindWindowW, SetWindowLongPtrW, GWLP_HWNDPARENT};
    // Gọi trực tiếp hàm C của hệ điều hành Windows phải đặt trong khối `unsafe`
    unsafe {
        let progman = FindWindowW(progman_name.as_ptr(), null());
        if !progman.is_null() {
            SetWindowLongPtrW(hwnd, GWLP_HWNDPARENT, progman as isize);
        }
    }
}

#[cfg(not(windows))]
pub fn apply_desktop_pinning(_window: &WebviewWindow, _pinned_to_desktop: bool) {
    // Trên Linux/macOS: hàm rỗng để biên dịch & chạy test không bị lỗi thiếu Windows API
}
```
- **Tại sao phải có khối `unsafe`?** Rust không thể tự kiểm tra mã C bên trong DLL của Windows (`user32.dll`, `dwmapi.dll`), nên Rust buộc lập trình viên khoanh vùng rõ ràng bằng `unsafe { ... }` — mọi đoạn code nguy hiểm đều nằm gọn trong `platform.rs` để dễ kiểm soát và rà soát lỗi.

---

## Bài 8: Sức mạnh của Macro lúc biên dịch (`include_str!`, `env!`, `#[tauri::command]`)

Macro trong Rust (có dấu `!` hoặc thuộc tính `#[...]`) chạy **ngay lúc biên dịch**, giúp tạo ra file `.exe` độc lập không phụ thuộc file ngoài:

1. **`include_str!("../../../../CHANGELOG.md")`** trong [main.rs](../apps/desktop/src-tauri/src/main.rs):
   - Nhúng thẳng nội dung file `CHANGELOG.md` vào trong file `.exe` thành hằng số chuỗi `&'static str`. Mở app không cần đọc ổ cứng!
2. **`env!("CARGO_PKG_VERSION")`** trong [updater.rs](../apps/desktop/src-tauri/src/updater.rs):
   - Tự lấy đúng số phiên bản trong `Cargo.toml` (vd `"0.3.2"`) lúc biên dịch.
3. **`#[tauri::command]`**:
   - Biến một hàm Rust bình thường thành một API mà JavaScript gọi được qua `invoke("ten_ham", { ... })` với đầy đủ kiểm tra kiểu dữ liệu tự động.

---

## Bài 9: Viết Unit Test ngay trong cùng tệp mã nguồn

Trong Rust, bạn không cần cài thêm Jest/Mocha/JUnit — Unit Test được viết ngay ở cuối mỗi file `.rs` trong khối `#[cfg(test)] mod tests`:

Xem ví dụ trong [crates/calendar-core/src/lunar.rs](../crates/calendar-core/src/lunar.rs) và [crates/calendar-storage/src/repository.rs](../crates/calendar-storage/src/repository.rs):
```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_vietnamese_tet_dates() {
        // Kiểm tra Mùng 1 Tết Bính Ngọ 2026 đúng là ngày 17/02/2026 Dương lịch
        let lunar = convert_solar_to_lunar(17, 2, 2026, VIETNAM_TIMEZONE);
        assert_eq!((lunar.day, lunar.month, lunar.year), (1, 1, 2026));
    }
}
```
- Đoạn `#[cfg(test)]` chỉ biên dịch khi bạn chạy `cargo test --workspace` và **bị loại bỏ hoàn toàn** khi chạy `cargo build --release` nên không làm tăng dung lượng file `.exe`!

---

## Bài 10: 3 bài tập thực hành nhỏ cho người mới (Tự tay code Rust!)

Bạn có thể thử chỉnh sửa ngay trên dự án này và chạy `cargo test --workspace` để kiểm tra kết quả:

### Thử thách 1 (Dễ — 5 phút): Thêm 1 ngày lễ mới vào `calendar-core`
1. Mở [crates/calendar-core/src/holidays.rs](../crates/calendar-core/src/holidays.rs).
2. Thêm một ngày kỷ niệm (ví dụ Ngày Lập trình viên `13/09` dạng `HolidayKind::Traditional`).
3. Thêm 1 hàm `#[test]` kiểm tra `holidays_for_date(13, 9, 2026, ...)` có chứa ngày lễ đó không.
4. Chạy `cargo test -p calendar-core` và thấy kết quả xanh `ok`!

### Thử thách 2 (Trung bình — 15 phút): Thêm tùy chọn nhắc trước **7 ngày**
1. Trong [crates/calendar-storage/src/repository.rs](../crates/calendar-storage/src/repository.rs), hàm `due_reminders` đã quét sẵn `offset in 0..=7u32`!
2. Mở [apps/desktop/frontend/index.html](../apps/desktop/frontend/index.html), tìm `<select id="note-remind-before">` và thêm `<option value="7">Trước 1 tuần</option>`.
3. Viết thêm 1 test trong `repository.rs` chứng minh ghi chú có `remind_before_days: 7` được nhắc trước đúng 7 ngày.

### Thử thách 3 (Nâng cao — 30 phút): Thêm lệnh đếm số ghi chú chưa hoàn thành hôm nay
1. Trong `crates/calendar-storage/src/repository.rs`, thêm hàm `pub fn pending_today_count(&self, today: NaiveDate) -> Result<usize, StorageError>`.
2. Trong `apps/desktop/src-tauri/src/main.rs`, tạo lệnh `#[tauri::command] fn get_pending_today_count(...)` và đăng ký vào `tauri::generate_handler![...]`.
3. Gọi thử từ `apps/desktop/frontend/app.js` bằng `await invoke("get_pending_today_count")` và hiển thị lên giao diện!

---

### Lời khuyên nhỏ khi tự học Rust
- **Đừng ngại thông báo lỗi của `rustc` (trình biên dịch Rust):** Trình biên dịch Rust nổi tiếng là "người thầy tận tâm nhất" — nó không chỉ chỉ rõ dòng lỗi mà thường gợi ý luôn cách sửa chính xác.
- **Đọc code theo thứ tự từ đơn giản đến phức tạp:**
  `text.rs` → `models.rs` → `holidays.rs` → `lunar.rs` → `almanac.rs` → `db.rs` → `repository.rs` → `day_icon.rs` → `updater.rs` → `platform.rs` → `reminder.rs` → `main.rs`.

---

👉 **Tiếp theo:** Đọc **[04 — Hướng dẫn Tạo bản Release & Phát hành](04-huong-dan-phat-hanh-release.md)** để biết cách đóng gói, đẩy tag GitHub Actions và phát hành bản cập nhật tới người dùng!
