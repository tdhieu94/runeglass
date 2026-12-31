//! Chỗ yếu của build PoE2 (`findings`) và kết luận cho một món đồ (`fit`), từ số liệu Path of Building
//! tính được. Không cho điểm build: việc so các phương án do PoB đo theo hướng build (`pobengine::advise`).
//!
//! Chỉ là phép tính trên số liệu PoB; không đọc gì từ game. Chỉ gọi là yếu khi có luật của game làm mốc: trần kháng, thuộc tính đồ và gem
//! đòi, Spirit, ô trống, đủ Mana. Kháng Chaos và đòn lớn nhất chịu được chưa có mốc nào có nguồn, nên giao diện chỉ nêu số.
//!
//! `data/benchmarks.json` không còn ai trong bản này đọc, nhưng các bản app đã cài vẫn tải file đó từ nhánh main: không xoá, không đổi cấu trúc.

use serde::{Deserialize, Serialize};

pub mod fit;

/// Kháng nguyên tố tối đa mặc định.
pub const RES_CAP: f64 = 75.0;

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

/// Mana hoặc Life tốn khi đánh liên tục (`MANA.read`, `LIFE.read` trong runeglass_pob.lua, nơi tính duy nhất).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Upkeep {
    /// Tốn và hồi mỗi giây, chưa kể flask.
    pub cost: f64,
    pub supply: f64,
    /// Mana hoặc Life mỗi giây từ flask đang đeo khi uống đều: mỗi lần hồi `each`, uống `uses` lần trong trận dài `fight` giây.
    pub flask: f64,
    #[serde(default)]
    pub each: f64,
    #[serde(default)]
    pub uses: f64,
    #[serde(default)]
    pub fight: f64,
    /// Phần thời gian trả nổi (0 đến 1) khi không uống flask, và khi uống đều.
    pub bare: f64,
    pub uptime: f64,
}

impl Default for Upkeep {
    fn default() -> Self {
        Upkeep {
            cost: 0.0,
            supply: 0.0,
            flask: 0.0,
            each: 0.0,
            uses: 0.0,
            fight: 0.0,
            bare: 1.0,
            uptime: 1.0,
        }
    }
}

/// Số liệu PoB của build (hàm Lua `runeglass_report`).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Report {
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
    pub skill: Option<String>,
    pub ascendancy: Option<String>,
    pub spirit: f64,
    pub spirit_unreserved: f64,
    pub mana_use: Upkeep,
    /// Skill tốn Life (Blood Magic, Lifetap...); `cost` bằng 0 khi không tốn.
    pub life_use: Upkeep,
    pub life_regen: f64,
    pub life_leech: f64,
    pub life_recoup: f64,
    pub es_recharge: f64,
    pub attributes: Attributes,
    pub slots: Vec<SlotValue>,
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
    Mana(Upkeep),
    /// Như trên, với Life mà skill tốn khi đánh.
    Life(Upkeep),
    Recovery,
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
    if r.life_use.bare < 1.0 {
        out.push(Finding::Life(r.life_use));
    }
    if r.life_regen + r.life_leech + r.life_recoup <= 0.0 && r.es_recharge <= 0.0 {
        out.push(Finding::Recovery);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn good() -> Report {
        Report {
            dps: 80000.0,
            ehp: 9000.0,
            fire: 75.0,
            cold: 75.0,
            lightning: 75.0,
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
    }

    /// Kháng Chaos âm ở level 100 và một hệ chịu đòn kém hẳn: chưa có mốc nào có nguồn để gọi là yếu, giao diện chỉ nêu số.
    #[test]
    fn numbers_without_a_sourced_yardstick_are_not_weak_spots() {
        let mut r = serde_json::to_value(good()).unwrap();
        r["level"] = 100.into();
        r["chaos"] = (-60).into();
        r["max_hit"] = serde_json::json!({"physical": 9000, "fire": 9000, "cold": 9000, "lightning": 9000, "chaos": 300});
        assert_eq!(findings(&serde_json::from_value(r).unwrap()), []);
    }

    #[test]
    fn what_stops_the_build_comes_first() {
        let mut r = good();
        r.fire = 50.0;
        r.cold = -20.0;
        r.mana_use = Upkeep {
            cost: 100.0,
            supply: 50.0,
            flask: 40.0,
            bare: 0.5,
            uptime: 0.9,
            ..Default::default()
        };
        r.life_use = Upkeep {
            cost: 240.0,
            supply: 8.0,
            flask: 120.0,
            bare: 0.03,
            uptime: 0.53,
            ..Default::default()
        };
        r.spirit_unreserved = -30.0;
        r.attributes.req_dex = 104.0;
        r.life_regen = 0.0;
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
                "life",
                "recovery"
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
    }

    #[test]
    fn report_from_lua_json_parses() {
        let json = r#"{"armour":0,"ascendancy":"Stormweaver","attributes":{"dex":17,"int":25,"req_dex":104,"req_int":121,"req_str":5,"str":7},"cold":-47,"dps":833.9877,"ehp":918.49,"energy_shield":344,"es_recharge":43,"evasion":7,"fire":-47,"life":935,"life_leech":0,"life_recoup":0,"life_regen":0,"lightning":-47,"mana":378,"mana_use":{"cost":45,"supply":20,"flask":40,"bare":0.4444,"uptime":1},"skill":"Spark","slots":[{"item":"Sinister Quarterstaff","rarity":"NORMAL","slot":"Weapon 1"},{"slot":"Amulet"}],"spirit":100,"spirit_unreserved":100}"#;
        let r: Report = serde_json::from_str(json).unwrap();
        assert_eq!(r.slots.len(), 2);
        // Thiếu khi không uống flask thì vẫn báo, kèm mức khi uống.
        assert!(findings(&r).contains(&Finding::Mana(r.mana_use)));
        assert!(findings(&r).contains(&Finding::EmptySlot {
            slot: "Amulet".into()
        }));
    }

    /// Các bản app đã cài đọc file này từ nhánh main và bỏ bản nào sai cấu trúc: từ hai mốc trở lên, level tăng dần, đủ bốn cột.
    #[test]
    fn installed_apps_can_still_read_benchmarks() {
        let b: serde_json::Value =
            serde_json::from_str(include_str!("../data/benchmarks.json")).unwrap();
        assert!(b["version"].is_string());
        let points = b["points"].as_array().unwrap();
        for p in points {
            for k in ["level", "dps", "ehp", "chaos"] {
                assert!(p[k].is_number(), "{p}: thiếu {k}");
            }
        }
        let level = |p: &serde_json::Value| p["level"].as_f64().unwrap();
        assert!(points.len() >= 2 && points.windows(2).all(|w| level(&w[1]) > level(&w[0])));
    }
}
