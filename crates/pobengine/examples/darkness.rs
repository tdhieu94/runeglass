//! Kiểm bằng Path of Building thật: Darkness chỉ coi như đầy khi build có cách lấy từ quái bị Engulfed, hồi chiêu dừng trong lúc Stealth,
//! và cảnh báo Rage đọc cả support, passive. Workflow Codex chạy file này.
//! cargo run --release -p runeglass-pobengine --example darkness -- <thư mục engine>
use runeglass_pobengine::advise::{advise, Aim, Notice};
use runeglass_pobengine::{Engine, Stats};
use serde_json::{json, Value};
use std::collections::{hash_map::Entry, HashMap, VecDeque};

const ASSAULT: &str = "Metadata/Items/Gem/SkillGemShadowAssault";
const SHROUD: &str = "Metadata/Items/Gems/SkillGemShroud";
const NIGHT: &str = "Metadata/Items/Gems/SkillGemBladeOfNight";
const EXTRACTION: &str = "Metadata/Items/Gems/SkillGemShadowExtraction";
const WHIRLING: &str = "Metadata/Items/Gems/SkillGemWhirlingBlades";
const RAPID: &str = "Metadata/Items/Gems/SupportGemMartialTempoTwo";
const RAGE: &str = "Metadata/Items/Gems/SupportGemRage";
/// "Rage on Melee Hit": Gain 1 Rage on Melee Hit.
const RAGE_NODE: u32 = 589;

/// Đường ngắn nhất trên cây từ chỗ bắt đầu của Shadow tới `goal`.
fn path(goal: u32) -> Vec<u32> {
    let graph: Value =
        serde_json::from_str(include_str!("../../buildgen/data/poe2_graph.json")).unwrap();
    let id = |v: &Value| v.as_u64().unwrap() as u32;
    let mut near: HashMap<u32, Vec<u32>> = HashMap::new();
    for n in graph["nodes"].as_array().unwrap() {
        for to in n["adj"].as_array().into_iter().flatten() {
            near.entry(id(&n["h"])).or_default().push(id(to));
            near.entry(id(to)).or_default().push(id(&n["h"]));
        }
    }
    let classes = graph["classes"].as_array().unwrap();
    let start = id(&classes.iter().find(|c| c["name"] == "Shadow").unwrap()["start"]);
    let (mut from, mut queue) = (HashMap::from([(start, start)]), VecDeque::from([start]));
    while let Some(at) = queue.pop_front() {
        for &to in near.get(&at).into_iter().flatten() {
            if let Entry::Vacant(v) = from.entry(to) {
                v.insert(at);
                queue.push_back(to);
            }
        }
    }
    let mut out = vec![goal];
    while from[&out[out.len() - 1]] != start {
        out.push(from[&out[out.len() - 1]]);
    }
    out
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    if a.get(1).map(String::as_str) == Some(runeglass_pobengine::worker::FLAG) {
        std::process::exit(runeglass_pobengine::worker::run(std::path::Path::new(
            &a[2],
        )));
    }
    let exe = std::env::current_exe().unwrap();
    let mut e = Engine::spawn(&exe, std::path::Path::new(&a[1])).unwrap();
    let measure = |e: &mut Engine, support: &str, extras: &[&str], nodes: &[u32]| -> Stats {
        let r = json!({
            "class": "Shadow", "ascendancy_id": "Shadow1", "level": 80, "defence": "Evasion", "nodes": nodes, "weapon": "Dagger",
            "gems": [ASSAULT, support], "extras": extras, "gear": "rare",
        });
        e.calc_gen(&r.to_string()).unwrap()
    };
    let mut wrong = Vec::new();
    let mut check = |ok: bool, what: String| {
        println!("{} {what}", if ok { "đạt" } else { "SAI" });
        if !ok {
            wrong.push(what);
        }
    };

    // (skill đi kèm Shroud, cách lấy Darkness từ quái, tên để in)
    for (extras, by, what) in [
        (&[SHROUD][..], None, "không gây Engulfed"),
        (
            &[SHROUD, NIGHT],
            None,
            "gây Engulfed mà không Impale, không tiêu",
        ),
        (&[SHROUD, WHIRLING], None, "có Impale mà không gây Engulfed"),
        (
            &[SHROUD, NIGHT, EXTRACTION],
            Some("consume"),
            "gây Engulfed rồi tiêu",
        ),
        (
            &[SHROUD, NIGHT, WHIRLING],
            Some("impale"),
            "gây Engulfed rồi Impale",
        ),
    ] {
        let s = measure(&mut e, RAPID, extras, &[]);
        let (ambush, told) = (s.ambush.unwrap(), s.assumes.unwrap().darkness);
        check(
            ambush.full == by.is_some()
                && told.as_ref().map(|d| d.by.as_str()) == by
                && (ambush.darkness > 0.0) == by.is_some()
                && told
                    .as_ref()
                    .is_none_or(|d| d.sure_hit < d.hit && d.sure < d.full),
            format!("{what}: {} Darkness, giả định {told:?}", ambush.darkness),
        );
        check(
            ambush.every > ambush.cooldown + 0.05 && ambush.every < ambush.cooldown + 2.0,
            format!(
                "{what}: Ambush {:.2} giây một lần, hồi chiêu {:.2}",
                ambush.every, ambush.cooldown
            ),
        );
    }

    // Cảnh báo Rage: (support, node, `from` phải có)
    for (support, nodes, want) in [
        (RAPID, vec![], &[][..]),
        (RAGE, path(RAGE_NODE), &["passive", "support"]),
    ] {
        let xml = measure(&mut e, support, &[SHROUD, NIGHT], &nodes)
            .xml
            .unwrap();
        let r = advise(&mut e, &xml, 80, &Aim::default(), None, 1).unwrap();
        let from: Vec<_> = r
            .notices
            .iter()
            .filter_map(|n| match n {
                Notice::Rage { from, .. } => Some(from.as_str()),
                _ => None,
            })
            .collect();
        check(
            from == want,
            format!("cảnh báo Rage: {from:?}, phải là {want:?}"),
        );
    }
    std::process::exit(i32::from(!wrong.is_empty()));
}
