//! Danh sách base type lấy từ gói dữ liệu tĩnh (xem tools/datapack).
//! Gói được tạo ở CI từ bản xuất RePoE, nhúng vào binary lúc build.

use crate::Game;
use serde::Deserialize;
use std::sync::OnceLock;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DataPack {
    pub game_version: String,
    pub base_types: Vec<BaseType>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BaseType {
    pub name: String,
    pub item_class: String,
}

static POE1: OnceLock<DataPack> = OnceLock::new();
static POE2: OnceLock<DataPack> = OnceLock::new();
static OVERRIDE_POE1: OnceLock<String> = OnceLock::new();
static OVERRIDE_POE2: OnceLock<String> = OnceLock::new();

/// Dùng gói dữ liệu mới hơn (tải lúc chạy) thay cho bản nhúng. Gọi trước lần dùng đầu
/// tiên; JSON hỏng thì vẫn dùng bản nhúng.
pub fn set_override(game: Game, json: String) {
    let slot = match game {
        Game::Poe1 => &OVERRIDE_POE1,
        Game::Poe2 => &OVERRIDE_POE2,
    };
    let _ = slot.set(json);
}

fn load(over: &OnceLock<String>, bundled: &str) -> DataPack {
    over.get()
        .and_then(|s| serde_json::from_str(s).ok())
        .unwrap_or_else(|| serde_json::from_str(bundled).expect("gói dữ liệu nhúng hợp lệ"))
}

/// Gói dữ liệu của game.
pub fn data_pack(game: Game) -> Option<&'static DataPack> {
    match game {
        Game::Poe2 => {
            Some(POE2.get_or_init(|| load(&OVERRIDE_POE2, include_str!("../data/poe2.json"))))
        }
        Game::Poe1 => {
            Some(POE1.get_or_init(|| load(&OVERRIDE_POE1, include_str!("../data/poe1.json"))))
        }
    }
}

/// Tách base type khỏi tên item magic, ví dụ "Glowing Iron Ring of the Whale" -> "Iron Ring".
/// Chọn base dài nhất xuất hiện trọn từ trong tên.
pub fn magic_base(game: Game, name: &str) -> Option<&'static str> {
    data_pack(game)?
        .base_types
        .iter()
        .map(|b| b.name.as_str())
        .filter(|b| contains_words(name, b))
        .max_by_key(|b| b.len())
}

fn contains_words(haystack: &str, needle: &str) -> bool {
    haystack.match_indices(needle).any(|(i, _)| {
        let before = haystack[..i].chars().next_back();
        let after = haystack[i + needle.len()..].chars().next();
        before.is_none_or(|c| c == ' ') && after.is_none_or(|c| c == ' ')
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pack_loads() {
        for g in [Game::Poe1, Game::Poe2] {
            let p = data_pack(g).unwrap();
            assert!(p.base_types.len() > 1000);
            assert!(!p.game_version.is_empty());
        }
    }

    #[test]
    fn magic_names() {
        let g = Game::Poe2;
        assert_eq!(
            magic_base(g, "Glowing Iron Ring of the Whale"),
            Some("Iron Ring")
        );
        assert_eq!(magic_base(g, "Iron Ring"), Some("Iron Ring"));
        assert_eq!(
            magic_base(g, "Thawing Charm of the Brook"),
            Some("Thawing Charm")
        );
        assert_eq!(magic_base(g, "Nothing Here"), None);
        assert_eq!(
            magic_base(Game::Poe1, "Glowing Iron Ring of the Whale"),
            Some("Iron Ring")
        );
        assert_eq!(
            magic_base(Game::Poe1, "Seething Divine Life Flask of Staunching"),
            Some("Divine Life Flask")
        );
    }

    #[test]
    fn word_boundaries() {
        assert!(contains_words("Glowing Ruby of Fire", "Ruby"));
        assert!(!contains_words("Rubyish", "Ruby"));
    }
}
