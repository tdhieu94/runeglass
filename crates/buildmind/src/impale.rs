//! Vòng Impale: một kỹ năng chất Impale lên mục tiêu, một kỹ năng khác rút ra.
//!
//! PoB chưa tính phần này nên mọi thứ chỉ phục vụ Impale đều ra 0 ở đó. Ở đây lấy hit gốc do PoB
//! tính (`Engine::impale`) rồi tính cả vòng theo luật trong `docs/POE2_MECHANICS.md`. Kết quả là
//! sát thương trước giảm trừ của mục tiêu: dùng để so các lựa chọn, không phải DPS thật.

use serde::Deserialize;

/// Phần sát thương Physical của hit được lưu vào một Impale.
const STORED: f64 = 0.3;
const BASE_MAX: f64 = 20.0;
/// Vụ nổ khi rút: Impale thường chỉ nổ khi mục tiêu dính Poison, Spectral luôn nổ.
const POISON_BLAST: f64 = 0.2;
const SPECTRAL_BLAST: f64 = 0.6;

#[derive(Debug, Clone, Copy, Deserialize)]
pub struct Hit {
    pub physical: f64,
    pub total: f64,
    pub speed: f64,
    /// Số projectile (1 nếu không phải projectile).
    pub hits: f64,
    pub chance: f64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Stat {
    pub n: String,
    pub v: f64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct GemStats {
    pub id: String,
    pub name: String,
    pub stats: Vec<Stat>,
}

/// Hit gốc khi bỏ một support hoặc một node.
#[derive(Debug, Clone, Deserialize)]
pub struct Without {
    #[serde(default)]
    pub gem: Option<String>,
    #[serde(default)]
    pub node: Option<u32>,
    pub name: String,
    pub hit: Hit,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Attack {
    pub group: usize,
    /// Bộ vũ khí đang dùng.
    pub set: u32,
    pub id: String,
    pub name: String,
    pub hit: Hit,
    pub gems: Vec<GemStats>,
    pub without: Vec<Without>,
}

/// Dòng chỉ số nhắc tới Impale trên cây hoặc trên đồ. `set` 0 = có ở cả hai bộ vũ khí.
#[derive(Debug, Clone, Deserialize)]
pub struct Line {
    #[serde(default)]
    pub node: Option<u32>,
    pub set: u32,
    pub text: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Raw {
    pub skills: Vec<Attack>,
    pub lines: Vec<Line>,
}

#[derive(Debug, Clone, Copy)]
pub struct Assume {
    /// Phần projectile trúng cùng một mục tiêu.
    pub land: f64,
    /// Mục tiêu đang dính Poison.
    pub poisoned: bool,
}

impl Default for Assume {
    fn default() -> Self {
        Assume {
            land: 0.5,
            poisoned: true,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Cycle {
    pub max: f64,
    /// Sát thương lưu trong một Impale.
    pub stored: f64,
    /// Số Impale rút mỗi hit.
    pub extract: f64,
    pub seconds: f64,
    pub damage: f64,
    /// Phần sát thương đến từ Impale, 0 đến 1.
    pub share: f64,
}

impl Cycle {
    pub fn per_second(&self) -> f64 {
        self.damage / self.seconds
    }
}

/// Thứ bỏ thử khỏi build.
#[derive(Debug, Clone, PartialEq)]
pub enum Drop {
    Gem { group: usize, id: String },
    Node(u32),
}

/// Số đứng ngay trước `after` trong dòng, nếu cả dòng đúng dạng "<before><số><after>".
fn number(text: &str, before: &str, after: &str) -> Option<f64> {
    text.trim()
        .strip_prefix(before)?
        .strip_suffix(after)?
        .parse()
        .ok()
}

impl Raw {
    fn lines(&self, set: u32, drop: Option<&Drop>) -> impl Iterator<Item = &str> {
        let gone = match drop {
            Some(Drop::Node(h)) => Some(*h),
            _ => None,
        };
        self.lines
            .iter()
            .filter(move |l| (l.set == 0 || l.set == set) && (gone.is_none() || l.node != gone))
            .map(|l| l.text.as_str())
    }

    fn sum(&self, set: u32, drop: Option<&Drop>, before: &str, after: &str) -> f64 {
        self.lines(set, drop)
            .filter_map(|t| number(t, before, after))
            .sum()
    }

    /// Tính một vòng: chất tới trần bằng `stack`, rồi rút hết bằng `extract`.
    pub fn cycle(
        &self,
        stack: &Attack,
        extract: &Attack,
        how: Assume,
        drop: Option<&Drop>,
    ) -> Option<Cycle> {
        let inflict = stack.stat("inflict_impale_X_times_on_hit", drop);
        if inflict <= 0.0 || !extract.can_extract(drop) {
            return None;
        }
        let (s, e) = (stack.hit(drop), extract.hit(drop));
        // Một phát vẫn trúng ít nhất một hit.
        let landed = (s.hits * how.land).max(1.0) * s.chance;
        let pulled = (e.hits * how.land).max(1.0) * e.chance;
        if landed <= 0.0 || pulled <= 0.0 || s.speed <= 0.0 || e.speed <= 0.0 {
            return None;
        }
        let max = BASE_MAX
            + self.sum(
                stack.set,
                drop,
                "You can apply +",
                " Maximum Impales on targets",
            );
        let inc = self.sum(stack.set, drop, "", "% increased Impale Magnitude")
            + stack.stat("impale_magnitude_+%", drop);
        let stored = s.physical
            * STORED
            * (1.0 + inc / 100.0)
            * stack.more("active_skill_impale_magnitude_+%_final", drop);
        let surpass = self.sum(
            extract.set,
            drop,
            "",
            "% Surpassing chance to extract an additional Impale",
        );
        let per_hit = 1.0
            + extract.stat("extract_up_to_X_additional_impale_stacks_on_hit", drop)
            + surpass / 100.0;
        let spectral = self
            .lines(stack.set, drop)
            .any(|t| t.ends_with("Impales inflicted are Spectral"))
            || stack.stat("impales_are_spectral", drop) > 0.0;
        let blast = if spectral {
            SPECTRAL_BLAST
        } else if how.poisoned {
            POISON_BLAST
        } else {
            0.0
        };
        let casts = (max / (landed * inflict)).ceil();
        let pulls = max / (pulled * per_hit);
        let impale = max * stored * (1.0 + blast);
        let damage = casts * landed * s.total + pulls * pulled * e.total + impale;
        Some(Cycle {
            max,
            stored,
            extract: per_hit,
            seconds: casts / s.speed + pulls / e.speed,
            damage,
            share: impale / damage,
        })
    }

    /// Cặp chất/rút cho nhiều sát thương mỗi giây nhất. Bỏ qua đòn đánh thường.
    pub fn best(&self, how: Assume) -> Option<(&Attack, &Attack, Cycle)> {
        let own = |a: &&Attack| !a.id.contains("PlayerDefault");
        let mut best: Option<(&Attack, &Attack, Cycle)> = None;
        for s in self.skills.iter().filter(own) {
            for e in self.skills.iter().filter(own) {
                if let Some(c) = self.cycle(s, e, how, None) {
                    if best
                        .as_ref()
                        .is_none_or(|b| c.per_second() > b.2.per_second())
                    {
                        best = Some((s, e, c));
                    }
                }
            }
        }
        best
    }

    /// Giá trị của từng support và notable trong vòng: log(có / không có), lớn nhất trước.
    /// `None` khi bỏ đi thì vòng không chạy được nữa.
    pub fn values(
        &self,
        stack: &Attack,
        extract: &Attack,
        how: Assume,
    ) -> Vec<(String, Drop, Option<f64>)> {
        let Some(base) = self.cycle(stack, extract, how, None) else {
            return Vec::new();
        };
        let mut out: Vec<(String, Drop, Option<f64>)> = Vec::new();
        for a in [stack, extract] {
            for w in &a.without {
                let drop = match (&w.gem, w.node) {
                    (Some(id), _) => Drop::Gem {
                        group: a.group,
                        id: id.clone(),
                    },
                    (None, Some(h)) => Drop::Node(h),
                    _ => continue,
                };
                if out.iter().any(|(_, d, _)| *d == drop) {
                    continue;
                }
                let gain = self
                    .cycle(stack, extract, how, Some(&drop))
                    .map(|c| (base.per_second() / c.per_second()).ln());
                out.push((w.name.clone(), drop, gain));
            }
        }
        let key = |g: &Option<f64>| g.unwrap_or(f64::INFINITY);
        out.sort_by(|a, b| key(&b.2).total_cmp(&key(&a.2)).then_with(|| a.0.cmp(&b.0)));
        out
    }
}

impl Attack {
    fn gems<'a>(&'a self, drop: Option<&'a Drop>) -> impl Iterator<Item = &'a Stat> {
        self.gems
            .iter()
            .filter(move |g| {
                !matches!(drop, Some(Drop::Gem { group, id }) if *group == self.group && *id == g.id)
            })
            .flat_map(|g| &g.stats)
    }

    fn stat(&self, name: &str, drop: Option<&Drop>) -> f64 {
        self.gems(drop).filter(|s| s.n == name).map(|s| s.v).sum()
    }

    fn more(&self, name: &str, drop: Option<&Drop>) -> f64 {
        self.gems(drop)
            .filter(|s| s.n == name)
            .map(|s| 1.0 + s.v / 100.0)
            .product()
    }

    /// Hit có thể gây Impale thì không rút được Impale.
    fn can_extract(&self, drop: Option<&Drop>) -> bool {
        self.stat("inflict_impale_X_times_on_hit", drop) <= 0.0
            && self.stat("cannot_extract_impale", drop) <= 0.0
    }

    fn hit(&self, drop: Option<&Drop>) -> Hit {
        self.without
            .iter()
            .find(|w| match drop {
                Some(Drop::Gem { group, id }) => *group == self.group && w.gem.as_ref() == Some(id),
                Some(Drop::Node(h)) => w.node == Some(*h),
                None => false,
            })
            .map_or(self.hit, |w| w.hit)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn raw() -> Raw {
        serde_json::from_str(
            r#"{"skills":[
              {"group":1,"set":1,"id":"Knives","name":"Knives",
               "hit":{"physical":100,"total":100,"speed":1,"hits":20,"chance":1},
               "gems":[{"id":"Knives","name":"Knives","stats":[
                 {"n":"inflict_impale_X_times_on_hit","v":1},{"n":"active_skill_impale_magnitude_+%_final","v":200}]}],
               "without":[{"node":7,"name":"Mag","hit":{"physical":100,"total":100,"speed":1,"hits":20,"chance":1}}]},
              {"group":2,"set":1,"id":"Vortex","name":"Vortex",
               "hit":{"physical":10,"total":10,"speed":10,"hits":1,"chance":1},
               "gems":[{"id":"Vortex","name":"Vortex","stats":[{"n":"cannot_impale","v":1}]},
                 {"id":"Excision","name":"Excision","stats":[{"n":"extract_up_to_X_additional_impale_stacks_on_hit","v":1}]}],
               "without":[{"gem":"Excision","name":"Excision","hit":{"physical":10,"total":10,"speed":10,"hits":1,"chance":1}}]}],
             "lines":[
               {"node":7,"set":0,"text":"50% increased Impale Magnitude"},
               {"node":8,"set":2,"text":"90% increased Impale Magnitude"},
               {"node":9,"set":0,"text":"4% increased Impale Magnitude per Impale you have extracted in the past 8 seconds, up to 40%"},
               {"slot":"Weapon 1","set":1,"text":"You can apply +20 Maximum Impales on targets"}]}"#,
        )
        .unwrap()
    }

    fn near(a: f64, b: f64) {
        assert!((a - b).abs() < 1e-9, "{a} khác {b}");
    }

    #[test]
    fn one_cycle_by_hand() {
        let r = raw();
        let (s, e, c) = r
            .best(Assume {
                land: 1.0,
                poisoned: false,
            })
            .unwrap();
        assert_eq!((s.name.as_str(), e.name.as_str()), ("Knives", "Vortex"));
        near(c.max, 40.0);
        // 100 x 30% x (1 + 50%) x 3; dòng của bộ vũ khí 2 và dòng có điều kiện không tính.
        near(c.stored, 135.0);
        near(c.extract, 2.0);
        // 2 lượt ném trong 2 giây, 20 lần rút trong 2 giây.
        near(c.seconds, 4.0);
        near(c.damage, 40.0 * 100.0 + 20.0 * 10.0 + 40.0 * 135.0);
    }

    #[test]
    fn removing_things_costs_what_they_gave() {
        let r = raw();
        let how = Assume {
            land: 1.0,
            poisoned: false,
        };
        let (s, e, base) = r.best(how).unwrap();
        let v = r.values(s, e, how);
        let gain = |n: &str| v.iter().find(|x| x.0 == n).unwrap().2.unwrap();
        // Không có Excision: rút 40 hit trong 4 giây, thêm 20 hit của Vortex.
        let slow = (base.damage + 200.0) / 6.0;
        near(gain("Excision"), (base.per_second() / slow).ln());
        let weak = (base.damage - 40.0 * 45.0) / 4.0;
        near(gain("Mag"), (base.per_second() / weak).ln());
    }

    #[test]
    fn a_skill_that_impales_cannot_extract() {
        let r = raw();
        let s = &r.skills[0];
        assert!(r.cycle(s, s, Assume::default(), None).is_none());
    }
}
