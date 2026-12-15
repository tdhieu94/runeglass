//! Giá tham khảo từ backend Runeglass (dữ liệu gốc của poe.ninja).
//! poe.ninja đề nghị app desktop đi qua backend riêng, nên app không gọi thẳng poe.ninja.
//! Bảng giá được cache trên đĩa 30 phút; mạng lỗi thì dùng bản cũ.

use crate::store;
use crate::trade_http::TradeError;
use crate::AppState;
use runeglass_parser::{Game, ParsedItem};
use runeglass_trade::{PriceRef, PriceTable};
use std::sync::Arc;
use std::time::Duration;

const PRICE_TTL: Duration = Duration::from_secs(30 * 60);

fn cache_name(league: &str) -> String {
    let safe: String = league
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
        .collect();
    format!("prices-poe2-{safe}")
}

pub fn table_url(base: &str, league: &str) -> String {
    format!(
        "{}/v1/poe2/prices?league={}",
        base.trim_end_matches('/'),
        runeglass_trade::encode(league)
    )
}

async fn load_table(state: &AppState, base: &str, league: &str) -> Result<PriceTable, TradeError> {
    let dir = state.paths.cache_dir.clone();
    let name = cache_name(league);
    let body = match store::cache_get(&dir, &name, PRICE_TTL) {
        Some(body) => body,
        None => {
            let fresh = async {
                let resp = state.http.get(table_url(base, league)).send().await?;
                if !resp.status().is_success() {
                    return Err(TradeError(format!("backend giá trả về {}", resp.status())));
                }
                Ok(resp.text().await?)
            }
            .await;
            match fresh {
                Ok(body) => {
                    store::cache_put(&dir, &name, &body);
                    body
                }
                Err(e) => store::cache_get_stale(&dir, &name).ok_or(e)?,
            }
        }
    };
    serde_json::from_str(&body).map_err(|e| TradeError(format!("bảng giá lỗi: {e}")))
}

/// Trả về None khi chưa cấu hình backend, item không phải PoE2, hoặc không có giá cố định.
pub async fn price_for(
    state: &AppState,
    item: &ParsedItem,
) -> Result<Option<PriceRef>, TradeError> {
    if item.game != Game::Poe2 {
        return Ok(None);
    }
    let (base, league) = {
        let s = state.settings.lock().unwrap();
        (s.price_api_url.trim().to_string(), s.league_poe2.clone())
    };
    if base.is_empty() {
        return Ok(None);
    }
    let key = league.clone();
    let cached = state.prices.lock().unwrap().get(&key).cloned();
    let table = match cached {
        Some((at, t)) if at.elapsed() < PRICE_TTL => t,
        _ => {
            let t = Arc::new(load_table(state, &base, &league).await?);
            state
                .prices
                .lock()
                .unwrap()
                .insert(key, (std::time::Instant::now(), t.clone()));
            t
        }
    };
    Ok(table.lookup(item))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn url_and_cache_name() {
        assert_eq!(
            table_url("https://api.example.dev/", "Rise of the Abyssal"),
            "https://api.example.dev/v1/poe2/prices?league=Rise%20of%20the%20Abyssal"
        );
        assert_eq!(cache_name("Hardcore Foo"), "prices-poe2-Hardcore_Foo");
    }
}
