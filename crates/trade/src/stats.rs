use serde::Deserialize;
use std::collections::HashMap;

/// Ánh xạ template mod (`+#% to Fire Resistance`) + loại (explicit, implicit…)
/// sang stat id của trade API, dựng từ `/api/trade(2)/data/stats`.
#[derive(Debug, Default)]
pub struct StatIndex {
    by_key: HashMap<(String, String), String>,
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
        for group in resp.result {
            for e in group.entries {
                by_key.entry((e.kind, e.text)).or_insert(e.id);
            }
        }
        Ok(Self { by_key })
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
}
