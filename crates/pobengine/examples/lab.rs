//! Công cụ dev: phòng thử build. Với mỗi class, đo mọi skill bằng PoB, chọn các build khác kiểu
//! nhau rồi tối ưu từng build.
//! cargo run --release -p runeglass-pobengine --example lab -- <thư mục engine> <file.json ra> <số tiến trình> [class...]
//! `lab -- <thư mục engine> check <file.json>`: tính lại từng build đã lưu, báo build nào lệch số.
//! `lab -- <thư mục engine> one <class> <ascendancy> <id gem> [level]`: dựng một build, in ra JSON.
//! `lab -- <thư mục engine> gains <file.json>`: tính lại đóng góp của từng món đồ, ghi đè file.
//! `lab -- <thư mục engine> parts <poe2_plans.json>`: DPS từng phần skill của các build trong danh mục.
//! `lab -- <thư mục engine> plans <file.json>`: dựng lại các build của danh mục (poe2_plans.json), ghi vào file.
//! `lab -- <thư mục engine> kit <file.json> [số build]`: làm lại phần jewel, rune, anoint, flask, charm; không dựng lại build.
//! `lab -- <thư mục engine> merge <file cũ> <file mới>`: đo lại build cũ bằng cách tính hiện tại, giữ bản tốt hơn cho mỗi
//! skill, ghi vào file cũ. Lượt tìm sau không phải lúc nào cũng hơn lượt trước, nên dựng lại kho thì ghi ra file mới rồi gộp.
//! SECONDS=15 đổi thời gian tối ưu mỗi build; BUILDS=8 đổi số build mỗi class.
use runeglass_buildgen::{
    classes, data, generate,
    lab::{
        can_be_main, choose, is_plan, open, outliers, plans, style, Candidate, Catalog, Entry, Plan,
    },
    pob_request, skills_for, Generated, Request, SkillInfo, Stage,
};
use runeglass_pobengine::{lab, Engine, LabBuild, LabScreen};
use std::sync::Mutex;

const LEVEL: u32 = 90;

fn gem_name(id: &str) -> String {
    data::gems().get(id).map_or(id, |g| &g.name).to_string()
}

fn env(name: &str, default: usize) -> usize {
    std::env::var(name)
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(default)
}

/// Chạy `f` trên mọi phần tử bằng nhiều tiến trình PoB; giữ thứ tự đầu vào.
fn spread<T: Sync, R: Send>(
    engines: &mut [Engine],
    items: &[T],
    f: impl Fn(&mut Engine, &T) -> R + Sync,
) -> Vec<R> {
    let next = Mutex::new(0usize);
    let out = Mutex::new(Vec::new());
    std::thread::scope(|s| {
        for e in engines {
            s.spawn(|| loop {
                let i = {
                    let mut n = next.lock().unwrap();
                    *n += 1;
                    *n - 1
                };
                let Some(item) = items.get(i) else { break };
                let r = f(e, item);
                out.lock().unwrap().push((i, r));
            });
        }
    });
    let mut out = out.into_inner().unwrap();
    out.sort_by_key(|(i, _)| *i);
    out.into_iter().map(|(_, r)| r).collect()
}

fn build(class: &str, asc: &str, skill: &str) -> Generated {
    generate(&Request {
        class: class.into(),
        ascendancy: asc.into(),
        main_skill: skill.into(),
        level: LEVEL,
        defence: None,
    })
    .unwrap()
}

fn candidate(
    skill: &SkillInfo,
    asc: &str,
    weapon: &str,
    s: &runeglass_pobengine::LabStats,
) -> Candidate {
    Candidate {
        skill: skill.id.clone(),
        ascendancy: asc.into(),
        style: style(&skill.tags),
        weapon: weapon.into(),
        dps: s.stats.dps * s.mana_uptime,
        ehp: s.stats.ehp,
        shortage: s.attribute_shortage,
        fit: skill.fit,
    }
}

/// Kết quả của build kèm phần hoàn thiện, đúng như app tính lại.
fn full(e: &mut Engine, b: &Entry) -> runeglass_pobengine::Stats {
    let g = open(b).unwrap();
    e.calc_gen(&serde_json::to_string(&pob_request(&g)).unwrap())
        .unwrap()
}

fn off(b: &Entry, s: &runeglass_pobengine::Stats) -> f64 {
    let (dps, ehp) = b.kit.as_ref().map_or((b.dps, b.ehp), |k| (k.dps, k.ehp));
    (s.dps / dps - 1.0).abs().max((s.ehp / ehp - 1.0).abs())
}

/// Gộp hai kho: build trong danh mục lấy bản mạnh hơn, build tự tìm chọn lại từ cả hai bên.
fn merge(old: Vec<Entry>, new: Vec<Entry>, per_class: usize) -> Vec<Entry> {
    let strength = |e: &Entry| 0.6 * e.dps.max(1.0).ln() + 0.4 * e.ehp.max(1.0).ln();
    let (old_plans, old): (Vec<Entry>, Vec<Entry>) =
        old.into_iter().partition(|e| e.plan.is_some());
    let (new_plans, new): (Vec<Entry>, Vec<Entry>) =
        new.into_iter().partition(|e| e.plan.is_some());
    let all: Vec<Entry> = old.into_iter().chain(new).collect();
    let mut out = Vec::new();
    for c in classes() {
        let skills = skills_for(&c.name, Some(Stage::Endgame)).unwrap();
        let (mine, cands): (Vec<&Entry>, Vec<Candidate>) = all
            .iter()
            .filter(|e| e.class == c.name)
            .filter_map(|e| {
                let s = skills.iter().find(|s| s.id == e.gems[0])?;
                Some((
                    e,
                    Candidate {
                        skill: s.id.clone(),
                        ascendancy: e.ascendancy.clone(),
                        style: e.style,
                        weapon: e.weapon.clone(),
                        dps: e.dps * e.mana_uptime,
                        ehp: e.ehp,
                        shortage: e.shortage,
                        fit: s.fit,
                    },
                ))
            })
            .unzip();
        let mut picked: Vec<Entry> = choose(&cands, per_class)
            .into_iter()
            .map(|i| mine[i].clone())
            .collect();
        let dps: Vec<f64> = picked.iter().map(|e| e.dps).collect();
        for (e, odd) in picked.iter_mut().zip(outliers(&dps)) {
            e.doubtful = odd;
        }
        out.extend(picked);
    }
    out.extend(old_plans.into_iter().map(|e| {
        let id = &e.plan.as_ref().unwrap().id;
        let better = new_plans
            .iter()
            .find(|n| &n.plan.as_ref().unwrap().id == id && strength(n) > strength(&e));
        better.cloned().unwrap_or(e)
    }));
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
    if a[2] == "check" {
        let c: Catalog = serde_json::from_str(&std::fs::read_to_string(&a[3]).unwrap()).unwrap();
        let mut engines: Vec<Engine> = (0..4)
            .map(|_| Engine::spawn(&exe, std::path::Path::new(&a[1])).unwrap())
            .collect();
        let bad: usize = spread(&mut engines, &c.builds, |e, b| {
            let s = full(e, b);
            let off = off(b, &s);
            if off > 0.05 {
                let (dps, ehp) = b.kit.as_ref().map_or((b.dps, b.ehp), |k| (k.dps, k.ehp));
                eprintln!(
                    "lệch: {} {} DPS {:.0} -> {:.0}, EHP {:.0} -> {:.0}",
                    b.class,
                    gem_name(&b.gems[0]),
                    dps,
                    s.dps,
                    ehp,
                    s.ehp
                );
            }
            usize::from(off > 0.05)
        })
        .into_iter()
        .sum();
        eprintln!("{} build, {bad} build lệch quá 5%", c.builds.len());
        return;
    }
    if a[2] == "merge" {
        let read = |p: &str| -> Catalog {
            serde_json::from_str(&std::fs::read_to_string(p).unwrap()).unwrap()
        };
        let (old, new) = (read(&a[3]), read(&a[4]));
        let mut engines: Vec<Engine> = (0..env("WORKERS", 4))
            .map(|_| Engine::spawn(&exe, std::path::Path::new(&a[1])).unwrap())
            .collect();
        let old = spread(&mut engines, &old.builds, |e, b| {
            let mut b = b.clone();
            let s = full(e, &b);
            // Cách tính đã đổi với build này: đo lại và chọn lại phần hoàn thiện theo số mới.
            if off(&b, &s) > 0.01 {
                lab::complete(e, &mut b).unwrap();
            }
            b
        });
        let builds = merge(old, new.builds, env("BUILDS", 8));
        std::fs::write(
            &a[3],
            serde_json::to_string(&Catalog { builds, ..new }).unwrap() + "\n",
        )
        .unwrap();
        return;
    }
    if a[2] == "one" {
        let mut e = Engine::spawn(&exe, std::path::Path::new(&a[1])).unwrap();
        let level = a.get(6).map_or(LEVEL, |v| v.parse().unwrap());
        let b = generate(&Request {
            class: a[3].clone(),
            ascendancy: a[4].clone(),
            main_skill: a[5].clone(),
            level,
            defence: None,
        })
        .unwrap();
        let t = std::time::Instant::now();
        let tags = &data::gems().get(&a[5]).unwrap().tags;
        let entry = lab::build(&mut e, &b, tags, env("SECONDS", 12)).unwrap();
        println!("{}", serde_json::to_string_pretty(&entry).unwrap());
        eprintln!("{:?}", t.elapsed());
        return;
    }
    if a[2] == "gains" {
        let c: Catalog = serde_json::from_str(&std::fs::read_to_string(&a[3]).unwrap()).unwrap();
        let mut engines: Vec<Engine> = (0..4)
            .map(|_| Engine::spawn(&exe, std::path::Path::new(&a[1])).unwrap())
            .collect();
        let builds = spread(&mut engines, &c.builds, |e, b| {
            let mut b = b.clone();
            lab::weigh(e, &mut b).unwrap();
            b
        });
        let out = Catalog { builds, ..c };
        std::fs::write(&a[3], serde_json::to_string(&out).unwrap() + "\n").unwrap();
        return;
    }
    if a[2] == "kit" {
        let c: Catalog = serde_json::from_str(&std::fs::read_to_string(&a[3]).unwrap()).unwrap();
        let n = a
            .get(4)
            .map_or(c.builds.len(), |v| v.parse().unwrap())
            .min(c.builds.len());
        let mut engines: Vec<Engine> = (0..env("WORKERS", 4))
            .map(|_| Engine::spawn(&exe, std::path::Path::new(&a[1])).unwrap())
            .collect();
        let done = spread(&mut engines, &c.builds[..n], |e, b| {
            let t = std::time::Instant::now();
            let mut b = b.clone();
            // Build không làm được thì giữ như cũ.
            match lab::complete(e, &mut b) {
                Ok(()) => {
                    let k = b.kit.as_ref().unwrap();
                    eprintln!(
                        "{:<10} {:<28} DPS {:>8.0} -> {:>8.0} EHP {:>6.0} -> {:>6.0} jewel {} rune {} flask {} | {} ({:?})",
                        b.class, gem_name(&b.gems[0]), b.dps, k.dps, b.ehp, k.ehp, k.jewels.len(), k.runes.len(), k.flasks.len(),
                        k.anoints.first().map_or("", |x| &x.name), t.elapsed()
                    );
                    Some(b)
                }
                Err(x) => {
                    eprintln!("bỏ {} {}: {x}", b.class, gem_name(&b.gems[0]));
                    None
                }
            }
        });
        let mut builds = c.builds.clone();
        for (old, new) in builds.iter_mut().zip(done) {
            if let Some(new) = new {
                *old = new;
            }
        }
        std::fs::write(
            &a[3],
            serde_json::to_string(&Catalog { builds, ..c }).unwrap() + "\n",
        )
        .unwrap();
        return;
    }
    if a[2] == "parts" {
        // DPS từng phần skill của mọi build trong một file dạng poe2_plans.json, để chọn gem và phần skill.
        #[derive(serde::Deserialize)]
        struct File {
            plans: Vec<Plan>,
        }
        let f: File = serde_json::from_str(&std::fs::read_to_string(&a[3]).unwrap()).unwrap();
        let mut engines: Vec<Engine> = (0..env("WORKERS", 4))
            .map(|_| Engine::spawn(&exe, std::path::Path::new(&a[1])).unwrap())
            .collect();
        spread(&mut engines, &f.plans, |e, p| {
            let (_, mut r) = lab::plan_request(p, LEVEL, 1).unwrap();
            r["all_parts"] = true.into();
            match e.lab_screen(&r.to_string()) {
                Ok(s) => eprintln!(
                    "{:<44} {:<24} {:<14} x{} {}",
                    p.info.id,
                    gem_name(&p.skill),
                    s.weapon,
                    s.minions,
                    s.parts
                        .iter()
                        .map(|x| format!("{} {:.0}", x.label, x.dps))
                        .collect::<Vec<_>>()
                        .join(" | ")
                ),
                Err(x) => eprintln!("bỏ {}: {x}", p.info.id),
            }
        });
        return;
    }
    if a[2] == "plans" {
        // Dựng mọi build của danh mục rồi thay phần danh mục trong file; ONLY=<id,...> chỉ dựng vài build.
        let only = std::env::var("ONLY").ok();
        let plans: Vec<&Plan> = plans()
            .iter()
            .filter(|p| {
                only.as_ref()
                    .is_none_or(|o| o.split(',').any(|x| x == p.info.id))
            })
            .collect();
        let mut engines: Vec<Engine> = (0..env("WORKERS", 4))
            .map(|_| Engine::spawn(&exe, std::path::Path::new(&a[1])).unwrap())
            .collect();
        let done: Vec<Entry> =
            spread(&mut engines, &plans, |e, p| {
                let r = lab::build_plan(e, p, LEVEL, env("SECONDS", 15));
                match &r {
                    Ok(x) => {
                        eprintln!(
                    "{:<44} {:<16} DPS {:>8.0} EHP {:>6.0} thiếu {:>3.0} mana {:.2} x{} | {}",
                    p.info.id,
                    x.weapon,
                    x.dps,
                    x.ehp,
                    x.shortage,
                    x.mana_uptime,
                    x.minions,
                    x.extras.iter().map(|x| gem_name(&x.id)).collect::<Vec<_>>().join(", ")
                )
                    }
                    Err(x) => eprintln!("bỏ {}: {x}", p.info.id),
                }
                r.ok()
            })
            .into_iter()
            .flatten()
            .collect();
        let mut c: Catalog =
            serde_json::from_str(&std::fs::read_to_string(&a[3]).unwrap()).unwrap();
        let ids: Vec<&String> = done
            .iter()
            .filter_map(|e| Some(&e.plan.as_ref()?.id))
            .collect();
        c.builds.retain(|e| {
            e.plan
                .as_ref()
                .is_none_or(|p| only.is_some() && !ids.contains(&&p.id))
        });
        c.builds.extend(done.iter().cloned());
        std::fs::write(&a[3], serde_json::to_string(&c).unwrap() + "\n").unwrap();
        return;
    }
    let workers: usize = a[3].parse().unwrap();
    let mut engines: Vec<Engine> = (0..workers)
        .map(|_| Engine::spawn(&exe, std::path::Path::new(&a[1])).unwrap())
        .collect();
    let mut result = Vec::new();
    for c in classes() {
        if a.len() > 4 && !a[4..].contains(&c.name) {
            continue;
        }
        let t = std::time::Instant::now();
        let skills: Vec<SkillInfo> = skills_for(&c.name, Some(Stage::Endgame))
            .unwrap()
            .into_iter()
            .filter(|s| s.fits_class && can_be_main(&s.tags) && is_plan(&s.id))
            .collect();
        let screens: Vec<Option<LabScreen>> = spread(&mut engines, &skills, |e, s| {
            let b = build(&c.name, &c.ascendancies[0], &s.id);
            e.lab_screen(&lab::request(&b, 1, true).unwrap())
                .map_err(|x| eprintln!("bỏ {}: {x}", s.name))
                .ok()
        });
        let found: Vec<(usize, LabScreen)> = screens
            .into_iter()
            .enumerate()
            .filter_map(|(i, s)| Some((i, s?)))
            .collect();
        let cands: Vec<Candidate> = found
            .iter()
            .map(|(i, s)| candidate(&skills[*i], "", &s.weapon, &s.stats))
            .collect();
        if std::env::var("SHOW").is_ok() {
            let mut l: Vec<_> = cands.iter().collect();
            l.sort_by(|a, b| b.dps.total_cmp(&a.dps));
            for x in l {
                eprintln!(
                    "  {:>9.0} {:>6.0} thiếu {:>3.0} {:?} {} {}",
                    x.dps, x.ehp, x.shortage, x.style, x.weapon, x.skill
                );
            }
        }
        let short = choose(&cands, 14);
        eprintln!(
            "{} đo {} skill, giữ {} ({:?})",
            c.name,
            skills.len(),
            short.len(),
            t.elapsed()
        );
        let pairs: Vec<(&SkillInfo, String, &String)> = short
            .iter()
            .flat_map(|&k| {
                let (i, s) = &found[k];
                let skill = &skills[*i];
                c.ascendancies
                    .iter()
                    .map(move |x| (skill, s.weapon.clone(), x))
            })
            .collect();
        let quick: Vec<Option<LabBuild>> = spread(&mut engines, &pairs, |e, (s, weapon, asc)| {
            let mut b = build(&c.name, asc, &s.id);
            b.weapon = Some(weapon.clone());
            e.lab_build(&lab::request(&b, 4, true).unwrap())
                .map_err(|x| eprintln!("bỏ {} {asc}: {x}", s.name))
                .ok()
        });
        let (kept, cands): (Vec<usize>, Vec<Candidate>) = quick
            .iter()
            .enumerate()
            .filter_map(|(i, q)| {
                let q = q.as_ref()?;
                Some((i, candidate(pairs[i].0, pairs[i].2, &q.weapon, &q.after)))
            })
            .unzip();
        let picks: Vec<usize> = choose(&cands, env("BUILDS", 8))
            .into_iter()
            .map(|k| kept[k])
            .collect();
        eprintln!("{} chọn {} build ({:?})", c.name, picks.len(), t.elapsed());
        let seconds = env("SECONDS", 15);
        let done: Vec<Option<Entry>> = spread(&mut engines, &picks, |e, &i| {
            let (s, weapon, asc) = &pairs[i];
            let mut b = build(&c.name, asc, &s.id);
            b.weapon = Some(weapon.clone());
            lab::build(e, &b, &s.tags, seconds)
                .map_err(|x| eprintln!("bỏ {} {asc}: {x}", s.name))
                .ok()
        });
        let mut done: Vec<Entry> = done.into_iter().flatten().collect();
        // So với chính các build đã tối ưu của class: con số lạ thì gắn dấu ngờ.
        let measured: Vec<f64> = done.iter().map(|e| e.dps).collect();
        for (e, odd) in done.iter_mut().zip(outliers(&measured)) {
            e.doubtful = odd;
        }
        for e in &done {
            eprintln!(
                "  {:<34} {:<20} {:<15} DPS {:>7.0}{} EHP {:>6.0} thiếu {:>3.0} mana {:.2} x{} aura {} | {}",
                e.gems[0].rsplit('/').next().unwrap(),
                e.ascendancy,
                e.weapon,
                e.dps,
                if e.doubtful { "?" } else { " " },
                e.ehp,
                e.shortage,
                e.mana_uptime,
                e.minions,
                e.auras.iter().map(|a| a.rsplit('/').next().unwrap()).collect::<Vec<_>>().join(", "),
                e.extras
                    .iter()
                    .map(|x| format!("{:?} {} {}", x.role, x.id.rsplit("SkillGem").next().unwrap(), x.gives.join("+").replace("conditionEnemy", "")))
                    .collect::<Vec<_>>()
                    .join("; "),
            );
            if std::env::var("SHOW_GEAR").is_ok() {
                for g in &e.gear {
                    eprintln!(
                        "      {:<12} {} [{}] {}",
                        g.slot,
                        g.base,
                        g.implicit.join(" / "),
                        g.mods.join(" / ")
                    );
                }
                for u in &e.uniques {
                    eprintln!(
                        "      unique {} {} ({}) +{:.0}%",
                        u.slot,
                        u.name,
                        u.base,
                        u.gain * 100.0
                    );
                }
            }
        }
        result.extend(done);
        eprintln!("{} xong sau {:?}", c.name, t.elapsed());
    }
    let out = Catalog {
        version: runeglass_buildgen::data::graph().version.clone(),
        builds: result,
    };
    std::fs::write(&a[2], serde_json::to_string(&out).unwrap() + "\n").unwrap();
}
