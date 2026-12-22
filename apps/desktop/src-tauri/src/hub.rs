//! Overlay trung tâm (`Ctrl+Alt+H`): bảng nhỏ trên game gom tỷ giá, phiên map,
//! regex stash, whisper mua bán và build đang theo, để không phải Alt+Tab.
//!
//! Cửa sổ không lấy focus của game. Các nút chỉ ghi vào clipboard của Windows hoặc
//! đổi cửa sổ của Runeglass; người chơi tự dán vào game. Không gửi phím vào game.

use tauri::{AppHandle, Emitter, Manager, PhysicalPosition};

pub const LABEL: &str = "hub";
const WIDTH: f64 = 400.0;
const HEIGHT: f64 = 560.0;

fn place(w: &tauri::WebviewWindow) {
    let (left, top, width, height) = match runeglass_gamewin::foreground_game() {
        Some(g) => (g.client.x, g.client.y, g.client.width, g.client.height),
        None => match w.primary_monitor().ok().flatten() {
            Some(m) => (
                m.position().x,
                m.position().y,
                m.size().width as i32,
                m.size().height as i32,
            ),
            None => return,
        },
    };
    let scale = w.scale_factor().unwrap_or(1.0);
    let zoom = crate::zoom(w);
    let (pw, ph) = (
        (WIDTH * zoom * scale) as i32,
        ((HEIGHT * zoom * scale) as i32).min(height),
    );
    let _ = w.set_size(tauri::PhysicalSize::new(pw as u32, ph.max(1) as u32));
    // Lệch phải giữa màn hình, tránh che nhân vật ở chính giữa.
    let x = (left + width * 2 / 3 - pw / 2).clamp(left, (left + width - pw).max(left));
    let y = (top + (height - ph) / 2).max(top);
    let _ = w.set_position(PhysicalPosition::new(x, y));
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
        let _ = app.emit_to(LABEL, "hub-shown", ());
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
pub async fn hub_show(app: AppHandle, show: bool) {
    set_visible(&app, show);
}

/// Ghi chữ vào clipboard Windows (cửa sổ overlay không có focus nên không dùng được
/// clipboard của trình duyệt).
#[tauri::command]
pub fn copy_text(text: String) -> Result<(), String> {
    if runeglass_gamewin::write_clipboard_text(&text) {
        Ok(())
    } else {
        Err("clipboard".into())
    }
}
