//! Giá currency lấy từ API Currency Exchange chính thức của GGG (công khai, mỗi giờ một bản).
//! Giá unique và các món khác là giá tham khảo từ backend Runeglass (dữ liệu gốc của poe.ninja), cho cả PoE1 và PoE2.
//! poe.ninja đề nghị app desktop đi qua backend riêng, nên app không gọi thẳng poe.ninja.
//! Bảng giá được cache trên đĩa 30 phút; mạng lỗi thì dùng bản cũ.

use crate::store;
use crate::trade_http::TradeError;
use crate::AppState;
use runeglass_parser::{Game, ParsedItem, Rarity};
use runeglass_trade::{exchange, PriceRef, PriceTable};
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

/// Bản tổng hợp giao dịch của GGG cập nhật mỗi giờ.
const EXCHANGE_TTL: Duration = Duration::from_secs(60 * 60);
/// Giờ gần nhất có thể chưa công bố: lùi tối đa từng này giờ.
const EXCHANGE_BACK: u64 = 3;

async fn load_exchange(
    state: &AppState,
    game: Game,
    league: &str,
) -> Result<Option<PriceTable>, TradeError> {
    let latest = exchange::latest_hour(store::now_secs());
    for back in 0..EXCHANGE_BACK {
        let hour = latest - back * 3600;
        let resp = state
            .http
            .get(exchange::url(game, hour))
            .timeout(Duration::from_secs(30))
            .send()
            .await?;
        if !resp.status().is_success() {
            return Err(TradeError(format!(
                "Currency Exchange trả về {}",
                resp.status()
            )));
        }
        let body = resp.text().await?;
        let table = exchange::table(game, league, hour, &body)
            .map_err(|e| TradeError(format!("Currency Exchange lỗi: {e}")))?;
        if table.is_some() {
            return Ok(table);
        }
    }
    Ok(None)
}

/// Tỷ giá chính thức của GGG theo league đang chọn; None khi league không có giao dịch
/// (SSF, private league). Mỗi giờ tải nhiều nhất một lần; mạng lỗi thì dùng bản cũ.
pub async fn exchange_for(
    state: &AppState,
    game: Game,
) -> Result<Option<Arc<PriceTable>>, TradeError> {
    let league = state.settings.lock().unwrap().league(game).to_string();
    let key = format!("exchange:{}:{league}", game_key(game));
    let cached = state.prices.lock().unwrap().get(&key).cloned();
    if let Some((_, t)) = cached.filter(|(at, _)| at.elapsed() < EXCHANGE_TTL) {
        return Ok(Some(t).filter(|t| !t.entries.is_empty()));
    }
    let dir = &state.paths.cache_dir;
    let name = cache_name(game, &league).replacen("ninja", "exchange", 1);
    let read = |s: String| serde_json::from_str::<PriceTable>(&s).ok();
    let table = match store::cache_get(dir, &name, EXCHANGE_TTL).and_then(read) {
        Some(t) => t,
        None => match load_exchange(state, game, &league).await {
            Ok(Some(t)) => {
                if let Ok(body) = serde_json::to_string(&t) {
                    store::cache_put(dir, &name, &body);
                }
                t
            }
            // Nhớ cả kết quả rỗng để không tải lại liên tục.
            Ok(None) => PriceTable::empty(&league),
            Err(e) => store::cache_get_stale(dir, &name).and_then(read).ok_or(e)?,
        },
    };
    let table = Arc::new(table);
    state
        .prices
        .lock()
        .unwrap()
        .insert(key, (std::time::Instant::now(), table.clone()));
    Ok(Some(table).filter(|t| !t.entries.is_empty()))
}

/// Bảng tỷ giá currency: nguồn chính thức trước, không có thì dùng poe.ninja qua backend.
pub async fn rates_for(
    state: &AppState,
    game: Game,
) -> Result<Option<Arc<PriceTable>>, TradeError> {
    match exchange_for(state, game).await {
        Ok(Some(t)) => Ok(Some(t)),
        Ok(None) => table_for(state, game).await,
        Err(e) => {
            log::warn!("{e}");
            table_for(state, game).await?.map(Some).ok_or(e)
        }
    }
}

/// Trả về None khi item không có giá cố định, hoặc cần poe.ninja mà chưa cấu hình backend.
pub async fn price_for(
    state: &AppState,
    item: &ParsedItem,
) -> Result<Option<PriceRef>, TradeError> {
    // Đồ có thể đổi trên Currency Exchange thì dùng giá chính thức.
    if matches!(item.rarity, Rarity::Rare | Rarity::Magic | Rarity::Normal) {
        return Ok(None);
    }
    if item.rarity != Rarity::Unique {
        if let Ok(Some(p)) = exchange_for(state, item.game)
            .await
            .map(|t| t.and_then(|t| t.lookup(item)))
        {
            return Ok(Some(p));
        }
    }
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
