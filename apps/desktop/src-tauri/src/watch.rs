//! Danh sách theo dõi giá: người dùng ghim item từ overlay, cửa sổ chính hiện giá
//! poe.ninja hiện tại so với lúc ghim. Chỉ đọc bảng giá qua backend Runeglass,
//! không gọi trade API của GGG ở chế độ nền.

use crate::{prices, store, AppState};
use runeglass_parser::{Game, ParsedItem, Rarity};
use runeglass_trade::PriceRef;
use serde::{Deserialize, Serialize};

pub const WATCH_MAX: usize = 50;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WatchItem {
    pub id: String,
    pub game: Game,
    pub name: String,
    pub base_type: String,
    pub rarity: Rarity,
    pub item_class: String,
    pub added_at: u64,
    /// Giá lúc ghim, theo đơn vị `primary`.
    pub added_value: Option<f64>,
    pub primary: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct WatchView {
    #[serde(flatten)]
    pub item: WatchItem,
    pub current: Option<PriceRef>,
    /// Phần trăm thay đổi so với lúc ghim (chỉ khi cùng đơn vị).
    pub change_pct: Option<f64>,
}

pub fn watch_id(item: &ParsedItem) -> String {
    format!("{:?}|{}|{}", item.game, item.name, item.base_type).to_lowercase()
}

impl WatchItem {
    pub fn from_item(item: &ParsedItem, price: Option<&PriceRef>, now: u64) -> Self {
        Self {
            id: watch_id(item),
            game: item.game,
            name: item.name.clone(),
            base_type: item.base_type.clone(),
            rarity: item.rarity,
            item_class: item.item_class.clone(),
            added_at: now,
            added_value: price.map(|p| p.value),
            primary: price.map(|p| p.primary.clone()),
        }
    }

    /// Dựng lại item tối thiểu để tra bảng giá.
    fn as_item(&self) -> ParsedItem {
        ParsedItem {
            game: self.game,
            item_class: self.item_class.clone(),
            rarity: self.rarity,
            name: self.name.clone(),
            base_type: self.base_type.clone(),
            item_level: None,
            quality: None,
            stack_size: None,
            gem_level: None,
            corrupted: false,
            unidentified: false,
            mirrored: false,
            influences: Vec::new(),
            props: Default::default(),
            mods: Vec::new(),
        }
    }
}

pub fn change_pct(item: &WatchItem, current: Option<&PriceRef>) -> Option<f64> {
    let (old, cur) = (item.added_value?, current?);
    if item.primary.as_deref() != Some(cur.primary.as_str()) || old <= 0.0 {
        return None;
    }
    Some((cur.value - old) / old * 100.0)
}

/// Thêm (hoặc ghim lại) một item; trả về danh sách mới.
pub fn add(list: &mut Vec<WatchItem>, entry: WatchItem) {
    list.retain(|w| w.id != entry.id);
    list.insert(0, entry);
    list.truncate(WATCH_MAX);
}

pub fn save(state: &AppState) {
    let snapshot = state.watch.lock().unwrap().clone();
    if let Err(e) = store::write_json(&state.paths.watch_file, &snapshot) {
        log::error!("lưu watchlist lỗi: {e}");
    }
}

pub async fn views(state: &AppState) -> Vec<WatchView> {
    let list = state.watch.lock().unwrap().clone();
    let mut out = Vec::with_capacity(list.len());
    for item in list {
        let current = match prices::price_for(state, &item.as_item()).await {
            Ok(p) => p,
            Err(e) => {
                log::warn!("giá theo dõi {} lỗi: {e}", item.name);
                None
            }
        };
        let change_pct = change_pct(&item, current.as_ref());
        out.push(WatchView {
            item,
            current,
            change_pct,
        });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn price(primary: &str, value: f64) -> PriceRef {
        PriceRef {
            primary: primary.into(),
            value,
            secondary: None,
            secondary_value: None,
            confidence: 10.0,
            category: "Currency".into(),
            updated_at: String::new(),
            source: "poe.ninja".into(),
        }
    }

    fn item(name: &str) -> ParsedItem {
        runeglass_parser::parse_item(
            &format!("Item Class: Belts\nRarity: Unique\n{name}\nHeavy Belt\n"),
            Game::Poe1,
        )
        .unwrap()
    }

    #[test]
    fn add_dedupes_and_caps() {
        let mut list = Vec::new();
        for i in 0..60 {
            add(
                &mut list,
                WatchItem::from_item(&item(&format!("U{i}")), None, i),
            );
        }
        assert_eq!(list.len(), WATCH_MAX);
        add(&mut list, WatchItem::from_item(&item("U59"), None, 100));
        assert_eq!(list.len(), WATCH_MAX);
        assert_eq!(list[0].added_at, 100);
        assert_eq!(list.iter().filter(|w| w.name == "U59").count(), 1);
    }

    #[test]
    fn change_only_same_unit() {
        let w = WatchItem::from_item(&item("Mageblood"), Some(&price("chaos", 100.0)), 0);
        assert_eq!(change_pct(&w, Some(&price("chaos", 150.0))), Some(50.0));
        assert_eq!(change_pct(&w, Some(&price("divine", 1.0))), None);
        assert_eq!(change_pct(&w, None), None);
    }
}
