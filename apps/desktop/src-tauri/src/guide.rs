//! Hướng dẫn leveling trong game: khung overlay nhỏ bám góc cửa sổ game, hiện
//! gem/support/passive cần lấy theo build người dùng đã chọn, dựa trên level và
//! khu vực đọc từ Client.txt (người dùng tự bật).
//!
//! Chỉ HIỂN THỊ. Không gửi phím, không tương tác với game; khung không nhận chuột.

use crate::clientlog::{Area, LevelUp};
use crate::{store, AppState};
use runeglass_buildgen::Generated;
use runeglass_parser::Game;
use serde::Serialize;
use std::sync::Mutex;
use tauri::{AppHandle, Emitter, Manager, PhysicalPosition, State};

pub const LABEL: &str = "guide";
const WIDTH: f64 = 340.0;

#[derive(Default)]
pub struct GuideSlot {
    pub plan: Mutex<Option<Generated>>,
    pub area: Mutex<Option<Area>>,
    /// id khu vực đang tạo, chờ dòng tên khu vực.
    pub pending: Mutex<Option<(String, u32)>>,
}

#[derive(Clone, Serialize)]
pub struct GuideState {
    pub plan: Option<Generated>,
    pub character: Option<LevelUp>,
    pub area: Option<Area>,
    pub visible: bool,
}

pub fn snapshot(app: &AppHandle) -> GuideState {
    let state = app.state::<AppState>();
    let character = state.levels.lock().unwrap().get(&Game::Poe2).cloned();
    let plan = state.guide.plan.lock().unwrap().clone();
    let area = state.guide.area.lock().unwrap().clone();
    GuideState {
        plan,
        character,
        area,
        visible: app
            .get_webview_window(LABEL)
            .and_then(|w| w.is_visible().ok())
            .unwrap_or(false),
    }
}

/// Gửi trạng thái mới cho khung leveling và cửa sổ chính.
pub fn broadcast(app: &AppHandle) {
    let s = snapshot(app);
    let _ = app.emit_to(LABEL, "guide-state", s.clone());
    let _ = app.emit_to("main", "guide-state", s);
}

/// Ghi nhận một dòng khu vực từ Client.txt PoE2.
pub fn on_area_line(app: &AppHandle, line: crate::clientlog::AreaLine) {
    use crate::clientlog::{is_safe_area, AreaLine};
    let state = app.state::<AppState>();
    match line {
        AreaLine::Generating(id, level, _) => {
            *state.guide.pending.lock().unwrap() = Some((id, level));
        }
        AreaLine::Name(name) => {
            let (id, level) = state
                .guide
                .pending
                .lock()
                .unwrap()
                .take()
                .unwrap_or_default();
            let safe = is_safe_area(&id);
            *state.guide.area.lock().unwrap() = Some(Area {
                id,
                name,
                level,
                safe,
            });
            broadcast(app);
        }
    }
}

/// Đặt khung ở góc trên bên phải vùng client của cửa sổ game (nếu thấy game).
/// Không thấy game (bấm từ cửa sổ chính) thì đặt ở góc phải màn hình chính.
fn place(w: &tauri::WebviewWindow) {
    let (left, top, width) = match runeglass_gamewin::foreground_game() {
        Some(g) => (g.client.x, g.client.y, g.client.width),
        None => match w.primary_monitor().ok().flatten() {
            Some(m) => (m.position().x, m.position().y, m.size().width as i32),
            None => return,
        },
    };
    let scale = w.scale_factor().unwrap_or(1.0);
    let panel = (WIDTH * scale) as i32;
    let margin = (16.0 * scale) as i32;
    let x = (left + width - panel - margin).max(left);
    let y = top + (120.0 * scale) as i32;
    let _ = w.set_position(PhysicalPosition::new(x, y));
}

pub fn set_visible(app: &AppHandle, show: bool) {
    let Some(w) = app.get_webview_window(LABEL) else {
        return;
    };
    if show {
        place(&w);
        crate::perf::set_low_memory(&w, false);
        let _ = w.show();
    } else {
        let _ = w.hide();
        crate::perf::set_low_memory(&w, true);
    }
    broadcast(app);
}

pub fn toggle(app: &AppHandle) {
    let visible = app
        .get_webview_window(LABEL)
        .and_then(|w| w.is_visible().ok())
        .unwrap_or(false);
    set_visible(app, !visible);
}

#[tauri::command]
pub fn guide_get(app: AppHandle) -> GuideState {
    snapshot(&app)
}

#[tauri::command]
pub fn guide_set(
    app: AppHandle,
    state: State<'_, AppState>,
    plan: Generated,
) -> Result<(), String> {
    store::write_json(&state.paths.guide_file, &plan).map_err(|e| e.to_string())?;
    *state.guide.plan.lock().unwrap() = Some(plan);
    broadcast(&app);
    Ok(())
}

#[tauri::command]
pub fn guide_clear(app: AppHandle, state: State<'_, AppState>) {
    let _ = std::fs::remove_file(&state.paths.guide_file);
    *state.guide.plan.lock().unwrap() = None;
    broadcast(&app);
}

#[tauri::command]
pub fn guide_show(app: AppHandle, show: bool) {
    set_visible(&app, show);
}
