use super::{game_from_title, GameWinError, GameWindow, Rect};
use std::mem::size_of;
use std::ptr::null_mut;
use windows_sys::Win32::Foundation::{HWND, POINT, RECT};
use windows_sys::Win32::Graphics::Gdi::ClientToScreen;
use windows_sys::Win32::System::DataExchange::{
    CloseClipboard, GetClipboardData, GetClipboardSequenceNumber, OpenClipboard,
};
use windows_sys::Win32::System::Memory::{GlobalLock, GlobalUnlock};
use windows_sys::Win32::System::Ole::CF_UNICODETEXT;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_KEYUP,
    VIRTUAL_KEY, VK_C, VK_CONTROL, VK_MENU,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    GetClientRect, GetCursorPos, GetForegroundWindow, GetWindowLongPtrW, GetWindowTextW,
    SetWindowLongPtrW, GWL_EXSTYLE, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW,
};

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
                wScan: 0,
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

/// Gửi đúng một tổ hợp Ctrl+C (hoặc Ctrl+Alt+C cho mô tả nâng cao).
/// Phím bổ trợ người chơi đang giữ sẵn thì không nhấn lại.
pub fn send_copy(advanced: bool) -> Result<(), GameWinError> {
    let mut seq = Vec::with_capacity(6);
    let press_ctrl = !is_down(VK_CONTROL);
    let press_alt = advanced && !is_down(VK_MENU);
    // Nếu người chơi đang giữ Alt mà ta chỉ cần Ctrl+C thì vẫn để nguyên.
    if press_ctrl {
        seq.push(key(VK_CONTROL, false));
    }
    if press_alt {
        seq.push(key(VK_MENU, false));
    }
    seq.push(key(VK_C, false));
    seq.push(key(VK_C, true));
    if press_alt {
        seq.push(key(VK_MENU, true));
    }
    if press_ctrl {
        seq.push(key(VK_CONTROL, true));
    }
    let sent = unsafe { SendInput(seq.len() as u32, seq.as_ptr(), size_of::<INPUT>() as i32) };
    if sent as usize == seq.len() {
        Ok(())
    } else {
        Err(GameWinError::GameNotFocused)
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

pub fn cursor_pos() -> Option<(i32, i32)> {
    unsafe {
        let mut p = POINT { x: 0, y: 0 };
        (GetCursorPos(&mut p) != 0).then_some((p.x, p.y))
    }
}
