//! Từ điển game: đọc từng dòng chỉ số xem nó làm việc gì. Luật và phần chỉnh tay nằm ở `data/codex/purposes.json`;
//! các file còn lại trong `data/codex` do `cargo run -p runeglass-pobengine --example codex` ghi từ dữ liệu của PoB.
//! Dòng không luật nào đọc được thì trả về rỗng (chưa hiểu), không đoán.
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::OnceLock;

/// Việc một dòng (hoặc cả một support) làm: được gì, mất gì, và trong điều kiện nào.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Meaning {
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub gain: BTreeSet<String>,
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub lose: BTreeSet<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub when: Option<String>,
}

impl Meaning {
    pub fn is_empty(&self) -> bool {
        self.gain.is_empty() && self.lose.is_empty()
    }
    fn add(&mut self, o: Meaning) {
        self.gain.extend(o.gain);
        self.lose.extend(o.lose);
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Purpose {
    pub id: String,
    pub vi: String,
    pub en: String,
}

/// Khớp rồi thì tính là được hay mất.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
enum When {
    /// "increased" là được, "reduced" là mất.
    Sign,
    /// Ngược lại: chỉ số càng nhỏ càng tốt.
    Bad,
    Good,
    AlwaysBad,
    /// Chỉ bỏ phần chữ này đi.
    Skip,
}

#[derive(Deserialize)]
struct Rule {
    find: String,
    purpose: String,
    when: When,
}

#[derive(Deserialize)]
struct File {
    purposes: Vec<Purpose>,
    rules: Vec<Rule>,
    downside: Downside,
    /// Support đọc từng dòng sẽ sai hoặc thiếu: ghi tay sau khi đọc mô tả.
    supports: HashMap<String, Meaning>,
    /// Dòng không luật nào đọc được, ghi tay (khoá là dòng đã bỏ số).
    lines: BTreeMap<String, Note>,
}

/// Dòng có phải mặt trái không, ở chỗ luật công dụng (`lose`) không nói đủ. Công dụng chỉ nói một chỉ số giảm, không nói giảm của ai:
/// "Enemies cannot Leech" là có lợi. Và dòng tốn charge hay chỉ dùng được khi nào thì nó xếp vào `gain`.
#[derive(Deserialize)]
struct Downside {
    never: Vec<String>,
    always: Vec<String>,
}

/// Lời giải thích ghi tay cho một dòng.
#[derive(Debug, Clone, Deserialize)]
pub struct Note {
    pub vi: String,
    #[serde(flatten)]
    pub meaning: Meaning,
    /// Lời giải thích chưa có nguồn nào trong game xác nhận.
    #[serde(default)]
    pub unsure: bool,
}

struct Reader {
    purposes: Vec<Purpose>,
    rules: Vec<(Regex, String, When)>,
    supports: HashMap<String, Meaning>,
    lines: BTreeMap<String, Note>,
    never: Vec<Regex>,
    always: Vec<Regex>,
    tag: Regex,
    range: Regex,
    number: Regex,
    chance: Regex,
    used: Regex,
    lead: Regex,
    cut: Regex,
    negative: Regex,
    uses: Regex,
    info: Regex,
}

fn reader() -> &'static Reader {
    static READER: OnceLock<Reader> = OnceLock::new();
    READER.get_or_init(|| {
        let f: File = serde_json::from_str(include_str!("../data/codex/purposes.json"))
            .expect("data/codex/purposes.json");
        let re = |s: &str| Regex::new(&format!("(?i){s}")).expect("mẫu đọc dòng");
        Reader {
            rules: f.rules.into_iter().map(|r| (re(&r.find), r.purpose, r.when)).collect(),
            purposes: f.purposes,
            supports: f.supports,
            lines: f.lines,
            never: f.downside.never.iter().map(|s| re(s)).collect(),
            always: f.downside.always.iter().map(|s| re(s)).collect(),
            tag: re(r"\{[^}]*\}"),
            range: re(r"\((-?[\d.]+)-(-?[\d.]+)\)"),
            number: re(r"\d+(\.\d+)?"),
            chance: re(r"^#% chance (?:when|that if) .*?(?:to|instead) ((?:gain|use|not|be|cause) .*)$"),
            used: re(r"^((?:\w+ )?skills|attacks|spells|hits) used while \w+ "),
            lead: re(r"^(if|while|when|whenever|every|after|once|during|for each|on)\b[^,]*,\s*"),
            cut: re(r",? (if|while|when|whenever|during|against|for each|for every|per|until|unless|once|after|no more than once|for # seconds|with (at least|daggers|bows|spears|swords|axes|maces|one|two|quarterstaves|crossbows|flails|claws|warstaves|talismans|traps)|with an? \w+ requirement|up to|equal to|based on|scaling|instead of|within # metres|of those)\b"),
            negative: re(r"\b(reduced|less|fewer|slower|cannot|can't|no|lose|loses|halved|doesn't|don't|never|lowering)\b|(^|\s)[-−]#"),
            uses: re("maximum|limit|uses?"),
            info: re(r"^((the |this |each |every |one |first |maximum |minimum |base |up to )?[\w' ,-]+ (is|are|has|have a|every|lasts?|frequency|within|width|length|radius|limit) ?(up to |a |an |every )?[+-]?#( to #)?( metres?| seconds?|m|s|%)?( \w+){0,3}|.* frequency|.* (every|within) # (seconds?|metres?)|.* have # maximum life|creates? # .*|fires .*|limit # .*|maximum # .*|# second.*|# to # base .*|.* radius|.* (is|are) # (metres?|seconds?).*)$"),
        }
    })
}

pub fn purposes() -> &'static [Purpose] {
    &reader().purposes
}

/// Dòng bỏ hết con số: "(5-8)% increased Damage" và "12% increased Damage" là cùng một dòng.
pub fn normal(line: &str) -> String {
    let r = reader();
    let line = r.tag.replace_all(line, "");
    let line = r.range.replace_all(&line, "$1");
    let line = r.number.replace_all(&line, "#");
    line.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Tách phần tác dụng khỏi điều kiện.
fn split(line: &str) -> (&str, Option<&str>) {
    let r = reader();
    if let Some(m) = r.chance.captures(line).and_then(|c| c.get(1)) {
        return (m.as_str(), Some(line[..m.start()].trim()));
    }
    for re in [&r.used, &r.lead] {
        if let Some(m) = re.find(line).filter(|m| m.end() < line.len()) {
            return (&line[m.end()..], Some(m.as_str().trim_matches([' ', ','])));
        }
    }
    match r.cut.find(line).filter(|m| m.start() > 4) {
        Some(m) => (
            &line[..m.start()],
            Some(line[m.start()..].trim_matches([' ', ','])),
        ),
        None => (line, None),
    }
}

/// Lời giải thích ghi tay của một dòng, nếu có.
pub fn note(line: &str) -> Option<&'static Note> {
    reader().lines.get(&normal(line))
}

/// Đọc một dòng của món đồ, passive, support… Rỗng là chưa đọc được.
pub fn read(line: &str) -> Meaning {
    let r = reader();
    let line = normal(line);
    let (effect, when) = split(&line);
    if let Some(n) = r.lines.get(&line) {
        return Meaning {
            when: when.map(str::to_owned),
            ..n.meaning.clone()
        };
    }
    let negative = r.negative.is_match(effect);
    let mut out = Meaning {
        when: when.map(str::to_owned),
        ..Default::default()
    };
    let mut text = effect.to_owned();
    for (re, purpose, kind) in &r.rules {
        if !re.is_match(&text) {
            continue;
        }
        // Chữ đã đọc thì lấy đi để luật chung phía sau không đọc lại.
        text = re.replace_all(&text, " ; ").into_owned();
        let lose = match kind {
            When::Skip => continue,
            When::Sign => negative,
            When::Bad => !negative,
            When::Good => false,
            When::AlwaysBad => true,
        };
        if lose { &mut out.lose } else { &mut out.gain }.insert(purpose.clone());
        if purpose == "skill" || purpose == "socket" {
            break;
        }
    }
    // Chữ chung chung chỉ có nghĩa khi không có gì cụ thể hơn.
    let vague = |set: &mut BTreeSet<String>, id: &str, others: usize| {
        if others > 1 {
            set.remove(id);
        }
    };
    let n = out.gain.len() + out.lose.len();
    vague(&mut out.lose, "condition", n);
    vague(&mut out.gain, "buff", n);
    if !r.uses.is_match(effect) {
        vague(&mut out.gain, "limit", n);
    }
    if ["bleed", "poison", "ignite", "shock", "control", "dot"]
        .iter()
        .any(|k| out.gain.contains(*k) || out.lose.contains(*k))
    {
        out.gain.remove("ailment");
        out.lose.remove("ailment");
    }
    out
}

/// Dòng trong mô tả của skill: nhiều dòng chỉ là thông số ("Explosion radius is 2 metres").
pub fn read_skill(line: &str) -> Meaning {
    if note(line).is_none() && reader().info.is_match(&normal(line)) {
        return Meaning {
            gain: BTreeSet::from(["info".to_owned()]),
            ..Default::default()
        };
    }
    read(line)
}

/// Công dụng làm đổi sát thương hoặc độ sống sót: PoB bỏ qua dòng như vậy thì số đo lệch với thực tế.
const MATTERS: [&str; 26] = [
    "damage",
    "level",
    "crit_chance",
    "crit_damage",
    "speed",
    "expose",
    "cull",
    "bleed",
    "poison",
    "ignite",
    "shock",
    "ailment",
    "dot",
    "impale",
    "projectiles",
    "hits",
    "trigger",
    "charges",
    "rage",
    "life",
    "energy_shield",
    "armour",
    "evasion",
    "block",
    "mitigation",
    "recovery",
];

/// Dòng PoB không tính có đáng báo cho người chơi không: đổi sát thương hoặc sống sót, hoặc chưa ai đọc được.
/// Thông số riêng (giới hạn số lượng, thời lượng, cách di chuyển) thì không.
pub fn matters(line: &str) -> bool {
    let m = read_skill(line);
    m.is_empty()
        || m.gain
            .iter()
            .chain(&m.lose)
            .any(|p| MATTERS.contains(&p.as_str()))
}

/// Dòng là mặt trái của thứ mang nó: mất một chỉ số, phải trả giá, hay giới hạn khi dùng. Không rõ thì coi là mặt trái.
pub fn drawback(line: &str) -> bool {
    let (r, text) = (reader(), normal(line));
    if r.never.iter().any(|x| x.is_match(&text)) {
        return false;
    }
    r.always.iter().any(|x| x.is_match(&text)) || !read_skill(line).lose.is_empty()
}

/// Chưa luật nào đọc được dòng này, nên không biết nó có lợi hay có hại.
pub fn unread(line: &str) -> bool {
    read_skill(line).is_empty()
}

/// Cả một support: bản ghi tay nếu có, không thì gộp các dòng; không có dòng nào thì đọc mô tả.
pub fn read_support(name: &str, lines: &[String], text: &str) -> Meaning {
    if let Some(m) = reader().supports.get(name) {
        return m.clone();
    }
    let mut out = Meaning::default();
    for l in lines {
        out.add(read(l));
    }
    if out.is_empty() {
        // "Supports X, causing them to …": chỉ phần sau dấu phẩy là tác dụng.
        out.add(read(text.split_once(", ").map_or(text, |(_, t)| t)));
    }
    out
}

#[derive(Debug, Clone, Deserialize)]
pub struct Support {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub lines: Vec<String>,
    #[serde(default)]
    pub text: String,
    /// Các nhóm (Category) của support. Trống là chưa biết: PoB không ghi nhóm của support đó.
    #[serde(default)]
    pub family: Vec<String>,
    #[serde(flatten)]
    pub meaning: Meaning,
}

static SUPPORTS_OVERRIDE: OnceLock<String> = OnceLock::new();
static VERSION_OVERRIDE: OnceLock<String> = OnceLock::new();

/// Bản tải về lúc chạy; gọi trước lần dùng đầu tiên.
pub fn set_supports_override(json: String) {
    let _ = SUPPORTS_OVERRIDE.set(json);
}

pub fn set_version_override(json: String) {
    let _ = VERSION_OVERRIDE.set(json);
}

/// Mọi support trong từ điển.
pub fn supports() -> &'static [Support] {
    static SUPPORTS: OnceLock<Vec<Support>> = OnceLock::new();
    SUPPORTS.get_or_init(|| {
        crate::data::load(
            &SUPPORTS_OVERRIDE,
            include_str!("../data/codex/supports.json"),
            "data/codex/supports.json",
        )
    })
}

/// Kháng gốc (%) của một boss.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Resist {
    pub fire: f64,
    pub cold: f64,
    pub lightning: f64,
    pub chaos: f64,
}

/// Boss endgame trong từ điển (`bosses.json`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Boss {
    pub id: String,
    pub name: String,
    /// None: từ điển chưa có đủ số kháng cả bốn hệ. Khi đó app nói là chưa có, không điền số đoán.
    #[serde(default, deserialize_with = "whole_resist")]
    pub resist: Option<Resist>,
}

fn whole_resist<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Option<Resist>, D::Error> {
    Ok(serde_json::from_value(serde_json::Value::deserialize(d)?).ok())
}

/// Mọi boss trong từ điển.
pub fn bosses() -> &'static [Boss] {
    static BOSSES: OnceLock<Vec<Boss>> = OnceLock::new();
    BOSSES.get_or_init(|| {
        #[derive(Deserialize)]
        struct File {
            items: Vec<Boss>,
        }
        let f: File = serde_json::from_str(include_str!("../data/codex/bosses.json"))
            .expect("data/codex/bosses.json");
        f.items
    })
}

/// Các nhóm của một support; trống khi chưa biết.
pub fn families(id: &str) -> &'static [String] {
    static BY_ID: OnceLock<HashMap<&str, &[String]>> = OnceLock::new();
    BY_ID
        .get_or_init(|| {
            supports()
                .iter()
                .map(|s| (s.id.as_str(), s.family.as_slice()))
                .collect()
        })
        .get(id)
        .copied()
        .unwrap_or_default()
}

/// Hai support không gắn chung một skill: cùng một viên, hoặc có chung ít nhất một nhóm.
/// Support chưa biết nhóm chỉ trùng với chính nó.
pub fn clash(a: &str, b: &str) -> bool {
    a == b || families(a).iter().any(|f| families(b).contains(f))
}

/// Cặp đầu tiên không gắn chung được trong danh sách support của một skill.
pub fn clash_in<'a>(ids: &[&'a str]) -> Option<(&'a str, &'a str)> {
    ids.iter().enumerate().find_map(|(i, a)| {
        let b = ids[..i].iter().find(|b| clash(a, b))?;
        Some((*b, *a))
    })
}

/// Bản Path of Building mà từ điển được dựng từ đó.
pub fn version() -> &'static str {
    #[derive(Deserialize)]
    struct Version {
        version: String,
    }
    static VERSION: OnceLock<Version> = OnceLock::new();
    let v = VERSION.get_or_init(|| {
        crate::data::load(
            &VERSION_OVERRIDE,
            include_str!("../data/codex/version.json"),
            "data/codex/version.json",
        )
    });
    &v.version
}

/// Ghi thêm `gain`, `lose` vào từng mục và gom mọi dòng khác nhau vào `lines`.
/// `raw` là JSON từ `Engine::codex`. Trả về {tên file: các mục}.
pub fn build(raw: &str) -> serde_json::Result<BTreeMap<String, Vec<serde_json::Value>>> {
    use serde_json::Value;
    let mut files: BTreeMap<String, Vec<Value>> = serde_json::from_str(raw)?;
    let by_level = files.remove("skill_levels").unwrap_or_default();
    let texts = |v: &Value| -> Vec<String> {
        v["lines"].as_array().map_or(Vec::new(), |a| {
            a.iter()
                .filter_map(|l| l.as_str().map(str::to_owned))
                .collect()
        })
    };
    // Dòng chỉ ghi tên một keystone hay notable thì nghĩa là các dòng của nó.
    let mut named: HashMap<String, Meaning> = HashMap::new();
    for p in files.get("passives").into_iter().flatten() {
        let mut m = Meaning::default();
        texts(p).iter().for_each(|l| m.add(read(l)));
        if let (Some(n), false) = (p["name"].as_str(), m.is_empty()) {
            named.entry(n.to_owned()).or_insert(m);
        }
    }
    let mut lines: BTreeMap<String, (Meaning, BTreeMap<String, usize>)> = BTreeMap::new();
    for (kind, list) in &mut files {
        for item in list.iter_mut() {
            let all = texts(item);
            let options: Vec<String> =
                serde_json::from_value(item["options"].clone()).unwrap_or_default();
            let mut whole = Meaning::default();
            for l in &all {
                let mut m = if kind == "skills" {
                    read_skill(l)
                } else {
                    read(l)
                };
                if options.contains(l) {
                    // Tên của một lựa chọn: tác dụng nằm ở các dòng ngay sau.
                    m = Meaning {
                        gain: BTreeSet::from(["info".to_owned()]),
                        ..Default::default()
                    };
                }
                if m.is_empty() {
                    m = named.get(l.as_str()).cloned().unwrap_or_default();
                }
                whole.add(m.clone());
                let e = lines
                    .entry(normal(l))
                    .or_insert_with(|| (m.clone(), BTreeMap::new()));
                if e.0.is_empty() {
                    e.0 = m;
                }
                *e.1.entry(kind.clone()).or_default() += 1;
            }
            // Dòng thuộc biến thể khác của Unique: vẫn phải có nghĩa, nhưng không tính vào công dụng của món.
            for l in item["other"].as_array().into_iter().flatten() {
                let l = l["line"].as_str().unwrap_or_default();
                let mut m = read(l);
                if m.is_empty() {
                    m = named.get(l).cloned().unwrap_or_default();
                }
                let e = lines
                    .entry(normal(l))
                    .or_insert_with(|| (m, BTreeMap::new()));
                *e.1.entry(kind.clone()).or_default() += 1;
            }
            if kind == "supports" {
                let s = |k: &str| item[k].as_str().unwrap_or_default().to_owned();
                whole = read_support(&s("name"), &all, &s("text"));
            }
            if let (Value::Object(o), false) = (item, whole.is_empty()) {
                if let Value::Object(m) = serde_json::to_value(whole)? {
                    o.extend(m);
                }
            }
        }
    }
    let list = lines
        .into_iter()
        .map(|(line, (m, from))| {
            let mut v = serde_json::to_value(&m)?;
            v["line"] = line.as_str().into();
            v["from"] = serde_json::to_value(from)?;
            if let Some(n) = note(&line) {
                v["vi"] = n.vi.clone().into();
                if n.unsure {
                    v["unsure"] = true.into();
                }
            }
            if m.is_empty() {
                v["unread"] = true.into();
            }
            Ok(v)
        })
        .collect::<serde_json::Result<_>>()?;
    files.insert("lines".into(), list);
    files.insert(
        "skill_levels".into(),
        by_level.iter().filter_map(levels_of).collect(),
    );
    Ok(files)
}

/// Các con số của một dòng, đúng thứ tự những dấu `#` trong [`normal`].
fn numbers(line: &str) -> Vec<serde_json::Value> {
    let r = reader();
    let line = r.tag.replace_all(line, "");
    let line = r.range.replace_all(&line, "$1");
    r.number
        .find_iter(&line)
        .filter_map(|m| serde_json::from_str(m.as_str()).ok())
        .collect()
}

/// Một skill ở mọi level: chỉ giữ thứ đổi theo level, mỗi thứ là một danh sách xếp từ level 1.
/// `null` là ở level đó không có dòng hay con số ấy.
fn levels_of(skill: &serde_json::Value) -> Option<serde_json::Value> {
    use serde_json::{json, Map, Value};
    let levels = skill["levels"].as_array()?;
    let changes = |v: &[Value]| v.iter().any(|x| *x != v[0]);
    let column = |at: &dyn Fn(&Value) -> Value| -> Vec<Value> { levels.iter().map(at).collect() };
    let mut out = Map::new();
    for field in ["attack_damage", "crit", "cooldown"] {
        let v = column(&|l| l[field].clone());
        if changes(&v) {
            out.insert(field.into(), v.into());
        }
    }
    // Hai phần có thể trùng tên, nên phân biệt bằng tên và lần xuất hiện thứ mấy.
    fn nth(seen: &mut BTreeMap<String, usize>, key: String) -> (String, usize) {
        let n = seen.entry(key.clone()).or_default();
        *n += 1;
        (key, *n - 1)
    }
    let mut parts: Vec<((String, usize), Vec<Value>)> = Vec::new();
    let mut lines: Vec<((String, usize), Vec<Value>)> = Vec::new();
    let put = |list: &mut Vec<((String, usize), Vec<Value>)>, key, level: usize, v| {
        let i = list.iter().position(|(k, _)| *k == key).unwrap_or_else(|| {
            list.push((key, vec![Value::Null; levels.len()]));
            list.len() - 1
        });
        list[i].1[level] = v;
    };
    for (i, l) in levels.iter().enumerate() {
        let mut seen = BTreeMap::new();
        for p in l["attack_parts"].as_array().into_iter().flatten() {
            let name = p["name"].as_str().unwrap_or_default().to_owned();
            put(&mut parts, nth(&mut seen, name), i, p["damage"].clone());
        }
        let mut seen = BTreeMap::new();
        for t in l["lines"].as_array().into_iter().flatten() {
            let t = t.as_str().unwrap_or_default();
            put(&mut lines, nth(&mut seen, normal(t)), i, numbers(t).into());
        }
    }
    let list = |key: &str, value: &str, all: Vec<((String, usize), Vec<Value>)>| {
        let mut out: Vec<Value> = Vec::new();
        for ((name, _), v) in all.into_iter().filter(|(_, v)| changes(v)) {
            let row = json!({ key: name, value: v });
            if !out.contains(&row) {
                out.push(row);
            }
        }
        out
    };
    for (field, rows) in [
        ("attack_parts", list("name", "damage", parts)),
        ("lines", list("line", "values", lines)),
    ] {
        if !rows.is_empty() {
            out.insert(field.into(), rows.into());
        }
    }
    let kinds: BTreeSet<&String> = levels
        .iter()
        .filter_map(|l| l["cost"].as_object())
        .flat_map(|c| c.keys())
        .collect();
    let cost: Map<String, Value> = kinds
        .into_iter()
        .map(|k| (k.clone(), column(&|l| l["cost"][k].clone())))
        .filter(|(_, v)| changes(v))
        .map(|(k, v)| (k, v.into()))
        .collect();
    if !cost.is_empty() {
        out.insert("cost".into(), cost.into());
    }
    if out.is_empty() {
        return None;
    }
    for k in ["id", "name", "also"] {
        if !skill[k].is_null() {
            out.insert(k.into(), skill[k].clone());
        }
    }
    Some(out.into())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ids(s: &BTreeSet<String>) -> String {
        s.iter().cloned().collect::<Vec<_>>().join(",")
    }

    #[test]
    fn reads_what_a_line_does() {
        for (line, gain, lose, when) in [
            ("(10-15)% increased Area of Effect", "area", "", ""),
            ("20% less Area of Effect", "", "area", ""),
            ("12% increased Mana Cost Efficiency", "cost", "", ""),
            ("20% increased Mana Cost of Skills", "", "cost", ""),
            ("Projectiles have 20% chance to Fork", "projectiles", "", ""),
            (
                "30% increased Damage while on Low Life",
                "damage",
                "",
                "while on Low Life",
            ),
            ("10% reduced Damage taken", "mitigation", "", ""),
            ("+40% to Fire Resistance", "resist", "", ""),
            ("Damage Penetrates 10% Fire Resistance", "expose", "", ""),
            ("Gain a word nobody wrote a rule for, xyzzy", "buff", "", ""),
            ("Xyzzy", "", "", ""),
        ] {
            let m = read(line);
            assert_eq!(
                (
                    ids(&m.gain).as_str(),
                    ids(&m.lose).as_str(),
                    m.when.as_deref().unwrap_or("")
                ),
                (gain, lose, when),
                "{line}"
            );
        }
    }

    #[test]
    fn only_lines_that_change_strength_are_reported() {
        assert!(matters(
            "Ambushing Hits inflict Corrupted Blood equal to 30% of Damage"
        ));
        assert!(matters(
            "Minion deals 20% more Damage per different socketed Skill"
        ));
        // Eclipse: mọi đòn đều là Ambush, nên đổi hẳn sát thương dù dòng không nhắc tới sát thương.
        assert!(matters(
            "Attacks count as being used from Stealth and expending maximum Darkness"
        ));
        // Thông số riêng và cách di chuyển không làm số đo lệch.
        assert!(!matters("Shades have 1747 maximum Life"));
        assert!(!matters("Teleports 4.9 metres"));
        // Chưa ai đọc được thì phải nói ra.
        assert!(matters("Zzyzx qwv"));
    }

    #[test]
    fn tells_a_drawback_from_a_benefit() {
        for line in [
            "Supported Skills become usable after you have moved 10 metres\nSupported Skills become unusable again after use",
            "Supported Skills are unusable for 4 seconds after being used 3 or more times within four seconds",
            "Supported Skills can only Damage Low Life Enemies",
            "Supported Skills require 5 Combo to use",
            "Supported Skills consume a Power Charge on use\nSupported Skills have 30% more duration when consuming a Power Charge",
            "Supported Skills Sacrifice 10% of Life on use",
            "Supported Skills deal 20% less Damage",
            "Ignites you cause are reflected back to you",
            "Lose 5% of maximum Life and Energy Shield when you use a Chaos Skill",
            "Skill costs are increased by 40%",
            "Cannot use Life Flasks",
        ] {
            assert!(drawback(line), "{line}");
        }
        for line in [
            "Deal 20% more Damage while in the mood",
            "Enemies Pinned by you cannot deal Critical Hits",
            "Enemies you Fully Armour Break cannot Regenerate Life",
            "You cannot be Light Stunned if you've been Stunned Recently",
            "Damage of Enemies Hitting you is Unlucky",
            "Take 10% less Damage over Time if you've started taking Damage over Time in the past second",
            "Skills have 20% chance to not expend their Cooldowns when used",
            "Recover 3% of maximum Life for each Endurance Charge consumed",
            "Projectiles from Supported Skills Fork after hitting a Frozen enemy",
        ] {
            assert!(!drawback(line), "{line}");
        }
    }

    #[test]
    fn keeps_only_what_changes_by_level() {
        let level = |deal: &str, damage: Option<f64>, mana: u32| {
            serde_json::json!({
                "lines": [deal, "Fires 3 Projectiles", "Deals 1 to 2 Fire Damage"], "cost": { "Mana": mana, "Life": 5 },
                "attack_damage": damage, "attack_parts": [{ "name": "Explosion", "damage": 2 }],
            })
        };
        let skill = serde_json::json!({ "id": "a", "name": "A", "levels": [
            level("Deals 1 to 2 Fire Damage", Some(0.5), 6), level("Deals 4 to 9.5 Fire Damage", None, 7),
        ]});
        assert_eq!(
            levels_of(&skill).unwrap(),
            serde_json::json!({
                "id": "a", "name": "A", "attack_damage": [0.5, null], "cost": { "Mana": [6, 7] },
                "lines": [{ "line": "Deals # to # Fire Damage", "values": [[1, 2], [4, 9.5]] }],
            })
        );
        let same =
            serde_json::json!({ "id": "a", "levels": [skill["levels"][0], skill["levels"][0]] });
        assert_eq!(levels_of(&same), None);
        assert_eq!(
            levels_of(&serde_json::json!({ "id": "a", "levels": null })),
            None
        );
    }

    #[test]
    fn supports_are_up_to_date() {
        let known: BTreeSet<_> = purposes().iter().map(|p| p.id.as_str()).collect();
        for s in supports() {
            let now = read_support(&s.name, &s.lines, &s.text);
            assert_eq!(
                (&now.gain, &now.lose),
                (&s.meaning.gain, &s.meaning.lose),
                "{}: sửa purposes.json thì chạy lại example codex",
                s.name
            );
            for id in now.gain.iter().chain(&now.lose) {
                assert!(known.contains(id.as_str()), "{id}");
            }
        }
    }

    #[test]
    fn hand_written_lines_are_used() {
        let m = read("Lose 6 Defiler when you take Physical Damage from a Hit");
        assert_eq!(ids(&m.lose), "damage,resource");
        let known: BTreeSet<_> = purposes().iter().map(|p| p.id.as_str()).collect();
        // Bản PoB mới có thể thêm dòng chưa ai giải thích hoặc bỏ dòng cũ: đó không phải lỗi, tools/datapack/codex_summary.py liệt kê ra.
        for (line, n) in &reader().lines {
            assert_eq!(&normal(line), line, "khoá phải là dòng đã bỏ số");
            assert!(!n.vi.is_empty() && !n.meaning.is_empty(), "{line}");
            for id in n.meaning.gain.iter().chain(&n.meaning.lose) {
                assert!(known.contains(id.as_str()), "{id}");
            }
        }
    }

    /// Từ khoá trỏ tới nhau bằng id; thiếu một cái là chép sót.
    #[test]
    fn keywords_point_at_each_other() {
        let list: Vec<serde_json::Value> =
            serde_json::from_str(include_str!("../data/codex/keywords.json")).unwrap();
        assert!(list.len() > 800);
        for k in &list {
            assert!(
                !k["text"].as_str().unwrap().is_empty(),
                "{} không có chữ",
                k["id"]
            );
        }
        // Các từ khoá mà luật trong app dựa vào.
        for name in [
            "Stealth",
            "Shade",
            "Darkness",
            "Echoing Skills",
            "Glory",
            "Combo",
            "Monster Power",
        ] {
            assert!(list.iter().any(|k| k["name"] == name), "thiếu {name}");
        }
    }

    /// Thiếu một hệ là coi như chưa có số, không điền 0 thay.
    #[test]
    fn a_boss_with_a_missing_resistance_has_none() {
        assert!(bosses().iter().all(|b| b.resist.is_some()));
        for raw in [
            r#"{"id":"a","name":"A"}"#,
            r#"{"id":"a","name":"A","resist":null}"#,
            r#"{"id":"a","name":"A","resist":{"fire":1,"cold":1,"lightning":1}}"#,
            r#"{"id":"a","name":"A","resist":{"fire":1,"cold":1,"lightning":1,"chaos":null}}"#,
        ] {
            assert_eq!(serde_json::from_str::<Boss>(raw).unwrap().resist, None);
        }
    }

    /// Phần không đến từ PoB (tools/datapack/world.py, bosses.py): có đủ mục, id không trùng, không còn dấu liên kết từ khoá.
    #[test]
    fn world_data_is_whole() {
        for (name, raw, least) in [
            (
                "currencies",
                include_str!("../data/codex/currencies.json"),
                150,
            ),
            ("map_mods", include_str!("../data/codex/map_mods.json"), 80),
            (
                "tablet_mods",
                include_str!("../data/codex/tablet_mods.json"),
                60,
            ),
            (
                "monster_mods",
                include_str!("../data/codex/monster_mods.json"),
                50,
            ),
            ("bosses", include_str!("../data/codex/bosses.json"), 15),
            (
                "other_mods",
                include_str!("../data/codex/other_mods.json"),
                1000,
            ),
            ("areas", include_str!("../data/codex/areas.json"), 400),
        ] {
            let d: serde_json::Value = serde_json::from_str(raw).unwrap();
            assert!(d["gameVersion"].as_str().is_some(), "{name}");
            let items = d["items"].as_array().unwrap();
            assert!(items.len() >= least, "{name}: {}", items.len());
            let ids: BTreeSet<_> = items.iter().map(|i| i["id"].as_str().unwrap()).collect();
            assert_eq!(ids.len(), items.len(), "{name}: id trùng");
            for i in items {
                assert!(
                    !i["text"].as_str().unwrap_or_default().contains(['[', '|']),
                    "{name}: {i}"
                );
            }
        }
    }
}
