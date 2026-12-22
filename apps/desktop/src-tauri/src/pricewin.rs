//! Bảng kiểm giá hoạt động như Exiled Exchange 2 (WidgetAreaTracker của EE2):
//! - Hiện lên mà không lấy focus, game vẫn nhận phím, túi đồ vẫn mở.
//! - Chuột đi vào bảng: đưa bảng lên foreground để click tick dòng không lọt xuống game
//!   (game ở foreground đọc chuột kiểu raw input nên click vào overlay vẫn làm nhân vật đi).
//! - Chuột rời bảng: trả foreground lại cho game và đóng bảng (trừ chế độ ghim).
//! - Chưa vào bảng mà chuột rời chỗ bấm phím quá ~2.5em và không giữ Ctrl: đóng bảng.
//!
//! Chỉ đọc vị trí con trỏ và đổi cửa sổ foreground; không gửi phím/chuột nào vào game.

use std::sync::atomic::{AtomicIsize, AtomicU64, Ordering};
use std::time::Duration;
use tauri::{AppHandle, Manager};

/// Mỗi lần kiểm giá mới tăng số này; luồng theo dõi cũ thấy khác số thì tự dừng.
static GEN: AtomicU64 = AtomicU64::new(0);
/// Cửa sổ game của lần kiểm giá gần nhất (để trả focus khi bảng đóng).
static GAME_HWND: AtomicIsize = AtomicIsize::new(0);

pub fn track(app: AppHandle, game_hwnd: isize, from: (i32, i32), pinned: bool) {
    let my = GEN.fetch_add(1, Ordering::SeqCst) + 1;
    GAME_HWND.store(game_hwnd, Ordering::SeqCst);
    std::thread::spawn(move || {
        let Some(o) = app.get_webview_window("overlay") else {
            return;
        };
        let Some(hwnd) = overlay_hwnd(&o) else {
            return;
        };
        let scale = o.scale_factor().unwrap_or(1.0);
        let threshold = 40.0 * crate::zoom(&o) * scale;
        // `active`: bảng đang giữ foreground; `tried`: đã thử lấy foreground cho lần chuột vào này.
        let (mut active, mut tried) = (false, false);
        // Chờ cửa sổ hiện xong trước khi đo.
        std::thread::sleep(Duration::from_millis(50));
        loop {
            std::thread::sleep(Duration::from_millis(16));
            if GEN.load(Ordering::SeqCst) != my {
                return;
            }
            if !o.is_visible().unwrap_or(false) {
                if active {
                    give_back_focus(hwnd);
                }
                return;
            }
            let Some((cx, cy)) = runeglass_gamewin::cursor_pos() else {
                continue;
            };
            let inside = match (o.outer_position(), o.outer_size()) {
                (Ok(p), Ok(s)) => {
                    cx >= p.x
                        && cy >= p.y
                        && cx < p.x + s.width as i32
                        && cy < p.y + s.height as i32
                }
                _ => false,
            };
            if inside {
                if !active && !tried {
                    tried = true;
                    active = runeglass_gamewin::focus_window(hwnd);
                    if !active {
                        log::warn!("không đưa được bảng giá lên foreground");
                    }
                }
                continue;
            }
            tried = false;
            if active {
                active = false;
                give_back_focus(hwnd);
                if !pinned {
                    hide(&app);
                    return;
                }
                continue;
            }
            if !pinned && !runeglass_gamewin::ctrl_down() {
                let d = ((cx - from.0) as f64).hypot((cy - from.1) as f64);
                if d > threshold {
                    hide(&app);
                    return;
                }
            }
        }
    });
}

/// Ẩn bảng giá; nếu bảng đang giữ foreground thì trả lại cho game trước.
pub fn hide(app: &AppHandle) {
    let Some(o) = app.get_webview_window("overlay") else {
        return;
    };
    if let Some(h) = overlay_hwnd(&o) {
        give_back_focus(h);
    }
    let _ = o.hide();
    crate::perf::set_low_memory(&o, true);
}

fn give_back_focus(overlay: isize) {
    let game = GAME_HWND.load(Ordering::SeqCst);
    if game != 0 && runeglass_gamewin::is_foreground(overlay) {
        runeglass_gamewin::focus_window(game);
    }
}

fn overlay_hwnd(o: &tauri::WebviewWindow) -> Option<isize> {
    #[cfg(windows)]
    {
        o.hwnd().ok().map(|h| h.0 as isize)
    }
    #[cfg(not(windows))]
    {
        let _ = o;
        None
    }
}
