//! Phần không có mạng của client trade: dựng truy vấn tìm kiếm và giới hạn tốc độ
//! theo header `X-Rate-Limit-*` mà GGG trả về. Lớp HTTP nằm trong app desktop.

mod ninja;
mod query;
mod ratelimit;
mod stats;

pub mod content;
pub mod exchange;
pub mod filter;
pub mod icons;
pub mod loot;
pub mod shopping;
pub mod worth;
pub use ninja::{unit_name, PriceEntry, PriceRef, PriceTable, RateBoard, RateRow};
pub use query::{build_search, default_filters, price_tries, relax, StatFilter};
pub use ratelimit::{RateLimiter, RuleWindow};
pub use stats::StatIndex;

use runeglass_parser::Game;

/// Trạng thái món đang bán: "Instant Buyout", mua được ngay. Bỏ "online" (chỉ gồm người bán gặp trực tiếp) vì nó
/// sót mọi món bán ngay, và gồm cả giá nhử mà người bán không trả lời.
pub const STATUS: &str = "securable";

pub const BASE_URL: &str = "https://www.pathofexile.com";

/// Trang trade để người chơi mở kết quả. PoE2 có trang riêng (cần đăng nhập); API vẫn ở `BASE_URL`.
pub fn site_url(game: Game, league: &str, query_id: &str) -> String {
    let league = encode(league);
    match game {
        Game::Poe1 => format!("{BASE_URL}/trade/search/{league}/{query_id}"),
        Game::Poe2 => {
            format!("https://pathofexile2.com/trade/search/poe2/{league}/{query_id}")
        }
    }
}

/// Endpoint tìm kiếm theo game: PoE1 dùng `/api/trade`, PoE2 dùng `/api/trade2`.
pub fn search_url(game: Game, league: &str) -> String {
    match game {
        Game::Poe1 => format!("{BASE_URL}/api/trade/search/{}", encode(league)),
        Game::Poe2 => format!("{BASE_URL}/api/trade2/search/poe2/{}", encode(league)),
    }
}

/// Lấy chi tiết tối đa 10 kết quả mỗi lần.
pub fn fetch_url(game: Game, ids: &[String], query_id: &str) -> String {
    let api = match game {
        Game::Poe1 => "trade",
        Game::Poe2 => "trade2",
    };
    let ids: Vec<&str> = ids.iter().take(10).map(String::as_str).collect();
    format!(
        "{BASE_URL}/api/{api}/fetch/{}?query={}",
        ids.join(","),
        encode(query_id)
    )
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct League {
    pub id: String,
    pub text: String,
}

/// Đọc phản hồi `/api/trade(2)/data/leagues`.
pub fn parse_leagues(json: &str) -> Result<Vec<League>, serde_json::Error> {
    #[derive(serde::Deserialize)]
    struct Resp {
        result: Vec<Entry>,
    }
    #[derive(serde::Deserialize)]
    struct Entry {
        id: String,
        text: Option<String>,
    }
    let r: Resp = serde_json::from_str(json)?;
    Ok(r.result
        .into_iter()
        .map(|e| League {
            text: e.text.unwrap_or_else(|| e.id.clone()),
            id: e.id,
        })
        .collect())
}

/// Dữ liệu tĩnh của trade (danh sách currency, rune… kèm ảnh).
pub fn static_url(game: Game) -> String {
    match game {
        Game::Poe1 => format!("{BASE_URL}/api/trade/data/static"),
        Game::Poe2 => format!("{BASE_URL}/api/trade2/data/static"),
    }
}

pub fn leagues_url(game: Game) -> String {
    match game {
        Game::Poe1 => format!("{BASE_URL}/api/trade/data/leagues"),
        Game::Poe2 => format!("{BASE_URL}/api/trade2/data/leagues"),
    }
}

pub fn stats_url(game: Game) -> String {
    match game {
        Game::Poe1 => format!("{BASE_URL}/api/trade/data/stats"),
        Game::Poe2 => format!("{BASE_URL}/api/trade2/data/stats"),
    }
}

/// User-Agent theo mẫu GGG yêu cầu trong tài liệu developer.
pub fn user_agent(version: &str) -> String {
    format!("OAuth runeglass/{version} (contact: https://github.com/tdhieu94/runeglass)")
}

pub fn encode(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char)
            }
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn urls_per_game() {
        assert_eq!(
            search_url(Game::Poe2, "Conquerors of Wraeclast"),
            "https://www.pathofexile.com/api/trade2/search/poe2/Conquerors%20of%20Wraeclast"
        );
        assert_eq!(
            search_url(Game::Poe1, "Standard"),
            "https://www.pathofexile.com/api/trade/search/Standard"
        );
        assert_eq!(
            site_url(Game::Poe2, "Conquerors of Wraeclast", "H4sI_-x"),
            "https://pathofexile2.com/trade/search/poe2/Conquerors%20of%20Wraeclast/H4sI_-x"
        );
        assert_eq!(
            site_url(Game::Poe1, "Standard", "abc"),
            "https://www.pathofexile.com/trade/search/Standard/abc"
        );
        let ids: Vec<String> = (0..12).map(|i| format!("id{i}")).collect();
        let url = fetch_url(Game::Poe2, &ids, "abc");
        assert!(url.ends_with("id9?query=abc"));
        assert!(!url.contains("id10"));
    }

    #[test]
    fn leagues() {
        let json = r#"{"result":[{"id":"Standard","realm":"poe2","text":"Standard"},{"id":"Hardcore","realm":"poe2"}]}"#;
        let l = parse_leagues(json).unwrap();
        assert_eq!(l.len(), 2);
        assert_eq!(l[1].text, "Hardcore");
    }
}
