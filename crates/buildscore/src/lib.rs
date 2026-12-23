//! Chấm điểm build PoE2 (0 đến 100) từ số liệu Path of Building tính được, và xếp các việc
//! nên sửa theo số điểm tăng thêm.
//!
//! Chỉ là phép tính trên số liệu PoB; không đọc gì từ game. Mốc DPS/EHP theo level là mốc tạm
//! (`data/benchmarks.json`), app có thể thay bằng bản tải về (`set_benchmarks_override`).

use serde::{Deserialize, Serialize};
use std::sync::OnceLock;

pub mod fit;
pub mod weights;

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

/// Chỉ số khi tháo món ở một ô.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Short {
    pub dps: f64,
    pub ehp: f64,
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
    /// Chỉ số khi tháo món này.
    pub without: Short,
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
    pub mana_regen: f64,
    pub mana_leech: f64,
    pub mana_cost_per_sec: f64,
    pub life_regen: f64,
    pub life_leech: f64,
    pub life_recoup: f64,
    pub es_recharge: f64,
    pub attributes: Attributes,
    pub slots: Vec<SlotValue>,
}

#[derive(Debug, Clone, Deserialize)]
struct Point {
    level: f64,
    dps: f64,
    ehp: f64,
    chaos: f64,
}

#[derive(Debug, Clone, Deserialize)]
struct Benchmarks {
    version: String,
    points: Vec<Point>,
}

/// Mốc so sánh ở level của build.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Bench {
    pub level: u32,
    pub dps: f64,
    pub ehp: f64,
    pub chaos: f64,
    pub version: String,
}

static BENCH_OVERRIDE: OnceLock<String> = OnceLock::new();
const BENCH_BUNDLED: &str = include_str!("../data/benchmarks.json");

/// Dùng bản mốc tải về thay cho bản nhúng (gọi trước lần chấm đầu tiên).
pub fn set_benchmarks_override(json: String) {
    let _ = BENCH_OVERRIDE.set(json);
}

fn parse_bench(s: &str) -> Option<Benchmarks> {
    let b: Benchmarks = serde_json::from_str(s).ok()?;
    let ok = b.points.len() >= 2
        && b.points.windows(2).all(|w| w[1].level > w[0].level)
        && b.points.iter().all(|p| p.dps > 0.0 && p.ehp > 0.0);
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

/// Phiên bản mốc đang dùng.
pub fn benchmarks_version() -> String {
    benchmarks().version.clone()
}

fn bench_at(b: &Benchmarks, level: u32) -> Bench {
    let lv = (level as f64).clamp(b.points[0].level, b.points[b.points.len() - 1].level);
    let i = b
        .points
        .windows(2)
        .position(|w| lv <= w[1].level)
        .unwrap_or(b.points.len() - 2);
    let (p, q) = (&b.points[i], &b.points[i + 1]);
    let t = (lv - p.level) / (q.level - p.level);
    // DPS và EHP tăng theo cấp số nhân: nội suy theo log.
    let geo = |a: f64, c: f64| (a.ln() + (c.ln() - a.ln()) * t).exp();
    Bench {
        level,
        dps: geo(p.dps, q.dps).round(),
        ehp: geo(p.ehp, q.ehp).round(),
        chaos: p.chaos + (q.chaos - p.chaos) * t,
        version: b.version.clone(),
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum CatKey {
    Resist,
    Chaos,
    Ehp,
    Dps,
    Defence,
    Sustain,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Category {
    pub key: CatKey,
    /// Trọng số trong điểm tổng (tổng các mục = 1).
    pub weight: f64,
    /// 0 đến 100.
    pub score: f64,
}

/// Một việc nên sửa. `gain` = điểm tổng tăng thêm nếu sửa xong (0 = không đo được).
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Suggestion {
    Resist {
        element: String,
        value: f64,
        missing: f64,
        gain: f64,
    },
    Chaos {
        value: f64,
        target: f64,
        gain: f64,
    },
    Ehp {
        value: f64,
        target: f64,
        gain: f64,
    },
    Dps {
        value: f64,
        target: f64,
        gain: f64,
    },
    WeakHit {
        damage: String,
        value: f64,
        average: f64,
        gain: f64,
    },
    Mana {
        cost: f64,
        supply: f64,
        gain: f64,
    },
    Spirit {
        over: f64,
        gain: f64,
    },
    Attribute {
        attr: String,
        have: f64,
        need: f64,
        gain: f64,
    },
    Recovery {
        gain: f64,
    },
    EmptySlot {
        slot: String,
        gain: f64,
    },
    /// Món ít đóng góp nhất: tháo ra chỉ mất `loss_pct` % (DPS và EHP gộp).
    WeakSlot {
        slot: String,
        item: String,
        loss_pct: f64,
        gain: f64,
    },
}

impl Suggestion {
    pub fn gain(&self) -> f64 {
        match self {
            Suggestion::Resist { gain, .. }
            | Suggestion::Chaos { gain, .. }
            | Suggestion::Ehp { gain, .. }
            | Suggestion::Dps { gain, .. }
            | Suggestion::WeakHit { gain, .. }
            | Suggestion::Mana { gain, .. }
            | Suggestion::Spirit { gain, .. }
            | Suggestion::Attribute { gain, .. }
            | Suggestion::Recovery { gain }
            | Suggestion::EmptySlot { gain, .. }
            | Suggestion::WeakSlot { gain, .. } => *gain,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Score {
    /// 0 đến 100.
    pub total: f64,
    pub categories: Vec<Category>,
    /// Xếp theo điểm tăng thêm, nhiều nhất trước.
    pub suggestions: Vec<Suggestion>,
    pub bench: Bench,
}

const WEIGHTS: [(CatKey, f64); 6] = [
    (CatKey::Resist, 0.20),
    (CatKey::Chaos, 0.05),
    (CatKey::Ehp, 0.20),
    (CatKey::Dps, 0.25),
    (CatKey::Defence, 0.15),
    (CatKey::Sustain, 0.15),
];

fn clamp01(x: f64) -> f64 {
    if x.is_nan() {
        0.0
    } else {
        x.clamp(0.0, 1.0)
    }
}

/// Điểm theo tỉ lệ so với mốc, thang log: đạt mốc = 100, bằng 1/2 mốc = 50, 1/4 mốc = 0.
fn ratio_score(value: f64, target: f64) -> f64 {
    if value <= 0.0 || target <= 0.0 {
        return 0.0;
    }
    100.0 * clamp01(1.0 + (value / target).ln() / 4f64.ln())
}

fn resist_score(r: &Report) -> f64 {
    let one = |v: f64| clamp01(v / RES_CAP);
    100.0 * (one(r.fire) + one(r.cold) + one(r.lightning)) / 3.0
}

fn chaos_score(r: &Report, b: &Bench) -> f64 {
    if r.chaos >= b.chaos {
        100.0
    } else {
        100.0 * clamp01((r.chaos + 60.0) / (b.chaos + 60.0))
    }
}

fn hit_average(r: &Report) -> f64 {
    r.max_hit.all().iter().map(|x| x.1).sum::<f64>() / 5.0
}

fn defence_score(r: &Report) -> f64 {
    let avg = hit_average(r);
    if avg <= 0.0 {
        return 0.0;
    }
    let min = r
        .max_hit
        .all()
        .iter()
        .map(|x| x.1)
        .fold(f64::INFINITY, f64::min);
    // Loại yếu nhất từ 90% trung bình trở lên = đều; từ 40% trở xuống = hở rõ.
    100.0 * clamp01((min / avg - 0.4) / 0.5)
}

fn mana_supply(r: &Report) -> f64 {
    r.mana_regen + r.mana_leech
}

fn mana_deficit(r: &Report) -> f64 {
    if r.mana_cost_per_sec <= 0.0 {
        return 0.0;
    }
    clamp01((r.mana_cost_per_sec - mana_supply(r)) / r.mana_cost_per_sec)
}

fn unmet_attributes(r: &Report) -> Vec<(&'static str, f64, f64)> {
    let a = &r.attributes;
    [
        ("str", a.str, a.req_str),
        ("dex", a.dex, a.req_dex),
        ("int", a.int, a.req_int),
    ]
    .into_iter()
    .filter(|(_, have, need)| need > have)
    .collect()
}

fn no_recovery(r: &Report) -> bool {
    r.life_regen + r.life_leech + r.life_recoup <= 0.0 && r.es_recharge <= 0.0
}

fn sustain_score(r: &Report) -> f64 {
    let mut s = 100.0;
    s -= 40.0 * mana_deficit(r);
    if r.spirit_unreserved < 0.0 {
        s -= 25.0;
    }
    s -= (15.0 * unmet_attributes(r).len() as f64).min(30.0);
    if no_recovery(r) {
        s -= 15.0;
    }
    s.max(0.0)
}

fn categories(r: &Report, b: &Bench) -> Vec<Category> {
    WEIGHTS
        .iter()
        .map(|&(key, weight)| {
            let score = match key {
                CatKey::Resist => resist_score(r),
                CatKey::Chaos => chaos_score(r, b),
                CatKey::Ehp => ratio_score(r.ehp, b.ehp),
                CatKey::Dps => ratio_score(r.dps, b.dps),
                CatKey::Defence => defence_score(r),
                CatKey::Sustain => sustain_score(r),
            };
            Category { key, weight, score }
        })
        .collect()
}

fn total_of(cats: &[Category]) -> f64 {
    cats.iter().map(|c| c.weight * c.score).sum()
}

fn round1(x: f64) -> f64 {
    (x * 10.0).round() / 10.0
}

/// Chấm build với mốc ở level của build.
pub fn score(r: &Report) -> Score {
    score_with(r, &bench_at(benchmarks(), r.level.max(1)))
}

/// Chỗ yếu của build, nặng nhất trước. Không gồm việc so DPS, EHP với mốc ước lượng
/// và việc chọn món nên thay (cố vấn đo trực tiếp bằng PoB).
pub fn findings(r: &Report) -> Vec<Suggestion> {
    score(r)
        .suggestions
        .into_iter()
        .filter(|s| {
            !matches!(
                s,
                Suggestion::Ehp { .. } | Suggestion::Dps { .. } | Suggestion::WeakSlot { .. }
            )
        })
        .collect()
}

fn score_with(r: &Report, b: &Bench) -> Score {
    let cats = categories(r, b);
    let total = total_of(&cats);
    // Điểm tăng thêm khi sửa: chấm lại bản build đã sửa giả định.
    let gain = |f: &dyn Fn(&mut Report)| {
        let mut r2 = r.clone();
        f(&mut r2);
        round1((total_of(&categories(&r2, b)) - total).max(0.0))
    };
    let mut out = Vec::new();
    for (element, value) in [
        ("fire", r.fire),
        ("cold", r.cold),
        ("lightning", r.lightning),
    ] {
        if value < RES_CAP {
            let g = gain(&|x: &mut Report| match element {
                "fire" => x.fire = RES_CAP,
                "cold" => x.cold = RES_CAP,
                _ => x.lightning = RES_CAP,
            });
            out.push(Suggestion::Resist {
                element: element.into(),
                value,
                missing: RES_CAP - value,
                gain: g,
            });
        }
    }
    if r.chaos < b.chaos {
        out.push(Suggestion::Chaos {
            value: r.chaos,
            target: b.chaos,
            gain: gain(&|x: &mut Report| x.chaos = b.chaos),
        });
    }
    if r.ehp < b.ehp {
        out.push(Suggestion::Ehp {
            value: r.ehp,
            target: b.ehp,
            gain: gain(&|x: &mut Report| x.ehp = b.ehp),
        });
    }
    if r.dps < b.dps {
        out.push(Suggestion::Dps {
            value: r.dps,
            target: b.dps,
            gain: gain(&|x: &mut Report| x.dps = b.dps),
        });
    }
    let avg = hit_average(r);
    if let Some((damage, value)) = r
        .max_hit
        .all()
        .into_iter()
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .filter(|(_, v)| avg > 0.0 && *v < 0.9 * avg)
    {
        out.push(Suggestion::WeakHit {
            damage: damage.into(),
            value,
            average: avg,
            gain: gain(&|x: &mut Report| {
                let h = &mut x.max_hit;
                let target = 0.9 * avg;
                for v in [
                    &mut h.physical,
                    &mut h.fire,
                    &mut h.cold,
                    &mut h.lightning,
                    &mut h.chaos,
                ] {
                    *v = v.max(target);
                }
            }),
        });
    }
    if mana_deficit(r) > 0.0 {
        out.push(Suggestion::Mana {
            cost: r.mana_cost_per_sec,
            supply: mana_supply(r),
            gain: gain(&|x: &mut Report| x.mana_regen = x.mana_cost_per_sec),
        });
    }
    if r.spirit_unreserved < 0.0 {
        out.push(Suggestion::Spirit {
            over: -r.spirit_unreserved,
            gain: gain(&|x: &mut Report| x.spirit_unreserved = 0.0),
        });
    }
    for (attr, have, need) in unmet_attributes(r) {
        out.push(Suggestion::Attribute {
            attr: attr.into(),
            have,
            need,
            gain: gain(&|x: &mut Report| match attr {
                "str" => x.attributes.str = need,
                "dex" => x.attributes.dex = need,
                _ => x.attributes.int = need,
            }),
        });
    }
    if no_recovery(r) {
        out.push(Suggestion::Recovery {
            gain: gain(&|x: &mut Report| x.life_regen = 1.0),
        });
    }
    out.sort_by(|a, b| b.gain().total_cmp(&a.gain()));
    // Ô trống, rồi món đóng góp ít nhất: không đo được điểm tăng, xếp sau.
    for s in r.slots.iter().filter(|s| s.item.is_none()) {
        out.push(Suggestion::EmptySlot {
            slot: s.slot.clone(),
            gain: 0.0,
        });
    }
    if let Some((s, loss)) = weakest_slot(r) {
        out.push(Suggestion::WeakSlot {
            slot: s.slot.clone(),
            item: s.item.clone().unwrap_or_default(),
            loss_pct: round1(loss * 100.0),
            gain: 0.0,
        });
    }
    Score {
        total: round1(total),
        categories: cats
            .into_iter()
            .map(|c| Category {
                score: round1(c.score),
                ..c
            })
            .collect(),
        suggestions: out,
        bench: Bench {
            chaos: round1(b.chaos),
            ..b.clone()
        },
    }
}

/// Phần DPS và EHP mất khi tháo món (trung bình hai tỉ lệ, 0 đến 1).
fn slot_loss(r: &Report, s: &SlotValue) -> f64 {
    let part = |base: f64, without: f64| {
        if base > 0.0 {
            clamp01((base - without) / base)
        } else {
            0.0
        }
    };
    (part(r.dps, s.without.dps) + part(r.ehp, s.without.ehp)) / 2.0
}

fn weakest_slot(r: &Report) -> Option<(&SlotValue, f64)> {
    r.slots
        .iter()
        .filter(|s| s.item.is_some())
        .map(|s| (s, slot_loss(r, s)))
        .min_by(|a, b| a.1.total_cmp(&b.1))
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
            mana_regen: 50.0,
            mana_cost_per_sec: 40.0,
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
    fn bench_interpolates_geometrically() {
        let b = benchmarks();
        let at70 = bench_at(b, 70);
        assert_eq!(at70.dps, 80000.0);
        let at75 = bench_at(b, 75);
        // Trung bình nhân của 80k và 200k.
        assert!((at75.dps - (80000f64 * 200000.0).sqrt()).abs() <= 1.0);
        assert!((at75.chaos - 7.5).abs() < 1e-9);
        assert_eq!(bench_at(b, 0).dps, 30.0);
        assert_eq!(bench_at(b, 120).ehp, 30000.0);
    }

    #[test]
    fn findings_skip_estimated_benchmarks() {
        let mut r = good();
        r.cold = 15.0;
        r.dps = 100.0;
        r.ehp = 100.0;
        let f = findings(&r);
        assert_eq!(f.len(), 1, "{f:?}");
        assert!(matches!(f[0], Suggestion::Resist { .. }));
    }

    #[test]
    fn capped_build_scores_full() {
        let s = score(&good());
        assert_eq!(s.total, 100.0);
        assert!(s.suggestions.is_empty(), "{:?}", s.suggestions);
    }

    #[test]
    fn ratio_score_is_log_scale() {
        assert_eq!(ratio_score(100.0, 100.0), 100.0);
        assert!((ratio_score(50.0, 100.0) - 50.0).abs() < 1e-9);
        assert_eq!(ratio_score(25.0, 100.0), 0.0);
        assert_eq!(ratio_score(1000.0, 100.0), 100.0);
        assert_eq!(ratio_score(0.0, 100.0), 0.0);
    }

    #[test]
    fn missing_resist_ranks_first_with_exact_gain() {
        let mut r = good();
        r.cold = 15.0;
        r.dps = 70000.0;
        let s = score(&r);
        match &s.suggestions[0] {
            Suggestion::Resist {
                element,
                missing,
                gain,
                ..
            } => {
                assert_eq!(element, "cold");
                assert_eq!(*missing, 60.0);
                // 0.20 * 100 * (60/75) / 3 = 5.33
                assert!((gain - 5.3).abs() < 0.11, "{gain}");
            }
            other => panic!("{other:?}"),
        }
        assert!(matches!(s.suggestions[1], Suggestion::Dps { .. }));
    }

    #[test]
    fn negative_resist_counts_as_zero() {
        let mut r = good();
        r.fire = -47.0;
        r.cold = -47.0;
        r.lightning = -47.0;
        let c = categories(&r, &bench_at(benchmarks(), 70));
        assert_eq!(c[0].score, 0.0);
    }

    #[test]
    fn sustain_problems_are_reported() {
        let mut r = good();
        r.mana_cost_per_sec = 100.0;
        r.mana_regen = 20.0;
        r.spirit_unreserved = -30.0;
        r.attributes.req_dex = 104.0;
        r.attributes.dex = 17.0;
        r.life_regen = 0.0;
        let s = score(&r);
        let sus = s
            .categories
            .iter()
            .find(|c| c.key == CatKey::Sustain)
            .unwrap();
        // 100 - 40*0.8 - 25 - 15 - 15 = 13
        assert_eq!(sus.score, 13.0);
        let kinds: Vec<_> = s
            .suggestions
            .iter()
            .map(|x| {
                serde_json::to_value(x).unwrap()["kind"]
                    .as_str()
                    .unwrap()
                    .to_string()
            })
            .collect();
        for k in ["mana", "spirit", "attribute", "recovery"] {
            assert!(kinds.contains(&k.to_string()), "{kinds:?}");
        }
        let attr = s
            .suggestions
            .iter()
            .find_map(|x| match x {
                Suggestion::Attribute {
                    attr, need, have, ..
                } => Some((attr.clone(), *have, *need)),
                _ => None,
            })
            .unwrap();
        assert_eq!(attr, ("dex".into(), 17.0, 104.0));
    }

    #[test]
    fn weak_hit_type_is_named() {
        let mut r = good();
        r.max_hit.chaos = 900.0;
        let s = score(&r);
        let w = s
            .suggestions
            .iter()
            .find_map(|x| match x {
                Suggestion::WeakHit { damage, .. } => Some(damage.clone()),
                _ => None,
            })
            .unwrap();
        assert_eq!(w, "chaos");
        assert!(
            s.categories
                .iter()
                .find(|c| c.key == CatKey::Defence)
                .unwrap()
                .score
                < 100.0
        );
    }

    #[test]
    fn slots_come_last_empty_before_weakest() {
        let mut r = good();
        r.fire = 50.0;
        r.slots = vec![
            SlotValue {
                slot: "Helmet".into(),
                item: Some("Doom Crown".into()),
                rarity: Some("RARE".into()),
                without: Short {
                    dps: 80000.0,
                    ehp: 8500.0,
                },
            },
            SlotValue {
                slot: "Gloves".into(),
                item: Some("Grim Grip".into()),
                rarity: Some("RARE".into()),
                without: Short {
                    dps: 60000.0,
                    ehp: 8800.0,
                },
            },
            SlotValue {
                slot: "Belt".into(),
                item: None,
                rarity: None,
                without: Short {
                    dps: 80000.0,
                    ehp: 9000.0,
                },
            },
        ];
        let s = score(&r);
        let n = s.suggestions.len();
        assert!(matches!(&s.suggestions[0], Suggestion::Resist { .. }));
        assert!(
            matches!(&s.suggestions[n - 2], Suggestion::EmptySlot { slot, .. } if slot == "Belt")
        );
        match &s.suggestions[n - 1] {
            Suggestion::WeakSlot { slot, loss_pct, .. } => {
                assert_eq!(slot, "Helmet");
                // (0 + 500/9000) / 2 = 2.8%
                assert!((loss_pct - 2.8).abs() < 0.01, "{loss_pct}");
            }
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn report_from_lua_json_parses() {
        let json = r#"{"armour":0,"ascendancy":"Stormweaver","attributes":{"dex":17,"int":25,"req_dex":104,"req_int":121,"req_str":5,"str":7},"chaos":13,"cold":-47,"dps":833.9877,"ehp":918.49,"energy_shield":344,"es_recharge":43,"evasion":7,"fire":-47,"level":70,"life":935,"life_leech":0,"life_recoup":0,"life_regen":0,"lightning":-47,"mana":378,"mana_cost_per_sec":45,"mana_leech":0,"mana_regen":20,"max_hit":{"chaos":1402,"cold":947,"fire":947,"lightning":947,"physical":1392},"skill":"Spark","slots":[{"item":"Sinister Quarterstaff","rarity":"NORMAL","slot":"Weapon 1","without":{"dps":833.9877,"ehp":918.49}},{"slot":"Amulet","without":{"dps":833.9877,"ehp":918.49}}],"spirit":100,"spirit_unreserved":100}"#;
        let r: Report = serde_json::from_str(json).unwrap();
        assert_eq!(r.level, 70);
        assert_eq!(r.slots.len(), 2);
        let s = score(&r);
        assert!(s.total < 40.0, "{}", s.total);
    }

    #[test]
    fn bad_override_falls_back() {
        assert!(parse_bench("{\"version\":\"x\",\"points\":[]}").is_none());
        assert!(parse_bench(BENCH_BUNDLED).is_some());
    }
}
