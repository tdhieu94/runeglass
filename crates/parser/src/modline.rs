use serde::{Deserialize, Serialize};

/// Nguồn gốc của một dòng mod, đọc từ hậu tố trong ngoặc mà game in ra.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ModKind {
    Explicit,
    Implicit,
    Enchant,
    Rune,
    Crafted,
    Fractured,
    Desecrated,
}

/// Loại affix đọc từ dòng tiêu đề `{ … }` của bản mô tả nâng cao (Ctrl+Alt+C).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AffixKind {
    Prefix,
    Suffix,
    Implicit,
    Unique,
    Other,
}

/// Thông tin affix của một dòng mod: loại, tên affix, tier (theo cách game đánh số).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Affix {
    pub kind: AffixKind,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tier: Option<u32>,
}

impl Affix {
    /// Đọc dòng `{ Prefix Modifier "Hale" (Tier: 8) — Life }`. Không phải tiêu đề thì trả None.
    pub fn parse_header(line: &str) -> Option<Affix> {
        let inner = line.trim().strip_prefix('{')?.strip_suffix('}')?.trim();
        let head = inner.split(['—', '–']).next().unwrap_or(inner).trim();
        let lower = head.to_ascii_lowercase();
        let kind = if lower.starts_with("prefix") {
            AffixKind::Prefix
        } else if lower.starts_with("suffix") {
            AffixKind::Suffix
        } else if lower.starts_with("implicit") {
            AffixKind::Implicit
        } else if lower.starts_with("unique") {
            AffixKind::Unique
        } else {
            AffixKind::Other
        };
        let name = head
            .split('"')
            .nth(1)
            .map(|n| n.trim().to_string())
            .unwrap_or_default();
        let tier = head
            .find("Tier:")
            .or_else(|| head.find("Rank:"))
            .and_then(|i| {
                head[i + 5..]
                    .trim_start()
                    .chars()
                    .take_while(|c| c.is_ascii_digit())
                    .collect::<String>()
                    .parse()
                    .ok()
            });
        Some(Affix { kind, name, tier })
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ModLine {
    /// Dòng gốc, đã bỏ hậu tố như "(implicit)".
    pub text: String,
    /// Dòng với mọi con số thay bằng `#`, ví dụ `+#% to Fire Resistance`.
    /// Dùng để khớp với danh sách stat của trade API.
    pub template: String,
    pub values: Vec<f64>,
    pub kind: ModKind,
    /// Khoảng roll của từng giá trị (chỉ có ở bản mô tả nâng cao), cùng thứ tự với `values`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub ranges: Vec<[f64; 2]>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub affix: Option<Affix>,
}

const SUFFIXES: &[(&str, ModKind)] = &[
    ("(implicit)", ModKind::Implicit),
    ("(enchant)", ModKind::Enchant),
    ("(rune)", ModKind::Rune),
    ("(crafted)", ModKind::Crafted),
    ("(fractured)", ModKind::Fractured),
    ("(desecrated)", ModKind::Desecrated),
];

impl ModLine {
    pub fn parse(line: &str) -> Self {
        let mut text = line.trim();
        let mut kind = ModKind::Explicit;
        for (suffix, k) in SUFFIXES {
            if let Some(rest) = text.strip_suffix(suffix) {
                text = rest.trim_end();
                kind = *k;
                break;
            }
        }
        let (plain, ranges) = strip_ranges(text);
        let (template, values) = templatize(&plain);
        // Chỉ giữ khoảng roll khi khớp đủ số giá trị, tránh lệch thứ tự.
        let ranges = if ranges.len() == values.len() {
            ranges
        } else {
            Vec::new()
        };
        ModLine {
            text: plain,
            template,
            values,
            kind,
            ranges,
            affix: None,
        }
    }
}

/// Bỏ khoảng roll kiểu `28(25-34)` của bản mô tả nâng cao: trả về text như bản thường
/// (`28`) và các khoảng [min, max] theo thứ tự xuất hiện.
fn strip_ranges(s: &str) -> (String, Vec<[f64; 2]>) {
    let mut out = String::with_capacity(s.len());
    let mut ranges = Vec::new();
    let mut rest = s;
    while let Some(open) = rest.find('(') {
        let before = &rest[..open];
        let after = &rest[open + 1..];
        let ends_with_digit = before.chars().last().is_some_and(|c| c.is_ascii_digit());
        let parsed = after.find(')').and_then(|close| {
            let body = &after[..close];
            // "25-34", "-10--5", "0.5-1.2"
            let split = body
                .char_indices()
                .skip(1)
                .find(|&(i, c)| c == '-' && body[..i].ends_with(|d: char| d.is_ascii_digit()))?
                .0;
            let lo: f64 = body[..split].trim().parse().ok()?;
            let hi: f64 = body[split + 1..].trim().parse().ok()?;
            Some((close, lo, hi))
        });
        match parsed {
            Some((close, lo, hi)) if ends_with_digit => {
                out.push_str(before);
                ranges.push([lo, hi]);
                rest = &after[close + 1..];
            }
            _ => {
                out.push_str(&rest[..=open]);
                rest = after;
            }
        }
    }
    out.push_str(rest);
    (out, ranges)
}

/// Thay mọi số (kể cả số thập phân) bằng `#` và trả về các giá trị đã gặp.
fn templatize(s: &str) -> (String, Vec<f64>) {
    let mut out = String::with_capacity(s.len());
    let mut values = Vec::new();
    let chars: Vec<char> = s.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        if chars[i].is_ascii_digit() {
            let start = i;
            while i < chars.len()
                && (chars[i].is_ascii_digit()
                    || (chars[i] == '.' && i + 1 < chars.len() && chars[i + 1].is_ascii_digit()))
            {
                i += 1;
            }
            let num: String = chars[start..i].iter().collect();
            if let Ok(v) = num.parse::<f64>() {
                values.push(v);
            }
            out.push('#');
        } else {
            out.push(chars[i]);
            i += 1;
        }
    }
    (out, values)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn templatizes_resistance() {
        let m = ModLine::parse("+38% to Fire Resistance");
        assert_eq!(m.template, "+#% to Fire Resistance");
        assert_eq!(m.values, vec![38.0]);
        assert_eq!(m.kind, ModKind::Explicit);
    }

    #[test]
    fn strips_advanced_ranges() {
        let m = ModLine::parse("+28(25-34) to maximum Life");
        assert_eq!(m.text, "+28 to maximum Life");
        assert_eq!(m.template, "+# to maximum Life");
        assert_eq!(m.ranges, vec![[25.0, 34.0]]);
        let m = ModLine::parse("Adds 3(2-4) to 7(6-9) Fire Damage to Attacks");
        assert_eq!(m.values, vec![3.0, 7.0]);
        assert_eq!(m.ranges, vec![[2.0, 4.0], [6.0, 9.0]]);
        let m = ModLine::parse("12(10-15)% increased Rarity of Items found (implicit)");
        assert_eq!(m.kind, ModKind::Implicit);
        assert_eq!(m.ranges, vec![[10.0, 15.0]]);
        let m = ModLine::parse("-8(-10--5)% to Chaos Resistance");
        assert_eq!(m.ranges, vec![[-10.0, -5.0]]);
        // Ngoặc không phải khoảng roll thì giữ nguyên.
        let m = ModLine::parse("Grants Skill: Level 12 Spark (x2)");
        assert!(m.ranges.is_empty());
    }

    #[test]
    fn reads_affix_header() {
        let a = Affix::parse_header("{ Prefix Modifier \"Hale\" (Tier: 8) — Life }").unwrap();
        assert_eq!(a.kind, AffixKind::Prefix);
        assert_eq!(a.name, "Hale");
        assert_eq!(a.tier, Some(8));
        let a = Affix::parse_header(
            "{ Suffix Modifier \"of the Kiln\" (Tier: 1) — Elemental, Fire, Resistance }",
        )
        .unwrap();
        assert_eq!((a.kind, a.tier), (AffixKind::Suffix, Some(1)));
        let a = Affix::parse_header("{ Implicit Modifier — Elemental }").unwrap();
        assert_eq!((a.kind, a.tier), (AffixKind::Implicit, None));
        assert!(Affix::parse_header("+28 to maximum Life").is_none());
    }

    #[test]
    fn reads_suffix_and_ranges() {
        let m = ModLine::parse("Adds 5 to 10.5 Fire Damage (rune)");
        assert_eq!(m.template, "Adds # to # Fire Damage");
        assert_eq!(m.values, vec![5.0, 10.5]);
        assert_eq!(m.kind, ModKind::Rune);
        assert_eq!(m.text, "Adds 5 to 10.5 Fire Damage");
    }
}
