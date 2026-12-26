//! Lớp tiếp xúc duy nhất giữa Runeglass và Windows/game.
//!
//! Quy tắc tuân thủ (xem docs/COMPLIANCE.md):
//! - Không mở tiến trình game, không đọc bộ nhớ, không đọc file game.
//! - Mỗi lần người chơi nhấn phím tắt: làm đúng MỘT việc trong game, là gửi một tổ hợp
//!   Ctrl+C, hoặc gửi một lệnh chat; và đọc clipboard nhiều nhất MỘT lần.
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
/// kiểm tra foreground → gửi một Ctrl+C → chờ clipboard đổi → đọc clipboard.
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
    let text = until_some(CLIPBOARD_WAIT, read_clipboard_text)
        .ok_or(GameWinError::ClipboardUnavailable)?;
    Ok((win, text))
}

/// Số thứ tự clipboard tăng ngay khi game xoá nội dung cũ, lúc game còn đang giữ clipboard; app khác
/// (lịch sử clipboard...) cũng có thể giữ nó một lúc. Đọc ngay hay bị hụt nên thử lại trong khoảng này.
const CLIPBOARD_WAIT: Duration = Duration::from_millis(500);

/// Gọi `read` mỗi 10 ms tới khi có kết quả hoặc hết `limit`.
fn until_some<T>(limit: Duration, mut read: impl FnMut() -> Option<T>) -> Option<T> {
    let start = std::time::Instant::now();
    loop {
        if let Some(v) = read() {
            return Some(v);
        }
        if start.elapsed() >= limit {
            return None;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
}

/// Gửi MỘT lệnh chat vào game cho một lần nhấn phím: mở ô chat, dán lệnh, Enter.
/// Dán thay vì gõ từng chữ để bộ gõ tiếng Việt không đổi chữ. Clipboard cũ (nếu là chữ)
/// được trả lại sau đó.
pub fn send_chat_command(command: &str, release_vk: Option<u16>) -> Result<(), GameWinError> {
    if !is_chat_command(command) {
        return Err(GameWinError::Unsupported);
    }
    foreground_game().ok_or(GameWinError::GameNotFocused)?;
    let old = read_clipboard_text();
    if !write_clipboard_text(command) {
        return Err(GameWinError::ClipboardUnavailable);
    }
    let sent = send_paste_line(release_vk);
    // Chờ game đọc clipboard xong rồi mới trả lại nội dung cũ.
    std::thread::sleep(Duration::from_millis(150));
    if let Some(old) = old {
        write_clipboard_text(&old);
    }
    sent
}

/// Chỉ nhận một lệnh `/chữ` trên một dòng, không bao giờ là tin nhắn cho người khác.
fn is_chat_command(s: &str) -> bool {
    s.strip_prefix('/')
        .is_some_and(|c| !c.is_empty() && c.chars().all(|c| c.is_ascii_lowercase()))
}

pub mod hover;
pub mod usage;

#[cfg(windows)]
mod imp;
#[cfg(windows)]
pub use imp::{
    clipboard_sequence, cursor_pos, focus_window, foreground_game, foreground_hwnd,
    foreground_is_own, hide_window, is_foreground, left_button_down, make_overlay_window,
    move_window, read_clipboard_text, send_copy, send_paste_line, set_click_through,
    show_no_activate, window_rect, window_visible, write_clipboard_text,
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
    pub fn send_paste_line(_release_vk: Option<u16>) -> Result<(), GameWinError> {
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
    fn a_busy_clipboard_is_read_again() {
        let mut busy = 3;
        let got = until_some(Duration::from_secs(5), || {
            busy -= 1;
            (busy == 0).then_some("item")
        });
        assert_eq!(got, Some("item"));
        assert_eq!(until_some(Duration::from_millis(20), || None::<()>), None);
    }

    #[test]
    fn only_plain_slash_commands() {
        assert!(is_chat_command("/hideout"));
        for bad in [
            "hideout",
            "/",
            "@Mira hi",
            "/invite Mira",
            "/hideout\n/x",
            "",
        ] {
            assert!(!is_chat_command(bad), "{bad}");
        }
    }

    #[test]
    fn titles() {
        assert_eq!(game_from_title("Path of Exile"), Some(Game::Poe1));
        assert_eq!(game_from_title("Path of Exile 2"), Some(Game::Poe2));
        assert_eq!(game_from_title("Path of Exile 2 - Notepad"), None);
    }
}
