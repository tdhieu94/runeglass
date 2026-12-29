//! Công cụ dev: bài học (`buildgen::recall`) có làm bộ dựng build mạnh hơn không.
//! cargo run --release -p runeglass-pobengine --example learn -- <thư mục engine> <file.jsonl ra> <số skill mỗi class> <số chọn mẫu> [giây]
//! Mỗi skill được giấu hẳn khỏi bài học, rồi dựng từ cả ba điểm xuất phát, có và không có bài học, cùng số giây tối ưu.
//! Dùng 4 tiến trình, 2 skill mỗi class mất khoảng 17 phút. `v` là điểm của bộ dựng: hơn 0,06 tương đương khoảng 10% DPS.
use runeglass_buildgen::{
    classes, generate,
    lab::{can_be_main, catalog, is_plan, Entry, Play},
    recall::recall,
    skills_for, Defence, Request, Stage,
};
use runeglass_pobengine::{lab, Engine};
use std::{
    hash::{DefaultHasher, Hash, Hasher},
    io::Write,
    path::Path,
    sync::Mutex,
    time::Instant,
};

const LEVEL: u32 = 90;

/// Một skill thử: các dòng "tên điểm xuất phát, có học không, điểm, giây".
fn compare(
    e: &mut Engine,
    class: &str,
    asc: &str,
    skill: &str,
    seconds: usize,
) -> Result<serde_json::Value, Box<dyn std::error::Error>> {
    let make = |d: Option<Defence>| {
        generate(&Request {
            class: class.into(),
            ascendancy: asc.into(),
            main_skill: skill.into(),
            level: LEVEL,
            defence: d,
        })
    };
    let mut base = make(None)?;
    let weapon = e
        .lab_screen(&lab::request(&base, 1, true, Play::Boss)?)?
        .weapon;
    base.weapon = Some(weapon.clone());
    let others: Vec<&Entry> = catalog()
        .builds
        .iter()
        .filter(|b| b.gems[0] != skill)
        .collect();
    let learned = recall(&others, class, skill, Some(&weapon));
    let mut best = [f64::MIN; 2];
    let mut spent = [0.0; 2];
    let mut runs = Vec::new();
    for d in [None, Some(Defence::Evasion), Some(Defence::EnergyShield)] {
        let mut b = make(d)?;
        b.weapon = Some(weapon.clone());
        let mut req: serde_json::Value =
            serde_json::from_str(&lab::request(&b, seconds, false, Play::Boss)?)?;
        for (k, memory) in [serde_json::Value::Null, serde_json::to_value(&learned)?]
            .into_iter()
            .enumerate()
        {
            req["learned"] = memory;
            let t = Instant::now();
            let r = e.lab_build(&req.to_string())?;
            let v = Play::Boss.strength(
                r.after.offence(Play::Boss),
                r.after.stats.hit.unwrap_or(f64::MAX),
            );
            best[k] = best[k].max(v);
            spent[k] += t.elapsed().as_secs_f64();
            runs.push(serde_json::json!({"start": b.defence.label(), "learned": k == 1, "v": v,
                "dps": r.after.stats.dps, "hit": r.after.stats.hit, "shortage": r.after.attribute_shortage, "nodes": r.nodes.len(), "gems": r.gems}));
        }
    }
    Ok(
        serde_json::json!({"class": class, "ascendancy": asc, "skill": skill, "weapon": weapon,
        "without": best[0], "with": best[1], "seconds_without": spent[0], "seconds_with": spent[1], "runs": runs}),
    )
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    if a.get(1).map(String::as_str) == Some(runeglass_pobengine::worker::FLAG) {
        std::process::exit(runeglass_pobengine::worker::run(Path::new(&a[2])));
    }
    let exe = std::env::current_exe().unwrap();
    let (per, salt): (usize, usize) = (a[3].parse().unwrap(), a[4].parse().unwrap());
    let seconds = a.get(5).map_or(12, |v| v.parse().unwrap());
    let mut tests = Vec::new();
    for c in classes() {
        let mut l: Vec<_> = skills_for(&c.name, Some(Stage::Endgame))
            .unwrap()
            .into_iter()
            .filter(|s| s.fits_class && can_be_main(&s.tags) && is_plan(&s.id))
            .collect();
        l.sort_by_key(|s| {
            let mut h = DefaultHasher::new();
            (&c.name, salt, &s.id).hash(&mut h);
            h.finish()
        });
        for (i, s) in l.into_iter().take(per).enumerate() {
            let asc = &c.ascendancies[(i + salt) % c.ascendancies.len()];
            tests.push((c.name.clone(), asc.clone(), s.id));
        }
    }
    let queue = Mutex::new(tests.into_iter());
    let out = Mutex::new((std::fs::File::create(&a[2]).unwrap(), Vec::new()));
    std::thread::scope(|s| {
        for _ in 0..4 {
            s.spawn(|| {
                let mut e = Engine::spawn(&exe, Path::new(&a[1])).unwrap();
                loop {
                    let Some((class, asc, skill)) = queue.lock().unwrap().next() else {
                        break;
                    };
                    match compare(&mut e, &class, &asc, &skill, seconds) {
                        Ok(r) => {
                            let n = |k: &str| r[k].as_f64().unwrap();
                            eprintln!(
                                "{class:<10} {:<36} không học {:.2} ({:.0}s)  có học {:.2} ({:.0}s)",
                                skill.rsplit('/').next().unwrap(),
                                n("without"),
                                n("seconds_without"),
                                n("with"),
                                n("seconds_with")
                            );
                            let mut o = out.lock().unwrap();
                            writeln!(o.0, "{r}").unwrap();
                            o.1.push((n("with") - n("without"), n("seconds_with"), n("seconds_without")));
                        }
                        Err(x) => eprintln!("bỏ {skill}: {x}"),
                    }
                }
            });
        }
    });
    let rows = out.into_inner().unwrap().1;
    let n = rows.len().max(1) as f64;
    eprintln!(
        "{} skill: hơn {}, kém {}, trung bình {:+.3}, thời gian bằng {:.0}%",
        rows.len(),
        rows.iter().filter(|r| r.0 > 0.01).count(),
        rows.iter().filter(|r| r.0 < -0.01).count(),
        rows.iter().map(|r| r.0).sum::<f64>() / n,
        100.0 * rows.iter().map(|r| r.1).sum::<f64>() / rows.iter().map(|r| r.2).sum::<f64>()
    );
}
