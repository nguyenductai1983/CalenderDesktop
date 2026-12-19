use tauri::WebviewWindow;

/// Gắn hoặc gỡ chế độ ghim sát màn hình nền Desktop trên Windows:
/// - Khi bật: gắn owner vào cửa sổ `Progman` để không bị ẩn khi bấm `Win + D` (Show Desktop),
///   đồng thời đặt ở tầng dưới cùng (`HWND_BOTTOM`) để không che cửa sổ làm việc khác.
///   Giữ nguyên cửa sổ dạng top-level nên WebView2 & bộ gõ tiếng Việt (UniKey/EVKey) hoạt động 100%.
/// - Khi tắt: gỡ owner (`0`) để trở về cửa sổ Windows bình thường.
#[cfg(windows)]
pub fn apply_desktop_pinning(window: &WebviewWindow, pinned_to_desktop: bool) {
    use std::ffi::c_void;
    use std::mem::size_of;
    use std::ptr::null;
    use windows_sys::Win32::Foundation::HWND;
    use windows_sys::Win32::Graphics::Dwm::{
        DwmSetWindowAttribute, DWMWA_TRANSITIONS_FORCEDISABLED,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        FindWindowW, SetWindowLongPtrW, SetWindowPos, GWLP_HWNDPARENT, HWND_BOTTOM,
        HWND_NOTOPMOST, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE,
    };

    let Ok(hwnd_handle) = window.hwnd() else {
        return;
    };
    let hwnd: HWND = hwnd_handle.0 as HWND;

    unsafe {
        // Tắt hiệu ứng pop-in của Windows DWM khi ghim widget để tránh khung chữ nhật chớp lúc mở
        let disable_transitions: i32 = if pinned_to_desktop { 1 } else { 0 };
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_TRANSITIONS_FORCEDISABLED as u32,
            &disable_transitions as *const i32 as *const c_void,
            size_of::<i32>() as u32,
        );

        if pinned_to_desktop {
            let progman_name: Vec<u16> = "Progman\0".encode_utf16().collect();
            let progman = FindWindowW(progman_name.as_ptr(), null());
            if !progman.is_null() {
                SetWindowLongPtrW(hwnd, GWLP_HWNDPARENT, progman as isize);
            }
            SetWindowPos(
                hwnd,
                HWND_BOTTOM,
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
            );
        } else {
            SetWindowLongPtrW(hwnd, GWLP_HWNDPARENT, 0);
            SetWindowPos(
                hwnd,
                HWND_NOTOPMOST,
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE,
            );
        }
    }
}

#[cfg(not(windows))]
pub fn apply_desktop_pinning(_window: &WebviewWindow, _pinned_to_desktop: bool) {}

/// Kiểm tra ứng dụng có đang bật tự khởi động cùng Windows hay không (HKCU\...\Run)
#[cfg(windows)]
pub fn is_autostart_enabled() -> bool {
    use std::ptr::null_mut;
    use windows_sys::Win32::Foundation::ERROR_SUCCESS;
    use windows_sys::Win32::System::Registry::{
        RegCloseKey, RegOpenKeyExW, RegQueryValueExW, HKEY, HKEY_CURRENT_USER, KEY_READ,
    };

    let subkey: Vec<u16> = "Software\\Microsoft\\Windows\\CurrentVersion\\Run\0"
        .encode_utf16()
        .collect();
    let value_name: Vec<u16> = "LichVietNotes\0".encode_utf16().collect();

    unsafe {
        let mut hkey: HKEY = null_mut();
        if RegOpenKeyExW(
            HKEY_CURRENT_USER,
            subkey.as_ptr(),
            0,
            KEY_READ,
            &mut hkey,
        ) != ERROR_SUCCESS
        {
            return false;
        }
        let mut data_len: u32 = 0;
        let status = RegQueryValueExW(
            hkey,
            value_name.as_ptr(),
            null_mut(),
            null_mut(),
            null_mut(),
            &mut data_len,
        );
        RegCloseKey(hkey);
        status == ERROR_SUCCESS && data_len > 0
    }
}

/// Bật / tắt tự khởi động cùng Windows (không cần quyền Administrator vì ghi vào HKCU)
#[cfg(windows)]
pub fn set_autostart_enabled(enabled: bool) -> Result<(), String> {
    use std::ptr::null_mut;
    use windows_sys::Win32::Foundation::ERROR_SUCCESS;
    use windows_sys::Win32::System::Registry::{
        RegCloseKey, RegDeleteValueW, RegOpenKeyExW, RegSetValueExW, HKEY, HKEY_CURRENT_USER,
        KEY_SET_VALUE, REG_SZ,
    };

    let subkey: Vec<u16> = "Software\\Microsoft\\Windows\\CurrentVersion\\Run\0"
        .encode_utf16()
        .collect();
    let value_name: Vec<u16> = "LichVietNotes\0".encode_utf16().collect();

    unsafe {
        let mut hkey: HKEY = null_mut();
        let open_status = RegOpenKeyExW(
            HKEY_CURRENT_USER,
            subkey.as_ptr(),
            0,
            KEY_SET_VALUE,
            &mut hkey,
        );
        if open_status != ERROR_SUCCESS {
            return Err(format!("Không mở được Registry Startup (mã lỗi {open_status})"));
        }

        let res = if enabled {
            let exe_path = std::env::current_exe()
                .map_err(|e| format!("Không xác định được đường dẫn ứng dụng: {e}"))?;
            let command = format!("\"{}\"", exe_path.display());
            let wide: Vec<u16> = command.encode_utf16().chain(std::iter::once(0)).collect();
            let byte_len = (wide.len() * std::mem::size_of::<u16>()) as u32;
            let status = RegSetValueExW(
                hkey,
                value_name.as_ptr(),
                0,
                REG_SZ,
                wide.as_ptr() as *const u8,
                byte_len,
            );
            if status == ERROR_SUCCESS {
                Ok(())
            } else {
                Err(format!("Không ghi được khóa khởi động Windows (mã lỗi {status})"))
            }
        } else {
            let _ = RegDeleteValueW(hkey, value_name.as_ptr());
            Ok(())
        };

        RegCloseKey(hkey);
        res
    }
}

#[cfg(not(windows))]
pub fn is_autostart_enabled() -> bool {
    false
}

#[cfg(not(windows))]
pub fn set_autostart_enabled(_enabled: bool) -> Result<(), String> {
    Ok(())
}

/// Mở đường dẫn URL trên trình duyệt mặc định hoặc khởi chạy tệp cài đặt (.exe / .msi) trên hệ thống
#[cfg(windows)]
pub fn open_path_or_url(target: &str) -> Result<(), String> {
    use std::os::windows::process::CommandExt;
    use std::process::Command;

    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    Command::new("cmd")
        .args(["/C", "start", "", target])
        .creation_flags(CREATE_NO_WINDOW)
        .spawn()
        .map_err(|e| format!("Không thể mở tệp/liên kết trên Windows: {e}"))?;
    Ok(())
}

/// Khởi chạy bộ cài cập nhật sau độ trễ ~1 giây để ứng dụng hiện tại kịp thoát hoàn toàn,
/// nhả khóa tệp .exe / SQLite và single-instance trước khi bộ cài ghi đè.
#[cfg(windows)]
pub fn launch_installer_after_exit(target: &str) -> Result<(), String> {
    use std::os::windows::process::CommandExt;
    use std::process::Command;

    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    Command::new("cmd")
        .env("LV_UPDATER_TARGET", target)
        .raw_arg("/C \"ping -n 2 127.0.0.1 >nul & start \"\" \"%LV_UPDATER_TARGET%\"\"")
        .creation_flags(CREATE_NO_WINDOW)
        .spawn()
        .map_err(|e| format!("Không thể khởi chạy bộ cài cập nhật trên Windows: {e}"))?;
    Ok(())
}

/// Tự thay thế tệp `.exe` Portable tại chỗ sau khi ứng dụng hiện tại thoát hoàn toàn,
/// rồi tự khởi chạy lại phiên bản mới (không cần trình cài đặt, giữ nguyên tên tệp & `data/notes.db`).
#[cfg(windows)]
pub fn apply_portable_self_update_after_exit(
    current_exe: &str,
    new_exe: &str,
) -> Result<(), String> {
    use std::os::windows::process::CommandExt;
    use std::process::Command;

    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    // Dùng /V:ON với !VAR! để an toàn tuyệt đối với đường dẫn có dấu cách, tiếng Việt hoặc ngoặc đơn ()
    Command::new("cmd")
        .env("LV_CUR_EXE", current_exe)
        .env("LV_NEW_EXE", new_exe)
        .raw_arg(
            "/V:ON /C \"for /L %i in (1,1,20) do (ping -n 2 127.0.0.1 >nul & move /Y \"!LV_NEW_EXE!\" \"!LV_CUR_EXE!\" >nul 2>&1 && (start \"\" \"!LV_CUR_EXE!\" & exit 0))\"",
        )
        .creation_flags(CREATE_NO_WINDOW)
        .spawn()
        .map_err(|e| format!("Không thể khởi chạy tiến trình thay thế bản Portable: {e}"))?;
    Ok(())
}

/// Tự khởi động lại chính ứng dụng hiện tại sau độ trễ ~1 giây (dùng khi đổi Chế độ Tiết kiệm RAM)
/// để tiến trình cũ thoát hoàn toàn và nhả khóa single-instance trước khi tiến trình mới khởi chạy.
#[cfg(windows)]
pub fn relaunch_self_after_exit() -> Result<(), String> {
    use std::os::windows::process::CommandExt;
    use std::process::Command;

    let exe_path = std::env::current_exe()
        .map_err(|e| format!("Không xác định được tệp chương trình để khởi động lại: {e}"))?;
    let exe_str = exe_path.display().to_string();

    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    Command::new("cmd")
        .env("LV_RELAUNCH_EXE", exe_str)
        .raw_arg("/C \"ping -n 2 127.0.0.1 >nul & start \"\" \"%LV_RELAUNCH_EXE%\"\"")
        .creation_flags(CREATE_NO_WINDOW)
        .spawn()
        .map_err(|e| format!("Không thể khởi động lại ứng dụng trên Windows: {e}"))?;
    Ok(())
}

/// Chủ động trả các trang nhớ (Working Set) không còn dùng của tiến trình chính và toàn bộ
/// tiến trình con WebView2 về cho Windows Memory Manager (giảm đáng kể RAM khi chạy nền / thu gọn).
#[cfg(windows)]
pub fn trim_process_memory_tree() {
    use std::collections::{HashMap, HashSet};
    use std::mem::size_of;
    use windows_sys::Win32::Foundation::{CloseHandle, INVALID_HANDLE_VALUE};
    use windows_sys::Win32::System::Diagnostics::ToolHelp::{
        CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W,
        TH32CS_SNAPPROCESS,
    };
    use windows_sys::Win32::System::Memory::SetProcessWorkingSetSizeEx;
    use windows_sys::Win32::System::Threading::{
        GetCurrentProcess, GetCurrentProcessId, OpenProcess, PROCESS_SET_QUOTA,
    };

    unsafe {
        // 1. Thu gọn Working Set của chính tiến trình Rust hiện tại
        let _ = SetProcessWorkingSetSizeEx(GetCurrentProcess(), usize::MAX, usize::MAX, 0);

        // 2. Quét danh sách tiến trình để tìm đúng các tiến trình con (msedgewebview2.exe) thuộc app này
        let snapshot = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if snapshot == INVALID_HANDLE_VALUE || snapshot.is_null() {
            return;
        }

        let mut children_by_parent: HashMap<u32, Vec<u32>> = HashMap::new();
        let mut entry: PROCESSENTRY32W = std::mem::zeroed();
        entry.dwSize = size_of::<PROCESSENTRY32W>() as u32;

        if Process32FirstW(snapshot, &mut entry) != 0 {
            loop {
                children_by_parent
                    .entry(entry.th32ParentProcessID)
                    .or_default()
                    .push(entry.th32ProcessID);
                if Process32NextW(snapshot, &mut entry) == 0 {
                    break;
                }
            }
        }
        CloseHandle(snapshot);

        // Duyệt BFS thu thập toàn bộ cây tiến trình con (Browser -> GPU / Renderer / Utility)
        let root_pid = GetCurrentProcessId();
        let mut visited: HashSet<u32> = HashSet::new();
        let mut stack: Vec<u32> = vec![root_pid];
        visited.insert(root_pid);

        while let Some(pid) = stack.pop() {
            if let Some(children) = children_by_parent.get(&pid) {
                for &child_pid in children {
                    if visited.insert(child_pid) {
                        stack.push(child_pid);
                        let handle = OpenProcess(PROCESS_SET_QUOTA, 0, child_pid);
                        if !handle.is_null() {
                            let _ = SetProcessWorkingSetSizeEx(handle, usize::MAX, usize::MAX, 0);
                            CloseHandle(handle);
                        }
                    }
                }
            }
        }
    }
}

#[cfg(not(windows))]
pub fn relaunch_self_after_exit() -> Result<(), String> {
    use std::process::Command;
    let exe_path = std::env::current_exe()
        .map_err(|e| format!("Không xác định được tệp chương trình: {e}"))?;
    Command::new(exe_path)
        .spawn()
        .map_err(|e| format!("Không thể khởi động lại ứng dụng: {e}"))?;
    Ok(())
}

#[cfg(not(windows))]
pub fn trim_process_memory_tree() {}

#[cfg(not(windows))]
pub fn open_path_or_url(target: &str) -> Result<(), String> {
    use std::process::Command;
    Command::new("xdg-open")
        .arg(target)
        .spawn()
        .map_err(|e| format!("Không thể mở tệp/liên kết: {e}"))?;
    Ok(())
}

#[cfg(not(windows))]
pub fn launch_installer_after_exit(target: &str) -> Result<(), String> {
    open_path_or_url(target)
}

#[cfg(not(windows))]
pub fn apply_portable_self_update_after_exit(
    _current_exe: &str,
    new_exe: &str,
) -> Result<(), String> {
    open_path_or_url(new_exe)
}
