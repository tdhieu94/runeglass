//! Gói dữ liệu game tải lúc chạy: base type, cây passive, gem, lộ trình act.
//!
//! Workflow datapack của repo lấy dữ liệu mới từ RePoE / GGG mỗi ngày và đưa vào nhánh
//! main. App tải các file đó từ GitHub (raw.githubusercontent.com, KHÔNG gọi máy chủ GGG)
//! khi mở, chỉ tải lại khi file đổi (ETag), lưu vào AppData\datapack. Lần mở app sau sẽ
//! dùng bản tải về thay cho bản nhúng; file hỏng hoặc khác định dạng thì vẫn dùng bản nhúng.

use crate::{store, AppState};
use runeglass_parser::Game;
use serde::Serialize;
use std::collections::BTreeMap;
use std::path::Path;
use tauri::{AppHandle, Emitter, Manager};

const RAW_BASE: &str = "https://raw.githubusercontent.com/tdhieu94/runeglass/main/";

/// (tên file trong AppData\datapack, đường dẫn trong repo).
const FILES: &[(&str, &str)] = &[
    ("poe1.json", "crates/parser/data/poe1.json"),
    ("poe2.json", "crates/parser/data/poe2.json"),
    ("poe2_graph.json", "crates/buildgen/data/poe2_graph.json"),
    ("poe2_gems.json", "crates/buildgen/data/poe2_gems.json"),
    ("poe2_lab.json", "crates/buildgen/data/poe2_lab.json"),
    (
        "codex_supports.json",
        "crates/buildgen/data/codex/supports.json",
    ),
    (
        "codex_version.json",
        "crates/buildgen/data/codex/version.json",
    ),
    (
        "poe2_item_art.json",
        "crates/buildgen/data/poe2_item_art.json",
    ),
    ("poe2_tree.json", "crates/pob/data/poe2_tree.json"),
    ("poe2_acts.json", "apps/desktop/src/data/poe2_acts.json"),
    (
        "buildscore_bench.json",
        "crates/buildscore/data/benchmarks.json",
    ),
    ("poe1_exchange.json", "crates/trade/data/poe1_exchange.json"),
    ("poe2_exchange.json", "crates/trade/data/poe2_exchange.json"),
    ("poe2_loot.json", "crates/trade/data/poe2_loot.json"),
    ("poe2_content.json", "crates/trade/data/poe2_content.json"),
];

const ETAGS: &str = "etags.json";

#[derive(Default, Serialize, serde::Deserialize)]
struct Etags {
    #[serde(default)]
    files: BTreeMap<String, String>,
    /// Lần kiểm tra gần nhất, giây Unix.
    #[serde(default)]
    checked: u64,
}

#[derive(Clone, Serialize)]
pub struct DataStatus {
    /// File đang dùng bản tải về (không phải bản nhúng).
    pub active: Vec<String>,
    /// File mới tải về, áp dụng khi mở lại app.
    pub pending: Vec<String>,
    pub checked: u64,
    pub error: Option<String>,
    /// Phiên bản dữ liệu game đang dùng, để người dùng so với bản vá của game.
    pub versions: Vec<DataVersion>,
}

#[derive(Clone, Serialize)]
pub struct DataVersion {
    /// poe2, poe1, gems, tree, acts, codex, loot, content, pob, neversink_poe2, neversink_poe1.
    pub key: String,
    pub version: String,
    /// Đang dùng bản tải về (true) hay bản đóng gói trong app (false).
    pub downloaded: bool,
    /// Bản mới đã tải, dùng khi mở lại app.
    pub next: Option<String>,
}

/// "gameVersion" hoặc "version" trong một file dữ liệu.
fn json_version(s: &str) -> Option<String> {
    let v: serde_json::Value = serde_json::from_str(s).ok()?;
    v.get("gameVersion")
        .or_else(|| v.get("version"))
        .and_then(|x| x.as_str())
        .map(str::to_string)
}

fn versions(state: &AppState) -> Vec<DataVersion> {
    let dir = &state.paths.datapack_dir;
    let active = &state.datapack.active;
    let pending = state.datapack.pending.lock().unwrap().clone();
    let acts_bundled = include_str!("../../src/data/poe2_acts.json");
    let acts = if active.iter().any(|n| n == "poe2_acts.json") {
        read(dir, "poe2_acts.json").and_then(|s| json_version(&s))
    } else {
        json_version(acts_bundled)
    };
    let rows: [(&str, &str, Option<String>); 8] = [
        (
            "poe2",
            "poe2.json",
            runeglass_parser::bases::data_pack(Game::Poe2).map(|d| d.game_version.clone()),
        ),
        (
            "poe1",
            "poe1.json",
            runeglass_parser::bases::data_pack(Game::Poe1).map(|d| d.game_version.clone()),
        ),
        (
            "gems",
            "poe2_gems.json",
            Some(runeglass_buildgen::data::gems().version.clone()),
        ),
        (
            "tree",
            "poe2_graph.json",
            Some(runeglass_buildgen::data::graph().version.clone()),
        ),
        ("acts", "poe2_acts.json", acts),
        (
            "codex",
            "codex_version.json",
            Some(runeglass_buildgen::codex::version().to_string()),
        ),
        (
            "loot",
            "poe2_loot.json",
            Some(
                runeglass_trade::loot::LootData::load(read(dir, "poe2_loot.json").as_deref())
                    .version,
            ),
        ),
        (
            "content",
            "poe2_content.json",
            Some(runeglass_trade::content::ContentGuide::load(content(state).as_deref()).version),
        ),
    ];
    let mut out: Vec<DataVersion> = rows
        .into_iter()
        .filter_map(|(key, file, version)| {
            let version = version?;
            let next = pending
                .iter()
                .any(|p| p == file)
                .then(|| read(dir, file).and_then(|s| json_version(&s)))
                .flatten()
                .filter(|n| *n != version);
            Some(DataVersion {
                key: key.into(),
                version,
                downloaded: active.iter().any(|n| n == file),
                next,
            })
        })
        .collect();
    if let Some(i) = runeglass_pobengine::install::installed(&state.paths.engine_dir) {
        out.push(DataVersion {
            key: "pob".into(),
            version: i.version,
            downloaded: true,
            next: None,
        });
    }
    for (game, key) in [("poe2", "neversink_poe2"), ("poe1", "neversink_poe1")] {
        let Ok(rd) = std::fs::read_dir(dir.join("filters").join(game)) else {
            continue;
        };
        let newest = rd
            .filter_map(|e| e.ok())
            .filter_map(|e| std::fs::read_to_string(e.path()).ok())
            .filter_map(|t| crate::filters::ns_version(&t).map(str::to_string))
            .max();
        if let Some(v) = newest {
            out.push(DataVersion {
                key: key.into(),
                version: v,
                downloaded: true,
                next: None,
            });
        }
    }
    out
}

fn read(dir: &Path, name: &str) -> Option<String> {
    let s = std::fs::read_to_string(dir.join(name)).ok()?;
    serde_json::from_str::<serde_json::Value>(&s).ok()?;
    Some(s)
}

/// Trang Kiếm tiền tải về; dùng ngay khi có, không đợi mở lại app.
pub fn content(state: &AppState) -> Option<String> {
    read(&state.paths.datapack_dir, "poe2_content.json")
}

/// Gọi lúc khởi động, trước khi dùng dữ liệu: nạp các file đã tải về.
/// Trả về tên các file đang dùng bản tải về.
pub fn apply(dir: &Path) -> Vec<String> {
    let mut active = Vec::new();
    let mut exchange = std::collections::HashMap::new();
    for (name, _) in FILES {
        let Some(json) = read(dir, name) else {
            continue;
        };
        match *name {
            "poe1.json" => runeglass_parser::bases::set_override(Game::Poe1, json),
            "poe2.json" => runeglass_parser::bases::set_override(Game::Poe2, json),
            "poe2_graph.json" => runeglass_buildgen::data::set_graph_override(json),
            "poe2_gems.json" => runeglass_buildgen::data::set_gems_override(json),
            "poe2_lab.json" => runeglass_buildgen::lab::set_catalog_override(json),
            "codex_supports.json" => runeglass_buildgen::codex::set_supports_override(json),
            "codex_version.json" => runeglass_buildgen::codex::set_version_override(json),
            "poe2_item_art.json" => runeglass_buildgen::art::set_item_art_override(json),
            "poe2_tree.json" => runeglass_pob::planner::set_tree_override(json),
            "buildscore_bench.json" => runeglass_buildscore::set_benchmarks_override(json),
            "poe1_exchange.json" => {
                exchange.insert(Game::Poe1, json);
            }
            "poe2_exchange.json" => {
                exchange.insert(Game::Poe2, json);
            }
            // Lộ trình act do giao diện đọc qua lệnh datapack_acts; poe2_loot.json đọc lúc tạo filter,
            // poe2_content.json đọc lúc mở trang Kiếm tiền.
            _ => {}
        }
        active.push(name.to_string());
    }
    runeglass_trade::exchange::set_names_override(exchange);
    if !active.is_empty() {
        log::info!("dùng gói dữ liệu tải về: {active:?}");
    }
    active
}

fn now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// Tải các file đã đổi trên GitHub. Trả về tên các file mới tải.
async fn fetch(http: &reqwest::Client, dir: &Path) -> Result<Vec<String>, String> {
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let etag_file = dir.join(ETAGS);
    let mut tags: Etags = store::read_json(&etag_file).unwrap_or_default();
    let mut changed = Vec::new();
    for (name, repo_path) in FILES {
        let mut req = http
            .get(format!("{RAW_BASE}{repo_path}"))
            .timeout(std::time::Duration::from_secs(60));
        if dir.join(name).exists() {
            if let Some(tag) = tags.files.get(*name) {
                req = req.header(reqwest::header::IF_NONE_MATCH, tag);
            }
        }
        let resp = req.send().await.map_err(|e| e.to_string())?;
        if resp.status() == reqwest::StatusCode::NOT_MODIFIED {
            continue;
        }
        if !resp.status().is_success() {
            return Err(format!("{name}: HTTP {}", resp.status()));
        }
        let tag = resp
            .headers()
            .get(reqwest::header::ETAG)
            .and_then(|v| v.to_str().ok())
            .map(str::to_string);
        let body = resp.text().await.map_err(|e| e.to_string())?;
        if serde_json::from_str::<serde_json::Value>(&body).is_err() {
            return Err(format!("{name}: JSON hỏng"));
        }
        let old = std::fs::read_to_string(dir.join(name)).ok();
        if old.as_deref() != Some(body.as_str()) {
            let tmp = dir.join(format!("{name}.tmp"));
            std::fs::write(&tmp, &body).map_err(|e| e.to_string())?;
            std::fs::rename(&tmp, dir.join(name)).map_err(|e| e.to_string())?;
            changed.push(name.to_string());
        }
        if let Some(tag) = tag {
            tags.files.insert(name.to_string(), tag);
        }
    }
    tags.checked = now();
    let _ = store::write_json(&etag_file, &tags);
    Ok(changed)
}

fn status(state: &AppState, error: Option<String>) -> DataStatus {
    let tags: Etags = store::read_json(&state.paths.datapack_dir.join(ETAGS)).unwrap_or_default();
    DataStatus {
        active: state.datapack.active.clone(),
        pending: state.datapack.pending.lock().unwrap().clone(),
        checked: tags.checked,
        error,
        versions: versions(state),
    }
}

#[derive(Default)]
pub struct DataSlot {
    pub active: Vec<String>,
    pub pending: std::sync::Mutex<Vec<String>>,
}

async fn check(app: &AppHandle) -> DataStatus {
    let state = app.state::<AppState>();
    let t = std::time::Instant::now();
    let r = fetch(&state.http, &state.paths.datapack_dir).await;
    log::info!("kiểm tra gói dữ liệu xong trong {:?}", t.elapsed());
    let error = match r {
        Ok(changed) => {
            if !changed.is_empty() {
                log::info!("đã tải dữ liệu game mới: {changed:?}");
                let mut p = state.datapack.pending.lock().unwrap();
                for c in changed {
                    if !p.contains(&c) {
                        p.push(c);
                    }
                }
            }
            None
        }
        Err(e) => {
            log::warn!("không tải được dữ liệu game mới: {e}");
            Some(e)
        }
    };
    let s = status(&state, error);
    let _ = app.emit_to("main", "datapack-status", &s);
    s
}

/// Kiểm tra lúc mở app (nếu người dùng không tắt): gói dữ liệu, engine PoB và filter.
pub fn check_on_start(app: AppHandle) {
    let enabled = app.state::<AppState>().settings.lock().unwrap().data_update;
    if !enabled {
        return;
    }
    crate::engine::update_on_start(app.clone());
    crate::filters::update_on_start(app.clone());
    tauri::async_runtime::spawn(async move {
        check(&app).await;
        // Sau khi tải xong, để filter dùng ngay dữ liệu mới, không đợi lần mở app sau.
        crate::filters::update_loot(&app).await;
    });
}

#[tauri::command]
pub async fn datapack_check(app: AppHandle) -> DataStatus {
    check(&app).await
}

// Các lệnh dưới đây là async để chạy ngoài luồng giao diện: đọc/parse dữ liệu (gem, cây
// passive) mất vài trăm ms trên máy chậm, chạy trên luồng chính sẽ làm cửa sổ đứng.
#[tauri::command]
pub async fn datapack_status(app: AppHandle) -> DataStatus {
    tauri::async_runtime::spawn_blocking(move || {
        let t = std::time::Instant::now();
        let s = status(&app.state::<AppState>(), None);
        log::info!("đọc phiên bản dữ liệu trong {:?}", t.elapsed());
        s
    })
    .await
    .unwrap_or_else(|e| DataStatus {
        active: Vec::new(),
        pending: Vec::new(),
        checked: 0,
        error: Some(e.to_string()),
        versions: Vec::new(),
    })
}

/// Lộ trình act tải về (nếu có), để giao diện dùng thay bản nhúng.
#[tauri::command]
pub async fn datapack_acts(app: AppHandle) -> Option<serde_json::Value> {
    let state = app.state::<AppState>();
    if !state.datapack.active.iter().any(|n| n == "poe2_acts.json") {
        return None;
    }
    let s = read(&state.paths.datapack_dir, "poe2_acts.json")?;
    serde_json::from_str(&s).ok()
}
