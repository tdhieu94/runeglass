//! Ảnh item từ máy chủ ảnh chính thức của GGG (web.poecdn.com).
//!
//! Với PoE2, đường dẫn ảnh trên CDN có chữ ký, không tự dựng được; chỉ lấy từ API chính thức:
//! `data/static` của trade (currency, rune, omen, essence, fragment, waystone…) và kết quả tìm kiếm.
//! Repo không chứa ảnh nào; app tải khi hiển thị và WebView tự cache.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Máy chủ ảnh chính thức của GGG (cũng là host duy nhất CSP của app cho phép tải ảnh).
pub const CDN: &str = "https://web.poecdn.com";

/// Chỉ nhận ảnh trên CDN của GGG; đường dẫn tương đối thì ghép với CDN.
pub fn absolute(image: &str) -> Option<String> {
    let image = image.trim();
    if image.starts_with("https://web.poecdn.com/") {
        Some(image.to_string())
    } else if image.starts_with('/') && !image.starts_with("//") {
        Some(format!("{CDN}{image}"))
    } else {
        None
    }
}

/// Ảnh theo id (như `exalted`, dùng trong giá trade) và theo tên (chữ thường).
#[derive(Debug, Clone, Default, Serialize)]
pub struct IconIndex {
    pub ids: HashMap<String, String>,
    pub names: HashMap<String, String>,
}

#[derive(Deserialize)]
struct StaticFile {
    result: Vec<StaticGroup>,
}

#[derive(Deserialize)]
struct StaticGroup {
    #[serde(default)]
    entries: Vec<StaticEntry>,
}

#[derive(Deserialize)]
struct StaticEntry {
    id: String,
    #[serde(default)]
    text: String,
    #[serde(default)]
    image: Option<String>,
}

impl IconIndex {
    /// Đọc JSON `data/static` của trade.
    pub fn from_static_json(json: &str) -> Result<IconIndex, serde_json::Error> {
        let f: StaticFile = serde_json::from_str(json)?;
        let mut idx = IconIndex::default();
        for e in f.result.into_iter().flat_map(|g| g.entries) {
            let Some(url) = e.image.as_deref().and_then(absolute) else {
                continue;
            };
            if !e.text.is_empty() {
                idx.names
                    .entry(e.text.to_lowercase())
                    .or_insert_with(|| url.clone());
            }
            idx.ids.entry(e.id).or_insert(url);
        }
        Ok(idx)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_static_and_rejects_other_hosts() {
        let json = r#"{"result":[
            {"id":"Currency","label":"Currency","entries":[
                {"id":"exalted","text":"Exalted Orb","image":"/gen/image/WzI1/abc/CurrencyAddModToRare.png"},
                {"id":"divine","text":"Divine Orb","image":"https://web.poecdn.com/gen/image/X/def/CurrencyModValues.png"},
                {"id":"evil","text":"Evil","image":"https://evil.example/x.png"},
                {"id":"noimg","text":"No image"}
            ]},
            {"id":"Runes","label":"Runes","entries":[
                {"id":"iron-rune","text":"Iron Rune","image":"/gen/image/R/1/IronRune.png"}
            ]}
        ]}"#;
        let idx = IconIndex::from_static_json(json).unwrap();
        assert_eq!(
            idx.ids["exalted"],
            "https://web.poecdn.com/gen/image/WzI1/abc/CurrencyAddModToRare.png"
        );
        assert_eq!(
            idx.names["divine orb"],
            "https://web.poecdn.com/gen/image/X/def/CurrencyModValues.png"
        );
        assert_eq!(
            idx.names["iron rune"],
            "https://web.poecdn.com/gen/image/R/1/IronRune.png"
        );
        assert!(!idx.ids.contains_key("evil"));
        assert!(!idx.ids.contains_key("noimg"));
        assert_eq!(absolute("//evil.example/x.png"), None);
    }
}
