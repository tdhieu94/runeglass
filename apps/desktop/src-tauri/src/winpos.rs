//! Kéo và nhớ vị trí các cửa sổ nhỏ (icon, overlay trung tâm, khung leveling, bảng giá).
//!
//! Vị trí lưu theo tỷ lệ khoảng trống còn lại quanh cửa sổ trong vùng game, nên đổi độ phân
//! giải hoặc cỡ chữ thì cửa sổ vẫn nằm đúng góc cũ. Có thể kéo hẳn sang màn hình khác.
//!
//! Không dùng `startDragging` của Tauri: lệnh đó kích hoạt cửa sổ và chạy vòng lặp kéo của
//! Windows, không hợp với cửa sổ WS_EX_NOACTIVATE. Ở đây chỉ đọc con trỏ và nút chuột trái
//! trong lúc người chơi đang kéo, rồi đổi vị trí cửa sổ của Runeglass.

use crate::{store, AppState};
use runeglass_gamewin::Rect;
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::time::Duration;
use tauri::{AppHandle, Manager, PhysicalPosition, State, WebviewWindow};

/// Nhãn cửa sổ -> vị trí (tỷ lệ ngang, dọc). Trong khoảng 0..1 là nằm trọn trong vùng game.
pub type Layout = HashMap<String, (f64, f64)>;

/// Chuột phải đi quá chừng này (pixel, chưa nhân scale) mới tính là kéo, không phải bấm.
const THRESHOLD: f64 = 5.0;

static DRAGGING: AtomicBool = AtomicBool::new(false);
/// Vùng game (hoặc màn hình) dùng cho lần đặt vị trí gần nhất của từng cửa sổ.
static AREAS: Mutex<Vec<(String, Rect)>> = Mutex::new(Vec::new());

/// Người chơi đang kéo một cửa sổ của Runeglass.
pub fn dragging() -> bool {
    DRAGGING.load(Ordering::SeqCst)
}

fn to_ratio(area: Rect, win: Rect) -> (f64, f64) {
    let free = |a: i32, b: i32| (a - b).max(1) as f64;
    (
        (win.x - area.x) as f64 / free(area.width, win.width),
        (win.y - area.y) as f64 / free(area.height, win.height),
    )
}

fn from_ratio(area: Rect, (width, height): (i32, i32), (rx, ry): (f64, f64)) -> Rect {
    let free = |a: i32, b: i32| (a - b).max(1) as f64;
    Rect {
        x: area.x + (rx * free(area.width, width)).round() as i32,
        y: area.y + (ry * free(area.height, height)).round() as i32,
        width,
        height,
    }
}

fn clamp_into(area: Rect, r: Rect) -> Rect {
    Rect {
        x: r.x.min(area.x + area.width - r.width).max(area.x),
        y: r.y.min(area.y + area.height - r.height).max(area.y),
        ..r
    }
}

/// Phần đầu cửa sổ (chỗ nắm để kéo) còn thấy được trên một màn hình nào đó.
fn reachable(r: Rect, screens: &[Rect]) -> bool {
    let need = 24;
    let head = r.height.min(40);
    screens.iter().any(|s| {
        let w = (r.x + r.width).min(s.x + s.width) - r.x.max(s.x);
        let h = (r.y + head).min(s.y + s.height) - r.y.max(s.y);
        w >= need.min(r.width) && h >= need.min(head)
    })
}

/// Vị trí đã lưu, đưa về trong `area` nếu màn hình cũ không còn.
fn resolve(area: Rect, size: (i32, i32), ratio: (f64, f64), screens: &[Rect]) -> Rect {
    let r = from_ratio(area, size, ratio);
    if reachable(r, screens) {
        r
    } else {
        clamp_into(area, r)
    }
}

/// Vùng client của game đang ở trước; không thấy game thì màn hình chính.
pub fn area(w: &WebviewWindow) -> Option<Rect> {
    if let Some(g) = runeglass_gamewin::foreground_game() {
        return Some(g.client);
    }
    let m = w.primary_monitor().ok().flatten()?;
    Some(Rect {
        x: m.position().x,
        y: m.position().y,
        width: m.size().width as i32,
        height: m.size().height as i32,
    })
}

fn screens(w: &WebviewWindow) -> Vec<Rect> {
    w.available_monitors()
        .unwrap_or_default()
        .iter()
        .map(|m| Rect {
            x: m.position().x,
            y: m.position().y,
            width: m.size().width as i32,
            height: m.size().height as i32,
        })
        .collect()
}

/// Đặt cửa sổ cỡ `size` vào chỗ người chơi đã kéo tới, chưa kéo lần nào thì vào `default`.
/// Trả về khung đã đặt.
pub fn place(w: &WebviewWindow, area: Rect, size: (i32, i32), default: (i32, i32)) -> Rect {
    {
        let mut areas = AREAS.lock().unwrap();
        areas.retain(|(l, _)| l != w.label());
        areas.push((w.label().to_string(), area));
    }
    let saved = {
        let state = w.state::<AppState>();
        let layout = state.layout.lock().unwrap();
        layout.get(w.label()).copied()
    };
    let r = match saved {
        Some(ratio) => resolve(area, size, ratio, &screens(w)),
        None => Rect {
            x: default.0,
            y: default.1,
            width: size.0,
            height: size.1,
        },
    };
    let _ = w.set_position(PhysicalPosition::new(r.x, r.y));
    r
}

/// Dời cửa sổ theo chuột tới khi nhả nút trái. Trả về khung cuối nếu người chơi có kéo thật.
fn follow_mouse(hwnd: isize, scale: f64) -> Option<Rect> {
    let start = runeglass_gamewin::cursor_pos()?;
    let origin = runeglass_gamewin::window_rect(hwnd)?;
    let game = runeglass_gamewin::foreground_game();
    let mut moved = false;
    while runeglass_gamewin::left_button_down() && runeglass_gamewin::window_visible(hwnd) {
        if let Some((cx, cy)) = runeglass_gamewin::cursor_pos() {
            let (dx, dy) = (cx - start.0, cy - start.1);
            if !moved && (dx as f64).hypot(dy as f64) >= THRESHOLD * scale {
                moved = true;
                // Game ở foreground vẫn đọc chuột dù con trỏ nằm trên overlay, nên giữ focus
                // trong lúc kéo để nhân vật không chạy theo chuột.
                if game.is_some() {
                    runeglass_gamewin::focus_window(hwnd);
                }
            }
            if moved {
                runeglass_gamewin::move_window(hwnd, origin.x + dx, origin.y + dy);
            }
        }
        std::thread::sleep(Duration::from_millis(8));
    }
    if let Some(g) = game {
        if moved && runeglass_gamewin::is_foreground(hwnd) {
            runeglass_gamewin::focus_window(g.hwnd);
        }
    }
    moved
        .then(|| runeglass_gamewin::window_rect(hwnd))
        .flatten()
}

fn drag(w: &WebviewWindow) -> bool {
    let Some(hwnd) = crate::lazywin::raw_hwnd(w) else {
        return false;
    };
    let scale = w.scale_factor().unwrap_or(1.0);
    if DRAGGING.swap(true, Ordering::SeqCst) {
        return false;
    }
    let end = follow_mouse(hwnd, scale);
    DRAGGING.store(false, Ordering::SeqCst);
    let Some(mut r) = end else {
        return false;
    };
    // Bảng giá luôn mở cạnh túi đồ/stash của món đang xem, nên chỉ dời cho lần này.
    if w.label() == "overlay" {
        return true;
    }
    let area = AREAS
        .lock()
        .unwrap()
        .iter()
        .find(|(l, _)| l == w.label())
        .map(|(_, a)| *a);
    if let Some(area) = area {
        if w.label() == crate::dock::LABEL {
            // Menu đang mở hay đóng thì vị trí lưu vẫn tính theo icon lúc thu gọn.
            r.height = r.width;
        }
        let state = w.state::<AppState>();
        let mut layout = state.layout.lock().unwrap();
        layout.insert(w.label().to_string(), to_ratio(area, r));
        if let Err(e) = store::write_json(&state.paths.layout_file, &*layout) {
            log::warn!("không lưu được vị trí cửa sổ: {e}");
        }
    }
    true
}

/// Giao diện gọi khi nhấn chuột trái xuống chỗ nắm. Trả về `true` nếu người chơi đã kéo
/// (để giao diện bỏ qua cú bấm), `false` nếu chỉ bấm.
#[tauri::command]
pub async fn window_drag(window: WebviewWindow) -> bool {
    // Chạy tới khi nhả chuột, nên không giữ luồng của các lệnh async khác.
    tauri::async_runtime::spawn_blocking(move || drag(&window))
        .await
        .unwrap_or(false)
}

/// Đưa mọi cửa sổ nhỏ về vị trí mặc định.
#[tauri::command]
pub async fn windows_reset(app: AppHandle, state: State<'_, AppState>) -> Result<(), String> {
    state.layout.lock().unwrap().clear();
    match std::fs::remove_file(&state.paths.layout_file) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => return Err(e.to_string()),
        _ => {}
    }
    crate::dock::on_game_focus(&app, runeglass_gamewin::foreground_game().as_ref());
    crate::hub::replace(&app);
    crate::guide::replace(&app);
    crate::tree::replace(&app);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const FHD: Rect = Rect {
        x: 0,
        y: 0,
        width: 1920,
        height: 1080,
    };

    fn rect(x: i32, y: i32, width: i32, height: i32) -> Rect {
        Rect {
            x,
            y,
            width,
            height,
        }
    }

    #[test]
    fn ratio_roundtrip() {
        for r in [
            rect(300, 200, 400, 560),
            rect(0, 0, 44, 44),
            rect(-500, 90, 400, 560),
            // Cao bằng vùng game: không còn khoảng trống dọc.
            rect(100, 37, 400, 1080),
        ] {
            let back = from_ratio(FHD, (r.width, r.height), to_ratio(FHD, r));
            assert_eq!(back, r);
        }
    }

    #[test]
    fn corner_stays_corner_on_other_resolution() {
        let ratio = to_ratio(FHD, rect(1520, 520, 400, 560));
        let qhd = rect(0, 0, 2560, 1440);
        assert_eq!(
            resolve(qhd, (400, 560), ratio, &[qhd]),
            rect(2160, 880, 400, 560)
        );
    }

    #[test]
    fn second_screen_kept_then_pulled_back_when_gone() {
        let second = rect(1920, 0, 1920, 1080);
        let win = rect(2300, 100, 400, 560);
        let ratio = to_ratio(FHD, win);
        assert_eq!(resolve(FHD, (400, 560), ratio, &[FHD, second]), win);
        assert_eq!(
            resolve(FHD, (400, 560), ratio, &[FHD]),
            rect(1520, 100, 400, 560)
        );
    }

    #[test]
    fn header_above_screen_is_not_reachable() {
        assert!(!reachable(rect(100, -60, 400, 560), &[FHD]));
        assert!(reachable(rect(100, -10, 400, 560), &[FHD]));
        assert!(reachable(rect(0, 0, 44, 44), &[FHD]));
    }

    #[test]
    fn clamp_keeps_top_left_when_too_big() {
        assert_eq!(
            clamp_into(FHD, rect(50, 50, 2000, 1200)),
            rect(0, 0, 2000, 1200)
        );
    }
}
