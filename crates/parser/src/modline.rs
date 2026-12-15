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

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ModLine {
    /// Dòng gốc, đã bỏ hậu tố như "(implicit)".
    pub text: String,
    /// Dòng với mọi con số thay bằng `#`, ví dụ `+#% to Fire Resistance`.
    /// Dùng để khớp với danh sách stat của trade API.
    pub template: String,
    pub values: Vec<f64>,
    pub kind: ModKind,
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
        let (template, values) = templatize(text);
        ModLine {
            text: text.to_string(),
            template,
            values,
            kind,
        }
    }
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
    fn reads_suffix_and_ranges() {
        let m = ModLine::parse("Adds 5 to 10.5 Fire Damage (rune)");
        assert_eq!(m.template, "Adds # to # Fire Damage");
        assert_eq!(m.values, vec![5.0, 10.5]);
        assert_eq!(m.kind, ModKind::Rune);
        assert_eq!(m.text, "Adds 5 to 10.5 Fire Damage");
    }
}
