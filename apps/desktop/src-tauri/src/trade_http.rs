//! Gọi trade API của GGG. Mọi request đều do người dùng kích hoạt (nút Tìm / mở panel),
//! đi qua RateLimiter, và tôn trọng header X-Rate-Limit-* / Retry-After.

use crate::AppState;
use runeglass_parser::{Game, ParsedItem};
use runeglass_trade::{
    build_search, fetch_url, price_tries, relax, search_url, shopping, site_url, StatFilter,
};
use serde::{Deserialize, Serialize};
use std::time::Instant;

const SEARCH_POLICY: &str = "trade-search-request-limit";
const FETCH_POLICY: &str = "trade-fetch-request-limit";

#[derive(Debug, Serialize)]
pub struct Listing {
    pub amount: f64,
    pub currency: String,
    pub indexed: Option<String>,
    /// Ảnh item trên CDN của GGG (từ kết quả trade).
    pub icon: Option<String>,
    /// Item level của món đang bán.
    pub item_level: Option<u32>,
    /// Tài khoản người bán.
    pub seller: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct SearchResult {
    pub total: u64,
    pub listings: Vec<Listing>,
    /// Ảnh item (lấy từ listing đầu tiên có ảnh).
    pub icon: Option<String>,
    /// Link mở kết quả trên trade site chính thức.
    pub trade_url: String,
    /// Dòng đã bỏ vì không có món nào đủ mọi dòng: giá tìm được là giá sàn.
    pub dropped: Vec<String>,
}

impl SearchResult {
    /// Giá ước lượng theo đơn vị chính, mỗi người bán tính một món.
    pub fn estimate(&self, rates: &runeglass_trade::PriceTable) -> Option<f64> {
        let list: Vec<(f64, String)> =
            shopping::one_per_seller(&self.listings, |l| l.seller.as_deref())
                .into_iter()
                .map(|l| (l.amount, l.currency.clone()))
                .collect();
        shopping::estimate(rates, &list)
    }
}

#[derive(Debug)]
pub struct TradeError(pub String);

impl TradeError {
    /// "Query is too complex. ... Logging in will increase this limit."
    fn too_complex(&self) -> bool {
        self.0.contains("too complex")
    }
}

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
    #[serde(default)]
    item: Option<FetchItem>,
}

#[derive(Deserialize)]
struct FetchItem {
    #[serde(default)]
    icon: Option<String>,
    #[serde(default)]
    ilvl: Option<u32>,
}

#[derive(Deserialize)]
struct FetchListing {
    indexed: Option<String>,
    price: Option<Price>,
    #[serde(default)]
    account: Option<FetchAccount>,
}

#[derive(Deserialize)]
struct FetchAccount {
    #[serde(default)]
    name: Option<String>,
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
            Some(d) => {
                *state.trade_wait_until.lock().unwrap() = Some(Instant::now() + d);
                tokio::time::sleep(d).await;
            }
            None => break,
        }
    }
    *state.trade_wait_until.lock().unwrap() = None;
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

pub async fn search(
    state: &AppState,
    item: &ParsedItem,
    filters: &[StatFilter],
) -> Result<SearchResult, TradeError> {
    let enabled = filters.iter().filter(|f| f.enabled).count();
    let mut last = None;
    let mut lean = false;
    let mut refusal = TradeError("không có gì để tìm".into());
    for keep in price_tries(enabled) {
        let (kept, dropped) = relax(filters, keep);
        let send = |lean| {
            let body = build_search(item, &kept, lean);
            async move { search_listings(state, item.game, &body).await }
        };
        let mut r = send(lean).await;
        // Chưa đăng nhập thì trang trade cho ít bộ lọc hơn: bỏ các dòng đang tắt rồi thử lại.
        if !lean && r.as_ref().is_err_and(TradeError::too_complex) {
            lean = true;
            r = send(lean).await;
        }
        let r = match r {
            // Vẫn quá nhiều: bỏ bớt dòng ít quan trọng như khi không có món nào.
            Err(e) if e.too_complex() => {
                refusal = e;
                continue;
            }
            r => r?,
        };
        let found = !r.listings.is_empty();
        last = Some(SearchResult { dropped, ..r });
        if found {
            break;
        }
    }
    last.ok_or(refusal)
}

/// Trang trade từ chối: ghi log nguyên văn và giữ lời giải thích của họ cho người chơi đọc.
async fn refused(resp: reqwest::Response) -> TradeError {
    let status = resp.status();
    let text = resp.text().await.unwrap_or_default();
    log::warn!("trade API từ chối truy vấn: {status} {text}");
    let why = serde_json::from_str::<serde_json::Value>(&text)
        .ok()
        .and_then(|v| v["error"]["message"].as_str().map(str::to_string))
        .unwrap_or_default();
    TradeError(format!("trade API trả về {status} {why}"))
}

/// Gửi truy vấn có sẵn rồi lấy giá của tối đa 10 món đầu.
pub async fn search_listings(
    state: &AppState,
    game: Game,
    body: &serde_json::Value,
) -> Result<SearchResult, TradeError> {
    let league = state.settings.lock().unwrap().league(game).to_string();

    wait_for(state, SEARCH_POLICY).await;
    let resp = state
        .http
        .post(search_url(game, &league))
        .json(body)
        .send()
        .await?;
    update_limits(state, &resp);
    if !resp.status().is_success() {
        return Err(refused(resp).await);
    }
    let found: SearchResponse = resp.json().await?;
    let trade_url = site_url(game, &league, &found.id);
    if found.result.is_empty() {
        return Ok(SearchResult {
            total: 0,
            listings: vec![],
            icon: None,
            trade_url,
            dropped: vec![],
        });
    }

    wait_for(state, FETCH_POLICY).await;
    let first: Vec<String> = found.result.iter().take(10).cloned().collect();
    let resp = state
        .http
        .get(fetch_url(game, &first, &found.id))
        .send()
        .await?;
    update_limits(state, &resp);
    if !resp.status().is_success() {
        return Err(TradeError(format!("trade API trả về {}", resp.status())));
    }
    let fetched: FetchResponse = resp.json().await?;
    let listings: Vec<Listing> = fetched
        .result
        .into_iter()
        .flatten()
        .filter_map(|e| {
            let p = e.listing.price?;
            let seller = e.listing.account.and_then(|a| a.name);
            let (icon, item_level) = e.item.map(|i| (i.icon, i.ilvl)).unwrap_or((None, None));
            Some(Listing {
                amount: p.amount,
                currency: p.currency,
                indexed: e.listing.indexed,
                icon: icon.and_then(|u| runeglass_trade::icons::absolute(&u)),
                item_level,
                seller,
            })
        })
        .collect();
    Ok(SearchResult {
        total: found.total,
        icon: listings.iter().find_map(|l| l.icon.clone()),
        listings,
        trade_url,
        dropped: vec![],
    })
}

/// Gửi truy vấn tìm đồ có sẵn (ví dụ Weighted Sum theo build) tới trade API chính thức, trả về
/// link trang trade để mở trong trình duyệt cùng số món khớp. Một lần gọi khi người dùng bấm nút, theo rate limit.
pub async fn search_query(
    state: &AppState,
    game: Game,
    body: &serde_json::Value,
) -> Result<(String, u64), TradeError> {
    let league = state.settings.lock().unwrap().league(game).to_string();
    wait_for(state, SEARCH_POLICY).await;
    let resp = state
        .http
        .post(search_url(game, &league))
        .json(body)
        .send()
        .await?;
    update_limits(state, &resp);
    if !resp.status().is_success() {
        return Err(refused(resp).await);
    }
    let found: SearchResponse = resp.json().await?;
    Ok((site_url(game, &league, &found.id), found.total))
}

const DATA_POLICY: &str = "trade-data-request-limit";
/// Dữ liệu tĩnh (stat, league) chỉ đổi khi có patch; cache 24 giờ.
const STATIC_TTL: std::time::Duration = std::time::Duration::from_secs(24 * 3600);

/// Tải dữ liệu tĩnh với cache trên đĩa. Mạng lỗi thì dùng bản cache cũ nếu có.
pub async fn fetch_static(state: &AppState, url: &str, name: &str) -> Result<String, TradeError> {
    let dir = state.paths.cache_dir.clone();
    if let Some(body) = crate::store::cache_get(&dir, name, STATIC_TTL) {
        return Ok(body);
    }
    let fresh = async {
        wait_for(state, DATA_POLICY).await;
        let resp = state.http.get(url).send().await?;
        update_limits(state, &resp);
        if !resp.status().is_success() {
            return Err(TradeError(format!("trade API trả về {}", resp.status())));
        }
        Ok(resp.text().await?)
    }
    .await;
    match fresh {
        Ok(body) => {
            crate::store::cache_put(&dir, name, &body);
            Ok(body)
        }
        Err(e) => {
            log::warn!("tải {url} lỗi: {e}");
            crate::store::cache_get_stale(&dir, name).ok_or(e)
        }
    }
}

fn game_key(game: Game) -> &'static str {
    match game {
        Game::Poe1 => "poe1",
        Game::Poe2 => "poe2",
    }
}

pub async fn load_stats(
    state: &AppState,
    game: Game,
) -> Result<runeglass_trade::StatIndex, TradeError> {
    let body = fetch_static(
        state,
        &runeglass_trade::stats_url(game),
        &format!("stats-{}", game_key(game)),
    )
    .await?;
    runeglass_trade::StatIndex::from_json(&body)
        .map_err(|e| TradeError(format!("dữ liệu stat lỗi: {e}")))
}

pub async fn load_leagues(
    state: &AppState,
    game: Game,
) -> Result<Vec<runeglass_trade::League>, TradeError> {
    let body = fetch_static(
        state,
        &runeglass_trade::leagues_url(game),
        &format!("leagues-{}", game_key(game)),
    )
    .await?;
    runeglass_trade::parse_leagues(&body)
        .map_err(|e| TradeError(format!("dữ liệu league lỗi: {e}")))
}

/// Ảnh currency/rune/omen… từ `data/static` của trade (cache 24 giờ như dữ liệu tĩnh khác).
pub async fn load_icons(
    state: &AppState,
    game: Game,
) -> Result<runeglass_trade::icons::IconIndex, TradeError> {
    let body = fetch_static(
        state,
        &runeglass_trade::static_url(game),
        &format!("static-{}", game_key(game)),
    )
    .await?;
    runeglass_trade::icons::IconIndex::from_static_json(&body)
        .map_err(|e| TradeError(format!("dữ liệu ảnh lỗi: {e}")))
}
