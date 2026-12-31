//! Phòng thử build: từ hàng trăm skill đã được PoB đo, chọn ra các build mạnh **và khác kiểu nhau**.
//! Chỉ dùng dữ liệu game và số đo, không dùng build của người khác.

use crate::{
    apply_optimized, data, gem_pick, generate, supports, ExtraSkill, GemPick, GenError, Generated,
    Request,
};
use serde::{Deserialize, Serialize};
use std::{collections::HashMap, sync::OnceLock};

/// Cách gây sát thương của skill: hai build khác cách đánh là hai build khác nhau.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Delivery {
    Minion,
    Totem,
    Trap,
    Grenade,
    Slam,
    Strike,
    Melee,
    Projectile,
    SpellProjectile,
    Spell,
    AttackArea,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Element {
    Fire,
    Cold,
    Lightning,
    Chaos,
    Physical,
    Mixed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Style {
    pub delivery: Delivery,
    pub element: Element,
}

pub fn style(tags: &[String]) -> Style {
    let has = |t: &str| tags.iter().any(|x| x == t);
    let delivery = if has("minion") {
        Delivery::Minion
    } else if has("totem") {
        Delivery::Totem
    } else if has("trap") {
        Delivery::Trap
    } else if has("grenade") {
        Delivery::Grenade
    } else if has("slam") {
        Delivery::Slam
    } else if has("strike") {
        Delivery::Strike
    } else if has("melee") {
        Delivery::Melee
    } else if has("projectile") && has("spell") {
        Delivery::SpellProjectile
    } else if has("projectile") {
        Delivery::Projectile
    } else if has("spell") {
        Delivery::Spell
    } else {
        Delivery::AttackArea
    };
    let elements: Vec<Element> = [
        ("fire", Element::Fire),
        ("cold", Element::Cold),
        ("lightning", Element::Lightning),
        ("chaos", Element::Chaos),
    ]
    .into_iter()
    .filter(|(t, _)| has(t))
    .map(|(_, e)| e)
    .collect();
    let element = match elements[..] {
        [] => Element::Physical,
        [e] => e,
        _ => Element::Mixed,
    };
    Style { delivery, element }
}

/// Skill tự gánh được cả build: dùng liên tục, không cần dấu ấn, xác hay skill khác dọn đường.
pub fn can_be_main(tags: &[String]) -> bool {
    let has = |t: &str| tags.iter().any(|x| x == t);
    let needs_setup = ["payoff", "conditional", "travel", "detonator"]
        .iter()
        .any(|t| has(t));
    !needs_setup && (has("minion") || !(has("persistent") || has("buff")))
}

/// Tag không nói hết: thú cưỡi không phải cách đánh, còn Raging Spirits chỉ ra khi dùng phép lửa khác.
pub fn is_plan(gem_id: &str) -> bool {
    !["SkillGemRhoaMount", "SkillGemRagingSpirits"]
        .iter()
        .any(|g| gem_id.ends_with(g))
}

/// Một (skill, Ascendancy) đã được PoB đo.
#[derive(Debug, Clone)]
pub struct Candidate {
    pub skill: String,
    pub ascendancy: String,
    pub style: Style,
    pub weapon: String,
    pub dps: f64,
    /// `Play::mark` của lối chơi đang chọn.
    pub mark: f64,
    /// Đòn lớn nhất chịu được của hệ thấp nhất.
    pub hit: f64,
    /// Thuộc tính còn thiếu sau khi đã dùng hết node thuộc tính trên cây.
    pub shortage: f64,
    /// Skill hợp với class tới đâu (xem `class_fit`).
    pub fit: f64,
}

/// Phần yêu cầu thuộc tính của gem trùng thuộc tính chính của class (0..1).
/// PoE2 cho mọi class dùng mọi skill, nhưng skill đúng chất class dễ chơi và dễ kiếm đồ hơn.
pub fn class_fit(class: [u32; 3], gem: [u32; 3]) -> f64 {
    let main = class.iter().copied().max().unwrap_or(0);
    let total: u32 = gem.iter().sum();
    if total == 0 {
        return 1.0;
    }
    let own: u32 = (0..3).filter(|&i| class[i] == main).map(|i| gem[i]).sum();
    f64::from(own) / f64::from(total)
}

/// Thiếu tối đa chừng này thuộc tính thì vài dòng trên đồ bù được.
const MAX_SHORTAGE: f64 = 60.0;
/// mức app chọn: mỏng hơn mức này thì không phải build chơi được ở endgame. Chỉ để lọc, không để so.
const MIN_EHP: f64 = 5000.0;
/// Yếu hơn mức này so với nhóm đầu thì không đáng đề xuất.
const MIN_SHARE: f64 = 0.15;
/// Cao hơn mức này so với nhóm đầu thì nghi PoB tính quá (giả định luôn đủ điều kiện).
const OUTLIER: f64 = 3.0;

/// Trung vị của `n` số lớn nhất: mốc so sánh, không bị một con số lạ kéo lệch.
fn reference(values: impl Iterator<Item = f64>, n: usize) -> f64 {
    let mut d: Vec<f64> = values.collect();
    d.sort_by(|a, b| b.total_cmp(a));
    d.truncate(n);
    d.get(d.len() / 2).copied().unwrap_or(0.0)
}

fn reference_dps(dps: impl Iterator<Item = f64>) -> f64 {
    reference(dps, 10)
}

/// Con số nào cao bất thường so với cả nhóm.
pub fn outliers(dps: &[f64]) -> Vec<bool> {
    let top = reference_dps(dps.iter().copied());
    dps.iter().map(|d| *d > OUTLIER * top).collect()
}

/// Hai build giống nhau tới đâu (0 = khác hẳn).
fn similarity(a: &Candidate, b: &Candidate) -> f64 {
    let mut s = 0.0;
    if a.style.delivery == b.style.delivery {
        s += 0.35;
    }
    if a.style.element == b.style.element {
        s += 0.25;
    }
    if a.weapon == b.weapon {
        s += 0.2;
    }
    if a.ascendancy == b.ascendancy {
        s += 0.2;
    }
    s
}

/// Lối chơi mà một build được dựng cho. Mỗi lối chơi có danh sách build riêng.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Play {
    /// Đánh boss: sát thương lên một mục tiêu.
    #[default]
    Boss,
    /// Dọn quái: số bầy dọn được mỗi phút.
    Clear,
    /// Trâu: chịu đòn trước, sát thương sau.
    Tank,
    /// Rẻ: mạnh nhất với đồ ít dòng, bậc thấp.
    Cheap,
}

impl Play {
    pub const ALL: [Play; 4] = [Play::Boss, Play::Clear, Play::Tank, Play::Cheap];

    /// Phần của sát thương trong điểm mục tiêu; còn lại là phòng thủ.
    pub fn weight(self) -> f64 {
        match self {
            Play::Tank => 0.3,
            // Đồ rẻ cho ít máu và kháng, dồn hết vào sát thương thì chết trước khi kịp đánh.
            Play::Cheap => 0.5,
            Play::Boss | Play::Clear => 0.6,
        }
    }

    /// Kết quả mà lối chơi cần nhất: DPS lên boss, số bầy mỗi phút, hoặc đòn lớn nhất chịu được.
    pub fn mark(self, dps: f64, packs: f64, hit: f64) -> f64 {
        match self {
            Play::Boss | Play::Cheap => dps,
            Play::Clear => packs,
            Play::Tank => hit,
        }
    }

    /// `mark` phải đạt chừng này so với nhóm đầu của class. Đánh boss chỉ cần loại build quá yếu; danh sách dọn quái và
    /// trâu ngắn, nên build trong đó phải thật sự giỏi việc đó.
    fn min_mark(self, marks: impl Iterator<Item = f64>) -> f64 {
        match self {
            Play::Boss | Play::Cheap => 0.0,
            Play::Clear => 0.75 * reference(marks, 5),
            // Mức chịu đòn giữa các build chênh nhau nhiều hơn số bầy.
            Play::Tank => 0.6 * reference(marks, 5),
        }
    }

    /// Mỗi class khác đã có build cho skill này thì trừ chừng này điểm: danh sách chung nên phủ nhiều skill, thay vì vài
    /// skill mạnh lặp lại ở mọi class. Danh sách ngắn của dọn quái và trâu thì cần đúng build giỏi nhất của class hơn.
    fn repeat(self) -> f64 {
        match self {
            Play::Boss | Play::Cheap => 0.8,
            Play::Clear | Play::Tank => 0.2,
        }
    }

    /// Phần của tốc độ dọn quái trong điểm tấn công, như `Fight::Clear` của Cố vấn.
    pub fn clear(self) -> f64 {
        match self {
            Play::Clear => 0.7,
            _ => 0.0,
        }
    }

    /// Dựng với đồ rẻ (`GEAR.cheap` trong runeglass_pob.lua).
    pub fn cheap(self) -> bool {
        self == Play::Cheap
    }

    /// Sức tấn công theo lối chơi, cùng thang với DPS; công thức của `AIM.offence` trong runeglass_pob.lua.
    pub fn offence(self, dps: f64, packs: f64) -> f64 {
        let c = self.clear();
        if c <= 0.0 {
            return dps;
        }
        dps.max(0.0).powf(1.0 - c) * packs.max(0.0).powf(2.0 * c)
    }

    /// Lối chơi thích bản nào hơn, từ ba kết quả của Cố vấn: `offence` gộp DPS lên boss và bầy mỗi phút, `hit` là đòn lớn nhất chịu được
    /// của hệ thấp nhất. Hai bản của cùng một skill thì luật chung loại bản kém trước (`runeglass_pobengine::lab::pick`), số này chỉ chọn
    /// giữa các bản được mặt này mất mặt kia. Hai skill khác nhau thì không bản nào thay bản nào, số này chỉ xếp thứ tự.
    pub fn strength(self, offence: f64, hit: f64) -> f64 {
        self.weight() * offence.max(1.0).ln() + (1.0 - self.weight()) * hit.max(1.0).ln()
    }

    fn is_boss(&self) -> bool {
        *self == Play::Boss
    }
}

/// Chọn tối đa `n` build: mỗi lần lấy build mạnh nhất sau khi trừ điểm vì giống các build đã lấy.
pub fn choose(c: &[Candidate], n: usize) -> Vec<usize> {
    choose_all(&[c.to_vec()], n, Play::Boss).remove(0)
}

/// Như `choose` cho nhiều class cùng lúc: các class lần lượt chọn từng build, tránh skill class khác đã lấy.
pub fn choose_all(classes: &[Vec<Candidate>], n: usize, play: Play) -> Vec<Vec<usize>> {
    struct Pool<'a> {
        c: &'a [Candidate],
        top: f64,
        left: Vec<usize>,
        chosen: Vec<usize>,
    }
    let mut pools: Vec<Pool> = classes
        .iter()
        .map(|c| {
            let playable: Vec<usize> = (0..c.len())
                .filter(|&i| c[i].dps > 0.0 && c[i].hit > 0.0 && c[i].shortage <= MAX_SHORTAGE)
                .collect();
            let top = reference_dps(playable.iter().map(|&i| c[i].dps));
            // Một skill có nhiều bản dựng thì chỉ tính bản giỏi nhất, để mốc không lệch theo số bản.
            let mut best: HashMap<&str, f64> = HashMap::new();
            for &i in &playable {
                let v = best.entry(&c[i].skill).or_default();
                *v = v.max(c[i].mark);
            }
            let least = play.min_mark(best.into_values());
            Pool {
                c,
                top,
                left: playable
                    .into_iter()
                    .filter(|&i| c[i].dps >= MIN_SHARE * top && c[i].mark >= least)
                    .collect(),
                chosen: Vec::new(),
            }
        })
        .collect();
    let mut taken: HashMap<&str, f64> = HashMap::new();
    for _ in 0..n {
        for p in &mut pools {
            let c = p.c;
            let value = |i: usize| {
                let x = &c[i];
                let strength = play.strength(x.dps.min(OUTLIER * p.top), x.hit) + 1.2 * x.fit;
                // Giống nhất với build nào thì tính theo build đó, cộng một phần nhỏ của các build còn lại.
                let sims = p.chosen.iter().map(|&j| similarity(x, &c[j]));
                let max = sims.clone().fold(0.0, f64::max);
                let sum: f64 = sims.sum();
                let elsewhere = taken.get(x.skill.as_str()).copied().unwrap_or(0.0);
                strength - max - 0.15 * (sum - max) - play.repeat() * elsewhere
            };
            let Some(best) = p
                .left
                .iter()
                .copied()
                .max_by(|&a, &b| value(a).total_cmp(&value(b)).then(b.cmp(&a)))
            else {
                continue;
            };
            p.left.retain(|&i| c[i].skill != c[best].skill);
            p.chosen.push(best);
            *taken.entry(&c[best].skill).or_default() += 1.0;
        }
    }
    pools.into_iter().map(|p| p.chosen).collect()
}

// ===== Danh sách build phòng thử đã làm sẵn =====

/// Việc của skill phụ trong build.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    Curse,
    Mark,
    /// Warcry, buff bấm tay.
    Buff,
    /// Mở đường: tạo điều kiện (Shock, Poison...) cho skill chính.
    Opener,
    /// Di chuyển: chọn theo luật, PoB không đo được.
    Move,
}

impl Role {
    pub fn label(self) -> &'static str {
        match self {
            Role::Curse => "Curse",
            Role::Mark => "Mark",
            Role::Buff => "Buff",
            Role::Opener => "Opener",
            Role::Move => "Movement",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Extra {
    pub id: String,
    pub role: Role,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub gives: Vec<String>,
    /// Nhịp bấm lúc đo; không có với skill app không trừ thời gian bấm.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pace: Option<Pace>,
}

/// Skill phụ dùng bao lâu một lần để DPS lên boss cao nhất (`PACE` trong runeglass_pob.lua).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Pace {
    /// Giây; không có là đánh boss thì không nên bấm.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub every: Option<f64>,
    /// Phần thời gian đánh mất vì bấm nó (0 đến 1).
    #[serde(skip_serializing_if = "is_zero")]
    pub busy: f64,
    /// Vì sao không dùng được lên boss đứng một mình: "cull", "corpse".
    #[serde(skip_serializing_if = "Option::is_none")]
    pub alone: Option<String>,
    /// Nhịp lúc chạy map, chỉ có khi nó khác lúc đánh boss.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub map: Option<f64>,
}

/// Charge, Infusion mà skill chính tiêu (`FUEL` trong runeglass_pob.lua).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Fuel {
    pub kinds: Vec<FuelKind>,
    /// Không có Charge thì không dùng được skill.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub required: bool,
    /// Có Charge, Infusion cũng không thêm DPS lên một boss: mã lý do trong `FUEL_USES`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub none: Option<String>,
    /// DPS lên boss cao nhất khi không có cái nào.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub without: Option<f64>,
    /// Build có Barrage và nên bấm: bao lâu một lần.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub barrage: Option<f64>,
    /// Build có Sniper's Mark và nên bấm: bao lâu một lần. Mỗi lần chỉ một đòn chí mạng được thêm.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mark: Option<f64>,
    /// Freezing Mark, Voltaic Mark trong build app dựng: buff của nó có bao nhiêu phần thời gian.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub marks: Vec<MarkBuff>,
    /// Mana Tempest: đứng trong bão bao lâu, bão hút bao nhiêu Mana.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub storm: Option<Storm>,
    /// Các loại trong `FUEL.KINDS`: skill chỉ có tác dụng một phần mà DPS đang hiện (số của PoB) cộng cho mọi đòn (build của người chơi).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub once: Vec<String>,
    /// DPS đang hiện là số của PoB theo ô người chơi tích, chưa tính phần có đủ (build của người chơi).
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub counted: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct FuelKind {
    /// "Frenzy", "Power", "Fire", "Cold", "Lightning".
    pub kind: String,
    /// Phần thời gian đánh boss có cái để tiêu (0 đến 1), và lúc chạy map.
    pub share: f64,
    #[serde(skip_serializing_if = "is_zero")]
    pub hunt: f64,
    /// Người chơi tự tích ô này trong PoB: số là khi lúc nào cũng có.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub ticked: bool,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub sources: Vec<FuelSource>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub blocked: Vec<FuelBlocked>,
}

/// Một skill trong build tạo ra Charge, Infusion khi đánh boss.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct FuelSource {
    pub skill: String,
    /// Bao lâu một lần (giây), mỗi lần được mấy cái, mất bao nhiêu phần thời gian đánh.
    pub every: f64,
    pub gain: f64,
    #[serde(skip_serializing_if = "is_zero")]
    pub busy: f64,
    /// Phải canh đúng lúc mới có.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub timed: bool,
}

/// Mark để lại buff khi boss bị Freeze hoặc Electrocute (`FUEL.activated` trong runeglass_pob.lua).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct MarkBuff {
    pub skill: String,
    /// "Freeze" hoặc "Electrocute".
    pub state: String,
    /// Phần thời gian có buff (0 đến 1) khi đánh boss, và lúc chạy map.
    pub share: f64,
    #[serde(skip_serializing_if = "is_zero")]
    pub hunt: f64,
    /// Đặt mark bao lâu một lần khi đánh boss; trống là không đáng đặt.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub every: Option<f64>,
    /// Trung bình bao lâu buff được kích hoạt một lần.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gap: Option<f64>,
    /// Không skill nào trong build tích được Freeze hay Electrocute.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub never: bool,
}

/// Mana Tempest (`FUEL.storm` trong runeglass_pob.lua).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Storm {
    pub skill: String,
    /// Phần thời gian đánh được bão làm mạnh (0 đến 1) khi đánh boss, và lúc chạy map.
    #[serde(skip_serializing_if = "is_zero")]
    pub share: f64,
    #[serde(skip_serializing_if = "is_zero")]
    pub hunt: f64,
    /// Gọi bão bao lâu một lần khi đánh boss, mỗi lần đứng trong bão mấy giây; trống là không đáng gọi.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub every: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hold: Option<f64>,
    /// Mana mỗi giây bão hút, tính trung bình cả trận.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub drain: Option<f64>,
    /// Skill chính không phải spell tốn Mana nên không nhận gì.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub never: bool,
    /// Build của người chơi: bão hút `base` Mana mỗi giây, cứ mỗi giây đứng đánh lại thêm `grow`; đứng mãi thì `dry` giây là cạn Mana.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub base: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub grow: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dry: Option<f64>,
    /// Đồ có dòng cho Attack cũng nhận, mà Path of Building chưa tính.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub attacks: bool,
}

/// Skill có trong build nhưng không tạo được Charge, Infusion khi đánh boss: mã lý do trong `FUEL_SOURCES`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct FuelBlocked {
    pub skill: String,
    pub why: String,
}

impl Fuel {
    /// Bản ghi vào kho: làm tròn, đủ để hiện trên thẻ.
    pub fn stored(&self) -> Fuel {
        let round = |v: f64, n: f64| (v * n).round() / n;
        let mut f = self.clone();
        f.without = f.without.map(f64::round);
        f.barrage = f.barrage.map(|v| round(v, 10.0));
        f.mark = f.mark.map(|v| round(v, 10.0));
        for m in &mut f.marks {
            (m.share, m.hunt) = (round(m.share, 1000.0), round(m.hunt, 1000.0));
            m.every = m.every.map(|v| round(v, 10.0));
            m.gap = m.gap.map(|v| round(v, 10.0));
        }
        if let Some(s) = &mut f.storm {
            (s.share, s.hunt) = (round(s.share, 1000.0), round(s.hunt, 1000.0));
            for v in [&mut s.every, &mut s.hold, &mut s.drain] {
                *v = v.map(|v| round(v, 10.0));
            }
        }
        for k in &mut f.kinds {
            (k.share, k.hunt) = (round(k.share, 1000.0), round(k.hunt, 1000.0));
            for s in &mut k.sources {
                (s.every, s.gain, s.busy) = (
                    round(s.every, 10.0),
                    round(s.gain, 100.0),
                    round(s.busy, 1000.0),
                );
            }
        }
        f
    }
}

/// Skill chính không làm gì được boss đứng một mình (`ASSUME.alone` trong runeglass_pob.lua).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Alone {
    pub skill: String,
    /// "cull": cần quái sắp chết; "corpse": cần xác.
    pub why: String,
    /// DPS đang hiện vẫn là số của PoB, như thể lúc nào cũng đủ điều kiện (build của người chơi).
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub counted: bool,
}

/// Đội đệ của skill chính (`ASSUME.minions` trong runeglass_pob.lua): đang tính mấy con, vì sao, và chúng có mặt bao nhiêu phần thời gian.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Team {
    /// Đệ tạm thời thì là số con có mặt trung bình.
    pub count: f64,
    /// "spirit": lấp hết Spirit còn lại; "typed": người chơi ghi trong PoB; "pack": số con trong bầy; "one": skill chỉ gọi một con; "fire": phép
    /// Fire tạo ra; "unknown": chưa có dữ liệu nên tính một con.
    pub how: String,
    /// Mỗi con giữ bao nhiêu Spirit, và build có tất cả bao nhiêu.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cost: Option<f64>,
    #[serde(skip_serializing_if = "is_zero")]
    pub spirit: f64,
    /// Phép tạo ra đệ tạm thời, mỗi giây mấy con, mỗi con tồn tại mấy giây, nhiều nhất mấy con.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rate: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lasts: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<f64>,
    /// Phần thời gian đệ có mặt (0 đến 1). `lives`: giả định mỗi con sống mấy giây; `revive`: con chết đầu tiên chờ mấy giây. Không có khi đệ
    /// không chết.
    pub up: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lives: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub revive: Option<f64>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub undying: bool,
    /// DPS khi cả đội luôn sống, DPS theo giả định, và DPS của một con.
    pub full: f64,
    pub dps: f64,
    pub each: f64,
    /// Máu và đòn lớn nhất một con chịu được.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub life: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hit: Option<f64>,
    /// Skill của đệ đang được tính; `commanded`: phải ra lệnh nó mới dùng.
    pub skill: String,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub commanded: bool,
    /// Skill Command không được tính.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub commands: Vec<String>,
}

impl Team {
    /// Bản ghi vào kho: làm tròn, đủ để hiện trên thẻ.
    pub fn stored(&self) -> Team {
        let round = |v: f64, n: f64| (v * n).round() / n;
        let mut m = self.clone();
        (m.count, m.up) = (round(m.count, 10.0), round(m.up, 1000.0));
        (m.full, m.dps, m.each) = (m.full.round(), m.dps.round(), m.each.round());
        for v in [&mut m.life, &mut m.hit] {
            *v = v.map(f64::round);
        }
        for v in [&mut m.rate, &mut m.lasts, &mut m.revive] {
            *v = v.map(|v| round(v, 10.0));
        }
        m
    }
}

/// Skill phụ người chơi có thể cắt từ Uncut Skill Gem và tự bấm.
/// Đệ và skill giữ Spirit đã được xét ở bước aura.
pub fn extra_pool(level: u32) -> Vec<String> {
    let mut ids: Vec<String> = data::gems()
        .list
        .iter()
        .filter(|g| !g.support && g.has_tag("grants_active_skill"))
        .filter(|g| g.id.contains("/SkillGem") && !g.id.contains("Unique"))
        .filter(|g| g.tier > 0 && g.unlock_level() <= level && !g.name.contains("DNT"))
        .filter(|g| {
            !["minion", "persistent", "detonator"]
                .iter()
                .any(|t| g.has_tag(t))
        })
        .map(|g| g.id.clone())
        .collect();
    ids.sort();
    ids
}

/// Số support cho mỗi skill phụ: ít hơn skill chính vì ô support có hạn.
const EXTRA_SUPPORTS: usize = 3;

/// Một món rare nên tìm cho một ô. Dòng quan trọng nhất đứng đầu.
#[derive(Debug, Default, Clone, PartialEq, Serialize, Deserialize)]
pub struct GearPiece {
    /// Tên ô của PoB, ví dụ "Body Armour".
    pub slot: String,
    pub base: String,
    #[serde(default)]
    pub implicit: Vec<String>,
    pub mods: Vec<String>,
    /// Loại đồ theo PoB ("Shield", "Bow"...), để tìm trên trade.
    #[serde(default)]
    pub kind: String,
    /// Điểm build tăng so với base trắng cùng loại; cộng được giữa các món.
    #[serde(default)]
    pub gain: f64,
    /// DPS và đòn lớn nhất chịu được của hệ thấp nhất tăng nhờ món này (0,1 = 10%).
    #[serde(default)]
    pub dps_gain: f64,
    #[serde(default)]
    pub hit_gain: f64,
}

/// Jewel cho một ổ đã cộng trên cây (`piece.slot` là "Jewel <id node>").
#[derive(Debug, Default, Clone, PartialEq, Serialize, Deserialize)]
pub struct KitJewel {
    #[serde(flatten)]
    pub piece: GearPiece,
    /// Notable gần ổ nhất, để người chơi biết là ổ nào.
    #[serde(default)]
    pub place: Option<String>,
}

#[derive(Debug, Default, Clone, PartialEq, Serialize, Deserialize)]
pub struct KitRunes {
    pub slot: String,
    pub runes: Vec<String>,
    /// Dòng món đồ có nhờ các rune này.
    pub lines: Vec<String>,
    #[serde(default)]
    pub others: Vec<String>,
}

#[derive(Debug, Default, Clone, PartialEq, Serialize, Deserialize)]
pub struct KitAnoint {
    pub name: String,
    pub lines: Vec<String>,
    pub emotions: Vec<String>,
    #[serde(default)]
    pub unmeasured: Vec<String>,
}

/// Flask hoặc charm, kèm lý do như cố vấn (`Rule` trong crate pobengine).
#[derive(Debug, Default, Clone, PartialEq, Serialize, Deserialize)]
pub struct KitFlask {
    #[serde(flatten)]
    pub piece: GearPiece,
    pub why: String,
    #[serde(default)]
    pub value: Option<f64>,
    /// Lượng hồi của flask.
    #[serde(default)]
    pub new: Option<serde_json::Value>,
}

/// Phần hoàn thiện build: những thứ ngoài đồ rare. Các chỉ số là khi đã có cả phần này;
/// chỉ số trong `Entry` là khi chưa có, vì app bản cũ đọc cùng file mà không biết phần này.
#[derive(Debug, Default, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Kit {
    pub jewels: Vec<KitJewel>,
    pub runes: Vec<KitRunes>,
    /// Cái đầu được tính vào chỉ số, các cái sau để chọn theo giá.
    pub anoints: Vec<KitAnoint>,
    pub flasks: Vec<KitFlask>,
    pub dps: f64,
    pub ehp: f64,
    pub life: f64,
    pub energy_shield: f64,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub packs: f64,
    /// Đòn lớn nhất chịu được của hệ thấp nhất; 0 khi file từ bản app cũ chưa đo.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub hit: f64,
}

/// Unique mạnh hơn món rare ở cùng ô theo PoB; không tính vào số của build.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct UniqueTip {
    pub slot: String,
    pub name: String,
    pub base: String,
    /// Mức tăng của điểm chung DPS và EHP (0,1 là khoảng 10%).
    pub gain: f64,
}

/// Tên và nhãn của một build trong danh mục người chơi soạn.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlanInfo {
    pub id: String,
    pub vi: String,
    pub en: String,
    /// 1 dễ, 2 trung bình, 3 khó.
    pub difficulty: u8,
    /// Id hướng build trong `poe2_archetypes.json`.
    pub directions: Vec<String>,
    /// Điều phòng thử chưa tính được, nói thẳng cho người chơi biết.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<Local>,
}

/// Chữ hiện cho người chơi, hai thứ tiếng.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Local {
    pub vi: String,
    pub en: String,
}

/// Hướng build kèm tên, để giao diện lọc.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Direction {
    pub id: String,
    #[serde(flatten)]
    pub name: Local,
}

/// Một build cần dựng: skill chính, vũ khí và hướng đã định sẵn, phần còn lại để PoB chọn.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Plan {
    #[serde(flatten)]
    pub info: PlanInfo,
    pub class: String,
    pub ascendancy: String,
    pub skill: String,
    #[serde(default)]
    pub weapon: Option<String>,
    #[serde(default)]
    pub offhand: Option<String>,
    /// Hệ sát thương nên dồn ("Chaos"), để trống thì theo DPS tổng.
    #[serde(default)]
    pub damage: Option<String>,
    /// "crit" hoặc "dot".
    #[serde(default)]
    pub style: Option<String>,
    /// Phần của skill dùng để tính DPS; trống thì lấy phần đầu có sát thương.
    #[serde(default)]
    pub part: Option<String>,
}

/// Danh mục build PoE2 người chơi soạn, đã gán gem thật.
pub fn plans() -> &'static [Plan] {
    #[derive(Deserialize)]
    struct File {
        plans: Vec<Plan>,
    }
    static P: OnceLock<Vec<Plan>> = OnceLock::new();
    P.get_or_init(|| {
        serde_json::from_str::<File>(include_str!("../data/poe2_plans.json"))
            .expect("poe2_plans.json hỏng")
            .plans
    })
}

/// Một phần skill trong vòng đánh.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CyclePart {
    pub label: String,
    pub dps: f64,
    /// Số nhát trúng mục tiêu mỗi vòng; không có với sát thương kéo dài.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hits: Option<f64>,
    /// Số giây chờ trước khi phần này nổ.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub delay: Option<f64>,
}

/// Phần skill mạnh nhưng cần điều kiện, app không cộng vào.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CycleNeed {
    pub label: String,
    /// Mã điều kiện trong `cycles.lua`; app dịch ra chữ.
    pub why: String,
    pub dps: f64,
}

/// Sát thương cả vòng đánh của skill chính (`CYCLE` trong runeglass_pob.lua). PoB chỉ tính từng phần của skill.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Cycle {
    /// DPS cả vòng; 0 khi không ghép được (`unsure`, `chosen`).
    pub dps: f64,
    /// Phần PoB đang tính và DPS của riêng phần đó.
    pub part: String,
    pub part_dps: f64,
    /// Thời gian một vòng (giây).
    pub time: f64,
    pub parts: Vec<CyclePart>,
    /// Vòng này cần gì ở người chơi: "detonator", "timing".
    #[serde(skip_serializing_if = "Option::is_none")]
    pub uses: Option<String>,
    pub needs: Vec<CycleNeed>,
    /// Skill có nhiều phần mà chưa rõ cách ghép: DPS chỉ là của một phần.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub unsure: bool,
    /// Build chọn sẵn một phần cần điều kiện: DPS là của phần đó khi điều kiện luôn đủ.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chosen: Option<String>,
}

/// Phần thời gian (0 đến 1) trả nổi chi phí skill khi đánh liên tục: không uống flask, và uống đều.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Paid {
    pub bare: f64,
    pub drink: f64,
}

/// Một build đã tối ưu, lưu gọn (id và hash); mở ra thành `Generated` khi người dùng xem.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Entry {
    pub class: String,
    pub ascendancy: String,
    pub level: u32,
    pub style: Style,
    pub weapon: String,
    /// Số đệ đang tính, làm tròn (1 với skill thường). Chi tiết ở `team`.
    pub minions: u32,
    pub nodes: Vec<u32>,
    /// Gem chính rồi các support.
    pub gems: Vec<String>,
    pub auras: Vec<String>,
    #[serde(default)]
    pub extras: Vec<Extra>,
    #[serde(default)]
    pub gear: Vec<GearPiece>,
    #[serde(default)]
    pub uniques: Vec<UniqueTip>,
    /// DPS cả vòng đánh của skill chính (`Cycle`).
    pub dps: f64,
    /// DPS lên boss khi tính cả đòn Ambush mỗi lần vào Stealth; 0 khi build không mở đầu bằng Ambush.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub opener_dps: f64,
    pub ehp: f64,
    pub life: f64,
    pub energy_shield: f64,
    /// Str/Dex/Int còn thiếu, cần lấy trên đồ.
    pub shortage: f64,
    /// Phần thời gian đủ Mana và trả nổi Life khi đánh liên tục (0..1).
    pub mana_uptime: f64,
    /// Phần thời gian đủ Mana, trả nổi Life; không có khi lúc nào cũng đủ, kể cả không uống flask, hoặc khi file từ bản app cũ.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mana: Option<Paid>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub life_cost: Option<Paid>,
    /// DPS cao bất thường so với các build cùng class: có thể PoB tính quá.
    pub doubtful: bool,
    /// Có khi build thuộc danh mục người chơi soạn; không có là build app tự tìm.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub plan: Option<PlanInfo>,
    /// Phần của skill dùng để tính DPS ("Explosion"); trống là phần PoB chọn sẵn.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub part: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kit: Option<Kit>,
    #[serde(default, skip_serializing_if = "Play::is_boss")]
    pub play: Play,
    /// Ước lượng số bầy quái dọn được mỗi phút; 0 khi chưa đo.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub packs: f64,
    /// Đòn lớn nhất chịu được của hệ thấp nhất; 0 khi file từ bản app cũ chưa đo.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub hit: f64,
    /// Charge, Infusion mà skill chính tiêu; không có với skill không tiêu gì, hoặc khi file từ bản app cũ.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fuel: Option<Fuel>,
    /// Có khi skill chính không làm gì được boss đứng một mình: `dps` là 0.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub alone: Option<Alone>,
    /// Có khi skill chính gọi đệ; không có khi file từ bản app cũ.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub team: Option<Team>,
}

fn is_zero(v: &f64) -> bool {
    *v == 0.0
}

impl Entry {
    /// Hai support cùng nhóm trên skill chính: game không cho gắn, nên build này không dùng được.
    pub fn clash(&self) -> Option<(&str, &str)> {
        let ids: Vec<&str> = self.gems.iter().skip(1).map(String::as_str).collect();
        crate::codex::clash_in(&ids)
    }

    /// DPS dùng để so các build với nhau.
    pub fn boss_dps(&self) -> f64 {
        if self.opener_dps > 0.0 {
            self.opener_dps
        } else {
            self.dps
        }
    }

    /// Skill chính không dùng được lên boss đứng một mình: cần xác, cần quái sắp chết, cần Charge mà build không tạo được khi đánh boss, hoặc
    /// build không tạo được đệ nào.
    /// DPS lên boss lúc đó là 0.
    pub fn helpless(&self) -> bool {
        self.alone.is_some()
            || self.team.as_ref().is_some_and(|m| m.count <= 0.0)
            || self
                .fuel
                .as_ref()
                .is_some_and(|f| f.required && f.kinds.iter().all(|k| k.share <= 0.0))
    }

    /// Vì sao build này không được vào danh sách: người chơi không mặc được đồ, quá mỏng, hoặc phần hoàn thiện thiếu.
    pub fn flaw(&self) -> Option<String> {
        // Đồ và cây phải để lại một nhân vật sống được, không chỉ có DPS. EHP ở đây chỉ để lọc, không để so.
        if self.ehp < MIN_EHP {
            return Some(format!("EHP {:.0}", self.ehp));
        }
        // Thiếu nhỏ hơn 5 thì một node thuộc tính bù được, thẻ có ghi số thiếu.
        if self.shortage >= 5.0 {
            return Some(format!("thiếu {:.0} thuộc tính", self.shortage));
        }
        let Some(k) = &self.kit else {
            return Some("chưa có phần hoàn thiện".into());
        };
        if k.flasks.len() < 2 || k.runes.is_empty() {
            return Some("thiếu flask hoặc rune".into());
        }
        // Phần hoàn thiện không được làm build yếu đi. Build đang gọi Mana Tempest thì DPS theo Mana từ flask, mà lúc chưa có phần hoàn thiện PoB tính
        // một flask Mana mặc định, có khi hơn flask build đeo thật. mức app chọn: riêng build đó được thấp hơn tới 1%.
        let storm = self.fuel.as_ref().and_then(|f| f.storm.as_ref());
        let least = if storm.is_some_and(|s| s.every.is_some()) {
            0.99
        } else {
            1.0
        };
        (k.dps < self.dps * least || k.ehp < self.ehp * 0.9)
            .then(|| "phần hoàn thiện làm yếu đi".into())
    }

    /// Uống flask đều mà đánh liên tục vẫn không trả nổi: thiếu Mana hay Life, đủ được bao nhiêu phần thời gian.
    pub fn starved(&self) -> Option<String> {
        [("Mana", self.mana), ("Life", self.life_cost)]
            .into_iter()
            .find_map(|(what, p)| {
                let p = p.filter(|p| p.drink < 1.0)?;
                let share = p.drink * 100.0;
                Some(format!(
                    "uống flask đều vẫn chỉ đủ {what} {share:.0}% thời gian"
                ))
            })
    }

    /// Vì sao kho không nhận build này: `flaw`, hoặc `starved` nếu là build app tự tìm. Build của danh mục thiếu Mana hay Life thì vẫn giữ, thẻ
    /// ghi rõ. Build phải uống flask Mana mới đủ thì nhận, thẻ có nhãn. Build cũ
    /// bị `starved` mà chưa có gì thay thì `keep_unpaid` giữ lại.
    pub fn barred(&self) -> Option<String> {
        self.flaw()
            .or_else(|| self.plan.is_none().then(|| self.starved()).flatten())
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Catalog {
    /// Phiên bản cây passive lúc đo.
    pub version: String,
    pub builds: Vec<Entry>,
    /// Build của các lối chơi khác đánh boss. Chỉ tách ra trong file, vì bản app cũ đọc `builds` mà không biết lối chơi;
    /// đọc xong thì nằm chung trong `builds`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    plays: Vec<Entry>,
}

impl Catalog {
    pub fn new(version: String, builds: Vec<Entry>) -> Catalog {
        Catalog {
            version,
            builds,
            plays: Vec::new(),
        }
    }

    fn joined(mut self) -> Catalog {
        self.builds.append(&mut self.plays);
        self
    }

    pub fn parse(json: &str) -> serde_json::Result<Catalog> {
        serde_json::from_str::<Catalog>(json).map(Catalog::joined)
    }

    /// Nội dung file `poe2_lab.json`.
    pub fn to_json(&self) -> serde_json::Result<String> {
        let (builds, plays) = self.builds.iter().cloned().partition(|e| e.play.is_boss());
        let file = Catalog {
            version: self.version.clone(),
            builds,
            plays,
        };
        Ok(serde_json::to_string(&file)? + "\n")
    }
}

/// Dòng trong danh sách cho giao diện.
#[derive(Debug, Clone, Serialize)]
pub struct CardExtra {
    pub gem: GemPick,
    pub role: Role,
}

#[derive(Debug, Clone, Serialize)]
pub struct Card {
    /// Vị trí trong danh sách chung, dùng để mở.
    pub index: usize,
    pub skill: GemPick,
    pub auras: Vec<GemPick>,
    /// Skill phụ kèm tên gem (`entry.extras` chỉ có id).
    pub combo: Vec<CardExtra>,
    pub directions: Vec<Direction>,
    #[serde(flatten)]
    pub entry: Entry,
}

static OVERRIDE: OnceLock<String> = OnceLock::new();

/// Dùng danh sách mới hơn (tải lúc chạy) thay bản nhúng. Gọi trước lần dùng đầu tiên.
pub fn set_catalog_override(json: String) {
    let _ = OVERRIDE.set(json);
}

pub fn catalog() -> &'static Catalog {
    static C: OnceLock<Catalog> = OnceLock::new();
    C.get_or_init(|| {
        data::load::<Catalog>(
            &OVERRIDE,
            include_str!("../data/poe2_lab.json"),
            "poe2_lab.json",
        )
        .joined()
    })
}

/// Thẻ của một build cho giao diện.
pub fn card(index: usize, e: &Entry) -> Option<Card> {
    Some(Card {
        index,
        skill: gem_pick(e.gems.first()?),
        auras: e.auras.iter().map(|a| gem_pick(a)).collect(),
        combo: e
            .extras
            .iter()
            .map(|x| CardExtra {
                gem: gem_pick(&x.id),
                role: x.role,
            })
            .collect(),
        directions: directions(e),
        entry: with_kit(e),
    })
}

/// Chỉ số người chơi thấy là của build đã hoàn thiện.
fn with_kit(e: &Entry) -> Entry {
    let mut e = e.clone();
    if let Some(k) = &e.kit {
        (e.dps, e.ehp, e.life, e.energy_shield) = (k.dps, k.ehp, k.life, k.energy_shield);
        if k.packs > 0.0 {
            e.packs = k.packs;
        }
        e.hit = k.hit;
    }
    e
}

/// Hướng của build: theo danh mục, không có thì suy từ tag của skill chính và vũ khí.
fn directions(e: &Entry) -> Vec<Direction> {
    let tags = e
        .gems
        .first()
        .and_then(|id| data::gems().get(id))
        .map(|g| g.tags.as_slice())
        .unwrap_or_default();
    crate::archetype::all()
        .iter()
        .filter(|a| match &e.plan {
            Some(p) => p.directions.contains(&a.id),
            None => {
                let r = &a.rule;
                (r.weapon.is_empty() || r.weapon.contains(&e.weapon))
                    && (!r.weapon.is_empty() && r.tags.is_empty()
                        || r.tags
                            .iter()
                            .any(|set| !set.is_empty() && set.iter().all(|t| tags.contains(t))))
            }
        })
        .map(|a| Direction {
            id: a.id.clone(),
            name: Local {
                vi: a.vi.name.clone(),
                en: a.en.name.clone(),
            },
        })
        .collect()
}

/// DPS này có cao bất thường so với các build có sẵn của cùng class không. Luôn so với danh sách đánh boss: danh sách đó dài
/// nhất và mạnh nhất, vài build của một lối chơi khác không đủ để biết số nào là lạ.
pub fn suspicious(class: &str, dps: f64) -> bool {
    let mut all: Vec<f64> = catalog()
        .builds
        .iter()
        .filter(|e| e.class == class && e.play == Play::Boss && e.plan.is_none())
        .map(|e| e.dps)
        .collect();
    all.push(dps);
    outliers(&all).last().copied().unwrap_or(false)
}

/// Các build của một class: mạnh trước (theo thứ mà lối chơi cần), build có số đáng ngờ để cuối.
pub fn cards(class: &str) -> Vec<Card> {
    let mut out: Vec<Card> = catalog()
        .builds
        .iter()
        .enumerate()
        .filter(|(_, e)| e.class == class)
        .filter_map(|(index, e)| card(index, e))
        .collect();
    let key = |c: &Card| {
        let e = &c.entry;
        e.play.mark(e.dps, e.packs, e.hit)
    };
    out.sort_by(|a, b| {
        (a.entry.doubtful, key(b))
            .partial_cmp(&(b.entry.doubtful, key(a)))
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    out
}

/// Số build ít nhất của mỗi class cho mỗi lối chơi.
/// mức app chọn: đủ để người chơi có lựa chọn; bằng số build tự tìm mà `lab merge` lấy cho ba lối chơi ngoài đánh boss.
pub const LEAST: usize = 3;

/// Build đang có trong kho mà uống flask đều vẫn không trả nổi Mana hoặc Life (`starved`) chỉ ở lại khi class và lối chơi đó còn dưới
/// `LEAST` build, mạnh trước; thẻ vẫn ghi thiếu. Có build trả nổi thay vào thì lần gộp sau bỏ nó.
pub fn keep_unpaid(list: &mut Vec<Entry>, unpaid: &[Entry]) {
    let mark = |e: &Entry| e.play.mark(e.boss_dps() * e.mana_uptime, e.packs, e.hit);
    let mut unpaid: Vec<&Entry> = unpaid.iter().filter(|e| e.flaw().is_none()).collect();
    unpaid.sort_by(|a, b| mark(b).total_cmp(&mark(a)));
    for e in unpaid {
        let here = || {
            list.iter()
                .filter(|x| x.class == e.class && x.play == e.play)
        };
        if here().count() < LEAST && here().all(|x| x.gems[0] != e.gems[0]) {
            list.push(e.clone());
        }
    }
}

/// Mở một build trong danh sách thành build đầy đủ như trình tạo build trả về.
pub fn open(e: &Entry) -> Result<Generated, GenError> {
    let main = e
        .gems
        .first()
        .ok_or_else(|| GenError::Skill(String::new()))?;
    let base = generate(&Request {
        class: e.class.clone(),
        ascendancy: e.ascendancy.clone(),
        main_skill: main.clone(),
        level: e.level,
        defence: None,
    })?;
    let mut b = apply_optimized(&base, &e.nodes, &e.gems);
    b.auras = e.auras.iter().map(|a| gem_pick(a)).collect();
    b.extras = e
        .extras
        .iter()
        .map(|x| ExtraSkill {
            gem: gem_pick(&x.id),
            role: x.role,
            gives: x.gives.clone(),
            pace: x.pace.clone(),
            supports: data::gems()
                .get(&x.id)
                .map(|g| supports(g, e.level))
                .unwrap_or_default()
                .into_iter()
                .take(EXTRA_SUPPORTS)
                .collect(),
        })
        .collect();
    b.gear = e.gear.clone();
    b.weapon = Some(e.weapon.clone());
    b.part = e.part.clone();
    b.kit = e.kit.clone();
    Ok(b)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tags(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| s.to_string()).collect()
    }

    fn cand(skill: &str, asc: &str, t: &[&str], weapon: &str, dps: f64) -> Candidate {
        Candidate {
            skill: skill.into(),
            ascendancy: asc.into(),
            style: style(&tags(t)),
            weapon: weapon.into(),
            dps,
            mark: dps,
            hit: 8000.0,
            shortage: 0.0,
            fit: 1.0,
        }
    }

    #[test]
    fn fit_is_the_share_of_the_gem_that_matches_the_class() {
        // Witch (Int) với gem Dex/Int một nửa, gem Int trọn vẹn; Shadow (Dex/Int) trọn vẹn cả hai.
        assert_eq!(class_fit([7, 7, 15], [0, 50, 50]), 0.5);
        assert_eq!(class_fit([7, 7, 15], [0, 0, 100]), 1.0);
        assert_eq!(class_fit([7, 11, 11], [0, 50, 50]), 1.0);
        assert_eq!(class_fit([7, 7, 15], [100, 0, 0]), 0.0);
    }

    #[test]
    fn choose_prefers_skills_that_belong_to_the_class() {
        let mut foreign = cand(
            "Ice Strike",
            "A",
            &["attack", "strike", "cold"],
            "Staff",
            9000.0,
        );
        foreign.fit = 0.5;
        let own = cand(
            "Essence Drain",
            "A",
            &["spell", "projectile", "chaos"],
            "Wand",
            7500.0,
        );
        assert_eq!(choose(&[foreign, own], 1), vec![1]);
    }

    #[test]
    fn style_reads_delivery_and_element_from_tags() {
        let s = style(&tags(&["attack", "projectile", "area", "lightning"]));
        assert_eq!(
            (s.delivery, s.element),
            (Delivery::Projectile, Element::Lightning)
        );
        let s = style(&tags(&["spell", "minion", "persistent", "fire"]));
        assert_eq!(s.delivery, Delivery::Minion);
        let s = style(&tags(&["attack", "melee", "slam", "area"]));
        assert_eq!((s.delivery, s.element), (Delivery::Slam, Element::Physical));
        let s = style(&tags(&["spell", "area", "cold", "fire", "lightning"]));
        assert_eq!(s.element, Element::Mixed);
    }

    #[test]
    fn main_skill_must_work_on_its_own() {
        assert!(can_be_main(&tags(&["attack", "projectile", "lightning"])));
        assert!(can_be_main(&tags(&["minion", "persistent"])));
        // Kết liễu, cần điều kiện, đi lại, nổ xác, aura: không tự nuôi được cả build.
        for t in ["payoff", "conditional", "travel", "detonator"] {
            assert!(!can_be_main(&tags(&["attack", "melee", t])), "{t}");
        }
        assert!(!can_be_main(&tags(&["spell", "persistent", "buff"])));
    }

    #[test]
    fn mounts_and_helper_minions_are_not_a_build() {
        assert!(!is_plan("Metadata/Items/Gems/SkillGemRhoaMount"));
        assert!(!is_plan("Metadata/Items/Gem/SkillGemRagingSpirits"));
        assert!(is_plan("Metadata/Items/Gem/SkillGemRavenousSwarm"));
    }

    #[test]
    fn choose_prefers_a_different_style_over_a_slightly_stronger_twin() {
        let c = [
            cand(
                "Lightning Arrow",
                "Deadeye",
                &["attack", "projectile", "lightning"],
                "Bow",
                10000.0,
            ),
            cand(
                "Stormcaller Arrow",
                "Deadeye",
                &["attack", "projectile", "lightning"],
                "Bow",
                9500.0,
            ),
            cand(
                "Ice Strike",
                "Pathfinder",
                &["attack", "melee", "strike", "cold"],
                "Staff",
                8000.0,
            ),
        ];
        assert_eq!(choose(&c, 2), vec![0, 2]);
    }

    #[test]
    fn classes_do_not_all_show_the_same_skill() {
        let list = || {
            vec![
                cand("Arc", "A", &["spell", "lightning"], "Staff", 10000.0),
                cand(
                    "Spark",
                    "A",
                    &["spell", "projectile", "lightning"],
                    "Staff",
                    7000.0,
                ),
            ]
        };
        assert_eq!(
            choose_all(&[list(), list()], 1, Play::Boss),
            vec![vec![0], vec![1]]
        );
        // Class chỉ có một skill thì vẫn được lấy skill đó.
        assert_eq!(
            choose_all(&[list(), vec![list().remove(0)]], 1, Play::Boss),
            vec![vec![0], vec![0]]
        );
    }

    #[test]
    fn choose_takes_each_skill_once_and_skips_unplayable() {
        let mut weak = cand("Weak", "A", &["spell", "chaos"], "Staff", 500.0);
        weak.hit = 8000.0;
        let mut greedy = cand(
            "Needs Str",
            "A",
            &["attack", "melee", "slam"],
            "Mace",
            9000.0,
        );
        greedy.shortage = 200.0;
        let c = [
            cand("Arc", "A", &["spell", "lightning"], "Staff", 10000.0),
            cand("Arc", "B", &["spell", "lightning"], "Staff", 9900.0),
            weak,
            greedy,
        ];
        assert_eq!(choose(&c, 10), vec![0]);
    }

    #[test]
    fn choose_does_not_let_one_inflated_number_hide_the_rest() {
        let mut c: Vec<Candidate> = (0..10)
            .map(|i| {
                cand(
                    &format!("S{i}"),
                    "A",
                    &["spell", "fire"],
                    "Staff",
                    8000.0 + i as f64,
                )
            })
            .collect();
        c.push(cand("Bug", "A", &["spell", "cold"], "Staff", 5_000_000.0));
        assert!(choose(&c, 5).len() == 5);
        let odd = outliers(&c.iter().map(|x| x.dps).collect::<Vec<_>>());
        assert!(odd[10] && !odd[0]);
    }

    #[test]
    fn choose_covers_every_ascendancy_when_strength_is_close() {
        let c = [
            cand("S1", "A", &["spell", "fire"], "Staff", 10000.0),
            cand("S2", "A", &["spell", "cold"], "Staff", 9900.0),
            cand("S3", "A", &["spell", "lightning"], "Staff", 9800.0),
            cand("S4", "B", &["spell", "chaos"], "Staff", 8000.0),
        ];
        let got = choose(&c, 3);
        assert!(got.contains(&3), "{got:?}");
    }

    #[test]
    fn catalog_offers_five_to_ten_different_builds_per_class() {
        for c in crate::classes() {
            let cards: Vec<Card> = cards(&c.name)
                .into_iter()
                .filter(|c| c.entry.plan.is_none() && c.entry.play == Play::Boss)
                .collect();
            assert!(
                (5..=10).contains(&cards.len()),
                "{}: {}",
                c.name,
                cards.len()
            );
            let mut skills: Vec<&str> = cards.iter().map(|c| c.skill.id.as_str()).collect();
            skills.sort_unstable();
            skills.dedup();
            assert_eq!(skills.len(), cards.len(), "{}: trùng skill", c.name);
        }
    }

    /// Mỗi build người chơi soạn phải trỏ đúng class, Ascendancy, gem, hướng và có bản đã tính.
    #[test]
    fn every_plan_is_valid_and_computed() {
        let known: Vec<&str> = crate::archetype::all()
            .iter()
            .map(|a| a.id.as_str())
            .collect();
        let mut ids: Vec<&str> = plans().iter().map(|p| p.info.id.as_str()).collect();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), plans().len());
        for p in plans() {
            let id = &p.info.id;
            assert!(
                id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-'),
                "{id}"
            );
            let class = crate::classes().into_iter().find(|c| c.name == p.class);
            assert!(
                class.is_some_and(|c| c.ascendancies.contains(&p.ascendancy)),
                "{id}: {} {}",
                p.class,
                p.ascendancy
            );
            assert!(
                data::gems().get(&p.skill).is_some_and(|g| !g.support),
                "{id}: {}",
                p.skill
            );
            assert!((1..=3).contains(&p.info.difficulty), "{id}");
            for d in &p.info.directions {
                assert!(known.contains(&d.as_str()), "{id}: hướng {d}");
            }
            let e = catalog()
                .builds
                .iter()
                .find(|e| e.plan.as_ref().is_some_and(|x| x.id == *id))
                .unwrap_or_else(|| panic!("{id}: chưa tính"));
            assert_eq!(
                e.plan.as_ref(),
                Some(&p.info),
                "{id}: danh mục đổi mà chưa tính lại"
            );
            assert_eq!(
                (&e.class, &e.ascendancy, &e.gems[0]),
                (&p.class, &p.ascendancy, &p.skill),
                "{id}"
            );
            if let Some(w) = &p.weapon {
                assert_eq!(&e.weapon, w, "{id}");
            }
            assert!(e.dps > 0.0 || e.helpless(), "{id}: DPS 0");
        }
    }

    #[test]
    fn a_build_without_boss_dps_says_why() {
        for e in &catalog().builds {
            let dps = e.kit.as_ref().map_or(e.dps, |k| k.dps);
            assert_eq!(dps < 1.0, e.helpless(), "{} {}", e.class, e.gems[0]);
        }
    }

    #[test]
    fn every_minion_build_says_how_many_minions_it_counts() {
        let skills: Vec<serde_json::Value> =
            serde_json::from_str(include_str!("../data/codex/skills.json")).unwrap();
        let mut seen = 0;
        for e in &catalog().builds {
            let s = skills.iter().find(|s| s["id"] == e.gems[0].as_str());
            let s = s.unwrap_or_else(|| panic!("{}: không có trong từ điển", e.gems[0]));
            if !s["types"].as_array().unwrap().contains(&"Minion".into()) {
                assert!(e.team.is_none(), "{}", e.gems[0]);
                continue;
            }
            let m = e
                .team
                .as_ref()
                .unwrap_or_else(|| panic!("{}: thiếu số đệ", e.gems[0]));
            assert_eq!(e.minions, m.count.round() as u32, "{}", e.gems[0]);
            let k = e.kit.as_ref().unwrap();
            assert!(
                (m.dps - k.dps).abs() <= 1.0,
                "{}: {} {}",
                e.gems[0],
                m.dps,
                k.dps
            );
            assert!(
                (m.full * m.up - m.dps).abs() <= 0.002 * m.full,
                "{}",
                e.gems[0]
            );
            seen += 1;
        }
        assert!(seen > 10, "{seen}");
    }

    #[test]
    fn every_opener_in_the_store_says_how_often_to_use_it() {
        for e in &catalog().builds {
            // Skill chỉ để vào Stealth đi theo nhịp đòn Ambush (`AMBUSH` trong runeglass_pob.lua), không có nhịp riêng.
            let own = |x: &&Extra| x.role == Role::Opener && x.gives != ["Stealth"];
            for x in e.extras.iter().filter(own) {
                let p = x.pace.as_ref();
                let p = p.unwrap_or_else(|| panic!("{} {}: thiếu nhịp bấm", e.gems[0], x.id));
                assert!(p.alone.is_none() || p.every.is_none(), "{}", x.id);
            }
        }
    }

    #[test]
    fn fuel_is_rounded_for_the_store_and_optional_in_old_files() {
        let f = Fuel {
            kinds: vec![FuelKind {
                kind: "Fire".into(),
                share: 0.123456,
                sources: vec![FuelSource {
                    skill: "Living Bomb".into(),
                    every: 1.23456,
                    gain: 1.0,
                    ..Default::default()
                }],
                ..Default::default()
            }],
            without: Some(1234.56),
            ..Default::default()
        }
        .stored();
        assert_eq!((f.kinds[0].share, f.without), (0.123, Some(1235.0)));
        assert_eq!(f.kinds[0].sources[0].every, 1.2);
        let json = serde_json::to_string(&f).unwrap();
        assert_eq!(serde_json::from_str::<Fuel>(&json).unwrap(), f);
        let old: Extra = serde_json::from_str(r#"{"id":"x","role":"opener"}"#).unwrap();
        assert_eq!(old.pace, None);
    }

    #[test]
    fn directions_come_from_the_plan_or_from_the_skill() {
        let e = catalog()
            .builds
            .iter()
            .find(|e| e.plan.is_none() && e.weapon == "Bow")
            .unwrap();
        let ids = |e: &Entry| directions(e).into_iter().map(|d| d.id).collect::<Vec<_>>();
        assert!(ids(e).contains(&"bow".into()), "{:?}", ids(e));
        assert!(!ids(e).contains(&"spear".into()));
        let mut e = e.clone();
        e.plan = Some(PlanInfo {
            id: "x".into(),
            vi: "x".into(),
            en: "x".into(),
            difficulty: 1,
            directions: vec!["leech".into()],
            note: None,
        });
        assert_eq!(ids(&e), ["leech"]);
    }

    #[test]
    fn extra_pool_has_hand_cast_helpers_only() {
        let pool = extra_pool(90);
        let has = |n: &str| pool.iter().any(|id| gem_pick(id).name == n);
        assert!(has("Vulnerability") && has("Sniper's Mark") && has("Leap Slam"));
        // Đệ, aura và gem chưa phát hành không phải skill phụ bấm tay.
        assert!(!has("Skeletal Sniper") && !has("Elemental Conflux"));
        assert!(!pool.iter().any(|id| gem_pick(id).name.contains("DNT")));
    }

    #[test]
    fn a_build_that_cannot_wear_its_gear_is_flawed() {
        let mut e = catalog().builds[0].clone();
        assert_eq!(e.flaw(), None);
        e.shortage = 8.0;
        assert!(e.flaw().is_some());
        e.shortage = 0.0;
        e.kit = None;
        assert!(e.flaw().is_some());
    }

    /// Chỉ gọi Mana Tempest bằng phần Mana còn thừa, nên build đang gọi nó không thể thiếu Mana vì nó.
    #[test]
    fn no_stored_build_runs_out_of_mana_because_of_mana_tempest() {
        let storms = |e: &&Entry| {
            let storm = e.fuel.as_ref().and_then(|f| f.storm.as_ref());
            storm.is_some_and(|s| s.every.is_some())
        };
        let all: Vec<&Entry> = catalog().builds.iter().filter(storms).collect();
        assert!(!all.is_empty());
        for e in all {
            assert!(
                e.mana.is_none_or(|m| m.drink >= 1.0),
                "{} {}",
                e.class,
                e.gems[0]
            );
        }
    }

    #[test]
    fn only_a_build_paying_for_mana_tempest_may_lose_a_little_with_its_own_flask() {
        let mut e = catalog()
            .builds
            .iter()
            .find(|e| e.dps > 0.0)
            .unwrap()
            .clone();
        e.fuel = None;
        let kit = e.kit.as_mut().unwrap();
        kit.dps = e.dps * 0.995;
        assert!(e.flaw().is_some());
        e.fuel = Some(Fuel {
            storm: Some(Storm::default()),
            ..Fuel::default()
        });
        assert!(
            e.flaw().is_some(),
            "bão không đáng gọi thì DPS không theo flask"
        );
        e.fuel.as_mut().unwrap().storm.as_mut().unwrap().every = Some(5.0);
        assert_eq!(e.flaw(), None);
        e.kit.as_mut().unwrap().dps = e.dps * 0.98;
        assert!(e.flaw().is_some());
    }

    #[test]
    fn a_found_build_that_cannot_pay_even_when_drinking_is_barred() {
        let mut e = catalog().builds[0].clone();
        (e.plan, e.mana, e.life_cost) = (None, None, None);
        assert_eq!(e.barred(), None);
        let paid = |bare, drink| Some(Paid { bare, drink });
        // Phải uống flask Mana mới đủ thì vẫn nhận.
        e.mana = paid(0.3, 1.0);
        assert_eq!(e.barred(), None);
        e.mana = paid(0.3, 0.8);
        assert!(e.barred().unwrap().contains("Mana 80%"));
        (e.mana, e.life_cost) = (None, paid(0.1, 0.2));
        assert!(e.barred().unwrap().contains("Life 20%"));
        // Build của danh mục thì giữ, chỉ ghi nhãn.
        e.plan = catalog().builds.iter().find_map(|x| x.plan.clone());
        assert!(e.plan.is_some());
        assert_eq!(e.barred(), None);
        assert!(e.starved().is_some());
    }

    #[test]
    fn an_unpaid_build_stays_only_until_enough_others_replace_it() {
        let paid = |drink| Some(Paid { bare: 0.0, drink });
        let entry = |skill: &str, dps: f64, drink| {
            // Build mẫu phải đánh được boss, vì build có DPS lên boss là 0 thì `flaw` loại vì lý do khác.
            let able = catalog().builds.iter().find(|b| !b.helpless());
            let mut e = able.unwrap().clone();
            (e.plan, e.play, e.gems[0]) = (None, Play::Cheap, skill.into());
            (e.dps, e.packs, e.hit, e.mana) = (dps, 10.0, 3000.0, paid(drink));
            e
        };
        let skills = |v: &[Entry]| v.iter().map(|e| e.gems[0].clone()).collect::<Vec<_>>();
        let unpaid = [entry("yeu", 1e4, 0.5), entry("manh", 1e5, 0.5)];

        // Còn thiếu một chỗ: giữ đúng một build, bản mạnh hơn.
        let mut list = vec![entry("a", 1e5, 1.0), entry("b", 1e5, 1.0)];
        keep_unpaid(&mut list, &unpaid);
        assert_eq!(skills(&list), ["a", "b", "manh"]);

        // Đã đủ build trả nổi thì không giữ, dù build thiếu mạnh hơn.
        let mut list: Vec<Entry> = ["a", "b", "c"].map(|s| entry(s, 1e3, 1.0)).into();
        keep_unpaid(&mut list, &unpaid);
        assert_eq!(skills(&list), ["a", "b", "c"]);

        // Lối chơi khác không tính vào, và một skill không vào hai lần.
        let mut other = entry("c", 1e5, 1.0);
        other.play = Play::Boss;
        let mut list = vec![entry("a", 1e5, 1.0), entry("manh", 1e3, 1.0), other];
        keep_unpaid(&mut list, &unpaid);
        assert_eq!(skills(&list), ["a", "manh", "c", "yeu"]);

        // Hỏng vì lý do khác thì không giữ.
        let mut broken = entry("hong", 1e6, 0.5);
        broken.kit = None;
        let mut list = vec![entry("a", 1e5, 1.0)];
        keep_unpaid(&mut list, &[broken]);
        assert_eq!(skills(&list), ["a"]);
    }

    /// Chưa bật: kho hiện có build app tự tìm không trả nổi Mana hoặc Life. Việc 5 của chặng 6 dựng lại kho rồi bỏ `ignore`.
    #[test]
    #[ignore = "chờ việc 5 của chặng 6 dựng lại kho"]
    fn every_found_build_can_pay_when_drinking() {
        let bad: Vec<String> = catalog()
            .builds
            .iter()
            .filter(|e| e.plan.is_none())
            .filter_map(|e| Some(format!("{} {}: {}", e.class, e.gems[0], e.starved()?)))
            .collect();
        assert!(bad.is_empty(), "{bad:#?}");
    }

    #[test]
    fn catalog_builds_come_with_gear() {
        for e in &catalog().builds {
            let what = format!("{} {}", e.class, e.gems[0]);
            // Đủ vũ khí, 4 món giáp, 3 trang sức, đai; tay trái tuỳ vũ khí.
            assert!((9..=10).contains(&e.gear.len()), "{what} {}", e.gear.len());
            for g in &e.gear {
                assert!(
                    !g.base.is_empty() && !g.mods.is_empty(),
                    "{what} {}",
                    g.slot
                );
            }
            assert_eq!(e.flaw(), None, "{what}");
            let boots = e.gear.iter().find(|g| g.slot == "Boots").unwrap();
            assert!(boots.mods.iter().any(|m| m.contains("Movement Speed")));

            let b = open(e).unwrap();
            assert_eq!(crate::pob_request(&b).items, e.gear);
            let k = e.kit.as_ref().unwrap();
            for j in &k.jewels {
                let node: u32 = j.piece.slot["Jewel ".len()..].parse().unwrap();
                assert!(e.nodes.contains(&node), "{what} {}", j.piece.slot);
            }

            let plan = crate::to_planner(&b, "x");
            assert_eq!(plan.inventory_slots.len(), e.gear.len() + k.flasks.len());
            assert!(plan.inventory_slots[0].additional_text.contains("\n1. "));
            let amulet = plan
                .inventory_slots
                .iter()
                .find(|s| s.inventory_id == "Amulet1")
                .unwrap();
            assert_eq!(
                amulet.additional_text.contains("\nAnoint: "),
                !k.anoints.is_empty()
            );
        }
    }

    #[test]
    fn every_class_has_builds_for_every_play() {
        for c in crate::classes() {
            for play in Play::ALL {
                let mine: Vec<Entry> = cards(&c.name)
                    .into_iter()
                    .map(|c| c.entry)
                    .filter(|e| e.play == play)
                    .collect();
                assert!(mine.len() >= LEAST, "{} {play:?} {}", c.name, mine.len());
                assert!(play != Play::Clear || mine.iter().all(|e| e.packs > 0.0));
            }
        }
        // Đồ rẻ: ít dòng, không anoint.
        for e in catalog().builds.iter().filter(|e| e.play == Play::Cheap) {
            // Một dòng trên đồ có khi là hai dòng chữ của cùng một affix.
            assert!(e.gear.iter().all(|g| g.mods.len() <= 3), "{}", e.gems[0]);
            assert!(e.kit.as_ref().unwrap().anoints.is_empty());
        }
    }

    #[test]
    fn old_apps_only_see_boss_builds_in_the_file() {
        let mut clear = catalog().builds[0].clone();
        clear.play = Play::Clear;
        let c = Catalog::new("x".into(), vec![catalog().builds[0].clone(), clear]);
        let json = c.to_json().unwrap();
        let raw: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert_eq!(raw["builds"].as_array().unwrap().len(), 1);
        let back = Catalog::parse(&json).unwrap();
        assert_eq!(back.builds.len(), 2);
        assert_eq!(back.builds[1].play, Play::Clear);
    }

    #[test]
    fn plays_rank_the_same_builds_differently() {
        // DPS, bầy mỗi phút, đòn lớn nhất chịu được.
        let builds = [
            (300_000.0, 12.0, 15_000.0),
            (150_000.0, 26.0, 14_000.0),
            (90_000.0, 11.0, 60_000.0),
        ];
        let best = |p: Play| {
            (0..3)
                .max_by(|&a, &b| {
                    let v = |i: usize| p.strength(p.offence(builds[i].0, builds[i].1), builds[i].2);
                    v(a).total_cmp(&v(b))
                })
                .unwrap()
        };
        assert_eq!(best(Play::Boss), 0);
        assert_eq!(best(Play::Clear), 1);
        assert_eq!(best(Play::Tank), 2);
    }

    #[test]
    fn catalog_builds_combine_several_skills() {
        let mut several = 0;
        for e in &catalog().builds {
            let b = open(e).unwrap();
            assert_eq!(b.extras.len(), e.extras.len());
            assert!(b.extras.iter().all(|x| x.gem.id != b.main_skill.id));
            assert!(b.extras.iter().all(|x| x.supports.len() <= EXTRA_SUPPORTS));
            assert_eq!(e.clash(), None, "{} {}", e.class, b.main_skill.name);
            for x in &b.extras {
                let ids: Vec<&str> = x.supports.iter().map(|s| s.id.as_str()).collect();
                assert_eq!(crate::codex::clash_in(&ids), None, "{}", x.gem.name);
            }
            // Kẻ địch chỉ chịu một curse và một mark cùng lúc.
            for role in [Role::Curse, Role::Mark, Role::Move] {
                assert!(b.extras.iter().filter(|x| x.role == role).count() <= 1);
            }
            let plan = crate::to_planner(&b, "x");
            assert_eq!(plan.skills.len(), 1 + b.auras.len() + b.extras.len());
            several += usize::from(!b.extras.is_empty());
        }
        assert!(several * 10 >= catalog().builds.len() * 9, "{several}");
    }

    #[test]
    fn every_catalog_build_opens_complete_and_connected() {
        for e in &catalog().builds {
            let b = open(e).unwrap();
            let what = format!("{} {}", e.class, b.main_skill.name);
            // Cây liền mạch: không node nào bị rơi khi sắp lại thứ tự cộng điểm.
            assert_eq!(
                b.passives.len() + b.ascendancy_nodes.len(),
                e.nodes.len(),
                "{what}"
            );
            assert!(
                b.passives.len() <= crate::passive_points(e.level) as usize,
                "{what}"
            );
            assert!(b.ascendancy_nodes.len() <= 8, "{what}");
            assert_eq!(b.supports.len() + 1, e.gems.len(), "{what}");
            assert!(b.main_skill.name != b.main_skill.id, "{what}");
        }
    }
}
