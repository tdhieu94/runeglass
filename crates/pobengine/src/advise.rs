//! Cố vấn cho build người chơi đang dùng: PoB thử từng thay đổi trên bản sao trong bộ nhớ.

use crate::{Engine, EngineError, Stats};
use runeglass_buildgen::{
    archetype, ascendancy_points, data,
    lab::{extra_pool, GearPiece},
    support_pool,
};
use serde::{Deserialize, Serialize};

/// Chỉ số sau một thay đổi; `hit` là mức chịu đòn (chỉ để so với nhau), `uptime` là phần thời gian đủ mana (0 đến 1).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Snapshot {
    #[serde(flatten)]
    pub stats: Stats,
    #[serde(default)]
    pub hit: f64,
    #[serde(default)]
    pub uptime: f64,
    /// Tổng số điểm thuộc tính còn thiếu so với yêu cầu của gem và đồ.
    #[serde(default)]
    pub attribute_lack: f64,
    /// Phần của từng hệ trong DPS ("Chaos" -> 0.8) và phần của sát thương theo thời gian.
    #[serde(default)]
    pub shares: std::collections::BTreeMap<String, f64>,
    #[serde(default)]
    pub dot: f64,
    /// Tỉ lệ chí mạng (%), và chí mạng nhân sát thương trung bình lên bao nhiêu lần.
    #[serde(default)]
    pub crit: f64,
    #[serde(default)]
    pub crit_effect: f64,
    /// Ước lượng số bầy quái dọn được mỗi phút và số quái trúng mỗi đòn, chỉ để so các phương án.
    #[serde(default)]
    pub clear: f64,
    #[serde(default)]
    pub targets: f64,
    /// Tốc độ chạy so với gốc (1.3 = +30%).
    #[serde(default)]
    pub r#move: f64,
}

/// Hướng build cần giữ.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Aim {
    /// "auto" (theo build), "any" (không ưu tiên), hoặc Physical, Fire, Cold, Lightning, Chaos.
    pub damage: String,
    /// "auto", "any", "crit" hoặc "dot".
    pub style: String,
    /// Phần của tốc độ dọn quái trong điểm tấn công, 0 (chỉ boss) đến 1.
    pub clear: f64,
}

impl Default for Aim {
    fn default() -> Self {
        Aim {
            damage: "auto".into(),
            style: "auto".into(),
            clear: 0.3,
        }
    }
}

/// Một hướng trong danh mục mà build đang theo.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Archetype {
    pub id: String,
    /// Số node passive nói về hướng này.
    pub nodes: u32,
    pub points: u32,
    /// Nội dung lấy từ danh mục.
    #[serde(default)]
    pub info: Option<archetype::Archetype>,
}

/// Hướng đã dùng khi xem, và hướng nhận ra từ build.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Direction {
    pub r#type: Option<String>,
    pub style: Option<String>,
    pub seen_type: Option<String>,
    pub seen_style: Option<String>,
    pub clear: f64,
}

/// Một thay đổi không cần mua đồ, theo thứ tự nên làm.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Change {
    GemLevel {
        gem: String,
        from: f64,
        to: f64,
    },
    GemQuality {
        gem: String,
        from: f64,
        to: f64,
    },
    Support {
        from: String,
        to: String,
    },
    SupportAdd {
        to: String,
    },
    Passive {
        add: Vec<String>,
        remove: Vec<String>,
    },
    Aura {
        to: String,
        spirit: f64,
    },
    Skill {
        to: String,
        role: String,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Step {
    #[serde(flatten)]
    pub change: Change,
    pub after: Snapshot,
}

/// Một ô đang mặc: món rare tầm trung tốt nhất hơn món này bao nhiêu (0 = món đang mặc đã tốt).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Worn {
    pub slot: String,
    #[serde(default)]
    pub item: Option<String>,
    #[serde(default)]
    pub rarity: Option<String>,
    pub gain: f64,
}

/// Món nên thay vào, xếp theo mức có ích.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Upgrade {
    #[serde(flatten)]
    pub piece: GearPiece,
    #[serde(default)]
    pub replaces: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Advice {
    pub skill: String,
    #[serde(default)]
    pub direction: Direction,
    /// Hướng build nhận ra trong danh mục (`buildgen::archetype`), rõ nhất đứng đầu.
    #[serde(default)]
    pub archetypes: Vec<Archetype>,
    /// Level gem chính sau các bước, và level cao nhất nhân vật dùng được khi đủ thuộc tính.
    pub gem_level: u32,
    pub gem_level_max: u32,
    /// Chỉ số mở rộng của build gốc (`runeglass_buildscore::Report`).
    pub report: serde_json::Value,
    pub before: Snapshot,
    pub after_free: Snapshot,
    pub after: Snapshot,
    pub steps: Vec<Step>,
    pub slots: Vec<Worn>,
    pub gear: Vec<Upgrade>,
    /// Support PoB không đo được tác dụng, nên giữ nguyên.
    pub unmeasured: Vec<String>,
    /// Build dựa vào Impale mà PoB chưa tính.
    pub impale: bool,
    /// Số điểm passive chắc chắn còn dư (chưa kể điểm thưởng từ quest).
    pub unspent: u32,
    pub ascendancy_spent: u32,
    /// Số điểm Ascendancy thường có ở level này.
    #[serde(default)]
    pub ascendancy_expected: u32,
    /// Build sau các bước không cần mua đồ.
    #[serde(default)]
    pub xml: Option<String>,
    /// Build kèm cả đồ giả định.
    pub xml_full: String,
}

/// `weight`: phần của DPS trong mục tiêu. `seconds`: thời gian cho gem và passive; trang bị chạy tới khi xong.
pub fn advise(
    engine: &mut Engine,
    xml: &str,
    level: u32,
    weight: f64,
    aim: &Aim,
    seconds: usize,
) -> Result<Advice, EngineError> {
    let known: Vec<u32> = data::graph().nodes.iter().map(|n| n.h).collect();
    let req = serde_json::json!({
        "xml": xml,
        "weight": weight,
        "damage": aim.damage,
        "style": aim.style,
        "clear": aim.clear,
        "seconds": seconds,
        "support_pool": support_pool(level),
        "extra_pool": extra_pool(level),
        "known_nodes": known,
        "archetypes": archetype::all(),
    });
    let out = engine.call("advise", &req.to_string())?;
    let mut a: Advice = crate::parse(&out)?;
    for f in &mut a.archetypes {
        f.info = archetype::all().iter().find(|x| x.id == f.id).cloned();
    }
    a.ascendancy_expected = ascendancy_points(level) as u32;
    Ok(a)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_what_the_lua_side_sends() {
        let s: Step = serde_json::from_str(
            r#"{"kind":"support_add","to":"Heft","after":{"dps":1,"ehp":2,"life":3,"energy_shield":0,"mana":0,"armour":0,"evasion":0,"fire":0,"cold":0,"lightning":0,"chaos":0,"hit":4}}"#,
        )
        .unwrap();
        assert!(matches!(s.change, Change::SupportAdd { ref to } if to == "Heft"));
        assert_eq!(s.after.hit, 4.0);
        let u: Upgrade = serde_json::from_str(
            r#"{"slot":"Belt","base":"Plate Belt","implicit":[],"mods":["+149 to maximum Life"],"kind":"Belt","gain":0.2,"dps_gain":0,"hit_gain":0.1,"replaces":"Old Belt"}"#,
        )
        .unwrap();
        assert_eq!(u.piece.kind, "Belt");
        assert_eq!(u.replaces.as_deref(), Some("Old Belt"));
    }
}
