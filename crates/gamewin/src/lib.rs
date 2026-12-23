//! Lớp tiếp xúc duy nhất giữa Runeglass và Windows/game.
//!
//! Quy tắc tuân thủ (xem docs/COMPLIANCE.md):
//! - Không mở tiến trình game, không đọc bộ nhớ, không đọc file game.
//! - Mỗi lần người chơi nhấn phím tắt: gửi đúng MỘT tổ hợp phím (Ctrl+C) và
//!   đọc clipboard đúng MỘT lần.
//! - Chỉ hành động khi cửa sổ game đang ở foreground.

use runeglass_parser::Game;
use std::time::Duration;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GameWindow {
    pub hwnd: isize,
    pub game: Game,
    /// Vùng client của cửa sổ game, toạ độ màn hình (pixel vật lý).
    pub client: Rect,
}

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum GameWinError {
    #[error("cửa sổ Path of Exile không ở foreground")]
    GameNotFocused,
    #[error("game không đưa item vào clipboard (con trỏ không nằm trên item?)")]
    NoClipboardChange,
    #[error("không đọc được clipboard")]
    ClipboardUnavailable,
    #[error("chức năng này chỉ có trên Windows")]
    Unsupported,
}

/// Nhận diện game từ tiêu đề cửa sổ.
pub fn game_from_title(title: &str) -> Option<Game> {
    match title.trim() {
        "Path of Exile" => Some(Game::Poe1),
        "Path of Exile 2" => Some(Game::Poe2),
        _ => None,
    }
}

/// Toàn bộ luồng của một lần nhấn phím kiểm giá:
/// kiểm tra foreground → gửi một Ctrl+C → chờ clipboard đổi → đọc clipboard một lần.
/// `release_vk`: mã phím ảo của phím chính trong phím tắt (D của Ctrl+D), được nhả trước.
pub fn copy_item_text(
    advanced: bool,
    release_vk: Option<u16>,
    timeout: Duration,
) -> Result<(GameWindow, String), GameWinError> {
    let win = foreground_game().ok_or(GameWinError::GameNotFocused)?;
    let before = clipboard_sequence();
    send_copy(advanced, release_vk)?;
    let step = Duration::from_millis(10);
    let mut waited = Duration::ZERO;
    // Chỉ so số thứ tự clipboard (không đọc nội dung) cho tới khi game ghi xong.
    while clipboard_sequence() == before {
        if waited >= timeout {
            return Err(GameWinError::NoClipboardChange);
        }
        std::thread::sleep(step);
        waited += step;
    }
    let text = read_clipboard_text().ok_or(GameWinError::ClipboardUnavailable)?;
    Ok((win, text))
}

pub mod usage;

#[cfg(windows)]
mod imp;
#[cfg(windows)]
pub use imp::{
    clipboard_sequence, ctrl_down, cursor_pos, focus_window, foreground_game, foreground_hwnd,
    foreground_is_own, hide_window, is_foreground, left_button_down, make_overlay_window,
    move_window, read_clipboard_text, send_copy, set_click_through, show_no_activate, window_rect,
    window_visible, write_clipboard_text,
};

#[cfg(not(windows))]
mod stub {
    use super::*;
    pub fn foreground_game() -> Option<GameWindow> {
        None
    }
    pub fn foreground_is_own() -> bool {
        false
    }
    pub fn send_copy(_advanced: bool, _release_vk: Option<u16>) -> Result<(), GameWinError> {
        Err(GameWinError::Unsupported)
    }
    pub fn clipboard_sequence() -> u32 {
        0
    }
    pub fn read_clipboard_text() -> Option<String> {
        None
    }
    pub fn write_clipboard_text(_text: &str) -> bool {
        false
    }
    pub fn make_overlay_window(_hwnd: isize) {}
    pub fn show_no_activate(_hwnd: isize) {}
    pub fn hide_window(_hwnd: isize) {}
    pub fn set_click_through(_hwnd: isize, _on: bool) {}
    pub fn move_window(_hwnd: isize, _x: i32, _y: i32) {}
    pub fn left_button_down() -> bool {
        false
    }
    pub fn cursor_pos() -> Option<(i32, i32)> {
        None
    }
    pub fn ctrl_down() -> bool {
        false
    }
    pub fn is_foreground(_hwnd: isize) -> bool {
        false
    }
    pub fn focus_window(_hwnd: isize) -> bool {
        false
    }
    pub fn foreground_hwnd() -> isize {
        0
    }
    pub fn window_visible(_hwnd: isize) -> bool {
        false
    }
    pub fn window_rect(_hwnd: isize) -> Option<Rect> {
        None
    }
}
#[cfg(not(windows))]
pub use stub::*;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn titles() {
        assert_eq!(game_from_title("Path of Exile"), Some(Game::Poe1));
        assert_eq!(game_from_title("Path of Exile 2"), Some(Game::Poe2));
        assert_eq!(game_from_title("Path of Exile 2 - Notepad"), None);
    }
}
