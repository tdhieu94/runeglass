//! Chuyển build PoB (PoE2) thành file `.build` cho Build Planner trong game.
//!
//! Định dạng do GGG công bố cho công cụ bên thứ ba:
//! <https://www.pathofexile.com/developer/docs/game> (mục Build Planner, phiên bản 1).
//! Game đọc file trong `Documents\My Games\Path of Exile 2\BuildPlanner` và chỉ HIỂN THỊ
//! node/gem/trang bị cần lấy; người chơi vẫn tự cộng điểm và gắn gem.

use crate::{Build, PobGame, TreeSpec};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::OnceLock;

/// Bảng tra cây passive từ bản xuất chính thức của GGG (tools/datapack/tree.py).
#[derive(Debug, Deserialize)]
pub struct TreeData {
    pub version: String,
    pub ascendancies: HashMap<String, String>,
    pub nodes: HashMap<u32, String>,
}

static TREE_OVERRIDE: OnceLock<String> = OnceLock::new();

/// Dùng bản đồ cây passive mới hơn (tải lúc chạy) thay bản nhúng. Gọi trước lần dùng đầu
/// tiên; JSON hỏng thì vẫn dùng bản nhúng.
pub fn set_tree_override(json: String) {
    let _ = TREE_OVERRIDE.set(json);
}

pub fn tree_data() -> &'static TreeData {
    static DATA: OnceLock<TreeData> = OnceLock::new();
    DATA.get_or_init(|| {
        TREE_OVERRIDE
            .get()
            .and_then(|s| serde_json::from_str(s).ok())
            .unwrap_or_else(|| {
                serde_json::from_str(include_str!("../data/poe2_tree.json"))
                    .expect("data/poe2_tree.json hỏng")
            })
    })
}

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum PlannerError {
    #[error("Build Planner chỉ có trong Path of Exile 2")]
    NotPoe2,
    #[error("build không có cây passive; hãy import lại mã PoB")]
    NoTree,
}

/// Một node: chuỗi id, hoặc object khi có bộ vũ khí / ghi chú.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum Passive {
    Id(String),
    Full {
        id: String,
        #[serde(skip_serializing_if = "is_zero")]
        weapon_set: u8,
        #[serde(skip_serializing_if = "Option::is_none")]
        additional_text: Option<String>,
        /// Khoảng level hiển thị node trong Build Planner, ví dụ [12, 100].
        #[serde(skip_serializing_if = "Option::is_none")]
        level_interval: Option<[u32; 2]>,
    },
}

fn is_zero(v: &u8) -> bool {
    *v == 0
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum Support {
    Id(String),
    Full { id: String, additional_text: String },
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Skill {
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub additional_text: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub support_skills: Vec<Support>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct InventorySlot {
    pub inventory_id: &'static str,
    pub slot_x: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unique_name: Option<String>,
    pub additional_text: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct PlannerBuild {
    pub name: String,
    pub author: String,
    pub description: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ascendancy: Option<String>,
    pub passives: Vec<Passive>,
    pub skills: Vec<Skill>,
    pub inventory_slots: Vec<InventorySlot>,
}

/// Kết quả chuyển đổi, kèm số node/gem không tra được (dữ liệu cũ hoặc build lỗi thời).
#[derive(Debug, Clone, PartialEq)]
pub struct Export {
    pub build: PlannerBuild,
    pub missing_nodes: usize,
    pub missing_gems: usize,
}

/// Tên ô trang bị của PoB -> ô trong game (theo Data/InventorySlots của PoB PoE2).
pub fn inventory_slot(pob: &str) -> Option<(&'static str, u32)> {
    Some(match pob {
        "Weapon 1" => ("Weapon1", 0),
        "Weapon 2" => ("Offhand1", 0),
        "Weapon 1 Swap" => ("Weapon2", 0),
        "Weapon 2 Swap" => ("Offhand2", 0),
        "Weapon 1 Set 3" => ("Weapon3", 0),
        "Weapon 2 Set 3" => ("Offhand3", 0),
        "Helmet" => ("Helm1", 0),
        "Body Armour" => ("BodyArmour1", 0),
        "Gloves" => ("Gloves1", 0),
        "Boots" => ("Boots1", 0),
        "Belt" => ("Belt1", 0),
        "Amulet" => ("Amulet1", 0),
        "Ring 1" => ("Ring1", 0),
        "Ring 2" => ("Ring2", 0),
        "Ring 3" => ("Ring3", 0),
        "Trinket" => ("Trinket1", 0),
        "Flask 1" => ("Flask1", 0),
        "Flask 2" => ("Flask1", 1),
        "Charm 1" => ("Flask1", 2),
        "Charm 2" => ("Flask1", 3),
        "Charm 3" => ("Flask1", 4),
        _ => return None,
    })
}

/// "Level 20, 20% Quality"; support mặc định (cấp 1, 0%) thì bỏ để đỡ rối, như PoB.
fn gem_text(level: u32, quality: u32, support: bool) -> Option<String> {
    if level == 0 || (support && level == 1 && quality == 0) {
        return None;
    }
    Some(if quality > 0 {
        format!("Level {level}, {quality}% Quality")
    } else {
        format!("Level {level}")
    })
}

fn passives(spec: &TreeSpec, tree: &TreeData, missing: &mut usize) -> Vec<Passive> {
    let mut out = Vec::new();
    for &hash in &spec.nodes {
        // Node ảo của cluster jewel không có trong bảng PassiveSkills.
        if hash >= 65536 {
            continue;
        }
        let Some(id) = tree.nodes.get(&hash) else {
            *missing += 1;
            continue;
        };
        let weapon_set = spec.weapon_sets.get(&hash).copied().unwrap_or(0);
        let note = spec.notes.get(&hash).cloned();
        out.push(if weapon_set == 0 && note.is_none() {
            Passive::Id(id.clone())
        } else {
            Passive::Full {
                id: id.clone(),
                weapon_set,
                additional_text: note,
                level_interval: None,
            }
        });
    }
    out
}

fn skills(build: &Build, missing: &mut usize) -> Vec<Skill> {
    let mut out = Vec::new();
    for g in build.skills.iter().filter(|g| g.enabled) {
        let actives: Vec<_> = g.gems.iter().filter(|x| x.enabled && !x.support).collect();
        let Some(active) = actives
            .get(g.main_active.max(1) - 1)
            .or(actives.first())
            .copied()
        else {
            continue;
        };
        let Some(id) = active.game_id.clone() else {
            *missing += 1;
            continue;
        };
        let mut supports = Vec::new();
        for s in g.gems.iter().filter(|x| x.enabled && x.support) {
            match (&s.game_id, gem_text(s.level, s.quality, true)) {
                (Some(id), Some(text)) => supports.push(Support::Full {
                    id: id.clone(),
                    additional_text: text,
                }),
                (Some(id), None) => supports.push(Support::Id(id.clone())),
                (None, _) => *missing += 1,
            }
        }
        out.push(Skill {
            id,
            additional_text: gem_text(active.level, active.quality, false),
            support_skills: supports,
        });
    }
    out
}

fn inventory(build: &Build) -> Vec<InventorySlot> {
    build
        .items
        .iter()
        .filter_map(|it| {
            let (inventory_id, slot_x) = inventory_slot(&it.slot)?;
            let unique = it.rarity == "unique";
            let text = if it.name == it.base_type || it.base_type.is_empty() {
                it.name.clone()
            } else {
                format!("{}\n{}", it.name, it.base_type)
            };
            Some(InventorySlot {
                inventory_id,
                slot_x,
                unique_name: unique.then(|| it.name.clone()),
                additional_text: text,
            })
        })
        .collect()
}

/// Chuyển cây thứ `spec` (vị trí trong `build.specs`) cùng gem và trang bị của build.
pub fn export(build: &Build, spec: usize, name: &str) -> Result<Export, PlannerError> {
    if build.game != PobGame::Poe2 {
        return Err(PlannerError::NotPoe2);
    }
    let spec = build.specs.get(spec).ok_or(PlannerError::NoTree)?;
    let tree = tree_data();
    let mut missing_nodes = 0;
    let mut missing_gems = 0;
    let ascendancy = spec.ascendancy_id.clone().or_else(|| {
        build
            .ascendancy
            .as_ref()
            .and_then(|a| tree.ascendancies.get(a).cloned())
    });
    let level = if build.level > 0 {
        format!(" · Level {}", build.level)
    } else {
        String::new()
    };
    let out = PlannerBuild {
        name: name.to_string(),
        author: "Runeglass".into(),
        description: format!(
            "{}{}{level}\nTạo bởi Runeglass từ mã Path of Building.",
            build.ascendancy.as_deref().unwrap_or(&build.class_name),
            spec.title
                .as_ref()
                .map(|t| format!(" · {t}"))
                .unwrap_or_default(),
        ),
        ascendancy,
        passives: passives(spec, tree, &mut missing_nodes),
        skills: skills(build, &mut missing_gems),
        inventory_slots: inventory(build),
    };
    Ok(Export {
        build: out,
        missing_nodes,
        missing_gems,
    })
}

/// Tên file an toàn trên Windows.
pub fn file_name(name: &str) -> String {
    let clean: String = name
        .chars()
        .map(|c| {
            if c.is_control() || r#"\/:*?"<>|"#.contains(c) {
                '-'
            } else {
                c
            }
        })
        .collect();
    let clean = clean.trim().trim_end_matches('.').trim();
    let clean = if clean.is_empty() { "Build" } else { clean };
    format!("{clean}.build")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tree_data_loads() {
        let t = tree_data();
        assert!(t.nodes.len() > 1000);
        assert_eq!(
            t.ascendancies.get("Oracle").map(String::as_str),
            Some("Druid1")
        );
    }

    #[test]
    fn safe_file_names() {
        assert_eq!(
            file_name("Spark: Stormweaver?"),
            "Spark- Stormweaver-.build"
        );
        assert_eq!(file_name("  ..  "), "Build.build");
    }
}
