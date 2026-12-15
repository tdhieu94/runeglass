//! Bảng giá gộp do backend Runeglass trả về (nguồn gốc: poe.ninja).

use runeglass_parser::{ParsedItem, Rarity};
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
    pub primary: String,
    pub rates: HashMap<String, f64>,
    pub updated_at: String,
    pub entries: Vec<PriceEntry>,
}

/// Giá tham khảo của một item, quy đổi sẵn.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct PriceRef {
    pub primary: String,
    pub value: f64,
    /// Giá quy ra Exalted Orb nếu bảng có tỷ giá.
    pub exalted: Option<f64>,
    pub confidence: f64,
    pub category: String,
    pub updated_at: String,
}

impl PriceTable {
    pub fn lookup(&self, item: &ParsedItem) -> Option<PriceRef> {
        // Rare/magic/normal không có giá cố định: phải tìm trên trade.
        let entry = match item.rarity {
            Rarity::Unique => self
                .entries
                .iter()
                .filter(|e| e.name == item.name)
                .find(|e| e.base_type.as_deref().is_none_or(|b| b == item.base_type)),
            Rarity::Rare | Rarity::Magic | Rarity::Normal => None,
            _ => self
                .entries
                .iter()
                .find(|e| e.name == item.base_type || e.name == item.name),
        }?;
        Some(PriceRef {
            primary: self.primary.clone(),
            value: entry.value,
            exalted: self.rates.get("exalted").map(|r| entry.value * r),
            confidence: entry.confidence,
            category: entry.category.clone(),
            updated_at: self.updated_at.clone(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use runeglass_parser::{parse_item, Game};

    const TABLE: &str = r#"{"game":"poe2","league":"Standard","primary":"divine","rates":{"exalted":150.0,"chaos":27.0},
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
        assert_eq!(p.exalted, Some(3750.0));

        let ex = parse_item("Item Class: Stackable Currency\nRarity: Currency\nExalted Orb\n--------\nStack Size: 3/20\n", Game::Poe2)
            .unwrap();
        assert_eq!(t.lookup(&ex).unwrap().category, "Currency");

        let rare = parse_item("Item Class: Rings\nRarity: Rare\nX\nRing\n", Game::Poe2).unwrap();
        assert!(t.lookup(&rare).is_none());
    }
}
