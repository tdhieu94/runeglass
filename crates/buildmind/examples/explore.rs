//! Công cụ dev: xem kiến thức và bài học quanh một kỹ năng.
//! cargo run -p runeglass-buildmind --example explore -- <knowledge.json> <tên kỹ năng> [synergy.json…]
use runeglass_buildmind::{links, Knowledge, Measured, Memory, Mod};
use std::collections::HashMap;

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let k = Knowledge::parse(&std::fs::read_to_string(&a[1]).unwrap()).unwrap();
    let s = k.skills.iter().find(|s| s.name == a[2]).expect("kỹ năng");
    let sup: Vec<_> = k.supports_for(s).collect();
    println!("{} ({:?}): {} support gắn được", s.name, s.types, sup.len());

    let mut mem = Memory::default();
    let mut mods: HashMap<String, (&str, &[Mod])> = HashMap::new();
    mods.extend(
        k.skills
            .iter()
            .map(|x| (x.id.clone(), (x.name.as_str(), &x.mods[..]))),
    );
    mods.extend(
        k.supports
            .iter()
            .map(|x| (x.id.clone(), (x.name.as_str(), &x.mods[..]))),
    );
    mods.extend(
        k.passives
            .iter()
            .filter(|p| p.class.is_none())
            .map(|x| (x.h.to_string(), (x.name.as_str(), &x.mods[..]))),
    );
    for f in &a[3..] {
        let m: Measured = serde_json::from_str(&std::fs::read_to_string(f).unwrap()).unwrap();
        let missing = m
            .singles
            .iter()
            .filter(|x| x.kind == "support" && !sup.iter().any(|s| s.id == x.id))
            .count();
        println!(
            "{f}: {} phép tính, {missing} support PoB nhận mà luật ở đây không nhận",
            m.evals
        );
        mem.learn("dev", &m);
        for p in m.pairs.iter().take(8).chain(m.pairs.iter().rev().take(4)) {
            let (Some(x), Some(y)) = (mods.get(&p.a), mods.get(&p.b)) else {
                continue;
            };
            println!(
                "{:+.3} (cả hai {:+.3})  {} + {}  {:?}",
                p.synergy,
                p.gain,
                x.0,
                y.0,
                links(x.1, y.1)
            );
        }
    }
}
