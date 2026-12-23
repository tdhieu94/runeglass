//! Tạo chuỗi tìm kiếm (regex) để dán vào ô tìm kiếm stash trong game.
//! Thuần tuý tạo text: người chơi tự copy và dán, app không gõ gì vào game.
//!
//! Cú pháp ô tìm kiếm của game: mỗi cụm trong ngoặc kép là một điều kiện,
//! các cụm cách nhau bằng dấu cách = AND, `|` = OR, `!` ở đầu cụm = loại trừ.

use serde::{Deserialize, Serialize};

/// Giới hạn độ dài ô tìm kiếm stash của PoE1.
pub const POE1_LIMIT: usize = 50;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct RegexSpec {
    /// Loại item có mod chứa một trong các cụm này.
    pub avoid: Vec<String>,
    /// Chỉ giữ item có mod chứa một trong các cụm này.
    pub want: Vec<String>,
    /// Như `want` nhưng đã là regex (các mục chọn sẵn cho vendor, tablet, relic).
    pub want_raw: Vec<String>,
    /// Phải có đủ mọi cụm trong `want` và `want_raw`, không phải chỉ một.
    pub all: bool,
    pub min_quantity: Option<u32>,
    pub min_rarity: Option<u32>,
    pub min_pack_size: Option<u32>,
}

/// Regex khớp số nguyên >= n (dạng thập phân, tối đa 3 chữ số kiểu % trên map).
/// Dùng `.` thay `\d` cho ngắn, vì luôn đứng giữa hai mốc cố định (`+` và `%`).
pub fn at_least(n: u32) -> Option<String> {
    if n == 0 {
        return None;
    }
    let s = n.to_string();
    // Bỏ số 0 ở cuối cho regex ngắn hơn: >= 80 là "[89]." thay vì "9.|8[0-9]".
    let t = s.trim_end_matches('0');
    let zeros = s.len() - t.len();
    let mut parts = Vec::new();
    for (i, c) in t.char_indices() {
        let d = c.to_digit(10).unwrap();
        let last = i + 1 == t.len();
        let rest = t.len() - i - 1 + zeros;
        let lo = if last { d } else { d + 1 };
        if lo > 9 {
            continue;
        }
        let class = match lo {
            9 => "9".to_string(),
            8 => "[89]".to_string(),
            _ => format!("[{lo}-9]"),
        };
        parts.push(format!("{}{}{}", &t[..i], class, ".".repeat(rest)));
    }
    // Số có nhiều chữ số hơn luôn lớn hơn (giá trị % trên map tối đa 3 chữ số).
    for extra in s.len() + 1..=3 {
        parts.push(".".repeat(extra));
    }
    Some(format!("({})", parts.join("|")))
}

fn escape(p: &str) -> String {
    let mut out = String::new();
    for c in p.trim().to_lowercase().chars() {
        match c {
            '"' => {}
            '.' | '+' | '*' | '?' | '(' | ')' | '[' | ']' | '{' | '}' | '|' | '\\' | '^' | '$' => {
                out.push('\\');
                out.push(c);
            }
            _ => out.push(c),
        }
    }
    out
}

fn escaped(list: &[String]) -> Vec<String> {
    list.iter()
        .map(|p| escape(p))
        .filter(|p| !p.is_empty())
        .collect()
}

fn alternation(items: Vec<String>) -> Option<String> {
    (!items.is_empty()).then(|| items.join("|"))
}

pub fn build(spec: &RegexSpec) -> String {
    let mut terms = Vec::new();
    if let Some(a) = alternation(escaped(&spec.avoid)) {
        terms.push(format!("\"!{a}\""));
    }
    let mut want = escaped(&spec.want);
    want.extend(
        spec.want_raw
            .iter()
            .map(|p| p.replace('"', ""))
            .filter(|p| !p.is_empty()),
    );
    if spec.all {
        terms.extend(want.iter().map(|w| format!("\"{w}\"")));
    } else if let Some(w) = alternation(want) {
        terms.push(format!("\"{w}\""));
    }
    for (key, v) in [
        ("tity: .", spec.min_quantity),
        ("rity: .", spec.min_rarity),
        ("ze: .", spec.min_pack_size),
    ] {
        if let Some(r) = v.and_then(at_least) {
            terms.push(format!("\"{key}{r}%\""));
        }
    }
    terms.join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn matches_at_least(n: u32, x: u32) -> bool {
        // Kiểm tra thủ công regex `at_least` bằng cách duyệt từng nhánh.
        let r = at_least(n).unwrap();
        let body = &r[1..r.len() - 1];
        let xs = x.to_string();
        body.split('|').any(|alt| {
            let mut chars = xs.chars();
            let mut pat = alt.chars().peekable();
            while let Some(p) = pat.next() {
                let Some(c) = chars.next() else { return false };
                match p {
                    '.' => {}
                    '[' => {
                        let lo = pat.next().unwrap();
                        let next = pat.next().unwrap();
                        let hi = if next == '-' {
                            let h = pat.next().unwrap();
                            pat.next();
                            h
                        } else {
                            pat.next();
                            next
                        };
                        if c < lo || c > hi {
                            return false;
                        }
                    }
                    d => {
                        if c != d {
                            return false;
                        }
                    }
                }
            }
            chars.next().is_none()
        })
    }

    #[test]
    fn at_least_is_exact() {
        for n in [1, 7, 9, 10, 19, 20, 67, 80, 99, 100, 101, 110, 150, 199] {
            for x in 0..1000 {
                assert_eq!(
                    matches_at_least(n, x),
                    x >= n,
                    "n={n} x={x} re={:?}",
                    at_least(n)
                );
            }
        }
        assert_eq!(at_least(67).unwrap(), "([7-9].|6[7-9]|...)");
        assert_eq!(at_least(0), None);
    }

    #[test]
    fn builds_combined_search() {
        let spec = RegexSpec {
            avoid: vec!["Reflect".into(), " ".into(), "cannot regen".into()],
            want: vec![],
            min_quantity: Some(80),
            min_rarity: None,
            min_pack_size: Some(0),
            ..Default::default()
        };
        assert_eq!(
            build(&spec),
            "\"!reflect|cannot regen\" \"tity: .([89].|...)%\""
        );
        let spec = RegexSpec {
            want: vec!["+1 to (level)".into(), "\"quoted\"".into()],
            ..Default::default()
        };
        assert_eq!(build(&spec), "\"\\+1 to \\(level\\)|quoted\"");
        assert_eq!(build(&RegexSpec::default()), "");
        let mut spec = RegexSpec {
            want: vec!["Spirit".into()],
            want_raw: vec!["sed mov".into(), "(-\\w){3}".into(), "\"".into()],
            ..Default::default()
        };
        assert_eq!(build(&spec), "\"spirit|sed mov|(-\\w){3}\"");
        spec.all = true;
        assert_eq!(build(&spec), "\"spirit\" \"sed mov\" \"(-\\w){3}\"");
    }
}
