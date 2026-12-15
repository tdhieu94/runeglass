//! Giá tham khảo từ backend Runeglass (dữ liệu gốc của poe.ninja), cho cả PoE1 và PoE2.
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

fn game_key(game: Game) -> &'static str {
    match game {
        Game::Poe1 => "poe1",
        Game::Poe2 => "poe2",
    }
}

fn cache_name(game: Game, league: &str) -> String {
    let safe: String = league
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
        .collect();
    format!("ninja-{}-{safe}", game_key(game))
}

pub fn bundle_url(base: &str, game: Game, league: &str) -> String {
    format!(
        "{}/v1/{}/bundle?league={}",
        base.trim_end_matches('/'),
        game_key(game),
        runeglass_trade::encode(league)
    )
}

async fn load_table(
    state: &AppState,
    base: &str,
    game: Game,
    league: &str,
) -> Result<PriceTable, TradeError> {
    let dir = state.paths.cache_dir.clone();
    let name = cache_name(game, league);
    let body = match store::cache_get(&dir, &name, PRICE_TTL) {
        Some(body) => body,
        None => {
            let fresh = async {
                let resp = state
                    .http
                    .get(bundle_url(base, game, league))
                    .timeout(Duration::from_secs(60))
                    .send()
                    .await?;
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
    PriceTable::from_bundle(&body).map_err(|e| TradeError(format!("bảng giá lỗi: {e}")))
}

/// Bảng giá của game theo league đang chọn; None khi chưa cấu hình backend.
pub async fn table_for(
    state: &AppState,
    game: Game,
) -> Result<Option<Arc<PriceTable>>, TradeError> {
    let (base, league) = {
        let s = state.settings.lock().unwrap();
        (
            s.price_api_url.trim().to_string(),
            s.league(game).to_string(),
        )
    };
    if base.is_empty() {
        return Ok(None);
    }
    let key = format!("{}:{league}", game_key(game));
    let cached = state.prices.lock().unwrap().get(&key).cloned();
    let table = match cached {
        Some((at, t)) if at.elapsed() < PRICE_TTL => t,
        _ => {
            let t = Arc::new(load_table(state, &base, game, &league).await?);
            state
                .prices
                .lock()
                .unwrap()
                .insert(key, (std::time::Instant::now(), t.clone()));
            t
        }
    };
    Ok(Some(table))
}

/// Trả về None khi chưa cấu hình backend hoặc item không có giá cố định.
pub async fn price_for(
    state: &AppState,
    item: &ParsedItem,
) -> Result<Option<PriceRef>, TradeError> {
    Ok(table_for(state, item.game)
        .await?
        .and_then(|t| t.lookup(item)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn url_and_cache_name() {
        assert_eq!(
            bundle_url(
                "https://api.example.dev/",
                Game::Poe1,
                "Rise of the Abyssal"
            ),
            "https://api.example.dev/v1/poe1/bundle?league=Rise%20of%20the%20Abyssal"
        );
        assert_eq!(
            cache_name(Game::Poe2, "Hardcore Foo"),
            "ninja-poe2-Hardcore_Foo"
        );
    }
}
