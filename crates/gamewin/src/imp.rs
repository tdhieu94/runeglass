use super::{game_from_title, GameWinError, GameWindow, Rect};
use std::mem::size_of;
use std::ptr::null_mut;
use windows_sys::Win32::Foundation::{GlobalFree, HWND, POINT, RECT};
use windows_sys::Win32::Graphics::Gdi::ClientToScreen;
use windows_sys::Win32::System::DataExchange::{
    CloseClipboard, EmptyClipboard, GetClipboardData, GetClipboardSequenceNumber, OpenClipboard,
    SetClipboardData,
};
use windows_sys::Win32::System::Memory::{GlobalAlloc, GlobalLock, GlobalUnlock, GMEM_MOVEABLE};
use windows_sys::Win32::System::Ole::CF_UNICODETEXT;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, MapVirtualKeyW, SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT,
    KEYEVENTF_KEYUP, MAPVK_VK_TO_VSC, VIRTUAL_KEY, VK_C, VK_CONTROL, VK_LBUTTON, VK_MENU,
    VK_RBUTTON, VK_RETURN, VK_SHIFT, VK_V,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    GetClientRect, GetCursorPos, GetForegroundWindow, GetSystemMetrics, GetWindowLongPtrW,
    GetWindowRect, GetWindowTextW, GetWindowThreadProcessId, IsWindow, IsWindowVisible,
    SetForegroundWindow, SetWindowLongPtrW, SetWindowPos, ShowWindow, SwitchToThisWindow,
    GWL_EXSTYLE, SM_SWAPBUTTON, SWP_NOACTIVATE, SWP_NOSIZE, SWP_NOZORDER, SW_HIDE,
    SW_SHOWNOACTIVATE, WS_EX_LAYERED, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TRANSPARENT,
};

/// Cửa sổ đang ở foreground có thuộc chính tiến trình Runeglass không
/// (ví dụ người chơi vừa bấm icon dock hoặc overlay).
pub fn foreground_is_own() -> bool {
    unsafe {
        let hwnd: HWND = GetForegroundWindow();
        if hwnd.is_null() {
            return false;
        }
        let mut pid = 0u32;
        GetWindowThreadProcessId(hwnd, &mut pid);
        pid != 0 && pid == windows_sys::Win32::System::Threading::GetCurrentProcessId()
    }
}

pub fn foreground_game() -> Option<GameWindow> {
    unsafe {
        let hwnd: HWND = GetForegroundWindow();
        if hwnd.is_null() {
            return None;
        }
        let mut buf = [0u16; 128];
        let len = GetWindowTextW(hwnd, buf.as_mut_ptr(), buf.len() as i32);
        if len <= 0 {
            return None;
        }
        let title = String::from_utf16_lossy(&buf[..len as usize]);
        let game = game_from_title(&title)?;
        let mut rc: RECT = std::mem::zeroed();
        if GetClientRect(hwnd, &mut rc) == 0 {
            return None;
        }
        let mut origin = POINT { x: 0, y: 0 };
        ClientToScreen(hwnd, &mut origin);
        Some(GameWindow {
            hwnd: hwnd as isize,
            game,
            client: Rect {
                x: origin.x,
                y: origin.y,
                width: rc.right - rc.left,
                height: rc.bottom - rc.top,
            },
        })
    }
}

fn key(vk: VIRTUAL_KEY, up: bool) -> INPUT {
    INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: vk,
                // Game đọc raw input theo scan code, nên điền cả scan code như phím thật.
                wScan: unsafe { MapVirtualKeyW(vk as u32, MAPVK_VK_TO_VSC) } as u16,
                dwFlags: if up { KEYEVENTF_KEYUP } else { 0 },
                time: 0,
                dwExtraInfo: 0,
            },
        },
    }
}

fn is_down(vk: VIRTUAL_KEY) -> bool {
    unsafe { (GetAsyncKeyState(vk as i32) as u16 & 0x8000) != 0 }
}

fn send(seq: &[INPUT]) -> bool {
    seq.is_empty()
        || unsafe { SendInput(seq.len() as u32, seq.as_ptr(), size_of::<INPUT>() as i32) } as usize
            == seq.len()
}

/// Gửi đúng một tổ hợp Ctrl+C (hoặc Ctrl+Alt+C nếu `advanced`), làm như Exiled Exchange 2:
/// 1. nhả phím chính của phím tắt (`release_vk`, ví dụ D của Ctrl+D) để game không coi
///    là D đang bị giữ (D thường gán cho kỹ năng/di chuyển);
/// 2. nhấn các phím bổ trợ người chơi chưa giữ, gõ C;
/// 3. nhả phím bổ trợ sau 10 ms (game hay bỏ sót lệnh nhả nếu gửi liền).
pub fn send_copy(advanced: bool, release_vk: Option<u16>) -> Result<(), GameWinError> {
    if let Some(vk) = release_vk {
        send(&[key(vk, true)]);
    }
    let mut mods = Vec::with_capacity(2);
    if !is_down(VK_CONTROL) {
        mods.push(VK_CONTROL);
    }
    if advanced && !is_down(VK_MENU) {
        mods.push(VK_MENU);
    }
    let mut seq: Vec<INPUT> = mods.iter().map(|&m| key(m, false)).collect();
    seq.push(key(VK_C, false));
    seq.push(key(VK_C, true));
    let ok = send(&seq);
    std::thread::sleep(std::time::Duration::from_millis(10));
    let up: Vec<INPUT> = mods.iter().rev().map(|&m| key(m, true)).collect();
    send(&up);
    if ok {
        Ok(())
    } else {
        Err(GameWinError::GameNotFocused)
    }
}

/// Enter (mở ô chat), Ctrl+V, Enter: một dòng chat đã nằm sẵn trong clipboard.
/// Nhả phím của phím tắt và các phím bổ trợ trước, vì Ctrl/Alt/Shift+Enter có nghĩa khác.
pub fn send_paste_line(release_vk: Option<u16>) -> Result<(), GameWinError> {
    let mut up: Vec<INPUT> = release_vk.iter().map(|&vk| key(vk, true)).collect();
    for m in [VK_CONTROL, VK_MENU, VK_SHIFT] {
        if is_down(m) {
            up.push(key(m, true));
        }
    }
    send(&up);
    let ok = send(&[
        key(VK_RETURN, false),
        key(VK_RETURN, true),
        key(VK_CONTROL, false),
        key(VK_V, false),
        key(VK_V, true),
        key(VK_CONTROL, true),
        key(VK_RETURN, false),
        key(VK_RETURN, true),
    ]);
    if ok {
        Ok(())
    } else {
        Err(GameWinError::GameNotFocused)
    }
}

/// Phím Ctrl đang được giữ (giữ Ctrl thì bảng giá không tự đóng khi rê chuột, như EE2).
pub fn ctrl_down() -> bool {
    is_down(VK_CONTROL)
}

/// Nút chuột trái (theo nghĩa người dùng, kể cả khi Windows đảo hai nút) đang được giữ.
/// Chỉ dùng trong lúc người chơi kéo cửa sổ của Runeglass.
pub fn left_button_down() -> bool {
    let swapped = unsafe { GetSystemMetrics(SM_SWAPBUTTON) } != 0;
    is_down(if swapped { VK_RBUTTON } else { VK_LBUTTON })
}

/// Dời cửa sổ của Runeglass, giữ nguyên cỡ và không lấy focus.
pub fn move_window(hwnd: isize, x: i32, y: i32) {
    unsafe {
        SetWindowPos(
            hwnd as HWND,
            null_mut(),
            x,
            y,
            0,
            0,
            SWP_NOACTIVATE | SWP_NOSIZE | SWP_NOZORDER,
        );
    }
}

/// HWND đang ở foreground (0 nếu không có cửa sổ nào).
pub fn foreground_hwnd() -> isize {
    unsafe { GetForegroundWindow() as isize }
}

/// Cửa sổ `hwnd` đang ở foreground.
pub fn is_foreground(hwnd: isize) -> bool {
    unsafe { GetForegroundWindow() as isize == hwnd }
}

/// Đưa một cửa sổ (overlay của Runeglass hoặc lại cửa sổ game) lên foreground.
/// Không gửi phím hay chuột nào, chỉ đổi cửa sổ nhận input như EE2 làm khi chuột vào bảng giá.
/// Không dùng AttachThreadInput (nối hàng đợi input với game có thể làm treo cả hai bên).
/// Thử SetForegroundWindow trước; Windows từ chối (tiến trình không ở foreground) thì dùng
/// SwitchToThisWindow như Alt+Tab.
pub fn focus_window(hwnd: isize) -> bool {
    unsafe {
        let h = hwnd as HWND;
        if IsWindow(h) == 0 {
            return false;
        }
        if GetForegroundWindow() == h {
            return true;
        }
        if SetForegroundWindow(h) == 0 || GetForegroundWindow() != h {
            SwitchToThisWindow(h, 1);
        }
        GetForegroundWindow() == h
    }
}

/// Cửa sổ đang hiện không (gọi thẳng Win32, không chờ luồng giao diện của Tauri).
pub fn window_visible(hwnd: isize) -> bool {
    unsafe { IsWindowVisible(hwnd as HWND) != 0 }
}

/// Khung cửa sổ, toạ độ màn hình (pixel vật lý).
pub fn window_rect(hwnd: isize) -> Option<Rect> {
    unsafe {
        let mut rc: RECT = std::mem::zeroed();
        (GetWindowRect(hwnd as HWND, &mut rc) != 0).then_some(Rect {
            x: rc.left,
            y: rc.top,
            width: rc.right - rc.left,
            height: rc.bottom - rc.top,
        })
    }
}

pub fn clipboard_sequence() -> u32 {
    unsafe { GetClipboardSequenceNumber() }
}

pub fn read_clipboard_text() -> Option<String> {
    unsafe {
        if OpenClipboard(null_mut()) == 0 {
            return None;
        }
        let result = (|| {
            let handle = GetClipboardData(CF_UNICODETEXT as u32);
            if handle.is_null() {
                return None;
            }
            let ptr = GlobalLock(handle) as *const u16;
            if ptr.is_null() {
                return None;
            }
            let mut len = 0usize;
            while *ptr.add(len) != 0 && len < 1 << 20 {
                len += 1;
            }
            let text = String::from_utf16_lossy(std::slice::from_raw_parts(ptr, len));
            GlobalUnlock(handle);
            Some(text)
        })();
        CloseClipboard();
        result
    }
}

/// Ghi chữ vào clipboard (người chơi tự dán vào game bằng Ctrl+V).
pub fn write_clipboard_text(text: &str) -> bool {
    let wide: Vec<u16> = text.encode_utf16().chain(std::iter::once(0)).collect();
    unsafe {
        if OpenClipboard(null_mut()) == 0 {
            return false;
        }
        let ok = (|| {
            let mem = GlobalAlloc(GMEM_MOVEABLE, wide.len() * 2);
            if mem.is_null() {
                return false;
            }
            let ptr = GlobalLock(mem) as *mut u16;
            if ptr.is_null() {
                GlobalFree(mem);
                return false;
            }
            std::ptr::copy_nonoverlapping(wide.as_ptr(), ptr, wide.len());
            GlobalUnlock(mem);
            EmptyClipboard();
            if SetClipboardData(CF_UNICODETEXT as u32, mem).is_null() {
                GlobalFree(mem);
                return false;
            }
            true
        })();
        CloseClipboard();
        ok
    }
}

/// Cửa sổ overlay không bao giờ lấy focus của game và không hiện trên Alt+Tab.
pub fn make_overlay_window(hwnd: isize) {
    unsafe {
        let h = hwnd as HWND;
        let ex = GetWindowLongPtrW(h, GWL_EXSTYLE);
        SetWindowLongPtrW(
            h,
            GWL_EXSTYLE,
            ex | (WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW) as isize,
        );
    }
}

/// Bật/tắt cho chuột đi xuyên qua cửa sổ, giữ nguyên các kiểu mở rộng khác.
/// `set_ignore_cursor_events` của Tauri ghi lại toàn bộ kiểu cửa sổ theo cờ của tao, làm mất
/// WS_EX_NOACTIVATE (và cả WS_VISIBLE vì tao không biết cửa sổ đang hiện).
pub fn set_click_through(hwnd: isize, on: bool) {
    unsafe {
        let h = hwnd as HWND;
        let bits = (WS_EX_TRANSPARENT | WS_EX_LAYERED) as isize;
        let ex = GetWindowLongPtrW(h, GWL_EXSTYLE);
        SetWindowLongPtrW(h, GWL_EXSTYLE, if on { ex | bits } else { ex & !bits });
    }
}

/// Hiện cửa sổ overlay mà KHÔNG lấy focus của game (SW_SHOWNOACTIVATE).
/// `show()` của Tauri dùng SW_SHOW, làm game mất focus: PoE đóng túi đồ, phím đang giữ bị kẹt.
pub fn show_no_activate(hwnd: isize) {
    unsafe {
        ShowWindow(hwnd as HWND, SW_SHOWNOACTIVATE);
    }
}

/// Ẩn cửa sổ bằng SW_HIDE. Phải dùng cái này cho cửa sổ đã hiện bằng `show_no_activate`:
/// tao không biết cửa sổ đang hiện (cờ VISIBLE vẫn tắt) nên `hide()` của Tauri không làm gì.
pub fn hide_window(hwnd: isize) {
    unsafe {
        ShowWindow(hwnd as HWND, SW_HIDE);
    }
}

pub fn cursor_pos() -> Option<(i32, i32)> {
    unsafe {
        let mut p = POINT { x: 0, y: 0 };
        (GetCursorPos(&mut p) != 0).then_some((p.x, p.y))
    }
}
