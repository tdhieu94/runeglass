use serde::Deserialize;
use std::collections::{HashMap, HashSet};

use runeglass_parser::ModLine;

/// Id của stat và giá trị phải trùng ở từng vị trí (None là số để lọc).
type LooseStat = (String, Vec<Option<f64>>);

/// Ánh xạ template mod (`+#% to Fire Resistance`) + loại (explicit, implicit…)
/// sang stat id của trade API, dựng từ `/api/trade(2)/data/stats`.
#[derive(Debug, Default)]
pub struct StatIndex {
    by_key: HashMap<(String, String), String>,
    /// Dòng có số viết cứng trên trang trade ("fire 2 additional Projectiles") hoặc khác số ít, số nhiều.
    loose: HashMap<(String, String), Vec<LooseStat>>,
    ids: HashSet<String>,
}

/// Dạng so lỏng của một dòng: khoá và giá trị từng số. "an additional X" là một X.
fn loose_key(text: &str) -> (String, Vec<Option<f64>>) {
    const ONE: &str = "\u{1}";
    let text = text.replace("an additional ", &format!("{ONE} additional "));
    let mut values = Vec::new();
    let mut key = String::new();
    for word in text.split_whitespace() {
        if word == ONE {
            values.push(None);
            key += "# ";
            continue;
        }
        let m = ModLine::parse(word);
        let mut numbers = m.values.iter();
        for _ in m.template.matches('#') {
            // "#" có sẵn trong chữ của trang trade thì không có giá trị.
            values.push(if word.contains('#') {
                None
            } else {
                numbers.next().copied()
            });
        }
        key += m
            .template
            .to_lowercase()
            .trim_start_matches('+')
            .trim_end_matches('s');
        key += " ";
    }
    (key, values)
}

#[derive(Deserialize)]
struct StatsResponse {
    result: Vec<StatGroup>,
}

#[derive(Deserialize)]
struct StatGroup {
    entries: Vec<StatEntry>,
}

#[derive(Deserialize)]
struct StatEntry {
    id: String,
    text: String,
    #[serde(rename = "type")]
    kind: String,
}

impl StatIndex {
    pub fn from_json(json: &str) -> Result<Self, serde_json::Error> {
        let resp: StatsResponse = serde_json::from_str(json)?;
        let mut by_key = HashMap::new();
        let mut loose: HashMap<_, Vec<_>> = HashMap::new();
        let mut ids = HashSet::new();
        for group in resp.result {
            for e in group.entries {
                let (key, values) = loose_key(&e.text);
                loose
                    .entry((e.kind.clone(), key))
                    .or_default()
                    .push((e.id.clone(), values));
                ids.insert(e.id.clone());
                by_key.entry((e.kind, e.text)).or_insert(e.id);
            }
        }
        Ok(Self { by_key, loose, ids })
    }

    /// `kind` là "explicit", "implicit", "rune", "pseudo"…
    pub fn lookup(&self, kind: &str, template: &str) -> Option<&str> {
        self.by_key
            .get(&(kind.to_string(), template.to_string()))
            .map(String::as_str)
    }

    /// Thử khớp chính xác, rồi các biến thể thường gặp: bỏ dấu `+`, thêm `(Local)`
    /// cho mod cục bộ của vũ khí/giáp, và đổi `-#` thành `+#` (trade dùng giá trị âm).
    pub fn lookup_fuzzy(&self, kind: &str, template: &str) -> Option<&str> {
        let mut candidates = vec![template.to_string()];
        if let Some(rest) = template.strip_prefix('+') {
            candidates.push(rest.to_string());
        }
        if let Some(rest) = template.strip_prefix('-') {
            candidates.push(format!("+{rest}"));
            candidates.push(rest.to_string());
        }
        // "Minions have +#% to ..." trên món đồ là "Minions have #% to ..." ở trang trade.
        if template.contains(" +#") {
            candidates.push(template.replace(" +#", " #"));
        }
        let base = candidates.clone();
        candidates.extend(base.iter().map(|c| format!("{c} (Local)")));
        candidates.iter().find_map(|c| self.lookup(kind, c))
    }

    /// So lỏng, dùng khi `lookup_fuzzy` không ra. Trả về id và giá trị để lọc (None: dòng không có số).
    /// Hai stat cùng khớp thì bỏ qua, không đoán.
    pub fn lookup_loose(&self, kind: &str, text: &str) -> Option<(&str, Option<f64>)> {
        let (key, have) = loose_key(text);
        let mut hits = self
            .loose
            .get(&(kind.to_string(), key))?
            .iter()
            .filter(|(_, want)| {
                want.len() == have.len()
                    && want
                        .iter()
                        .zip(&have)
                        .all(|(w, h)| w.is_none_or(|w| w == h.unwrap_or(1.0)))
            });
        let (id, want) = hits.next()?;
        if hits.next().is_some() {
            return None;
        }
        let free: Vec<f64> = want
            .iter()
            .zip(&have)
            .filter(|(w, _)| w.is_none())
            .map(|(_, h)| h.unwrap_or(1.0))
            .collect();
        let value = (!free.is_empty()).then(|| free.iter().sum::<f64>() / free.len() as f64);
        Some((id, value))
    }

    /// Cùng một stat ở các loại dòng khác. Trang trade coi dòng thường, fractured, crafted và desecrated là
    /// bốn stat riêng, nên chỉ tìm một loại thì sót những món giống vậy.
    pub fn siblings(&self, id: &str) -> Vec<String> {
        let Some((_, stat)) = id.split_once('.') else {
            return Vec::new();
        };
        ["explicit", "fractured", "crafted", "desecrated"]
            .iter()
            .map(|k| format!("{k}.{stat}"))
            .filter(|i| i != id && self.ids.contains(i))
            .collect()
    }

    pub fn len(&self) -> usize {
        self.by_key.len()
    }

    pub fn is_empty(&self) -> bool {
        self.by_key.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn indexes_entries() {
        let json = r##"{"result":[{"id":"explicit","label":"Explicit","entries":[
            {"id":"explicit.stat_3372524247","text":"+#% to Fire Resistance","type":"explicit"}]}]}"##;
        let idx = StatIndex::from_json(json).unwrap();
        assert_eq!(
            idx.lookup("explicit", "+#% to Fire Resistance"),
            Some("explicit.stat_3372524247")
        );
        assert_eq!(idx.lookup("implicit", "+#% to Fire Resistance"), None);
    }

    #[test]
    fn fuzzy_variants() {
        let json = r##"{"result":[{"id":"explicit","label":"Explicit","entries":[
            {"id":"explicit.local_phys","text":"Adds # to # Physical Damage (Local)","type":"explicit"},
            {"id":"explicit.inc_ms","text":"#% increased Movement Speed","type":"explicit"},
            {"id":"explicit.res","text":"+#% to Cold Resistance","type":"explicit"}]}]}"##;
        let idx = StatIndex::from_json(json).unwrap();
        assert_eq!(
            idx.lookup_fuzzy("explicit", "Adds # to # Physical Damage"),
            Some("explicit.local_phys")
        );
        assert_eq!(
            idx.lookup_fuzzy("explicit", "#% increased Movement Speed"),
            Some("explicit.inc_ms")
        );
        assert_eq!(
            idx.lookup_fuzzy("explicit", "-#% to Cold Resistance"),
            Some("explicit.res")
        );
    }

    #[test]
    fn loose_lookup_handles_written_numbers() {
        let idx = StatIndex::from_json(
            r##"{"result":[{"entries":[
            {"id":"explicit.two","text":"#% chance to fire 2 additional Projectiles","type":"explicit"},
            {"id":"explicit.three","text":"#% chance to fire 3 additional Projectiles","type":"explicit"},
            {"id":"explicit.bolt","text":"Loads # additional bolts","type":"explicit"},
            {"id":"fractured.bolt","text":"Loads # additional bolts","type":"fractured"},
            {"id":"explicit.none","text":"Cannot be Frozen","type":"explicit"}]}]}"##,
        )
        .unwrap();
        let find = |t: &str| idx.lookup_loose("explicit", t);
        assert_eq!(
            find("25% chance to fire 2 additional Projectiles"),
            Some(("explicit.two", Some(25.0)))
        );
        assert_eq!(find("25% chance to fire 4 additional Projectiles"), None);
        assert_eq!(
            find("Loads an additional bolt"),
            Some(("explicit.bolt", Some(1.0)))
        );
        assert_eq!(find("Cannot be Frozen"), Some(("explicit.none", None)));
        assert_eq!(idx.siblings("explicit.bolt"), ["fractured.bolt"]);
        assert!(idx.siblings("explicit.none").is_empty());
    }
}
