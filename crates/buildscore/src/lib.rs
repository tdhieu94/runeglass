//! Chỗ yếu của build PoE2 (`findings`) và kết luận cho một món đồ (`fit`), từ số liệu Path of Building
//! tính được. Không cho điểm build: việc so các phương án do PoB đo theo hướng build (`pobengine::advise`).
//!
//! Chỉ là phép tính trên số liệu PoB; không đọc gì từ game. Mức kháng chaos nên có theo level nằm ở
//! `data/benchmarks.json`, app có thể thay bằng bản tải về (`set_benchmarks_override`).

use serde::{Deserialize, Serialize};
use std::sync::OnceLock;

pub mod fit;

/// Kháng nguyên tố tối đa mặc định.
pub const RES_CAP: f64 = 75.0;

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct MaxHit {
    pub physical: f64,
    pub fire: f64,
    pub cold: f64,
    pub lightning: f64,
    pub chaos: f64,
}

impl MaxHit {
    fn all(&self) -> [(&'static str, f64); 5] {
        [
            ("physical", self.physical),
            ("fire", self.fire),
            ("cold", self.cold),
            ("lightning", self.lightning),
            ("chaos", self.chaos),
        ]
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Attributes {
    pub str: f64,
    pub dex: f64,
    pub int: f64,
    pub req_str: f64,
    pub req_dex: f64,
    pub req_int: f64,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct SlotValue {
    /// Tên ô theo PoB: "Weapon 1", "Ring 2"…
    pub slot: String,
    /// Món đang mặc (None = ô trống).
    #[serde(default)]
    pub item: Option<String>,
    #[serde(default)]
    pub rarity: Option<String>,
}

/// Mana khi đánh liên tục (`MANA.read` trong runeglass_pob.lua, nơi tính duy nhất).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Mana {
    /// Tốn và hồi mỗi giây, chưa kể flask.
    pub cost: f64,
    pub supply: f64,
    /// Mana mỗi giây app giả định khi uống flask đều.
    pub flask: f64,
    /// Phần thời gian đủ mana (0 đến 1) khi không uống flask, và khi uống đều.
    pub bare: f64,
    pub uptime: f64,
}

impl Default for Mana {
    fn default() -> Self {
        Mana {
            cost: 0.0,
            supply: 0.0,
            flask: 0.0,
            bare: 1.0,
            uptime: 1.0,
        }
    }
}

/// Số liệu PoB của build (hàm Lua `runeglass_report`).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Report {
    pub level: u32,
    pub dps: f64,
    pub ehp: f64,
    pub life: f64,
    pub energy_shield: f64,
    pub mana: f64,
    pub armour: f64,
    pub evasion: f64,
    pub fire: f64,
    pub cold: f64,
    pub lightning: f64,
    pub chaos: f64,
    pub skill: Option<String>,
    pub ascendancy: Option<String>,
    pub max_hit: MaxHit,
    pub spirit: f64,
    pub spirit_unreserved: f64,
    pub mana_use: Mana,
    pub life_regen: f64,
    pub life_leech: f64,
    pub life_recoup: f64,
    pub es_recharge: f64,
    pub attributes: Attributes,
    pub slots: Vec<SlotValue>,
}

/// Mốc theo level. File còn có `dps` và `ehp` cho các bản app cũ.
#[derive(Debug, Clone, Deserialize)]
struct Point {
    level: f64,
    chaos: f64,
}

#[derive(Debug, Clone, Deserialize)]
struct Benchmarks {
    points: Vec<Point>,
}

static BENCH_OVERRIDE: OnceLock<String> = OnceLock::new();
const BENCH_BUNDLED: &str = include_str!("../data/benchmarks.json");

/// Dùng bản mốc tải về thay cho bản nhúng (gọi trước lần xem đầu tiên).
pub fn set_benchmarks_override(json: String) {
    let _ = BENCH_OVERRIDE.set(json);
}

fn parse_bench(s: &str) -> Option<Benchmarks> {
    let b: Benchmarks = serde_json::from_str(s).ok()?;
    let ok = b.points.len() >= 2 && b.points.windows(2).all(|w| w[1].level > w[0].level);
    ok.then_some(b)
}

fn benchmarks() -> &'static Benchmarks {
    static B: OnceLock<Benchmarks> = OnceLock::new();
    B.get_or_init(|| {
        BENCH_OVERRIDE
            .get()
            .and_then(|s| parse_bench(s))
            .unwrap_or_else(|| parse_bench(BENCH_BUNDLED).expect("benchmarks.json nhúng hợp lệ"))
    })
}

/// Kháng chaos nên có ở `level`. giả định: chaos_goal
fn chaos_target(b: &Benchmarks, level: u32) -> f64 {
    let lv = (level as f64).clamp(b.points[0].level, b.points[b.points.len() - 1].level);
    let i = b
        .points
        .windows(2)
        .position(|w| lv <= w[1].level)
        .unwrap_or(b.points.len() - 2);
    let (p, q) = (&b.points[i], &b.points[i + 1]);
    p.chaos + (q.chaos - p.chaos) * (lv - p.level) / (q.level - p.level)
}

/// Một chỗ yếu của build.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Finding {
    Attribute {
        attr: String,
        have: f64,
        need: f64,
    },
    Spirit {
        over: f64,
    },
    EmptySlot {
        slot: String,
    },
    Resist {
        element: String,
        value: f64,
        missing: f64,
    },
    /// Không uống flask thì không đủ mana; `uptime` nói uống đều thì sao.
    Mana(Mana),
    WeakHit {
        damage: String,
        value: f64,
        average: f64,
    },
    Recovery,
    Chaos {
        value: f64,
        target: f64,
    },
}

/// Chỗ yếu của build: thứ làm build không chạy được đứng trước, rồi kháng thiếu nhiều nhất.
pub fn findings(r: &Report) -> Vec<Finding> {
    let mut out = Vec::new();
    let a = &r.attributes;
    for (attr, have, need) in [
        ("str", a.str, a.req_str),
        ("dex", a.dex, a.req_dex),
        ("int", a.int, a.req_int),
    ] {
        if need > have {
            out.push(Finding::Attribute {
                attr: attr.into(),
                have,
                need,
            });
        }
    }
    if r.spirit_unreserved < 0.0 {
        out.push(Finding::Spirit {
            over: -r.spirit_unreserved,
        });
    }
    for s in r.slots.iter().filter(|s| s.item.is_none()) {
        out.push(Finding::EmptySlot {
            slot: s.slot.clone(),
        });
    }
    let mut resists = [
        ("fire", r.fire),
        ("cold", r.cold),
        ("lightning", r.lightning),
    ];
    resists.sort_by(|x, y| x.1.total_cmp(&y.1));
    for (element, value) in resists.into_iter().filter(|x| x.1 < RES_CAP) {
        out.push(Finding::Resist {
            element: element.into(),
            value,
            missing: RES_CAP - value,
        });
    }
    if r.mana_use.bare < 1.0 {
        out.push(Finding::Mana(r.mana_use));
    }
    let hits = r.max_hit.all();
    let average = hits.iter().map(|x| x.1).sum::<f64>() / hits.len() as f64;
    // giả định: weak_hit
    if let Some((damage, value)) = hits
        .into_iter()
        .min_by(|x, y| x.1.total_cmp(&y.1))
        .filter(|(_, v)| *v < 0.9 * average)
    {
        out.push(Finding::WeakHit {
            damage: damage.into(),
            value,
            average,
        });
    }
    if r.life_regen + r.life_leech + r.life_recoup <= 0.0 && r.es_recharge <= 0.0 {
        out.push(Finding::Recovery);
    }
    let target = chaos_target(benchmarks(), r.level.max(1));
    if r.chaos < target {
        out.push(Finding::Chaos {
            value: r.chaos,
            target,
        });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn good() -> Report {
        Report {
            level: 70,
            dps: 80000.0,
            ehp: 9000.0,
            fire: 75.0,
            cold: 75.0,
            lightning: 75.0,
            chaos: 10.0,
            max_hit: MaxHit {
                physical: 3000.0,
                fire: 3000.0,
                cold: 3000.0,
                lightning: 3000.0,
                chaos: 3000.0,
            },
            life_regen: 30.0,
            spirit: 100.0,
            spirit_unreserved: 0.0,
            attributes: Attributes {
                str: 50.0,
                dex: 50.0,
                int: 100.0,
                req_str: 10.0,
                req_dex: 20.0,
                req_int: 90.0,
            },
            ..Default::default()
        }
    }

    #[test]
    fn healthy_build_has_no_findings() {
        assert_eq!(findings(&good()), []);
        assert_eq!(chaos_target(benchmarks(), 75), 7.5);
        assert_eq!(chaos_target(benchmarks(), 120), 30.0);
    }

    #[test]
    fn what_stops_the_build_comes_first() {
        let mut r = good();
        r.level = 90;
        r.fire = 50.0;
        r.cold = -20.0;
        r.mana_use = Mana {
            cost: 100.0,
            supply: 50.0,
            flask: 40.0,
            bare: 0.5,
            uptime: 0.9,
        };
        r.spirit_unreserved = -30.0;
        r.attributes.req_dex = 104.0;
        r.life_regen = 0.0;
        r.max_hit.chaos = 900.0;
        r.slots = vec![SlotValue {
            slot: "Belt".into(),
            ..Default::default()
        }];
        let f = findings(&r);
        let kinds: Vec<String> = f
            .iter()
            .map(|x| {
                serde_json::to_value(x).unwrap()["kind"]
                    .as_str()
                    .unwrap()
                    .into()
            })
            .collect();
        assert_eq!(
            kinds,
            [
                "attribute",
                "spirit",
                "empty_slot",
                "resist",
                "resist",
                "mana",
                "weak_hit",
                "recovery",
                "chaos"
            ]
        );
        // Kháng thiếu nhiều nhất đứng trước.
        assert_eq!(
            f[3],
            Finding::Resist {
                element: "cold".into(),
                value: -20.0,
                missing: 95.0
            }
        );
        assert!(matches!(&f[6], Finding::WeakHit { damage, .. } if damage == "chaos"));
    }

    #[test]
    fn report_from_lua_json_parses() {
        let json = r#"{"armour":0,"ascendancy":"Stormweaver","attributes":{"dex":17,"int":25,"req_dex":104,"req_int":121,"req_str":5,"str":7},"chaos":13,"cold":-47,"dps":833.9877,"ehp":918.49,"energy_shield":344,"es_recharge":43,"evasion":7,"fire":-47,"level":70,"life":935,"life_leech":0,"life_recoup":0,"life_regen":0,"lightning":-47,"mana":378,"mana_use":{"cost":45,"supply":20,"flask":40,"bare":0.4444,"uptime":1},"max_hit":{"chaos":1402,"cold":947,"fire":947,"lightning":947,"physical":1392},"skill":"Spark","slots":[{"item":"Sinister Quarterstaff","rarity":"NORMAL","slot":"Weapon 1"},{"slot":"Amulet"}],"spirit":100,"spirit_unreserved":100}"#;
        let r: Report = serde_json::from_str(json).unwrap();
        assert_eq!(r.level, 70);
        assert_eq!(r.slots.len(), 2);
        // Thiếu khi không uống flask thì vẫn báo, kèm mức khi uống.
        assert!(findings(&r).contains(&Finding::Mana(r.mana_use)));
        assert!(findings(&r).contains(&Finding::EmptySlot {
            slot: "Amulet".into()
        }));
    }

    #[test]
    fn bad_override_falls_back() {
        assert!(parse_bench("{\"version\":\"x\",\"points\":[]}").is_none());
        assert!(parse_bench(BENCH_BUNDLED).is_some());
    }
}
