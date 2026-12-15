// Ẩn cửa sổ console ở bản release trên Windows.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod trade_http;

use runeglass_parser::{parse_item, Game, ParsedItem};
use runeglass_trade::{default_filters, RateLimiter, SearchOptions, StatFilter, StatIndex};
use serde::Serialize;
use std::sync::Mutex;
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager, PhysicalPosition, State};
use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Modifiers, Shortcut, ShortcutState};

pub struct AppState {
    pub settings: Mutex<Settings>,
    pub limiter: Mutex<RateLimiter>,
    pub http: reqwest::Client,
}

#[derive(Debug, Clone, Serialize, serde::Deserialize)]
pub struct Settings {
    pub league_poe1: String,
    pub league_poe2: String,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            league_poe1: "Standard".into(),
            league_poe2: "Standard".into(),
        }
    }
}

impl Settings {
    pub fn league(&self, game: Game) -> &str {
        match game {
            Game::Poe1 => &self.league_poe1,
            Game::Poe2 => &self.league_poe2,
        }
    }
}

#[derive(Clone, Serialize)]
struct PriceCheckEvent {
    item: ParsedItem,
    filters: Vec<StatFilter>,
    pinned: bool,
}

#[derive(Clone, Serialize)]
struct GameStatusEvent {
    game: Option<Game>,
}

fn price_check_shortcut() -> Shortcut {
    Shortcut::new(Some(Modifiers::CONTROL), Code::KeyD)
}

fn pinned_check_shortcut() -> Shortcut {
    Shortcut::new(Some(Modifiers::CONTROL | Modifiers::ALT), Code::KeyD)
}

/// Một lần nhấn phím = một lần Ctrl+C + một lần đọc clipboard (xem crate gamewin).
fn run_price_check(app: AppHandle, pinned: bool) {
    std::thread::spawn(move || {
        let (win, text) = match runeglass_gamewin::copy_item_text(false, Duration::from_millis(300))
        {
            Ok(v) => v,
            Err(e) => {
                let _ = app.emit_to("main", "price-check-error", e.to_string());
                return;
            }
        };
        let item = match parse_item(&text, win.game) {
            Ok(item) => item,
            Err(e) => {
                let _ = app.emit_to("main", "price-check-error", e.to_string());
                return;
            }
        };
        let filters = default_filters(&item, &StatIndex::default(), &SearchOptions::default());
        show_overlay_near_cursor(&app, &win);
        let event = PriceCheckEvent {
            item,
            filters,
            pinned,
        };
        let _ = app.emit_to("overlay", "price-check", event.clone());
        let _ = app.emit_to("main", "history-add", event);
    });
}

fn show_overlay_near_cursor(app: &AppHandle, win: &runeglass_gamewin::GameWindow) {
    let Some(overlay) = app.get_webview_window("overlay") else {
        return;
    };
    let scale = overlay.scale_factor().unwrap_or(1.0);
    let (w, h) = ((420.0 * scale) as i32, (540.0 * scale) as i32);
    let (cx, cy) = runeglass_gamewin::cursor_pos().unwrap_or((win.client.x, win.client.y));
    let right_edge = win.client.x + win.client.width;
    let bottom_edge = win.client.y + win.client.height;
    let gap = (24.0 * scale) as i32;
    // Ưu tiên bên phải con trỏ; nếu tràn khỏi cửa sổ game thì đặt bên trái.
    let x = if cx + gap + w <= right_edge {
        cx + gap
    } else {
        (cx - gap - w).max(win.client.x)
    };
    let y = (cy - h / 3).clamp(win.client.y, (bottom_edge - h).max(win.client.y));
    let _ = overlay.set_position(PhysicalPosition::new(x, y));
    let _ = overlay.show();
}

#[tauri::command]
fn hide_overlay(app: AppHandle) {
    if let Some(o) = app.get_webview_window("overlay") {
        let _ = o.hide();
    }
}

#[tauri::command]
fn get_settings(state: State<'_, AppState>) -> Settings {
    state.settings.lock().unwrap().clone()
}

#[tauri::command]
fn set_settings(state: State<'_, AppState>, settings: Settings) {
    *state.settings.lock().unwrap() = settings;
}

#[tauri::command]
async fn search_prices(
    state: State<'_, AppState>,
    item: ParsedItem,
    filters: Vec<StatFilter>,
) -> Result<trade_http::SearchResult, String> {
    trade_http::search(&state, &item, &filters)
        .await
        .map_err(|e| e.to_string())
}

/// Chỉ đăng ký phím tắt khi cửa sổ game đang ở foreground, để Ctrl+D
/// không bị "nuốt" trong các ứng dụng khác (trình duyệt, editor…).
/// Vòng lặp này chỉ đọc tiêu đề cửa sổ foreground, không tương tác với game.
fn watch_game_focus(app: AppHandle) {
    std::thread::spawn(move || {
        let mut current: Option<Game> = None;
        loop {
            let now = runeglass_gamewin::foreground_game().map(|w| w.game);
            if now != current {
                let gs = app.global_shortcut();
                if now.is_some() && current.is_none() {
                    let _ = gs.register(price_check_shortcut());
                    let _ = gs.register(pinned_check_shortcut());
                } else if now.is_none() {
                    let _ = gs.unregister_all();
                }
                current = now;
                let _ = app.emit("game-status", GameStatusEvent { game: now });
            }
            std::thread::sleep(Duration::from_millis(300));
        }
    });
}

fn main() {
    let http = reqwest::Client::builder()
        .user_agent(runeglass_trade::user_agent(env!("CARGO_PKG_VERSION")))
        .timeout(Duration::from_secs(10))
        .build()
        .expect("http client");

    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|app, shortcut, event| {
                    if event.state() != ShortcutState::Pressed {
                        return;
                    }
                    if shortcut == &pinned_check_shortcut() {
                        run_price_check(app.clone(), true);
                    } else if shortcut == &price_check_shortcut() {
                        run_price_check(app.clone(), false);
                    }
                })
                .build(),
        )
        .manage(AppState {
            settings: Mutex::new(Settings::default()),
            limiter: Mutex::new(RateLimiter::new()),
            http,
        })
        .setup(|app| {
            #[cfg(windows)]
            if let Some(overlay) = app.get_webview_window("overlay") {
                if let Ok(hwnd) = overlay.hwnd() {
                    runeglass_gamewin::make_overlay_window(hwnd.0 as isize);
                }
            }
            watch_game_focus(app.handle().clone());
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            hide_overlay,
            get_settings,
            set_settings,
            search_prices
        ])
        .run(tauri::generate_context!())
        .expect("error while running Runeglass");
}
