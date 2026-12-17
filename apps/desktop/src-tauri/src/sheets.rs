//! Cheat sheet của người chơi: ảnh và ghi chú chữ trong thư mục dữ liệu của app
//! (`cheatsheets`). Overlay trung tâm chỉ hiển thị; bấm một dòng chữ thì chép vào
//! clipboard để người chơi tự dán (Ctrl+V) vào game.

use crate::AppState;
use base64::Engine as _;
use serde::Serialize;
use std::path::{Path, PathBuf};
use tauri::{AppHandle, Emitter, State};
use tauri_plugin_opener::OpenerExt;

/// Ảnh lớn hơn mức này bị bỏ qua (overlay chỉ cần ảnh tra cứu nhỏ).
const MAX_IMAGE: u64 = 6 * 1024 * 1024;
const MAX_TEXT: u64 = 256 * 1024;
const MAX_FILES: usize = 40;

#[derive(Serialize)]
pub struct Sheet {
    /// Tên file (không kèm đuôi), dùng làm tiêu đề.
    pub name: String,
    pub file: String,
    /// "image" hoặc "text".
    pub kind: &'static str,
    /// Ảnh: data URL; chữ: nội dung file.
    pub data: String,
}

fn mime(ext: &str) -> Option<&'static str> {
    match ext {
        "png" => Some("image/png"),
        "jpg" | "jpeg" => Some("image/jpeg"),
        "webp" => Some("image/webp"),
        "gif" => Some("image/gif"),
        _ => None,
    }
}

fn read_sheet(path: &Path) -> Option<Sheet> {
    let ext = path.extension()?.to_str()?.to_ascii_lowercase();
    let name = path.file_stem()?.to_string_lossy().into_owned();
    let file = path.file_name()?.to_string_lossy().into_owned();
    let size = std::fs::metadata(path).ok()?.len();
    if let Some(m) = mime(&ext) {
        if size > MAX_IMAGE {
            return None;
        }
        let bytes = std::fs::read(path).ok()?;
        let b64 = base64::engine::general_purpose::STANDARD.encode(bytes);
        return Some(Sheet {
            name,
            file,
            kind: "image",
            data: format!("data:{m};base64,{b64}"),
        });
    }
    if matches!(ext.as_str(), "txt" | "md") && size <= MAX_TEXT {
        let data = std::fs::read_to_string(path).ok()?;
        return Some(Sheet {
            name,
            file,
            kind: "text",
            data,
        });
    }
    None
}

pub fn list(dir: &Path) -> Vec<Sheet> {
    let Ok(rd) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut paths: Vec<PathBuf> = rd
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.is_file())
        .collect();
    paths.sort_by_key(|p| p.file_name().map(|n| n.to_string_lossy().to_lowercase()));
    paths
        .iter()
        .filter_map(|p| read_sheet(p))
        .take(MAX_FILES)
        .collect()
}

/// Tên file an toàn cho ghi chú: bỏ ký tự cấm của Windows, không cho đi ra ngoài thư mục.
pub fn note_file_name(title: &str) -> Option<String> {
    let clean: String = title
        .chars()
        .filter(|c| {
            !matches!(c, '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*') && !c.is_control()
        })
        .collect();
    let clean = clean.trim().trim_matches('.').trim();
    if clean.is_empty() {
        return None;
    }
    let short: String = clean.chars().take(60).collect();
    Some(format!("{short}.txt"))
}

#[tauri::command]
pub fn sheets_list(state: State<'_, AppState>) -> Vec<Sheet> {
    list(&state.paths.sheets_dir)
}

/// Lưu (hoặc ghi đè) một ghi chú chữ, rồi báo cho overlay trung tâm tải lại.
#[tauri::command]
pub fn sheets_save_note(
    app: AppHandle,
    state: State<'_, AppState>,
    title: String,
    text: String,
) -> Result<String, String> {
    let file = note_file_name(&title).ok_or("tên ghi chú không hợp lệ")?;
    std::fs::create_dir_all(&state.paths.sheets_dir).map_err(|e| e.to_string())?;
    std::fs::write(state.paths.sheets_dir.join(&file), text).map_err(|e| e.to_string())?;
    let _ = app.emit("sheets-changed", ());
    Ok(file)
}

/// Mở thư mục cheat sheet trong Explorer để người chơi tự thêm ảnh/ghi chú.
#[tauri::command]
pub fn sheets_open_folder(app: AppHandle, state: State<'_, AppState>) -> Result<(), String> {
    std::fs::create_dir_all(&state.paths.sheets_dir).map_err(|e| e.to_string())?;
    app.opener()
        .open_path(state.paths.sheets_dir.to_string_lossy(), None::<&str>)
        .map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::note_file_name;

    #[test]
    fn note_names() {
        assert_eq!(
            note_file_name("Regex map").as_deref(),
            Some("Regex map.txt")
        );
        assert_eq!(note_file_name("../x").as_deref(), Some("x.txt"));
        assert_eq!(note_file_name("a:b*c?").as_deref(), Some("abc.txt"));
        assert_eq!(note_file_name("  .. "), None);
    }
}
