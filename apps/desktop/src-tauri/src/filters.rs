//! Loot filter: thêm khối tô sáng theo giá vào một bản SAO của filter người chơi chọn.
//! Chỉ đọc/ghi file .filter trong thư mục Documents\My Games\Path of Exile [2]
//! (nơi game đọc filter của người dùng), không đụng tới thư mục cài game.
//! File gốc giữ nguyên; bản mới tên "Runeglass - <tên gốc>".

use crate::{prices, AppState};
use runeglass_parser::Game;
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
        .filter(|n| n.to_lowercase().ends_with(".filter") && !n.starts_with(PREFIX))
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
    Ok(target.display().to_string())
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
}
