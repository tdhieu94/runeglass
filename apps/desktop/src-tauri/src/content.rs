//! Trang "Kiếm tiền": content endgame PoE2 kèm giá đang có. Nội dung và cách ghép giá ở
//! `runeglass_trade::content`; ở đây chỉ đọc file tải về và lấy bảng giá.

use crate::{datapack, prices, AppState};
use runeglass_parser::Game;
use runeglass_trade::content::{ContentGuide, ContentPrice};
use serde::Serialize;
use std::collections::{BTreeMap, HashMap};
use tauri::State;

#[derive(Serialize)]
pub struct ContentView {
    pub guide: ContentGuide,
    /// Tên món -> giá theo divine. Món không có ở đây là chưa ai đổi hoặc không có nguồn giá.
    pub prices: BTreeMap<String, ContentPrice>,
    /// 1 divine đổi được bao nhiêu chaos, exalted.
    pub rates: HashMap<String, f64>,
    pub league: String,
    pub source: String,
    pub updated_at: String,
}

/// Mạng lỗi hoặc league không có giao dịch thì vẫn trả về cách chơi, chỉ thiếu giá.
#[tauri::command]
pub async fn content_view(state: State<'_, AppState>) -> Result<ContentView, String> {
    let guide = ContentGuide::load(datapack::content(&state).as_deref());
    let league = state
        .settings
        .lock()
        .unwrap()
        .league(Game::Poe2)
        .to_string();
    let rates = prices::rates_for(&state, Game::Poe2)
        .await
        .unwrap_or_else(|e| {
            log::warn!("trang kiếm tiền không có giá: {e}");
            None
        });
    // Unique và Tablet không bán trên Currency Exchange: lấy từ backend giá nếu có.
    let ninja = prices::table_for(&state, Game::Poe2).await.unwrap_or(None);
    let tables: Vec<_> = rates.iter().chain(&ninja).map(|t| t.as_ref()).collect();
    Ok(ContentView {
        prices: guide.prices(&tables),
        rates: rates.as_ref().map(|t| t.rates.clone()).unwrap_or_default(),
        source: rates.as_ref().map(|t| t.source.clone()).unwrap_or_default(),
        updated_at: rates
            .as_ref()
            .map(|t| t.updated_at.clone())
            .unwrap_or_default(),
        guide,
        league,
    })
}
