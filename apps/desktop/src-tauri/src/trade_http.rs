//! Gọi trade API của GGG. Mọi request đều do người dùng kích hoạt (nút Tìm / mở panel),
//! đi qua RateLimiter, và tôn trọng header X-Rate-Limit-* / Retry-After.

use crate::AppState;
use runeglass_parser::{Game, ParsedItem};
use runeglass_trade::{build_search, fetch_url, search_url, SearchOptions, StatFilter};
use serde::{Deserialize, Serialize};
use std::time::Instant;

const SEARCH_POLICY: &str = "trade-search-request-limit";
const FETCH_POLICY: &str = "trade-fetch-request-limit";

#[derive(Debug, Serialize)]
pub struct Listing {
    pub amount: f64,
    pub currency: String,
    pub indexed: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct SearchResult {
    pub total: u64,
    pub listings: Vec<Listing>,
    /// Link mở kết quả trên trade site chính thức.
    pub trade_url: String,
}

#[derive(Debug)]
pub struct TradeError(String);

impl std::fmt::Display for TradeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl From<reqwest::Error> for TradeError {
    fn from(e: reqwest::Error) -> Self {
        TradeError(format!("lỗi mạng: {e}"))
    }
}

#[derive(Deserialize)]
struct SearchResponse {
    id: String,
    #[serde(default)]
    result: Vec<String>,
    #[serde(default)]
    total: u64,
}

#[derive(Deserialize)]
struct FetchResponse {
    result: Vec<Option<FetchEntry>>,
}

#[derive(Deserialize)]
struct FetchEntry {
    listing: FetchListing,
}

#[derive(Deserialize)]
struct FetchListing {
    indexed: Option<String>,
    price: Option<Price>,
}

#[derive(Deserialize)]
struct Price {
    amount: f64,
    currency: String,
}

async fn wait_for(state: &AppState, policy: &str) {
    loop {
        let wait = state
            .limiter
            .lock()
            .unwrap()
            .wait_time(policy, Instant::now());
        match wait {
            Some(d) => tokio::time::sleep(d).await,
            None => break,
        }
    }
    state
        .limiter
        .lock()
        .unwrap()
        .record_sent(policy, Instant::now());
}

fn update_limits(state: &AppState, resp: &reqwest::Response) {
    let headers = resp.headers();
    state
        .limiter
        .lock()
        .unwrap()
        .update_from_headers(Instant::now(), |name| {
            headers.get(name).and_then(|v| v.to_str().ok())
        });
}

fn trade_site_url(game: Game, league: &str, query_id: &str) -> String {
    let league = league.replace(' ', "%20");
    match game {
        Game::Poe1 => format!("https://www.pathofexile.com/trade/search/{league}/{query_id}"),
        Game::Poe2 => format!("https://www.pathofexile.com/trade2/search/poe2/{league}/{query_id}"),
    }
}

pub async fn search(
    state: &AppState,
    item: &ParsedItem,
    filters: &[StatFilter],
) -> Result<SearchResult, TradeError> {
    let league = state.settings.lock().unwrap().league(item.game).to_string();
    let body = build_search(item, filters, &SearchOptions::default());

    wait_for(state, SEARCH_POLICY).await;
    let resp = state
        .http
        .post(search_url(item.game, &league))
        .json(&body)
        .send()
        .await?;
    update_limits(state, &resp);
    if !resp.status().is_success() {
        return Err(TradeError(format!("trade API trả về {}", resp.status())));
    }
    let found: SearchResponse = resp.json().await?;
    let trade_url = trade_site_url(item.game, &league, &found.id);
    if found.result.is_empty() {
        return Ok(SearchResult {
            total: 0,
            listings: vec![],
            trade_url,
        });
    }

    wait_for(state, FETCH_POLICY).await;
    let first: Vec<String> = found.result.iter().take(10).cloned().collect();
    let resp = state
        .http
        .get(fetch_url(item.game, &first, &found.id))
        .send()
        .await?;
    update_limits(state, &resp);
    if !resp.status().is_success() {
        return Err(TradeError(format!("trade API trả về {}", resp.status())));
    }
    let fetched: FetchResponse = resp.json().await?;
    let listings = fetched
        .result
        .into_iter()
        .flatten()
        .filter_map(|e| {
            let p = e.listing.price?;
            Some(Listing {
                amount: p.amount,
                currency: p.currency,
                indexed: e.listing.indexed,
            })
        })
        .collect();
    Ok(SearchResult {
        total: found.total,
        listings,
        trade_url,
    })
}
