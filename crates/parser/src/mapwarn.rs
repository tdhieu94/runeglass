//! Cảnh báo mod nguy hiểm trên map (PoE1) và waystone (PoE2).
//! Người chơi tự chọn danh sách cụm từ; so khớp không phân biệt hoa thường
//! với cả dòng gốc lẫn dạng mẫu (số thay bằng `#`).

use crate::{Game, ParsedItem};

/// Item có phải map/waystone để kiểm tra mod không.
pub fn is_map(item: &ParsedItem) -> bool {
    matches!(item.item_class.as_str(), "Maps" | "Waystones")
}

/// Danh sách mặc định, người chơi sửa được trong cửa sổ chính.
pub fn default_patterns(game: Game) -> Vec<String> {
    let list: &[&str] = match game {
        Game::Poe1 => &[
            "reflect",
            "cannot regenerate",
            "less recovery rate",
            "cannot leech",
            "maximum resistances",
        ],
        // Chữ trong game, bản 1.0.1 (https://poe2db.tw/us/Waystones):
        // "Players have #% less Recovery Rate of Life and Energy Shield", "-#% maximum Player Resistances".
        Game::Poe2 => &["less recovery rate", "maximum player resistances"],
    };
    list.iter().map(|s| s.to_string()).collect()
}

/// Danh sách đã lưu từ bản cũ có cụm từ PoE2 không khớp mod nào. Chưa sửa gì thì dùng mặc định mới;
/// đã sửa thì chỉ đổi cụm từ sai, giữ nguyên phần còn lại.
pub fn repair_poe2(saved: &mut Vec<String>) {
    const WRONG: &str = "maximum resistances";
    if saved.as_slice() == ["less recovery rate", WRONG, "cannot regenerate"] {
        *saved = default_patterns(Game::Poe2);
    }
    for p in saved
        .iter_mut()
        .filter(|p| p.trim().eq_ignore_ascii_case(WRONG))
    {
        *p = "maximum player resistances".into();
    }
}

/// Vị trí (trong `item.mods`) các mod khớp một trong các cụm từ.
pub fn danger_indexes(item: &ParsedItem, patterns: &[String]) -> Vec<usize> {
    if !is_map(item) {
        return Vec::new();
    }
    let pats: Vec<String> = patterns
        .iter()
        .map(|p| p.trim().to_lowercase())
        .filter(|p| !p.is_empty())
        .collect();
    item.mods
        .iter()
        .enumerate()
        .filter(|(_, m)| {
            let text = m.text.to_lowercase();
            let tpl = m.template.to_lowercase();
            pats.iter().any(|p| text.contains(p) || tpl.contains(p))
        })
        .map(|(i, _)| i)
        .collect()
}
