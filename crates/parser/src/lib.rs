//! Đọc đoạn text mà Path of Exile 1/2 đưa vào clipboard khi người chơi nhấn Ctrl+C
//! trên một item. Crate này không đụng tới game: nó chỉ nhận một chuỗi text.
//!
//! Định dạng (rút gọn):
//! ```text
//! Item Class: Rings
//! Rarity: Rare
//! Rapture Band
//! Amethyst Ring
//! --------
//! Item Level: 81
//! --------
//! +38% to Fire Resistance
//! ```

use serde::{Deserialize, Serialize};

pub mod bases;
pub mod mapwarn;
mod modline;
mod pseudo;
pub mod stashregex;

pub use modline::{Affix, AffixKind, ModKind, ModLine};
pub use pseudo::{pseudo_stats, PseudoStat};

const SEPARATOR: &str = "--------";

/// Game nào đã sinh ra đoạn text. Parser không tự đoán được chắc chắn,
/// nên app truyền vào dựa trên tên cửa sổ game đang ở foreground.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Game {
    Poe1,
    Poe2,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Rarity {
    Normal,
    Magic,
    Rare,
    Unique,
    Currency,
    Gem,
    DivinationCard,
    Other,
}

impl Rarity {
    fn from_text(s: &str) -> Self {
        match s.trim() {
            "Normal" => Rarity::Normal,
            "Magic" => Rarity::Magic,
            "Rare" => Rarity::Rare,
            "Unique" => Rarity::Unique,
            "Currency" => Rarity::Currency,
            "Gem" => Rarity::Gem,
            "Divination Card" => Rarity::DivinationCard,
            _ => Rarity::Other,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ParsedItem {
    pub game: Game,
    pub item_class: String,
    pub rarity: Rarity,
    /// Tên riêng (rare/unique). Với normal/magic/currency thì trùng `base_type`.
    pub name: String,
    pub base_type: String,
    pub item_level: Option<u32>,
    pub quality: Option<u32>,
    pub stack_size: Option<(u32, u32)>,
    pub gem_level: Option<u32>,
    pub corrupted: bool,
    pub unidentified: bool,
    pub mirrored: bool,
    /// Ảnh hưởng / dấu đặc biệt của PoE1: "Shaper", "Elder", "Synthesised", "Fractured"…
    #[serde(default)]
    pub influences: Vec<String>,
    /// Chỉ số game đã tính sẵn cho món (gồm dòng cục bộ và quality).
    #[serde(default)]
    pub props: Props,
    pub mods: Vec<ModLine>,
}

/// Chỉ số ở đầu bản mô tả. Sát thương là trung bình mỗi đòn; 0 là món không có chỉ số đó.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Props {
    pub physical: f64,
    pub elemental: f64,
    pub chaos: f64,
    /// Số đòn mỗi giây.
    pub speed: f64,
    pub armour: f64,
    pub evasion: f64,
    pub energy_shield: f64,
    /// Số ổ rune, hoặc số ổ support của gem.
    pub sockets: u32,
}

impl Props {
    fn read(&mut self, line: &str) {
        let Some((key, text)) = line.split_once(':') else {
            return;
        };
        let nums = ModLine::parse(&text.replace(',', "")).values;
        // "10-20 (augmented), 1-50 (augmented)": mỗi cặp là một hệ.
        let hit = nums.iter().sum::<f64>() / 2.0;
        let one = nums.first().copied().unwrap_or(0.0);
        match key.trim() {
            "Physical Damage" => self.physical = hit,
            "Elemental Damage" | "Fire Damage" | "Cold Damage" | "Lightning Damage" => {
                self.elemental += hit
            }
            "Chaos Damage" => self.chaos = hit,
            "Attacks per Second" => self.speed = one,
            "Armour" => self.armour = one,
            "Evasion Rating" => self.evasion = one,
            "Energy Shield" => self.energy_shield = one,
            "Sockets" => {
                self.sockets = text.chars().filter(|c| c.is_ascii_alphabetic()).count() as u32
            }
            _ => {}
        }
    }
}

/// Dòng "<X> Item" đứng riêng một section (PoE1).
const INFLUENCES: &[&str] = &[
    "Shaper",
    "Elder",
    "Crusader",
    "Hunter",
    "Redeemer",
    "Warlord",
    "Searing Exarch",
    "Eater of Worlds",
    "Synthesised",
    "Fractured",
];

/// Tiền tố game gắn vào base type nhưng không phải tên base trên trade.
const BASE_PREFIXES: &[&str] = &["Superior ", "Synthesised ", "Blighted ", "Blight-ravaged "];

fn clean_base(s: &str) -> String {
    let mut s = s;
    while let Some(p) = BASE_PREFIXES.iter().find(|p| s.starts_with(**p)) {
        s = &s[p.len()..];
    }
    s.to_string()
}

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum ParseError {
    #[error("text không phải item của Path of Exile (thiếu dòng 'Item Class:' hoặc 'Rarity:')")]
    NotAnItem,
    #[error("thiếu tên item sau dòng Rarity")]
    MissingName,
}

/// Các dòng "Key: value" thuộc phần thuộc tính, không phải mod.
const PROPERTY_PREFIXES: &[&str] = &[
    "Item Level:",
    "Quality",
    "Stack Size:",
    "Level:",
    "Requirements:",
    "Requires:",
    "Str:",
    "Dex:",
    "Int:",
    "Sockets:",
    "Armour:",
    "Evasion Rating:",
    "Energy Shield:",
    "Block chance:",
    "Physical Damage:",
    "Elemental Damage:",
    "Fire Damage:",
    "Cold Damage:",
    "Lightning Damage:",
    "Chaos Damage:",
    "Critical Hit Chance:",
    "Critical Strike Chance:",
    "Attacks per Second:",
    "Reload Time:",
    "Spirit:",
    "Charm Slots:",
    "Limited to:",
    "Radius:",
    "Waystone Tier:",
    "Map Tier:",
    "Item Quantity:",
    "Item Rarity:",
    "Monster Pack Size:",
    "Revives Available:",
    "Monster Level:",
    "Cost:",
    "Cast Time:",
    "Experience:",
    "Note:",
    // Thuộc tính flask/charm/tincture (không có dấu ":").
    "Recovers ",
    "Consumes ",
    "Currently has ",
    "Lasts ",
];

/// Những section chỉ là chữ mô tả, không phải mod.
const FLAVOUR_HINTS: &[&str] = &[
    "Place into an allocated",
    "Right click to",
    "Right-click to",
    "Can be used in",
    "Travel to this Map",
    "Shift click to unstack",
    "Use this to",
];

pub fn parse_item(text: &str, game: Game) -> Result<ParsedItem, ParseError> {
    let text = text.replace("\r\n", "\n");
    let sections: Vec<Vec<&str>> = text
        .split(SEPARATOR)
        .map(|s| s.lines().map(str::trim).filter(|l| !l.is_empty()).collect())
        .filter(|s: &Vec<&str>| !s.is_empty())
        .collect();

    let header = sections.first().ok_or(ParseError::NotAnItem)?;
    let mut item_class = String::new();
    let mut rarity = None;
    let mut name_lines = Vec::new();
    for line in header {
        if let Some(v) = line.strip_prefix("Item Class:") {
            item_class = v.trim().to_string();
        } else if let Some(v) = line.strip_prefix("Rarity:") {
            rarity = Some(Rarity::from_text(v));
        } else if rarity.is_some() {
            name_lines.push(*line);
        }
    }
    let rarity = rarity.ok_or(ParseError::NotAnItem)?;
    if item_class.is_empty() {
        return Err(ParseError::NotAnItem);
    }
    let (name, base_type) = match name_lines.as_slice() {
        [] => return Err(ParseError::MissingName),
        // Item magic chỉ có một dòng tên gồm prefix + base + suffix.
        [only] if rarity == Rarity::Magic => (
            only.to_string(),
            bases::magic_base(game, &clean_base(only))
                .map(str::to_string)
                .unwrap_or_else(|| clean_base(only)),
        ),
        [only] if matches!(rarity, Rarity::Normal | Rarity::Rare) => {
            (only.to_string(), clean_base(only))
        }
        [only] => (only.to_string(), only.to_string()),
        [n, b, ..] => (n.to_string(), clean_base(b)),
    };

    let mut item = ParsedItem {
        game,
        item_class,
        rarity,
        name,
        base_type,
        item_level: None,
        quality: None,
        stack_size: None,
        gem_level: None,
        corrupted: false,
        unidentified: false,
        mirrored: false,
        influences: Vec::new(),
        props: Props::default(),
        mods: Vec::new(),
    };

    for section in sections.iter().skip(1) {
        let mut is_property_section = false;
        for line in section {
            if let Some(v) = line.strip_prefix("Item Level:") {
                item.item_level = first_number(v);
                is_property_section = true;
            } else if line.starts_with("Quality") && line.contains(':') {
                item.quality = line.split(':').nth(1).and_then(first_number);
                is_property_section = true;
            } else if let Some(v) = line.strip_prefix("Stack Size:") {
                item.stack_size = parse_stack(v);
                is_property_section = true;
            } else if let Some(v) = line.strip_prefix("Level:") {
                // PoE1 có thêm "Level:" trong phần Requirements; chỉ lấy dòng đầu.
                if item.rarity == Rarity::Gem && item.gem_level.is_none() {
                    item.gem_level = first_number(v);
                }
                is_property_section = true;
            } else if PROPERTY_PREFIXES.iter().any(|p| line.starts_with(p)) {
                item.props.read(line);
                is_property_section = true;
            }
        }
        if is_property_section {
            continue;
        }
        match section.as_slice() {
            ["Corrupted"] => {
                item.corrupted = true;
                continue;
            }
            ["Unidentified"] => {
                item.unidentified = true;
                continue;
            }
            ["Mirrored"] => {
                item.mirrored = true;
                continue;
            }
            ["Split"] | ["Unmodifiable"] => continue,
            _ => {}
        }
        let influence_lines: Vec<&str> = section
            .iter()
            .filter_map(|l| l.strip_suffix(" Item"))
            .filter(|n| INFLUENCES.contains(n))
            .collect();
        if !influence_lines.is_empty() && influence_lines.len() == section.len() {
            item.influences
                .extend(influence_lines.iter().map(|s| s.to_string()));
            continue;
        }
        if section
            .iter()
            .any(|l| FLAVOUR_HINTS.iter().any(|h| l.starts_with(h)))
        {
            continue;
        }
        // Flavour text của unique thường không có chữ số; mod gần như luôn có.
        let looks_like_mods = section
            .iter()
            .any(|l| l.chars().any(|c| c.is_ascii_digit()))
            || section
                .iter()
                .any(|l| ModLine::parse(l).kind != ModKind::Explicit);
        if !looks_like_mods {
            continue;
        }
        // Bản mô tả nâng cao: dòng `{ … }` là tiêu đề affix cho các dòng mod theo sau;
        // dòng nằm gọn trong ngoặc là chú thích (reminder text), bỏ qua.
        let mut affix = None;
        for l in section {
            if let Some(a) = Affix::parse_header(l) {
                affix = Some(a);
                continue;
            }
            if l.starts_with('(') && l.ends_with(')') {
                continue;
            }
            let mut m = ModLine::parse(l);
            m.affix = affix.clone();
            item.mods.push(m);
        }
    }

    Ok(item)
}

fn first_number(s: &str) -> Option<u32> {
    let digits: String = s
        .chars()
        .skip_while(|c| !c.is_ascii_digit())
        .take_while(|c| c.is_ascii_digit())
        .collect();
    digits.parse().ok()
}

fn parse_stack(s: &str) -> Option<(u32, u32)> {
    let cleaned: String = s
        .chars()
        .filter(|c| *c != ',' && *c != '.' && *c != ' ')
        .collect();
    let (a, b) = cleaned.split_once('/')?;
    Some((a.parse().ok()?, b.parse().ok()?))
}
