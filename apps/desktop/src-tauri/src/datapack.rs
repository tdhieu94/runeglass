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
use tauri::{AppHandle, Emitter, Manager, State};

const RAW_BASE: &str = "https://raw.githubusercontent.com/tdhieu94/runeglass/main/";

/// (tên file trong AppData\datapack, đường dẫn trong repo).
const FILES: &[(&str, &str)] = &[
    ("poe1.json", "crates/parser/data/poe1.json"),
    ("poe2.json", "crates/parser/data/poe2.json"),
    ("poe2_graph.json", "crates/buildgen/data/poe2_graph.json"),
    ("poe2_gems.json", "crates/buildgen/data/poe2_gems.json"),
    ("poe2_tree.json", "crates/pob/data/poe2_tree.json"),
    ("poe2_acts.json", "apps/desktop/src/data/poe2_acts.json"),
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
}

fn read(dir: &Path, name: &str) -> Option<String> {
    let s = std::fs::read_to_string(dir.join(name)).ok()?;
    serde_json::from_str::<serde_json::Value>(&s).ok()?;
    Some(s)
}

/// Gọi lúc khởi động, trước khi dùng dữ liệu: nạp các file đã tải về.
/// Trả về tên các file đang dùng bản tải về.
pub fn apply(dir: &Path) -> Vec<String> {
    let mut active = Vec::new();
    for (name, _) in FILES {
        let Some(json) = read(dir, name) else {
            continue;
        };
        match *name {
            "poe1.json" => runeglass_parser::bases::set_override(Game::Poe1, json),
            "poe2.json" => runeglass_parser::bases::set_override(Game::Poe2, json),
            "poe2_graph.json" => runeglass_buildgen::data::set_graph_override(json),
            "poe2_gems.json" => runeglass_buildgen::data::set_gems_override(json),
            "poe2_tree.json" => runeglass_pob::planner::set_tree_override(json),
            // Lộ trình act do giao diện đọc qua lệnh datapack_acts.
            _ => {}
        }
        active.push(name.to_string());
    }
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
    }
}

#[derive(Default)]
pub struct DataSlot {
    pub active: Vec<String>,
    pub pending: std::sync::Mutex<Vec<String>>,
}

async fn check(app: &AppHandle) -> DataStatus {
    let state = app.state::<AppState>();
    let r = fetch(&state.http, &state.paths.datapack_dir).await;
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
    });
}

#[tauri::command]
pub async fn datapack_check(app: AppHandle) -> DataStatus {
    check(&app).await
}

#[tauri::command]
pub fn datapack_status(state: State<'_, AppState>) -> DataStatus {
    status(&state, None)
}

/// Lộ trình act tải về (nếu có), để giao diện dùng thay bản nhúng.
#[tauri::command]
pub fn datapack_acts(state: State<'_, AppState>) -> Option<serde_json::Value> {
    if !state.datapack.active.iter().any(|n| n == "poe2_acts.json") {
        return None;
    }
    let s = read(&state.paths.datapack_dir, "poe2_acts.json")?;
    serde_json::from_str(&s).ok()
}
