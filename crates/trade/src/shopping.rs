//! Tra giá trang bị của một build và chọn món nên mua trước theo ngân sách.

use crate::{PriceTable, StatIndex};
use runeglass_parser::ModLine;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

/// Món rare cần tìm. `kind` là loại đồ theo PoB ("Shield", "Bow", "Warstaff"...).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Want {
    pub slot: String,
    pub kind: String,
    #[serde(default)]
    pub base: String,
    /// Tên unique: tìm đúng món đó, không lọc theo dòng.
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub implicit: Vec<String>,
    /// Mỗi phần tử một affix, dòng quan trọng nhất đứng đầu; affix ghép có nhiều dòng.
    pub mods: Vec<String>,
}

/// Loại đồ trên trade site.
pub fn category(kind: &str) -> Option<&'static str> {
    Some(match kind {
        "Helmet" => "armour.helmet",
        "Body Armour" => "armour.chest",
        "Gloves" => "armour.gloves",
        "Boots" => "armour.boots",
        "Shield" => "armour.shield",
        "Buckler" => "armour.buckler",
        "Focus" => "armour.focus",
        "Quiver" => "armour.quiver",
        "Amulet" => "accessory.amulet",
        "Ring" => "accessory.ring",
        "Belt" => "accessory.belt",
        "Bow" => "weapon.bow",
        "Crossbow" => "weapon.crossbow",
        "Talisman" => "weapon.talisman",
        "Warstaff" => "weapon.warstaff",
        "Staff" => "weapon.staff",
        "Two Hand Sword" => "weapon.twosword",
        "Two Hand Axe" => "weapon.twoaxe",
        "Two Hand Mace" => "weapon.twomace",
        "One Hand Sword" => "weapon.onesword",
        "One Hand Axe" => "weapon.oneaxe",
        "One Hand Mace" => "weapon.onemace",
        "Spear" => "weapon.spear",
        "Flail" => "weapon.flail",
        "Sceptre" => "weapon.sceptre",
        "Wand" => "weapon.wand",
        "Dagger" => "weapon.dagger",
        "Claw" => "weapon.claw",
        "Jewel" => "jewel",
        "Life Flask" => "flask.life",
        "Mana Flask" => "flask.mana",
        _ => return None,
    })
}

/// Loại đồ trên trade site theo dòng "Item Class" game ghi khi copy item ("Rings", "Quarterstaves").
pub fn class_category(item_class: &str) -> Option<&'static str> {
    category(match item_class {
        "Helmets" => "Helmet",
        "Body Armours" => "Body Armour",
        "Gloves" => "Gloves",
        "Boots" => "Boots",
        "Shields" | "Crest Shields" | "Tower Shields" | "Targes" => "Shield",
        "Bucklers" => "Buckler",
        "Foci" => "Focus",
        "Quivers" => "Quiver",
        "Amulets" => "Amulet",
        "Rings" => "Ring",
        "Belts" => "Belt",
        "Bows" => "Bow",
        "Crossbows" => "Crossbow",
        "Talismans" => "Talisman",
        "Quarterstaves" | "Warstaves" => "Warstaff",
        "Staves" => "Staff",
        "Two Hand Swords" => "Two Hand Sword",
        "Two Hand Axes" => "Two Hand Axe",
        "Two Hand Maces" => "Two Hand Mace",
        "One Hand Swords" | "Thrusting One Hand Swords" => "One Hand Sword",
        "One Hand Axes" => "One Hand Axe",
        "One Hand Maces" => "One Hand Mace",
        "Spears" => "Spear",
        "Flails" => "Flail",
        "Sceptres" => "Sceptre",
        "Wands" => "Wand",
        "Daggers" | "Rune Daggers" => "Dagger",
        "Claws" => "Claw",
        "Jewels" | "Abyss Jewels" => return Some("jewel"),
        "Life Flasks" => "Life Flask",
        "Mana Flasks" => "Mana Flask",
        _ => return None,
    })
}

/// Một stat cần tìm: giá trị gộp của mọi dòng cùng loại trên món.
#[derive(Debug, Clone, PartialEq)]
pub struct WantStat {
    pub id: String,
    pub value: f64,
}

const ELEMENTAL: &str = "pseudo.pseudo_total_elemental_resistance";

/// Số hệ nguyên tố mà một dòng kháng cộng vào (0 nếu không phải dòng kháng nguyên tố).
fn elements(template: &str) -> f64 {
    match template.trim_start_matches('+') {
        "#% to Fire Resistance" | "#% to Cold Resistance" | "#% to Lightning Resistance" => 1.0,
        "#% to Fire and Cold Resistances"
        | "#% to Fire and Lightning Resistances"
        | "#% to Cold and Lightning Resistances" => 2.0,
        "#% to all Elemental Resistances" => 3.0,
        _ => 0.0,
    }
}

/// Dòng này trên món đó là chỉ số cục bộ (chỉ tác dụng lên chính món đồ)?
pub(crate) fn local(category: &str, template: &str) -> bool {
    match category.split('.').next() {
        Some("weapon") => true,
        Some("armour") => ["Armour", "Evasion", "Energy Shield", "Block"]
            .iter()
            .any(|w| template.contains(w)),
        _ => false,
    }
}

/// Id stat của một dòng mod. Vũ khí và giáp ưu tiên bản "(Local)": trang trade có cả hai bản và chọn
/// nhầm bản của nhân vật thì không ra món nào.
pub(crate) fn stat_id<'a>(
    category: Option<&str>,
    stats: &'a StatIndex,
    kind: &str,
    template: &str,
) -> Option<&'a str> {
    let bare = template.trim_start_matches('+');
    category
        .filter(|c| local(c, template))
        .and_then(|_| {
            [template, bare]
                .iter()
                .find_map(|t| stats.lookup(kind, &format!("{t} (Local)")))
        })
        .or_else(|| stats.lookup_fuzzy(kind, template))
}

/// Đổi các affix của món sang stat của trade. Kháng nguyên tố gộp thành tổng, vì người chơi
/// xoay được hệ giữa các món. Dòng trade không có thì bỏ qua.
pub fn want_stats(want: &Want, stats: &StatIndex) -> Vec<WantStat> {
    collect(want, stats, true)
}

/// Như `want_stats` nhưng giữ riêng từng dòng, để bộ lọc trên trang trade giống hệt thẻ món đồ.
pub fn line_stats(want: &Want, stats: &StatIndex) -> Vec<WantStat> {
    collect(want, stats, false)
}

fn collect(want: &Want, stats: &StatIndex, total_resist: bool) -> Vec<WantStat> {
    let category = category(&want.kind);
    if want.name.is_some() || category.is_none() && !by_base(want) {
        return Vec::new();
    }
    let mut out: Vec<WantStat> = Vec::new();
    let mut add = |id: &str, value: f64| match out.iter_mut().find(|s| s.id == id) {
        Some(s) => s.value += value,
        None => out.push(WantStat {
            id: id.to_string(),
            value,
        }),
    };
    for line in want.mods.iter().flat_map(|m| m.lines()) {
        let m = ModLine::parse(line);
        if m.values.is_empty() {
            continue;
        }
        // "Adds # to #": trade lọc theo trung bình hai số.
        let value = m.values.iter().sum::<f64>() / m.values.len() as f64;
        let n = elements(&m.template);
        if total_resist && n > 0.0 {
            add(ELEMENTAL, value * n);
            continue;
        }
        if let Some(id) = stat_id(category, stats, "explicit", &m.template) {
            add(id, value);
        } else if m.template.contains(" reduced ") {
            // Trang trade chỉ có dòng "increased", "reduced" là giá trị âm.
            let inc = m.template.replace(" reduced ", " increased ");
            if let Some(id) = stat_id(category, stats, "explicit", &inc) {
                add(id, -value);
            }
        }
    }
    // Tổng kháng của trade tính cả implicit.
    let implicit: f64 = want
        .implicit
        .iter()
        .flat_map(|l| l.lines())
        .map(ModLine::parse)
        .filter_map(|m| Some(m.values.first()? * elements(&m.template)))
        .sum();
    if let Some(s) = out.iter_mut().find(|s| s.id == ELEMENTAL) {
        s.value += implicit;
    }
    out
}

/// Một dòng cần tìm và món đang cầm có đủ chưa.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Covered {
    pub text: String,
    pub ok: bool,
}

/// Món đang cầm so với món cần tìm.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Coverage {
    pub lines: Vec<Covered>,
    pub hits: usize,
    /// Đủ số dòng để tính là món đang tìm: đúng mức thấp nhất mà nút mở trang trade chấp nhận.
    pub wanted: bool,
}

/// `have`: các dòng explicit của món đang cầm.
pub fn coverage(want: &Want, have: &[String]) -> Coverage {
    let value = |m: &ModLine| m.values.iter().sum::<f64>() / m.values.len().max(1) as f64;
    let have: Vec<ModLine> = have
        .iter()
        .flat_map(|l| l.lines())
        .map(ModLine::parse)
        .collect();
    let lines: Vec<Covered> = want
        .mods
        .iter()
        .flat_map(|m| m.lines())
        .map(|line| {
            let w = ModLine::parse(line);
            // Món có thể có hai affix cho cùng một dòng: cộng lại.
            let sum: Option<f64> = have
                .iter()
                .filter(|h| h.template == w.template)
                .map(value)
                .reduce(|a, b| a + b);
            Covered {
                text: line.to_string(),
                ok: sum.is_some_and(|v| v >= value(&w) * ENOUGH),
            }
        })
        .collect();
    let hits = lines.iter().filter(|l| l.ok).count();
    let least = open_tries(lines.len()).pop().unwrap_or(1);
    Coverage {
        wanted: hits >= least.max(1),
        hits,
        lines,
    }
}

/// Truy vấn tìm món gần giống: bắt buộc có stat quan trọng nhất, các stat còn lại được thiếu
/// `missing` dòng, mỗi dòng đạt ít nhất 70% giá trị mục tiêu. Rẻ nhất đứng đầu.
pub fn query(want: &Want, stats: &[WantStat], level: u32, missing: usize) -> Option<Value> {
    if want.name.is_some() {
        return search(want, vec![], level);
    }
    let (first, rest) = stats.split_first()?;
    let mut groups = vec![json!({ "type": "and", "filters": [filter(first)] })];
    let min = rest.len().saturating_sub(missing);
    if min > 0 {
        groups.push(json!({
            "type": "count",
            "value": { "min": min },
            "filters": rest.iter().map(filter).collect::<Vec<_>>()
        }));
    }
    search(want, groups, level)
}

/// Số dòng phải khớp ở từng lần thử khi mở trang trade: đủ mọi dòng trước, không có món nào mới nới,
/// thấp nhất là khoảng nửa số dòng.
pub fn open_tries(lines: usize) -> Vec<usize> {
    (lines.div_ceil(2)..=lines).rev().take(3).collect()
}

/// Truy vấn để người chơi mở trang trade: mọi dòng của món nằm trong một nhóm, khớp ít nhất `need` dòng.
pub fn open_query(want: &Want, stats: &[WantStat], level: u32, need: usize) -> Option<Value> {
    if want.name.is_some() {
        return search(want, vec![], level);
    }
    if stats.is_empty() {
        return None;
    }
    let mut group = json!({
        "type": "and",
        "filters": stats.iter().map(filter).collect::<Vec<_>>()
    });
    if need < stats.len() {
        group["type"] = json!("count");
        group["value"] = json!({ "min": need.max(1) });
    }
    search(want, vec![group], level)
}

/// Một dòng coi như đủ khi đạt từ mức này của giá trị mục tiêu, cả khi tìm trên trade lẫn khi so món đang cầm.
const ENOUGH: f64 = 0.7;

fn filter(s: &WantStat) -> Value {
    let bar = (s.value * ENOUGH * 10.0).round() / 10.0;
    // Dòng "reduced": càng âm càng tốt.
    let side = if bar < 0.0 { "max" } else { "min" };
    json!({ "id": s.id, "value": { side: bar } })
}

/// Flask và charm tìm đúng base: base quyết định lượng hồi hoặc thứ charm chặn.
fn by_base(want: &Want) -> bool {
    !want.base.is_empty() && matches!(want.kind.as_str(), "Life Flask" | "Mana Flask" | "Charm")
}

fn search(want: &Want, groups: Vec<Value>, level: u32) -> Option<Value> {
    let mut query = json!({
        "status": { "option": crate::STATUS },
        "filters": {
            "type_filters": { "filters": { "rarity": { "option": "nonunique" } } },
            "req_filters": { "filters": { "lvl": { "max": level } } }
        },
        "stats": groups
    });
    if let Some(name) = &want.name {
        query["name"] = json!(name);
        query["type"] = json!(want.base);
        query["filters"]
            .as_object_mut()
            .map(|f| f.remove("type_filters"));
    } else if by_base(want) {
        query["type"] = json!(want.base);
    } else {
        query["filters"]["type_filters"]["filters"]["category"] =
            json!({ "option": category(&want.kind)? });
    }
    Some(json!({ "query": query, "sort": { "price": "asc" } }))
}

/// Đổi giá sang đơn vị chính của bảng tỷ giá; None nếu không biết tỷ giá.
pub fn to_primary(rates: &PriceTable, amount: f64, currency: &str) -> Option<f64> {
    if currency == rates.primary {
        return Some(amount);
    }
    let r = rates.rates.get(currency).filter(|r| **r > 0.0)?;
    Some(amount / r)
}

/// Mỗi người bán chỉ giữ món rẻ nhất: một người treo nhiều món giá nhử thì không kéo lệch được giá.
pub fn one_per_seller<T>(listings: &[T], seller: impl Fn(&T) -> Option<&str>) -> Vec<&T> {
    let mut seen = std::collections::HashSet::new();
    listings
        .iter()
        .filter(|l| seller(l).is_none_or(|s| seen.insert(s.to_string())))
        .collect()
}

/// Giá nên chuẩn bị: trung vị của tối đa 5 món rẻ nhất, để một món đăng giá nhử không làm lệch.
pub fn estimate(rates: &PriceTable, listings: &[(f64, String)]) -> Option<f64> {
    let mut v: Vec<f64> = listings
        .iter()
        .filter_map(|(a, c)| to_primary(rates, *a, c))
        .filter(|p| *p > 0.0)
        .collect();
    v.sort_by(f64::total_cmp);
    v.truncate(5);
    v.get(v.len() / 2).copied()
}

/// Một món trong danh sách mua. `gain` là điểm build tăng khi có món (cộng được với nhau).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Offer {
    pub slot: String,
    pub gain: f64,
    /// Giá theo đơn vị chính.
    pub price: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Plan {
    /// Ô nên mua, món đáng tiền nhất trước.
    pub buy: Vec<String>,
    /// Ô để sau, cũng theo thứ tự đáng tiền.
    pub later: Vec<String>,
    pub total: f64,
    pub left: f64,
}

/// Chọn bộ món tăng build nhiều nhất trong ngân sách. Tối đa 10 ô nên thử hết mọi cách.
pub fn plan(offers: &[Offer], budget: f64) -> Plan {
    let mut list: Vec<&Offer> = offers
        .iter()
        .filter(|o| o.price > 0.0 && o.gain > 0.0)
        .collect();
    list.truncate(16);
    let worth = |o: &Offer| o.gain / o.price;
    list.sort_by(|a, b| worth(b).total_cmp(&worth(a)).then(a.slot.cmp(&b.slot)));
    let mut best = (0u32, 0.0, 0.0);
    for set in 0u32..1 << list.len() {
        let chosen = list.iter().enumerate().filter(|(i, _)| set & (1 << i) != 0);
        let (gain, cost) = chosen.fold((0.0, 0.0), |(g, c), (_, o)| (g + o.gain, c + o.price));
        if cost <= budget + 1e-9 && gain > best.1 + 1e-12 {
            best = (set, gain, cost);
        }
    }
    let (buy, later): (Vec<_>, Vec<_>) = list
        .iter()
        .enumerate()
        .partition(|(i, _)| best.0 & (1 << i) != 0);
    let names = |v: Vec<(usize, &&Offer)>| v.into_iter().map(|(_, o)| o.slot.clone()).collect();
    Plan {
        buy: names(buy),
        later: names(later),
        total: best.2,
        left: (budget - best.2).max(0.0),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stats() -> StatIndex {
        StatIndex::from_json(
            r##"{"result":[{"entries":[
            {"id":"explicit.es","text":"+# to maximum Energy Shield","type":"explicit"},
            {"id":"explicit.es_local","text":"+# to maximum Energy Shield (Local)","type":"explicit"},
            {"id":"explicit.ev_es","text":"#% increased Evasion and Energy Shield (Local)","type":"explicit"},
            {"id":"explicit.speed","text":"#% increased Attack Speed","type":"explicit"},
            {"id":"explicit.speed_local","text":"#% increased Attack Speed (Local)","type":"explicit"},
            {"id":"explicit.phys_local","text":"Adds # to # Physical Damage (Local)","type":"explicit"},
            {"id":"explicit.minion","text":"Minions have #% to Chaos Resistance","type":"explicit"},
            {"id":"explicit.uses","text":"#% increased Charges per use","type":"explicit"},
            {"id":"explicit.life","text":"# to maximum Life","type":"explicit"}]}]}"##,
        )
        .unwrap()
    }

    #[test]
    fn jewels_are_searched_by_their_lines() {
        let w = want("Jewel", &[], &["Minions have +8% to Chaos Resistance"]);
        let l = line_stats(&w, &stats());
        assert_eq!(l[0].id, "explicit.minion");
        let q = open_query(&w, &l, 90, 1).unwrap();
        assert_eq!(
            q["query"]["filters"]["type_filters"]["filters"]["category"]["option"],
            "jewel"
        );
    }

    #[test]
    fn flasks_and_charms_are_searched_by_base() {
        let mut w = want("Charm", &[], &["Minions have +8% to Chaos Resistance"]);
        assert!(line_stats(&w, &stats()).is_empty());
        w.base = "Stone Charm".into();
        let l = line_stats(&w, &stats());
        let q = open_query(&w, &l, 90, 1).unwrap();
        assert_eq!(q["query"]["type"], "Stone Charm");
        assert!(q["query"]["filters"]["type_filters"]["filters"]["category"].is_null());
        w.mods = vec!["20% reduced Charges per use".into()];
        let q = open_query(&w, &line_stats(&w, &stats()), 90, 1).unwrap();
        let f = &q["query"]["stats"][0]["filters"][0];
        assert_eq!(f["id"], "explicit.uses");
        assert_eq!(f["value"], json!({ "max": -14.0 }));
    }

    #[test]
    fn a_unique_is_searched_by_name() {
        let mut w = want("Ring", &[], &["+100 to maximum Life"]);
        w.base = "Ruby Ring".into();
        w.name = Some("Blackheart".into());
        let l = line_stats(&w, &stats());
        assert!(l.is_empty() && open_tries(l.len()) == [0]);
        for q in [open_query(&w, &l, 90, 0), query(&w, &l, 90, 0)] {
            let q = q.unwrap();
            assert_eq!(q["query"]["name"], "Blackheart");
            assert_eq!(q["query"]["type"], "Ruby Ring");
            assert_eq!(q["query"]["stats"], json!([]));
            assert!(q["query"]["filters"]["type_filters"].is_null());
        }
    }

    #[test]
    fn coverage_uses_the_same_bar_as_the_trade_search() {
        let w = want(
            "Ring",
            &[],
            &[
                "+100 to maximum Life",
                "+40% to Chaos Resistance",
                "Adds 10 to 20 Cold Damage",
                "10% increased Rarity of Items found",
            ],
        );
        let have = |l: &[&str]| coverage(&w, &l.iter().map(|s| s.to_string()).collect::<Vec<_>>());
        // 70 đủ (70%), 27 chưa đủ 28.
        let c = have(&[
            "+70 to maximum Life",
            "+27% to Chaos Resistance",
            "Adds 8 to 15 Cold Damage",
        ]);
        assert_eq!(
            c.lines.iter().map(|l| l.ok).collect::<Vec<_>>(),
            [true, false, true, false]
        );
        assert_eq!((c.hits, c.wanted), (2, true));
        assert!(!have(&["+70 to maximum Life"]).wanted);
        // Hai affix cùng một dòng thì cộng lại.
        assert_eq!(
            have(&["+40 to maximum Life", "+35 to maximum Life"]).hits,
            1
        );
        assert!(!have(&[]).wanted);
    }

    fn want(kind: &str, implicit: &[&str], mods: &[&str]) -> Want {
        let own = |l: &[&str]| l.iter().map(|s| s.to_string()).collect();
        Want {
            slot: kind.into(),
            kind: kind.into(),
            base: String::new(),
            name: None,
            implicit: own(implicit),
            mods: own(mods),
        }
    }

    fn ids(w: &Want) -> Vec<(String, f64)> {
        want_stats(w, &stats())
            .into_iter()
            .map(|s| (s.id, s.value))
            .collect()
    }

    #[test]
    fn same_lines_are_summed_and_local_stats_used_on_armour() {
        let w = want(
            "Helmet",
            &[],
            &[
                "85% increased Evasion and Energy Shield",
                "35% increased Evasion and Energy Shield\n+37 to maximum Life",
                "+27 to maximum Energy Shield",
            ],
        );
        assert_eq!(
            ids(&w),
            [
                ("explicit.ev_es".into(), 120.0),
                ("explicit.life".into(), 37.0),
                ("explicit.es_local".into(), 27.0)
            ]
        );
        // Trên đai, Energy Shield là chỉ số của nhân vật.
        assert_eq!(
            ids(&want("Belt", &[], &["+56 to maximum Energy Shield"])),
            [("explicit.es".into(), 56.0)]
        );
    }

    #[test]
    fn attack_speed_is_local_only_on_weapons() {
        let speed = ["15% increased Attack Speed"];
        assert_eq!(ids(&want("Bow", &[], &speed))[0].0, "explicit.speed_local");
        assert_eq!(ids(&want("Gloves", &[], &speed))[0].0, "explicit.speed");
        let phys = ids(&want("Bow", &[], &["Adds 20 to 35 Physical Damage"]));
        assert_eq!(phys, [("explicit.phys_local".into(), 27.5)]);
    }

    #[test]
    fn elemental_resistances_become_one_total() {
        let w = want(
            "Ring",
            &["+14% to Fire and Cold Resistances"],
            &[
                "+13% to all Elemental Resistances",
                "+33% to Fire Resistance",
            ],
        );
        assert_eq!(ids(&w), [(ELEMENTAL.into(), 39.0 + 33.0 + 28.0)]);
    }

    /// Trang trade phải hiện đúng từng dòng của thẻ, không gộp thành tổng kháng.
    #[test]
    fn opening_trade_filters_every_line_of_the_card() {
        let stats = StatIndex::from_json(
            r##"{"result":[{"entries":[
            {"id":"explicit.all","text":"#% to all Elemental Resistances","type":"explicit"},
            {"id":"explicit.cold","text":"#% to Cold Resistance","type":"explicit"},
            {"id":"explicit.light","text":"#% to Lightning Resistance","type":"explicit"},
            {"id":"explicit.flat","text":"Adds # to # Lightning damage to Attacks","type":"explicit"}]}]}"##,
        )
        .unwrap();
        let w = want(
            "Ring",
            &["+14% to Fire and Cold Resistances"],
            &[
                "+10% to all Elemental Resistances",
                "+23% to Cold Resistance",
                "+23% to Lightning Resistance",
                "Adds 1 to 30 Lightning damage to Attacks",
            ],
        );
        let lines = line_stats(&w, &stats);
        let q = open_query(&w, &lines, 90, 4).unwrap();
        let g = &q["query"]["stats"];
        assert_eq!(g.as_array().unwrap().len(), 1);
        assert_eq!(g[0]["type"], "and");
        let f: Vec<(&str, f64)> = g[0]["filters"]
            .as_array()
            .unwrap()
            .iter()
            .map(|f| {
                (
                    f["id"].as_str().unwrap(),
                    f["value"]["min"].as_f64().unwrap(),
                )
            })
            .collect();
        assert_eq!(
            f,
            [
                ("explicit.all", 7.0),
                ("explicit.cold", 16.1),
                ("explicit.light", 16.1),
                ("explicit.flat", 10.9)
            ]
        );
        let q = open_query(&w, &lines, 90, 3).unwrap();
        assert_eq!(q["query"]["stats"][0]["type"], "count");
        assert_eq!(q["query"]["stats"][0]["value"]["min"], 3);
        assert!(open_query(&w, &[], 90, 1).is_none());
        assert_eq!(open_tries(5), [5, 4, 3]);
        assert_eq!(open_tries(3), [3, 2]);
        assert_eq!(open_tries(1), [1]);
    }

    #[test]
    fn query_needs_the_top_stat_and_allows_missing_ones() {
        let s = |id: &str, value| WantStat {
            id: id.into(),
            value,
        };
        let w = want("Boots", &[], &[]);
        let list = [s("a", 25.0), s("b", 100.0), s("c", 10.0), s("d", 50.0)];
        let q = query(&w, &list, 90, 1).unwrap();
        let g = &q["query"]["stats"];
        assert_eq!(g[0]["type"], "and");
        assert_eq!(g[0]["filters"][0]["id"], "a");
        assert_eq!(g[0]["filters"][0]["value"]["min"], 17.5);
        assert_eq!(g[1]["type"], "count");
        assert_eq!(g[1]["value"]["min"], 2);
        assert_eq!(g[1]["filters"].as_array().unwrap().len(), 3);
        let f = &q["query"]["filters"];
        assert_eq!(
            f["type_filters"]["filters"]["category"]["option"],
            "armour.boots"
        );
        assert_eq!(f["req_filters"]["filters"]["lvl"]["max"], 90);
        assert_eq!(q["sort"]["price"], "asc");
        // Chỉ một stat: không có nhóm count rỗng.
        let one = query(&w, &list[..1], 90, 1).unwrap();
        assert_eq!(one["query"]["stats"].as_array().unwrap().len(), 1);
        assert!(query(&w, &[], 90, 1).is_none());
    }

    fn rates() -> PriceTable {
        let mut t = PriceTable::empty("x");
        t.primary = "divine".into();
        t.rates = [("exalted".to_string(), 100.0)].into();
        t
    }

    #[test]
    fn one_seller_counts_once() {
        let l = [(1, Some("a")), (2, Some("a")), (3, Some("b")), (4, None)];
        let kept: Vec<i32> = one_per_seller(&l, |x| x.1).iter().map(|x| x.0).collect();
        assert_eq!(kept, [1, 3, 4]);
    }

    #[test]
    fn estimate_ignores_bait_and_unknown_currency() {
        let l = |v: &[(f64, &str)]| -> Vec<(f64, String)> {
            v.iter().map(|(a, c)| (*a, c.to_string())).collect()
        };
        let list = l(&[
            (1.0, "exalted"),
            (50.0, "exalted"),
            (1.0, "mirror"),
            (1.0, "divine"),
            (60.0, "exalted"),
            (2.0, "divine"),
        ]);
        assert_eq!(estimate(&rates(), &list), Some(0.6));
        assert_eq!(estimate(&rates(), &l(&[(1.0, "mirror")])), None);
    }

    #[test]
    fn plan_spends_the_budget_where_it_helps_most() {
        let o = |slot: &str, gain, price| Offer {
            slot: slot.into(),
            gain,
            price,
        };
        let list = [
            o("Weapon 1", 0.9, 5.0),
            o("Boots", 0.2, 0.5),
            o("Ring 1", 0.3, 2.0),
            o("Belt", 0.0, 0.1),
        ];
        // Đáng tiền nhất là giày (0,4 mỗi divine), rồi vũ khí, rồi nhẫn.
        let p = plan(&list, 5.6);
        assert_eq!(p.buy, ["Boots", "Weapon 1"]);
        assert_eq!(p.later, ["Ring 1"]);
        assert!((p.left - 0.1).abs() < 1e-9);
        // Không đủ tiền mua vũ khí: mua hai món nhỏ.
        assert_eq!(plan(&list, 3.0).buy, ["Boots", "Ring 1"]);
        assert!(plan(&list, 0.0).buy.is_empty());
    }

    #[test]
    fn every_lab_item_can_be_searched_and_weighed() {
        let c: Value =
            serde_json::from_str(include_str!("../../buildgen/data/poe2_lab.json")).unwrap();
        for (b, g) in ["builds", "plays"]
            .iter()
            .flat_map(|k| c[*k].as_array().unwrap())
            .flat_map(|b| b["gear"].as_array().unwrap().iter().map(move |g| (b, g)))
        {
            let w: Want = serde_json::from_value(g.clone()).unwrap();
            assert!(category(&w.kind).is_some(), "{} {}", w.slot, w.kind);
            // Món chỉ thêm Mana cho build đã đủ Mana nhờ flask thì đúng là không thêm gì, và `plan` không xếp nó vào danh sách mua.
            let spare = b["mana_uptime"].as_f64().unwrap_or(1.0) >= 1.0
                && (g["mods"].as_array().unwrap().iter())
                    .all(|m| m.as_str().unwrap().contains("Mana"));
            let gain = g["gain"].as_f64().unwrap();
            assert!(gain > 0.0 || gain == 0.0 && spare, "{g}");
        }
    }
}
