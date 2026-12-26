# Tài liệu Kiến trúc & Tự học Rust — Lịch Việt & Ghi chú

Chào mừng bạn đến với bộ tài liệu kỹ thuật của dự án **Lịch Việt & Ghi chú (CalenderDesktop)** — một ứng dụng Windows Desktop thực tế được viết bằng **Rust (`Tauri v2` + `SQLite`)**.

Bộ tài liệu này được biên soạn theo phong cách **dễ hiểu cho người mới bắt đầu**, giúp bạn vừa nắm trọn cách thiết kế một phần mềm Windows hoàn chỉnh, vừa học được các khái niệm cốt lõi của **ngôn ngữ lập trình Rust** qua mã nguồn thật.

---

## Bản đồ tổng quan kiến trúc 3 tầng

```mermaid
flowchart LR
    UI["Giao diện Web (HTML/CSS/JS)<br/>apps/desktop/frontend"] <-->|"Tauri IPC<br/>(invoke / emit)"| BACKEND["Backend Rust + Win32<br/>apps/desktop/src-tauri"]
    BACKEND --> CORE["Lõi tính toán thuần Rust<br/>crates/calendar-core"]
    BACKEND --> STORAGE["Tầng lưu trữ SQLite<br/>crates/calendar-storage"]
    STORAGE --> CORE
    STORAGE <--> DB[("notes.db<br/>SQLite cục bộ")]
    BACKEND <--> WIN["Windows OS API<br/>(Progman, DWM, Tray, Registry)"]
    BACKEND -.->|"Đồng bộ & Cập nhật<br/>(Tùy chọn khi có mạng)"| GH["GitHub Raw / Releases"]
```

---

## Lộ trình đọc tài liệu (khuyên dùng cho người mới)

| Thứ tự | Tài liệu | Nội dung chính | Thời gian đọc |
| :---: | :--- | :--- | :---: |
| **1** | **[01 — Cấu trúc thư mục & Tập tin](01-cau-truc-thu-muc.md)** | Hiểu mô hình **Cargo Workspace** (tách 3 crate), vai trò từng file `.rs`, `.html`, `.js`, `.json` và cách các tầng gọi nhau. | ~10 phút |
| **2** | **[02 — Phân tích tính năng & Sơ đồ Flowchart](02-phan-tich-tinh-nang-va-flowchart.md)** | Phân tích 7 nhóm tính năng lớn, **6 sơ đồ Flowchart / SequenceDiagram** chi tiết và thiết kế bảng SQLite (`ER Diagram`). | ~15 phút |
| **3** | **[03 — Học ngôn ngữ Rust thực chiến từ dự án](03-hoc-rust-tu-du-an-nay.md)** | Giải thích dễ hiểu 10 khái niệm quan trọng nhất của Rust (`struct/enum`, `Option/Result`, Ownership, `Mutex`, `unsafe` Win32, Macro, Unit Test) kèm bài tập thực hành. | ~20 phút |
| **4** | **[04 — Hướng dẫn Tạo bản Release & Phát hành](04-huong-dan-phat-hanh-release.md)** | Quy trình 4 bước ra phiên bản mới bằng `release.sh`/`release.bat`, sơ đồ CI/CD GitHub Actions, phân biệt bản Portable vs NSIS/MSI và xử lý lỗi thường gặp. | ~10 phút |

---

## Các tài liệu liên quan ở thư mục gốc

- **[README.md](../README.md)**: Giới thiệu nhanh tính năng, lệnh build/test và cách phát hành bản mới.
- **[CHANGELOG.md](../CHANGELOG.md)**: Nhật ký thay đổi *(What's New)* từ `v0.1.0` đến `v0.3.9` (được nhúng trực tiếp vào phần mềm).
- **[data/holidays.json](../data/holidays.json)**: Tệp mẫu JSON đồng bộ ngày lễ công ty & ngày nghỉ bù.
