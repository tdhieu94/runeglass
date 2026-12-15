//! Phần không có mạng của client trade: dựng truy vấn tìm kiếm và giới hạn tốc độ
//! theo header `X-Rate-Limit-*` mà GGG trả về. Lớp HTTP nằm trong app desktop.

mod query;
mod ratelimit;
mod stats;

pub use query::{build_search, default_filters, SearchOptions, StatFilter};
pub use ratelimit::{RateLimiter, RuleWindow};
pub use stats::StatIndex;

use runeglass_parser::Game;

pub const BASE_URL: &str = "https://www.pathofexile.com";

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

fn encode(s: &str) -> String {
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
        let ids: Vec<String> = (0..12).map(|i| format!("id{i}")).collect();
        let url = fetch_url(Game::Poe2, &ids, "abc");
        assert!(url.ends_with("id9?query=abc"));
        assert!(!url.contains("id10"));
    }
}
