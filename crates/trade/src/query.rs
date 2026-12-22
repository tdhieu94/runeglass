use crate::StatIndex;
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
}

impl Default for SearchOptions {
    fn default() -> Self {
        Self {
            min_ratio: 0.9,
            online_only: true,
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

/// Gợi ý bộ lọc mặc định cho một item: pseudo bật sẵn, mod lẻ tắt sẵn.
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
            enabled: true,
        })
        .collect();
    for m in &item.mods {
        let Some(&v) = m.values.first() else {
            continue;
        };
        let kind = kind_key(m.kind);
        // Khớp như trang trade: bỏ `+`, thêm `(Local)` cho mod cục bộ của giáp/vũ khí,
        // và "reduced" tính là "increased" với giá trị âm.
        let found = stats
            .lookup_fuzzy(kind, &m.template)
            .map(|id| (id, v))
            .or_else(|| {
                let inc = m.template.replace(" reduced ", " increased ");
                (inc != m.template)
                    .then(|| stats.lookup_fuzzy(kind, &inc).map(|id| (id, -v)))
                    .flatten()
            });
        if let Some((id, value)) = found {
            out.push(StatFilter {
                id: id.to_string(),
                label: m.text.clone(),
                value,
                // Giá trị âm (reduced): không điền sẵn min, để người chơi tự chọn.
                min: (value >= 0.0).then(|| (value * opts.min_ratio).floor()),
                enabled: false,
            });
        }
    }
    out
}

/// Dựng body JSON cho POST tìm kiếm.
pub fn build_search(item: &ParsedItem, filters: &[StatFilter], opts: &SearchOptions) -> Value {
    let mut query = json!({
        "status": { "option": if opts.online_only { "online" } else { "any" } },
        "stats": [{
            "type": "and",
            "filters": filters.iter().filter(|f| f.enabled).map(|f| {
                let mut value = serde_json::Map::new();
                if let Some(min) = f.min { value.insert("min".into(), json!(min)); }
                json!({ "id": f.id, "value": value })
            }).collect::<Vec<_>>()
        }]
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
            // Rare: tìm theo stat, không theo tên ngẫu nhiên hay base cụ thể.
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
        query["filters"] = json!({ "misc_filters": { "filters": misc } });
    }
    json!({ "query": query, "sort": { "price": "asc" } })
}

#[cfg(test)]
mod tests {
    use super::*;
    use runeglass_parser::{parse_item, Game};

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
        assert!(!life.enabled);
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
