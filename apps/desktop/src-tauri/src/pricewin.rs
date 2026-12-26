//! Bảng kiểm giá hoạt động như Exiled Exchange 2 (WidgetAreaTracker của EE2), trừ lúc đóng:
//! - Hiện lên mà không lấy focus, game vẫn nhận phím, túi đồ vẫn mở.
//! - Chuột đi vào bảng: đưa bảng lên foreground để click tick dòng không lọt xuống game
//!   (game ở foreground đọc chuột kiểu raw input nên click vào overlay vẫn làm nhân vật đi).
//! - Chuột rời bảng: trả foreground lại cho game, bảng vẫn mở.
//! - Bảng đóng khi bấm ✕, Esc (chuột đang ở trong bảng) hoặc bấm chuột trái ra ngoài bảng (trừ chế độ
//!   ghim). Rê chuột không bao giờ đóng bảng (luật ở `runeglass_gamewin::hover`).
//!
//! Chỉ đọc vị trí con trỏ, nút chuột trái (lúc bảng đang mở) và đổi cửa sổ foreground; không gửi phím/chuột nào vào game.

use crate::lazywin::raw_hwnd;
use runeglass_gamewin::hover::{Hover, Step};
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
    let Some(hwnd) = raw_hwnd(&o) else {
        return;
    };
    let scale = o.scale_factor().unwrap_or(1.0);
    let still = 10.0 * scale;
    log::info!("bảng giá: theo dõi chuột (ghim: {pinned})");
    std::thread::spawn(move || {
        let mut hover = Hover::new(from, still, runeglass_gamewin::left_button_down());
        // Chờ cửa sổ hiện xong trước khi đo.
        std::thread::sleep(Duration::from_millis(50));
        loop {
            std::thread::sleep(Duration::from_millis(16));
            if GEN.load(Ordering::SeqCst) != my {
                return;
            }
            if !runeglass_gamewin::window_visible(hwnd) {
                give_back_focus(hwnd);
                return;
            }
            // Đang kéo bảng: con trỏ có thể vượt ra ngoài một nhịp, không coi là rời bảng.
            if crate::winpos::dragging() {
                continue;
            }
            let Some((cx, cy)) = runeglass_gamewin::cursor_pos() else {
                continue;
            };
            let rect = runeglass_gamewin::window_rect(hwnd);
            match hover.step((cx, cy), rect, runeglass_gamewin::left_button_down()) {
                Step::Stay => {}
                Step::Enter => {
                    let ok = runeglass_gamewin::focus_window(hwnd);
                    log::info!("bảng giá: chuột vào bảng, lấy focus: {ok}");
                }
                Step::Leave => give_back_focus(hwnd),
                Step::ClickOutside if pinned => {}
                Step::ClickOutside => {
                    log::info!("bảng giá: đóng vì bấm ra ngoài ở ({cx}, {cy}), bảng {rect:?}");
                    hide_if(&app, my);
                    return;
                }
            }
        }
    });
}

/// Bấm Ctrl+D khi bảng đang giữ focus: game phải lên trước mới copy được. Chuột ở trong bảng thì
/// đóng bảng (nó che món bên dưới), chuột ở ngoài thì chỉ trả focus, bảng vẫn mở.
pub fn yield_to_game(app: &AppHandle) {
    let Some(h) = app.get_webview_window("overlay").and_then(|o| raw_hwnd(&o)) else {
        return;
    };
    let over = runeglass_gamewin::window_visible(h)
        && runeglass_gamewin::cursor_pos()
            .zip(runeglass_gamewin::window_rect(h))
            .is_some_and(|((x, y), r)| {
                x >= r.x && y >= r.y && x < r.x + r.width && y < r.y + r.height
            });
    if over {
        hide(app, "Ctrl+D khi chuột ở trong bảng");
    } else {
        refocus_game_if_lost();
    }
}

/// Ẩn bảng giá; nếu bảng đang giữ foreground thì trả lại cho game trước.
/// Không gọi từ luồng giao diện (lệnh `hide_overlay` là async).
pub fn hide(app: &AppHandle, why: &str) {
    log::info!("bảng giá: đóng vì {why}");
    // Luồng theo dõi cũ dừng luôn.
    pause();
    hide_now(app);
}

/// Dừng theo dõi chuột nhưng giữ bảng đang hiện: lần kiểm giá mới sắp dùng lại nó.
pub fn pause() {
    GEN.fetch_add(1, Ordering::SeqCst);
}

/// Đóng bảng của lần kiểm giá `my`. Đã có lần mới hơn thì thôi, không đóng nhầm bảng vừa mở.
fn hide_if(app: &AppHandle, my: u64) {
    if GEN
        .compare_exchange(my, my + 1, Ordering::SeqCst, Ordering::SeqCst)
        .is_ok()
    {
        hide_now(app);
    }
}

fn hide_now(app: &AppHandle) {
    let Some(o) = app.get_webview_window("overlay") else {
        return;
    };
    if let Some(h) = raw_hwnd(&o) {
        give_back_focus(h);
    }
    crate::lazywin::hide_quiet(&o);
    crate::perf::set_low_memory(&o, true);
    log::info!(
        "bảng giá: đã ẩn (còn hiện: {})",
        raw_hwnd(&o).is_some_and(runeglass_gamewin::window_visible)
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
