//! Icon nhỏ bám cạnh trái cửa sổ game (hiện khi game ở foreground). Bấm để mở
//! menu: overlay trung tâm, khung leveling, cửa sổ chính. Thay cho việc nhớ phím tắt.
//!
//! Cửa sổ không lấy focus của game; chỉ hiện/ẩn các cửa sổ của Runeglass.

use crate::AppState;
use tauri::{AppHandle, LogicalSize, Manager, PhysicalPosition};

pub const LABEL: &str = "dock";
const WIDTH: f64 = 44.0;
const COLLAPSED: f64 = 44.0;
const EXPANDED: f64 = 178.0;

/// Gọi khi trạng thái game ở foreground thay đổi.
pub fn on_game_focus(app: &AppHandle, game: Option<&runeglass_gamewin::GameWindow>) {
    let Some(w) = app.get_webview_window(LABEL) else {
        return;
    };
    let enabled = app.state::<AppState>().settings.lock().unwrap().show_dock;
    match game {
        Some(g) if enabled => {
            let scale = w.scale_factor().unwrap_or(1.0);
            let x = g.client.x + (8.0 * scale) as i32;
            let y = g.client.y + (g.client.height as f64 * 0.22) as i32;
            let _ = w.set_position(PhysicalPosition::new(x, y));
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
    }
}

#[tauri::command]
// async: có thể phải tạo lại cửa sổ (đã bị đóng sau 10 phút ẩn). Tạo cửa sổ trong lệnh
// đồng bộ (chạy trên luồng giao diện) làm treo app trên Windows.
pub async fn dock_action(app: AppHandle, action: String) {
    match action.as_str() {
        "hub" => crate::hub::toggle(&app),
        "guide" => crate::guide::toggle(&app),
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
