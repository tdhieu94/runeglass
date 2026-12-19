//! Dòng mod cần tìm cho từng ô đồ: trọng số do PoB tính (cách tính nút Trade của PoB2),
//! nhãn Cần / Có ích, và truy vấn trade "Weighted Sum" giống PoB tạo.

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

/// Một dòng mod và giá trị của nó với build.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ModWeight {
    /// Id stat của trade, ví dụ "explicit.stat_3299347043".
    pub id: String,
    /// Chữ của dòng mod theo trade, "#" là chỗ số.
    pub text: String,
    /// Trọng số cho mỗi 1 đơn vị giá trị (dùng trong Weighted Sum).
    pub weight: f64,
    /// Build tăng bao nhiêu với giá trị roll trung bình (thang PoB, 1000 = gấp đôi).
    pub gain: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SlotWeights {
    /// Tên ô theo PoB.
    pub slot: String,
    #[serde(default)]
    pub item: Option<String>,
    /// Base dùng để thử mod.
    pub base: String,
    /// Loại đồ trên trade, ví dụ "armour.helmet".
    pub category: String,
    /// Giá trị món đang mặc (cùng thang với gain).
    #[serde(default)]
    pub current: f64,
    #[serde(default)]
    pub mods: Vec<ModWeight>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Weights {
    #[serde(default)]
    pub slots: Vec<SlotWeights>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Need {
    /// Nhóm đầu: ít nhất một nửa giá trị dòng tốt nhất.
    Need,
    Useful,
}

/// Dòng hiển thị: gộp các id cùng chữ (explicit và implicit), xếp theo giá trị.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Line {
    pub text: String,
    pub gain: f64,
    pub need: Need,
    pub ids: Vec<String>,
}

/// Các dòng để hiển thị cho một ô.
pub fn lines(s: &SlotWeights) -> Vec<Line> {
    let mut out: Vec<Line> = Vec::new();
    for m in &s.mods {
        if m.gain <= 0.0 {
            continue;
        }
        if let Some(l) = out.iter_mut().find(|l| l.text == m.text) {
            l.gain = l.gain.max(m.gain);
            l.ids.push(m.id.clone());
        } else {
            out.push(Line {
                text: m.text.clone(),
                gain: m.gain,
                need: Need::Useful,
                ids: vec![m.id.clone()],
            });
        }
    }
    out.sort_by(|a, b| b.gain.total_cmp(&a.gain));
    let top = out.first().map(|l| l.gain).unwrap_or(0.0);
    for l in &mut out {
        if l.gain >= top * 0.5 {
            l.need = Need::Need;
        }
    }
    out
}

/// Truy vấn trade PoE2: đồ không phải unique cùng loại, nhóm Weighted Sum với các dòng mod.
/// Ngưỡng tối thiểu = một nửa giá trị món đang mặc, như PoB. `max_level` lọc đồ mặc được.
pub fn trade_query(s: &SlotWeights, max_level: Option<u32>) -> Value {
    let mut filters = json!({
        "type_filters": { "filters": {
            "category": { "option": s.category },
            "rarity": { "option": "nonunique" }
        }},
        "misc_filters": { "disabled": false, "filters": { "mirrored": false } }
    });
    if let Some(lv) = max_level.filter(|l| *l > 0) {
        filters["req_filters"] = json!({ "disabled": false, "filters": { "lvl": { "max": lv } } });
    }
    // Trade giới hạn độ phức tạp 200 mỗi truy vấn; như PoB, chừa phần cho các bộ lọc khác.
    let mut budget: i32 = 200 - 54 - 4 - 4 - 3 - if max_level.is_some() { 3 } else { 0 };
    let mut stats = Vec::new();
    for m in s.mods.iter().filter(|m| m.weight > 0.0) {
        if budget < 8 {
            break;
        }
        budget -= 4;
        stats.push(json!({ "id": m.id, "value": { "weight": m.weight } }));
    }
    let mut weight = json!({ "type": "weight", "filters": stats });
    if s.current > 0.0 {
        weight["value"] = json!({ "min": s.current * 0.5 });
    }
    json!({
        "query": {
            "status": { "option": "online" },
            "filters": filters,
            "stats": [weight]
        },
        "sort": { "statgroup.0": "desc" }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn slot() -> SlotWeights {
        let m = |id: &str, text: &str, weight: f64, gain: f64| ModWeight {
            id: id.into(),
            text: text.into(),
            weight,
            gain,
        };
        SlotWeights {
            slot: "Helmet".into(),
            item: Some("Doom Crown".into()),
            base: "Runeforged Sorcerous Tiara".into(),
            category: "armour.helmet".into(),
            current: 60.0,
            mods: vec![
                m("explicit.stat_1", "# to maximum Life", 0.43, 40.0),
                m(
                    "explicit.stat_2",
                    "#% increased Critical Hit Chance",
                    1.6,
                    36.0,
                ),
                m(
                    "implicit.stat_2",
                    "#% increased Critical Hit Chance",
                    1.5,
                    30.0,
                ),
                m("explicit.stat_3", "#% to Cold Resistance", 0.9, 19.0),
            ],
        }
    }

    #[test]
    fn lines_merge_same_text_and_label_top_half() {
        let l = lines(&slot());
        assert_eq!(l.len(), 3);
        assert_eq!(l[0].text, "# to maximum Life");
        assert_eq!(l[1].ids, vec!["explicit.stat_2", "implicit.stat_2"]);
        assert_eq!(l[1].need, Need::Need);
        // 19 < 40 / 2
        assert_eq!(l[2].need, Need::Useful);
    }

    #[test]
    fn query_matches_pob_shape() {
        let q = trade_query(&slot(), Some(70));
        let f = &q["query"]["filters"];
        assert_eq!(
            f["type_filters"]["filters"]["category"]["option"],
            "armour.helmet"
        );
        assert_eq!(
            f["type_filters"]["filters"]["rarity"]["option"],
            "nonunique"
        );
        assert_eq!(f["req_filters"]["filters"]["lvl"]["max"], 70);
        let w = &q["query"]["stats"][0];
        assert_eq!(w["type"], "weight");
        assert_eq!(w["value"]["min"], 30.0);
        assert_eq!(w["filters"].as_array().unwrap().len(), 4);
        assert_eq!(w["filters"][0]["value"]["weight"], 0.43);
        assert_eq!(q["sort"]["statgroup.0"], "desc");
    }

    #[test]
    fn query_respects_complexity_budget() {
        let mut s = slot();
        s.current = 0.0;
        s.mods = (0..80)
            .map(|i| ModWeight {
                id: format!("explicit.stat_{i}"),
                text: format!("mod {i}"),
                weight: 1.0,
                gain: 1.0,
            })
            .collect();
        let q = trade_query(&s, None);
        let n = q["query"]["stats"][0]["filters"].as_array().unwrap().len();
        assert!(n * 4 <= 200 - 54 - 4 - 4 - 3, "{n}");
        assert!(q["query"]["stats"][0].get("value").is_none());
        assert!(q["query"]["filters"].get("req_filters").is_none());
    }
}
