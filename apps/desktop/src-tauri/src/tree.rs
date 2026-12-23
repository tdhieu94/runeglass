//! Cây passive trên game (`Ctrl+Alt+T`): bản đồ cây theo guide đang theo, chỉ điểm kế tiếp cần
//! cộng. Mở cạnh cây passive của game để nhìn theo.
//!
//! Chỉ hiển thị trong cửa sổ của Runeglass, không cộng điểm hộ và không gửi gì vào game.

use tauri::{AppHandle, Emitter, Manager};

pub const LABEL: &str = "tree";
const WIDTH: f64 = 460.0;
const HEIGHT: f64 = 620.0;

fn place(w: &tauri::WebviewWindow) {
    let Some(area) = crate::winpos::area(w) else {
        return;
    };
    let (left, top, width, height) = (area.x, area.y, area.width, area.height);
    let scale = w.scale_factor().unwrap_or(1.0);
    let zoom = crate::zoom(w);
    let (pw, ph) = (
        (WIDTH * zoom * scale) as i32,
        ((HEIGHT * zoom * scale) as i32).min(height),
    );
    let _ = w.set_size(tauri::PhysicalSize::new(pw as u32, ph.max(1) as u32));
    // Sát cạnh trái: cây passive của game chiếm giữa màn hình.
    let x = (left + (60.0 * scale) as i32).clamp(left, (left + width - pw).max(left));
    let y = (top + (height - ph) / 2).max(top);
    crate::winpos::place(w, area, (pw, ph), (x, y));
}

/// Đặt lại vị trí nếu đang hiện (người chơi vừa đưa các cửa sổ về mặc định).
pub fn replace(app: &AppHandle) {
    if let Some(w) = app.get_webview_window(LABEL) {
        if w.is_visible().unwrap_or(false) {
            place(&w);
        }
    }
}

pub fn set_visible(app: &AppHandle, show: bool) {
    // Tạo khi mở; khi ẩn mà cửa sổ chưa có thì không cần tạo.
    let w = if show {
        crate::lazywin::ensure(app, LABEL)
    } else {
        app.get_webview_window(LABEL)
    };
    let Some(w) = w else {
        return;
    };
    if show {
        place(&w);
        crate::perf::set_low_memory(&w, false);
        crate::lazywin::show_quiet(&w);
        let _ = app.emit_to(LABEL, "tree-shown", ());
    } else {
        crate::lazywin::hide_quiet(&w);
        crate::perf::set_low_memory(&w, true);
    }
}

pub fn toggle(app: &AppHandle) {
    let visible = app
        .get_webview_window(LABEL)
        .and_then(|w| w.is_visible().ok())
        .unwrap_or(false);
    set_visible(app, !visible);
}

#[tauri::command]
// async: có thể phải tạo lại cửa sổ (đã bị đóng sau 10 phút ẩn). Tạo cửa sổ trong lệnh
// đồng bộ (chạy trên luồng giao diện) làm treo app trên Windows.
pub async fn tree_show(app: AppHandle, show: bool) {
    set_visible(&app, show);
}
