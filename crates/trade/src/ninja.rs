//! Bảng giá tham khảo (nguồn gốc: poe.ninja), lấy qua backend Runeglass.
//!
//! Backend trả về "bundle": nguyên văn các phản hồi poe.ninja ghép lại. App chuẩn hoá
//! thành [`PriceTable`] ở đây, vì Worker miễn phí không đủ CPU để parse dữ liệu PoE1.

use runeglass_parser::{Game, ParsedItem, Rarity};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PriceEntry {
    pub name: String,
    pub base_type: Option<String>,
    pub variant: Option<String>,
    pub category: String,
    pub value: f64,
    pub confidence: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PriceTable {
    pub league: String,
    /// Đơn vị giá của `value` (PoE2: divine, PoE1: chaos).
    pub primary: String,
    /// Đơn vị quy đổi thứ hai để hiển thị (PoE2: exalted, PoE1: divine).
    #[serde(default)]
    pub secondary: Option<String>,
    /// Số đơn vị của mỗi currency đổi được 1 primary.
    pub rates: HashMap<String, f64>,
    pub updated_at: String,
    /// "poe.ninja" (qua backend) hoặc "ggg" (Currency Exchange chính thức).
    #[serde(default = "ninja_source")]
    pub source: String,
    pub entries: Vec<PriceEntry>,
}

fn ninja_source() -> String {
    "poe.ninja".into()
}

/// Giá tham khảo của một item, quy đổi sẵn.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct PriceRef {
    pub primary: String,
    pub value: f64,
    pub secondary: Option<String>,
    pub secondary_value: Option<f64>,
    pub confidence: f64,
    pub category: String,
    pub updated_at: String,
    pub source: String,
}

/// Một dòng trong bảng tỷ giá currency.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct RateRow {
    pub name: String,
    /// Giá theo đơn vị `primary` của bảng.
    pub value: f64,
    pub secondary_value: Option<f64>,
    pub confidence: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct RateBoard {
    pub league: String,
    pub primary: String,
    pub secondary: Option<String>,
    pub updated_at: String,
    pub source: String,
    pub rows: Vec<RateRow>,
}

/// Tên hiển thị của đơn vị quy đổi poe.ninja.
pub fn unit_name(id: &str) -> String {
    match id {
        "chaos" => "Chaos Orb".into(),
        "divine" => "Divine Orb".into(),
        "exalted" => "Exalted Orb".into(),
        other => other.to_string(),
    }
}

impl PriceTable {
    /// Bảng rỗng: league này không có dữ liệu.
    pub fn empty(league: &str) -> Self {
        PriceTable {
            league: league.to_string(),
            primary: String::new(),
            secondary: None,
            rates: HashMap::new(),
            updated_at: String::new(),
            source: String::new(),
            entries: Vec::new(),
        }
    }

    /// Bảng tỷ giá các currency đổi nhiều nhất (category "Currency"), giá cao xếp trước.
    /// Luôn có dòng của chính đơn vị primary (giá 1) để quy đổi.
    pub fn currency_board(&self, limit: usize) -> RateBoard {
        let sec_rate = self
            .secondary
            .as_ref()
            .and_then(|c| self.rates.get(c))
            .copied();
        let mut seen = std::collections::HashSet::new();
        let mut rows: Vec<RateRow> = self
            .entries
            .iter()
            .filter(|e| e.category == "Currency" && e.value > 0.0)
            .filter(|e| seen.insert(e.name.clone()))
            .map(|e| RateRow {
                name: e.name.clone(),
                value: e.value,
                secondary_value: sec_rate.map(|r| e.value * r),
                confidence: e.confidence,
            })
            .collect();
        // Lấy các đồng được đổi nhiều nhất, rồi xếp theo giá.
        rows.sort_by(|a, b| b.confidence.total_cmp(&a.confidence));
        rows.truncate(limit);
        rows.sort_by(|a, b| {
            b.value
                .partial_cmp(&a.value)
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        let primary_name = unit_name(&self.primary);
        if !rows.iter().any(|r| r.name == primary_name) {
            let at = rows
                .iter()
                .position(|r| r.value < 1.0)
                .unwrap_or(rows.len());
            rows.insert(
                at,
                RateRow {
                    name: primary_name,
                    value: 1.0,
                    secondary_value: sec_rate,
                    confidence: f64::MAX,
                },
            );
        }
        RateBoard {
            league: self.league.clone(),
            primary: self.primary.clone(),
            secondary: self.secondary.clone(),
            updated_at: self.updated_at.clone(),
            source: self.source.clone(),
            rows,
        }
    }

    pub fn lookup(&self, item: &ParsedItem) -> Option<PriceRef> {
        let matches: Vec<&PriceEntry> = match item.rarity {
            // Rare/magic/normal không có giá cố định: phải tìm trên trade.
            Rarity::Rare | Rarity::Magic | Rarity::Normal => return None,
            Rarity::Unique => self
                .entries
                .iter()
                .filter(|e| e.name == item.name)
                .filter(|e| e.base_type.as_deref().is_none_or(|b| b == item.base_type))
                .collect(),
            _ => self
                .entries
                .iter()
                .filter(|e| e.name == item.base_type || e.name == item.name)
                .collect(),
        };
        self.best(matches)
    }

    /// Giá theo tên của thứ không có phẩm chất (currency, rune...).
    pub fn named(&self, name: &str) -> Option<PriceRef> {
        self.best(self.entries.iter().filter(|e| e.name == name).collect())
    }

    fn best(&self, matches: Vec<&PriceEntry>) -> Option<PriceRef> {
        // Nhiều biến thể cùng tên: ưu tiên bản không có variant, rồi bản nhiều dữ liệu nhất.
        let entry = matches.into_iter().max_by(|a, b| {
            (a.variant.is_none(), a.confidence)
                .partial_cmp(&(b.variant.is_none(), b.confidence))
                .unwrap_or(std::cmp::Ordering::Equal)
        })?;
        let secondary = self.secondary.clone();
        let secondary_value = secondary
            .as_ref()
            .and_then(|c| self.rates.get(c))
            .map(|r| entry.value * r);
        Some(PriceRef {
            primary: self.primary.clone(),
            value: entry.value,
            secondary,
            secondary_value,
            confidence: entry.confidence,
            category: entry.category.clone(),
            updated_at: self.updated_at.clone(),
            source: self.source.clone(),
        })
    }

    /// Chuẩn hoá bundle `{game, league, fetchedAt, exchange: {type: overview}, stash: {type: overview}}`.
    pub fn from_bundle(json: &str) -> Result<Self, serde_json::Error> {
        let b: Bundle = serde_json::from_str(json)?;
        let mut core: Option<Core> = None;
        let mut entries = Vec::new();
        for (category, o) in b.exchange {
            if core.as_ref().is_none_or(|c| c.rates.is_empty()) && o.core.is_some() {
                core = o.core;
            }
            let names: HashMap<String, String> =
                o.items.into_iter().map(|i| (i.id, i.name)).collect();
            for l in o.lines {
                let (Some(name), Some(v)) = (names.get(&l.id), l.primary_value) else {
                    continue;
                };
                if v > 0.0 {
                    entries.push(PriceEntry {
                        name: name.clone(),
                        base_type: None,
                        variant: None,
                        category: category.clone(),
                        value: v,
                        confidence: l.volume_primary_value.unwrap_or(0.0),
                    });
                }
            }
        }
        let primary = core.as_ref().map(|c| c.primary.clone()).unwrap_or_else(|| {
            match b.game {
                Game::Poe1 => "chaos",
                Game::Poe2 => "divine",
            }
            .to_string()
        });
        for (category, o) in b.stash {
            if core.is_none() && o.core.is_some() {
                core = o.core;
            }
            for l in o.lines {
                if l.corrupted == Some(true) {
                    continue;
                }
                // PoE2 có primaryValue; PoE1 ghi riêng chaosValue/divineValue.
                let v = l.primary_value.or(match primary.as_str() {
                    "chaos" => l.chaos_value,
                    "divine" => l.divine_value,
                    _ => None,
                });
                let Some(v) = v.filter(|v| *v > 0.0) else {
                    continue;
                };
                entries.push(PriceEntry {
                    name: l.name,
                    base_type: l.base_type,
                    variant: l.variant.filter(|v| !v.is_empty()),
                    category: l.category.unwrap_or_else(|| category.clone()),
                    value: v,
                    confidence: l.listing_count.unwrap_or(0.0),
                });
            }
        }
        let rates = core.map(|c| c.rates).unwrap_or_default();
        Ok(PriceTable {
            league: b.league,
            primary,
            secondary: Some(
                match b.game {
                    Game::Poe1 => "divine",
                    Game::Poe2 => "exalted",
                }
                .to_string(),
            ),
            rates,
            updated_at: b.fetched_at,
            source: ninja_source(),
            entries,
        })
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Bundle {
    game: Game,
    league: String,
    fetched_at: String,
    #[serde(default)]
    exchange: HashMap<String, ExchangeOverview>,
    #[serde(default)]
    stash: HashMap<String, StashOverview>,
}

#[derive(Deserialize)]
struct Core {
    primary: String,
    #[serde(default)]
    rates: HashMap<String, f64>,
}

#[derive(Deserialize)]
struct ExchangeOverview {
    core: Option<Core>,
    #[serde(default)]
    lines: Vec<ExchangeLine>,
    #[serde(default)]
    items: Vec<ExchangeItem>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ExchangeLine {
    id: String,
    primary_value: Option<f64>,
    volume_primary_value: Option<f64>,
}

#[derive(Deserialize)]
struct ExchangeItem {
    id: String,
    name: String,
}

#[derive(Deserialize)]
struct StashOverview {
    core: Option<Core>,
    #[serde(default)]
    lines: Vec<StashLine>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct StashLine {
    name: String,
    base_type: Option<String>,
    variant: Option<String>,
    category: Option<String>,
    primary_value: Option<f64>,
    chaos_value: Option<f64>,
    divine_value: Option<f64>,
    listing_count: Option<f64>,
    corrupted: Option<bool>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use runeglass_parser::{parse_item, Game};

    const TABLE: &str = r#"{"game":"poe2","league":"Standard","primary":"divine","secondary":"exalted","rates":{"exalted":150.0,"chaos":27.0},
      "updatedAt":"2026-12-15T13:00:00.000Z","entries":[
      {"name":"Kalandra's Touch","baseType":"Ring","category":"Ring","value":25.0,"confidence":40},
      {"name":"Exalted Orb","category":"Currency","value":0.00667,"confidence":9000}]}"#;

    #[test]
    fn unique_and_currency() {
        let t: PriceTable = serde_json::from_str(TABLE).unwrap();
        let uniq = parse_item(
            "Item Class: Rings\nRarity: Unique\nKalandra's Touch\nRing\n",
            Game::Poe2,
        )
        .unwrap();
        let p = t.lookup(&uniq).unwrap();
        assert_eq!(p.value, 25.0);
        assert_eq!(p.secondary_value, Some(3750.0));

        let ex = parse_item("Item Class: Stackable Currency\nRarity: Currency\nExalted Orb\n--------\nStack Size: 3/20\n", Game::Poe2)
            .unwrap();
        assert_eq!(t.lookup(&ex).unwrap().category, "Currency");

        let rare = parse_item("Item Class: Rings\nRarity: Rare\nX\nRing\n", Game::Poe2).unwrap();
        assert!(t.lookup(&rare).is_none());
    }
}
