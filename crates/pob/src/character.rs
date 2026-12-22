//! Chi tiết nhân vật từ XML PoB cho trang nhân vật: đồ kèm từng dòng mod, chỉ số PoB đã lưu,
//! node đã cộng. Chỉ đọc bản build người dùng tự import.

use crate::{active_set, child, PobError};
use serde::Serialize;
use std::collections::{BTreeMap, HashMap};

/// Một món đồ với các dòng đã tính ra số thật (PoB lưu dạng khoảng "(10-20)" + vị trí trong khoảng).
#[derive(Debug, Clone, PartialEq, Default, Serialize)]
pub struct ItemDetail {
    /// Tên ô theo PoB; ngọc trên cây là "Jewel <id node>".
    pub slot: String,
    pub rarity: String,
    pub name: String,
    pub base_type: String,
    pub item_level: Option<u32>,
    pub level_req: Option<u32>,
    pub quality: Option<u32>,
    pub sockets: Option<String>,
    pub runes: Vec<String>,
    /// Chỉ số của món đồ, ví dụ ("Armour", "49").
    pub props: Vec<(String, String)>,
    pub enchants: Vec<String>,
    pub implicits: Vec<String>,
    pub explicits: Vec<String>,
    pub corrupted: bool,
    /// Địa chỉ ảnh; lớp gọi điền vì bảng ảnh nằm ở crate khác.
    pub icon: String,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize)]
pub struct Character {
    /// PlayerStat PoB đã tính lúc xuất mã (ví dụ "Life" -> 920).
    pub stats: BTreeMap<String, f64>,
    pub items: Vec<ItemDetail>,
    /// Node của cây đang dùng.
    pub nodes: Vec<u32>,
    /// Node thuộc tính -> "str" / "dex" / "int" đã chọn.
    pub attributes: BTreeMap<u32, &'static str>,
    /// Node có nhiều lựa chọn (thưởng quest) -> id lựa chọn đã nhận.
    pub variants: BTreeMap<u32, u32>,
}

/// Dòng thông tin trong text item của PoB, không phải mod.
const PROPS: &[&str] = &[
    "Armour",
    "Evasion",
    "Energy Shield",
    "Runic Ward",
    "Ward",
    "Spirit",
    "Block",
    "Charm Slots",
    "Radius",
    "Limited to",
];
const META: &[&str] = &[
    "Unique ID",
    "Crafted",
    "Prefix",
    "Suffix",
    "Base Type Id",
    "Catalyst",
    "CatalystQuality",
    "Selected Variant",
    "Variant",
    "Has Alt Variant",
    "Selected Alt Variant",
    "ArmourBasePercentile",
    "EvasionBasePercentile",
    "EnergyShieldBasePercentile",
    "WardBasePercentile",
    "Talisman Tier",
    "League",
    "Source",
    "Upgrade",
    "Requires Class",
    "Item Class",
];

/// "(85-123)" với vị trí 0,63 -> "109". Số lẻ giữ đúng số chữ số thập phân của khoảng.
fn apply_range(line: &str, at: f64) -> String {
    let mut out = String::new();
    let mut rest = line;
    while let Some(open) = rest.find('(') {
        let tail = &rest[open + 1..];
        let parsed = tail.find(')').and_then(|close| {
            let body = &tail[..close];
            // Dấu "-" đầu tiên sau ký tự đầu ngăn hai số (số đầu có thể âm).
            let cut = body.char_indices().skip(1).find(|(_, c)| *c == '-')?.0;
            let (a, b) = (&body[..cut], &body[cut + 1..]);
            let (min, max): (f64, f64) = (a.parse().ok()?, b.parse().ok()?);
            let digits = [a, b]
                .iter()
                .map(|s| s.split_once('.').map_or(0, |x| x.1.len()))
                .max()
                .unwrap_or(0);
            let p = 10f64.powi(digits as i32);
            // Số nhỏ cộng thêm để 0,5 không bị tụt vì sai số dấu phẩy động.
            let v = ((min + at * (max - min)) * p + 0.5 + 1e-6).floor() / p;
            Some((close, v))
        });
        match parsed {
            Some((close, v)) => {
                out.push_str(&rest[..open]);
                out.push_str(&v.to_string());
                rest = &tail[close + 1..];
            }
            None => {
                out.push_str(&rest[..=open]);
                rest = tail;
            }
        }
    }
    out.push_str(rest);
    // "+-5" -> "-5".
    out.replace("+-", "-")
}

#[derive(Default)]
struct Tags<'a> {
    range: Option<f64>,
    enchant: bool,
    variants: Option<&'a str>,
}

/// Tách các thẻ `{…}` đầu dòng.
fn strip_tags(mut line: &str) -> (Tags<'_>, &str) {
    let mut t = Tags::default();
    while let Some(rest) = line.strip_prefix('{') {
        let Some((tag, tail)) = rest.split_once('}') else {
            break;
        };
        match tag.split_once(':') {
            Some(("range", v)) => t.range = v.split(',').next().and_then(|v| v.parse().ok()),
            Some(("variant", v)) => t.variants = Some(v),
            None if tag == "enchant" || tag == "rune" => t.enchant = true,
            _ => {}
        }
        line = tail;
    }
    (t, line.trim())
}

pub fn parse_item(text: &str) -> Option<ItemDetail> {
    let mut lines = text
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .skip_while(|l| !l.starts_with("Rarity: "));
    let rarity = lines.next()?["Rarity: ".len()..].trim().to_lowercase();
    let name = lines.next()?.to_string();
    let mut item = ItemDetail {
        base_type: name.clone(),
        rarity,
        name,
        ..Default::default()
    };
    if matches!(item.rarity.as_str(), "rare" | "unique" | "relic") {
        item.base_type = lines.next()?.to_string();
    }
    let rest: Vec<&str> = lines.collect();
    let variant = rest
        .iter()
        .find_map(|l| l.strip_prefix("Selected Variant: "));
    // Sau "Implicits: N" là N dòng enchant/implicit rồi tới explicit.
    let mut implicits: Option<usize> = None;
    for l in rest {
        if l == "Corrupted" {
            item.corrupted = true;
            continue;
        }
        if let Some((k, v)) = l.split_once(": ").filter(|_| !l.starts_with('{')) {
            let num = || v.trim_end_matches('%').trim_start_matches('+').parse().ok();
            match k {
                "Implicits" => {
                    implicits = Some(v.parse().unwrap_or(0));
                    continue;
                }
                "Item Level" => item.item_level = num(),
                "LevelReq" => item.level_req = num().filter(|n| *n > 0),
                "Quality" => item.quality = num().filter(|n| *n > 0),
                "Sockets" => item.sockets = Some(v.to_string()),
                "Rune" if v != "None" => item.runes.push(v.to_string()),
                "Rune" => {}
                k if PROPS.contains(&k) => item.props.push((k.into(), v.into())),
                k if META.contains(&k) => {}
                // Dòng mod có dấu hai chấm, ví dụ "Grants Skill: Shrapnel Trap".
                _ => push_line(&mut item, l, variant, &mut implicits),
            }
            continue;
        }
        push_line(&mut item, l, variant, &mut implicits);
    }
    Some(item)
}

fn push_line(
    item: &mut ItemDetail,
    raw: &str,
    variant: Option<&str>,
    implicits: &mut Option<usize>,
) {
    let (tags, line) = strip_tags(raw);
    let implicit = match implicits {
        Some(n) if *n > 0 => {
            *n -= 1;
            true
        }
        _ => false,
    };
    if line.is_empty() {
        return;
    }
    if let (Some(only), Some(v)) = (tags.variants, variant) {
        if !only.split(',').any(|x| x == v) {
            return;
        }
    }
    let line = apply_range(line, tags.range.unwrap_or(0.5));
    if tags.enchant {
        item.enchants.push(line);
    } else if implicit {
        item.implicits.push(line);
    } else {
        item.explicits.push(line);
    }
}

pub fn parse(xml: &str) -> Result<Character, PobError> {
    let doc = roxmltree::Document::parse(xml).map_err(|e| PobError::Xml(e.to_string()))?;
    let root = doc.root_element();
    let b = child(root, "Build").ok_or(PobError::NoBuild)?;
    let mut c = Character::default();
    for s in b.children().filter(|c| c.has_tag_name("PlayerStat")) {
        if let (Some(k), Some(v)) = (
            s.attribute("stat"),
            s.attribute("value").and_then(|v| v.parse::<f64>().ok()),
        ) {
            if v.is_finite() {
                c.stats.insert(k.to_string(), v);
            }
        }
    }

    let mut items: HashMap<&str, ItemDetail> = HashMap::new();
    if let Some(it) = child(root, "Items") {
        for n in it.children().filter(|c| c.has_tag_name("Item")) {
            let text: String = n
                .children()
                .filter(|t| t.is_text())
                .filter_map(|t| t.text())
                .collect();
            if let (Some(id), Some(item)) = (n.attribute("id"), parse_item(&text)) {
                items.insert(id, item);
            }
        }
        let set = active_set(it, "ItemSet", "activeItemSet");
        for slot in set.children().filter(|c| c.has_tag_name("Slot")) {
            let found = slot.attribute("itemId").and_then(|id| items.get(id));
            if let (Some(name), Some(item)) = (slot.attribute("name"), found) {
                c.items.push(ItemDetail {
                    slot: name.into(),
                    ..item.clone()
                });
            }
        }
    }

    if let Some(tree) = child(root, "Tree") {
        let specs: Vec<_> = tree.children().filter(|c| c.has_tag_name("Spec")).collect();
        let at = tree
            .attribute("activeSpec")
            .and_then(|v| v.parse::<usize>().ok())
            .unwrap_or(1);
        if let Some(spec) = specs.get(at.saturating_sub(1)).or(specs.first()) {
            let ids = |v: Option<&str>| -> Vec<u32> {
                v.unwrap_or("")
                    .split(',')
                    .filter_map(|n| n.trim().parse().ok())
                    .collect()
            };
            c.nodes = ids(spec.attribute("nodes"));
            for o in spec
                .descendants()
                .filter(|n| n.has_tag_name("AttributeOverride"))
            {
                for (key, attr) in [
                    ("strNodes", "str"),
                    ("dexNodes", "dex"),
                    ("intNodes", "int"),
                ] {
                    for id in ids(o.attribute(key)) {
                        c.attributes.insert(id, attr);
                    }
                }
            }
            for o in spec
                .descendants()
                .filter(|n| n.has_tag_name("VariantOverride"))
            {
                let num = |k: &str| o.attribute(k).and_then(|v| v.parse().ok());
                if let (Some(node), Some(effect)) = (num("nodeId"), num("effectId")) {
                    c.variants.insert(node, effect);
                }
            }
            for s in spec.descendants().filter(|n| n.has_tag_name("Socket")) {
                let found = s.attribute("itemId").and_then(|id| items.get(id));
                if let (Some(node), Some(item)) = (s.attribute("nodeId"), found) {
                    c.items.push(ItemDetail {
                        slot: format!("Jewel {node}"),
                        ..item.clone()
                    });
                }
            }
        }
    }
    Ok(c)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ranges_become_real_numbers() {
        assert_eq!(
            apply_range("+(85-123) to Accuracy Rating", 0.631579),
            "+109 to Accuracy Rating"
        );
        assert_eq!(
            apply_range("(4.1-6) Life Regeneration per second", 0.947368),
            "5.9 Life Regeneration per second"
        );
        assert_eq!(
            apply_range("Adds (1-3) to (5-7) Damage", 0.5),
            "Adds 2 to 6 Damage"
        );
        assert_eq!(apply_range("+(-10--4) to X", 0.0), "-10 to X");
        // Ngoặc không phải khoảng số thì giữ nguyên.
        assert_eq!(
            apply_range("Gain X (Hidden) (a-b)", 0.5),
            "Gain X (Hidden) (a-b)"
        );
    }

    #[test]
    fn item_lines_are_sorted_into_groups() {
        let i = parse_item(
            "\nRarity: RARE\nTest Bane\nPhantom Kris\nUnique ID: abc\nCrafted: true\nPrefix: {range:0}X\n\
             Item Level: 53\nQuality: 0\nSockets: S\nRune: Iron Rune\nLevelReq: 49\nImplicits: 2\n\
             {enchant}{rune}16% increased Physical Damage\n{range:0}+(5-7) to Maximum Darkness\n\
             {tags:attack}{suffix}+2 to Level of all Melee Skills\nGrants Skill: Shrapnel Trap\nCorrupted\n",
        )
        .unwrap();
        assert_eq!(i.base_type, "Phantom Kris");
        assert_eq!(
            (i.item_level, i.level_req, i.quality),
            (Some(53), Some(49), None)
        );
        assert_eq!(i.runes, ["Iron Rune"]);
        assert_eq!(i.enchants, ["16% increased Physical Damage"]);
        assert_eq!(i.implicits, ["+5 to Maximum Darkness"]);
        assert_eq!(
            i.explicits,
            [
                "+2 to Level of all Melee Skills",
                "Grants Skill: Shrapnel Trap"
            ]
        );
        assert!(i.corrupted);
    }

    #[test]
    fn only_selected_variant_is_kept() {
        let i = parse_item(
            "Rarity: UNIQUE\nTest\nRuby Ring\nVariant: Old\nVariant: New\nSelected Variant: 2\nImplicits: 1\n\
             {variant:1}Old implicit\n{variant:1}Old line\n{variant:2,3}New line\nPlain",
        )
        .unwrap();
        assert!(i.implicits.is_empty());
        assert_eq!(i.explicits, ["New line", "Plain"]);
    }

    #[test]
    fn reads_stats_slots_jewels_and_tree() {
        let c = parse(
            r#"<PathOfBuilding2><Build level="57" className="Monk"><PlayerStat stat="Life" value="920"/><PlayerStat stat="Bad" value="inf"/></Build>
            <Items activeItemSet="1"><Item id="1">Rarity: NORMAL
Rawhide Belt</Item><Item id="2">Rarity: MAGIC
Ruby of X
<ModRange id="1" range="0.5"/></Item><ItemSet id="1"><Slot name="Belt" itemId="1"/><Slot name="Helmet" itemId="0"/></ItemSet></Items>
            <Tree activeSpec="2"><Spec nodes="1"/><Spec nodes="4,16"><Sockets><Socket nodeId="9" itemId="2"/></Sockets>
            <Overrides><AttributeOverride strNodes="4" dexNodes="" intNodes="7,8"/><VariantOverride nodeId="16" effectId="53541"/></Overrides></Spec></Tree></PathOfBuilding2>"#,
        )
        .unwrap();
        assert_eq!(c.stats.get("Life"), Some(&920.0));
        assert!(!c.stats.contains_key("Bad"));
        let slots: Vec<_> = c.items.iter().map(|i| i.slot.as_str()).collect();
        assert_eq!(slots, ["Belt", "Jewel 9"]);
        assert_eq!(c.nodes, [4, 16]);
        assert_eq!(c.attributes[&4], "str");
        assert_eq!(c.attributes[&8], "int");
        assert_eq!(c.variants, BTreeMap::from([(16, 53541)]));
    }
}
