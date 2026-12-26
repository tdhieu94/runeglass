//! Loot filter riêng của Runeglass cho PoE2, dựng từ đầu, không dựa vào filter nào khác.
//!
//! - Một file dùng cho cả hành trình: mỗi luật kèm `AreaLevel`, nên qua giai đoạn mới thì game tự áp luật mới.
//! - Currency, gem, rune xếp bậc theo giá Currency Exchange của GGG; unique theo giá tham khảo nếu có.
//! - Base trang bị lấy từ `data/poe2_loot.json` (tools/datapack/loot.py), cập nhật theo bản vá.
//! - Chỉ ẩn thứ đã biết chắc là rẻ: giá ít giao dịch, base hiếm, base cuối game đều không ẩn. Món mới mà dữ liệu chưa có luôn được hiện, nên filter cũ không làm mất đồ.
//!
//! Game báo lỗi cả file nếu gặp tên lớp đồ hay base không tồn tại, vì vậy mọi tên đều lấy từ dữ liệu
//! game hoặc từ giao dịch thật; tên viết tay chỉ có ở `OTHER` và `UNCUT`.

use crate::filter::{divine_in_primary, quote_list, Stage};
use crate::PriceTable;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

pub const FILE_NAME: &str = "Runeglass.filter";
const BUNDLED: &str = include_str!("../data/poe2_loot.json");

#[derive(Debug, Clone, Deserialize)]
pub struct LootData {
    pub version: String,
    gear: BTreeMap<String, Vec<Base>>,
    flasks: BTreeMap<String, Vec<Base>>,
    special: BTreeSet<String>,
    /// Base từ boss, league, sự kiện: trắng hay magic cũng có thể quý.
    rare_bases: BTreeSet<String>,
    /// Base trắng để dùng Orb of Chance.
    chance: BTreeSet<String>,
    /// Orb chính: luôn hiện rõ ở mọi giai đoạn, mọi độ gắt, dù giá một món thấp.
    basics: BTreeSet<String>,
    leveling: BTreeSet<String>,
    precious: BTreeSet<String>,
}

/// (tên, level bắt đầu rơi, dòng phòng thủ).
#[derive(Debug, Clone, Deserialize)]
struct Base(String, u32, String);

impl LootData {
    /// Dữ liệu tải về nếu đọc được, không thì bản nhúng.
    pub fn load(downloaded: Option<&str>) -> LootData {
        downloaded
            .and_then(|s| serde_json::from_str(s).ok())
            .unwrap_or_else(|| serde_json::from_str(BUNDLED).expect("poe2_loot.json hỏng"))
    }
}

/// Độ gắt của một giai đoạn: càng gắt càng ẩn nhiều.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Strictness {
    Relaxed,
    Normal,
    Strict,
}
use Strictness::*;

/// Độ gắt theo thứ tự `Stage::ALL`.
pub type Levels = [Strictness; 4];

/// Lớp đồ khác trang bị, dùng khi món chưa có giá. Tên theo item_classes.json của game.
/// Không ai đổi trong giờ đó thường là vì hiếm, nên phải hiện rõ.
const SCARCE: &[&str] = &[
    "Stackable Currency",
    "Augment",
    "Omen",
    "Map Fragments",
    "Incubators",
    "Wombgifts",
];
const GEMS: &[&str] = &["Skill Gems", "Support Gems"];
const QUESTS: &[&str] = &["Quest Items", "Instance Local Items"];
const KEYS: &[&str] = &["Pinnacle Keys", "Vault Keys", "Tablet"];
const UNCUT: [&str; 3] = ["Uncut Skill Gem", "Uncut Spirit Gem", "Uncut Support Gem"];
const JEWELLERY: &[&str] = &["Amulets", "Belts", "Rings"];
/// Mỗi base của các lớp này cho một skill hoặc dòng riêng, nên base level thấp chưa chắc kém hơn.
const NO_UPGRADE: &[&str] = &[
    "Amulets", "Belts", "Quivers", "Rings", "Sceptres", "Staves", "Wands",
];
/// Đồ to có tối đa 2 ổ rune khi rơi bình thường, đồ nhỏ 1 ổ; nhiều hơn là hàng đặc biệt.
const TWO_SOCKETS: &[&str] = &[
    "Body Armours",
    "Bows",
    "Crossbows",
    "Quarterstaves",
    "Staves",
    "Talismans",
    "Traps",
    "Two Hand Maces",
    "Two Hand Swords",
];
/// Hai base mới hơn thì base cũ mới bị coi là lỗi thời; base mới phải hơn ít nhất từng này level.
const UPGRADE_GAP: u32 = 4;
/// Base rơi từ level này trở lên vẫn dùng được ở cuối game (crit, tốc độ, dòng riêng), không bao giờ
/// coi là lỗi thời.
const LASTING_BASE: u32 = 50;
/// Giá của món đổi ít hơn từng này divine trong giờ đó dễ sai cả chục lần: không cho lên bậc cao,
/// cũng không dựa vào đó để ẩn.
const THIN_TRADE: f64 = 1.0;

/// Từ mức này thì tháo ra được kha khá nguyên liệu nâng quality.
const SALVAGE: &str = "Quality >= 10";

/// Cách hiện một món. Màu nói giá trị (đỏ > cam > vàng > xanh), hình trên minimap nói loại đồ.
#[derive(Clone, Copy)]
struct Look {
    size: u8,
    text: &'static str,
    border: &'static str,
    back: &'static str,
    sound: Option<(u8, u16)>,
    beam: Option<&'static str>,
    icon: Option<(u8, &'static str)>,
}

const fn look(
    size: u8,
    text: &'static str,
    border: &'static str,
    back: &'static str,
    sound: Option<(u8, u16)>,
    beam: Option<&'static str>,
    icon: Option<(u8, &'static str)>,
) -> Look {
    Look {
        size,
        text,
        border,
        back,
        sound,
        beam,
        icon,
    }
}

const TOP: Look = look(
    45,
    "255 255 255",
    "255 255 255",
    "190 20 30 255",
    Some((6, 300)),
    Some("Red"),
    Some((0, "Red")),
);
const HIGH: Look = look(
    43,
    "20 10 0",
    "255 240 200",
    "255 140 30 255",
    Some((1, 300)),
    Some("Orange"),
    Some((0, "Orange")),
);
const GOOD: Look = look(
    40,
    "20 15 0",
    "20 15 0",
    "245 210 70 255",
    Some((2, 250)),
    Some("Yellow"),
    Some((1, "Yellow")),
);
const FAIR: Look = look(
    38,
    "150 230 215",
    "60 160 145",
    "10 45 42 240",
    None,
    Some("Cyan Temp"),
    Some((2, "Cyan")),
);
const SMALL: Look = look(
    34,
    "190 195 190",
    "90 95 90",
    "20 24 22 220",
    None,
    None,
    None,
);
const DIM: Look = look(
    26,
    "130 130 125",
    "0 0 0 0",
    "15 15 15 150",
    None,
    None,
    None,
);
const RARE: Look = look(
    38,
    "255 235 120",
    "170 145 50",
    "35 30 10 240",
    None,
    None,
    Some((2, "Yellow")),
);
const MAGIC: Look = look(
    34,
    "150 170 255",
    "60 75 150",
    "12 15 35 220",
    None,
    None,
    None,
);
const UNIQUE: Look = look(
    42,
    "255 170 100",
    "200 100 40",
    "50 22 8 255",
    Some((3, 250)),
    Some("Brown"),
    Some((1, "Brown")),
);
const QUEST: Look = look(
    42,
    "120 255 130",
    "60 190 80",
    "8 40 14 255",
    Some((3, 250)),
    Some("Green"),
    Some((0, "Green")),
);
const UNKNOWN: Look = look(
    42,
    "255 255 255",
    "255 120 210",
    "120 20 90 255",
    Some((3, 250)),
    Some("Pink"),
    Some((1, "Pink")),
);

/// Bậc giá theo Exalted Orb, cao xuống thấp. Tính theo exalted vì đó là tiền người chơi trả hằng ngày;
/// theo divine thì orb rơi nhiều trông như rác. Món từ 1 divine luôn ở bậc đầu.
const GOOD_FROM: f64 = 3.0;
const FAIR_FROM: f64 = 1.0;
const TIERS: [(&str, f64, Look); 6] = [
    ("từ 150 exalted", 150.0, TOP),
    ("từ 20 exalted", 20.0, HIGH),
    ("từ 3 exalted", GOOD_FROM, GOOD),
    ("từ 1 exalted", FAIR_FROM, FAIR),
    ("từ 0.3 exalted", 0.3, SMALL),
    ("rẻ hơn", 0.0, DIM),
];

/// Một bậc giá như hiện trong game, để app vẽ chú thích màu đúng với filter.
#[derive(Debug, Clone, Serialize)]
pub struct Legend {
    /// Từ bao nhiêu exalted một món.
    pub from: f64,
    pub text: String,
    pub border: String,
    pub back: String,
}

pub fn legend() -> Vec<Legend> {
    let rgb = |c: &str| {
        let parts: Vec<&str> = c.split(' ').take(3).collect();
        format!("rgb({})", parts.join(", "))
    };
    TIERS
        .iter()
        .map(|(_, from, l)| Legend {
            from: *from,
            text: rgb(l.text),
            border: rgb(l.border),
            back: rgb(l.back),
        })
        .collect()
}

struct Out(String);

impl Out {
    fn title(&mut self, t: &str) {
        self.0 += &format!("# ---- {t} ----\n\n");
    }

    fn block(&mut self, show: Option<(Look, &str)>, why: &str, conds: &[String]) {
        self.0 += if show.is_some() { "Show" } else { "Hide" };
        self.0 += &format!(" # {why}\n");
        for c in conds.iter().filter(|c| !c.is_empty()) {
            self.0 += &format!("    {c}\n");
        }
        if let Some((l, shape)) = show {
            self.0 += &format!(
                "    SetFontSize {}\n    SetTextColor {}\n    SetBorderColor {}\n    SetBackgroundColor {}\n",
                l.size, l.text, l.border, l.back
            );
            if let Some((id, volume)) = l.sound {
                self.0 += &format!("    PlayAlertSound {id} {volume}\n");
            }
            if let Some(b) = l.beam {
                self.0 += &format!("    PlayEffect {b}\n");
            }
            if let Some((size, color)) = l.icon {
                self.0 += &format!("    MinimapIcon {size} {color} {shape}\n");
            }
        }
        self.0.push('\n');
    }

    fn show(&mut self, look: Look, shape: &str, why: &str, conds: &[String]) {
        self.block(Some((look, shape)), why, conds);
    }

    fn hide(&mut self, why: &str, conds: &[String]) {
        self.block(None, why, conds);
    }
}

fn set<'a>(names: impl IntoIterator<Item = &'a str>) -> BTreeSet<String> {
    names.into_iter().map(str::to_string).collect()
}

fn class<'a>(names: impl IntoIterator<Item = &'a str>) -> String {
    format!("Class == {}", quote_list(&set(names)))
}

fn base(names: &BTreeSet<String>) -> String {
    format!("BaseType == {}", quote_list(names))
}

/// Điều kiện khu vực từ `lo` đến `hi`; bỏ vế thừa ở hai đầu.
fn area(lo: u32, hi: u32) -> String {
    let low = (lo > 1).then(|| format!("AreaLevel >= {lo}"));
    let high = (hi < 100).then(|| format!("AreaLevel <= {hi}"));
    [low, high]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join("\n    ")
}

fn text(c: impl std::fmt::Display) -> String {
    c.to_string()
}

macro_rules! conds {
    ($($c:expr),* $(,)?) => { &[$(text(&$c)),*] };
}

/// Level khu mà base này lỗi thời: khi đã có hai mốc base tốt hơn cùng dòng.
fn outdated_from(b: &Base, all: &[Base]) -> Option<u32> {
    if b.1 >= LASTING_BASE {
        return None;
    }
    let better: BTreeSet<u32> = all
        .iter()
        .filter(|o| o.2 == b.2 && o.1 >= b.1 + UPGRADE_GAP)
        .map(|o| o.1)
        .collect();
    better.into_iter().nth(1)
}

/// level khu -> các base lỗi thời từ khu đó.
fn outdated(classes: &BTreeMap<String, Vec<Base>>) -> BTreeMap<u32, BTreeSet<String>> {
    let mut out: BTreeMap<u32, BTreeSet<String>> = BTreeMap::new();
    for (name, bases) in classes {
        if NO_UPGRADE.contains(&name.as_str()) {
            continue;
        }
        for b in bases {
            if let Some(l) = outdated_from(b, bases) {
                out.entry(l).or_default().insert(b.0.clone());
            }
        }
    }
    out
}

/// (khu bắt đầu, base lỗi thời) trong một giai đoạn; base đã lỗi thời từ trước gộp làm một.
fn outdated_in(
    all: &BTreeMap<u32, BTreeSet<String>>,
    lo: u32,
    hi: u32,
) -> BTreeMap<u32, BTreeSet<String>> {
    let mut out: BTreeMap<u32, BTreeSet<String>> = BTreeMap::new();
    for (from, names) in all.range(..=hi) {
        out.entry((*from).max(lo))
            .or_default()
            .extend(names.iter().cloned());
    }
    out
}

/// "Uncut Skill Gem (Level 19)" -> ("Uncut Skill Gem", 19).
fn uncut(name: &str) -> Option<(&'static str, u32)> {
    let (kind, level) = name.split_once(" (Level ")?;
    let kind = UNCUT.into_iter().find(|u| *u == kind)?;
    Some((kind, level.strip_suffix(')')?.parse().ok()?))
}

/// Chìa khoá, fragment dùng để mở nội dung, nên rẻ cũng không ẩn.
const NEVER_HIDE: &str = "Fragment";

fn fragments(t: &PriceTable) -> BTreeSet<&str> {
    let of = t.entries.iter().filter(|e| e.category == NEVER_HIDE);
    of.map(|e| e.name.as_str()).collect()
}

#[derive(Clone, Copy)]
struct Price {
    /// Giá một món theo Exalted Orb.
    ex: f64,
    /// Quá ít giao dịch để tin.
    thin: bool,
    /// Bán theo số lượng: rẻ từng món nhưng người chơi gom lại bán cả lô.
    bulk: bool,
}

/// Bán theo số lượng là khi mỗi giờ đổi ít nhất một phần từng này so với số Exalted Orb được đổi.
/// So với Exalted để đúng cả lúc league đông lẫn lúc vắng.
const BULK_SHARE: f64 = 30_000.0;
/// Lô 100 món phải đáng ít nhất từng này exalted, để Scroll of Wisdom không lọt vào.
const BULK_LOT: f64 = 2.0;

/// Một Exalted Orb tính bằng đồng chính của bảng giá. Không có tỷ giá thì coi 300 đổi 1 divine.
fn exalted_in_primary(t: &PriceTable) -> f64 {
    let orb = t.entries.iter().find(|e| e.name == "Exalted Orb");
    orb.map(|e| e.value)
        .or_else(|| t.rates.get("exalted").map(|r| 1.0 / r))
        .filter(|v| v.is_finite() && *v > 0.0)
        .unwrap_or_else(|| divine_in_primary(t) / 300.0)
}

/// Tên -> giá một món. Giá ít giao dịch bị chặn cả trần lẫn sàn.
fn values(t: &PriceTable) -> BTreeMap<String, Price> {
    let (d, x) = (divine_in_primary(t), exalted_in_primary(t));
    let official = t.source == crate::exchange::SOURCE;
    // Bảng của GGG ghi tổng tiền đã trả trong giờ, chia cho giá thì ra số món đã đổi.
    let sold = |e: &crate::PriceEntry| e.confidence / e.value;
    let orb = t.entries.iter().find(|e| e.name == "Exalted Orb");
    let many = orb.filter(|_| official).map(|e| sold(e) / BULK_SHARE);
    t.entries
        .iter()
        .filter(|e| e.base_type.is_none() && !e.name.contains('"') && e.value.is_finite())
        .map(|e| {
            let v = e.value / x;
            let thin = official && e.confidence / d < THIN_TRADE;
            let bulk = !thin && v * 100.0 >= BULK_LOT && many.is_some_and(|m| sold(e) >= m);
            let ex = if thin {
                v.clamp(1.0, 19.0)
            } else if e.value >= d {
                // Đầu league một divine đổi được ít exalted, nhưng vẫn là món quý nhất.
                v.max(TIERS[0].1)
            } else {
                v
            };
            (e.name.clone(), Price { ex, thin, bulk })
        })
        .collect()
}

/// Currency rẻ hơn mức này (exalted) thì ẩn, trừ khi rơi cả chồng hoặc là orb chính.
fn hide_below(s: Stage, l: Strictness) -> f64 {
    match (l, s) {
        (Relaxed, _) | (_, Stage::Leveling) => 0.0,
        (Normal, Stage::Endgame) => 0.3,
        (Normal, _) => 0.0,
        (Strict, Stage::EarlyMaps) => 0.5,
        (Strict, Stage::MidMaps) => 1.0,
        (Strict, Stage::Endgame) => 3.0,
    }
}

/// Số món trong chồng được xét; chồng đủ lớn thì lên bậc theo giá trị cả chồng.
const STACKS: [u32; 7] = [2, 3, 5, 10, 20, 50, 100];

/// Chồng ít nhất bao nhiêu thì đáng giá `from`; None khi một món đã đủ hoặc chồng nào cũng không tới.
fn stack_for(p: &Price, from: f64) -> Option<u32> {
    let reach = |k: &u32| p.ex * f64::from(*k) >= from;
    (p.ex < from && !p.thin).then(|| STACKS.into_iter().find(reach))?
}

fn currency(o: &mut Out, data: &LootData, prices: Option<&PriceTable>, levels: Levels) {
    o.title("Currency, gem, rune, omen: xếp theo giá Currency Exchange");
    let values = prices.map(values).unwrap_or_default();
    let (lo, hi) = Stage::Leveling.poe2_areas();
    let leveling = conds![base(&data.leveling), area(lo, hi)];
    let basics = conds![base(&data.basics)];
    let why_basic = "orb chính của game, luôn nhặt";
    let why_leveling = "dùng ngay khi chạy act";
    if values.is_empty() {
        o.show(
            HIGH,
            "Star",
            "currency quý (chưa có bảng giá)",
            conds![base(&data.precious)],
        );
        o.show(GOOD, "Star", why_basic, basics);
        o.show(GOOD, "Star", why_leveling, leveling);
        return;
    }
    let plain: BTreeMap<&String, Price> = values
        .iter()
        .filter(|(n, _)| uncut(n).is_none())
        .map(|(n, v)| (n, *v))
        .collect();
    let unsold = data.precious.iter().filter(|n| !values.contains_key(*n));
    let unsold: BTreeSet<String> = unsold.cloned().collect();
    if !unsold.is_empty() {
        let why = "currency quý chưa có giá giờ này";
        o.show(HIGH, "Star", why, conds![base(&unsold)]);
    }

    let stacks = |from: f64| {
        let mut out: BTreeMap<u32, BTreeSet<String>> = BTreeMap::new();
        for (n, p) in &plain {
            if let Some(k) = stack_for(p, from) {
                out.entry(k).or_default().insert(n.to_string());
            }
        }
        out
    };
    let single = |from: f64, upper: f64| -> BTreeSet<String> {
        let of = plain.iter().filter(|(_, p)| p.ex >= from && p.ex < upper);
        of.map(|(n, _)| n.to_string()).collect()
    };
    let (high, low) = TIERS.split_at(3);
    let mut upper = f64::INFINITY;
    for (name, from, l) in high {
        if *from == GOOD_FROM {
            o.show(GOOD, "Star", why_basic, basics);
            o.show(GOOD, "Star", why_leveling, leveling);
        }
        for (k, names) in stacks(*from) {
            let c = conds![format!("StackSize >= {k}"), base(&names)];
            o.show(*l, "Star", &format!("cả chồng {name}"), c);
        }
        let names = single(*from, upper);
        if !names.is_empty() {
            o.show(*l, "Star", name, conds![base(&names)]);
        }
        upper = *from;
    }

    let bulk = plain.iter().filter(|(_, p)| p.bulk && p.ex < GOOD_FROM);
    let bulk: BTreeSet<String> = bulk.map(|(n, _)| n.to_string()).collect();
    if !bulk.is_empty() {
        let why = "bán theo số lượng, gom lại là có giá";
        o.show(FAIR, "Star", why, conds![base(&bulk)]);
    }

    let keep = prices.map(fragments).unwrap_or_default();
    for (s, level) in Stage::ALL.into_iter().zip(levels) {
        let floor = hide_below(s, level);
        let (lo, hi) = s.poe2_areas();
        for (name, from, l) in low
            .iter()
            .filter(|(_, from, _)| *from >= floor && *from > 0.0)
        {
            for (k, names) in stacks(*from) {
                let c = conds![format!("StackSize >= {k}"), base(&names), area(lo, hi)];
                o.show(*l, "Star", &format!("cả chồng {name}"), c);
            }
        }
        let cheap: BTreeSet<String> = plain
            .iter()
            .filter(|(n, p)| p.ex < floor && !p.thin && !p.bulk && !keep.contains(n.as_str()))
            .filter(|(n, _)| !data.basics.contains(n.as_str()))
            .map(|(n, _)| n.to_string())
            .collect();
        if !cheap.is_empty() {
            let why = format!("rẻ hơn {floor} exalted một món");
            o.hide(&why, conds![base(&cheap), area(lo, hi)]);
        }
    }
    for (name, from, l) in low {
        let names = single(*from, upper);
        if !names.is_empty() {
            o.show(*l, "Star", name, conds![base(&names)]);
        }
        upper = *from;
    }
}

fn gems(o: &mut Out, prices: Option<&PriceTable>, levels: Levels) {
    o.title("Uncut gem: mỗi cấp một giá, cấp thấp chưa chắc rẻ");
    let kinds = format!("BaseType {}", quote_list(&set(UNCUT)));
    let values = prices.map(values).unwrap_or_default();
    let priced: Vec<(String, Price)> = values
        .iter()
        .filter_map(|(n, p)| {
            let (kind, level) = uncut(n)?;
            let c = format!("GemLevel {level}\n    BaseType \"{kind}\"");
            Some((c, *p))
        })
        .collect();
    for (s, l) in Stage::ALL.into_iter().zip(levels) {
        let floor = hide_below(s, l);
        let (lo, hi) = s.poe2_areas();
        for (c, _) in priced
            .iter()
            .filter(|(_, p)| p.ex < floor && !p.thin && !p.bulk)
        {
            let why = format!("rẻ hơn {floor} exalted một món");
            o.hide(&why, conds![c, area(lo, hi)]);
        }
    }
    let mut upper = f64::INFINITY;
    for (name, from, l) in TIERS {
        // Khi chạy act thì cấp nào cũng cần để dùng.
        if from == FAIR_FROM {
            let (lo, hi) = Stage::Leveling.poe2_areas();
            o.show(FAIR, "Triangle", "uncut gem", conds![kinds, area(lo, hi)]);
        }
        for (c, p) in priced.iter().filter(|(_, p)| p.ex >= from && p.ex < upper) {
            let l = match (p.bulk, from) {
                (true, f) if f < FAIR_FROM => FAIR,
                (false, 0.0) => SMALL,
                _ => l,
            };
            o.show(l, "Triangle", name, conds![c]);
        }
        upper = from;
    }
    o.show(FAIR, "Triangle", "uncut gem chưa có giá", conds![kinds]);
}

fn uniques(o: &mut Out, table: Option<&PriceTable>) {
    o.title("Unique: luôn hiện");
    // Filter chỉ thấy base, không biết là unique nào: xét cả giá rẻ nhất và đắt nhất của base.
    let mut range: BTreeMap<&str, (f64, f64)> = BTreeMap::new();
    if let Some(t) = table {
        let d = divine_in_primary(t);
        for e in &t.entries {
            if let Some(b) = e.base_type.as_deref().filter(|b| !b.contains('"')) {
                let r = range.entry(b).or_insert((f64::MAX, 0.0));
                *r = (r.0.min(e.value / d), r.1.max(e.value / d));
            }
        }
    }
    let mut sure = BTreeSet::new();
    let mut maybe = BTreeSet::new();
    for (b, (low, high)) in range {
        if low >= 0.5 {
            sure.insert(b.to_string());
        } else if high >= 0.5 {
            maybe.insert(b.to_string());
        }
    }
    let rare = "Rarity Unique";
    if !sure.is_empty() {
        let why = "mọi unique của base này đều từ 0.5 divine";
        o.show(TOP, "Hexagon", why, conds![rare, base(&sure)]);
    }
    if !maybe.is_empty() {
        let why = "base này có unique đắt, nên nhặt và tra giá";
        o.show(HIGH, "Hexagon", why, conds![rare, base(&maybe)]);
    }
    o.show(UNIQUE, "Hexagon", "unique", conds![rare]);
}

fn waystones(o: &mut Out, levels: Levels) {
    o.title("Waystone: so tier với khu đang chơi");
    let cls = class(["Waystones"]);
    for (s, l) in Stage::ALL.into_iter().zip(levels) {
        let (lo, hi) = s.poe2_areas();
        if s == Stage::Leveling {
            o.show(GOOD, "Square", "waystone", conds![cls, area(lo, hi)]);
            continue;
        }
        // Khu level 64 + n là map tier n.
        for tier in 1..=16 {
            let to = hi.min(63 + tier);
            if to >= lo {
                let c = conds![format!("WaystoneTier >= {tier}"), cls, area(lo, to)];
                o.show(GOOD, "Square", "tier cao hơn map đang chơi", c);
            }
        }
        for tier in 1..=16 {
            // Tier 12 trở lên luôn dùng được ở cuối game; thấp hơn thì kém khu này tối đa 3 tier.
            let to = if tier >= 12 {
                hi
            } else {
                hi.min(64 + tier + 3)
            };
            if to >= lo {
                let c = conds![format!("WaystoneTier >= {tier}"), cls, area(lo, to)];
                o.show(FAIR, "Square", "tier còn dùng được", c);
            }
        }
        let c = conds![cls, area(lo, hi)];
        if l == Strict {
            o.hide("tier quá thấp", c);
        } else {
            o.show(SMALL, "Square", "tier thấp, để ghép hoặc dự phòng", c);
        }
    }
}

fn flasks(o: &mut Out, data: &LootData, levels: Levels) {
    o.title("Flask, charm, jewel");
    let flask = class(data.flasks.keys().map(String::as_str));
    let charm = class(["Charms"]);
    let plain = "Rarity Normal Magic";
    let old = outdated(&data.flasks);
    let both = class(data.flasks.keys().map(String::as_str).chain(["Charms"]));
    let c = conds!["TwiceCorrupted True", plain, both];
    o.show(HIGH, "Raindrop", "corrupt hai lần", c);
    let c = conds![plain, flask, base(&data.rare_bases)];
    o.show(HIGH, "Raindrop", "base hiếm, nên tra giá", c);
    let c = conds![SALVAGE, plain, both];
    o.show(FAIR, "Raindrop", "tháo lấy nguyên liệu", c);
    for (s, l) in Stage::ALL.into_iter().zip(levels) {
        let (lo, hi) = s.poe2_areas();
        for (from, names) in outdated_in(&old, lo, hi) {
            let c = conds![plain, base(&names), area(from, hi)];
            match l {
                Relaxed => o.show(DIM, "Raindrop", "flask đã lỗi thời", c),
                _ => o.hide("flask đã lỗi thời", c),
            }
        }
        let late = matches!(s, Stage::MidMaps | Stage::Endgame);
        if l == Relaxed || !late {
            let c = conds![plain, both, area(lo, hi)];
            o.show(SMALL, "Raindrop", "flask, charm", c);
            continue;
        }
        if l == Normal {
            let c = conds!["ItemLevel >= 82", plain, both, area(lo, hi)];
            o.show(SMALL, "Raindrop", "item level đủ cho dòng cao nhất", c);
        }
        o.hide("flask thường", conds![plain, flask, area(lo, hi)]);
        o.hide("charm thường", conds![plain, charm, area(lo, hi)]);
    }
    let jewel = class(["Jewels"]);
    let c = conds!["BaseType \"Time-Lost\"", jewel];
    o.show(HIGH, "Diamond", "jewel Time-Lost", c);
    o.show(GOOD, "Diamond", "jewel rare", conds!["Rarity Rare", jewel]);
    o.show(FAIR, "Diamond", "jewel", conds![jewel]);
}

fn gear(o: &mut Out, data: &LootData, levels: Levels) {
    o.title("Trang bị");
    let names: Vec<&str> = data.gear.keys().map(String::as_str).collect();
    let all = class(names.iter().copied());
    let jewellery = class(JEWELLERY.iter().copied());
    let big = class(TWO_SOCKETS.iter().copied());
    let small = class(
        names
            .iter()
            .copied()
            .filter(|n| !TWO_SOCKETS.contains(n) && !JEWELLERY.contains(n) && *n != "Quivers"),
    );
    let any = "Rarity Normal Magic Rare";
    let plain = "Rarity Normal Magic";
    let rare = "Rarity Rare";
    let clean = "Corrupted False";

    let c = conds!["TwiceCorrupted True", any, all];
    o.show(HIGH, "Diamond", "corrupt hai lần", c);
    let c = conds![any, base(&data.rare_bases)];
    o.show(HIGH, "Diamond", "base hiếm, nên tra giá", c);
    let c = conds![clean, "Rarity Normal", base(&data.chance)];
    o.show(GOOD, "Diamond", "base để dùng Orb of Chance", c);

    let why = "thừa ổ rune";
    o.show(
        HIGH,
        "Diamond",
        why,
        conds![clean, "Sockets >= 3", any, big],
    );
    o.show(
        HIGH,
        "Diamond",
        why,
        conds![clean, "Sockets >= 2", any, small],
    );
    let c = conds![clean, "Quality >= 21", any, all];
    o.show(GOOD, "Diamond", "quality trên 20%", c);

    let maps = area(65, 100);
    for (tier, r, l) in [
        (5, rare, HIGH),
        (4, rare, GOOD),
        (5, "Rarity Magic", GOOD),
        (3, rare, FAIR),
        (4, "Rarity Magic", FAIR),
        (3, "Rarity Magic", MAGIC),
    ] {
        // Khi chạy act, magic chưa nhận dạng đã hiện theo luật chung.
        let maps = if r == rare { "" } else { maps.as_str() };
        let c = conds![format!("UnidentifiedItemTier >= {tier}"), r, all, maps];
        o.show(l, "Diamond", &format!("chưa nhận dạng, tier {tier}"), c);
    }
    let c = conds!["UnidentifiedItemTier >= 2", "Rarity Magic", jewellery, maps];
    o.show(MAGIC, "Diamond", "trang sức chưa nhận dạng, tier 2", c);
    let c = conds!["ItemLevel >= 82", rare, jewellery];
    o.show(GOOD, "Diamond", "trang sức rare item level 82", c);
    let c = conds![rare, jewellery];
    o.show(RARE, "Diamond", "trang sức rare", c);

    let old = outdated(&data.gear);
    for (s, l) in Stage::ALL.into_iter().zip(levels) {
        let (lo, hi) = s.poe2_areas();
        let here = area(lo, hi);
        let late = matches!(s, Stage::MidMaps | Stage::Endgame);
        let old = outdated_in(&old, lo, hi);

        if s != Stage::Leveling {
            let c = conds!["UnidentifiedItemTier >= 2", rare, all, here];
            o.show(RARE, "Diamond", "rare chưa nhận dạng, tier 2", c);
        }
        let c = conds![SALVAGE, rare, all, here];
        o.show(SMALL, "Diamond", "tháo lấy nguyên liệu", c);
        for (from, names) in &old {
            let c = conds![rare, base(names), area(*from, hi)];
            if l == Strict || (l == Normal && late) {
                o.hide("rare base đã lỗi thời", c);
            } else {
                o.show(SMALL, "Diamond", "rare base đã lỗi thời", c);
            }
        }
        if l == Strict && s == Stage::Endgame {
            let c = conds!["ItemLevel >= 82", rare, all, here];
            o.show(RARE, "Diamond", "rare item level 82", c);
            o.hide("rare thường", conds![rare, all, here]);
        } else {
            o.show(RARE, "Diamond", "rare", conds![rare, all, here]);
        }

        // Quality và ổ rune tháo ra được nguyên liệu, bán hoặc tự dùng đều được.
        let why = "tháo lấy nguyên liệu";
        if l != Strict || s == Stage::Leveling {
            for more in ["Sockets >= 1", "Quality >= 1"] {
                o.show(SMALL, "Diamond", why, conds![more, plain, all, here]);
            }
        } else {
            o.show(SMALL, "Diamond", why, conds![SALVAGE, plain, all, here]);
        }
        for (from, names) in &old {
            let c = conds![plain, base(names), area(*from, hi)];
            if l == Relaxed {
                o.show(DIM, "Diamond", "base đã lỗi thời", c);
            } else {
                o.hide("base đã lỗi thời", c);
            }
        }
        if s == Stage::Leveling {
            o.show(MAGIC, "Diamond", "magic", conds!["Rarity Magic", all, here]);
            // Từ act 3 trở đi đồ trắng hiếm khi đáng chế, mức gắt bỏ luôn.
            if l == Strict {
                o.hide("đồ trắng", conds!["Rarity Normal", all, area(33, hi)]);
            }
            o.show(
                DIM,
                "Diamond",
                "đồ trắng",
                conds!["Rarity Normal", all, here],
            );
            continue;
        }
        let c = conds![clean, "ItemLevel >= 82", "Rarity Normal", all, here];
        o.show(FAIR, "Diamond", "base trắng để chế đồ", c);
        let c = conds![clean, "ItemLevel >= 82", "Rarity Magic", all, here];
        o.show(MAGIC, "Diamond", "base magic để chế đồ", c);
        if l != Strict {
            let c = conds![plain, jewellery, here];
            o.show(MAGIC, "Diamond", "trang sức để chế đồ", c);
        }
        if l == Relaxed {
            o.show(DIM, "Diamond", "normal, magic", conds![plain, all, here]);
        } else {
            let c = conds!["AlwaysShow True", plain, all, here];
            o.show(FAIR, "Diamond", "game đánh dấu luôn hiện", c);
            o.hide("normal, magic", conds![plain, all, here]);
        }
    }
}

/// Dựng filter. `prices`: tỷ giá chính thức của GGG; `unique_prices`: giá unique tham khảo.
/// Thiếu bảng nào thì phần đó hiện đồng loạt, không ẩn gì theo giá.
pub fn build(
    data: &LootData,
    prices: Option<&PriceTable>,
    unique_prices: Option<&PriceTable>,
    levels: Levels,
) -> String {
    let mut o = Out(format!(
        "# ==== Runeglass: loot filter cho PoE2 ====\n\
         # Dữ liệu game: {}\n\
         # Giá: {}\n\
         # App tạo lại file này mỗi lần mở. Sửa tay sẽ bị ghi đè; muốn giữ thì đổi tên file.\n\
         # Màu là giá trị: đỏ > cam > vàng > xanh ngọc > xám. Hồng là món Runeglass chưa biết.\n\
         # Hình trên minimap: sao = currency, thoi = trang bị, lục giác = unique, vuông = map, tam giác = gem.\n\n",
        data.version,
        prices.map_or("chưa có".to_string(), |t| format!(
            "{}, {}",
            t.league, t.updated_at
        )),
    ));

    o.title("Vàng và đồ nhiệm vụ: luôn hiện");
    let gold = "BaseType == \"Gold\"";
    o.show(
        FAIR,
        "Cross",
        "đống vàng lớn",
        conds!["StackSize >= 1000", gold],
    );
    let (lo, hi) = Stage::Leveling.poe2_areas();
    let c = conds!["StackSize >= 200", gold, area(lo, hi)];
    o.show(SMALL, "Cross", "vàng khi chạy act", c);
    o.show(DIM, "Cross", "vàng", conds![gold]);
    let quests = class(QUESTS.iter().copied());
    o.show(QUEST, "Pentagon", "đồ nhiệm vụ", conds![quests]);

    uniques(&mut o, unique_prices);
    currency(&mut o, data, prices, levels);
    // Sau phần giá, để chìa khoá đắt hiện theo giá.
    let keys = class(KEYS.iter().copied());
    o.show(QUEST, "Pentagon", "chìa khoá, tablet", conds![keys]);
    let c = conds![base(&data.special)];
    o.show(QUEST, "Pentagon", "relic, trial, logbook", c);
    gems(&mut o, prices, levels);
    waystones(&mut o, levels);
    flasks(&mut o, data, levels);
    gear(&mut o, data, levels);

    o.title("Còn lại");
    // Không có bảng giá thì món nào cũng "chưa có giá", không nói lên điều gì.
    let scarce = if prices.is_some() { GOOD } else { FAIR };
    let why = "chưa ai đổi giờ này, có thể vì hiếm: nên tra giá";
    for (l, classes) in [(scarce, SCARCE), (SMALL, GEMS)] {
        let c = conds![class(classes.iter().copied())];
        o.show(l, "Star", why, c);
    }
    let why = "Runeglass chưa biết món này, có thể là đồ của bản vá mới";
    o.show(UNKNOWN, "Kite", why, &[]);
    o.0
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    /// Món rơi ra đất, đủ những gì filter đọc được.
    #[derive(Clone)]
    struct Drop {
        class: &'static str,
        base: &'static str,
        rarity: &'static str,
        nums: Vec<(&'static str, u32)>,
    }

    fn drop(
        class: &'static str,
        base: &'static str,
        rarity: &'static str,
        area: u32,
        more: &[(&'static str, u32)],
    ) -> Drop {
        let mut nums = more.to_vec();
        nums.push(("AreaLevel", area));
        if !more.iter().any(|m| m.0 == "ItemLevel") {
            nums.push(("ItemLevel", area));
        }
        Drop {
            class,
            base,
            rarity,
            nums,
        }
    }

    /// Một điều kiện đã đọc sẵn; filter dài nên chỉ đọc một lần cho mỗi phép thử.
    enum Cond {
        Class(HashSet<String>),
        Base(HashSet<String>),
        BaseHas(Vec<String>),
        Rarity(Vec<String>),
        Is(bool),
        Num(String, std::ops::RangeInclusive<u32>),
    }

    struct Rules(Vec<(bool, String, Vec<Cond>)>);

    /// Đọc filter như game. Gặp từ khoá hoặc phép so lạ thì panic.
    fn read(filter: &str) -> Rules {
        let mut rules = Vec::new();
        for block in filter.split("\n\n") {
            let lines: Vec<&str> = block.lines().filter(|l| !l.starts_with('#')).collect();
            let Some(head) = lines.first() else { continue };
            let show = head.starts_with("Show");
            assert!(show || head.starts_with("Hide"), "{head}");
            let mut conds = Vec::new();
            for l in &lines[1..] {
                let (key, rest) = l.trim().split_once(' ').expect(l);
                let names = || rest.split('"').skip(1).step_by(2).map(str::to_string);
                conds.push(match key {
                    "Class" => Cond::Class(names().collect()),
                    "BaseType" if rest.starts_with("==") => Cond::Base(names().collect()),
                    "BaseType" => Cond::BaseHas(names().collect()),
                    "Rarity" => Cond::Rarity(rest.split(' ').map(str::to_string).collect()),
                    // Các món thử đều chưa corrupt và không được game đánh dấu.
                    "Corrupted" | "TwiceCorrupted" | "AlwaysShow" => Cond::Is(rest == "False"),
                    "AreaLevel"
                    | "ItemLevel"
                    | "StackSize"
                    | "GemLevel"
                    | "WaystoneTier"
                    | "Quality"
                    | "Sockets"
                    | "UnidentifiedItemTier" => {
                        let n = |s: &str| s.parse::<u32>().unwrap();
                        let range = match rest.split_once(' ') {
                            Some((">=", v)) => n(v)..=u32::MAX,
                            Some(("<=", v)) => 0..=n(v),
                            None => n(rest)..=n(rest),
                            other => panic!("{other:?}"),
                        };
                        Cond::Num(key.to_string(), range)
                    }
                    "SetFontSize" | "SetTextColor" | "SetBorderColor" | "SetBackgroundColor"
                    | "PlayAlertSound" | "PlayEffect" | "MinimapIcon" => continue,
                    _ => panic!("từ khoá lạ: {key}"),
                });
            }
            let why = head[4..].trim_start_matches(" # ").to_string();
            rules.push((show, why, conds));
        }
        Rules(rules)
    }

    /// Khối đầu tiên khớp mọi điều kiện quyết định món đồ.
    fn judge<'a>(rules: &'a Rules, d: &Drop) -> (bool, &'a str) {
        let num = |key: &str| d.nums.iter().find(|n| n.0 == key).map_or(0, |n| n.1);
        let hit = rules.0.iter().find(|(_, _, conds)| {
            conds.iter().all(|c| match c {
                Cond::Class(n) => n.contains(d.class),
                Cond::Base(n) => n.contains(d.base),
                Cond::BaseHas(n) => n.iter().any(|b| d.base.contains(b)),
                Cond::Rarity(r) => r.iter().any(|r| r == d.rarity),
                Cond::Is(yes) => *yes,
                Cond::Num(key, range) => range.contains(&num(key)),
            })
        });
        let (show, why, _) = hit.expect("luôn có khối cuối cùng");
        (*show, why)
    }

    fn prices() -> PriceTable {
        serde_json::from_str(
            r#"{"league":"L","primary":"divine","secondary":null,"rates":{},"updatedAt":"now","source":"ggg","entries":[
            {"name":"Divine Orb","category":"Currency","value":1.0,"confidence":900},
            {"name":"Mirror of Kalandra","category":"Other","value":2000.0,"confidence":900},
            {"name":"Exalted Orb","category":"Currency","value":0.003,"confidence":18000},
            {"name":"Orb of Alchemy","category":"Currency","value":0.004,"confidence":900},
            {"name":"Cheap Catalyst","category":"Currency","value":0.008,"confidence":1.2},
            {"name":"Splinter","category":"Other","value":0.0025,"confidence":500},
            {"name":"Uncut Skill Gem (Level 17)","category":"Gem","value":0.0008,"confidence":200},
            {"name":"Regal Orb","category":"Currency","value":0.003,"confidence":900},
            {"name":"Orb of Transmutation","category":"Currency","value":0.0007,"confidence":900},
            {"name":"Scroll of Wisdom","category":"Currency","value":0.00001,"confidence":900},
            {"name":"Weak Fragment","category":"Fragment","value":0.0001,"confidence":900},
            {"name":"Thin Rune","category":"Rune","value":50.0,"confidence":0.2},
            {"name":"Thin Cheap Rune","category":"Rune","value":0.00001,"confidence":0.003},
            {"name":"Uncut Skill Gem (Level 7)","category":"Gem","value":0.045,"confidence":900},
            {"name":"Uncut Skill Gem (Level 18)","category":"Gem","value":0.00001,"confidence":900},
            {"name":"Uncut Skill Gem (Level 20)","category":"Gem","value":3.0,"confidence":900}]}"#,
        )
        .unwrap()
    }

    fn filter(l: Strictness) -> Rules {
        read(&build(&LootData::load(None), Some(&prices()), None, [l; 4]))
    }

    #[test]
    fn stages_change_with_the_area() {
        let f = filter(Normal);
        let seen = |d: Drop| judge(&f, &d).0;
        // Giày đầu game: nhặt ở act 1, bỏ khi đã có hai mốc tốt hơn.
        let boots = |a| drop("Boots", "Rough Greaves", "Magic", a, &[]);
        assert!(seen(boots(2)) && !seen(boots(40)) && !seen(boots(80)));
        // Rare base cũ: còn hiện lúc mới vào map, ẩn từ giữa map; base tốt vẫn hiện.
        let old = |a| drop("Boots", "Iron Greaves", "Rare", a, &[]);
        assert!(seen(old(66)) && !seen(old(75)));
        assert!(seen(drop("Boots", "Tasalian Greaves", "Rare", 80, &[])));
        // Magic thường ở map thì ẩn, trừ khi chưa nhận dạng tier cao.
        let top = |t| {
            drop(
                "Boots",
                "Tasalian Greaves",
                "Magic",
                80,
                &[("UnidentifiedItemTier", t)],
            )
        };
        assert!(!seen(top(1)) && seen(top(5)));
        // Trang sức rare hiện ở mọi giai đoạn.
        for a in [1, 40, 66, 75, 82] {
            assert!(seen(drop("Rings", "Iron Ring", "Rare", a, &[])));
        }
    }

    #[test]
    fn currency_follows_price_and_stack() {
        let f = filter(Normal);
        let orb = |b, a, n| {
            judge(
                &f,
                &drop("Stackable Currency", b, "Normal", a, &[("StackSize", n)]),
            )
        };
        assert_eq!(orb("Mirror of Kalandra", 1, 1).1, "từ 150 exalted");
        assert_eq!(
            orb("Orb of Transmutation", 20, 1).1,
            "dùng ngay khi chạy act"
        );
        assert_eq!(
            orb("Orb of Transmutation", 80, 20).1,
            "cả chồng từ 3 exalted"
        );
        // Orb chính hiện rõ ở mọi khu, mọi độ gắt; cả chồng thì lên bậc cao hơn.
        for l in [Relaxed, Normal, Strict] {
            let f = filter(l);
            for b in ["Exalted Orb", "Regal Orb", "Orb of Alchemy"] {
                for a in [5, 68, 75, 82] {
                    let see = |n| {
                        let d = drop("Stackable Currency", b, "Normal", a, &[("StackSize", n)]);
                        judge(&f, &d).1.to_string()
                    };
                    assert_eq!(see(1), "orb chính của game, luôn nhặt", "{b} {a}");
                    assert_eq!(see(20), "cả chồng từ 20 exalted", "{b} {a}");
                }
            }
            let few = |n| {
                let d = drop(
                    "Stackable Currency",
                    "Cheap Catalyst",
                    "Normal",
                    82,
                    &[("StackSize", n)],
                );
                judge(&f, &d).0
            };
            assert_eq!(few(1), l != Strict);
            // Bán theo số lượng: rẻ từng món nhưng mỗi giờ đổi hàng nghìn món.
            let bulk = "bán theo số lượng, gom lại là có giá";
            for (cls, b, n) in [
                ("Stackable Currency", "Splinter", 0),
                ("Stackable Currency", "Orb of Transmutation", 0),
                ("Uncut Skill Gems", "Uncut Skill Gem", 17),
            ] {
                for a in [68, 75, 82] {
                    let d = drop(cls, b, "Normal", a, &[("GemLevel", n)]);
                    let (show, why) = judge(&f, &d);
                    assert!(show && (n > 0 || why == bulk), "{b} {a} {why}");
                }
            }
            let scroll = drop("Stackable Currency", "Scroll of Wisdom", "Normal", 82, &[]);
            assert_eq!(judge(&f, &scroll).0, l == Relaxed);
            assert!(few(10));
        }
        assert!(!orb("Scroll of Wisdom", 80, 20).0);
        assert!(orb("Weak Fragment", 80, 1).0);
        // Giá từ vài giao dịch lẻ không được lên bậc cao.
        assert_eq!(orb("Thin Rune", 80, 1).1, "từ 3 exalted");
        // Orb mới chưa có giá vẫn hiện.
        let why = "chưa ai đổi giờ này, có thể vì hiếm: nên tra giá";
        assert_eq!(orb("New Orb", 80, 1).1, why);
        assert_eq!(
            orb("Hinekora's Lock", 80, 1).1,
            "currency quý chưa có giá giờ này"
        );
        // Giá rẻ bất thường từ vài giao dịch lẻ không phải lý do để ẩn, kể cả ở mức gắt nhất.
        let strict = filter(Strict);
        for a in [66, 75, 80] {
            let d = drop("Augment", "Thin Cheap Rune", "Normal", a, &[]);
            assert!(judge(&strict, &d).0);
        }
    }

    #[test]
    fn valuable_gear_is_never_hidden() {
        let data = LootData::load(None);
        for l in [Relaxed, Normal, Strict] {
            let f = filter(l);
            for a in [1, 50, 68, 75, 81] {
                for b in &data.rare_bases {
                    let b: &'static str = Box::leak(b.clone().into_boxed_str());
                    let cls = data
                        .gear
                        .iter()
                        .chain(&data.flasks)
                        .find(|(_, v)| v.iter().any(|x| x.0 == b));
                    let cls: &'static str = Box::leak(cls.expect(b).0.clone().into_boxed_str());
                    for rarity in ["Normal", "Magic", "Rare"] {
                        assert!(
                            judge(&f, &drop(cls, b, rarity, a, &[])).0,
                            "{b} {rarity} {a}"
                        );
                    }
                }
                assert!(judge(&f, &drop("Belts", "Heavy Belt", "Normal", a, &[])).0);
            }
            assert!(judge(&f, &drop("Mana Flasks", "Anemic Flask", "Magic", 80, &[])).0);
            let old = drop(
                "Boots",
                "Rough Greaves",
                "Rare",
                60,
                &[("UnidentifiedItemTier", 3)],
            );
            assert!(judge(&f, &old).0);
            // Chưa nhận dạng tier cao, item level cao, quality: base nào cũng hiện.
            for (key, n, rarity) in [
                ("UnidentifiedItemTier", 3, "Magic"),
                ("UnidentifiedItemTier", 2, "Rare"),
                ("Quality", 10, "Normal"),
                ("ItemLevel", 82, "Rare"),
            ] {
                for a in [66, 75, 81] {
                    let d = drop("Daggers", "Cinquedea", rarity, a, &[(key, n)]);
                    assert!(judge(&f, &d).0, "{key} {n} {rarity} {a}");
                }
            }
        }
        // Dao găm level 61 có crit cao vẫn dùng ở cuối game, dù đã có nhiều base level cao hơn.
        let f = filter(Normal);
        assert!(judge(&f, &drop("Daggers", "Cinquedea", "Rare", 79, &[])).0);
    }

    #[test]
    fn unknown_things_are_never_hidden() {
        for l in [Relaxed, Normal, Strict] {
            let f = filter(l);
            for a in [1, 50, 68, 75, 81] {
                assert_eq!(
                    judge(&f, &drop("Flails", "Iron Flail", "Rare", a, &[])).1,
                    "Runeglass chưa biết món này, có thể là đồ của bản vá mới"
                );
                assert!(judge(&f, &drop("Quest Items", "X", "Normal", a, &[])).0);
                assert!(judge(&f, &drop("Boots", "X", "Unique", a, &[])).0);
            }
            // Base mới của lớp đồ đã biết không bị coi là lỗi thời.
            assert!(judge(&f, &drop("Boots", "New Boots", "Rare", 75, &[])).0);
        }
    }

    #[test]
    fn stricter_never_shows_more() {
        let data = LootData::load(None);
        let [a, b, c] = [Relaxed, Normal, Strict].map(filter);
        let mut shown = [0; 3];
        for (cls, bases) in &data.gear {
            let cls: &'static str = Box::leak(cls.clone().into_boxed_str());
            for x in bases {
                let name: &'static str = Box::leak(x.0.clone().into_boxed_str());
                for rarity in ["Normal", "Magic", "Rare"] {
                    for area in [5, 35, 60, 68, 75, 82] {
                        for more in [
                            ("Quality", 0),
                            ("Quality", 5),
                            ("Sockets", 1),
                            ("UnidentifiedItemTier", 2),
                        ] {
                            let d = drop(cls, name, rarity, area, &[more]);
                            let r = [&a, &b, &c].map(|f| judge(f, &d).0);
                            assert!(
                                r[0] && r[0] >= r[1] && r[1] >= r[2],
                                "{name} {rarity} {area} {more:?} {r:?}"
                            );
                            for i in 0..3 {
                                shown[i] += usize::from(r[i]);
                            }
                        }
                    }
                }
            }
        }
        assert!(shown[0] > shown[1] && shown[1] > shown[2], "{shown:?}");
    }

    #[test]
    fn waystones_and_gems_by_level() {
        let f = filter(Normal);
        let strict = filter(Strict);
        let see = |f: &Rules, t, a| {
            judge(
                f,
                &drop("Waystones", "Waystone", "Rare", a, &[("WaystoneTier", t)]),
            )
            .0
        };
        let map = |t, a| {
            let d = drop("Waystones", "Waystone", "Rare", a, &[("WaystoneTier", t)]);
            judge(&f, &d)
        };
        assert_eq!(map(5, 68).1, "tier cao hơn map đang chơi");
        assert_eq!(map(4, 68).1, "tier còn dùng được");
        assert!((1..=16).all(|t| see(&f, t, 75) && see(&f, t, 82)));
        assert!(!see(&strict, 1, 75) && !see(&strict, 8, 80));
        assert!((12..=16).all(|t| see(&strict, t, 82)));
        let gem = |n, a| {
            judge(
                &f,
                &drop(
                    "Uncut Skill Gems",
                    "Uncut Skill Gem",
                    "Normal",
                    a,
                    &[("GemLevel", n)],
                ),
            )
        };
        assert_eq!(gem(20, 80).1, "từ 150 exalted");
        // Theo giá từng cấp: cấp thấp hiếm người bán có thể đắt hơn cấp cao.
        assert!(gem(18, 10).0 && !gem(18, 80).0);
        assert_eq!(gem(7, 80).1, "từ 3 exalted");
        assert_eq!(gem(9, 80).1, "uncut gem chưa có giá");
    }

    #[test]
    fn uniques_by_base_price() {
        let t: PriceTable = serde_json::from_str(
            r#"{"league":"L","primary":"divine","secondary":null,"rates":{},"updatedAt":"now","entries":[
            {"name":"A","baseType":"Heavy Belt","category":"U","value":9.0,"confidence":9},
            {"name":"B","baseType":"Heavy Belt","category":"U","value":0.01,"confidence":9},
            {"name":"C","baseType":"Fine Belt","category":"U","value":5.0,"confidence":9}]}"#,
        )
        .unwrap();
        let f = read(&build(&LootData::load(None), None, Some(&t), [Normal; 4]));
        let see = |b| judge(&f, &drop("Belts", b, "Unique", 80, &[])).1;
        assert_eq!(
            see("Heavy Belt"),
            "base này có unique đắt, nên nhặt và tra giá"
        );
        assert_eq!(
            see("Fine Belt"),
            "mọi unique của base này đều từ 0.5 divine"
        );
        assert_eq!(see("Rawhide Belt"), "unique");
        // Không có tỷ giá thì không ẩn currency nào.
        let d = drop("Stackable Currency", "Scroll of Wisdom", "Normal", 80, &[]);
        assert!(judge(&f, &d).0);
    }

    #[test]
    fn broken_download_falls_back() {
        assert_eq!(
            LootData::load(Some("{}")).version,
            LootData::load(None).version
        );
    }
}
