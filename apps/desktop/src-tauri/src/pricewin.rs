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
    // Đọc sẵn mọi thứ cần từ Tauri; vòng lặp bên dưới chỉ gọi Win32 trực tiếp, không bao giờ
    // chờ luồng giao diện (tránh treo khi luồng giao diện đang bận đóng/ẩn cửa sổ).
    let Some(o) = app.get_webview_window("overlay") else {
        return;
    };
    let Some(hwnd) = overlay_hwnd(&o) else {
        return;
    };
    let scale = o.scale_factor().unwrap_or(1.0);
    let threshold = 40.0 * crate::zoom(&o) * scale;
    log::info!("bảng giá: theo dõi chuột (ghim: {pinned})");
    std::thread::spawn(move || {
        // `active`: bảng đang giữ foreground; `tried`: đã thử lấy foreground cho lần chuột vào này.
        let (mut active, mut tried) = (false, false);
        // Chờ cửa sổ hiện xong trước khi đo.
        std::thread::sleep(Duration::from_millis(50));
        loop {
            std::thread::sleep(Duration::from_millis(16));
            if GEN.load(Ordering::SeqCst) != my {
                return;
            }
            if !runeglass_gamewin::window_visible(hwnd) {
                if active {
                    give_back_focus(hwnd);
                }
                return;
            }
            let Some((cx, cy)) = runeglass_gamewin::cursor_pos() else {
                continue;
            };
            let inside = runeglass_gamewin::window_rect(hwnd).is_some_and(|r| {
                cx >= r.x && cy >= r.y && cx < r.x + r.width && cy < r.y + r.height
            });
            if inside {
                if !active && !tried {
                    tried = true;
                    active = runeglass_gamewin::focus_window(hwnd);
                    log::info!("bảng giá: chuột vào bảng, lấy focus: {active}");
                }
                continue;
            }
            tried = false;
            if active {
                active = false;
                log::info!("bảng giá: chuột rời bảng, trả focus cho game");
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
/// Không gọi từ luồng giao diện (lệnh `hide_overlay` là async).
pub fn hide(app: &AppHandle) {
    // Luồng theo dõi cũ dừng luôn.
    GEN.fetch_add(1, Ordering::SeqCst);
    let Some(o) = app.get_webview_window("overlay") else {
        return;
    };
    if let Some(h) = overlay_hwnd(&o) {
        give_back_focus(h);
    }
    crate::lazywin::hide_quiet(&o);
    crate::perf::set_low_memory(&o, true);
    log::info!(
        "bảng giá: đã ẩn (còn hiện: {})",
        overlay_hwnd(&o).is_some_and(runeglass_gamewin::window_visible)
    );
    // Ẩn xong mà foreground rơi vào cửa sổ khác của Runeglass hoặc không cửa sổ nào
    // (Windows tự chọn), game sẽ không nhận phím: đưa game lên lại.
    std::thread::sleep(Duration::from_millis(30));
    refocus_game_if_lost();
}

/// Foreground đang ở Runeglass (không phải cửa sổ chính) hoặc trống thì trả về game.
pub fn refocus_game_if_lost() {
    let game = GAME_HWND.load(Ordering::SeqCst);
    if game == 0 || runeglass_gamewin::is_foreground(game) {
        return;
    }
    let fg = runeglass_gamewin::foreground_hwnd();
    if fg == 0 || runeglass_gamewin::foreground_is_own() {
        let ok = runeglass_gamewin::focus_window(game);
        log::info!("bảng giá: đưa game lên lại: {ok}");
    }
}

fn give_back_focus(overlay: isize) {
    let game = GAME_HWND.load(Ordering::SeqCst);
    if game != 0 && runeglass_gamewin::is_foreground(overlay) {
        let ok = runeglass_gamewin::focus_window(game);
        log::info!("bảng giá: trả focus cho game: {ok}");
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
