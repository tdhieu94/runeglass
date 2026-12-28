//! Kiểm bằng Path of Building thật: cố vấn và phép đo từng cặp không bao giờ đưa ra hai support cùng nhóm trên một skill.
//! Nhóm đọc từ chính bản PoB đang cài (`gemFamily`, cũng là gốc của `family` trong supports.json). Workflow Codex chạy file này.
//! cargo run --release -p runeglass-pobengine --example supports -- <thư mục engine> [build.xml]
use runeglass_pobengine::Engine;
use serde_json::{json, Value};
use std::collections::{HashMap, HashSet};

const SKILL: &str = "Metadata/Items/Gems/SkillGemBoneshatter";
const RAGE: &str = "Metadata/Items/Gems/SupportGemRage";
const RAGE_THREE: &str = "Metadata/Items/Gems/SupportGemRageThree";
const BLOODTHIRST: &str = "Metadata/Items/Gems/SupportGemBloodRage";
const RAPID: &str = "Metadata/Items/Gems/SupportGemMartialTempo";
const RIGWALD: &str = "Metadata/Items/Gem/SupportGemRigwaldsFerocity";
const MAGNIFIED: &str = "Metadata/Items/Gems/SupportGemMagnifiedEffectTwo";
const CONCENTRATED: &str = "Metadata/Items/Gems/SupportGemConcentratedEffect";
const SIEGE: &str = "Metadata/Items/Gem/SupportGemVoranasSiege";

/// Sáu support khác nhóm, đều gắn được vào Boneshatter ở level 70.
const SIX: [&str; 6] = [
    RAGE_THREE,
    RAPID,
    MAGNIFIED,
    CONCENTRATED,
    "Metadata/Items/Gems/SupportGemBrutalityTwo",
    "Metadata/Items/Gem/SupportGemHeft",
];

struct Groups {
    of: HashMap<String, HashSet<String>>,
    name: HashMap<String, String>,
}

impl Groups {
    fn read(e: &mut Engine) -> Self {
        let k: Value = serde_json::from_str(&e.knowledge().unwrap()).unwrap();
        let (mut of, mut name) = (HashMap::new(), HashMap::new());
        for s in k["supports"].as_array().unwrap() {
            let id = s["id"].as_str().unwrap().to_string();
            let family = s["family"].as_array().into_iter().flatten();
            of.insert(
                id.clone(),
                family.map(|f| f.as_str().unwrap().into()).collect(),
            );
            name.insert(s["name"].as_str().unwrap().into(), id);
        }
        Groups { of, name }
    }

    fn clash(&self, a: &str, b: &str) -> bool {
        match (self.of.get(a), self.of.get(b)) {
            (Some(x), Some(y)) => a == b || !x.is_disjoint(y),
            _ => false,
        }
    }

    /// Cặp đầu tiên cùng nhóm trong danh sách.
    fn pair<'a>(&self, list: &[&'a str]) -> Option<(&'a str, &'a str)> {
        list.iter()
            .enumerate()
            .find_map(|(i, a)| Some((*a, *list[..i].iter().find(|b| self.clash(a, b))?)))
    }
}

/// Mã gem của từng nhóm skill trong XML, theo thứ tự.
fn sockets(xml: &str) -> Vec<Vec<&str>> {
    xml.split("<Skill ")
        .skip(1)
        .map(|s| {
            s.split("</Skill>")
                .next()
                .unwrap()
                .split(" gemId=\"")
                .skip(1)
                .filter_map(|g| g.split('"').next())
                .collect()
        })
        .collect()
}

struct Check {
    groups: Groups,
    wrong: Vec<String>,
}

impl Check {
    fn list(&mut self, what: &str, list: &[&str]) {
        if let Some((a, b)) = self.groups.pair(list) {
            self.wrong.push(format!("{what}: {a} đi chung với {b}"));
        }
    }

    /// Mọi lời khuyên của cố vấn: build sau khi đổi, từng đánh đổi, từng gợi ý cho skill phụ.
    fn advice(&mut self, what: &str, xml: &str, a: &Value) {
        let after = a["xml"].as_str().unwrap_or(xml);
        for g in sockets(after) {
            self.list(&format!("{what}, build sau khi đổi"), &g);
        }
        let swap = |g: &[&str], from: &str, to: &str| -> Vec<String> {
            g.iter()
                .map(|x| if *x == from { to } else { x }.to_string())
                .collect()
        };
        let id = |c: &Self, v: &Value| c.groups.name[v.as_str().unwrap()].clone();
        let mut swaps = Vec::new();
        for p in a["trades"]["picks"].as_array().into_iter().flatten() {
            if p["kind"] == "support" {
                swaps.push((id(self, &p["from"]), id(self, &p["name"])));
            }
        }
        for s in a["trades"]["skills"].as_array().into_iter().flatten() {
            swaps.push((id(self, &s["from"]), id(self, &s["to"])));
        }
        for (from, to) in swaps {
            // Cùng một support có thể nằm ở nhiều skill: lời khuyên đúng khi hợp với ít nhất một nhóm đang có nó.
            let fits = sockets(after)
                .iter()
                .filter(|g| g.contains(&from.as_str()))
                .any(|g| {
                    let new = swap(g, &from, &to);
                    let new: Vec<&str> = new.iter().map(String::as_str).collect();
                    self.groups.pair(&new).is_none()
                });
            if !fits {
                self.wrong
                    .push(format!("{what}: đổi {from} lấy {to} làm trùng nhóm"));
            }
        }
    }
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
    let mut c = Check {
        groups: Groups::read(&mut e),
        wrong: Vec::new(),
    };
    assert!(c.groups.clash(RAGE, BLOODTHIRST) && c.groups.clash(SIEGE, CONCENTRATED));
    let known: Vec<u32> = runeglass_buildgen::data::graph()
        .nodes
        .iter()
        .map(|n| n.h)
        .collect();
    let full = |e: &mut Engine, xml: &str, pool: &[&str]| -> Value {
        let req = json!({ "xml": xml, "seconds": 5, "support_pool": pool, "extra_pool": [], "known_nodes": known });
        serde_json::from_str(&e.call("advise", &req.to_string()).unwrap()).unwrap()
    };
    let ask = |e: &mut Engine, xml: &str, pool: &[&str], dest: Option<&[&str]>| -> Value {
        let mut req = json!({
            "xml": xml, "seconds": 10, "free_only": true, "support_pool": pool, "extra_pool": [], "known_nodes": known,
        });
        if let Some(list) = dest {
            let supports: Vec<Value> = list.iter().map(|s| json!({"id": s, "name": s})).collect();
            req["dest"] = json!({
                "skills": [{"id": SKILL, "name": "Boneshatter", "supports": supports}], "nodes": [], "later": [], "uniques": [],
            });
        }
        serde_json::from_str(&e.call("advise", &req.to_string()).unwrap()).unwrap()
    };
    let build = |e: &mut Engine, supports: &[&str]| -> String {
        let gems: Vec<&str> = [&[SKILL], supports].concat();
        let req = json!({
            "class": "Warrior", "ascendancy_id": "Warrior1", "level": 70, "defence": "Armour", "nodes": [], "gems": gems,
        });
        e.calc_gen(&req.to_string()).unwrap().xml.unwrap()
    };
    let pool = runeglass_buildgen::support_pool(70);
    let pool: Vec<&str> = pool.iter().map(String::as_str).collect();

    // Từng cặp quanh một build đang có Rage I.
    let xml = build(&mut e, &[RAGE, CONCENTRATED]);
    let more = [pool.clone(), vec![BLOODTHIRST, SIEGE]].concat();
    let req = json!({ "xml": xml, "seconds": 20, "top": 40, "level": 70, "support_pool": more });
    let s: Value = serde_json::from_str(&e.synergy(&req.to_string()).unwrap()).unwrap();
    let (singles, pairs) = (
        s["singles"].as_array().unwrap(),
        s["pairs"].as_array().unwrap(),
    );
    assert!(singles.len() > 20 && pairs.len() > 20);
    for x in singles {
        let id = x["id"].as_str().unwrap();
        c.list("đo riêng", &[RAGE, CONCENTRATED, id]);
    }
    for p in pairs {
        c.list(
            "đo cặp",
            &[p["a"].as_str().unwrap(), p["b"].as_str().unwrap()],
        );
    }

    // Ô trống mà chỉ còn support cùng nhóm: để trống.
    let r = ask(&mut e, &xml, &[BLOODTHIRST, RAGE_THREE, SIEGE], None);
    c.advice("danh sách ngắn", &xml, &r);
    // Chạy cả phần "Đánh đổi" và skill phụ (phần này cần cả bước trang bị nên chậm hơn).
    let r = full(&mut e, &xml, &[BLOODTHIRST, SIEGE, MAGNIFIED]);
    c.advice("đánh đổi", &xml, &r);
    let rapid = build(&mut e, &[RAPID, CONCENTRATED]);
    let r = ask(&mut e, &rapid, &[RIGWALD, SIEGE], None);
    c.advice("danh sách ngắn", &rapid, &r);
    // Danh sách thật của app.
    let r = ask(&mut e, &xml, &pool, None);
    c.advice("danh sách đủ", &xml, &r);
    // Đi theo guide: support của guide thế chỗ mọi viên cùng nhóm với nó.
    for (now, want) in [
        (vec![BLOODTHIRST], vec![RAGE_THREE]),
        (vec![MAGNIFIED, CONCENTRATED], vec![SIEGE]),
        // Guide ghi hai support cùng nhóm: chỉ gắn một, và nói đúng vì sao bỏ viên kia.
        (vec![], vec![RAGE_THREE, BLOODTHIRST]),
        // Guide ghi nhiều hơn năm ô: viên thừa là hết ô, không phải cùng nhóm.
        (vec![], SIX.to_vec()),
    ] {
        let xml = build(&mut e, &now);
        let r = ask(&mut e, &xml, &pool, Some(&want));
        c.advice("theo guide", &xml, &r);
        let after = r["xml"].as_str().unwrap_or(&xml);
        let on = &sockets(after)[0];
        for l in r["toward"]["later"].as_array().unwrap() {
            let id = l["name"].as_str().unwrap();
            let id = c.groups.name.get(id).map_or(id, String::as_str);
            let rival = on.iter().find(|g| c.groups.clash(g, id));
            let right = match rival {
                Some(g) => {
                    l["why"] == "category"
                        && c.groups.name[l["with"].as_str().unwrap_or_default()] == *g
                }
                None => l["why"] == "full" && on.len() == 6,
            };
            if !right {
                c.wrong.push(format!("theo guide: lý do bỏ sai: {l}"));
            }
        }
        if want.len() == 6 || want.contains(&BLOODTHIRST) {
            let n = r["toward"]["later"].as_array().unwrap().len();
            if n != 1 {
                c.wrong.push(format!(
                    "theo guide {want:?}: {n} viên chưa gắn được, phải là 1"
                ));
            }
        }
        let has = sockets(after)[0].iter().any(|g| want.contains(g));
        if !has {
            c.wrong
                .push(format!("theo guide: không gắn support nào trong {want:?}"));
        }
    }

    if let Some(path) = a.get(2) {
        let xml = std::fs::read_to_string(path).unwrap();
        let r = full(&mut e, &xml, &pool);
        c.advice(path, &xml, &r);
    }
    for w in &c.wrong {
        println!("SAI {w}");
    }
    assert!(
        c.wrong.is_empty(),
        "{} lời khuyên trùng nhóm",
        c.wrong.len()
    );
    println!("Không lời khuyên nào chứa hai support cùng nhóm.");
}
