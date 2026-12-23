//! Icon nhỏ bám cạnh trái cửa sổ game (hiện khi game ở foreground). Bấm để mở
//! menu: overlay trung tâm, khung leveling, cây passive, cửa sổ chính. Thay cho việc nhớ phím tắt.
//!
//! Giữ và kéo icon để dời sang chỗ khác (xem winpos.rs).
//!
//! Cửa sổ không lấy focus của game; chỉ hiện/ẩn các cửa sổ của Runeglass.

use crate::AppState;
use runeglass_gamewin::Rect;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use tauri::{AppHandle, LogicalSize, Manager, PhysicalPosition, WebviewWindow};

pub const LABEL: &str = "dock";
const WIDTH: f64 = 44.0;
const COLLAPSED: f64 = 44.0;
const EXPANDED: f64 = 250.0;

static OPEN: AtomicBool = AtomicBool::new(false);
/// Vùng client của game lần gần nhất, để mở menu khi game vừa mất foreground.
static GAME: Mutex<Option<Rect>> = Mutex::new(None);

/// Đặt icon trong vùng game. Menu đang mở mà icon ở sát đáy thì đẩy lên cho đủ chỗ.
fn place(w: &WebviewWindow, area: Rect) {
    let scale = w.scale_factor().unwrap_or(1.0);
    let px = |v: f64| (v * scale).round() as i32;
    let default = (
        area.x + (8.0 * scale) as i32,
        area.y + (area.height as f64 * 0.22) as i32,
    );
    let r = crate::winpos::place(w, area, (px(WIDTH), px(COLLAPSED)), default);
    if OPEN.load(Ordering::SeqCst) {
        // Icon có thể nằm ở màn hình khác, nên lấy đáy của màn hình chứa icon.
        let bottom = w
            .monitor_from_point(r.x as f64, r.y as f64)
            .ok()
            .flatten()
            .map(|m| m.position().y + m.size().height as i32)
            .unwrap_or(area.y + area.height);
        let y = r.y.min(bottom - px(EXPANDED));
        if y != r.y {
            let _ = w.set_position(PhysicalPosition::new(r.x, y));
        }
    }
}

/// Gọi khi trạng thái game ở foreground thay đổi.
pub fn on_game_focus(app: &AppHandle, game: Option<&runeglass_gamewin::GameWindow>) {
    let Some(w) = app.get_webview_window(LABEL) else {
        return;
    };
    let enabled = app.state::<AppState>().settings.lock().unwrap().show_dock;
    match game {
        Some(g) if enabled => {
            *GAME.lock().unwrap() = Some(g.client);
            place(&w, g.client);
            crate::lazywin::show_quiet(&w);
        }
        _ => {
            crate::lazywin::hide_quiet(&w);
        }
    }
}

#[tauri::command]
pub fn dock_expand(app: AppHandle, expand: bool) {
    if let Some(w) = app.get_webview_window(LABEL) {
        let h = if expand { EXPANDED } else { COLLAPSED };
        let _ = w.set_size(LogicalSize::new(WIDTH, h));
        OPEN.store(expand, Ordering::SeqCst);
        let area = *GAME.lock().unwrap();
        if let Some(area) = area {
            place(&w, area);
        }
    }
}

#[tauri::command]
// async: có thể phải tạo lại cửa sổ (đã bị đóng sau 10 phút ẩn). Tạo cửa sổ trong lệnh
// đồng bộ (chạy trên luồng giao diện) làm treo app trên Windows.
pub async fn dock_action(app: AppHandle, action: String) {
    match action.as_str() {
        "hub" => crate::hub::toggle(&app),
        "guide" => crate::guide::toggle(&app),
        "tree" => crate::tree::toggle(&app),
        "move-guide" => crate::guide::toggle_moving(&app),
        "main" => {
            if let Some(m) = app.get_webview_window("main") {
                let _ = m.unminimize();
                let _ = m.show();
                let _ = m.set_focus();
            }
        }
        _ => {}
    }
}
