//! Trình tạo build PoE2: từ class, ascendancy và kỹ năng chính, chọn node passive,
//! node ascendancy và support gem.
//!
//! Cách làm (giai đoạn B trong đề xuất):
//! 1. Tag của kỹ năng chính (spell, lightning, projectile…) và lối phòng thủ sinh ra bảng
//!    trọng số từ khoá; mỗi node được chấm điểm theo các dòng chỉ số của nó.
//! 2. Cây passive mọc dần từ điểm xuất phát của class: mỗi bước chọn đường ngắn nhất tới
//!    node có tỉ lệ (điểm thu được / số điểm passive phải bỏ ra) cao nhất. Thứ tự lấy node
//!    chính là thứ tự leveling.
//! 3. Support lấy từ danh sách GGG gợi ý cho kỹ năng đó (recommended_supports).
//!
//! Kết quả chỉ là gợi ý để người chơi xem hoặc gửi vào Build Planner; không tương tác với game.

pub mod archetype;
pub mod art;
pub mod codex;
pub mod data;
pub mod dest;
pub mod guidebook;
pub mod guidetree;
pub mod lab;
pub mod recall;

use data::{gems, graph, Gem, NodeKind};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet, VecDeque};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Defence {
    Armour,
    Evasion,
    EnergyShield,
    ArmourEvasion,
    ArmourEnergyShield,
    EvasionEnergyShield,
}

impl Defence {
    /// Lối phòng thủ hợp với thuộc tính gốc của class.
    pub fn for_class(attrs: [u32; 3]) -> Defence {
        let max = attrs.iter().copied().max().unwrap_or(0);
        match (attrs[0] == max, attrs[1] == max, attrs[2] == max) {
            (true, true, _) => Defence::ArmourEvasion,
            (true, _, true) => Defence::ArmourEnergyShield,
            (_, true, true) => Defence::EvasionEnergyShield,
            (true, _, _) => Defence::Armour,
            (_, true, _) => Defence::Evasion,
            _ => Defence::EnergyShield,
        }
    }

    fn keywords(self) -> &'static [&'static str] {
        match self {
            Defence::Armour => &["armour"],
            Defence::Evasion => &["evasion"],
            Defence::EnergyShield => &["energy shield"],
            Defence::ArmourEvasion => &["armour", "evasion"],
            Defence::ArmourEnergyShield => &["armour", "energy shield"],
            Defence::EvasionEnergyShield => &["evasion", "energy shield"],
        }
    }

    /// Tên kiểu phòng thủ như trong dữ liệu base item (PoB dùng làm subType).
    pub fn label(self) -> &'static str {
        match self {
            Defence::Armour => "Armour",
            Defence::Evasion => "Evasion",
            Defence::EnergyShield => "Energy Shield",
            Defence::ArmourEvasion => "Armour/Evasion",
            Defence::ArmourEnergyShield => "Armour/Energy Shield",
            Defence::EvasionEnergyShield => "Evasion/Energy Shield",
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct Request {
    pub class: String,
    pub ascendancy: String,
    /// Id gem kỹ năng chính.
    pub main_skill: String,
    /// Level mục tiêu (quyết định số điểm passive).
    pub level: u32,
    #[serde(default)]
    pub defence: Option<Defence>,
}

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum GenError {
    #[error("không có class {0}")]
    Class(String),
    #[error("không có ascendancy {0} cho class này")]
    Ascendancy(String),
    #[error("không có kỹ năng {0}")]
    Skill(String),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Alloc {
    pub hash: u32,
    pub id: String,
    pub name: String,
    pub notable: bool,
    pub stats: Vec<String>,
    /// Level gợi ý lấy node này.
    pub level: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GemPick {
    pub id: String,
    pub name: String,
    /// Mô tả ngắn (support).
    #[serde(default)]
    pub text: String,
    /// Level nhân vật sớm nhất có gem (ước lượng).
    #[serde(default)]
    pub unlock: u32,
    /// Ảnh gem (máy chủ ảnh poe2db).
    #[serde(default)]
    pub icon: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Generated {
    pub class: String,
    pub ascendancy_id: String,
    pub ascendancy: String,
    pub level: u32,
    pub defence: Defence,
    pub main_skill: GemPick,
    pub supports: Vec<GemPick>,
    pub passives: Vec<Alloc>,
    pub ascendancy_nodes: Vec<Alloc>,
    /// Từ khoá dùng để chấm điểm (để người dùng hiểu vì sao chọn node).
    pub keywords: Vec<String>,
    /// Aura/buff giữ Spirit đi kèm (chỉ build từ phòng thử).
    #[serde(default)]
    pub auras: Vec<GemPick>,
    /// Skill phụ kết hợp với skill chính (chỉ build từ phòng thử).
    #[serde(default)]
    pub extras: Vec<ExtraSkill>,
    /// Đồ rare nên tìm cho từng ô (chỉ build từ phòng thử).
    #[serde(default)]
    pub gear: Vec<lab::GearPiece>,
    /// Loại vũ khí theo tên của PoB (chỉ build từ phòng thử).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub weapon: Option<String>,
    /// Phần của skill dùng để tính DPS ("Explosion"); trống là phần PoB chọn sẵn.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub part: Option<String>,
    /// Jewel, rune, anoint, flask và charm (chỉ build từ phòng thử).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kit: Option<lab::Kit>,
}

/// Skill phụ và việc nó làm cho cả build.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExtraSkill {
    pub gem: GemPick,
    pub role: lab::Role,
    /// Điều kiện trên kẻ địch mà skill tạo ra (tên biến của PoB, ví dụ "conditionEnemyShocked").
    #[serde(default)]
    pub gives: Vec<String>,
    /// Nhịp bấm đã đo (`lab::Pace`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pace: Option<lab::Pace>,
    /// Support GGG gợi ý cho skill này; chưa đo riêng.
    pub supports: Vec<GemPick>,
}

/// Dữ liệu gửi cho Path of Building chạy ngầm (crate pobengine) để tính chỉ số.
#[derive(Debug, Clone, Serialize)]
pub struct PobRequest {
    pub class: String,
    pub ascendancy_id: String,
    pub level: u32,
    pub defence: &'static str,
    /// Hash node passive (gồm cả node ascendancy).
    pub nodes: Vec<u32>,
    /// Gem chính trước, rồi các support.
    pub gems: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub auras: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub extras: Vec<String>,
    /// Trong `extras`, skill mở đường: dùng để giữ một trạng thái cho skill chính, khác với skill di chuyển, curse, mark.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub openers: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub items: Vec<lab::GearPiece>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub weapon: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub part: Option<String>,
    /// "rare": tính với bộ đồ rare tầm trung thay vì đồ trắng.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gear: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kit: Option<lab::Kit>,
}

pub fn pob_request(b: &Generated) -> PobRequest {
    let nodes = b
        .passives
        .iter()
        .chain(&b.ascendancy_nodes)
        .map(|a| a.hash)
        .collect();
    let gems = std::iter::once(&b.main_skill)
        .chain(&b.supports)
        .map(|g| g.id.clone())
        .collect();
    PobRequest {
        class: b.class.clone(),
        ascendancy_id: b.ascendancy_id.clone(),
        level: b.level,
        defence: b.defence.label(),
        nodes,
        gems,
        auras: b.auras.iter().map(|g| g.id.clone()).collect(),
        extras: b.extras.iter().map(|x| x.gem.id.clone()).collect(),
        openers: b
            .extras
            .iter()
            .filter(|x| x.role == lab::Role::Opener)
            .map(|x| x.gem.id.clone())
            .collect(),
        items: b.gear.clone(),
        weapon: b.weapon.clone(),
        part: b.part.clone(),
        gear: b.weapon.is_some().then_some("rare"),
        kit: b.kit.clone(),
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct ClassInfo {
    pub name: String,
    pub ascendancies: Vec<String>,
    pub defence: Defence,
}

#[derive(Debug, Clone, Serialize)]
pub struct SkillInfo {
    pub id: String,
    pub name: String,
    pub tags: Vec<String>,
    /// Level nhân vật sớm nhất dùng được (ước lượng theo bậc gem).
    pub unlock: u32,
    /// Thuộc tính chính của gem trùng thuộc tính chính của class.
    pub fits_class: bool,
    /// Phần thuộc tính của gem đúng với class (0..1).
    pub fit: f64,
    pub icon: String,
}

/// Giai đoạn chơi: quyết định level mục tiêu, kỹ năng/support dùng được và mục tiêu tối ưu.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Stage {
    /// Chạy cốt truyện (Act 1 đến hết).
    Leveling,
    /// Mới vào map.
    EarlyMaps,
    /// Cuối game: farm đồ, tiền tệ.
    Endgame,
}

impl Stage {
    /// Level mục tiêu của build trong giai đoạn.
    pub fn level(self) -> u32 {
        match self {
            Stage::Leveling => 55,
            Stage::EarlyMaps => 75,
            Stage::Endgame => 92,
        }
    }

    /// Kỹ năng chính phải dùng được từ level này (cốt truyện: cần có sớm để dùng suốt các act).
    pub fn skill_cap(self) -> u32 {
        match self {
            Stage::Leveling => 26,
            Stage::EarlyMaps => 75,
            Stage::Endgame => 100,
        }
    }
}

/// Số điểm passive ước tính ở level `l`: (level - 1) cộng điểm thưởng quest (tối đa 24, đủ khi ~level 65).
pub fn passive_points(level: u32) -> u32 {
    let l = level.clamp(1, 100);
    let quest = ((l.saturating_sub(1)) * 24 / 64).min(24);
    l - 1 + quest
}

const ASCENDANCY_POINTS: usize = 8;

/// Class và ascendancy có trong dữ liệu.
pub fn classes() -> Vec<ClassInfo> {
    graph()
        .classes
        .iter()
        .map(|c| ClassInfo {
            name: c.name.clone(),
            ascendancies: c.ascendancies.iter().map(|a| a.name.clone()).collect(),
            defence: Defence::for_class(c.attributes),
        })
        .collect()
}

/// Tag không phải kỹ năng gây sát thương chính.
/// Tag cho thấy kỹ năng không tự gây sát thương chính.
const NOT_MAIN: &[&str] = &["meta", "mark", "curse", "warcry", "aura"];
/// Kỹ năng chính phải có ít nhất một tag gây sát thương.
const DAMAGE: &[&str] = &["attack", "spell", "minion"];

/// Kỹ năng chính dùng được cho class. Mọi class đều dùng được mọi gem trong PoE2,
/// nên trả về tất cả; gem có thuộc tính chính trùng class đứng trước (`fits_class`).
/// Với `stage`, chỉ giữ kỹ năng mở khoá kịp trong giai đoạn đó.
pub fn skills_for(class: &str, stage: Option<Stage>) -> Result<Vec<SkillInfo>, GenError> {
    let c = graph()
        .classes
        .iter()
        .find(|c| c.name == class)
        .ok_or_else(|| GenError::Class(class.into()))?;
    let cmax = c.attributes.iter().copied().max().unwrap_or(0);
    let cap = stage.map_or(100, Stage::skill_cap);
    let mut out: Vec<SkillInfo> = gems()
        .list
        .iter()
        .filter(|g| !g.support && g.has_tag("grants_active_skill"))
        .filter(|g| DAMAGE.iter().any(|t| g.has_tag(t)))
        .filter(|g| !NOT_MAIN.iter().any(|t| g.has_tag(t)))
        .filter(|g| g.id.contains("/SkillGem") && !g.id.contains("Unique"))
        // Theo giai đoạn: chỉ gem cắt được từ Uncut Skill Gem (bậc > 0) và mở khoá kịp.
        .filter(|g| stage.is_none() || (g.tier > 0 && g.unlock_level() <= cap))
        .map(|g| {
            let gmax = g.attributes.iter().copied().max().unwrap_or(0);
            SkillInfo {
                id: g.id.clone(),
                name: g.name.clone(),
                tags: g.tags.clone(),
                unlock: g.unlock_level(),
                icon: g.icon_url(),
                fit: lab::class_fit(c.attributes, g.attributes),
                fits_class: gmax > 0
                    && (0..3).any(|i| g.attributes[i] == gmax && c.attributes[i] == cmax),
            }
        })
        .collect();
    out.sort_by(|a, b| {
        b.fits_class
            .cmp(&a.fits_class)
            .then_with(|| a.name.cmp(&b.name))
    });
    out.dedup_by(|a, b| a.name == b.name);
    Ok(out)
}

/// Từ khoá theo tag của kỹ năng: (từ khoá trong dòng chỉ số, trọng số).
fn tag_keywords(tag: &str) -> &'static [(&'static str, f32)] {
    match tag {
        "spell" => &[("spell damage", 3.0), ("cast speed", 3.0), ("spell", 1.5)],
        "attack" => &[
            ("attack damage", 2.0),
            ("attack speed", 3.0),
            ("accuracy", 1.0),
        ],
        "melee" => &[("melee", 2.5)],
        "strike" => &[("strike", 1.5)],
        "slam" => &[("slam", 2.0), ("stun", 1.0)],
        "projectile" => &[("projectile", 2.0)],
        "area" => &[("area", 1.5)],
        "lightning" => &[
            ("lightning", 3.0),
            ("shock", 2.0),
            ("elemental damage", 2.0),
        ],
        "cold" => &[
            ("cold", 3.0),
            ("freeze", 1.5),
            ("chill", 1.0),
            ("elemental damage", 2.0),
        ],
        "fire" => &[("fire", 3.0), ("ignite", 2.0), ("elemental damage", 2.0)],
        "chaos" => &[("chaos", 3.0), ("poison", 1.5), ("wither", 1.5)],
        "physical" => &[("physical", 2.5), ("bleed", 1.0)],
        "minion" => &[("minion", 4.0), ("allies", 1.0)],
        "duration" => &[("duration", 1.0)],
        "grenade" => &[("grenade", 3.0)],
        "totem" => &[("totem", 3.0)],
        "chaining" => &[("chain", 1.5)],
        "critical" => &[("critical", 2.0)],
        _ => &[],
    }
}

/// Từ khoá luôn có giá trị.
const BASE: &[(&str, f32)] = &[
    ("critical", 1.5),
    ("maximum life", 2.0),
    ("resistance", 1.0),
    ("life recovery", 0.8),
    ("stun threshold", 0.8),
];

/// Từ khoá phạt: dòng nào chứa chúng không có ích cho lối chơi đã chọn.
fn avoid(main: &Gem) -> Vec<&'static str> {
    let mut v = Vec::new();
    if !main.has_tag("minion") {
        v.extend(["minion", "companion"]);
    }
    if main.has_tag("spell") {
        v.extend([
            "attack",
            "melee",
            "bow",
            "crossbow",
            "quarterstaff",
            "mace",
            "sword",
            "axe",
            "spear",
            "flail",
            "dual wield",
            "shield",
        ]);
    } else if main.has_tag("attack") {
        v.extend(["spell", "cast speed"]);
    }
    if !main.has_tag("totem") {
        v.push("totem");
    }
    v
}

/// Dòng chỉ số gắn với một loại vũ khí cụ thể: không cộng điểm cho build đánh thường,
/// vì trình tạo chưa biết người chơi dùng vũ khí gì (tránh lấy cả node 1 tay lẫn 2 tay).
const WEAPON_SPECIFIC: &[&str] = &[
    "one handed",
    "two handed",
    "dual wield",
    "bow",
    "crossbow",
    "quarterstaff",
    "mace",
    "sword",
    "axe",
    "spear",
    "flail",
    "dagger",
    "claw",
    "wand",
    "staff",
    "sceptre",
    "shield",
    "unarmed",
];

struct Scorer {
    weights: Vec<(String, f32)>,
    avoid: Vec<&'static str>,
}

impl Scorer {
    fn new(main: &Gem, defence: Defence) -> Scorer {
        let mut w: HashMap<String, f32> = HashMap::new();
        let mut put = |k: &str, v: f32| {
            let e = w.entry(k.to_string()).or_insert(0.0);
            *e = e.max(v);
        };
        for (k, v) in BASE {
            put(k, *v);
        }
        for t in &main.tags {
            for (k, v) in tag_keywords(t) {
                put(k, *v);
            }
        }
        for k in defence.keywords() {
            put(k, 2.0);
        }
        if defence.keywords().contains(&"energy shield") {
            put("mana", 1.0);
        }
        let mut weights: Vec<(String, f32)> = w.into_iter().collect();
        weights.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
        Scorer {
            weights,
            avoid: avoid(main),
        }
    }

    fn score(&self, n: &data::Node, stats: &[String]) -> f32 {
        let mut s = 0.0;
        for line in stats {
            let l = line.to_lowercase();
            if self.avoid.iter().any(|a| l.contains(a)) {
                s -= 1.0;
                continue;
            }
            if WEAPON_SPECIFIC.iter().any(|a| l.contains(a)) {
                continue;
            }
            s += self
                .weights
                .iter()
                .filter(|(k, _)| l.contains(k.as_str()))
                .map(|(_, w)| *w)
                .fold(0.0, f32::max);
        }
        match n.kind {
            NodeKind::Attribute => s.max(0.5),
            NodeKind::Notable => s * 1.3,
            _ => s,
        }
    }
}

/// Mọc cây từ `alloc` trong giới hạn `budget` điểm, chỉ qua node `allowed`.
/// Trả về thứ tự node được lấy.
fn grow(
    alloc: &mut HashSet<usize>,
    budget: usize,
    score: &[f32],
    allowed: impl Fn(usize) -> bool,
    take_zero: bool,
) -> Vec<usize> {
    let g = graph();
    let mut order = Vec::new();
    let mut left = budget;
    while left > 0 {
        // BFS nhiều nguồn từ cây hiện tại; gain = tổng điểm dọc đường.
        let mut dist: HashMap<usize, usize> = alloc.iter().map(|&a| (a, 0)).collect();
        let mut gain: HashMap<usize, f32> = alloc.iter().map(|&a| (a, 0.0)).collect();
        let mut parent: HashMap<usize, usize> = HashMap::new();
        let mut q: VecDeque<usize> = {
            let mut v: Vec<usize> = alloc.iter().copied().collect();
            v.sort_unstable();
            v.into()
        };
        while let Some(u) = q.pop_front() {
            for &w in &g.adj[u] {
                if dist.contains_key(&w) || !allowed(w) || g.locked(w, alloc) {
                    continue;
                }
                let s = score[w];
                dist.insert(w, dist[&u] + 1);
                gain.insert(w, gain[&u] + if s >= 0.0 { s } else { s * 2.0 });
                parent.insert(w, u);
                q.push_back(w);
            }
        }
        let mut best: Option<(f32, usize)> = None;
        let mut cands: Vec<(&usize, &usize)> = dist.iter().collect();
        cands.sort_unstable();
        for (&w, &d) in cands {
            if d == 0 || d > left {
                continue;
            }
            let r = gain[&w] / d as f32;
            if best.is_none_or(|(br, _)| r > br) {
                best = Some((r, w));
            }
        }
        let Some((r, mut w)) = best else { break };
        if r < 0.0 || (r == 0.0 && !take_zero) {
            break;
        }
        let mut path = Vec::new();
        while !alloc.contains(&w) {
            path.push(w);
            w = parent[&w];
        }
        for p in path.into_iter().rev() {
            alloc.insert(p);
            order.push(p);
        }
        left = budget - order.len();
    }
    order
}

fn pick(g: &Gem) -> GemPick {
    GemPick {
        id: g.id.clone(),
        name: g.name.clone(),
        text: g.text.clone(),
        unlock: g.unlock_level(),
        icon: g.icon_url(),
    }
}

/// Gem theo id game; gem chưa có trong dữ liệu thì tạm lấy tên từ id.
fn gem_pick(id: &str) -> GemPick {
    match gems().get(id) {
        Some(g) => pick(g),
        None => GemPick {
            id: id.to_string(),
            name: id
                .rsplit('/')
                .next()
                .unwrap_or(id)
                .trim_start_matches("SupportGem")
                .to_string(),
            text: String::new(),
            unlock: 0,
            icon: String::new(),
        },
    }
}

/// Tên support bỏ số La Mã ở cuối, và bậc đó: game ghi bậc bằng số này ("Rage III"), như `FAMILY.same_gem` trong runeglass_pob.lua.
/// Không đọc bậc từ mã gem: Projectile Acceleration, Phasing và Ballistics có mã nối tiếp nhau mà là ba viên khác hẳn.
fn tier(name: &str) -> (&str, u8) {
    [("I", 1), ("II", 2), ("III", 3), ("IV", 4), ("V", 5)]
        .iter()
        .find_map(|(end, n)| Some((name.strip_suffix(end)?.strip_suffix(' ')?, *n)))
        .unwrap_or((name, 1))
}

/// Cùng tên và cùng nhóm: chỉ là các bậc của một viên. Viên chưa biết nhóm thì chỉ là bậc của chính nó.
fn line(g: &Gem) -> (&str, &'static [String], &str) {
    let groups = codex::families(&g.id);
    let own = if groups.is_empty() { g.id.as_str() } else { "" };
    (tier(&g.name).0, groups, own)
}

/// Tối đa 5 support: theo thứ tự GGG gợi ý, mỗi support lấy bậc cao nhất có trong danh sách
/// và đã có ở level `level`, bỏ viên cùng nhóm với viên đứng trước.
fn supports(main: &Gem, level: u32) -> Vec<GemPick> {
    let all = gems();
    let mut best: Vec<&Gem> = Vec::new();
    for id in &main.recommended {
        let Some(s) = all.get(id) else { continue };
        if !s.support || s.lineage || s.unlock_level() > level {
            continue;
        }
        match best.iter_mut().find(|g| line(g) == line(s)) {
            Some(g) if tier(&s.name).1 > tier(&g.name).1 => *g = s,
            Some(_) => {}
            None => best.push(s),
        }
    }
    let mut picked: Vec<&Gem> = Vec::new();
    for s in best {
        if picked.len() < 5 && !picked.iter().any(|p| codex::clash(&p.id, &s.id)) {
            picked.push(s);
        }
    }
    picked.into_iter().map(pick).collect()
}

fn alloc_list(
    order: &[usize],
    swaps: &HashMap<u32, &data::Swap>,
    level_of: impl Fn(usize) -> u32,
) -> Vec<Alloc> {
    let g = graph();
    order
        .iter()
        .enumerate()
        .map(|(k, &i)| {
            let n = &g.nodes[i];
            let (name, stats) = swaps
                .get(&n.h)
                .map_or((&n.name, &n.stats), |s| (&s.name, &s.stats));
            Alloc {
                hash: n.h,
                // Id gốc: file .build và PoB tra theo node, không theo biến thể của class.
                id: n.id.clone(),
                name: name.clone(),
                notable: matches!(n.kind, NodeKind::Notable | NodeKind::Keystone),
                stats: stats.clone(),
                level: level_of(k),
            }
        })
        .collect()
}

/// Điểm passive thứ k (0-based) trong n điểm: có ở khoảng level (k+1) * level / n.
fn main_level(k: usize, n: usize, level: u32) -> u32 {
    (((k + 1) * level as usize).div_ceil(n.max(1)) as u32).clamp(2, level)
}

/// Trial ascendancy trong PoE2: 2 điểm mỗi lần, khoảng level 30 / 45 / 60 / 75.
fn asc_level(k: usize) -> u32 {
    [30, 45, 60, 75][(k / 2).min(3)]
}

/// Số điểm Ascendancy đã có ở `level`.
pub fn ascendancy_points(level: u32) -> usize {
    (0..ASCENDANCY_POINTS)
        .filter(|&k| asc_level(k) <= level)
        .count()
}

pub fn generate(req: &Request) -> Result<Generated, GenError> {
    let g = graph();
    let class = g
        .classes
        .iter()
        .find(|c| c.name == req.class)
        .ok_or_else(|| GenError::Class(req.class.clone()))?;
    let asc = class
        .ascendancies
        .iter()
        .find(|a| a.name == req.ascendancy || a.id == req.ascendancy)
        .ok_or_else(|| GenError::Ascendancy(req.ascendancy.clone()))?;
    let main = gems()
        .get(&req.main_skill)
        .filter(|m| !m.support)
        .ok_or_else(|| GenError::Skill(req.main_skill.clone()))?;
    let defence = req.defence.unwrap_or(Defence::for_class(class.attributes));
    let scorer = Scorer::new(main, defence);
    let swaps = g.swaps(&class.name, &asc.id);
    let score: Vec<f32> = g
        .nodes
        .iter()
        .map(|n| match n.kind {
            // Keystone đổi lối chơi rất mạnh, jewel cần đồ: không tự chọn.
            NodeKind::Keystone | NodeKind::Jewel | NodeKind::ClassStart | NodeKind::AscStart => 0.0,
            _ => scorer.score(n, swaps.get(&n.h).map_or(&n.stats, |s| &s.stats)),
        })
        .collect();

    let level = req.level.clamp(2, 100);
    let budget = passive_points(level) as usize;
    let start = g.index[&class.start];
    let mut alloc = HashSet::from([start]);
    let main_order = grow(
        &mut alloc,
        budget,
        &score,
        |i| {
            let n = &g.nodes[i];
            n.asc.is_none()
                && !matches!(
                    n.kind,
                    NodeKind::ClassStart | NodeKind::Keystone | NodeKind::Jewel
                )
        },
        true,
    );
    let n_main = main_order.len().max(1);
    let passives = alloc_list(&main_order, &swaps, |k| main_level(k, n_main, level));

    let astart = g.index[&asc.start];
    let mut aalloc = HashSet::from([astart]);
    let asc_order = grow(
        &mut aalloc,
        ASCENDANCY_POINTS,
        &score
            .iter()
            .enumerate()
            .map(|(i, s)| match g.nodes[i].kind {
                NodeKind::Notable => s.max(1.0) + 2.0,
                _ => *s,
            })
            .collect::<Vec<_>>(),
        |i| g.nodes[i].asc.as_deref() == Some(asc.id.as_str()),
        true,
    );
    let ascendancy_nodes = alloc_list(&asc_order, &swaps, asc_level);

    Ok(Generated {
        class: class.name.clone(),
        ascendancy_id: asc.id.clone(),
        ascendancy: asc.name.clone(),
        level,
        defence,
        main_skill: pick(main),
        supports: supports(main, level),
        passives,
        ascendancy_nodes,
        keywords: scorer
            .weights
            .iter()
            .filter(|(_, w)| *w >= 2.0)
            .map(|(k, _)| k.clone())
            .collect(),
        auras: Vec::new(),
        extras: Vec::new(),
        gear: Vec::new(),
        weapon: None,
        part: None,
        kit: None,
    })
}

/// Support có thể thử khi tối ưu bằng PoB: không lineage, mỗi viên chỉ lấy bậc cao nhất. Support cùng nhóm vẫn ở
/// đây để chọn viên tốt nhất; nơi ghép mới chặn, xem `codex::clash`. PoB tự lọc những gem không hợp với kỹ năng chính.
pub fn support_pool(level: u32) -> Vec<String> {
    let mut best: HashMap<(&str, &[String], &str), &Gem> = HashMap::new();
    for g in &gems().list {
        if !g.support || g.lineage || g.unlock_level() > level {
            continue;
        }
        let e = best.entry(line(g)).or_insert(g);
        if tier(&g.name).1 > tier(&e.name).1 {
            *e = g;
        }
    }
    let mut ids: Vec<String> = best.into_values().map(|g| g.id.clone()).collect();
    ids.sort();
    ids
}

/// Ảnh của các gem theo id game (gem không có ảnh thì bỏ qua).
pub fn gem_icons(ids: &[String]) -> HashMap<String, String> {
    ids.iter()
        .filter_map(|id| {
            let url = gems().get(id)?.icon_url();
            (!url.is_empty()).then(|| (id.clone(), url))
        })
        .collect()
}

/// Thứ tự cộng điểm liền mạch từ `start` qua các node đã chọn; ưu tiên `prio` nhỏ trước.
fn connected_order(
    start: usize,
    chosen: &HashSet<usize>,
    prio: impl Fn(usize) -> usize,
) -> Vec<usize> {
    use std::cmp::Reverse;
    use std::collections::BinaryHeap;
    let g = graph();
    let mut inside = HashSet::from([start]);
    let mut order = Vec::new();
    let mut heap = BinaryHeap::new();
    let push =
        |heap: &mut BinaryHeap<Reverse<(usize, usize)>>, u: usize, inside: &HashSet<usize>| {
            for &w in &g.adj[u] {
                if chosen.contains(&w) && !inside.contains(&w) {
                    heap.push(Reverse((prio(w), w)));
                }
            }
        };
    push(&mut heap, start, &inside);
    while let Some(Reverse((_, u))) = heap.pop() {
        if !inside.insert(u) {
            continue;
        }
        order.push(u);
        push(&mut heap, u, &inside);
    }
    order
}

/// Áp kết quả tối ưu của PoB (hash node + id gem) vào build: giữ thứ tự cũ cho node còn giữ,
/// node mới xếp sau; thứ tự luôn liền mạch để Build Planner hiện đúng theo level.
pub fn apply_optimized(base: &Generated, nodes: &[u32], gem_ids: &[String]) -> Generated {
    let g = graph();
    let chosen: HashSet<usize> = nodes
        .iter()
        .filter_map(|h| g.index.get(h).copied())
        .collect();
    let rank_of = |list: &[Alloc]| -> HashMap<usize, usize> {
        list.iter()
            .enumerate()
            .filter_map(|(k, a)| g.index.get(&a.hash).map(|&i| (i, k)))
            .collect()
    };
    let old_main = rank_of(&base.passives);
    let old_asc = rank_of(&base.ascendancy_nodes);
    let class = g.classes.iter().find(|c| c.name == base.class);
    let asc = class.and_then(|c| c.ascendancies.iter().find(|a| a.id == base.ascendancy_id));
    let swaps = g.swaps(&base.class, &base.ascendancy_id);
    let mut out = base.clone();
    if let (Some(class), Some(asc)) = (class, asc) {
        let (main_set, asc_set): (HashSet<usize>, HashSet<usize>) =
            chosen.iter().partition(|&&i| g.nodes[i].asc.is_none());
        let order = connected_order(g.index[&class.start], &main_set, |i| {
            old_main.get(&i).copied().unwrap_or(usize::MAX / 2 + i)
        });
        let n = order.len();
        out.passives = alloc_list(&order, &swaps, |k| main_level(k, n, base.level));
        let aorder = connected_order(g.index[&asc.start], &asc_set, |i| {
            old_asc.get(&i).copied().unwrap_or(usize::MAX / 2 + i)
        });
        out.ascendancy_nodes = alloc_list(&aorder, &swaps, asc_level);
    }
    let picks: Vec<GemPick> = gem_ids.iter().map(|id| gem_pick(id)).collect();
    if let Some((main, rest)) = picks.split_first() {
        if main.id == base.main_skill.id {
            out.supports = rest.to_vec();
        }
    }
    out
}

/// Chuyển build đã tạo thành file Build Planner (PoE2).
pub fn to_planner(b: &Generated, name: &str) -> runeglass_pob::planner::PlannerBuild {
    use runeglass_pob::planner::{
        inventory_slot, InventorySlot, Passive, PlannerBuild, Skill, Support,
    };
    let passive = |a: &Alloc| Passive::Full {
        id: a.id.clone(),
        weapon_set: 0,
        additional_text: None,
        level_interval: Some([a.level, 100]),
    };
    let mut passives: Vec<Passive> = b.passives.iter().map(passive).collect();
    passives.extend(b.ascendancy_nodes.iter().map(passive));
    let def = b.defence.label();
    let slot = |id: &'static str, text: String| InventorySlot {
        inventory_id: id,
        slot_x: 0,
        unique_name: None,
        additional_text: text,
    };
    // Build phòng thử biết rõ từng món: ghi base và các dòng cần tìm, quan trọng nhất trước.
    let kit = b.kit.as_ref();
    let flasks = kit.into_iter().flat_map(|k| &k.flasks).map(|f| &f.piece);
    let gear: Vec<InventorySlot> = b
        .gear
        .iter()
        .chain(flasks)
        .filter_map(|g| {
            let (inventory_id, slot_x) = inventory_slot(&g.slot)?;
            let mut text = g.base.clone();
            for (i, m) in g.mods.iter().enumerate() {
                text.push_str(&format!("\n{}. {m}", i + 1));
            }
            for r in kit
                .into_iter()
                .flat_map(|k| &k.runes)
                .filter(|r| r.slot == g.slot)
            {
                text.push_str(&format!("\nRune: {}", r.runes.join(", ")));
            }
            if let Some(a) = kit
                .and_then(|k| k.anoints.first())
                .filter(|_| g.slot == "Amulet")
            {
                text.push_str(&format!("\nAnoint: {} ({})", a.name, a.emotions.join(", ")));
            }
            Some(InventorySlot {
                inventory_id,
                slot_x,
                unique_name: None,
                additional_text: text,
            })
        })
        .collect();
    let dmg = b
        .keywords
        .iter()
        .take(3)
        .cloned()
        .collect::<Vec<_>>()
        .join(", ");
    PlannerBuild {
        name: name.to_string(),
        author: "Runeglass".into(),
        description: format!(
            "{} {} · {} · Level {}\nTạo tự động bởi Runeglass (gợi ý, nên kiểm tra lại trong Path of Building).",
            b.ascendancy, b.main_skill.name, def, b.level
        ),
        ascendancy: Some(b.ascendancy_id.clone()),
        passives,
        skills: std::iter::once(Skill {
            id: b.main_skill.id.clone(),
            additional_text: Some("Main skill".into()),
            support_skills: b
                .supports
                .iter()
                .map(|s| Support::Id(s.id.clone()))
                .collect(),
        })
        .chain(b.auras.iter().map(|a| Skill {
            id: a.id.clone(),
            additional_text: Some("Spirit".into()),
            support_skills: Vec::new(),
        }))
        .chain(b.extras.iter().map(|x| {
            Skill {
                id: x.gem.id.clone(),
                additional_text: Some(x.role.label().into()),
                support_skills: x
                    .supports
                    .iter()
                    .map(|s| Support::Id(s.id.clone()))
                    .collect(),
            }
        }))
        .collect(),
        inventory_slots: if !gear.is_empty() { gear } else { vec![
            slot(
                "Weapon1",
                match &b.weapon {
                    Some(w) => format!("{w}: {dmg}"),
                    None => format!("Weapon for {}: {dmg}", b.main_skill.name),
                },
            ),
            slot("Helm1", format!("{def}, Life, Resistances")),
            slot("BodyArmour1", format!("{def}, Life, Resistances")),
            slot("Gloves1", format!("{def}, Life, Resistances")),
            slot("Boots1", format!("Movement Speed, {def}, Life, Resistances")),
            slot("Belt1", "Life, Resistances".into()),
            slot("Amulet1", format!("Life, {dmg}")),
            slot("Ring1", "Life, Resistances".into()),
            slot("Ring2", "Life, Resistances".into()),
        ] },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ascendancy_points_follow_the_trials() {
        assert_eq!(
            [20, 30, 50, 74, 75, 100].map(ascendancy_points),
            [0, 2, 4, 6, 8, 8]
        );
    }

    #[test]
    fn data_loads() {
        assert!(graph().nodes.len() > 4000);
        assert!(graph().classes.iter().any(|c| c.name == "Sorceress"));
        assert!(gems().get("Metadata/Items/Gems/SkillGemSpark").is_some());
        let icons = gem_icons(&["Metadata/Items/Gems/SkillGemSpark".into(), "nope".into()]);
        assert_eq!(
            icons["Metadata/Items/Gems/SkillGemSpark"],
            "https://cdn.poe2db.tw/image/Art/2DArt/SkillIcons/SorceressSpark.webp"
        );
        assert_eq!(icons.len(), 1);
    }

    #[test]
    fn points() {
        assert_eq!(passive_points(1), 0);
        assert_eq!(passive_points(65), 64 + 24);
        assert_eq!(passive_points(100), 99 + 24);
    }

    #[test]
    fn spark_stormweaver() {
        let b = generate(&Request {
            class: "Sorceress".into(),
            ascendancy: "Stormweaver".into(),
            main_skill: "Metadata/Items/Gems/SkillGemSpark".into(),
            level: 90,
            defence: None,
        })
        .unwrap();
        assert_eq!(b.defence, Defence::EnergyShield);
        assert_eq!(b.ascendancy_id, "Sorceress1");
        assert!(b.passives.len() <= passive_points(90) as usize);
        assert!(b.passives.len() > 90);
        // Cây phải liền mạch: mỗi node mới kề một node đã lấy trước đó (hoặc điểm xuất phát).
        let g = graph();
        let sorc = g.classes.iter().find(|c| c.name == "Sorceress").unwrap();
        let mut have: HashSet<u32> = HashSet::from([sorc.start]);
        let by_id: HashMap<&str, &data::Node> =
            g.nodes.iter().map(|n| (n.id.as_str(), n)).collect();
        for a in &b.passives {
            let n = by_id[a.id.as_str()];
            assert!(
                n.adj.iter().any(|h| have.contains(h)),
                "{} không nối với cây",
                n.name
            );
            have.insert(n.h);
        }
        // Spell lightning: nhiều notable nói về spell/lightning/energy shield, không có notable attack.
        let notables: Vec<&Alloc> = b.passives.iter().filter(|a| a.notable).collect();
        let relevant = notables
            .iter()
            .filter(|a| {
                let t = a.stats.join(" ").to_lowercase();
                [
                    "spell",
                    "lightning",
                    "energy shield",
                    "cast speed",
                    "critical",
                ]
                .iter()
                .any(|k| t.contains(k))
            })
            .count();
        assert!(
            relevant * 3 >= notables.len() * 2,
            "{relevant}/{}",
            notables.len()
        );
        // Level tăng dần, không vượt level mục tiêu.
        assert!(b.passives.windows(2).all(|w| w[0].level <= w[1].level));
        assert!(b.passives.iter().all(|a| a.level <= 90));
        assert_eq!(b.ascendancy_nodes.len(), ASCENDANCY_POINTS);
        assert!(!b.supports.is_empty() && b.supports.len() <= 5);
        assert_eq!(clash_in(&b.supports), None);

        let p = to_planner(&b, "Spark");
        let json = serde_json::to_value(&p).unwrap();
        assert_eq!(json["ascendancy"], "Sorceress1");
        assert_eq!(json["skills"][0]["id"], "Metadata/Items/Gems/SkillGemSpark");
        assert_eq!(json["passives"][0]["level_interval"][1], 100);
    }

    #[test]
    fn skills_match_class_attributes() {
        let s = skills_for("Sorceress", None).unwrap();
        let fit = |l: &[SkillInfo], n: &str| l.iter().find(|x| x.name == n).map(|x| x.fits_class);
        assert_eq!(fit(&s, "Spark"), Some(true));
        assert_eq!(fit(&s, "Boneshatter"), Some(false));
        // Kỹ năng hợp class đứng trước.
        let first_off = s.iter().position(|x| !x.fits_class).unwrap();
        assert!(s[first_off..].iter().all(|x| !x.fits_class));
        // Herald và kỹ năng không thuộc tính vẫn chọn được.
        assert!(s.iter().any(|x| x.name == "Herald of Chayula"));
        let w = skills_for("Warrior", None).unwrap();
        assert_eq!(fit(&w, "Boneshatter"), Some(true));
        assert!(skills_for("Nope", None).is_err());
    }

    #[test]
    fn stages_limit_skills_and_supports() {
        let all = skills_for("Sorceress", None).unwrap();
        let lv = skills_for("Sorceress", Some(Stage::Leveling)).unwrap();
        assert!(lv.len() < all.len());
        assert!(lv.iter().all(|x| x.unlock <= Stage::Leveling.skill_cap()));
        assert!(!lv.iter().any(|x| x.name == "Herald of Chayula"));
        assert!(lv.iter().any(|x| x.name == "Spark"));
        let spark = gems().get("Metadata/Items/Gems/SkillGemSpark").unwrap();
        assert!(supports(spark, 10)
            .iter()
            .all(|p| gems().get(&p.id).unwrap().unlock_level() <= 10));
        assert!(!supports(spark, 92).is_empty());
    }

    #[test]
    fn every_class_generates() {
        for c in classes() {
            let skill = skills_for(&c.name, None).unwrap();
            let first = skill.first().expect("class không có kỹ năng");
            for a in &c.ascendancies {
                let b = generate(&Request {
                    class: c.name.clone(),
                    ascendancy: a.clone(),
                    main_skill: first.id.clone(),
                    level: 80,
                    defence: None,
                })
                .unwrap();
                assert!(b.passives.len() > 60, "{} {}", c.name, a);
            }
        }
    }

    #[test]
    fn apply_optimized_keeps_tree_connected() {
        let b = generate(&Request {
            class: "Sorceress".into(),
            ascendancy: "Stormweaver".into(),
            main_skill: "Metadata/Items/Gems/SkillGemSpark".into(),
            level: 90,
            defence: None,
        })
        .unwrap();
        let req = pob_request(&b);
        // Giữ nguyên: thứ tự và level không đổi.
        let same = apply_optimized(&b, &req.nodes, &req.gems);
        let ids = |l: &[Alloc]| l.iter().map(|a| a.hash).collect::<Vec<_>>();
        assert_eq!(ids(&same.passives), ids(&b.passives));
        assert_eq!(ids(&same.ascendancy_nodes), ids(&b.ascendancy_nodes));
        assert_eq!(same.supports.len(), b.supports.len());
        // Bỏ node cuối, thêm một node kề cây: node mới nằm sau, cây vẫn liền mạch.
        let g = graph();
        let mut nodes = req.nodes.clone();
        let last = b.passives.last().unwrap().hash;
        nodes.retain(|&h| h != last);
        let have: HashSet<u32> = nodes.iter().copied().collect();
        let extra = b.passives[..b.passives.len() - 1]
            .iter()
            .flat_map(|a| g.nodes[g.index[&a.hash]].adj.clone())
            .find(|h| {
                !have.contains(h)
                    && *h != last
                    && g.nodes[g.index[h]].asc.is_none()
                    && !matches!(g.nodes[g.index[h]].kind, NodeKind::ClassStart)
            })
            .unwrap();
        nodes.push(extra);
        let gems = vec![
            b.main_skill.id.clone(),
            "Metadata/Items/Gems/SupportGemX".into(),
        ];
        let o = apply_optimized(&b, &nodes, &gems);
        assert_eq!(o.passives.len(), b.passives.len());
        assert_eq!(o.passives.last().unwrap().hash, extra);
        assert_eq!(o.supports.len(), 1);
        let start = g
            .classes
            .iter()
            .find(|c| c.name == "Sorceress")
            .unwrap()
            .start;
        let mut seen = HashSet::from([start]);
        for a in &o.passives {
            assert!(g.nodes[g.index[&a.hash]]
                .adj
                .iter()
                .any(|h| seen.contains(h)));
            seen.insert(a.hash);
        }
        assert!(support_pool(100).len() > 50);
        assert!(support_pool(20).len() < support_pool(100).len());
    }

    fn clash_in(list: &[GemPick]) -> Option<(&str, &str)> {
        let ids: Vec<&str> = list.iter().map(|g| g.id.as_str()).collect();
        codex::clash_in(&ids)
    }

    fn support(name: &str) -> &'static str {
        let s = codex::supports().iter().find(|s| s.name == name);
        &s.unwrap_or_else(|| panic!("không có support {name}")).id
    }

    #[test]
    fn supports_clash_by_their_real_groups() {
        let clash = |a, b| codex::clash(support(a), support(b));
        assert!(clash("Rage I", "Rage III"));
        assert!(clash("Rage I", "Bloodthirst"));
        assert!(clash("Magnified Area II", "Expanse"));
        // Thuộc hai nhóm: chặn cả hai phía, mà hai phía vẫn đi chung được với nhau.
        assert!(clash("Vorana's Siege", "Magnified Area I"));
        assert!(clash("Vorana's Siege", "Concentrated Area"));
        assert!(!clash("Magnified Area I", "Concentrated Area"));
        // Mã gần giống nhau mà khác nhóm.
        assert!(!clash("Eternal Flame II", "Inferno"));
        // Chưa biết nhóm không có nghĩa là cùng nhóm với nhau.
        let unknown: Vec<&str> = codex::supports()
            .iter()
            .filter(|s| s.family.is_empty())
            .map(|s| s.name.as_str())
            .collect();
        for a in &unknown {
            assert!(unknown.iter().all(|b| clash(a, b) == (a == b)), "{a}");
        }
    }

    #[test]
    fn suggested_supports_never_share_a_group() {
        let mut wrong = Vec::new();
        for g in gems().list.iter().filter(|g| !g.support) {
            for level in [10, 25, 45, 60, 90] {
                if let Some(c) = clash_in(&supports(g, level)) {
                    wrong.push(format!("{} level {level}: {c:?}", g.name));
                }
            }
        }
        assert!(wrong.is_empty(), "{} chỗ: {wrong:#?}", wrong.len());
    }

    /// Danh sách để thử bỏ bậc thấp, nhưng không để support khác nhóm che mất nhau.
    #[test]
    fn support_pool_keeps_every_group() {
        let pool = support_pool(100);
        let has = |n| pool.iter().any(|id| id == support(n));
        assert!(has("Rage III") && !has("Rage II") && !has("Rage I"));
        assert!(has("Bloodthirst") && has("Magnified Area II") && has("Expanse"));
        assert!(has("Eternal Flame II") && has("Inferno"));
        // Mã nối tiếp nhau mà khác tên thì là viên khác, không phải bậc cao hơn.
        for n in [
            "Phasing",
            "Ballistics",
            "Projectile Acceleration",
            "Inexorable Critical",
            "Avowed Inexorable Critical",
            "Brutality II",
            "Pure Brutality",
        ] {
            assert!(has(n), "{n}");
        }
        assert!(has("Bleed IV") && !has("Bleed III") && !has("Bleed I"));
        // Bậc III thuộc thêm một nhóm, nên có skill chỉ gắn được bậc II.
        assert!(has("Alignment III") && has("Alignment II"));
    }
}
