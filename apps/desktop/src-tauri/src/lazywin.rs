//! Cửa sổ phụ ít dùng (hub, khung leveling, cây passive) chỉ được tạo khi mở lần đầu, và đóng hẳn
//! sau `IDLE` bị ẩn để trả lại RAM của tiến trình WebView2. Mở lại thì tạo mới; trang tự
//! lấy lại trạng thái khi mount (guide_get, get_settings, game_status...).

use std::collections::HashMap;
use std::time::{Duration, Instant};
use tauri::{AppHandle, Manager, WebviewWindow};

/// Cửa sổ được tạo khi cần và tự đóng khi ẩn lâu.
pub const LAZY: [&str; 3] = [crate::hub::LABEL, crate::guide::LABEL, crate::tree::LABEL];
const IDLE: Duration = Duration::from_secs(10 * 60);

/// Kiểu overlay chung: không lấy focus khỏi game, giảm RAM khi ẩn; khung leveling để chuột đi xuyên qua.
pub fn style_overlay(w: &WebviewWindow) {
    #[cfg(windows)]
    if let Ok(hwnd) = w.hwnd() {
        runeglass_gamewin::make_overlay_window(hwnd.0 as isize);
    }
    if w.label() == crate::guide::LABEL {
        set_click_through(w, true);
    }
    crate::perf::set_low_memory(w, true);
}

/// HWND của cửa sổ (None khi không chạy trên Windows).
pub fn raw_hwnd(w: &WebviewWindow) -> Option<isize> {
    #[cfg(windows)]
    {
        w.hwnd().ok().map(|h| h.0 as isize)
    }
    #[cfg(not(windows))]
    {
        let _ = w;
        None
    }
}

/// Bật/tắt cho chuột đi xuyên qua cửa sổ.
pub fn set_click_through(w: &WebviewWindow, on: bool) {
    match raw_hwnd(w) {
        Some(h) => runeglass_gamewin::set_click_through(h, on),
        None => {
            let _ = w.set_ignore_cursor_events(on);
        }
    }
}

/// Hiện cửa sổ phụ mà không lấy focus khỏi game (game mất focus thì đóng túi đồ, phím bị kẹt).
/// Ẩn vẫn dùng `hide()` của Tauri.
pub fn show_quiet(w: &WebviewWindow) {
    #[cfg(windows)]
    if let Ok(hwnd) = w.hwnd() {
        runeglass_gamewin::show_no_activate(hwnd.0 as isize);
        return;
    }
    let _ = w.show();
}

/// Ẩn cửa sổ đã hiện bằng `show_quiet`. `hide()` của Tauri không ẩn được cửa sổ đó, vì tao
/// tưởng cửa sổ vẫn đang ẩn (cờ VISIBLE chưa bật) nên bỏ qua lệnh. Gọi cả hai để trạng thái khớp.
pub fn hide_quiet(w: &WebviewWindow) {
    #[cfg(windows)]
    if let Ok(hwnd) = w.hwnd() {
        runeglass_gamewin::hide_window(hwnd.0 as isize);
    }
    let _ = w.hide();
}

/// Lấy cửa sổ theo nhãn, tạo từ cấu hình trong tauri.conf.json nếu chưa có.
pub fn ensure(app: &AppHandle, label: &str) -> Option<WebviewWindow> {
    if let Some(w) = app.get_webview_window(label) {
        return Some(w);
    }
    let cfg = app
        .config()
        .app
        .windows
        .iter()
        .find(|c| c.label == label)?
        .clone();
    match tauri::WebviewWindowBuilder::from_config(app, &cfg).and_then(|b| b.build()) {
        Ok(w) => {
            style_overlay(&w);
            log::info!("tạo cửa sổ {label}");
            Some(w)
        }
        Err(e) => {
            log::warn!("không tạo được cửa sổ {label}: {e}");
            None
        }
    }
}

/// Mỗi phút xem cửa sổ phụ nào đã ẩn quá `IDLE` thì đóng hẳn.
pub fn reap_hidden(app: AppHandle) {
    std::thread::spawn(move || {
        let mut hidden_since: HashMap<&str, Instant> = HashMap::new();
        loop {
            std::thread::sleep(Duration::from_secs(60));
            for label in LAZY {
                let Some(w) = app.get_webview_window(label) else {
                    hidden_since.remove(label);
                    continue;
                };
                if w.is_visible().unwrap_or(true) {
                    hidden_since.remove(label);
                    continue;
                }
                let since = *hidden_since.entry(label).or_insert_with(Instant::now);
                if since.elapsed() >= IDLE {
                    log::info!("đóng cửa sổ {label} sau {} phút ẩn", IDLE.as_secs() / 60);
                    let _ = w.destroy();
                    hidden_since.remove(label);
                }
            }
        }
    });
}
