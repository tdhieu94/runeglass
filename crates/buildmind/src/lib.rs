//! Kiến thức cho Cố vấn build.
//!
//! Ba lớp, xem `docs/POE2_MECHANICS.md`:
//! 1. **Luật** (`Knowledge`): kỹ năng, support, passive kèm mod và điều kiện, lấy từ dữ liệu của
//!    Path of Building đang cài nên tự theo bản game mới.
//! 2. **Liên hệ** (`links`): vì sao hai thứ có thể hợp nhau, suy ra từ mod. Dùng để chọn thứ đáng thử
//!    và để giải thích, không dùng để ra số.
//! 3. **Bài học** (`Memory`): mức hợp nhau đo bằng PoB, cộng dồn qua nhiều build.

pub mod impale;
pub mod items;

use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, HashSet};

/// Điều kiện hoặc chỉ số mà một mod phụ thuộc vào.
#[derive(Debug, Clone, Deserialize)]
pub struct Cond {
    /// Loại của PoB: "Condition", "ActorCondition", "Multiplier", "PerStat", "SkillType"…
    pub t: String,
    /// "enemy" khi điều kiện nằm ở kẻ địch.
    #[serde(default)]
    pub a: Option<String>,
    #[serde(default)]
    pub n: Vec<String>,
    /// Điều kiện phủ định ("không phải Channel").
    #[serde(default)]
    pub no: bool,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Mod {
    pub n: String,
    /// BASE cộng thẳng, INC cộng dồn thành một nhóm %, MORE nhân riêng, FLAG bật/tắt.
    pub t: String,
    #[serde(default)]
    pub v: Option<f64>,
    #[serde(default)]
    pub f: Vec<String>,
    #[serde(default)]
    pub k: Vec<String>,
    /// Kiểu hiệu ứng khi mod chỉ có qua aura, buff, curse…
    #[serde(default)]
    pub e: Option<String>,
    /// Mod đặt lên kẻ địch hoặc minion ("EnemyModifier", "MinionModifier").
    #[serde(default)]
    pub on: Option<String>,
    #[serde(default)]
    pub c: Vec<Cond>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Skill {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub text: String,
    #[serde(default)]
    pub types: Vec<String>,
    #[serde(default)]
    pub minion_types: Vec<String>,
    #[serde(default)]
    pub weapons: Vec<String>,
    #[serde(default)]
    pub persistent: bool,
    #[serde(default)]
    pub spirit: Option<f64>,
    #[serde(default)]
    pub no_support: bool,
    #[serde(default)]
    pub mods: Vec<Mod>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Support {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub text: String,
    /// Các bậc I, II, III cùng nhóm không dùng chung trên một kỹ năng.
    #[serde(default)]
    pub family: Vec<String>,
    #[serde(default)]
    pub lineage: bool,
    #[serde(default)]
    pub require: Vec<String>,
    #[serde(default)]
    pub exclude: Vec<String>,
    /// Loại kỹ năng mà support gắn thêm, có thể mở đường cho support khác.
    #[serde(default)]
    pub adds: Vec<String>,
    #[serde(default)]
    pub mods: Vec<Mod>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Passive {
    pub h: u32,
    pub name: String,
    pub kind: String,
    /// Tên ascendancy, nếu thuộc cây ascendancy.
    #[serde(default)]
    pub asc: Option<String>,
    /// Class (hoặc ascendancy) mà biến thể này áp dụng; rỗng là bản chung.
    #[serde(default)]
    pub class: Option<String>,
    #[serde(default)]
    pub stats: Vec<String>,
    #[serde(default)]
    pub mods: Vec<Mod>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Knowledge {
    pub tree: String,
    pub skills: Vec<Skill>,
    pub supports: Vec<Support>,
    pub passives: Vec<Passive>,
}

/// Biểu thức loại kỹ năng dạng hậu tố của game: "Attack Spell OR", "Melee NOT"…
/// Nhiều vế rời nhau thì chỉ cần một vế đúng.
fn matches(expr: &[String], types: &HashSet<&str>) -> bool {
    let mut stack: Vec<bool> = Vec::new();
    for t in expr {
        match t.as_str() {
            "OR" | "AND" => {
                let (Some(b), Some(a)) = (stack.pop(), stack.pop()) else {
                    return false;
                };
                stack.push(if t == "OR" { a || b } else { a && b });
            }
            "NOT" => {
                let Some(a) = stack.pop() else { return false };
                stack.push(!a);
            }
            _ => stack.push(types.contains(t.as_str())),
        }
    }
    stack.into_iter().any(|x| x)
}

impl Knowledge {
    pub fn parse(json: &str) -> Result<Knowledge, serde_json::Error> {
        serde_json::from_str(json)
    }

    pub fn skill(&self, id: &str) -> Option<&Skill> {
        self.skills.iter().find(|s| s.id == id)
    }

    /// Support gắn được vào kỹ năng theo luật loại kỹ năng của game.
    pub fn supports_for<'a>(&'a self, skill: &'a Skill) -> impl Iterator<Item = &'a Support> {
        let own: HashSet<&str> = skill.types.iter().map(String::as_str).collect();
        let all: HashSet<&str> = own
            .iter()
            .copied()
            .chain(skill.minion_types.iter().map(String::as_str))
            .collect();
        self.supports.iter().filter(move |s| {
            !skill.no_support
                && !matches(&s.exclude, &own)
                && (s.require.is_empty() || matches(&s.require, &all))
        })
    }
}

/// Lý do hai thứ có thể đi cùng nhau.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Link {
    /// Bên này tăng chỉ số mà bên kia lấy làm gốc ("Mana").
    Feeds { stat: String },
    /// Bên này tạo ra điều kiện bên kia cần ("UsedSkillRecently").
    Enables { condition: String },
    /// Cả hai cộng vào cùng một nhóm %, nên càng nhiều càng loãng.
    Dilutes { stat: String },
}

/// Suy ra liên hệ từ mod của hai bên (không kể thứ tự).
pub fn links(a: &[Mod], b: &[Mod]) -> Vec<Link> {
    let mut out = BTreeSet::new();
    for (x, y) in [(a, b), (b, a)] {
        for m in y {
            for c in m.c.iter().filter(|c| !c.no) {
                for need in &c.n {
                    let stat = matches!(c.t.as_str(), "PerStat" | "PercentStat");
                    for p in x.iter().filter(|p| p.on.is_none()) {
                        if stat && p.n == *need && p.t != "FLAG" && p.v.is_none_or(|v| v > 0.0) {
                            out.insert(Link::Feeds { stat: need.clone() });
                        }
                        let gives =
                            p.n.strip_prefix("Condition:")
                                .or_else(|| p.n.strip_prefix("Multiplier:"));
                        if !stat && gives == Some(need.as_str()) {
                            out.insert(Link::Enables {
                                condition: need.clone(),
                            });
                        }
                    }
                }
            }
        }
    }
    for m in a.iter().filter(|m| m.t == "INC") {
        let same = |o: &&Mod| o.t == "INC" && o.n == m.n && o.on == m.on;
        if b.iter().any(|o| same(&o)) {
            out.insert(Link::Dilutes { stat: m.n.clone() });
        }
    }
    out.into_iter().collect()
}

/// Kết quả một lần đo bằng PoB (`Engine::synergy`). Đơn vị là log(DPS).
#[derive(Debug, Clone, Deserialize)]
pub struct Measured {
    /// Id gem của kỹ năng chính.
    pub main: String,
    pub singles: Vec<Single>,
    pub pairs: Vec<Pair>,
    #[serde(default)]
    pub evals: u32,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Single {
    /// "support", "aura" hoặc "passive".
    pub kind: String,
    pub id: String,
    pub name: String,
    pub gain: f64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Pair {
    pub a: String,
    pub b: String,
    pub gain: f64,
    /// Phần tăng thêm (hoặc mất đi) so với tổng hai thứ khi đi riêng.
    pub synergy: f64,
}

/// Trung bình cộng dồn, không giữ từng lần đo.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Mean {
    pub n: u32,
    pub mean: f64,
}

impl Mean {
    fn add(&mut self, x: f64) {
        self.n += 1;
        self.mean += (x - self.mean) / f64::from(self.n);
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Lessons {
    pub singles: BTreeMap<String, Mean>,
    /// Khoá "a|b" với a < b.
    pub pairs: BTreeMap<String, Mean>,
}

/// Bài học theo từng kỹ năng chính. Chỉ đúng cho một bản game: bản khác thì bỏ, học lại.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Memory {
    /// Dấu của bộ PoB đã dùng để đo.
    pub version: String,
    pub skills: BTreeMap<String, Lessons>,
}

fn pair_key(a: &str, b: &str) -> String {
    if a < b {
        format!("{a}|{b}")
    } else {
        format!("{b}|{a}")
    }
}

impl Memory {
    pub fn learn(&mut self, version: &str, m: &Measured) {
        if self.version != version {
            *self = Memory {
                version: version.to_string(),
                ..Memory::default()
            };
        }
        let l = self.skills.entry(m.main.clone()).or_default();
        for s in &m.singles {
            l.singles.entry(s.id.clone()).or_default().add(s.gain);
        }
        for p in &m.pairs {
            l.pairs
                .entry(pair_key(&p.a, &p.b))
                .or_default()
                .add(p.synergy);
        }
    }

    /// Mức hợp nhau đã học của một cặp với kỹ năng chính này.
    pub fn synergy(&self, main: &str, a: &str, b: &str) -> Option<&Mean> {
        self.skills.get(main)?.pairs.get(&pair_key(a, b))
    }

    /// Dự đoán lợi ích của một cụm từ bài học: tổng lợi ích riêng cộng mức hợp nhau của từng cặp.
    /// `None` khi có món chưa từng đo; cặp chưa đo tính là 0. Chỉ để xếp thứ tự thử, PoB vẫn tính lại.
    pub fn predict(&self, main: &str, set: &[&str]) -> Option<f64> {
        let l = self.skills.get(main)?;
        let mut sum = 0.0;
        for (i, a) in set.iter().enumerate() {
            sum += l.singles.get(*a)?.mean;
            for b in &set[i + 1..] {
                sum += l.pairs.get(&pair_key(a, b)).map_or(0.0, |m| m.mean);
            }
        }
        Some(sum)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn knowledge() -> Knowledge {
        // Trích từ dữ liệu PoB 0.27.0.
        Knowledge::parse(
            r#"{"tree":"1_0","skills":[
              {"id":"spark","name":"Spark","types":["Spell","Projectile","Lightning"]},
              {"id":"archmage","name":"Archmage","persistent":true,"spirit":100,"types":["Buff","Persistent"],
               "mods":[{"n":"DamageGainAsLightning","t":"BASE","v":4,"e":"Buff","c":[
                 {"t":"SkillType","n":["Channel"],"no":true},{"t":"SkillType","n":["Spell"]},{"t":"PerStat","n":["Mana"]}]}]}],
             "supports":[
              {"id":"proj","name":"Proj","require":["Projectile"]},
              {"id":"melee","name":"Melee","require":["Melee","Attack","AND"]},
              {"id":"either","name":"Either","require":["Attack","Spell","OR"],"exclude":["Persistent"]}],
             "passives":[
              {"h":1,"name":"Mana","kind":"Normal","mods":[{"n":"Mana","t":"INC","v":10}]},
              {"h":2,"name":"More mana","kind":"Normal","mods":[{"n":"Mana","t":"INC","v":5}]}]}"#,
        )
        .unwrap()
    }

    #[test]
    fn support_rules_follow_skill_types() {
        let k = knowledge();
        let ids = |s: &str| -> Vec<&str> {
            k.supports_for(k.skill(s).unwrap())
                .map(|x| x.id.as_str())
                .collect()
        };
        assert_eq!(ids("spark"), ["proj", "either"]);
        assert!(ids("archmage").is_empty());
    }

    #[test]
    fn mana_feeds_archmage_and_same_bucket_dilutes() {
        let k = knowledge();
        let arch = &k.skill("archmage").unwrap().mods;
        assert_eq!(
            links(arch, &k.passives[0].mods),
            [Link::Feeds {
                stat: "Mana".into()
            }]
        );
        assert_eq!(
            links(&k.passives[0].mods, &k.passives[1].mods),
            [Link::Dilutes {
                stat: "Mana".into()
            }]
        );
    }

    #[test]
    fn memory_averages_predicts_and_resets_on_new_version() {
        let run = |gain: f64, syn: f64| Measured {
            main: "spark".into(),
            singles: ["b", "a"]
                .map(|id| Single {
                    kind: "aura".into(),
                    id: id.into(),
                    name: id.into(),
                    gain,
                })
                .into(),
            pairs: vec![Pair {
                a: "b".into(),
                b: "a".into(),
                gain: 2.0 * gain + syn,
                synergy: syn,
            }],
            evals: 3,
        };
        let mut m = Memory::default();
        m.learn("v1", &run(0.1, 0.2));
        m.learn("v1", &run(0.3, 0.4));
        let s = m.synergy("spark", "a", "b").unwrap();
        assert!(s.n == 2 && (s.mean - 0.3).abs() < 1e-9);
        assert!((m.predict("spark", &["a", "b"]).unwrap() - 0.7).abs() < 1e-9);
        assert_eq!(m.predict("spark", &["a", "x"]), None);
        m.learn("v2", &run(0.1, 0.0));
        assert_eq!(m.synergy("spark", "a", "b").unwrap().n, 1);
    }
}
