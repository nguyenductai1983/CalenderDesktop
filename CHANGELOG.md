# Nhật ký thay đổi & Tính năng mới (What's New)

Tài liệu ghi lại toàn bộ các tính năng mới, cải tiến giao diện và sửa lỗi của ứng dụng **Lịch Việt & Ghi chú (Windows Desktop - Rust)** qua từng phiên bản.

---

## [v0.3.9] - 2026-12-26 *(Bản mới nhất)*

### Sửa lỗi quan trọng & Tài liệu
- **Sửa triệt để lỗi treo / không lưu được ghi chú trên Windows**: Tách việc kiểm tra và mở cửa sổ Popup nhắc nhở sang luồng nền riêng (tránh deadlock WebView2 khi lưu ghi chú cho hôm nay hoặc bấm *Thử thông báo*).
- **Đồng bộ tham số WebView2 cho cửa sổ Popup nhắc nhở**: Đảm bảo cửa sổ `"reminder-popup"` dùng cùng cấu hình `additional_browser_args` với cửa sổ chính (khắc phục lỗi môi trường WebView2 `0x8007139F`).
- **Tăng độ ổn định biểu mẫu ghi chú**: Chuyển kiểm tra ngày & tiêu đề sang JavaScript rõ ràng (không bị kẹt ngầm bởi HTML5 validation), tự khóa nút khi đang lưu để tránh tạo trùng ghi chú.
- **Bổ sung hướng dẫn phát hành Release**: Thêm tài liệu chi tiết quy trình tạo bản phát hành & CI/CD tại `docs/04-huong-dan-phat-hanh-release.md`.

---

## [v0.3.5 – v0.3.8] - 2026-12-19 – 2026-12-22

### Tính năng mới & Tối ưu quan trọng
- **Tự cập nhật tại chỗ cho bản Portable**: Khi chạy bản Portable `.exe`, bấm **Cập nhật tự động ngay** sẽ tự tải bản mới, kiểm tra tệp hợp lệ, tự thay thế tệp `.exe` cũ và khởi động lại ngay — không cần chạy trình cài đặt, giữ nguyên `data\notes.db`, shortcut và Autostart.
- **Tự động sao lưu ngầm hằng ngày (Auto-Backup)**: Tự lưu bản dự phòng JSON vào thư mục `data\backups\` mỗi ngày 1 lần trên luồng nền (chạy sau 5 giây, không ảnh hưởng tốc độ khởi động), tự dọn giữ tối đa 7 bản gần nhất; bổ sung nút **Mở thư mục dữ liệu** trong `⚙ Cài đặt`.
- **Cửa sổ con soạn ghi chú thoáng rộng**: Dùng chung hộp thoại nổi ở chính giữa cho cả chế độ Cửa sổ thường lẫn Ghim nền Desktop, hỗ trợ **đổi ngày trực tiếp** khi tạo/dời lịch ghi chú và phím tắt **`Ctrl + Enter`** lưu nhanh.
- **Nút `⚙ Cài đặt` gọn gàng hơn**: Chuyển thanh tab cũ thành 1 nút bánh răng **Cài đặt** rõ nghĩa trên thanh công cụ.
- **Tối ưu dung lượng siêu nhẹ (~73%) & Tiết kiệm RAM**: Bật cấu hình biên dịch tối ưu (`strip`, `lto = "thin"`, `opt-level = "s"`) giảm file `.exe` còn khoảng **6–8 MB**; tinh gọn tiến trình WebView2, lazy-load 12 hình nền Con Giáp, giảm lớp blur GPU thừa và chủ động trả Working Set RAM về Windows khi thu gọn/ghim nền.
- **Tùy chọn ngày đầu tuần (`T2 → CN` ↔ `CN → T7`) & Tô nền dịu cuối tuần**: Đổi nhanh 1 chạm ngay trên thanh lịch hoặc trong `⚙ Cài đặt` giữa kiểu công sở (Thứ 2 đầu tuần) và kiểu lịch treo tường truyền thống (Chủ Nhật đỏ ở cột đầu bên trái), kết hợp tô nền dịu nhẹ cho cột Thứ 7 & Chủ Nhật.
- **Chế độ Tiết kiệm RAM (tắt GPU & hiệu ứng)**: Bổ sung công tắc ngay trong `⚙ Cài đặt` (kèm hướng dẫn & tự khởi động lại 1 chạm) cho phép tắt hoàn toàn tiến trình **WebView2 GPU Process**, ẩn hình nền và hiệu ứng trong suốt để giảm thêm ~40–80 MB RAM trên máy 4–8 GB RAM.
- **Mẹo tiết kiệm RAM khi giữ hiệu ứng**: Chọn **Không hình nền** trong mục chọn hình nền 12 Con Giáp (hoặc để độ rõ Widget dưới `20%`) sẽ tắt hoàn toàn lớp ảnh nền, giúp giảm thêm dung lượng RAM & GPU.

---

## [v0.3.3] - 2026-12-17

### Tính năng mới — Nhắc nhở ghi chú (Note Reminder)
- **Tự động nhắc khi đến ngày có ghi chú**: Vòng lặp chạy ngầm siêu nhẹ trong Rust tự quét các ghi chú đến hạn (hỗ trợ cả **ngày Dương lịch** và **ghi chú lặp hằng năm theo Âm lịch**), hoạt động kể cả khi app đang ghim nền hoặc ẩn dưới khay hệ thống.
- **Đặt giờ nhắc & nhắc trước sự kiện**: Hỗ trợ đặt giờ nhắc cụ thể (`HH:MM`) hoặc để trống dùng giờ nhắc mặc định đầu ngày (`08:00`), kèm tùy chọn nhắc trước **1 ngày** hoặc **3 ngày** (rất hữu ích cho ngày giỗ Âm lịch, sinh nhật, hạn hợp đồng).
- **Popup nhắc nhở góc dưới bên phải màn hình**: Cửa sổ nổi gọn đẹp, đồng bộ giao diện Sáng/Tối, không cướp con trỏ gõ phím, tự đóng giải phóng RAM khi xử lý xong — hoạt động tin cậy 100% trên cả bản cài đặt lẫn bản Portable `.exe`.
- **Thao tác nhanh trên thông báo**:
  - **✓ Đã xong**: Hoàn thành ghi chú (ghi chú lặp Âm lịch chỉ hoàn thành kỳ năm nay, sang năm vẫn tự nhắc lại).
  - **⏰ Hoãn 15p / 1h (Snooze)**: Tạm hoãn và tự nhắc lại đúng hạn.
  - **Mở xem**: Mở thẳng cửa sổ lịch và nhảy tới đúng ngày của ghi chú.
  - **Âm thanh chuông nhẹ offline** (tạo bằng Web Audio API, có công tắc bật/tắt + nút **Thử thông báo** trong tab *Ghi chú và đồng bộ*).
- **Nâng cấp SQLite tương thích ngược 100%**: Tự động bổ sung cột nhắc nhở và bảng `reminder_logs` vào tệp `notes.db` cũ mà không mất ghi chú; tệp sao lưu JSON bản cũ vẫn khôi phục bình thường.

---

## [v0.3.2] - 2026-12-17

### Cải tiến & Sửa lỗi
- **Nhà phát hành Nguyen Tai**: Đổi định danh ứng dụng sang `com.nguyentai.calenderdesktop` và nhà phát hành (`Publisher`) sang **Nguyen Tai** trên bộ cài Windows (`.exe` / `.msi`), giữ cơ chế tự động kế thừa `notes.db` từ thư mục `%APPDATA%\Company` cũ.
- **Cập nhật tự động mượt mà không kẹt tiến trình**:
  - Khi bấm **Tải & Cài đặt ngay** trong app, chương trình tự thoát hoàn toàn trước khi bộ cài bật lên để nhả sạch khóa tệp `.exe`, SQLite và khóa single-instance.
  - Bổ sung hook NSIS (`NSIS_HOOK_PREINSTALL` / `NSIS_HOOK_PREUNINSTALL`) tự đóng chương trình chạy ngầm kể cả khi người dùng chạy bộ cài thủ công.

---

## [v0.3.1] - 2026-12-17

### Cải tiến trải nghiệm Desktop Widget
- **Khởi động chế độ ghim nền không còn chớp cửa sổ**: Khởi tạo cửa sổ ở trạng thái ẩn (`visible: false`), tắt hiệu ứng pop-in của Windows DWM khi ghim, hoàn tất render rồi mới hiện dần êm ái (`fade-in 200ms`).
- **Trong suốt siêu sâu từ 1% đến 100%**: Gỡ bỏ toàn bộ khung nền trắng đục ở các nút, thẻ Can Chi và khu vực ghi chú khi ở chế độ trong suốt.
- **Khắc phục mờ nhòe chữ trên nền trong suốt**: Gỡ bỏ lớp bóng phát sáng tán xạ và tự tắt `backdrop-filter` khi độ rõ dưới 20% để WebView2 vẽ chữ sắc nét 1:1.
- **Hộp soạn ghi chú nổi (Floating Modal) trên Widget**: Bấm *+ Thêm ghi chú* hoặc *Sửa* ở chế độ ghim nền mở hộp thoại rộng rãi ở chính giữa, không còn bị thiếu chiều cao.

---

## [v0.3.0] - 2026-12-17

### Tính năng mới
- **Icon động hiển thị số ngày hiện tại (`1`–`31`)**: Tự động vẽ và cập nhật icon tờ lịch mang đúng số ngày hôm nay lên cả thanh **Taskbar** và khay **System Tray**, tự đổi sang ngày mới ngay sau `00:00`.

---

## [v0.2.7 – v0.2.9] - 2026-12-16

### Cải tiến giao diện & Trải nghiệm sử dụng
- **Tối ưu độ tương phản & kích thước số lịch**: Phóng to số Dương lịch căn giữa, tăng độ rõ số Âm lịch (đỏ đậm cho Mùng 1 & Rằm), làm rõ chấm Hoàng Đạo màu hổ phách, phân biệt rõ ngày trong tháng và ngoài tháng bằng nền xám dịu.
- **Tối ưu không gian & bố cục**:
  - Giảm khoảng trống trên đỉnh mỗi ô ngày để số Dương lịch thoáng và dễ đọc.
  - Thu gọn thông báo cập nhật thành huy hiệu nhỏ trên thanh tiêu đề (bấm để xem chi tiết & tải).
  - Thêm khối thu gọn **Ngày lễ trong tháng** ở cột phải.
  - Làm nổi bật tab **Lịch** và **Ghi chú và đồng bộ**; hỗ trợ phím tắt tìm nhanh `Ctrl+F` (và `Ctrl+K`).
- **Menu & Tiện ích**: Sửa lỗi menu `⋮` bị che bởi khung ghi chú, bổ sung nút **Thoát hoàn toàn**, tự đồng bộ `Cargo.lock` trong `release.sh` / `release.bat`.

---

## [v0.2.3 – v0.2.6] - 2026-12-16

### Tính năng mới
- **Xem Ngày Tốt / Xấu & Hoàng Đạo**: Tính tự động **Hoàng Đạo / Hắc Đạo (12 Thần Sát)**, **12 Trực**, **6 Giờ Hoàng Đạo trong ngày**, gợi ý việc nên làm / nên tránh và cảnh báo ngày **Nguyệt Kỵ / Tam Nương**.
- **Bộ hình nền 12 Con Giáp Việt Nam (Mão = Mèo, Sửu = Trâu)**: 12 tranh màu nước SVG tích hợp sẵn (tự chọn theo năm Âm lịch hoặc chọn thủ công) + hỗ trợ tải ảnh nền tùy chỉnh từ máy tính và chỉnh độ mờ.
- **Chế độ Portable-First & Single-Instance**:
  - Ưu tiên lưu `data/notes.db` ngay cạnh file `.exe` (dự phòng `%APPDATA%` nếu chạy ở thư mục chỉ đọc).
  - Chặn mở trùng nhiều cửa sổ (`tauri-plugin-single-instance`), mở lần 2 sẽ tự gọi cửa sổ đang chạy lên.
- **Đồng bộ ngày lễ từ tệp offline**: Cho phép nhập trực tiếp tệp `holidays.json` từ máy tính bên cạnh đồng bộ từ GitHub.

---

## [v0.1.0 – v0.2.2] - 2026-12-16

### Phiên bản nền tảng
- **Lịch Dương – Âm Việt Nam (UTC+7)** theo thuật toán Hồ Ngọc Đức viết thuần Rust, Can Chi ngày/tháng/năm, đủ 5 ngày Tết Nguyên Đán (Giao thừa 29/30 Tết đến Mùng 4) và Ngày Văn hóa Việt Nam (24/11).
- **Quản lý ghi chú SQLite**: CRUD ghi chú, nhãn màu, ghim đầu danh sách, lặp hằng năm theo Âm lịch, tìm kiếm tiếng Việt không dấu, sao lưu / khôi phục JSON.
- **Chế độ kép Cửa sổ đầy đủ ↔ Ghim màn hình nền (Desktop Widget)**: Không bị ẩn khi nhấn `Win + D`, giữ nguyên gõ tiếng Việt UniKey/EVKey, hỗ trợ System Tray và tự khởi động cùng Windows (HKCU Registry).
- **Tự động build & cập nhật qua GitHub Releases**: Workflow GitHub Actions đóng gói `.msi`, NSIS `setup.exe`, bản Portable `.exe`, kiểm tra phiên bản mới ngay trong app và kịch bản phát hành `release.sh` / `release.bat`.
