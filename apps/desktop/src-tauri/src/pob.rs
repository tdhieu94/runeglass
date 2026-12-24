//! Import build từ Path of Building. Chỉ chạy khi người dùng bấm Import:
//! giải mã mã chia sẻ, hoặc tải mã thô từ link pobb.in / pastebin / poe.ninja.
//! Không gọi tới máy chủ GGG, không tương tác với game.

use crate::{store, AppState};
use runeglass_pob::Build;
use std::time::Duration;

pub async fn import(state: &AppState, input: &str) -> Result<Build, String> {
    let input = input.trim();
    let code = match runeglass_pob::raw_url(input) {
        Some(url) => {
            log::info!("tải mã PoB từ {url}");
            let resp = state
                .http
                .get(&url)
                .timeout(Duration::from_secs(15))
                .send()
                .await
                .map_err(|e| format!("không tải được link: {e}"))?;
            if !resp.status().is_success() {
                return Err(format!("link trả về {}", resp.status()));
            }
            resp.text().await.map_err(|e| e.to_string())?
        }
        None if input.starts_with("http") => {
            return Err("chỉ hỗ trợ link pobb.in, pastebin.com và poe.ninja/pob".into())
        }
        None => input.to_string(),
    };
    let xml = runeglass_pob::decode_xml(&code).map_err(|e| e.to_string())?;
    let build = runeglass_pob::parse_xml(&xml).map_err(|e| e.to_string())?;
    let _ = store::write_json(&state.paths.build_file, &build);
    // Giữ XML gốc để PoB chạy ngầm tính chỉ số (nếu người dùng đã cài engine).
    let _ = std::fs::write(&state.paths.build_xml_file, &xml);
    *state.build.lock().unwrap() = Some(build.clone());
    crate::engine::forget_build(state);
    Ok(build)
}

/// XML của build đang lưu.
pub fn saved_xml(state: &AppState) -> Result<String, String> {
    std::fs::read_to_string(&state.paths.build_xml_file)
        .map_err(|_| "chưa import build (hoặc cần import lại)".to_string())
}

/// Dữ liệu trang nhân vật: đồ kèm ảnh, chỉ số PoB đã lưu, node đã cộng.
#[derive(serde::Serialize)]
pub struct CharacterView {
    #[serde(flatten)]
    pub character: runeglass_pob::character::Character,
    /// Lúc build được import hoặc sửa lần cuối (giây Unix).
    pub updated: Option<u64>,
}

pub fn character_view(state: &AppState) -> Result<CharacterView, String> {
    let xml = saved_xml(state)?;
    let mut character = runeglass_pob::character::parse(&xml).map_err(|e| e.to_string())?;
    let poe2 = state
        .build
        .lock()
        .unwrap()
        .as_ref()
        .is_some_and(|b| b.game == runeglass_pob::PobGame::Poe2);
    if poe2 {
        for i in &mut character.items {
            i.icon = runeglass_buildgen::art::item_icon(&i.rarity, &i.name, &i.base_type);
        }
    }
    let updated = std::fs::metadata(&state.paths.build_xml_file)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|d| d.as_secs());
    Ok(CharacterView { character, updated })
}

/// Kết quả ghi file Build Planner.
#[derive(Debug, serde::Serialize)]
pub struct PlannerResult {
    pub dir: String,
    pub files: Vec<String>,
    pub missing_nodes: usize,
    pub missing_gems: usize,
}

/// Ghi build đang import thành file `.build` trong `Documents\My Games\Path of Exile 2\BuildPlanner`,
/// thư mục mà Build Planner chính thức của PoE2 đọc. Chỉ ghi file; game chỉ hiển thị,
/// người chơi tự cộng điểm và gắn gem.
/// `spec`: vị trí cây passive; `None` = xuất mọi cây, mỗi cây một file.
pub fn planner_export(
    app: &tauri::AppHandle,
    state: &AppState,
    name: &str,
    spec: Option<usize>,
) -> Result<PlannerResult, String> {
    use runeglass_pob::planner;
    let build = state
        .build
        .lock()
        .unwrap()
        .clone()
        .ok_or("chưa import build")?;
    if build.game != runeglass_pob::PobGame::Poe2 {
        return Err(planner::PlannerError::NotPoe2.to_string());
    }
    if build.specs.is_empty() {
        return Err(planner::PlannerError::NoTree.to_string());
    }
    let name = name.trim();
    let name = if name.is_empty() { "Build" } else { name };
    let dir = crate::filters::filter_dir(app, runeglass_parser::Game::Poe2)?.join("BuildPlanner");
    std::fs::create_dir_all(&dir)
        .map_err(|e| format!("không tạo được thư mục BuildPlanner: {e}"))?;

    let indexes: Vec<usize> = match spec {
        Some(i) => vec![i],
        None => (0..build.specs.len()).collect(),
    };
    let mut result = PlannerResult {
        dir: dir.display().to_string(),
        files: Vec::new(),
        missing_nodes: 0,
        missing_gems: 0,
    };
    for i in indexes {
        let full = if spec.is_none() && build.specs.len() > 1 {
            let title = build.specs[i]
                .title
                .clone()
                .unwrap_or_else(|| format!("{}", i + 1));
            format!("{name} - {title}")
        } else {
            name.to_string()
        };
        let e = planner::export(&build, i, &full).map_err(|e| e.to_string())?;
        result.missing_nodes += e.missing_nodes;
        result.missing_gems = result.missing_gems.max(e.missing_gems);
        result.files.push(write_planner(&dir, &full, &e.build)?);
    }
    Ok(result)
}

/// Thư mục Build Planner của PoE2 (tạo nếu chưa có).
pub fn planner_dir(app: &tauri::AppHandle) -> Result<std::path::PathBuf, String> {
    let dir = crate::filters::filter_dir(app, runeglass_parser::Game::Poe2)?.join("BuildPlanner");
    std::fs::create_dir_all(&dir)
        .map_err(|e| format!("không tạo được thư mục BuildPlanner: {e}"))?;
    Ok(dir)
}

/// Ghi `Runeglass - <tên>.build`, trả về tên file.
pub fn write_planner(
    dir: &std::path::Path,
    name: &str,
    build: &runeglass_pob::planner::PlannerBuild,
) -> Result<String, String> {
    let file = runeglass_pob::planner::file_name(&format!("Runeglass - {name}"));
    let json = serde_json::to_string_pretty(build).map_err(|e| e.to_string())?;
    std::fs::write(dir.join(&file), json).map_err(|e| format!("không ghi được {file}: {e}"))?;
    log::info!("đã ghi Build Planner {file}");
    Ok(file)
}
