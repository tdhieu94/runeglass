use crate::{
    shopping::{class_category, local, stat_id},
    worth::{worth, Mark},
    StatIndex, STATUS,
};
use runeglass_parser::{pseudo_stats, Game, ModKind, ModLine, ParsedItem, Rarity};
use serde_json::{json, Value};

/// Một bộ lọc người dùng bật/tắt trong panel overlay.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct StatFilter {
    /// Id stat của trang trade, hoặc "<nhóm>_filters.<tên>" cho DPS, giáp, item level, level gem...
    pub id: String,
    pub label: String,
    pub value: f64,
    pub min: Option<f64>,
    pub enabled: bool,
    /// Các dòng của món (vị trí trong `ParsedItem::mods`) gộp vào bộ lọc này.
    #[serde(default)]
    pub lines: Vec<usize>,
    /// Dòng quan trọng bỏ sau cùng khi phải nới (3 là quyết định giá).
    #[serde(default)]
    pub weight: u8,
}

impl StatFilter {
    /// Bộ lọc theo thuộc tính món (DPS, item level...): (nhóm, tên).
    fn property(&self) -> Option<(&str, &str)> {
        self.id
            .split_once('.')
            .filter(|(g, _)| g.ends_with("_filters"))
    }
}

/// Số tối thiểu điền sẵn: thấp hơn giá trị thật 10%. Số nhỏ (+3 level, 1.5 crit) giữ nguyên, vì
/// kém một đơn vị đã là món khác hẳn.
fn floor(value: f64) -> f64 {
    if value <= 10.0 {
        value
    } else {
        (value * 0.9).floor()
    }
}

fn kind_keys(k: ModKind) -> &'static [&'static str] {
    match k {
        ModKind::Explicit => &["explicit"],
        ModKind::Implicit => &["implicit"],
        ModKind::Enchant => &["enchant"],
        // Trang trade PoE2 gọi dòng của rune là "augment".
        ModKind::Rune => &["augment", "rune"],
        ModKind::Crafted => &["crafted", "explicit"],
        ModKind::Fractured => &["fractured", "explicit"],
        ModKind::Desecrated => &["desecrated", "explicit"],
    }
}

/// Dòng này đã nằm trong bộ lọc tổng kháng. `elemental`: tổng đang bật là tổng kháng nguyên tố, không gồm chaos.
fn in_pseudo(template: &str, elemental: bool) -> bool {
    !(elemental && template.ends_with("% to Chaos Resistance"))
        && template.contains("Resistance")
        && template.contains("% to ")
        && !template.contains("maximum")
        && !template.contains("Maximum")
}

/// Vũ khí đánh bằng chính nó: giá theo DPS.
fn attack_weapon(category: &str, item: &ParsedItem) -> bool {
    category.starts_with("weapon.")
        && !matches!(category, "weapon.wand" | "weapon.staff" | "weapon.sceptre")
        && item.props.speed > 0.0
}

/// Dòng cục bộ đã tính vào DPS hoặc chỉ số giáp của món.
fn in_property(category: &str, template: &str) -> bool {
    if category.starts_with("weapon.") {
        return template == "#% increased Attack Speed"
            || template == "#% increased Physical Damage"
            || template.starts_with("Adds # to # ") && !template.contains("to Attacks");
    }
    local(category, template)
        && [
            "+# to Armour",
            "+# to Evasion Rating",
            "+# to maximum Energy Shield",
        ]
        .contains(&template)
        || local(category, template)
            && template.starts_with("#% increased ")
            && template["#% increased ".len()..]
                .split([',', ' '])
                .all(|w| {
                    ["", "Armour", "Evasion", "Rating", "and", "Energy", "Shield"].contains(&w)
                })
}

/// Id và giá trị để lọc của một dòng; None ở giá trị là dòng không có số.
fn find(category: Option<&str>, stats: &StatIndex, m: &ModLine) -> Option<(String, Option<f64>)> {
    // "Adds # to #": trang trade lọc theo trung bình hai số.
    let v = (!m.values.is_empty()).then(|| m.values.iter().sum::<f64>() / m.values.len() as f64);
    let flip = |s: &str| {
        let inc = s.replace(" reduced ", " increased ");
        (inc != s).then_some(inc)
    };
    kind_keys(m.kind).iter().find_map(|kind| {
        // Khớp như trang trade: bỏ `+`, thêm `(Local)` cho mod cục bộ của giáp/vũ khí,
        // và "reduced" tính là "increased" với giá trị âm.
        let id = |t: &str| stat_id(category, stats, kind, t).map(str::to_string);
        id(&m.template)
            .map(|i| (i, v))
            .or_else(|| Some((id(&flip(&m.template)?)?, v.map(|v| -v))))
            .or_else(|| {
                stats
                    .lookup_loose(kind, &m.text)
                    .map(|(i, v)| (i.to_string(), v))
            })
            .or_else(|| {
                let (i, v) = stats.lookup_loose(kind, &flip(&m.text)?)?;
                Some((i.to_string(), v.map(|v| -v)))
            })
    })
}

/// DPS, giáp, item level, level gem: những thứ quyết định giá mà không phải dòng mod.
fn property_filters(item: &ParsedItem, category: Option<&str>) -> Vec<StatFilter> {
    let mut out = Vec::new();
    let mut add = |id: &str, label: String, value: f64, min: f64, enabled: bool, weight: u8| {
        if value > 0.0 {
            out.push(StatFilter {
                id: id.into(),
                label,
                value,
                min: Some(min),
                enabled,
                weight,
                ..Default::default()
            });
        }
    };
    let poe2 = item.game == Game::Poe2;
    let (level, quality) = (
        item.item_level.unwrap_or(0) as f64,
        item.quality.unwrap_or(0) as f64,
    );
    let state = if poe2 { "type_filters" } else { "misc_filters" };
    if item.rarity == Rarity::Gem {
        let gem = item.gem_level.unwrap_or(0) as f64;
        add(
            "misc_filters.gem_level",
            format!("Gem Level {gem}"),
            gem,
            gem,
            true,
            3,
        );
        add(
            &format!("{state}.quality"),
            format!("Quality {quality}%"),
            quality,
            quality,
            true,
            2,
        );
        let s = item.props.sockets as f64;
        if poe2 {
            add(
                "misc_filters.gem_sockets",
                format!("{s} Sockets"),
                s,
                s,
                true,
                2,
            );
        }
        return out;
    }
    let Some(category) = category else {
        return out;
    };
    let p = &item.props;
    // Trang trade tính DPS và giáp ở mức quality tối đa (20%); món đã corrupt thì không nâng được nữa.
    let full = if item.corrupted || quality >= 20.0 {
        1.0
    } else {
        1.2 / (1.0 + quality / 100.0)
    };
    let round = |v: f64| (v * 10.0).round() / 10.0;
    if poe2 && attack_weapon(category, item) {
        let (phys, elem) = (p.physical * p.speed * full, p.elemental * p.speed);
        let total = phys + elem + p.chaos * p.speed;
        // Món thiên hẳn về một loại thì người mua lọc theo đúng loại đó.
        let (name, text, v) = if phys >= total * 0.7 {
            ("pdps", "Physical DPS", phys)
        } else if elem >= total * 0.7 {
            ("edps", "Elemental DPS", elem)
        } else {
            ("dps", "DPS", total)
        };
        let v = round(v);
        add(
            &format!("equipment_filters.{name}"),
            format!("{text} {v}"),
            v,
            floor(v),
            true,
            3,
        );
    }
    if poe2 && category.starts_with("armour.") {
        for (name, text, v) in [
            ("ar", "Armour", p.armour),
            ("ev", "Evasion Rating", p.evasion),
            ("es", "Energy Shield", p.energy_shield),
        ] {
            let v = (v * full).round();
            add(
                &format!("equipment_filters.{name}"),
                format!("{text} {v}"),
                v,
                floor(v),
                true,
                1,
            );
        }
    }
    // Đồ trắng và đồ xanh được mua để craft: item level và quality vượt mức là thứ tạo nên giá.
    let base = matches!(item.rarity, Rarity::Normal | Rarity::Magic);
    add(
        &format!("{state}.ilvl"),
        format!("Item Level {level}"),
        level,
        level,
        base,
        2,
    );
    add(
        &format!("{state}.quality"),
        format!("Quality {quality}%"),
        quality,
        quality,
        base && quality > 20.0,
        2,
    );
    if poe2 {
        let s = p.sockets as f64;
        add(
            "equipment_filters.rune_sockets",
            format!("{s} Sockets"),
            s,
            s,
            item.rarity == Rarity::Normal,
            1,
        );
    }
    out
}

/// Gợi ý bộ lọc mặc định. Đồ rare và magic mặc được: bật sẵn mọi thứ tạo nên giá trị món đồ, để
/// trang trade mở ra là đã lọc. Unique tìm theo tên, chỉ bật sẵn dòng roll cao; waystone, currency... thì tắt.
pub fn default_filters(item: &ParsedItem, stats: &StatIndex) -> Vec<StatFilter> {
    let category = class_category(&item.item_class);
    let gear = matches!(item.rarity, Rarity::Rare | Rarity::Magic) && category.is_some();
    // Dòng rác không làm nên giá: tìm kèm nó thì sót những món giống vậy đang bán.
    let (marks, weights) = worth(item)
        .map(|w| (w.marks, w.weights))
        .unwrap_or_default();
    let pseudos = pseudo_stats(item);
    let elemental = pseudos
        .iter()
        .any(|p| p.id == "pseudo_total_elemental_resistance");
    let mut mods: Vec<StatFilter> = Vec::new();
    for (i, m) in item.mods.iter().enumerate() {
        let Some((id, value)) = find(category, stats, m) else {
            continue;
        };
        // Dòng fractured, crafted, desecrated tìm như dòng thường cùng chỉ số: món đang bán có dòng thường
        // nhiều nhất, và thêm nhóm "một trong các loại" thì trang trade báo truy vấn quá phức tạp.
        let own = matches!(
            m.kind,
            ModKind::Explicit | ModKind::Crafted | ModKind::Fractured | ModKind::Desecrated
        );
        let id = own.then(|| stats.explicit(&id)).flatten().unwrap_or(id);
        let weight = weights.get(i).copied().unwrap_or(0);
        // Hai affix cùng một stat: trang trade cộng lại thành một.
        if let Some(f) = mods.iter_mut().find(|f| f.id == id) {
            f.value += value.unwrap_or(0.0);
            f.min = (f.value >= 0.0).then(|| floor(f.value));
            f.label = m.template.clone();
            for _ in 0..m.values.len().min(1) {
                f.label = f.label.replacen('#', &f.value.to_string(), 1);
            }
            f.lines.push(i);
            f.weight = f.weight.max(weight);
            continue;
        }
        let property = item.game == Game::Poe2
            && category.is_some_and(|c| {
                in_property(c, &m.template) && (c.starts_with("armour.") || attack_weapon(c, item))
            })
            && (item.props != Default::default());
        let high_roll = item.rarity == Rarity::Unique
            && m.ranges.iter().any(|[lo, hi]| lo != hi)
            && m.ranges
                .iter()
                .zip(&m.values)
                .all(|([lo, hi], v)| lo == hi || (v - lo) / (hi - lo) >= 0.75);
        mods.push(StatFilter {
            label: m.text.clone(),
            value: value.unwrap_or(1.0),
            // Giá trị âm (reduced): không điền sẵn min, để người chơi tự chọn.
            min: value.filter(|v| *v >= 0.0).map(floor),
            enabled: own
                && value.is_none_or(|v| v > 0.0)
                && !in_pseudo(&m.template, elemental)
                && !property
                && marks.get(i) != Some(&Some(Mark::Junk))
                && (gear || high_roll),
            lines: vec![i],
            weight,
            id,
        });
    }
    // Tổng máu của trang trade tính cả rune và Strength của món khác: có dòng máu riêng thì lọc theo dòng đó.
    let has_life = mods.iter().any(|f| {
        f.enabled
            && f.lines
                .iter()
                .any(|i| item.mods[*i].template == "+# to maximum Life")
    });
    let mut out: Vec<StatFilter> = pseudos
        .into_iter()
        .map(|p| {
            let weight = |word: &str| {
                let near = item.mods.iter().zip(&weights);
                near.filter(|(m, _)| m.template.contains(word))
                    .map(|(_, w)| *w)
                    .max()
                    .unwrap_or(0)
            };
            StatFilter {
                id: format!("pseudo.{}", p.id),
                label: p.label.replace('#', &p.value.to_string()),
                value: p.value,
                min: Some(floor(p.value)),
                enabled: match p.id {
                    "pseudo_total_life" => !has_life,
                    // Tổng mọi kháng đã gồm tổng kháng nguyên tố, chỉ bật một trong hai.
                    "pseudo_total_resistance" => !elemental,
                    _ => true,
                },
                weight: weight(if p.id == "pseudo_total_life" {
                    "maximum Life"
                } else {
                    "Resistance"
                }),
                ..Default::default()
            }
        })
        .collect();
    if !gear {
        out.iter_mut().for_each(|f| f.enabled = false);
    }
    let (mut all, rest): (Vec<_>, Vec<_>) = property_filters(item, category)
        .into_iter()
        .partition(|f| f.enabled);
    all.append(&mut out);
    all.append(&mut mods);
    all.extend(rest);
    all
}

/// Các lần tìm khi bấm Tìm giá: đủ mọi dòng đang bật trước, không có món nào thì bỏ dần dòng ít quan trọng nhất.
/// Mỗi phần tử là số bộ lọc còn giữ. Món tìm được luôn kém hoặc bằng món đang cầm, nên giá của nó là giá sàn.
pub fn price_tries(enabled: usize) -> Vec<usize> {
    let mut out = vec![
        enabled,
        enabled.saturating_sub(1),
        enabled.saturating_sub(2),
        enabled.div_ceil(2),
    ];
    out.dedup();
    out.retain(|n| *n > 0 || enabled == 0);
    out.sort_unstable_by(|a, b| b.cmp(a));
    out.dedup();
    out
}

/// Giữ `keep` bộ lọc quan trọng nhất trong số đang bật, tắt phần còn lại. Trả về nhãn các dòng đã bỏ.
pub fn relax(filters: &[StatFilter], keep: usize) -> (Vec<StatFilter>, Vec<String>) {
    let mut order: Vec<usize> = (0..filters.len()).filter(|i| filters[*i].enabled).collect();
    // Cùng độ quan trọng thì dòng đứng trước được giữ.
    order.sort_by_key(|i| std::cmp::Reverse(filters[*i].weight));
    let mut out = filters.to_vec();
    let mut dropped = Vec::new();
    for i in order.into_iter().skip(keep) {
        out[i].enabled = false;
        dropped.push(out[i].label.clone());
    }
    (out, dropped)
}

/// Dựng body JSON cho POST tìm kiếm. Mọi dòng đang bật đều bắt buộc. Dòng đang tắt vẫn được gửi ở
/// trạng thái tắt, nên trên trang trade người chơi chỉ cần bấm bật, không phải tìm lại dòng đó.
/// `lean`: bỏ các dòng đang tắt, dùng khi trang trade báo truy vấn quá phức tạp.
pub fn build_search(item: &ParsedItem, filters: &[StatFilter], lean: bool) -> Value {
    let one = |f: &StatFilter| {
        let mut value = serde_json::Map::new();
        if let Some(min) = f.min {
            value.insert("min".into(), json!(min));
        }
        json!({ "id": f.id, "value": value, "disabled": !f.enabled })
    };
    let lines: Vec<Value> = filters
        .iter()
        .filter(|f| f.property().is_none() && (f.enabled || !lean))
        .map(one)
        .collect();
    let mut query = json!({
        "status": { "option": STATUS },
        "stats": [{ "type": "and", "filters": lines }],
        "filters": {}
    });
    let category = class_category(&item.item_class);
    let mut set = |group: &str, name: &str, value: Value| {
        query["filters"][group]["filters"][name] = value;
    };
    for f in filters.iter().filter(|f| f.enabled) {
        if let (Some((group, name)), Some(min)) = (f.property(), f.min) {
            set(group, name, json!({ "min": min }));
        }
    }
    match (item.rarity, category) {
        // Rare: tìm theo loại đồ và stat, không theo tên ngẫu nhiên hay base cụ thể.
        (Rarity::Rare, Some(c)) => {
            set("type_filters", "category", json!({ "option": c }));
            set("type_filters", "rarity", json!({ "option": "nonunique" }));
        }
        (Rarity::Magic, Some(_)) => set("type_filters", "rarity", json!({ "option": "magic" })),
        (Rarity::Normal, Some(_)) => set("type_filters", "rarity", json!({ "option": "normal" })),
        _ => {}
    }
    // Món corrupt không craft tiếp được nên rẻ hơn: để lẫn vào thì kéo giá món sạch xuống.
    let fixed = category.is_some() || matches!(item.rarity, Rarity::Unique | Rarity::Gem);
    if item.corrupted || fixed {
        set(
            "misc_filters",
            "corrupted",
            json!({ "option": item.corrupted.to_string() }),
        );
    }
    if item.mirrored || fixed && item.rarity != Rarity::Gem {
        set(
            "misc_filters",
            "mirrored",
            json!({ "option": item.mirrored.to_string() }),
        );
    }
    // PoE1: influence là bộ lọc riêng trên trade site.
    if item.game == Game::Poe1 {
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
            set("misc_filters", key, json!({ "option": "true" }));
        }
    }
    match item.rarity {
        Rarity::Unique => {
            query["name"] = json!(item.name);
            query["type"] = json!(item.base_type);
        }
        Rarity::Rare if category.is_some() => {}
        _ => query["type"] = json!(item.base_type),
    }
    json!({ "query": query, "sort": { "price": "asc" } })
}

#[cfg(test)]
mod tests {
    use super::*;
    use runeglass_parser::parse_item;

    fn index(entries: &[(&str, &str)]) -> StatIndex {
        let entries: Vec<Value> = entries
            .iter()
            .map(|(id, text)| json!({ "id": id, "text": text, "type": id.split('.').next() }))
            .collect();
        StatIndex::from_json(&json!({ "result": [{ "entries": entries }] }).to_string()).unwrap()
    }

    fn gear(rarity: &str, class: &str, props: &str, lines: &str) -> ParsedItem {
        let text = format!("Item Class: {class}\nRarity: {rarity}\nDoom Bite\nWarmonger Bow\n--------\n{props}\n--------\nItem Level: 81\n--------\n{lines}\n");
        parse_item(&text, Game::Poe2).unwrap()
    }

    fn on(f: &[StatFilter]) -> Vec<&str> {
        f.iter()
            .filter(|f| f.enabled)
            .map(|f| f.id.as_str())
            .collect()
    }

    fn get<'a>(f: &'a [StatFilter], id: &str) -> &'a StatFilter {
        f.iter().find(|f| f.id == id).unwrap()
    }

    const RING: &str = "+38% to Fire Resistance\n+32% to Cold Resistance\n+68 to maximum Life";

    #[test]
    fn junk_lines_are_not_searched() {
        let stats = index(&[
            ("explicit.ms", "#% increased Movement Speed"),
            ("explicit.stun", "+# to Stun Threshold"),
        ]);
        let item = gear(
            "Rare",
            "Boots",
            "Quality: +5%",
            "30% increased Movement Speed\n+90 to Stun Threshold",
        );
        assert_eq!(on(&default_filters(&item, &stats)), ["explicit.ms"]);
    }

    #[test]
    fn local_and_reduced_mods_get_filters() {
        let stats = index(&[
            ("explicit.local_es", "+# to maximum Energy Shield (Local)"),
            (
                "explicit.local_es_pct",
                "#% increased Energy Shield (Local)",
            ),
            ("explicit.attr_req", "#% increased Attribute Requirements"),
            ("explicit.life", "+# to maximum Life"),
        ]);
        let helm = gear("Rare", "Helmets", "Energy Shield: 200 (augmented)", "+45 to maximum Energy Shield\n60% increased Energy Shield\n15% reduced Attribute Requirements\n+62 to maximum Life");
        let f = default_filters(&helm, &stats);
        // Giáp đã tính vào tổng Energy Shield (quy về 20% quality), không tìm lại từng dòng.
        let es = get(&f, "equipment_filters.es");
        assert_eq!((es.value, es.min, es.enabled), (240.0, Some(216.0), true));
        assert!(!get(&f, "explicit.local_es").enabled);
        assert!(!get(&f, "explicit.local_es_pct").enabled);
        assert!(get(&f, "explicit.life").enabled);
        let req = get(&f, "explicit.attr_req");
        assert_eq!((req.value, req.min, req.enabled), (-15.0, None, false));
    }

    #[test]
    fn rare_uses_pseudo_filters_and_instant_buyout() {
        let item = gear("Rare", "Rings", "Quality: +5%", RING);
        let filters = default_filters(&item, &StatIndex::default());
        assert_eq!(filters[0].id, "pseudo.pseudo_total_elemental_resistance");
        assert_eq!(filters[0].min, Some(63.0));
        let q = &build_search(&item, &filters, false)["query"];
        assert_eq!(q["status"]["option"], "securable");
        assert!(q.get("name").is_none() && q.get("type").is_none());
        assert_eq!(q["stats"][0]["filters"][0]["value"]["min"], 63.0);
        let f = &q["filters"];
        assert_eq!(
            f["type_filters"]["filters"]["category"]["option"],
            "accessory.ring"
        );
        // Món sạch không so với món đã corrupt hoặc mirror.
        let misc = &f["misc_filters"]["filters"];
        assert_eq!(misc["corrupted"]["option"], "false");
        assert_eq!(misc["mirrored"]["option"], "false");
    }

    #[test]
    fn a_life_line_is_searched_itself_not_the_total() {
        let item = gear("Rare", "Rings", "Quality: +5%", RING);
        let f = default_filters(&item, &index(&[("explicit.life", "+# to maximum Life")]));
        let life = get(&f, "explicit.life");
        assert_eq!((life.min, life.enabled), (Some(61.0), true));
        assert!(!get(&f, "pseudo.pseudo_total_life").enabled);
    }

    #[test]
    fn chaos_resistance_is_kept_beside_the_elemental_total() {
        let stats = index(&[
            ("explicit.fire", "+#% to Fire Resistance"),
            ("explicit.chaos", "+#% to Chaos Resistance"),
        ]);
        let search = |lines: &str| {
            let f = default_filters(&gear("Rare", "Rings", "Quality: +5%", lines), &stats);
            on(&f).join(" ")
        };
        assert_eq!(
            search("+38% to Fire Resistance\n+17% to Chaos Resistance"),
            "pseudo.pseudo_total_elemental_resistance explicit.chaos"
        );
        assert_eq!(
            search("+17% to Chaos Resistance"),
            "pseudo.pseudo_total_resistance"
        );
    }

    /// +3 level kém một là món khác hẳn, không được hạ mốc xuống +2.
    #[test]
    fn small_numbers_are_not_lowered() {
        let stats = index(&[("explicit.lvl", "+# to Level of all Melee Skills")]);
        let item = gear(
            "Rare",
            "Gloves",
            "Quality: +5%",
            "+3 to Level of all Melee Skills",
        );
        assert_eq!(
            get(&default_filters(&item, &stats), "explicit.lvl").min,
            Some(3.0)
        );
    }

    #[test]
    fn weapons_are_searched_by_dps_at_full_quality() {
        let stats = index(&[
            ("explicit.phys", "Adds # to # Physical Damage (Local)"),
            ("explicit.speed", "#% increased Attack Speed (Local)"),
            ("explicit.crit", "+#% to Critical Hit Chance (Local)"),
        ]);
        let props = "Physical Damage: 100-200 (augmented)\nAttacks per Second: 1.50 (augmented)";
        let lines =
            "Adds 20 to 35 Physical Damage\n15% increased Attack Speed\n+4% to Critical Hit Chance";
        let f = default_filters(&gear("Rare", "Bows", props, lines), &stats);
        assert_eq!(on(&f), ["equipment_filters.pdps", "explicit.crit"]);
        assert_eq!(f[0].value, 270.0);
        let q = build_search(&gear("Rare", "Bows", props, lines), &f, false);
        assert_eq!(
            q["query"]["filters"]["equipment_filters"]["filters"]["pdps"]["min"],
            243.0
        );
        // Đã corrupt thì không nâng quality được nữa.
        let item = gear(
            "Rare",
            "Bows",
            props,
            &format!("{lines}\n--------\nCorrupted"),
        );
        let f = default_filters(&item, &stats);
        assert_eq!(f[0].value, 225.0);
        let misc = &build_search(&item, &f, false)["query"]["filters"]["misc_filters"]["filters"];
        assert_eq!(misc["corrupted"]["option"], "true");
        // Dòng tắt vẫn được gửi để người chơi bật trên trang trade.
        let sent = &build_search(&item, &f, false)["query"]["stats"][0]["filters"];
        assert!(sent
            .as_array()
            .unwrap()
            .iter()
            .any(|s| s["id"] == "explicit.phys" && s["disabled"] == true));
    }

    #[test]
    fn other_kinds_are_searched_as_explicit_and_doubles_are_summed() {
        let stats = index(&[
            ("explicit.rarity", "#% increased Rarity of Items found"),
            ("fractured.rarity", "#% increased Rarity of Items found"),
            ("desecrated.rarity", "#% increased Rarity of Items found"),
        ]);
        let line = "15% increased Rarity of Items found";
        let item = gear(
            "Rare",
            "Rings",
            "Quality: +5%",
            &format!("{line} (fractured)\n{line} (desecrated)"),
        );
        let f = default_filters(&item, &stats);
        assert_eq!(f[0].id, "explicit.rarity");
        assert_eq!(f[0].value, 30.0);
        assert_eq!(f[0].label, "30% increased Rarity of Items found");
        assert_eq!(f[0].lines, [0, 1]);
        // Một nhóm duy nhất: nhiều nhóm thì trang trade từ chối.
        let groups = &build_search(&item, &f, false)["query"]["stats"];
        assert_eq!(groups.as_array().unwrap().len(), 1);
        assert_eq!(groups[0]["filters"][0]["value"]["min"], 27.0);
    }

    #[test]
    fn a_lean_search_leaves_out_unticked_lines() {
        let item = gear("Rare", "Rings", "Quality: +5%", RING);
        let f = default_filters(&item, &index(&[("explicit.life", "+# to maximum Life")]));
        let count = |lean| {
            build_search(&item, &f, lean)["query"]["stats"][0]["filters"]
                .as_array()
                .unwrap()
                .len()
        };
        let on = f.iter().filter(|f| f.enabled).count();
        assert_eq!(count(true), on);
        assert!(count(false) > on);
    }

    /// Nới thì bỏ dòng ít quan trọng trước, dòng làm nên giá ở lại đến cuối.
    #[test]
    fn relaxing_keeps_the_line_that_makes_the_price() {
        assert_eq!(price_tries(6), [6, 5, 4, 3]);
        assert_eq!(price_tries(2), [2, 1]);
        assert_eq!(price_tries(1), [1]);
        assert_eq!(price_tries(0), [0]);
        let f = |id: &str, weight| StatFilter {
            id: id.into(),
            label: id.into(),
            enabled: true,
            weight,
            ..Default::default()
        };
        let all = [f("low", 1), f("key", 3), f("good", 2)];
        let (kept, dropped) = relax(&all, 1);
        assert_eq!(on(&kept), ["key"]);
        assert_eq!(dropped, ["good", "low"]);
        assert!(relax(&all, 3).1.is_empty());
    }

    #[test]
    fn gems_are_searched_by_level_quality_and_sockets() {
        let text = "Item Class: Skill Gems\nRarity: Gem\nIce Nova\n--------\nLevel: 20 (Max)\nQuality: +20% (augmented)\nSockets: G G G G G \n";
        let gem = parse_item(text, Game::Poe2).unwrap();
        let q = build_search(&gem, &default_filters(&gem, &StatIndex::default()), false);
        let f = &q["query"]["filters"];
        assert_eq!(q["query"]["type"], "Ice Nova");
        assert_eq!(f["misc_filters"]["filters"]["gem_level"]["min"], 20.0);
        assert_eq!(f["misc_filters"]["filters"]["gem_sockets"]["min"], 5.0);
        assert_eq!(f["type_filters"]["filters"]["quality"]["min"], 20.0);
        assert_eq!(f["misc_filters"]["filters"]["corrupted"]["option"], "false");
    }

    #[test]
    fn magic_uses_base_type_and_poe1_influence() {
        let magic = parse_item(
            "Item Class: Rings\nRarity: Magic\nGlowing Iron Ring of the Whale\n--------\n+12 to maximum Life\n",
            Game::Poe2,
        )
        .unwrap();
        let q = &build_search(&magic, &[], false)["query"];
        assert_eq!(q["type"], "Iron Ring");
        assert_eq!(
            q["filters"]["type_filters"]["filters"]["rarity"]["option"],
            "magic"
        );

        let rare = parse_item(
            "Item Class: Helmets\nRarity: Rare\nHavoc Crown\nHubris Circlet\n--------\n+80 to maximum Life\n--------\nShaper Item\n--------\nCorrupted\n",
            Game::Poe1,
        )
        .unwrap();
        let body = build_search(&rare, &[], false);
        let misc = &body["query"]["filters"]["misc_filters"]["filters"];
        assert_eq!(misc["shaper_item"]["option"], "true");
        assert_eq!(misc["corrupted"]["option"], "true");
        assert!(body["query"].get("type").is_none());
    }

    #[test]
    fn uniques_go_by_name_and_waystones_by_base() {
        let mut item = gear("Unique", "Rings", "Quality: +5%", RING);
        let f = default_filters(&item, &StatIndex::default());
        assert!(on(&f).is_empty());
        let q = &build_search(&item, &f, false)["query"];
        assert_eq!(q["name"], "Doom Bite");
        assert_eq!(q["type"], "Warmonger Bow");
        item = gear("Rare", "Waystones", "Waystone Tier: 15", RING);
        let f = default_filters(&item, &StatIndex::default());
        assert!(on(&f).is_empty());
        assert_eq!(
            build_search(&item, &f, false)["query"]["type"],
            "Warmonger Bow"
        );
    }
}
