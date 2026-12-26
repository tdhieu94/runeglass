use crate::{
    shopping::{class_category, stat_id},
    worth::{worth, Mark},
    StatIndex,
};
use runeglass_parser::{pseudo_stats, ModKind, ParsedItem, Rarity};
use serde_json::{json, Value};

/// Một bộ lọc stat người dùng bật/tắt trong panel overlay.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct StatFilter {
    pub id: String,
    pub label: String,
    pub value: f64,
    pub min: Option<f64>,
    pub enabled: bool,
}

#[derive(Debug, Clone)]
pub struct SearchOptions {
    /// Hệ số điền sẵn giá trị min thấp hơn giá trị thật, ví dụ 0.9.
    pub min_ratio: f64,
    pub online_only: bool,
    /// Số dòng đang bật mà món phải khớp; None hoặc lớn hơn số dòng bật là phải khớp hết.
    pub need: Option<usize>,
}

impl Default for SearchOptions {
    fn default() -> Self {
        Self {
            min_ratio: 0.9,
            online_only: true,
            need: None,
        }
    }
}

fn kind_key(k: ModKind) -> &'static str {
    match k {
        ModKind::Explicit => "explicit",
        ModKind::Implicit => "implicit",
        ModKind::Enchant => "enchant",
        ModKind::Rune => "rune",
        ModKind::Crafted => "crafted",
        ModKind::Fractured => "fractured",
        ModKind::Desecrated => "desecrated",
    }
}

/// Dòng này đã nằm trong bộ lọc tổng kháng hoặc tổng máu.
fn in_pseudo(template: &str) -> bool {
    template.contains("maximum Life") && !template.contains('%')
        || template.contains("Resistance")
            && template.contains("% to ")
            && !template.contains("maximum")
}

/// Gợi ý bộ lọc mặc định. Đồ rare và magic mặc được: bật sẵn các dòng tạo nên giá trị món đồ, để
/// trang trade mở ra là đã lọc. Unique tìm theo tên và waystone, currency... thì dòng mod tắt sẵn.
pub fn default_filters(
    item: &ParsedItem,
    stats: &StatIndex,
    opts: &SearchOptions,
) -> Vec<StatFilter> {
    let mut out: Vec<StatFilter> = pseudo_stats(item)
        .into_iter()
        .map(|p| StatFilter {
            id: format!("pseudo.{}", p.id),
            label: p.label.replace('#', &p.value.to_string()),
            value: p.value,
            min: Some((p.value * opts.min_ratio).floor()),
            // Tổng mọi kháng đã gồm tổng kháng nguyên tố, chỉ bật một trong hai.
            enabled: p.id != "pseudo_total_resistance",
        })
        .collect();
    if !out.iter().any(|f| f.id.ends_with("elemental_resistance")) {
        out.iter_mut().for_each(|f| f.enabled = true);
    }
    let category = class_category(&item.item_class);
    let gear = matches!(item.rarity, Rarity::Rare | Rarity::Magic) && category.is_some();
    // Dòng rác không làm nên giá: tìm kèm nó thì sót những món giống vậy đang bán.
    let marks = worth(item).map(|w| w.marks).unwrap_or_default();
    for (i, m) in item.mods.iter().enumerate() {
        if m.values.is_empty() {
            continue;
        }
        // "Adds # to #": trang trade lọc theo trung bình hai số.
        let v = m.values.iter().sum::<f64>() / m.values.len() as f64;
        let kind = kind_key(m.kind);
        // Khớp như trang trade: bỏ `+`, thêm `(Local)` cho mod cục bộ của giáp/vũ khí,
        // và "reduced" tính là "increased" với giá trị âm.
        let found = stat_id(category, stats, kind, &m.template)
            .map(|id| (id, v))
            .or_else(|| {
                let inc = m.template.replace(" reduced ", " increased ");
                (inc != m.template)
                    .then(|| stat_id(category, stats, kind, &inc).map(|id| (id, -v)))
                    .flatten()
            });
        if let Some((id, value)) = found {
            out.push(StatFilter {
                id: id.to_string(),
                label: m.text.clone(),
                value,
                // Giá trị âm (reduced): không điền sẵn min, để người chơi tự chọn.
                min: (value >= 0.0).then(|| (value * opts.min_ratio).floor()),
                enabled: gear
                    && value > 0.0
                    && marks.get(i) != Some(&Some(Mark::Junk))
                    && !in_pseudo(&m.template)
                    && matches!(
                        m.kind,
                        ModKind::Explicit
                            | ModKind::Crafted
                            | ModKind::Fractured
                            | ModKind::Desecrated
                    ),
            });
        }
    }
    out
}

/// Dựng body JSON cho POST tìm kiếm. Dòng đang tắt vẫn được gửi ở trạng thái tắt, nên trên trang
/// trade người chơi chỉ cần bấm bật, không phải tìm lại dòng đó.
pub fn build_search(item: &ParsedItem, filters: &[StatFilter], opts: &SearchOptions) -> Value {
    let on = filters.iter().filter(|f| f.enabled).count();
    let mut group = json!({
        "type": "and",
        "filters": filters.iter().map(|f| {
            let mut value = serde_json::Map::new();
            if let Some(min) = f.min { value.insert("min".into(), json!(min)); }
            json!({ "id": f.id, "value": value, "disabled": !f.enabled })
        }).collect::<Vec<_>>()
    });
    if let Some(n) = opts.need.filter(|n| *n < on) {
        group["type"] = json!("count");
        group["value"] = json!({ "min": n.max(1) });
    }
    let mut query = json!({
        "status": { "option": if opts.online_only { "online" } else { "any" } },
        "stats": [group]
    });
    match item.rarity {
        Rarity::Unique => {
            query["name"] = json!(item.name);
            query["type"] = json!(item.base_type);
        }
        Rarity::Magic | Rarity::Normal => {
            query["type"] = json!(item.base_type);
        }
        Rarity::Rare => {
            // Rare: tìm theo loại đồ và stat, không theo tên ngẫu nhiên hay base cụ thể.
            if let Some(c) = class_category(&item.item_class) {
                query["filters"] = json!({ "type_filters": { "filters": {
                    "category": { "option": c },
                    "rarity": { "option": "nonunique" }
                }}});
            }
        }
        _ => {
            query["type"] = json!(item.base_type);
        }
    }
    let mut misc = serde_json::Map::new();
    if item.corrupted {
        misc.insert("corrupted".into(), json!({ "option": "true" }));
    }
    // PoE1: influence là bộ lọc riêng trên trade site.
    if item.game == runeglass_parser::Game::Poe1 {
        for inf in &item.influences {
            let key = match inf.as_str() {
                "Shaper" => "shaper_item",
                "Elder" => "elder_item",
                "Crusader" => "crusader_item",
                "Hunter" => "hunter_item",
                "Redeemer" => "redeemer_item",
                "Warlord" => "warlord_item",
                "Synthesised" => "synthesised_item",
                "Fractured" => "fractured_item",
                _ => continue,
            };
            misc.insert(key.into(), json!({ "option": "true" }));
        }
    }
    if !misc.is_empty() {
        query["filters"]["misc_filters"] = json!({ "filters": misc });
    }
    json!({ "query": query, "sort": { "price": "asc" } })
}

#[cfg(test)]
mod tests {
    use super::*;
    use runeglass_parser::{parse_item, Game};

    #[test]
    fn junk_lines_are_not_searched() {
        let stats = StatIndex::from_json(
            r##"{"result":[{"entries":[
            {"id":"explicit.ms","text":"#% increased Movement Speed","type":"explicit"},
            {"id":"explicit.stun","text":"+# to Stun Threshold","type":"explicit"}]}]}"##,
        )
        .unwrap();
        let item = parse_item(
            "Item Class: Boots\nRarity: Rare\nDoom Track\nRough Greaves\n--------\nItem Level: 81\n--------\n30% increased Movement Speed\n+90 to Stun Threshold\n",
            Game::Poe2,
        )
        .unwrap();
        let on: Vec<bool> = default_filters(&item, &stats, &SearchOptions::default())
            .iter()
            .map(|f| f.enabled)
            .collect();
        assert_eq!(on, [true, false]);
    }

    const RING: &str = "Item Class: Rings\nRarity: Rare\nRapture Band\nAmethyst Ring\n--------\nItem Level: 81\n--------\n+38% to Fire Resistance\n+32% to Cold Resistance\n+68 to maximum Life\n";

    #[test]
    fn local_and_reduced_mods_get_filters() {
        let stats = StatIndex::from_json(
            r##"{"result":[{"label":"Explicit","entries":[
            {"id":"explicit.local_es","text":"+# to maximum Energy Shield (Local)","type":"explicit"},
            {"id":"explicit.local_es_pct","text":"#% increased Energy Shield (Local)","type":"explicit"},
            {"id":"explicit.attr_req","text":"#% increased Attribute Requirements","type":"explicit"},
            {"id":"explicit.life","text":"+# to maximum Life","type":"explicit"}]}]}"##,
        )
        .unwrap();
        let helm = parse_item(
            "Item Class: Helmets\nRarity: Rare\nDoom Crown\nRunic Tiara\n--------\nItem Level: 81\n--------\n+45 to maximum Energy Shield\n60% increased Energy Shield\n15% reduced Attribute Requirements\n+62 to maximum Life\n",
            Game::Poe2,
        )
        .unwrap();
        let f = default_filters(&helm, &stats, &SearchOptions::default());
        let ids: Vec<&str> = f.iter().map(|x| x.id.as_str()).collect();
        assert!(ids.contains(&"explicit.local_es"), "{ids:?}");
        assert!(ids.contains(&"explicit.local_es_pct"), "{ids:?}");
        assert!(ids.contains(&"explicit.life"), "{ids:?}");
        let req = f.iter().find(|x| x.id == "explicit.attr_req").unwrap();
        assert_eq!(req.value, -15.0);
        assert_eq!(req.min, None);
    }

    #[test]
    fn rare_uses_pseudo_filters() {
        let item = parse_item(RING, Game::Poe2).unwrap();
        let filters = default_filters(&item, &StatIndex::default(), &SearchOptions::default());
        assert_eq!(filters[0].id, "pseudo.pseudo_total_elemental_resistance");
        assert_eq!(filters[0].min, Some(63.0));
        let body = build_search(&item, &filters, &SearchOptions::default());
        assert_eq!(body["query"]["status"]["option"], "online");
        assert!(body["query"].get("name").is_none());
        assert_eq!(
            body["query"]["stats"][0]["filters"][0]["value"]["min"],
            63.0
        );
        assert_eq!(body["sort"]["price"], "asc");
    }

    #[test]
    fn magic_uses_base_type_and_poe1_influence() {
        let magic = parse_item(
            "Item Class: Rings\nRarity: Magic\nGlowing Iron Ring of the Whale\n--------\n+12 to maximum Life\n",
            Game::Poe2,
        )
        .unwrap();
        let body = build_search(&magic, &[], &SearchOptions::default());
        assert_eq!(body["query"]["type"], "Iron Ring");

        let rare = parse_item(
            "Item Class: Helmets\nRarity: Rare\nHavoc Crown\nHubris Circlet\n--------\n+80 to maximum Life\n--------\nShaper Item\n--------\nCorrupted\n",
            Game::Poe1,
        )
        .unwrap();
        let body = build_search(&rare, &[], &SearchOptions::default());
        let misc = &body["query"]["filters"]["misc_filters"]["filters"];
        assert_eq!(misc["shaper_item"]["option"], "true");
        assert_eq!(misc["corrupted"]["option"], "true");
        assert!(body["query"].get("type").is_none());
    }

    #[test]
    fn mod_filters_from_stat_index() {
        let item = parse_item(RING, Game::Poe2).unwrap();
        let json = r##"{"result":[{"id":"explicit","label":"Explicit","entries":[
            {"id":"explicit.stat_life","text":"+# to maximum Life","type":"explicit"}]}]}"##;
        let idx = StatIndex::from_json(json).unwrap();
        let filters = default_filters(&item, &idx, &SearchOptions::default());
        let life = filters
            .iter()
            .find(|f| f.id == "explicit.stat_life")
            .unwrap();
        assert_eq!(life.value, 68.0);
        assert_eq!(life.min, Some(61.0));
        // Đã nằm trong tổng máu.
        assert!(!life.enabled);
    }

    /// Mở trang trade là đã lọc: loại đồ, các dòng bật, và dòng tắt vẫn có sẵn.
    #[test]
    fn rare_gear_is_filtered_by_category_and_lines() {
        let stats = StatIndex::from_json(
            r##"{"result":[{"entries":[
            {"id":"explicit.phys","text":"Adds # to # Physical Damage (Local)","type":"explicit"},
            {"id":"explicit.speed_global","text":"#% increased Attack Speed","type":"explicit"},
            {"id":"explicit.speed","text":"#% increased Attack Speed (Local)","type":"explicit"},
            {"id":"explicit.crit","text":"+#% to Critical Hit Chance (Local)","type":"explicit"},
            {"id":"explicit.fire","text":"#% to Fire Resistance","type":"explicit"},
            {"id":"explicit.max","text":"#% to Maximum Fire Resistance","type":"explicit"}]}]}"##,
        )
        .unwrap();
        let text = |rarity: &str, class: &str| {
            format!("Item Class: {class}\nRarity: {rarity}\nDoom Bite\nWarmonger Bow\n--------\nItem Level: 81\n--------\nAdds 20 to 35 Physical Damage\n15% increased Attack Speed\n+4% to Critical Hit Chance\n+30% to Fire Resistance\n--------\nCorrupted\n")
        };
        let item = parse_item(&text("Rare", "Bows"), Game::Poe2).unwrap();
        let filters = default_filters(&item, &stats, &SearchOptions::default());
        let on = |f: &[StatFilter]| -> Vec<String> {
            f.iter()
                .filter(|f| f.enabled)
                .map(|f| f.id.clone())
                .collect()
        };
        assert_eq!(
            on(&filters),
            [
                "pseudo.pseudo_total_elemental_resistance",
                "explicit.phys",
                "explicit.speed",
                "explicit.crit"
            ]
        );
        assert_eq!(filters[1].min, Some(24.0));

        let need = |n| SearchOptions {
            need: Some(n),
            ..Default::default()
        };
        let q = build_search(&item, &filters, &need(3));
        let f = &q["query"]["filters"];
        assert_eq!(
            f["type_filters"]["filters"]["category"]["option"],
            "weapon.bow"
        );
        assert_eq!(f["misc_filters"]["filters"]["corrupted"]["option"], "true");
        let g = &q["query"]["stats"][0];
        assert_eq!(
            (g["type"].as_str(), g["value"]["min"].as_u64()),
            (Some("count"), Some(3))
        );
        assert_eq!(g["filters"].as_array().unwrap().len(), 5);
        assert_eq!(g["filters"][4]["id"], "explicit.fire");
        assert_eq!(g["filters"][4]["disabled"], true);
        // Cần khớp hết thì là nhóm "and" thường.
        let q = build_search(&item, &filters, &need(4));
        assert_eq!(q["query"]["stats"][0]["type"], "and");

        // Unique tìm theo tên, waystone theo loại: dòng mod tắt sẵn.
        for (rarity, class) in [("Unique", "Bows"), ("Rare", "Waystones")] {
            let item = parse_item(&text(rarity, class), Game::Poe2).unwrap();
            let f = default_filters(&item, &stats, &SearchOptions::default());
            assert!(on(&f).iter().all(|id| id.starts_with("pseudo.")), "{class}");
        }
    }

    #[test]
    fn unique_searches_by_name() {
        let text =
            "Item Class: Rings\nRarity: Unique\nKalandra's Touch\nRing\n--------\nItem Level: 79\n";
        let item = parse_item(text, Game::Poe2).unwrap();
        let body = build_search(&item, &[], &SearchOptions::default());
        assert_eq!(body["query"]["name"], "Kalandra's Touch");
        assert_eq!(body["query"]["type"], "Ring");
    }
}
