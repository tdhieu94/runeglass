//! Kiến thức trang bị: affix nào ra được trên loại đồ nào, ở item level nào.
//! Dữ liệu do `Engine::items` xuất từ Path of Building đang cài.

use serde::Deserialize;
use std::collections::BTreeMap;

#[derive(Debug, Clone, Deserialize)]
pub struct Base {
    pub name: String,
    #[serde(rename = "type")]
    pub kind: String,
    #[serde(default)]
    pub sub: Option<String>,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub implicit: Option<String>,
    pub level: u32,
    #[serde(default)]
    pub str: Option<u32>,
    #[serde(default)]
    pub dex: Option<u32>,
    #[serde(default)]
    pub int: Option<u32>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
pub enum Side {
    Prefix,
    Suffix,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Affix {
    pub id: String,
    /// Nhóm đồ dùng chung bảng affix: "Item", "Jewel", "Flask", "Charm".
    pub pool: String,
    pub kind: Side,
    pub name: String,
    pub lines: Vec<String>,
    /// Item level thấp nhất để ra affix này.
    pub level: u32,
    /// Một món chỉ có một affix của mỗi nhóm.
    pub group: String,
    #[serde(default)]
    pub tags: Vec<String>,
    /// Tag của loại đồ và 1/0 = ra được hay không. Tag khớp đầu tiên quyết định. Không phải tỉ lệ ra.
    #[serde(rename = "where")]
    pub places: Vec<(String, f64)>,
    /// Dòng PoB không hiểu: tính DPS bằng 0 nhưng không có nghĩa là vô dụng.
    #[serde(default)]
    pub unknown: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Unique {
    pub name: String,
    pub base: String,
    #[serde(default)]
    pub level: Option<u32>,
    pub lines: Vec<String>,
    #[serde(default)]
    pub unknown: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Items {
    pub bases: Vec<Base>,
    pub affixes: Vec<Affix>,
    pub uniques: Vec<Unique>,
}

impl Base {
    fn pool(&self) -> &str {
        match self.kind.as_str() {
            "Jewel" | "Flask" | "Charm" | "Prospero's Coin" | "Transcendent Limb" => &self.kind,
            _ => "Item",
        }
    }

    /// Số prefix (và cũng là số suffix) tối đa của đồ Rare.
    pub fn rare_side(&self) -> usize {
        if self.kind == "Jewel" {
            2
        } else {
            3
        }
    }
}

impl Affix {
    pub fn fits(&self, base: &Base) -> bool {
        self.pool == base.pool()
            && self
                .places
                .iter()
                .find(|(tag, _)| base.tags.contains(tag))
                .is_some_and(|(_, on)| *on > 0.0)
    }
}

impl Items {
    pub fn parse(json: &str) -> Result<Items, serde_json::Error> {
        serde_json::from_str(json)
    }

    pub fn base(&self, name: &str) -> Option<&Base> {
        self.bases.iter().find(|b| b.name == name)
    }

    /// Bậc cao nhất của từng nhóm affix ra được trên `base` ở `item_level`.
    pub fn best_affixes(&self, base: &Base, item_level: u32) -> Vec<&Affix> {
        let mut best: BTreeMap<(Side, &str), &Affix> = BTreeMap::new();
        for a in self
            .affixes
            .iter()
            .filter(|a| a.level <= item_level && a.fits(base))
        {
            let e = best.entry((a.kind, &a.group)).or_insert(a);
            if a.level > e.level {
                *e = a;
            }
        }
        best.into_values().collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn best_tier_by_place_and_item_level() {
        let i = Items::parse(
            r#"{"bases":[{"name":"Iron Ring","type":"Ring","tags":["default","ring"],"level":1},
                {"name":"Ruby","type":"Jewel","tags":["default","ring"],"level":1}],
              "uniques":[],
              "affixes":[
                {"id":"Life1","pool":"Item","kind":"Prefix","name":"Hale","lines":["+10 to maximum Life"],"level":1,"group":"Life","where":[["ring",1],["default",0]]},
                {"id":"Life2","pool":"Item","kind":"Prefix","name":"Healthy","lines":["+20 to maximum Life"],"level":20,"group":"Life","where":[["ring",1],["default",0]]},
                {"id":"Life3","pool":"Item","kind":"Prefix","name":"Robust","lines":["+30 to maximum Life"],"level":60,"group":"Life","where":[["ring",1],["default",0]]},
                {"id":"Speed","pool":"Item","kind":"Suffix","name":"Fast","lines":["x"],"level":1,"group":"Speed","where":[["ring",0],["default",1]]},
                {"id":"Str1","pool":"Item","kind":"Suffix","name":"Brute","lines":["+5 to Strength"],"level":1,"group":"Strength","where":[["default",1]]}]}"#,
        )
        .unwrap();
        let ring = i.base("Iron Ring").unwrap();
        let ids = |lv| -> Vec<&str> {
            i.best_affixes(ring, lv)
                .iter()
                .map(|a| a.id.as_str())
                .collect()
        };
        assert_eq!(ids(30), ["Life2", "Str1"]);
        assert_eq!(ids(80), ["Life3", "Str1"]);
        assert_eq!(ring.rare_side(), 3);
        // Jewel có bảng affix riêng.
        let jewel = i.base("Ruby").unwrap();
        assert!(i.best_affixes(jewel, 80).is_empty());
        assert_eq!(jewel.rare_side(), 2);
    }
}
