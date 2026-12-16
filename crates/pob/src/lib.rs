//! Đọc mã chia sẻ Path of Building (PoB1 và PoB2) thành bản tóm tắt build.
//!
//! Mã chia sẻ = XML nén zlib, mã hoá base64 kiểu URL (`-`/`_`). Crate này chỉ giải mã
//! dữ liệu người dùng tự dán vào; không đọc gì từ game.

use base64::Engine;
use serde::{Deserialize, Serialize};
use std::io::Read;

/// Giới hạn kích thước XML sau giải nén, tránh mã độc làm tràn bộ nhớ.
const MAX_XML: u64 = 16 << 20;

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum PobError {
    #[error("mã PoB không phải base64 hợp lệ")]
    Base64,
    #[error("không giải nén được mã PoB")]
    Inflate,
    #[error("XML của PoB không hợp lệ: {0}")]
    Xml(String),
    #[error("không tìm thấy thông tin build trong mã PoB")]
    NoBuild,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PobGame {
    Poe1,
    Poe2,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Gem {
    pub name: String,
    pub level: u32,
    pub quality: u32,
    pub enabled: bool,
    pub support: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SkillGroup {
    pub label: Option<String>,
    pub slot: Option<String>,
    pub enabled: bool,
    pub gems: Vec<Gem>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BuildItem {
    pub slot: String,
    pub rarity: String,
    pub name: String,
    pub base_type: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Build {
    pub game: PobGame,
    pub level: u32,
    pub class_name: String,
    pub ascendancy: Option<String>,
    pub main_skill: Option<String>,
    pub skills: Vec<SkillGroup>,
    pub items: Vec<BuildItem>,
}

/// Giải mã base64 + zlib thành XML.
pub fn decode_xml(code: &str) -> Result<String, PobError> {
    let cleaned: String = code
        .trim()
        .chars()
        .filter(|c| !c.is_whitespace())
        .map(|c| match c {
            '-' => '+',
            '_' => '/',
            c => c,
        })
        .collect();
    let bytes = base64::engine::general_purpose::STANDARD_NO_PAD
        .decode(cleaned.trim_end_matches('='))
        .map_err(|_| PobError::Base64)?;
    let mut xml = String::new();
    flate2::read::ZlibDecoder::new(&bytes[..])
        .take(MAX_XML)
        .read_to_string(&mut xml)
        .map_err(|_| PobError::Inflate)?;
    Ok(xml)
}

/// Mã hoá XML thành mã chia sẻ (dùng cho test và xuất lại).
pub fn encode_xml(xml: &str) -> String {
    use std::io::Write;
    let mut e = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::default());
    e.write_all(xml.as_bytes()).expect("ghi vào Vec không lỗi");
    let bytes = e.finish().expect("nén vào Vec không lỗi");
    base64::engine::general_purpose::URL_SAFE.encode(bytes)
}

/// Đổi link chia sẻ phổ biến thành địa chỉ trả về mã thô; None nếu không nhận ra.
pub fn raw_url(link: &str) -> Option<String> {
    let l = link.trim().trim_end_matches('/');
    let rest = l
        .strip_prefix("https://")
        .or_else(|| l.strip_prefix("http://"))?;
    let rest = rest.strip_prefix("www.").unwrap_or(rest);
    let (host, path) = rest.split_once('/')?;
    let id = path.trim_start_matches("raw/").trim_end_matches("/raw");
    let valid = |s: &str| {
        !s.is_empty()
            && s.chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
    };
    match host {
        "pobb.in" if valid(id) => Some(format!("https://pobb.in/{id}/raw")),
        "pastebin.com" if valid(id) => Some(format!("https://pastebin.com/raw/{id}")),
        "poe.ninja" => {
            let id = path.strip_prefix("pob/")?.trim_start_matches("raw/");
            valid(id).then(|| format!("https://poe.ninja/pob/raw/{id}"))
        }
        _ => None,
    }
}

fn attr_u32(n: roxmltree::Node, name: &str) -> u32 {
    n.attribute(name).and_then(|v| v.parse().ok()).unwrap_or(0)
}

fn attr_bool(n: roxmltree::Node, name: &str) -> bool {
    n.attribute(name) != Some("false")
}

fn non_empty(s: Option<&str>) -> Option<String> {
    s.map(str::trim)
        .filter(|s| !s.is_empty() && *s != "None")
        .map(String::from)
}

fn child<'a, 'i>(n: roxmltree::Node<'a, 'i>, tag: &str) -> Option<roxmltree::Node<'a, 'i>> {
    n.children().find(|c| c.has_tag_name(tag))
}

/// Tập đang dùng (SkillSet/ItemSet) hoặc chính node cha với định dạng cũ.
fn active_set<'a, 'i>(
    parent: roxmltree::Node<'a, 'i>,
    set_tag: &str,
    active_attr: &str,
) -> roxmltree::Node<'a, 'i> {
    let active = parent.attribute(active_attr).unwrap_or("1");
    let sets: Vec<_> = parent
        .children()
        .filter(|c| c.has_tag_name(set_tag))
        .collect();
    sets.iter()
        .find(|s| s.attribute("id") == Some(active))
        .or(sets.first())
        .copied()
        .unwrap_or(parent)
}

fn parse_gem(g: roxmltree::Node) -> Gem {
    let name = g
        .attribute("nameSpec")
        .or(g.attribute("skillId"))
        .unwrap_or("")
        .to_string();
    let gem_id = g.attribute("gemId").unwrap_or("");
    let skill_id = g.attribute("skillId").unwrap_or("");
    let support =
        gem_id.contains("Support") || skill_id.starts_with("Support") || name.ends_with(" Support");
    Gem {
        name,
        level: attr_u32(g, "level"),
        quality: attr_u32(g, "quality"),
        enabled: attr_bool(g, "enabled"),
        support,
    }
}

/// Lấy rarity, tên, base từ text item của PoB ("Rarity: UNIQUE\nTên\nBase\n…").
fn parse_item_text(text: &str) -> (String, String, String) {
    let lines: Vec<&str> = text
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect();
    let mut it = lines.iter().skip_while(|l| !l.starts_with("Rarity: "));
    let rarity = it
        .next()
        .map(|l| l["Rarity: ".len()..].trim().to_lowercase())
        .unwrap_or_default();
    let first = it.next().map(|s| s.to_string()).unwrap_or_default();
    let has_base = matches!(rarity.as_str(), "rare" | "unique" | "relic");
    if has_base {
        let base = it.next().map(|s| s.to_string()).unwrap_or_default();
        (rarity, first, base)
    } else {
        (rarity, first.clone(), first)
    }
}

pub fn parse_xml(xml: &str) -> Result<Build, PobError> {
    let doc = roxmltree::Document::parse(xml).map_err(|e| PobError::Xml(e.to_string()))?;
    let root = doc.root_element();
    let game = if root.tag_name().name().ends_with('2') {
        PobGame::Poe2
    } else {
        PobGame::Poe1
    };
    let b = child(root, "Build").ok_or(PobError::NoBuild)?;

    let mut skills = Vec::new();
    // mainActiveSkill của từng nhóm (1-based), song song với `skills`.
    let mut mains = Vec::new();
    if let Some(s) = child(root, "Skills") {
        let set = active_set(s, "SkillSet", "activeSkillSet");
        for sk in set.children().filter(|c| c.has_tag_name("Skill")) {
            mains.push(attr_u32(sk, "mainActiveSkill").max(1) as usize);
            skills.push(SkillGroup {
                label: non_empty(sk.attribute("label")),
                slot: non_empty(sk.attribute("slot")),
                enabled: attr_bool(sk, "enabled"),
                gems: sk
                    .children()
                    .filter(|c| c.has_tag_name("Gem"))
                    .map(parse_gem)
                    .collect(),
            });
        }
    }

    // Kỹ năng chính: nhóm thứ mainSocketGroup, gem active thứ mainActiveSkill trong nhóm.
    let main_skill = {
        let gi = attr_u32(b, "mainSocketGroup").max(1) as usize - 1;
        skills.get(gi).and_then(|g| {
            let actives: Vec<&Gem> = g.gems.iter().filter(|x| !x.support && x.enabled).collect();
            let ai = mains.get(gi).copied().unwrap_or(1) - 1;
            actives
                .get(ai)
                .or(actives.first())
                .map(|x| x.name.clone())
                .or_else(|| g.label.clone())
        })
    };

    let mut items = Vec::new();
    if let Some(it) = child(root, "Items") {
        let texts: std::collections::HashMap<&str, String> = it
            .children()
            .filter(|c| c.has_tag_name("Item"))
            .filter_map(|c| {
                let text: String = c
                    .children()
                    .filter(|t| t.is_text())
                    .filter_map(|t| t.text())
                    .collect();
                Some((c.attribute("id")?, text))
            })
            .collect();
        let set = active_set(it, "ItemSet", "activeItemSet");
        for slot in set.children().filter(|c| c.has_tag_name("Slot")) {
            let (Some(name), Some(id)) = (slot.attribute("name"), slot.attribute("itemId")) else {
                continue;
            };
            if id == "0" {
                continue;
            }
            if let Some(text) = texts.get(id) {
                let (rarity, iname, base) = parse_item_text(text);
                if iname.is_empty() {
                    continue;
                }
                items.push(BuildItem {
                    slot: name.to_string(),
                    rarity,
                    name: iname,
                    base_type: base,
                });
            }
        }
    }

    Ok(Build {
        game,
        level: attr_u32(b, "level"),
        class_name: b.attribute("className").unwrap_or("").to_string(),
        ascendancy: non_empty(b.attribute("ascendClassName")),
        main_skill,
        skills,
        items,
    })
}

/// Giải mã mã chia sẻ PoB thành build.
pub fn parse_code(code: &str) -> Result<Build, PobError> {
    parse_xml(&decode_xml(code)?)
}
