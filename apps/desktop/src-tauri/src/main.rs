// Ẩn cửa sổ console ở bản release trên Windows.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod actclock;
mod chatkeys;
mod clientlog;
mod datapack;
mod dock;
mod engine;
mod filters;
mod guide;
mod hub;
mod lazywin;
mod maps;
mod perf;
mod pob;
mod prices;
mod pricewin;
mod quests;
mod sheets;
mod store;
mod trade_http;
mod tree;
mod update;
mod watch;
mod winpos;

use runeglass_parser::{mapwarn, parse_item, Game, ParsedItem};
use runeglass_trade::{
    default_filters,
    worth::{worth, Worth},
    League, PriceRef, PriceTable, RateLimiter, StatFilter, StatIndex,
};
use serde::Serialize;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use store::HistoryEntry;
use tauri::{AppHandle, Emitter, Manager, PhysicalPosition, PhysicalSize, State};
use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Modifiers, Shortcut, ShortcutState};

pub struct Paths {
    pub settings_file: PathBuf,
    pub history_file: PathBuf,
    pub watch_file: PathBuf,
    pub build_file: PathBuf,
    /// XML PoB gốc của build đã import (để PoB chạy ngầm tính chỉ số).
    pub build_xml_file: PathBuf,
    /// Thư mục engine Path of Building (tải khi người dùng bấm cài).
    pub engine_dir: PathBuf,
    /// Build đang theo trong hướng dẫn leveling.
    pub guide_file: PathBuf,
    pub sheets_dir: PathBuf,
    pub guide_progress_file: PathBuf,
    /// Build guide nhiều giai đoạn (đọc từ các file .build người dùng chọn).
    pub guidebook_file: PathBuf,
    /// Lịch sử các lượt map đọc từ Client.txt.
    pub maps_file: PathBuf,
    /// Vị trí các cửa sổ nhỏ người chơi đã kéo.
    pub layout_file: PathBuf,
    /// Gói dữ liệu game tải về lúc chạy.
    pub datapack_dir: PathBuf,
    pub cache_dir: PathBuf,
}

pub struct AppState {
    pub paths: Paths,
    pub settings: Mutex<Settings>,
    pub history: Mutex<Vec<HistoryEntry>>,
    pub watch: Mutex<Vec<watch::WatchItem>>,
    pub stats: Mutex<HashMap<Game, Arc<StatIndex>>>,
    pub limiter: Mutex<RateLimiter>,
    /// Lúc trade API cho gửi tiếp (khi đang chờ theo rate limit), để overlay đếm ngược.
    pub trade_wait_until: Mutex<Option<std::time::Instant>>,
    /// Game đang tải bảng stat ở nền (lần kiểm giá đầu bị quá 3 giây).
    pub stats_loading: Mutex<std::collections::HashSet<Game>>,
    /// Bảng giá poe.ninja theo league, kèm thời điểm tải.
    pub prices: Mutex<HashMap<String, (std::time::Instant, Arc<PriceTable>)>>,
    pub http: reqwest::Client,
    /// Whisper gần đây đọc từ Client.txt (chỉ trong bộ nhớ).
    pub whispers: Mutex<Vec<clientlog::Whisper>>,
    /// Build PoB đã import gần nhất.
    pub build: Mutex<Option<runeglass_pob::Build>>,
    pub perf: perf::PerfSampler,
    /// Level nhân vật gần nhất đọc được từ Client.txt (chỉ khi người dùng bật).
    pub levels: Mutex<HashMap<Game, clientlog::LevelUp>>,
    pub engine: engine::EngineSlot,
    pub guide: guide::GuideSlot,
    pub maps: Mutex<maps::Trackers>,
    pub layout: Mutex<winpos::Layout>,
    /// Text Ctrl+C của món đồ kiểm giá gần nhất (chỉ trong RAM), để so sánh với build khi người dùng bấm.
    pub last_item: Mutex<Option<(Game, String)>>,
    pub datapack: datapack::DataSlot,
}

#[derive(Debug, Clone, Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Settings {
    pub league_poe1: String,
    pub league_poe2: String,
    /// Địa chỉ backend Runeglass (để trống = tắt giá poe.ninja).
    pub price_api_url: String,
    /// Ngôn ngữ giao diện: "vi" hoặc "en".
    pub language: String,
    /// Đọc Client.txt để báo whisper mua bán. Mặc định TẮT, người dùng tự bật.
    pub client_log_enabled: bool,
    pub client_log_poe1: String,
    pub client_log_poe2: String,
    /// Hiện thông báo Windows khi có người nhắn mua.
    pub trade_notify: bool,
    /// Cụm từ đánh dấu mod map/waystone nguy hiểm (mỗi mục một cụm).
    pub map_danger_poe1: Vec<String>,
    pub map_danger_poe2: Vec<String>,
    /// Hiện icon Runeglass bám cạnh cửa sổ game.
    pub show_dock: bool,
    /// Ctrl+D sao chép bản mô tả nâng cao (Ctrl+Alt+C) để đọc tier và khoảng roll của mod.
    pub mod_tiers: bool,
    /// Mở app thì tải gói dữ liệu game mới (từ GitHub của Runeglass) nếu có.
    pub data_update: bool,
    /// Ctrl+D trên đồ PoE2 thì tự xem món đó có hợp build đã import không (PoB trên máy).
    pub item_fit_auto: bool,
    /// Hướng build đang chơi: cố vấn, "Hợp build?" và danh sách đồ cần tìm đều theo mục này.
    pub build_aim: runeglass_pobengine::advise::Aim,
    /// Giữ PoB chạy khi cửa sổ game đang ở trước, để so đồ nhanh (tốn thêm RAM).
    pub pob_keep_warm: bool,
    /// Cỡ chữ overlay, hub và khung leveling, theo % (100, 115, 130).
    pub ui_zoom: u32,
    /// Phím kiểm giá (ví dụ "Ctrl+D"). Người chơi PoE2 dùng WASD nên chọn phím không có W/A/S/D.
    pub price_key: String,
    /// Phím kiểm giá giữ panel (ví dụ "Ctrl+Alt+D").
    pub pinned_key: String,
    /// Phím về hideout (gửi một lệnh chat `/hideout`). Để trống = tắt.
    pub hideout_key: String,
    /// Phím mở trang wiki của món đồ dưới con trỏ. Để trống = tắt.
    pub wiki_key: String,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            league_poe1: "Standard".into(),
            league_poe2: "Standard".into(),
            price_api_url: String::new(),
            language: "vi".into(),
            client_log_enabled: false,
            client_log_poe1: String::new(),
            client_log_poe2: String::new(),
            trade_notify: true,
            map_danger_poe1: mapwarn::default_patterns(Game::Poe1),
            map_danger_poe2: mapwarn::default_patterns(Game::Poe2),
            show_dock: true,
            mod_tiers: true,
            data_update: true,
            item_fit_auto: true,
            build_aim: Default::default(),
            pob_keep_warm: true,
            ui_zoom: 100,
            price_key: DEFAULT_PRICE_KEY.into(),
            pinned_key: DEFAULT_PINNED_KEY.into(),
            hideout_key: "F5".into(),
            wiki_key: "Alt+W".into(),
        }
    }
}

impl Settings {
    /// Hệ số phóng to các cửa sổ phụ (0.8 đến 1.5).
    pub fn zoom(&self) -> f64 {
        self.ui_zoom.clamp(80, 150) as f64 / 100.0
    }

    pub fn league(&self, game: Game) -> &str {
        match game {
            Game::Poe1 => &self.league_poe1,
            Game::Poe2 => &self.league_poe2,
        }
    }

    pub fn map_danger(&self, game: Game) -> &[String] {
        match game {
            Game::Poe1 => &self.map_danger_poe1,
            Game::Poe2 => &self.map_danger_poe2,
        }
    }
}

#[derive(Clone, Serialize)]
struct PriceCheckEvent {
    item: ParsedItem,
    filters: Vec<StatFilter>,
    pinned: bool,
    /// Map/waystone: hiện danh sách mod và đánh dấu mod nguy hiểm.
    is_map: bool,
    danger: Vec<usize>,
    /// Dòng nào đáng tiền, dòng nào là rác; None khi món không chấm theo dòng được.
    worth: Option<Worth>,
}

#[derive(Clone, Serialize)]
struct GameStatusEvent {
    game: Option<Game>,
}

const DEFAULT_PRICE_KEY: &str = "Ctrl+D";
const DEFAULT_PINNED_KEY: &str = "Ctrl+Alt+D";

/// Đọc phím tắt dạng "Ctrl+D", "Ctrl+Alt+D", "F2"...; sai thì dùng mặc định.
fn parse_key(text: &str, default: &str) -> Shortcut {
    text.trim()
        .parse::<Shortcut>()
        .or_else(|_| default.parse::<Shortcut>())
        .unwrap_or_else(|_| Shortcut::new(Some(Modifiers::CONTROL), Code::KeyD))
}

/// Mã phím ảo Windows của phím chính trong phím tắt (D của Ctrl+D), để nhả trước khi copy.
fn code_to_vk(code: Code) -> Option<u16> {
    let name = format!("{code:?}");
    let b = name.as_bytes();
    if let Some(c) = name.strip_prefix("Key").filter(|s| s.len() == 1) {
        return Some(c.as_bytes()[0] as u16);
    }
    if let Some(c) = name.strip_prefix("Digit").filter(|s| s.len() == 1) {
        return Some(c.as_bytes()[0] as u16);
    }
    if b.first() == Some(&b'F') {
        if let Ok(n) = name[1..].parse::<u16>() {
            if (1..=24).contains(&n) {
                return Some(0x70 + n - 1);
            }
        }
    }
    None
}

fn price_check_shortcut(app: &AppHandle) -> Shortcut {
    let s = app.state::<AppState>();
    let key = s.settings.lock().unwrap().price_key.clone();
    parse_key(&key, DEFAULT_PRICE_KEY)
}

fn pinned_check_shortcut(app: &AppHandle) -> Shortcut {
    let s = app.state::<AppState>();
    let key = s.settings.lock().unwrap().pinned_key.clone();
    parse_key(&key, DEFAULT_PINNED_KEY)
}

/// Phím tắt có thể để trống (tắt): về hideout, mở wiki.
fn optional_shortcut(app: &AppHandle, pick: fn(&Settings) -> &String) -> Option<Shortcut> {
    let s = app.state::<AppState>();
    let key = pick(&s.settings.lock().unwrap()).trim().to_string();
    key.parse().ok()
}

fn hideout_shortcut(app: &AppHandle) -> Option<Shortcut> {
    optional_shortcut(app, |s| &s.hideout_key)
}

fn wiki_shortcut(app: &AppHandle) -> Option<Shortcut> {
    optional_shortcut(app, |s| &s.wiki_key)
}

/// Kiểm tra các phím tắt người dùng nhập: đọc được và không trùng nhau.
fn check_keys(s: &Settings) -> Result<(), String> {
    let mut used = vec![guide_shortcut(), hub_shortcut(), tree_shortcut()];
    for (key, optional) in [
        (&s.price_key, false),
        (&s.pinned_key, false),
        (&s.hideout_key, true),
        (&s.wiki_key, true),
    ] {
        if optional && key.trim().is_empty() {
            continue;
        }
        let sc: Shortcut = key
            .trim()
            .parse()
            .map_err(|_| format!("phím tắt không hợp lệ: {key}"))?;
        if used.contains(&sc) {
            return Err(format!("phím tắt bị trùng: {key}"));
        }
        used.push(sc);
    }
    Ok(())
}

/// Đăng ký các phím tắt (chỉ khi cửa sổ game đang ở trước).
fn register_shortcuts(app: &AppHandle) {
    let gs = app.global_shortcut();
    for sc in [
        price_check_shortcut(app),
        pinned_check_shortcut(app),
        guide_shortcut(),
        hub_shortcut(),
        tree_shortcut(),
    ]
    .into_iter()
    .chain(hideout_shortcut(app))
    .chain(wiki_shortcut(app))
    {
        if let Err(e) = gs.register(sc) {
            log::warn!("không đăng ký được phím tắt {sc}: {e}");
        }
    }
}

/// Bật/tắt khung hướng dẫn leveling (chỉ hiện/ẩn cửa sổ của Runeglass).
fn guide_shortcut() -> Shortcut {
    Shortcut::new(Some(Modifiers::CONTROL | Modifiers::ALT), Code::KeyG)
}

/// Bật/tắt overlay trung tâm (chỉ hiện/ẩn cửa sổ của Runeglass).
fn hub_shortcut() -> Shortcut {
    Shortcut::new(Some(Modifiers::CONTROL | Modifiers::ALT), Code::KeyH)
}

/// Bật/tắt cây passive trên game (chỉ hiện/ẩn cửa sổ của Runeglass).
fn tree_shortcut() -> Shortcut {
    Shortcut::new(Some(Modifiers::CONTROL | Modifiers::ALT), Code::KeyT)
}

/// Lấy bảng stat của game; lần đầu thì tải (hoặc đọc cache), tối đa 3 giây.
fn stat_index(app: &AppHandle, game: Game) -> Arc<StatIndex> {
    let state = app.state::<AppState>();
    if let Some(idx) = state.stats.lock().unwrap().get(&game) {
        return idx.clone();
    }
    let loaded = tauri::async_runtime::block_on(async {
        tokio::time::timeout(Duration::from_secs(3), trade_http::load_stats(&state, game)).await
    });
    match loaded {
        Ok(Ok(idx)) => {
            let idx = Arc::new(idx);
            state.stats.lock().unwrap().insert(game, idx.clone());
            idx
        }
        // Không chặn người chơi: vẫn hiện panel, tải tiếp bảng stat ở nền rồi gửi bộ lọc theo dòng sau.
        _ => {
            load_stats_later(app.clone(), game);
            Arc::new(StatIndex::default())
        }
    }
}

/// Bộ lọc theo dòng gửi bổ sung cho overlay khi bảng stat tải xong.
#[derive(Clone, Serialize)]
struct PriceFiltersEvent {
    game: Game,
    name: String,
    base_type: String,
    filters: Vec<StatFilter>,
}

/// Tải bảng stat (dữ liệu tĩnh của trang trade, một lần rồi lưu cache) khi lần kiểm giá đầu
/// quá 3 giây. Xong thì tính lại bộ lọc cho món vừa kiểm và gửi cho overlay.
fn load_stats_later(app: AppHandle, game: Game) {
    {
        let state = app.state::<AppState>();
        let mut loading = state.stats_loading.lock().unwrap();
        if !loading.insert(game) {
            return;
        }
    }
    tauri::async_runtime::spawn(async move {
        let state = app.state::<AppState>();
        let r = trade_http::load_stats(&state, game).await;
        state.stats_loading.lock().unwrap().remove(&game);
        let idx = match r {
            Ok(idx) => Arc::new(idx),
            Err(e) => {
                log::warn!("tải bảng stat {game:?} lỗi: {e}");
                return;
            }
        };
        log::info!("bảng stat {game:?} đã tải xong ở nền");
        state.stats.lock().unwrap().insert(game, idx.clone());
        let last = state.last_item.lock().unwrap().clone();
        let Some((g, text)) = last.filter(|(g, _)| *g == game) else {
            return;
        };
        if let Ok(item) = parse_item(&text, g) {
            let filters = default_filters(&item, &idx);
            let _ = app.emit_to(
                "overlay",
                "price-filters",
                PriceFiltersEvent {
                    game,
                    name: item.name.clone(),
                    base_type: item.base_type.clone(),
                    filters,
                },
            );
        }
    });
}

/// Phím đang được giữ chứ không phải bấm lại: app nhả giúp phím D nên Windows coi mỗi nhịp lặp phím là
/// một lần bấm mới, và lần đó sẽ đóng bảng vừa mở.
fn key_repeated() -> bool {
    /// Dài hơn độ trễ lặp phím mặc định của Windows (nửa giây).
    const HELD: Duration = Duration::from_millis(600);
    type Press = (std::time::Instant, Option<(i32, i32)>);
    static LAST: std::sync::Mutex<Option<Press>> = std::sync::Mutex::new(None);
    let now = (std::time::Instant::now(), runeglass_gamewin::cursor_pos());
    let last = LAST.lock().unwrap().replace(now);
    last.is_some_and(|(at, pos)| at.elapsed() < HELD && pos == now.1)
}

/// Một lần nhấn phím = một lần Ctrl+C + một lần đọc clipboard (xem crate gamewin).
fn run_price_check(app: AppHandle, pinned: bool) {
    if key_repeated() {
        return;
    }
    std::thread::spawn(move || {
        if runeglass_gamewin::foreground_game().is_none() && runeglass_gamewin::foreground_is_own()
        {
            pricewin::yield_to_game(&app);
            std::thread::sleep(Duration::from_millis(80));
        }
        let game = runeglass_gamewin::foreground_game().map(|w| w.game);
        // PoE2: chỉ Ctrl+C như EE2 (game đã cho mô tả nâng cao); PoE1 cần Ctrl+Alt+C để có tier.
        let advanced =
            game == Some(Game::Poe1) && app.state::<AppState>().settings.lock().unwrap().mod_tiers;
        let sc = if pinned {
            pinned_check_shortcut(&app)
        } else {
            price_check_shortcut(&app)
        };
        let release = code_to_vk(sc.key);
        let (win, text) = match runeglass_gamewin::copy_item_text(
            advanced,
            release,
            Duration::from_millis(300),
        ) {
            Ok(v) => v,
            Err(e) => {
                check_failed(&app, e.to_string());
                return;
            }
        };
        let item = match parse_item(&text, win.game) {
            Ok(item) => item,
            Err(e) => {
                check_failed(&app, e.to_string());
                return;
            }
        };
        *app.state::<AppState>().last_item.lock().unwrap() = Some((win.game, text));
        let stats = stat_index(&app, item.game);
        let filters = default_filters(&item, &stats);
        let is_map = mapwarn::is_map(&item);
        let danger = {
            let state = app.state::<AppState>();
            let s = state.settings.lock().unwrap();
            mapwarn::danger_indexes(&item, s.map_danger(item.game))
        };
        // Bảng của lần trước còn mở: thôi theo dõi chuột, kẻo nó đóng nhầm bảng sắp hiện.
        pricewin::pause();
        show_overlay_near_cursor(&app, &win);
        // Tính từ lúc bảng hiện: đọc món và bảng stat có khi mất vài giây.
        if let Some(from) = runeglass_gamewin::cursor_pos() {
            pricewin::track(app.clone(), win.hwnd, from, pinned);
        }
        record_history(&app, &item);
        let _ = app.emit_to(
            "overlay",
            "price-check",
            PriceCheckEvent {
                worth: worth(&item),
                item,
                filters,
                pinned,
                is_map,
                danger,
            },
        );
    });
}

/// Không đọc được món: bảng của lần trước (nếu đang mở) vẫn mở, và nói rõ nó đang là món cũ.
fn check_failed(app: &AppHandle, why: String) {
    log::warn!("copy item lỗi: {why}");
    let _ = app.emit_to("overlay", "price-check-error", why.clone());
    let _ = app.emit_to("main", "price-check-error", why);
}

fn record_history(app: &AppHandle, item: &ParsedItem) {
    let state = app.state::<AppState>();
    let entry = HistoryEntry {
        at: store::now_secs(),
        game: item.game,
        name: item.name.clone(),
        base_type: item.base_type.clone(),
        rarity: item.rarity,
    };
    let snapshot = {
        let mut h = state.history.lock().unwrap();
        h.insert(0, entry.clone());
        h.truncate(store::HISTORY_MAX);
        h.clone()
    };
    let _ = store::write_json(&state.paths.history_file, &snapshot);
    let _ = app.emit_to("main", "history-add", entry);
}

/// Bề rộng panel kiểm giá (pixel logic).
const OVERLAY_WIDTH: f64 = 460.0;

/// Panel kiểm giá cao bằng cửa sổ game, đặt sát cạnh bảng inventory (con trỏ ở nửa phải)
/// hoặc sát cạnh bảng stash (con trỏ ở nửa trái), để không che món đồ đang xem.
fn show_overlay_near_cursor(app: &AppHandle, win: &runeglass_gamewin::GameWindow) {
    let Some(overlay) = app.get_webview_window("overlay") else {
        return;
    };
    let scale = overlay.scale_factor().unwrap_or(1.0);
    let c = &win.client;
    let zoom = app.state::<AppState>().settings.lock().unwrap().zoom();
    let w = ((OVERLAY_WIDTH * zoom * scale) as i32).min(c.width);
    // Bảng inventory/stash của game rộng khoảng 986/1600 chiều cao cửa sổ.
    let panel = (c.height as f64 * 986.0 / 1600.0).round() as i32;
    let (cx, _) = runeglass_gamewin::cursor_pos().unwrap_or((c.x + c.width, c.y));
    let x = if cx >= c.x + c.width / 2 {
        c.x + c.width - panel - w
    } else {
        c.x + panel
    };
    let x = x.clamp(c.x, (c.x + c.width - w).max(c.x));
    let gap = (24.0 * scale) as i32;
    let x = runeglass_gamewin::hover::beside_cursor(x, w, cx, gap, *c);
    let _ = overlay.set_size(PhysicalSize::new(w as u32, c.height.max(1) as u32));
    let _ = overlay.set_position(PhysicalPosition::new(x, c.y));
    perf::set_low_memory(&overlay, false);
    lazywin::show_quiet(&overlay);
}

/// Hệ số phóng to các cửa sổ phụ theo cài đặt.
pub fn zoom(w: &tauri::WebviewWindow) -> f64 {
    w.state::<AppState>().settings.lock().unwrap().zoom()
}

/// Số giây còn phải chờ trade API (0 nếu không chờ). Chỉ đọc trạng thái trong app, không gọi mạng.
#[tauri::command]
fn trade_wait(state: State<'_, AppState>) -> u64 {
    state
        .trade_wait_until
        .lock()
        .unwrap()
        .map(|t| {
            t.saturating_duration_since(std::time::Instant::now())
                .as_secs_f64()
                .ceil() as u64
        })
        .unwrap_or(0)
}

/// Game đang ở trước (cho cửa sổ vừa được tạo, chưa nhận sự kiện game-status).
#[tauri::command]
fn game_status() -> Option<Game> {
    runeglass_gamewin::foreground_game().map(|w| w.game)
}

#[tauri::command]
async fn hide_overlay(app: AppHandle) {
    // async: chạy ngoài luồng giao diện, đổi focus/ẩn cửa sổ không chặn vòng lặp sự kiện.
    pricewin::hide(&app, "bấm ✕ hoặc Esc");
}

#[tauri::command]
fn get_settings(state: State<'_, AppState>) -> Settings {
    state.settings.lock().unwrap().clone()
}

#[tauri::command]
fn set_settings(
    app: AppHandle,
    state: State<'_, AppState>,
    settings: Settings,
) -> Result<(), String> {
    log::info!("lưu settings: {:?}", settings);
    check_keys(&settings)?;
    let keys_changed = {
        let old = state.settings.lock().unwrap();
        old.price_key != settings.price_key
            || old.pinned_key != settings.pinned_key
            || old.hideout_key != settings.hideout_key
            || old.wiki_key != settings.wiki_key
    };
    store::write_json(&state.paths.settings_file, &settings).map_err(|e| {
        log::error!("lưu settings lỗi: {e}");
        e.to_string()
    })?;
    *state.settings.lock().unwrap() = settings.clone();
    // Đổi phím khi đang trong game: đăng ký lại ngay.
    if keys_changed && runeglass_gamewin::foreground_game().is_some() {
        let _ = app.global_shortcut().unregister_all();
        register_shortcuts(&app);
    }
    dock::on_game_focus(&app, runeglass_gamewin::foreground_game().as_ref());
    let _ = app.emit("settings-changed", settings);
    Ok(())
}

#[tauri::command]
fn get_history(state: State<'_, AppState>) -> Vec<HistoryEntry> {
    state.history.lock().unwrap().clone()
}

#[tauri::command]
async fn list_leagues(state: State<'_, AppState>, game: Game) -> Result<Vec<League>, String> {
    log::info!("tải danh sách league {:?}", game);
    let r = trade_http::load_leagues(&state, game).await;
    match &r {
        Ok(l) => log::info!("league {:?}: {} mục", game, l.len()),
        Err(e) => log::error!("league {:?} lỗi: {e}", game),
    }
    r.map_err(|e| e.to_string())
}

/// Ghim item vào danh sách theo dõi giá (bấm từ overlay).
#[tauri::command]
async fn watch_add(
    app: AppHandle,
    state: State<'_, AppState>,
    item: ParsedItem,
) -> Result<(), String> {
    let price = prices::price_for(&state, &item).await.ok().flatten();
    let entry = watch::WatchItem::from_item(&item, price.as_ref(), store::now_secs());
    log::info!("theo dõi {}", entry.name);
    watch::add(&mut state.watch.lock().unwrap(), entry);
    watch::save(&state);
    let _ = app.emit_to("main", "watch-changed", ());
    Ok(())
}

#[tauri::command]
fn watch_remove(state: State<'_, AppState>, id: String) {
    state.watch.lock().unwrap().retain(|w| w.id != id);
    watch::save(&state);
}

#[tauri::command]
fn watch_ids(state: State<'_, AppState>) -> Vec<String> {
    state
        .watch
        .lock()
        .unwrap()
        .iter()
        .map(|w| w.id.clone())
        .collect()
}

/// Danh sách theo dõi kèm giá hiện tại (dùng bảng giá đã cache, 30 phút).
#[tauri::command]
async fn watch_list(state: State<'_, AppState>) -> Result<Vec<watch::WatchView>, String> {
    Ok(watch::views(&state).await)
}

/// Thư mục chứa file log, hiện cho người dùng khi cần báo lỗi.
#[tauri::command]
fn log_dir(app: AppHandle) -> String {
    app.path()
        .app_log_dir()
        .map(|p| p.display().to_string())
        .unwrap_or_default()
}

/// Cho giao diện ghi lỗi vào cùng file log.
#[tauri::command]
fn log_ui(level: String, message: String) {
    match level.as_str() {
        "error" => log::error!("[ui] {message}"),
        "warn" => log::warn!("[ui] {message}"),
        _ => log::info!("[ui] {message}"),
    }
}

#[tauri::command]
async fn search_prices(
    state: State<'_, AppState>,
    item: ParsedItem,
    filters: Vec<StatFilter>,
) -> Result<PriceSearch, String> {
    let result = trade_http::search(&state, &item, &filters)
        .await
        .map_err(|e| {
            log::error!("tìm giá lỗi: {e}");
            e.to_string()
        })?;
    // Không có tỷ giá thì vẫn hiện danh sách món đang bán.
    let rates = prices::rates_for(&state, item.game).await.ok().flatten();
    let estimate = rates.and_then(|r| {
        Some(Estimate {
            value: result.estimate(&r)?,
            primary: r.primary.clone(),
            secondary: r.secondary.clone(),
            rate: r.secondary.as_ref().and_then(|s| r.rates.get(s)).copied(),
        })
    });
    Ok(PriceSearch { result, estimate })
}

#[derive(Serialize)]
struct PriceSearch {
    #[serde(flatten)]
    result: trade_http::SearchResult,
    estimate: Option<Estimate>,
}

/// Giá ước lượng từ các món đang bán, theo đơn vị chính.
#[derive(Serialize)]
struct Estimate {
    value: f64,
    primary: String,
    secondary: Option<String>,
    /// Số đơn vị phụ đổi được một đơn vị chính.
    rate: Option<f64>,
}

/// Giá tham khảo poe.ninja (qua backend Runeglass) cho unique/currency PoE2.
#[tauri::command]
async fn get_ninja_price(
    state: State<'_, AppState>,
    item: ParsedItem,
) -> Result<Option<PriceRef>, String> {
    prices::price_for(&state, &item).await.map_err(|e| {
        log::warn!("giá poe.ninja lỗi: {e}");
        e.to_string()
    })
}

const WHISPERS_MAX: usize = 100;

/// Theo dõi Client.txt khi người dùng đã bật. Chỉ đọc file log và hiển thị,
/// không gửi gì vào game.
fn watch_client_logs(app: AppHandle) {
    use tauri_plugin_notification::NotificationExt;
    std::thread::spawn(move || {
        let mut tails: HashMap<Game, clientlog::Tail> = HashMap::new();
        // Người chơi khác đã thấy trong khu vực (PoE2), để không nhầm lên cấp của họ.
        let mut others = std::collections::HashSet::new();
        loop {
            std::thread::sleep(Duration::from_secs(1));
            let state = app.state::<AppState>();
            let s = state.settings.lock().unwrap().clone();
            for (game, path) in [
                (Game::Poe1, &s.client_log_poe1),
                (Game::Poe2, &s.client_log_poe2),
            ] {
                let path = path.trim();
                if !s.client_log_enabled || path.is_empty() {
                    tails.remove(&game);
                    continue;
                }
                let tail = tails
                    .entry(game)
                    .and_modify(|t| {
                        if t.path.as_os_str() != path {
                            *t = clientlog::Tail::open_at_end(PathBuf::from(path));
                        }
                    })
                    .or_insert_with(|| {
                        log::info!("bắt đầu đọc {path}");
                        clientlog::Tail::open_at_end(PathBuf::from(path))
                    });
                // Vừa bật/đổi đường dẫn: đọc lại toàn bộ file để biết level, khu vực hiện tại
                // và các khu vực cốt truyện đã đi (chỉ dùng cho hiển thị, không tạo whisper
                // hay lượt map).
                if tail.backfill {
                    tail.backfill = false;
                    let fallback = state.guide.visited.lock().unwrap().last.clone();
                    let t = std::time::Instant::now();
                    let h = clientlog::scan_history(&tail.path, tail.offset(), game, &fallback);
                    log::info!(
                        "đọc lại lịch sử Client.txt {:?} ({} MB) trong {:?}",
                        game,
                        tail.offset() / 1_048_576,
                        t.elapsed()
                    );
                    if let Some(lv) = &h.level {
                        state.levels.lock().unwrap().insert(game, lv.clone());
                        let _ = app.emit_to("main", "char-level", lv);
                    }
                    if game == Game::Poe2 {
                        guide::apply_history(&app, &h);
                    }
                }
                let Ok(lines) = tail.poll() else { continue };
                for line in lines {
                    if game == Game::Poe2 {
                        if let Some(t) = clientlog::line_time(&line) {
                            guide::on_time(&app, t);
                        }
                        if let Some((add, id)) = clientlog::parse_passive(&line) {
                            guide::on_passive(&app, add, id);
                        }
                    }
                    if let Some(lv) = clientlog::parse_level(game, &line) {
                        if game == Game::Poe2 && !guide::is_own_level(&app, &lv.character, &others)
                        {
                            continue;
                        }
                        state.levels.lock().unwrap().insert(game, lv.clone());
                        let _ = app.emit_to("main", "char-level", &lv);
                        if game == Game::Poe2 {
                            guide::on_level(&app, &lv.character);
                        }
                        continue;
                    }
                    if let Some(a) = clientlog::parse_area(&line) {
                        if game == Game::Poe2 {
                            guide::on_area_line(&app, a.clone());
                        }
                        maps::on_area_line(&app, game, &line, a);
                        continue;
                    }
                    if game == Game::Poe2 {
                        if let Some(name) = quests::parse_other_player(&line) {
                            others.insert(name.to_string());
                            continue;
                        }
                        if let Some(ev) = quests::parse_event(&line) {
                            guide::on_quest_event(&app, &ev);
                            continue;
                        }
                    }
                    let Some(w) = clientlog::parse_line(game, &line) else {
                        continue;
                    };
                    if let (true, true, Some(t)) = (w.incoming, s.trade_notify, &w.trade) {
                        let body = match &t.price {
                            Some(p) => format!("{} · {}", t.item, p),
                            None => t.item.clone(),
                        };
                        let _ = app
                            .notification()
                            .builder()
                            .title(format!("{} muốn mua", w.player))
                            .body(body)
                            .show();
                    }
                    {
                        let mut list = state.whispers.lock().unwrap();
                        list.insert(0, w.clone());
                        list.truncate(WHISPERS_MAX);
                    }
                    let _ = app.emit("whisper", w);
                }
            }
        }
    });
}

#[tauri::command]
fn get_whispers(state: State<'_, AppState>) -> Vec<clientlog::Whisper> {
    state.whispers.lock().unwrap().clone()
}

#[tauri::command]
fn clear_whispers(state: State<'_, AppState>) {
    state.whispers.lock().unwrap().clear();
}

/// Tìm Client.txt ở các thư mục cài đặt phổ biến.
#[tauri::command]
fn client_log_detect(game: Game) -> Option<String> {
    clientlog::detect(game).map(|p| p.display().to_string())
}

#[tauri::command]
fn client_log_exists(path: String) -> bool {
    !path.trim().is_empty() && std::path::Path::new(path.trim()).is_file()
}

/// Bảng tỷ giá currency: API Currency Exchange của GGG, dự phòng poe.ninja qua backend.
#[tauri::command]
async fn currency_rates(
    state: State<'_, AppState>,
    game: Game,
) -> Result<Option<runeglass_trade::RateBoard>, String> {
    let table = prices::rates_for(&state, game)
        .await
        .map_err(|e| e.to_string())?;
    Ok(table.map(|t| t.currency_board(40)))
}

/// Ảnh currency, rune, omen… của game (từ dữ liệu tĩnh của trade chính thức, ảnh trên CDN GGG).
#[tauri::command]
async fn item_icons(
    state: State<'_, AppState>,
    game: Game,
) -> Result<runeglass_trade::icons::IconIndex, String> {
    trade_http::load_icons(&state, game).await.map_err(|e| {
        log::warn!("tải ảnh {:?} lỗi: {e}", game);
        e.to_string()
    })
}

/// Tạo chuỗi tìm kiếm stash; người chơi tự copy và dán vào game.
#[tauri::command]
fn build_stash_regex(spec: runeglass_parser::stashregex::RegexSpec) -> String {
    runeglass_parser::stashregex::build(&spec)
}

/// Import build từ mã chia sẻ hoặc link Path of Building.
#[tauri::command]
async fn pob_import(
    app: AppHandle,
    state: State<'_, AppState>,
    input: String,
) -> Result<runeglass_pob::Build, String> {
    let build = pob::import(&state, &input).await.inspect_err(|e| {
        log::warn!("import PoB lỗi: {e}");
    })?;
    // Build đang theo có thể khác class với build mới.
    guide::broadcast(&app);
    Ok(build)
}

#[tauri::command]
fn pob_get(state: State<'_, AppState>) -> Option<runeglass_pob::Build> {
    state.build.lock().unwrap().clone()
}

#[tauri::command]
fn pob_clear(app: AppHandle, state: State<'_, AppState>) {
    *state.build.lock().unwrap() = None;
    let _ = std::fs::remove_file(&state.paths.build_file);
    let _ = std::fs::remove_file(&state.paths.build_xml_file);
    engine::forget_build(&state);
    guide::broadcast(&app);
}

#[tauri::command]
async fn pob_engine_status(app: AppHandle) -> engine::EngineStatus {
    engine::status(&app.state::<AppState>())
}

/// Tải Path of Building về máy (người dùng bấm). Tiến độ qua sự kiện `pob-engine-progress`.
#[tauri::command]
async fn pob_engine_install(
    app: AppHandle,
) -> Result<runeglass_pobengine::install::Installed, String> {
    engine::install(&app).await
}

#[tauri::command]
async fn pob_engine_remove(app: AppHandle) -> Result<(), String> {
    engine::remove(&app.state::<AppState>())
}

/// Trang nhân vật: đồ kèm từng dòng mod, chỉ số có sẵn trong mã PoB, node đã cộng.
#[tauri::command]
async fn character_view(app: AppHandle) -> Result<pob::CharacterView, String> {
    pob::character_view(&app.state::<AppState>())
}

/// DPS từng kỹ năng và chỉ số do PoB trên máy tính lại.
#[tauri::command]
async fn character_calc(app: AppHandle) -> Result<runeglass_pobengine::CharacterCalc, String> {
    engine::character(&app).await
}

/// Mã PoB của build đang lưu (gồm cả đồ đã thay bằng "Đã mặc món này").
#[tauri::command]
async fn character_code(app: AppHandle) -> Result<String, String> {
    pob::saved_xml(&app.state::<AppState>()).map(|x| runeglass_pob::encode_xml(&x))
}

/// Bản đồ cây passive PoE2 để vẽ; giao diện gọi một lần khi mở trang nhân vật.
#[tauri::command]
async fn passive_tree() -> runeglass_buildgen::art::TreeMap {
    runeglass_buildgen::art::tree_map()
}

/// Món đồ vừa Ctrl+D có hợp build đã import không (PoE2, PoB trên máy).
#[tauri::command]
async fn item_fit(app: AppHandle) -> Result<engine::ItemFit, String> {
    engine::item_fit(&app).await
}

/// "Đã mặc món này": thay món vừa Ctrl+D vào một ô của build đã lưu.
#[tauri::command]
async fn equip_item(app: AppHandle, slot: String) -> Result<runeglass_pob::Build, String> {
    engine::equip_last_item(&app, slot).await
}

/// Cố vấn cho build đã import: chỗ yếu, thứ nên đổi, món nên mua (PoB trên máy).
#[tauri::command]
async fn build_advise(app: AppHandle, stage: Option<usize>) -> Result<engine::BuildAdvice, String> {
    engine::advise(&app, stage).await
}

/// Đồ cố vấn đang đề nghị tìm cho build đã lưu (từ lần xem gần nhất, cùng hướng build).
#[tauri::command]
fn build_wants(state: State<'_, AppState>) -> Option<engine::Wants> {
    engine::wants(&state)
}

#[tauri::command]
fn build_tweak_apply(app: AppHandle) -> Result<runeglass_pob::Build, String> {
    engine::apply_tweak(&app)
}

#[tauri::command]
fn build_tweak_undo(app: AppHandle) -> Result<runeglass_pob::Build, String> {
    engine::undo_tweak(&app)
}

#[tauri::command]
fn build_tweak_code(app: AppHandle) -> Result<String, String> {
    engine::tweak_code(&app)
}

/// Mỗi món tra tối đa hai lần: lần hai cho phép thiếu nhiều dòng hơn khi lần đầu không có món nào.
const GEAR_TRIES: [usize; 2] = [1, 3];

#[derive(Serialize)]
struct GearPrice {
    total: u64,
    /// Giá nên chuẩn bị, theo đơn vị chính; None khi không có món nào đổi được giá.
    price: Option<f64>,
    primary: String,
    secondary: Option<String>,
    /// Số đơn vị phụ đổi được một đơn vị chính.
    rate: Option<f64>,
    /// Phải nới điều kiện mới có món.
    loose: bool,
    trade_url: String,
}

/// Bảng dòng mod của trang trade, tải một lần rồi giữ lại.
async fn trade_stats(
    state: &AppState,
    game: Game,
) -> Result<Arc<runeglass_trade::StatIndex>, String> {
    let cached = state.stats.lock().unwrap().get(&game).cloned();
    if let Some(i) = cached {
        return Ok(i);
    }
    let i = Arc::new(
        trade_http::load_stats(state, game)
            .await
            .map_err(|e| e.to_string())?,
    );
    state.stats.lock().unwrap().insert(game, i.clone());
    Ok(i)
}

#[derive(Serialize)]
struct GearTrade {
    url: String,
    total: u64,
    /// Số dòng phải khớp trên tổng số dòng lọc được.
    need: usize,
    lines: usize,
}

/// Mở trang trade với đúng từng dòng của món. Chỉ gọi khi người dùng bấm; tối đa ba lần tìm, lần sau
/// chỉ chạy khi lần trước không có món nào.
#[tauri::command]
async fn gear_trade(
    app: AppHandle,
    want: runeglass_trade::shopping::Want,
    level: u32,
) -> Result<GearTrade, String> {
    use runeglass_trade::shopping;
    let state = app.state::<AppState>();
    let game = Game::Poe2;
    let index = trade_stats(&state, game).await?;
    let stats = shopping::line_stats(&want, &index);
    let mut found = None;
    for need in shopping::open_tries(stats.len()) {
        let body = shopping::open_query(&want, &stats, level, need)
            .ok_or("món này chưa tìm được trên trade")?;
        let (url, total) = trade_http::search_query(&state, game, &body)
            .await
            .map_err(|e| e.to_string())?;
        found = Some(GearTrade {
            url,
            total,
            need,
            lines: stats.len(),
        });
        if total > 0 {
            break;
        }
    }
    found.ok_or_else(|| "món này chưa tìm được trên trade".into())
}

/// Tra giá một món rare của build phòng thử trên trade API chính thức. Chỉ gọi khi người dùng bấm.
#[tauri::command]
async fn gear_price(
    app: AppHandle,
    want: runeglass_trade::shopping::Want,
    level: u32,
) -> Result<GearPrice, String> {
    use runeglass_trade::shopping;
    let state = app.state::<AppState>();
    let game = Game::Poe2;
    let index = trade_stats(&state, game).await?;
    let rates = prices::rates_for(&state, game)
        .await
        .map_err(|e| e.to_string())?
        .ok_or("chưa có tỷ giá currency cho league này")?;
    let stats = shopping::want_stats(&want, &index);
    let mut found = None;
    for (i, missing) in GEAR_TRIES.into_iter().enumerate() {
        let body = shopping::query(&want, &stats, level, missing)
            .ok_or("món này chưa tìm được trên trade")?;
        let r = trade_http::search_listings(&state, game, &body)
            .await
            .map_err(|e| e.to_string())?;
        let empty = r.listings.is_empty();
        found = Some((r, i > 0));
        // Ít stat thì nới cũng ra đúng truy vấn cũ.
        if !empty || stats.len() < 3 {
            break;
        }
    }
    let (r, loose) = found.ok_or("món này chưa tìm được trên trade")?;
    Ok(GearPrice {
        total: r.total,
        price: r.estimate(&rates),
        primary: rates.primary.clone(),
        rate: rates
            .secondary
            .as_ref()
            .and_then(|s| rates.rates.get(s))
            .copied(),
        secondary: rates.secondary.clone(),
        loose,
        trade_url: r.trade_url,
    })
}

/// Nên mua món nào trước với số tiền đang có (`offers` và `budget` cùng đơn vị). Chỉ tính trên máy.
#[tauri::command]
fn gear_plan(
    offers: Vec<runeglass_trade::shopping::Offer>,
    budget: f64,
) -> runeglass_trade::shopping::Plan {
    runeglass_trade::shopping::plan(&offers, budget)
}

/// DPS/EHP/kháng của build tự tạo (trang bị trắng làm nền).
#[tauri::command]
async fn buildgen_calc(
    app: AppHandle,
    build: runeglass_buildgen::Generated,
) -> Result<runeglass_pobengine::Stats, String> {
    engine::calc_generated(&app, build).await
}

/// Mã PoB của build tự tạo (cần engine PoB), để mở trong Path of Building trên máy.
#[tauri::command]
async fn buildgen_pob_code(
    app: AppHandle,
    build: runeglass_buildgen::Generated,
) -> Result<String, String> {
    engine::pob_code(&app, build).await
}

/// Ghi build thành file cho Build Planner của PoE2 (`spec` = None: mọi cây passive).
#[tauri::command]
fn planner_export(
    app: AppHandle,
    state: State<'_, AppState>,
    name: String,
    spec: Option<usize>,
) -> Result<pob::PlannerResult, String> {
    pob::planner_export(&app, &state, &name, spec).inspect_err(|e| {
        log::warn!("xuất Build Planner lỗi: {e}");
    })
}

/// Class và ascendancy cho trình tạo build (PoE2).
#[tauri::command]
fn buildgen_classes() -> Vec<runeglass_buildgen::ClassInfo> {
    runeglass_buildgen::classes()
}

#[tauri::command]
fn buildgen_skills(
    class: String,
    stage: Option<runeglass_buildgen::Stage>,
) -> Result<Vec<runeglass_buildgen::SkillInfo>, String> {
    runeglass_buildgen::skills_for(&class, stage).map_err(|e| e.to_string())
}

/// Ảnh gem theo id game (cho build import từ PoB); ảnh trên máy chủ poe2db.
#[tauri::command]
fn gem_icons(ids: Vec<String>) -> HashMap<String, String> {
    runeglass_buildgen::gem_icons(&ids)
}

/// Tạo build tự động; chỉ tính toán trên máy, không gọi mạng.
#[tauri::command]
fn buildgen_generate(
    req: runeglass_buildgen::Request,
) -> Result<runeglass_buildgen::Generated, String> {
    runeglass_buildgen::generate(&req).map_err(|e| e.to_string())
}

/// Các build phòng thử đã dựng sẵn cho một class (chỉ đọc dữ liệu đi kèm app).
#[tauri::command]
fn buildlab_list(class: String) -> Vec<runeglass_buildgen::lab::Card> {
    runeglass_buildgen::lab::cards(&class)
}

/// Mở một build phòng thử thành build đầy đủ.
#[tauri::command]
fn buildlab_open(index: usize) -> Result<runeglass_buildgen::Generated, String> {
    let entry = runeglass_buildgen::lab::catalog()
        .builds
        .get(index)
        .ok_or("không có build này")?;
    runeglass_buildgen::lab::open(entry).map_err(|e| e.to_string())
}

/// Dựng build đầy đủ từ class, Ascendancy và skill chính người chơi chọn (cần engine PoB, khoảng một phút).
#[tauri::command]
async fn buildlab_build(
    app: AppHandle,
    req: runeglass_buildgen::Request,
    play: runeglass_buildgen::lab::Play,
) -> Result<runeglass_buildgen::lab::Card, String> {
    engine::full_build(&app, req, play).await
}

/// Mở một build người chơi đã dựng và lưu trong app.
#[tauri::command]
fn buildlab_open_saved(
    entry: runeglass_buildgen::lab::Entry,
) -> Result<runeglass_buildgen::Generated, String> {
    runeglass_buildgen::lab::open(&entry).map_err(|e| e.to_string())
}

/// Ghi build (đã tạo, có thể đã tối ưu) vào thư mục Build Planner; trả về đường dẫn file.
#[tauri::command]
fn buildgen_export(
    app: AppHandle,
    build: runeglass_buildgen::Generated,
    name: String,
) -> Result<String, String> {
    let name = name.trim();
    let name = if name.is_empty() { "Build" } else { name };
    let dir = pob::planner_dir(&app)?;
    let file = pob::write_planner(&dir, name, &runeglass_buildgen::to_planner(&build, name))?;
    Ok(dir.join(file).display().to_string())
}

#[tauri::command]
fn filter_list(app: AppHandle, game: Game) -> Result<Vec<String>, String> {
    filters::list(&app, game)
}

#[tauri::command]
fn filter_dir(app: AppHandle, game: Game) -> Result<String, String> {
    filters::filter_dir(&app, game).map(|p| p.display().to_string())
}

/// Tạo bản sao filter có thêm khối tô sáng theo giá; trả về đường dẫn file mới.
#[tauri::command]
async fn filter_build(
    app: AppHandle,
    state: State<'_, AppState>,
    game: Game,
    source: String,
    min: f64,
    high: f64,
) -> Result<String, String> {
    filters::build(&app, &state, game, &source, min, high).await
}

/// RAM/CPU của Runeglass (gồm cả các tiến trình WebView2), để người dùng tự theo dõi.
#[tauri::command]
fn perf_stats(app: AppHandle, state: State<'_, AppState>) -> Option<perf::PerfStats> {
    let windows = app.webview_windows().len() as u32;
    state.perf.sample(engine::worker_pid(&state), windows)
}

#[derive(Serialize)]
struct StagePreset {
    min: f64,
    high: f64,
}

/// Ngưỡng giá của một mức lọc, quy theo giá Divine hiện tại.
#[tauri::command]
async fn filter_preset(
    state: State<'_, AppState>,
    game: Game,
    stage: runeglass_trade::filter::Stage,
) -> Result<StagePreset, String> {
    let table = prices::table_for(&state, game)
        .await
        .map_err(|e| e.to_string())?
        .ok_or("cần cấu hình backend giá trước")?;
    let (min, high) = runeglass_trade::filter::stage_thresholds(&table, stage);
    Ok(StagePreset { min, high })
}

#[derive(Serialize)]
struct LevelHint {
    character: String,
    class: String,
    level: u32,
    stage: runeglass_trade::filter::Stage,
}

/// Mức lọc gợi ý theo level nhân vật đọc từ Client.txt (None nếu chưa thấy dòng lên cấp).
#[tauri::command]
fn filter_level_hint(state: State<'_, AppState>, game: Game) -> Option<LevelHint> {
    let l = state.levels.lock().unwrap().get(&game).cloned()?;
    Some(LevelHint {
        stage: runeglass_trade::filter::Stage::for_level(game, l.level),
        character: l.character,
        class: l.class,
        level: l.level,
    })
}

/// Chỉ đăng ký phím tắt khi cửa sổ game đang ở foreground, để Ctrl+D
/// không bị "nuốt" trong các ứng dụng khác (trình duyệt, editor…).
/// Vòng lặp này chỉ đọc tiêu đề cửa sổ foreground, không tương tác với game.
fn watch_game_focus(app: AppHandle) {
    std::thread::spawn(move || {
        let mut current: Option<Game> = None;
        let mut rect = None;
        loop {
            let win = runeglass_gamewin::foreground_game();
            // Người chơi vừa bấm icon dock/overlay của Runeglass: coi như vẫn đang ở game,
            // không ẩn icon (nếu ẩn rồi hiện lại khi game lấy lại focus thì icon nhấp nháy).
            // Cửa sổ chính thì không tính: người chơi đã rời game sang Runeglass.
            let main_focused = app
                .get_webview_window("main")
                .and_then(|m| m.is_focused().ok())
                .unwrap_or(false);
            if win.is_none()
                && current.is_some()
                && !main_focused
                && runeglass_gamewin::foreground_is_own()
            {
                std::thread::sleep(Duration::from_millis(300));
                continue;
            }
            let now = win.map(|w| w.game);
            // Icon bám cửa sổ game: đặt lại khi game hiện/ẩn hoặc cửa sổ game đổi vị trí/kích thước.
            if win.map(|w| w.client) != rect {
                rect = win.map(|w| w.client);
                dock::on_game_focus(&app, win.as_ref());
            }
            if now != current {
                let gs = app.global_shortcut();
                if now.is_some() && current.is_none() {
                    register_shortcuts(&app);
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
    // Chế độ worker: chạy Path of Building ngầm cho app chính (xem crate pobengine).
    let args: Vec<std::ffi::OsString> = std::env::args_os().collect();
    if args.len() == 3 && args[1] == runeglass_pobengine::worker::FLAG {
        std::process::exit(runeglass_pobengine::worker::run(std::path::Path::new(
            &args[2],
        )));
    }

    let http = reqwest::Client::builder()
        .user_agent(runeglass_trade::user_agent(env!("CARGO_PKG_VERSION")))
        .timeout(Duration::from_secs(10))
        .build()
        .expect("http client");

    tauri::Builder::default()
        // Ghi log ra file trong thư mục log của app để người dùng gửi kèm khi báo lỗi.
        .plugin(
            tauri_plugin_log::Builder::new()
                .level(log::LevelFilter::Info)
                .max_file_size(1_000_000)
                // Bỏ các đích mặc định (stdout + LogDir) để mỗi dòng chỉ ghi một lần.
                .clear_targets()
                .target(tauri_plugin_log::Target::new(
                    tauri_plugin_log::TargetKind::LogDir { file_name: None },
                ))
                .build(),
        )
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|app, shortcut, event| {
                    if event.state() != ShortcutState::Pressed {
                        return;
                    }
                    if shortcut == &hub_shortcut() {
                        hub::toggle(app);
                    } else if shortcut == &guide_shortcut() {
                        guide::toggle(app);
                    } else if shortcut == &tree_shortcut() {
                        tree::toggle(app);
                    } else if shortcut == &pinned_check_shortcut(app) {
                        run_price_check(app.clone(), true);
                    } else if shortcut == &price_check_shortcut(app) {
                        run_price_check(app.clone(), false);
                    } else if hideout_shortcut(app).as_ref() == Some(shortcut) {
                        chatkeys::go_hideout(code_to_vk(shortcut.key));
                    } else if wiki_shortcut(app).as_ref() == Some(shortcut) {
                        chatkeys::open_wiki(app.clone(), code_to_vk(shortcut.key));
                    }
                })
                .build(),
        )
        .setup(move |app| {
            let path = app.path();
            let paths = Paths {
                settings_file: path.app_config_dir()?.join("settings.json"),
                history_file: path.app_data_dir()?.join("history.json"),
                watch_file: path.app_data_dir()?.join("watchlist.json"),
                build_file: path.app_data_dir()?.join("build.json"),
                build_xml_file: path.app_data_dir()?.join("build.xml"),
                engine_dir: path.app_data_dir()?.join("pob-engine"),
                guide_file: path.app_data_dir()?.join("guide.json"),
                sheets_dir: path.app_data_dir()?.join("cheatsheets"),
                guide_progress_file: path.app_data_dir()?.join("guide_progress.json"),
                guidebook_file: path.app_data_dir()?.join("guidebook.json"),
                maps_file: path.app_data_dir()?.join("maps.json"),
                layout_file: path.app_data_dir()?.join("window_layout.json"),
                datapack_dir: path.app_data_dir()?.join("datapack"),
                cache_dir: path.app_cache_dir()?,
            };
            log::info!(
                "Runeglass {} khởi động; settings={:?} history={:?} cache={:?}",
                env!("CARGO_PKG_VERSION"),
                paths.settings_file,
                paths.history_file,
                paths.cache_dir
            );
            let settings: Settings = store::read_json(&paths.settings_file).unwrap_or_else(|| {
                log::warn!("không đọc được settings.json, dùng mặc định");
                Settings::default()
            });
            let history: Vec<HistoryEntry> =
                store::read_json(&paths.history_file).unwrap_or_default();
            let watchlist: Vec<watch::WatchItem> =
                store::read_json(&paths.watch_file).unwrap_or_default();
            let build: Option<runeglass_pob::Build> = store::read_json(&paths.build_file);
            let guide_plan: Option<runeglass_buildgen::Generated> =
                store::read_json(&paths.guide_file);
            let guide_visited: guide::Visited =
                store::read_json(&paths.guide_progress_file).unwrap_or_default();
            let guidebook: guide::SavedBook =
                store::read_json(&paths.guidebook_file).unwrap_or_default();
            let guide_follow = guide::read_follow(&paths.guide_file).unwrap_or_else(|| {
                guide::Follow::from_saved(guidebook.book.is_some(), guide_plan.is_some())
            });
            let map_runs: maps::Trackers = store::read_json(&paths.maps_file).unwrap_or_default();
            let layout: winpos::Layout = store::read_json(&paths.layout_file).unwrap_or_default();
            log::info!("settings: {:?}; lịch sử: {} mục", settings, history.len());
            let datapack_active = datapack::apply(&paths.datapack_dir);
            app.manage(AppState {
                paths,
                settings: Mutex::new(settings),
                history: Mutex::new(history),
                watch: Mutex::new(watchlist),
                stats: Mutex::new(HashMap::new()),
                limiter: Mutex::new(RateLimiter::new()),
                trade_wait_until: Mutex::new(None),
                stats_loading: Mutex::new(Default::default()),
                prices: Mutex::new(HashMap::new()),
                http,
                whispers: Mutex::new(Vec::new()),
                build: Mutex::new(build),
                perf: perf::PerfSampler::default(),
                levels: Mutex::new(HashMap::new()),
                engine: engine::EngineSlot::default(),
                guide: guide::GuideSlot {
                    follow: Mutex::new(guide_follow),
                    plan: Mutex::new(guide_plan),
                    visited: Mutex::new(guide_visited),
                    book: Mutex::new(guidebook),
                    ..Default::default()
                },
                maps: Mutex::new(map_runs),
                layout: Mutex::new(layout),
                last_item: Mutex::new(None),
                datapack: datapack::DataSlot {
                    active: datapack_active,
                    ..Default::default()
                },
            });

            // Tạo cửa sổ SAU khi đã có AppState: nếu để Tauri tạo sẵn từ cấu hình,
            // giao diện có thể gọi lệnh trước khi state sẵn sàng và nhận lỗi.
            // Hub và khung leveling tạo khi mở lần đầu (xem lazywin.rs).
            for cfg in app.config().app.windows.clone() {
                if lazywin::LAZY.contains(&cfg.label.as_str()) {
                    continue;
                }
                let w = tauri::WebviewWindowBuilder::from_config(app.handle(), &cfg)?.build()?;
                if w.label() != "main" {
                    lazywin::style_overlay(&w);
                }
            }
            if let Some(main) = app.get_webview_window("main") {
                let m = main.clone();
                main.on_window_event(move |e| {
                    if let tauri::WindowEvent::Resized(_) = e {
                        perf::set_low_memory(&m, m.is_minimized().unwrap_or(false));
                    }
                });
            }
            watch_game_focus(app.handle().clone());
            watch_client_logs(app.handle().clone());
            engine::reap_idle(app.handle().clone());
            lazywin::reap_hidden(app.handle().clone());
            datapack::check_on_start(app.handle().clone());
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            datapack::datapack_check,
            datapack::datapack_status,
            datapack::datapack_acts,
            hide_overlay,
            game_status,
            trade_wait,
            guide::guide_get,
            guide::guide_set,
            guide::guide_follow,
            guide::guide_show,
            guide::guide_move,
            winpos::window_drag,
            winpos::windows_reset,
            sheets::sheets_list,
            sheets::sheets_save_note,
            sheets::sheets_open_folder,
            guide::guide_tree,
            tree::tree_show,
            guide::guide_reset_route,
            guide::guide_quest_set,
            guide::guidebook_import,
            guide::guidebook_clear,
            guide::guidebook_pin,
            hub::hub_show,
            dock::dock_expand,
            dock::dock_action,
            hub::copy_text,
            maps::maps_get,
            maps::maps_clear,
            get_settings,
            set_settings,
            get_history,
            list_leagues,
            search_prices,
            get_ninja_price,
            log_ui,
            log_dir,
            watch_add,
            watch_remove,
            watch_ids,
            watch_list,
            currency_rates,
            build_stash_regex,
            item_icons,
            perf_stats,
            pob_import,
            filter_list,
            filter_dir,
            filter_build,
            filter_preset,
            filter_level_hint,
            pob_get,
            pob_clear,
            pob_engine_status,
            pob_engine_install,
            pob_engine_remove,
            character_view,
            character_calc,
            character_code,
            passive_tree,
            item_fit,
            equip_item,
            build_advise,
            build_wants,
            build_tweak_apply,
            build_tweak_undo,
            build_tweak_code,
            gear_trade,
            gear_price,
            gear_plan,
            buildgen_calc,
            buildgen_pob_code,
            planner_export,
            buildgen_classes,
            gem_icons,
            buildgen_skills,
            buildgen_generate,
            buildlab_list,
            buildlab_open,
            buildlab_build,
            buildlab_open_saved,
            buildgen_export,
            get_whispers,
            clear_whispers,
            client_log_detect,
            client_log_exists,
            update::update_check,
            update::update_install
        ])
        .run(tauri::generate_context!())
        .expect("error while running Runeglass");
}

#[cfg(test)]
mod key_tests {
    use super::*;

    #[test]
    fn vk_codes() {
        assert_eq!(code_to_vk(Code::KeyD), Some(0x44));
        assert_eq!(code_to_vk(Code::Digit1), Some(0x31));
        assert_eq!(code_to_vk(Code::F2), Some(0x71));
        assert_eq!(code_to_vk(Code::Space), None);
    }

    #[test]
    fn keys_must_not_clash() {
        let ok = Settings::default();
        assert!(check_keys(&ok).is_ok());
        let with = |hideout: &str, wiki: &str| Settings {
            hideout_key: hideout.into(),
            wiki_key: wiki.into(),
            ..Settings::default()
        };
        // Để trống = tắt.
        assert!(check_keys(&with("", " ")).is_ok());
        assert!(check_keys(&with("ctrl+d", "")).is_err());
        assert!(check_keys(&with("F5", "F5")).is_err());
        assert!(check_keys(&with("Ctrl+Alt+T", "")).is_err());
        assert!(check_keys(&with("F55", "")).is_err());
    }

    #[test]
    fn parse_keys() {
        assert_eq!(
            parse_key("Ctrl+D", DEFAULT_PRICE_KEY),
            Shortcut::new(Some(Modifiers::CONTROL), Code::KeyD)
        );
        assert_eq!(
            parse_key("ctrl+alt+d", DEFAULT_PINNED_KEY),
            Shortcut::new(Some(Modifiers::CONTROL | Modifiers::ALT), Code::KeyD)
        );
        assert_eq!(
            parse_key("F2", DEFAULT_PRICE_KEY),
            Shortcut::new(None, Code::F2)
        );
        // Sai thì về mặc định.
        assert_eq!(
            parse_key("Ctrl+???", DEFAULT_PRICE_KEY),
            Shortcut::new(Some(Modifiers::CONTROL), Code::KeyD)
        );
    }
}
