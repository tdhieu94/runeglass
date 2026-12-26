//! Loot filter: thêm khối tô sáng theo giá vào một bản SAO của filter người chơi chọn.
//! Chỉ đọc/ghi file .filter trong thư mục Documents\My Games\Path of Exile [2]
//! (nơi game đọc filter của người dùng), không đụng tới thư mục cài game.
//! File gốc giữ nguyên; bản mới tên "Runeglass - <tên gốc>".
//!
//! Tự cập nhật theo bản vá: nếu filter gốc là bản NeverSink chuẩn (tên và STYLE đúng như
//! trên GitHub của NeverSink), app tải bản mới nhất từ GitHub vào AppData (KHÔNG ghi đè
//! file của người dùng) và dùng nó làm nguồn. Mỗi lần mở app, bản Runeglass được tạo lại
//! với lựa chọn lần trước, giá mới và NeverSink mới.
//!
//! Filter riêng của Runeglass (`Runeglass.filter`, chỉ PoE2, dựng bằng `runeglass_trade::loot`)
//! không cần filter gốc: tạo lại mỗi lần mở app, sau khi đã tải dữ liệu game mới.

use crate::{prices, AppState};
use runeglass_parser::Game;
use runeglass_trade::filter::Stage;
use runeglass_trade::loot;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::PathBuf;
use tauri::{AppHandle, Manager};

const PREFIX: &str = "Runeglass - ";

pub fn filter_dir(app: &AppHandle, game: Game) -> Result<PathBuf, String> {
    let docs = app.path().document_dir().map_err(|e| e.to_string())?;
    let folder = match game {
        Game::Poe1 => "Path of Exile",
        Game::Poe2 => "Path of Exile 2",
    };
    Ok(docs.join("My Games").join(folder))
}

/// Các filter có sẵn (bỏ qua bản do Runeglass tạo).
pub fn list(app: &AppHandle, game: Game) -> Result<Vec<String>, String> {
    let dir = filter_dir(app, game)?;
    let Ok(rd) = std::fs::read_dir(&dir) else {
        return Ok(Vec::new());
    };
    let mut names: Vec<String> = rd
        .filter_map(|e| e.ok())
        .filter_map(|e| e.file_name().into_string().ok())
        .filter(|n| {
            n.to_lowercase().ends_with(".filter") && !n.starts_with(PREFIX) && n != loot::FILE_NAME
        })
        .collect();
    names.sort_by_key(|n| n.to_lowercase());
    Ok(names)
}

/// Tên file hợp lệ: chỉ là tên (không có đường dẫn), đuôi .filter.
fn safe_name(name: &str) -> bool {
    !name.is_empty()
        && !name.contains(['/', '\\', ':'])
        && !name.contains("..")
        && name.to_lowercase().ends_with(".filter")
}

/// Lựa chọn tạo filter gần nhất theo game (filter_last.json), để tự tạo lại khi mở app.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LastBuild {
    pub source: String,
    pub min: f64,
    pub high: f64,
}

#[derive(Default, Serialize, Deserialize)]
struct LastFile {
    #[serde(default)]
    games: BTreeMap<String, LastBuild>,
    /// Độ gắt từng giai đoạn của filter riêng; None khi chưa tạo lần nào.
    #[serde(default)]
    loot: Option<loot::Levels>,
}

fn game_key(game: Game) -> &'static str {
    match game {
        Game::Poe1 => "poe1",
        Game::Poe2 => "poe2",
    }
}

fn last_file(state: &AppState) -> PathBuf {
    state.paths.datapack_dir.join("filter_last.json")
}

pub fn last_build(state: &AppState, game: Game) -> Option<LastBuild> {
    let f: LastFile = crate::store::read_json(&last_file(state))?;
    f.games.get(game_key(game)).cloned()
}

fn save_last(state: &AppState, game: Game, last: LastBuild) {
    let path = last_file(state);
    let mut f: LastFile = crate::store::read_json(&path).unwrap_or_default();
    f.games.insert(game_key(game).into(), last);
    let _ = crate::store::write_json(&path, &f);
}

/// "# VERSION:  1.0.1a" trong phần đầu filter NeverSink.
pub fn ns_version(text: &str) -> Option<&str> {
    text.lines()
        .take(20)
        .find_map(|l| l.strip_prefix("# VERSION:"))
        .map(str::trim)
}

fn ns_style(text: &str) -> Option<&str> {
    text.lines()
        .take(20)
        .find_map(|l| l.strip_prefix("# STYLE:"))
        .map(str::trim)
}

fn ns_repo(game: Game) -> &'static str {
    match game {
        Game::Poe1 => "NeverSinkDev/NeverSink-Filter",
        Game::Poe2 => "NeverSinkDev/NeverSink-Filter-for-PoE2",
    }
}

/// Đường dẫn trong repo NeverSink của một file filter chuẩn, ví dụ
/// "NeverSink's filter 2 - 1-REGULAR (darkmode) .filter" -> "(STYLE) DARKMODE/…".
pub fn ns_repo_path(game: Game, name: &str) -> Option<String> {
    let prefix = match game {
        Game::Poe1 => "NeverSink's filter - ",
        Game::Poe2 => "NeverSink's filter 2 - ",
    };
    let rest = name.strip_prefix(prefix)?.strip_suffix(".filter")?;
    if rest.is_empty() || !safe_name(name) {
        return None;
    }
    match rest.rfind(" (") {
        Some(i) => {
            let style = rest[i + 2..].trim_end().strip_suffix(')')?;
            if style.is_empty() || !style.chars().all(|c| c.is_ascii_alphanumeric()) {
                return None;
            }
            Some(format!("(STYLE) {}/{name}", style.to_ascii_uppercase()))
        }
        None => Some(name.to_string()),
    }
}

/// Filter gốc có phải bản NeverSink chuẩn (chưa tuỳ biến qua FilterBlade) không.
fn is_stock(game: Game, name: &str, text: &str) -> bool {
    let Some(path) = ns_repo_path(game, name) else {
        return false;
    };
    let style = ns_style(text).unwrap_or("");
    let expected = if path.starts_with("(STYLE) ") {
        path[8..path.find('/').unwrap_or(8)].to_string()
    } else {
        "DEFAULT".to_string()
    };
    ns_version(text).is_some() && style.eq_ignore_ascii_case(&expected)
}

fn stock_cache(state: &AppState, game: Game, name: &str) -> PathBuf {
    state
        .paths
        .datapack_dir
        .join("filters")
        .join(game_key(game))
        .join(name)
}

/// Tải bản NeverSink mới nhất của filter `name` về AppData. Trả về phiên bản đã tải.
async fn refresh_stock(state: &AppState, game: Game, name: &str) -> Result<String, String> {
    let repo_path = ns_repo_path(game, name).ok_or("không phải filter NeverSink chuẩn")?;
    let url = format!(
        "https://raw.githubusercontent.com/{}/main/{}",
        ns_repo(game),
        repo_path
            .split('/')
            .map(|p| p
                .replace(' ', "%20")
                .replace('\'', "%27")
                .replace('(', "%28")
                .replace(')', "%29"))
            .collect::<Vec<_>>()
            .join("/")
    );
    let resp = state
        .http
        .get(&url)
        .timeout(std::time::Duration::from_secs(60))
        .send()
        .await
        .map_err(|e| e.to_string())?;
    if !resp.status().is_success() {
        return Err(format!("HTTP {}", resp.status()));
    }
    let text = resp.text().await.map_err(|e| e.to_string())?;
    let version = ns_version(&text).ok_or("file tải về không phải filter NeverSink")?;
    let path = stock_cache(state, game, name);
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    std::fs::write(&path, &text).map_err(|e| e.to_string())?;
    Ok(version.to_string())
}

/// Nội dung nguồn để tạo filter: bản NeverSink mới hơn trong AppData nếu filter gốc là
/// bản chuẩn và đã cũ, không thì chính file gốc.
fn source_text(state: &AppState, game: Game, name: &str, original: String) -> String {
    if !is_stock(game, name, &original) {
        return original;
    }
    let Ok(cached) = std::fs::read_to_string(stock_cache(state, game, name)) else {
        return original;
    };
    match (ns_version(&original), ns_version(&cached)) {
        (Some(a), Some(b)) if a != b => {
            log::info!("dùng NeverSink {b} mới tải thay cho bản {a} trong Documents");
            cached
        }
        _ => original,
    }
}

#[derive(Clone, Serialize)]
pub struct AutoBuilt {
    pub game: Game,
    pub path: String,
    /// Phiên bản NeverSink dùng làm nguồn (nếu là NeverSink).
    pub version: Option<String>,
}

/// Lúc mở app: tải NeverSink mới (nếu filter gốc là bản chuẩn) rồi tạo lại bản Runeglass
/// với lựa chọn lần trước và giá mới. Chỉ ghi file .filter, không đụng tới game.
pub fn update_on_start(app: AppHandle) {
    tauri::async_runtime::spawn(async move {
        let state = app.state::<AppState>();
        for game in [Game::Poe2, Game::Poe1] {
            let Some(last) = last_build(&state, game) else {
                continue;
            };
            if ns_repo_path(game, &last.source).is_some() {
                match refresh_stock(&state, game, &last.source).await {
                    Ok(v) => log::info!("NeverSink mới nhất cho {}: {v}", last.source),
                    Err(e) => log::warn!("không tải được NeverSink mới: {e}"),
                }
            }
            match build(&app, &state, game, &last.source, last.min, last.high).await {
                Ok(path) => {
                    let version = std::fs::read_to_string(&path)
                        .ok()
                        .and_then(|t| ns_version(&t).map(str::to_string));
                    let _ = tauri::Emitter::emit_to(
                        &app,
                        "main",
                        "filter-auto-built",
                        AutoBuilt {
                            game,
                            path,
                            version,
                        },
                    );
                }
                Err(e) => log::warn!("không tự tạo lại filter {}: {e}", last.source),
            }
        }
    });
}

pub async fn build(
    app: &AppHandle,
    state: &AppState,
    game: Game,
    source: &str,
    min: f64,
    high: f64,
) -> Result<String, String> {
    if !safe_name(source) || source.starts_with(PREFIX) {
        return Err("tên filter không hợp lệ".into());
    }
    if !(min > 0.0 && high >= min) {
        return Err("ngưỡng không hợp lệ: cần 0 < tối thiểu ≤ rất đắt".into());
    }
    let table = prices::table_for(state, game)
        .await
        .map_err(|e| e.to_string())?
        .ok_or("cần cấu hình backend giá trước")?;
    let dir = filter_dir(app, game)?;
    let original = std::fs::read_to_string(dir.join(source))
        .map_err(|e| format!("không đọc được filter: {e}"))?;
    let original = source_text(state, game, source, original);
    let original = match game {
        Game::Poe2 => {
            let (text, n) = runeglass_trade::filter::fix_poe2_classes(&original);
            if n > 0 {
                log::info!("đã sửa {n} dòng Class \"Shields\" cũ cho PoE2 1.0");
            }
            text
        }
        Game::Poe1 => original,
    };
    let blocks = runeglass_trade::filter::price_blocks(&table, min, high);
    let out = runeglass_trade::filter::with_price_blocks(&original, &blocks);
    let target = dir.join(format!("{PREFIX}{source}"));
    std::fs::write(&target, out).map_err(|e| format!("không ghi được filter: {e}"))?;
    log::info!("đã tạo filter {:?}", target);
    save_last(
        state,
        game,
        LastBuild {
            source: source.to_string(),
            min,
            high,
        },
    );
    Ok(target.display().to_string())
}

/// Dòng đầu file do Runeglass tạo; file trùng tên mà không có dòng này là của người chơi.
const LOOT_HEAD: &str = "# ==== Runeglass";

#[derive(Serialize)]
pub struct StageAreas {
    stage: Stage,
    from: u32,
    to: u32,
}

#[derive(Serialize)]
pub struct LootView {
    /// Lựa chọn lần trước; None khi chưa tạo lần nào.
    levels: Option<loot::Levels>,
    stages: Vec<StageAreas>,
    legend: Vec<loot::Legend>,
}

pub fn loot_view(state: &AppState) -> LootView {
    let last: LastFile = crate::store::read_json(&last_file(state)).unwrap_or_default();
    let stages = Stage::ALL.into_iter().map(|stage| {
        let (from, to) = stage.poe2_areas();
        StageAreas { stage, from, to }
    });
    LootView {
        levels: last.loot,
        stages: stages.collect(),
        legend: loot::legend(),
    }
}

#[derive(Clone, Serialize)]
pub struct LootBuilt {
    pub path: String,
    /// Phiên bản dữ liệu game đã dùng.
    pub version: String,
    /// League và giờ của bảng giá; None khi league không có Currency Exchange hoặc mất mạng.
    pub league: Option<String>,
    pub updated_at: Option<String>,
}

/// Tạo `Runeglass.filter`. `need_prices`: không có mạng thì báo lỗi thay vì ghi đè
/// bản có giá bằng bản không giá (dùng khi tự cập nhật).
pub async fn build_loot(
    app: &AppHandle,
    state: &AppState,
    levels: loot::Levels,
    need_prices: bool,
) -> Result<LootBuilt, String> {
    let table = match prices::exchange_for(state, Game::Poe2).await {
        Ok(t) => t,
        Err(e) if need_prices => return Err(e.to_string()),
        Err(e) => {
            log::warn!("tạo loot filter không có giá: {e}");
            None
        }
    };
    // Giá unique chỉ là phần thêm: chưa cấu hình backend thì unique hiện như nhau.
    let uniques = prices::table_for(state, Game::Poe2)
        .await
        .unwrap_or_default();
    let downloaded = std::fs::read_to_string(state.paths.datapack_dir.join("poe2_loot.json")).ok();
    let data = loot::LootData::load(downloaded.as_deref());
    let text = loot::build(&data, table.as_deref(), uniques.as_deref(), levels);

    let dir = filter_dir(app, Game::Poe2)?;
    std::fs::create_dir_all(&dir).map_err(|e| format!("không tạo được thư mục filter: {e}"))?;
    let target = dir.join(loot::FILE_NAME);
    if std::fs::read_to_string(&target).is_ok_and(|t| !t.starts_with(LOOT_HEAD)) {
        return Err(format!(
            "{} đã có sẵn và không phải do Runeglass tạo; hãy đổi tên file đó trước",
            target.display()
        ));
    }
    std::fs::write(&target, text).map_err(|e| format!("không ghi được filter: {e}"))?;
    log::info!("đã tạo loot filter {target:?} từ dữ liệu {}", data.version);

    let path = last_file(state);
    let mut last: LastFile = crate::store::read_json(&path).unwrap_or_default();
    last.loot = Some(levels);
    let _ = crate::store::write_json(&path, &last);
    Ok(LootBuilt {
        path: target.display().to_string(),
        version: data.version,
        league: table.as_ref().map(|t| t.league.clone()),
        updated_at: table.as_ref().map(|t| t.updated_at.clone()),
    })
}

/// Tạo lại filter riêng với giá và dữ liệu game mới, nếu người chơi đã từng tạo.
pub async fn update_loot(app: &AppHandle) {
    let state = app.state::<AppState>();
    let last: LastFile = crate::store::read_json(&last_file(&state)).unwrap_or_default();
    let Some(levels) = last.loot else {
        return;
    };
    match build_loot(app, &state, levels, true).await {
        Ok(built) => {
            let _ = tauri::Emitter::emit_to(app, "main", "loot-built", built);
        }
        Err(e) => log::warn!("không tự tạo lại loot filter: {e}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names() {
        assert!(safe_name("NeverSink's filter - 3-STRICT.filter"));
        assert!(!safe_name("..\\x.filter"));
        assert!(!safe_name("C:\\a.filter"));
        assert!(!safe_name("a.txt"));
    }

    #[test]
    fn neversink_paths() {
        assert_eq!(
            ns_repo_path(Game::Poe2, "NeverSink's filter 2 - 1-REGULAR.filter").as_deref(),
            Some("NeverSink's filter 2 - 1-REGULAR.filter")
        );
        assert_eq!(
            ns_repo_path(
                Game::Poe2,
                "NeverSink's filter 2 - 1-REGULAR (darkmode) .filter"
            )
            .as_deref(),
            Some("(STYLE) DARKMODE/NeverSink's filter 2 - 1-REGULAR (darkmode) .filter")
        );
        assert_eq!(
            ns_repo_path(Game::Poe1, "NeverSink's filter 2 - 1-REGULAR.filter"),
            None
        );
        assert_eq!(ns_repo_path(Game::Poe2, "My filter.filter"), None);
        let head = "#===\n# VERSION:  1.0.1a\n# TYPE:     1-REGULAR\n# STYLE:    DEFAULT\n";
        assert_eq!(ns_version(head), Some("1.0.1a"));
        assert!(is_stock(
            Game::Poe2,
            "NeverSink's filter 2 - 1-REGULAR.filter",
            head
        ));
        let custom = head.replace("DEFAULT", "CUSTOM");
        assert!(!is_stock(
            Game::Poe2,
            "NeverSink's filter 2 - 1-REGULAR.filter",
            &custom
        ));
    }
}
