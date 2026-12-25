//! Đích của "Build đang theo": một giai đoạn của build guide, hoặc build app dựng, đưa về cùng một dạng
//! để cố vấn so với build của người chơi.

use crate::data::{gems, graph, NodeKind};
use crate::guidebook::{node_index, GuideBook, GuideItem};
use crate::Generated;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DestGem {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DestSkill {
    pub id: String,
    pub name: String,
    pub supports: Vec<DestGem>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Dest {
    /// Tên để hiện: tên giai đoạn của guide, hoặc skill chính của build app dựng.
    pub name: String,
    pub class: String,
    pub ascendancy: String,
    pub skills: Vec<DestSkill>,
    /// Node passive và Ascendancy cần có (hash của cây).
    pub nodes: Vec<u32>,
    /// Node của các giai đoạn sau: cộng sớm thì không coi là thừa.
    pub later: Vec<u32>,
    /// Đồ theo ô của game ("Helm1").
    pub items: Vec<GuideItem>,
}

/// Build của người chơi khác với đích ở đâu.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Clash {
    /// Khác class: không đi tới đích được.
    Class,
    /// Cùng class, khác Ascendancy.
    Ascendancy,
}

/// Ô trong file .build và tên ô của PoB.
const SLOTS: [(&str, &str); 12] = [
    ("Weapon1", "Weapon 1"),
    ("Offhand1", "Weapon 2"),
    ("Helm1", "Helmet"),
    ("BodyArmour1", "Body Armour"),
    ("Gloves1", "Gloves"),
    ("Boots1", "Boots"),
    ("Amulet1", "Amulet"),
    ("Ring1", "Ring 1"),
    ("Ring2", "Ring 2"),
    ("Belt1", "Belt"),
    // Guide chỉ ghi chung một ô cho cả bộ.
    ("Flask1", "Flask"),
    ("Charm1", "Charm"),
];

/// "Helm1" -> "Helmet"; ô PoB không có (jewel, bộ vũ khí thứ hai) -> None.
pub fn pob_slot(slot: &str) -> Option<&'static str> {
    SLOTS.iter().find(|s| s.0 == slot).map(|s| s.1)
}

fn hashes<'a>(ids: impl Iterator<Item = &'a String>) -> Vec<u32> {
    let g = graph();
    let mut out: Vec<u32> = Vec::new();
    for n in ids.filter_map(|id| node_index().get(id.as_str()).map(|&i| &g.nodes[i])) {
        if !matches!(n.kind, NodeKind::ClassStart | NodeKind::AscStart) && !out.contains(&n.h) {
            out.push(n.h);
        }
    }
    out
}

/// Class của một Ascendancy, theo tên hoặc id. Rỗng khi guide không ghi.
fn class_of(ascendancy: &str) -> String {
    graph()
        .classes
        .iter()
        .find(|c| {
            c.ascendancies
                .iter()
                .any(|a| a.name == ascendancy || a.id == ascendancy)
        })
        .map(|c| c.name.clone())
        .unwrap_or_default()
}

/// Class và Ascendancy của build nhân vật so với đích. Tên rỗng là chưa biết, không coi là khác.
pub fn clash(dest: (&str, &str), class: &str, ascendancy: &str) -> Option<Clash> {
    let (want_class, want_asc) = dest;
    let differ = |a: &str, b: &str| !a.is_empty() && !b.is_empty() && !a.eq_ignore_ascii_case(b);
    if differ(want_class, class) {
        return Some(Clash::Class);
    }
    (differ(want_asc, ascendancy) && !ascendancy.eq_ignore_ascii_case("none"))
        .then_some(Clash::Ascendancy)
}

/// Client.txt và PoB ghi tên Ascendancy khi đã chọn, chưa chọn thì ghi tên class. -> (class, Ascendancy).
pub fn who(name: &str) -> (String, String) {
    match class_of(name) {
        c if c.is_empty() => (name.to_string(), String::new()),
        c => (c, name.to_string()),
    }
}

/// Class và Ascendancy của guide.
pub fn book_class(book: &GuideBook) -> (String, String) {
    (class_of(&book.ascendancy), book.ascendancy.clone())
}

impl Dest {
    pub fn from_book(book: &GuideBook, stage: usize) -> Option<Dest> {
        let s = book.stages.get(stage)?;
        let (class, ascendancy) = book_class(book);
        Some(Dest {
            name: s.title.clone(),
            class,
            ascendancy,
            // Gem không tra được tên thì PoB cũng không có.
            skills: s
                .skills
                .iter()
                .filter(|k| gems().get(&k.id).is_some())
                .map(|k| DestSkill {
                    id: k.id.clone(),
                    name: k.name.clone(),
                    supports: k
                        .supports
                        .iter()
                        .map(|g| DestGem {
                            id: g.id.clone(),
                            name: g.name.clone(),
                        })
                        .collect(),
                })
                .collect(),
            nodes: hashes(s.passive_ids.iter()),
            later: hashes(book.stages[stage + 1..].iter().flat_map(|s| &s.passive_ids)),
            items: s.items.clone(),
        })
    }

    /// Phần của build app dựng mà nhân vật ở `level` dùng được.
    pub fn from_plan(p: &Generated, level: u32) -> Dest {
        let gem = |g: &crate::GemPick| DestGem {
            id: g.id.clone(),
            name: g.name.clone(),
        };
        let skill = |g: &crate::GemPick, supports: &[crate::GemPick]| DestSkill {
            id: g.id.clone(),
            name: g.name.clone(),
            supports: supports.iter().map(gem).collect(),
        };
        let mut skills = vec![skill(&p.main_skill, &p.supports)];
        skills.extend(p.auras.iter().map(|a| skill(a, &[])));
        skills.extend(p.extras.iter().map(|x| skill(&x.gem, &x.supports)));
        let nodes = || p.passives.iter().chain(&p.ascendancy_nodes);
        Dest {
            name: p.main_skill.name.clone(),
            class: p.class.clone(),
            ascendancy: p.ascendancy.clone(),
            skills,
            nodes: hashes(nodes().filter(|a| a.level <= level).map(|a| &a.id)),
            later: hashes(nodes().filter(|a| a.level > level).map(|a| &a.id)),
            items: plan_items(p),
        }
    }
}

/// Đồ của build app dựng, cùng dạng với đồ trong guide.
pub fn plan_items(p: &Generated) -> Vec<GuideItem> {
    let flasks = p.kit.iter().flat_map(|k| &k.flasks).map(|f| &f.piece);
    p.gear
        .iter()
        .chain(flasks)
        .filter_map(|g| {
            // Game và guide để flask và charm chung một ô.
            let pouch = g.slot.starts_with("Flask ") || g.slot.starts_with("Charm ");
            let name = if pouch { "Flask" } else { g.slot.as_str() };
            Some(GuideItem {
                slot: SLOTS.iter().find(|s| s.1 == name)?.0.to_string(),
                unique: None,
                base: g.base.clone(),
                lines: g.mods.clone(),
                from: None,
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::guidebook::{import, BuildFile};

    fn book() -> GuideBook {
        let g = graph();
        let start = g.classes.iter().find(|c| c.name == "Monk").unwrap();
        let first = g.adj[g.index[&start.start]]
            .iter()
            .map(|&i| &g.nodes[i])
            .find(|n| n.kind != NodeKind::ClassStart && n.asc.is_none())
            .unwrap();
        let file = |name: &str, passives: &str| BuildFile {
            name: format!("{name}.build"),
            text: format!(
                r#"{{"name":"{name} - Thu","ascendancy":"{}","passives":[{passives}],
                "skills":[{{"id":"Metadata/Items/Gems/SkillGemSpark"}},{{"id":"Metadata/Items/Gems/SkillGemKhongCo"}}],
                "inventory_slots":[{{"inventory_id":"Helm1","additional_text":"Hat\n1. Life"}}]}}"#,
                start.ascendancies[0].id
            ),
        };
        let id = format!("\"{}\"", first.id);
        import(&[file("Act 1", ""), file("Act 2", &id)], "").unwrap()
    }

    #[test]
    fn a_guide_stage_becomes_a_destination() {
        let b = book();
        let d = Dest::from_book(&b, 0).unwrap();
        assert_eq!((d.name.as_str(), d.class.as_str()), ("Act 1", "Monk"));
        // Node của giai đoạn sau chưa cần, nhưng cộng sớm cũng không thừa.
        assert_eq!((d.nodes.len(), d.later.len()), (0, 1));
        assert_eq!(d.skills.len(), 1);
        assert_eq!(pob_slot(&d.items[0].slot), Some("Helmet"));
        assert!(Dest::from_book(&b, 2).is_none());
    }

    #[test]
    fn tells_a_different_class_from_a_different_ascendancy() {
        let d = ("Monk", "Invoker");
        assert_eq!(clash(d, "Witch", "Lich"), Some(Clash::Class));
        assert_eq!(clash(d, "Monk", "Chayula"), Some(Clash::Ascendancy));
        // Chưa chọn Ascendancy, hoặc guide không ghi class.
        assert_eq!(clash(d, "Monk", "None"), None);
        assert_eq!(clash(d, "Monk", ""), None);
        assert_eq!(clash(("", ""), "Witch", "Lich"), None);
    }

    #[test]
    fn reads_the_class_from_an_ascendancy_name() {
        let c = graph().classes.iter().find(|c| c.name == "Monk").unwrap();
        let asc = &c.ascendancies[0].name;
        assert_eq!(who(asc), ("Monk".to_string(), asc.clone()));
        assert_eq!(who("Monk"), ("Monk".to_string(), String::new()));
    }

    #[test]
    fn a_plan_only_asks_for_what_the_level_allows() {
        let p = crate::generate(&crate::Request {
            class: "Monk".into(),
            ascendancy: graph()
                .classes
                .iter()
                .find(|c| c.name == "Monk")
                .unwrap()
                .ascendancies[0]
                .id
                .clone(),
            main_skill: "Metadata/Items/Gems/SkillGemSpark".into(),
            level: 60,
            defence: None,
        })
        .unwrap();
        let (young, old) = (Dest::from_plan(&p, 20), Dest::from_plan(&p, 60));
        assert!(young.nodes.len() < old.nodes.len());
        assert_eq!(
            young.nodes.len() + young.later.len(),
            old.nodes.len() + old.later.len()
        );
        assert_eq!(old.skills[0].id, p.main_skill.id);
    }
}
