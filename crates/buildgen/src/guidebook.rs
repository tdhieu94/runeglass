//! Đọc build guide gồm nhiều giai đoạn từ các file `.build` (định dạng Build Planner của
//! GGG). Mobalytics xuất mỗi variant của guide thành một file, ví dụ
//! `Act 1 - <tên guide>.build`, `Act 3, 4 - <tên guide>.build`, `Late Endgame - ...`.
//!
//! Người dùng tự tải file từ trang guide (nút "Download Build File") rồi chọn trong app;
//! app không tự truy cập trang guide nào.

use crate::data::{gems, graph, NodeKind};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::OnceLock;

/// Một file `.build` người dùng chọn: tên file và nội dung.
#[derive(Debug, Clone, Deserialize)]
pub struct BuildFile {
    pub name: String,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GuideGem {
    pub id: String,
    pub name: String,
    pub icon: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GuideSkill {
    pub id: String,
    pub name: String,
    pub icon: String,
    #[serde(default)]
    pub note: Option<String>,
    pub supports: Vec<GuideGem>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GuideNode {
    pub id: String,
    pub name: String,
    /// "notable", "keystone" hoặc "ascendancy".
    pub kind: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GuideItem {
    /// Ô trong game: Weapon1, Helm1, Ring2...
    pub slot: String,
    #[serde(default)]
    pub unique: Option<String>,
    /// Loại đồ (dòng đầu của ghi chú), ví dụ "Glass Shank".
    pub base: String,
    /// Chỉ số cần tìm theo thứ tự ưu tiên của tác giả guide.
    pub lines: Vec<String>,
    /// Level nên bắt đầu dùng món này (nếu guide ghi).
    #[serde(default)]
    pub from: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GuideStage {
    /// Tên giai đoạn, ví dụ "Act 3, 4" hoặc "Early-Mid Endgame".
    pub title: String,
    /// Các act của cốt truyện mà giai đoạn này dành cho (rỗng = không gắn act).
    pub acts: Vec<u32>,
    pub endgame: bool,
    /// Khoảng level của giai đoạn khi guide chia theo level ("22-32", "41-Maps").
    #[serde(default)]
    pub levels: Option<(u32, u32)>,
    pub skills: Vec<GuideSkill>,
    /// Mọi node passive (id trong Build Planner), để so sánh giữa các giai đoạn.
    pub passive_ids: Vec<String>,
    /// Chỉ các node đáng nhắc: notable, keystone, ascendancy.
    pub key_nodes: Vec<GuideNode>,
    pub items: Vec<GuideItem>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GuideBook {
    pub title: String,
    pub author: String,
    pub link: String,
    pub ascendancy: String,
    pub stages: Vec<GuideStage>,
    /// Số gem / node không tra được tên (dữ liệu cũ hơn guide).
    #[serde(default)]
    pub unknown: usize,
}

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum GuideError {
    #[error("không có file .build nào")]
    Empty,
    #[error("file {0} không đọc được: {1}")]
    Bad(String, String),
}

// ---- Định dạng file .build (chỉ phần cần đọc) ----

#[derive(Deserialize)]
#[serde(untagged)]
enum IdOrObj {
    Id(String),
    Obj {
        id: String,
        #[serde(default)]
        weapon_set: Option<u32>,
    },
}

impl IdOrObj {
    fn id(&self) -> &str {
        match self {
            IdOrObj::Id(s) => s,
            IdOrObj::Obj { id, .. } => id,
        }
    }

    fn weapon_set(&self) -> Option<u32> {
        match self {
            IdOrObj::Id(_) => None,
            IdOrObj::Obj { weapon_set, .. } => *weapon_set,
        }
    }
}

#[derive(Deserialize)]
struct RawSkill {
    id: String,
    #[serde(default)]
    additional_text: Option<String>,
    #[serde(default)]
    support_skills: Vec<IdOrObj>,
}

#[derive(Deserialize)]
struct RawSlot {
    inventory_id: String,
    #[serde(default)]
    unique_name: Option<String>,
    #[serde(default)]
    additional_text: Option<String>,
    #[serde(default)]
    level_interval: Option<[u32; 2]>,
}

#[derive(Deserialize)]
struct RawBuild {
    #[serde(default)]
    name: String,
    #[serde(default)]
    author: String,
    #[serde(default)]
    link: String,
    #[serde(default)]
    ascendancy: Option<String>,
    #[serde(default)]
    passives: Vec<IdOrObj>,
    #[serde(default)]
    skills: Vec<RawSkill>,
    #[serde(default)]
    inventory_slots: Vec<RawSlot>,
}

pub(crate) fn node_index() -> &'static HashMap<&'static str, usize> {
    static I: OnceLock<HashMap<&'static str, usize>> = OnceLock::new();
    I.get_or_init(|| {
        let g = graph();
        // Id riêng của class ("shadow_class_start1") trỏ về node gốc cùng vị trí.
        let swaps = g
            .all_swaps()
            .filter_map(|s| Some((s.id.as_str(), *g.index.get(&s.h)?)));
        let mut m: HashMap<&'static str, usize> = swaps.collect();
        m.extend(g.nodes.iter().enumerate().map(|(i, n)| (n.id.as_str(), i)));
        m
    })
}

/// Tên riêng của node đổi theo class, khi guide ghi bằng id riêng đó.
fn swap_name(id: &str) -> Option<&'static str> {
    graph()
        .all_swaps()
        .find(|s| s.id == id)
        .map(|s| s.name.as_str())
}

/// "Metadata/Items/Gems/SkillGemShadowAssault" -> "Shadow Assault" khi không có trong dữ liệu.
fn fallback_gem_name(id: &str) -> String {
    let last = id.rsplit('/').next().unwrap_or(id);
    let core = last
        .trim_start_matches("SkillGem")
        .trim_start_matches("SupportGem");
    let mut out = String::new();
    for (i, c) in core.chars().enumerate() {
        if i > 0 && c.is_uppercase() {
            out.push(' ');
        }
        out.push(c);
    }
    out
}

/// Tra gem theo id. Mobalytics đôi khi ghi "Metadata/Items/Gem/..." thay vì ".../Gems/...".
fn gem(id: &str, unknown: &mut usize) -> GuideGem {
    let db = gems();
    let found = db
        .get(id)
        .or_else(|| db.get(&id.replace("/Items/Gem/", "/Items/Gems/")))
        .or_else(|| db.get(&id.replace("/Items/Gems/", "/Items/Gem/")));
    match found {
        Some(g) => GuideGem {
            id: g.id.clone(),
            name: g.name.clone(),
            icon: g.icon_url(),
        },
        None => {
            *unknown += 1;
            GuideGem {
                id: id.to_string(),
                name: fallback_gem_name(id),
                icon: String::new(),
            }
        }
    }
}

/// "Act 3, 4" -> [3, 4]; "Act 1-3" -> [1, 2, 3]; không phải act -> [].
pub fn parse_acts(title: &str) -> Vec<u32> {
    let low = title.trim().to_lowercase();
    let Some(rest) = low.strip_prefix("act") else {
        return Vec::new();
    };
    let mut acts = Vec::new();
    let norm: String = rest
        .chars()
        .map(|c| {
            if c.is_ascii_digit() || c == '-' {
                c
            } else {
                ' '
            }
        })
        .collect();
    for part in norm.split_whitespace() {
        let nums: Vec<u32> = part.split('-').filter_map(|x| x.parse().ok()).collect();
        match nums.as_slice() {
            [a] => acts.push(*a),
            [a, b] if a <= b && b - a < 10 => acts.extend(*a..=*b),
            _ => {}
        }
    }
    acts.sort_unstable();
    acts.dedup();
    acts
}

/// "22-32" -> (22, 32); "41-Maps" hoặc "41+" -> (41, 100); không phải khoảng level -> None.
fn parse_levels(title: &str) -> Option<(u32, u32)> {
    let low = title.trim().to_lowercase();
    let low = ["levels", "level", "lvl", "lv"]
        .iter()
        .find_map(|p| low.strip_prefix(p))
        .unwrap_or(&low)
        .trim_start_matches(['.', ' ']);
    let digits = low.len() - low.trim_start_matches(|c: char| c.is_ascii_digit()).len();
    let from: u32 = low[..digits].parse().ok()?;
    let rest = low[digits..].trim();
    if rest == "+" {
        return Some((from, 100));
    }
    let to = rest.strip_prefix(['-', '–'])?.trim();
    let to = match to.parse() {
        Ok(n) => n,
        Err(_) if to.starts_with("map") || to.starts_with("endgame") => 100,
        Err(_) => return None,
    };
    (from <= to && to <= 100).then_some((from, to))
}

fn is_endgame(title: &str) -> bool {
    let low = title.to_lowercase();
    ["endgame", "map", "min/max", "minmax"]
        .iter()
        .any(|w| low.contains(w))
}

/// Thứ tự các giai đoạn endgame theo chữ đầu: Early < Mapping < Mid < Late < Min/Max.
fn endgame_rank(title: &str) -> u32 {
    let low = title.to_lowercase();
    ["early", "map", "mid", "late", "min"]
        .iter()
        .position(|w| low.starts_with(w))
        .unwrap_or(5) as u32
}

/// Mobalytics nối thêm vào cuối danh sách passive các node thuộc tính của cả guide (để ghi lựa
/// chọn Str/Dex/Int), kể cả node giai đoạn này chưa cộng. Trả về số passive thật sự của giai đoạn.
fn own_passives(list: &[IdOrObj]) -> usize {
    let node = |p: &IdOrObj| node_index().get(p.id()).map(|&i| &graph().nodes[i]);
    let Some(last) = list
        .iter()
        .rposition(|p| node(p).is_some_and(|n| n.asc.is_some()))
    else {
        return list.len();
    };
    let (own, tail) = list.split_at(last + 1);
    let copied = tail.iter().all(|p| {
        p.weapon_set().is_none() && node(p).is_some_and(|n| n.kind == NodeKind::Attribute)
    }) && tail.iter().any(|p| own.iter().any(|o| o.id() == p.id()));
    if copied {
        own.len()
    } else {
        list.len()
    }
}

/// Tách "Act 1 - [1.0] Perma Eclipse..." thành ("Act 1", "[1.0] Perma Eclipse...").
fn split_variant(name: &str) -> (String, String) {
    // Tác giả hay đặt biểu tượng trước tên giai đoạn.
    let name = name.trim_start_matches(|c: char| !c.is_alphanumeric() && c != '[' && c != '(');
    match name.split_once(" - ") {
        Some((v, rest)) => (v.trim().to_string(), rest.trim().to_string()),
        None => (name.trim().to_string(), String::new()),
    }
}

fn parse_item(s: &RawSlot) -> Option<GuideItem> {
    let text = s.additional_text.clone().unwrap_or_default();
    let mut lines = text.lines().map(str::trim).filter(|l| !l.is_empty());
    let base = lines.next().unwrap_or("").to_string();
    if base.is_empty() && s.unique_name.is_none() {
        return None;
    }
    Some(GuideItem {
        slot: s.inventory_id.clone(),
        unique: s.unique_name.clone(),
        base,
        lines: lines.map(str::to_string).collect(),
        from: s.level_interval.map(|[a, _]| a).filter(|&a| a > 1),
    })
}

fn parse_stage(
    file: &BuildFile,
    unknown: &mut usize,
) -> Result<(GuideStage, RawBuild), GuideError> {
    let raw: RawBuild = serde_json::from_str(file.text.trim_start_matches('\u{feff}'))
        .map_err(|e| GuideError::Bad(file.name.clone(), e.to_string()))?;
    let label = if raw.name.trim().is_empty() {
        file.name.trim_end_matches(".build").to_string()
    } else {
        raw.name.clone()
    };
    let (title, _) = split_variant(&label);
    let acts = parse_acts(&title);
    let levels = parse_levels(&title).filter(|_| acts.is_empty());
    let endgame = acts.is_empty() && levels.is_none() && is_endgame(&title);

    let skills = raw
        .skills
        .iter()
        .map(|s| {
            let g = gem(&s.id, unknown);
            GuideSkill {
                id: g.id,
                name: g.name,
                icon: g.icon,
                note: s.additional_text.clone().filter(|t| !t.trim().is_empty()),
                supports: s
                    .support_skills
                    .iter()
                    .map(|x| gem(x.id(), unknown))
                    .collect(),
            }
        })
        .collect();

    let g = graph();
    let idx = node_index();
    let mut passive_ids = Vec::new();
    let mut key_nodes = Vec::new();
    for p in &raw.passives[..own_passives(&raw.passives)] {
        let id = p.id().to_string();
        if passive_ids.contains(&id) {
            continue;
        }
        match idx.get(id.as_str()).map(|&i| &g.nodes[i]) {
            Some(n) => {
                let kind = match (n.kind, n.asc.is_some()) {
                    (NodeKind::AscStart, _) => None,
                    (_, true) if n.kind == NodeKind::Notable => Some("ascendancy"),
                    (NodeKind::Keystone, _) => Some("keystone"),
                    (NodeKind::Notable, _) => Some("notable"),
                    _ => None,
                };
                if let Some(kind) = kind {
                    key_nodes.push(GuideNode {
                        id: id.clone(),
                        name: swap_name(&id).unwrap_or(&n.name).to_string(),
                        kind: kind.to_string(),
                    });
                }
            }
            None => *unknown += 1,
        }
        passive_ids.push(id);
    }

    let items = raw.inventory_slots.iter().filter_map(parse_item).collect();
    Ok((
        GuideStage {
            title,
            acts,
            endgame,
            levels,
            skills,
            passive_ids,
            key_nodes,
            items,
        },
        raw,
    ))
}

/// Đọc các file `.build` của một guide thành danh sách giai đoạn theo thứ tự chơi:
/// các act trước (theo act nhỏ nhất), rồi endgame (Early, Mid, Late), rồi phần còn lại.
pub fn import(files: &[BuildFile], title_hint: &str) -> Result<GuideBook, GuideError> {
    let files: Vec<&BuildFile> = files
        .iter()
        .filter(|f| f.name.to_lowercase().ends_with(".build"))
        .collect();
    if files.is_empty() {
        return Err(GuideError::Empty);
    }
    let mut unknown = 0;
    let mut stages = Vec::new();
    let mut first: Option<RawBuild> = None;
    for f in &files {
        let (stage, raw) = parse_stage(f, &mut unknown)?;
        stages.push(stage);
        if first.is_none() {
            first = Some(raw);
        }
    }
    stages.sort_by_key(|s| {
        if let Some(&a) = s.acts.first() {
            (0, a, 0)
        } else if let Some((from, _)) = s.levels {
            (0, from, 1)
        } else if s.endgame {
            (1, 0, endgame_rank(&s.title))
        } else {
            (2, 0, 0)
        }
    });
    let raw = first.unwrap();
    let ascendancy = raw
        .ascendancy
        .as_deref()
        .and_then(|id| {
            graph()
                .classes
                .iter()
                .flat_map(|c| c.ascendancies.iter())
                .find(|a| a.id == id)
                .map(|a| a.name.clone())
        })
        .unwrap_or_default();
    let title = if !title_hint.trim().is_empty() {
        title_hint.trim().to_string()
    } else {
        split_variant(&raw.name).1
    };
    Ok(GuideBook {
        title,
        author: raw.author,
        link: raw.link,
        ascendancy,
        stages,
        unknown,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn acts_from_title() {
        assert_eq!(parse_acts("Act 1"), vec![1]);
        assert_eq!(parse_acts("Act 3, 4"), vec![3, 4]);
        assert_eq!(parse_acts("Acts 1-3"), vec![1, 2, 3]);
        assert!(parse_acts("Early-Mid Endgame").is_empty());
    }

    #[test]
    fn gem_name_fallback() {
        assert_eq!(
            fallback_gem_name("Metadata/Items/Gem/SkillGemFooBar"),
            "Foo Bar"
        );
    }

    #[test]
    fn levels_from_title() {
        assert_eq!(parse_levels("1-21"), Some((1, 21)));
        assert_eq!(parse_levels("Level 22 - 32"), Some((22, 32)));
        assert_eq!(parse_levels("41-Maps"), Some((41, 100)));
        assert_eq!(parse_levels("Lv. 65+"), Some((65, 100)));
        for t in ["Mapping", "Act 1", "1.0 Endgame", "3 Curse"] {
            assert_eq!(parse_levels(t), None, "{t}");
        }
    }

    /// Guide chia theo level, có biểu tượng trước tên và danh sách thuộc tính lặp ở cuối.
    #[test]
    fn level_stages_and_repeated_attributes() {
        let g = graph();
        let pick = |f: &dyn Fn(&crate::data::Node) -> bool, n: usize| -> Vec<&str> {
            let mut l: Vec<&str> = g.nodes.iter().filter(|x| f(x)).map(|x| &x.id[..]).collect();
            l.truncate(n);
            l
        };
        let attr = pick(&|n| n.kind == NodeKind::Attribute && n.asc.is_none(), 3);
        let small = pick(&|n| n.kind == NodeKind::Small && n.asc.is_none(), 1);
        let asc = pick(&|n| n.kind == NodeKind::Notable && n.asc.is_some(), 1);
        let skill = "Metadata/Items/Gems/SkillGemShroud";
        // Node thuộc tính thứ hai và thứ ba chỉ có trong phần lặp: giai đoạn này chưa cộng.
        let list = [small[0], attr[0], asc[0], attr[0], attr[1], attr[2]];
        let files: Vec<BuildFile> = [
            "💀Min/Max (WIP)",
            "⭐Mapping",
            "🔰41-Maps",
            "🔰1-21",
            "🔰22-32",
        ]
        .iter()
        .map(|n| file(n, skill, &list))
        .collect();
        let book = import(&files, "").unwrap();
        let got: Vec<_> = book
            .stages
            .iter()
            .map(|s| (s.title.as_str(), s.levels, s.endgame))
            .collect();
        assert_eq!(
            got,
            [
                ("1-21", Some((1, 21)), false),
                ("22-32", Some((22, 32)), false),
                ("41-Maps", Some((41, 100)), false),
                ("Mapping", None, true),
                ("Min/Max (WIP)", None, true),
            ]
        );
        assert_eq!(book.stages[0].passive_ids, [small[0], attr[0], asc[0]]);
        // Không lặp lại node nào thì giữ nguyên: đó là điểm cộng thật.
        let plain = import(&[file("Mapping", skill, &[small[0], asc[0], attr[1]])], "").unwrap();
        assert_eq!(plain.stages[0].passive_ids.len(), 3);
    }

    fn file(name: &str, skill: &str, passives: &[&str]) -> BuildFile {
        let p: Vec<String> = passives.iter().map(|s| format!("\"{s}\"")).collect();
        BuildFile {
            name: format!("{name} - Test guide.build"),
            text: format!(
                r#"{{"name":"{name} - Test guide","author":"me","link":"https://example.com/g","ascendancy":"Monk3",
                "passives":[{}],
                "skills":[{{"id":"{skill}","support_skills":["Metadata/Items/Gem/SupportGemConceal"]}}],
                "inventory_slots":[{{"inventory_id":"Weapon1","additional_text":"Glass Shank\n1. Physical Damage\n2. +1 Melee","level_interval":[5,100],"slot_x":0,"slot_y":0}}]}}"#,
                p.join(",")
            ),
        }
    }

    #[test]
    fn stages_sorted_and_named() {
        let g = graph();
        let notable = g
            .nodes
            .iter()
            .find(|n| n.kind == NodeKind::Notable && n.asc.is_none())
            .unwrap();
        let small = g
            .nodes
            .iter()
            .find(|n| n.kind == NodeKind::Small && n.asc.is_none())
            .unwrap();
        let files = vec![
            file(
                "Late Endgame",
                "Metadata/Items/Gems/SkillGemShroud",
                &[&small.id],
            ),
            file(
                "Act 3, 4",
                "Metadata/Items/Gems/SkillGemShroud",
                &[&small.id, &notable.id],
            ),
            file(
                "Early-Mid Endgame",
                "Metadata/Items/Gems/SkillGemShroud",
                &[&small.id],
            ),
            file("Act 1", "Metadata/Items/Gems/SkillGemShroud", &[&small.id]),
        ];
        let book = import(&files, "").unwrap();
        let titles: Vec<&str> = book.stages.iter().map(|s| s.title.as_str()).collect();
        assert_eq!(
            titles,
            ["Act 1", "Act 3, 4", "Early-Mid Endgame", "Late Endgame"]
        );
        assert_eq!(book.title, "Test guide");
        assert_eq!(book.ascendancy, "Acolyte of Chayula");
        let act34 = &book.stages[1];
        assert_eq!(act34.acts, vec![3, 4]);
        assert_eq!(act34.passive_ids.len(), 2);
        assert_eq!(act34.key_nodes.len(), 1);
        assert_eq!(act34.key_nodes[0].name, notable.name);
        assert_eq!(act34.skills[0].name, "Shroud");
        assert_eq!(act34.skills[0].supports[0].name, "Conceal");
        let it = &act34.items[0];
        assert_eq!(it.base, "Glass Shank");
        assert_eq!(it.lines, ["1. Physical Damage", "2. +1 Melee"]);
        assert_eq!(it.from, Some(5));
        assert!(book.stages[2].endgame);
    }

    #[test]
    fn rejects_empty() {
        assert_eq!(import(&[], ""), Err(GuideError::Empty));
    }
}
