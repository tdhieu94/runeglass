//! Thêm khối tô sáng theo giá (poe.ninja) vào đầu một loot filter có sẵn.
//! Game dùng khối Show/Hide đầu tiên khớp với item, nên khối thêm ở đầu sẽ thắng
//! khối của filter gốc cho đúng những item đắt; mọi item khác giữ nguyên như filter gốc.

use crate::PriceTable;
use std::collections::{BTreeMap, BTreeSet};

/// Bỏ các dòng giá quá ít dữ liệu để tránh tô sáng nhầm.
const MIN_CONFIDENCE: f64 = 5.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Tier {
    High,
    Mid,
}

struct Style {
    title: &'static str,
    lines: &'static [&'static str],
}

fn style(t: Tier) -> Style {
    match t {
        Tier::High => Style {
            title: "rất đắt",
            lines: &[
                "SetFontSize 45",
                "SetTextColor 255 255 255 255",
                "SetBorderColor 255 40 40 255",
                "SetBackgroundColor 200 0 0 255",
                "PlayAlertSound 6 300",
                "PlayEffect Red",
                "MinimapIcon 0 Red Star",
            ],
        },
        Tier::Mid => Style {
            title: "đáng nhặt",
            lines: &[
                "SetFontSize 40",
                "SetTextColor 0 0 0 255",
                "SetBorderColor 0 0 0 255",
                "SetBackgroundColor 255 207 0 255",
                "PlayAlertSound 2 200",
                "PlayEffect Yellow",
                "MinimapIcon 1 Yellow Circle",
            ],
        },
    }
}

fn tier(v: f64, min: f64, high: f64) -> Option<Tier> {
    if v >= high {
        Some(Tier::High)
    } else if v >= min {
        Some(Tier::Mid)
    } else {
        None
    }
}

fn quote_list(names: &BTreeSet<String>) -> String {
    names
        .iter()
        .map(|n| format!("\"{n}\""))
        .collect::<Vec<_>>()
        .join(" ")
}

/// Sinh các khối filter. `min`, `high` tính theo đơn vị primary của bảng giá.
pub fn price_blocks(table: &PriceTable, min: f64, high: f64) -> String {
    let ok = |n: &str| !n.is_empty() && !n.contains('"');
    // Item thường (currency, fragment, div card…): khớp theo tên.
    let mut plain: BTreeMap<Tier, BTreeSet<String>> = BTreeMap::new();
    // Unique: filter chỉ khớp được base, nên lấy giá RẺ NHẤT trong các unique cùng base.
    let mut unique_min: BTreeMap<String, f64> = BTreeMap::new();
    for e in table
        .entries
        .iter()
        .filter(|e| e.confidence >= MIN_CONFIDENCE)
    {
        match &e.base_type {
            Some(base) if ok(base) => {
                let m = unique_min.entry(base.clone()).or_insert(f64::MAX);
                *m = m.min(e.value);
            }
            Some(_) => {}
            None if ok(&e.name) => {
                if let Some(t) = tier(e.value, min, high) {
                    plain.entry(t).or_default().insert(e.name.clone());
                }
            }
            None => {}
        }
    }
    let mut uniques: BTreeMap<Tier, BTreeSet<String>> = BTreeMap::new();
    for (base, v) in unique_min {
        if let Some(t) = tier(v, min, high) {
            uniques.entry(t).or_default().insert(base);
        }
    }

    let mut out = format!(
        "# ==== Runeglass: tô sáng theo giá poe.ninja ====\n\
         # League: {} · cập nhật: {} · ngưỡng: {} / {} {}\n\
         # Tạo lại file này trong Runeglass để cập nhật giá. Phần sau khối này là filter gốc.\n\n",
        table.league, table.updated_at, min, high, table.primary
    );
    for t in [Tier::High, Tier::Mid] {
        let s = style(t);
        if let Some(names) = plain.get(&t) {
            out.push_str(&format!("Show # Runeglass: {}\n", s.title));
            out.push_str(&format!("    BaseType == {}\n", quote_list(names)));
            for l in s.lines {
                out.push_str(&format!("    {l}\n"));
            }
            out.push('\n');
        }
        if let Some(bases) = uniques.get(&t) {
            out.push_str(&format!("Show # Runeglass: unique {}\n", s.title));
            out.push_str("    Rarity Unique\n");
            out.push_str(&format!("    BaseType == {}\n", quote_list(bases)));
            for l in s.lines {
                out.push_str(&format!("    {l}\n"));
            }
            out.push('\n');
        }
    }
    out.push_str("# ==== Hết phần Runeglass ====\n\n");
    out
}

/// Ghép khối giá vào đầu filter gốc (bỏ phần Runeglass cũ nếu filter gốc đã có).
pub fn with_price_blocks(original: &str, blocks: &str) -> String {
    let original = match original.find("# ==== Hết phần Runeglass ====") {
        Some(i) => original[i..]
            .split_once('\n')
            .map(|(_, rest)| rest.trim_start_matches('\n'))
            .unwrap_or(""),
        None => original.trim_start_matches('\u{feff}'),
    };
    format!("{blocks}{original}")
}

#[cfg(test)]
mod tests {
    use super::*;

    const TABLE: &str = r#"{"league":"Standard","primary":"chaos","secondary":"divine","rates":{"divine":0.005},"updatedAt":"2026-12-16","entries":[
      {"name":"Divine Orb","category":"Currency","value":200.0,"confidence":9000},
      {"name":"Chaos Orb","category":"Currency","value":1.0,"confidence":9000},
      {"name":"The Doctor","category":"DivinationCard","value":50.0,"confidence":30},
      {"name":"Rare Thing","category":"Currency","value":999.0,"confidence":1},
      {"name":"Mageblood","baseType":"Heavy Belt","category":"UniqueAccessory","value":30000.0,"confidence":90},
      {"name":"Headhunter","baseType":"Leather Belt","category":"UniqueAccessory","value":5000.0,"confidence":90},
      {"name":"Cheap Belt","baseType":"Leather Belt","category":"UniqueAccessory","value":1.0,"confidence":90},
      {"name":"Bad \"Name","category":"Currency","value":500.0,"confidence":90}]}"#;

    #[test]
    fn tiers_and_unique_bases() {
        let t: PriceTable = serde_json::from_str(TABLE).unwrap();
        let b = price_blocks(&t, 20.0, 150.0);
        assert!(b.contains("Show # Runeglass: rất đắt\n    BaseType == \"Divine Orb\"\n"));
        assert!(b.contains("Show # Runeglass: đáng nhặt\n    BaseType == \"The Doctor\"\n"));
        assert!(b.contains("Rarity Unique\n    BaseType == \"Heavy Belt\"\n"));
        // Leather Belt có unique rẻ: không tô sáng cả base.
        assert!(!b.contains("Leather Belt"));
        // Ít dữ liệu hoặc tên có dấu ngoặc kép: bỏ qua.
        assert!(!b.contains("Rare Thing") && !b.contains("Bad"));
        assert!(!b.contains("Chaos Orb"));
        // Khối "rất đắt" đứng trước "đáng nhặt".
        assert!(b.find("rất đắt").unwrap() < b.find("đáng nhặt").unwrap());
    }

    #[test]
    fn prepend_is_idempotent() {
        let t: PriceTable = serde_json::from_str(TABLE).unwrap();
        let orig = "\u{feff}Show\n    Class \"Currency\"\n";
        let once = with_price_blocks(orig, &price_blocks(&t, 20.0, 150.0));
        assert!(once.ends_with("Show\n    Class \"Currency\"\n"));
        let twice = with_price_blocks(&once, &price_blocks(&t, 10.0, 150.0));
        assert_eq!(twice.matches("==== Runeglass").count(), 1);
        assert!(twice.contains("ngưỡng: 10 / 150"));
        assert!(twice.ends_with("Show\n    Class \"Currency\"\n"));
    }
}
