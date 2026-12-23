//! Công cụ dev: phòng thử build. Với mỗi class, đo mọi skill bằng PoB, chọn các build khác kiểu
//! nhau rồi tối ưu từng build.
//! cargo run --release -p runeglass-pobengine --example lab -- <thư mục engine> <file.json ra> <số tiến trình> [class...]
//! `lab -- <thư mục engine> check <file.json>`: tính lại từng build đã lưu, báo build nào lệch số.
//! SECONDS=15 đổi thời gian tối ưu mỗi build; BUILDS=8 đổi số build mỗi class.
use runeglass_buildgen::{
    classes, data, generate,
    lab::{
        can_be_main, choose, extra_pool, is_plan, open, outliers, style, Candidate, Catalog, Entry,
        Extra, GearPiece, UniqueTip,
    },
    pob_request, skills_for, support_pool, Generated, Request, SkillInfo, Stage,
};
use runeglass_pobengine::{Engine, LabBuild, LabScreen};
use std::sync::Mutex;

const LEVEL: u32 = 90;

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

/// Yêu cầu cho phòng thử: cây chưa có điểm Ascendancy, thứ tự gợi ý gửi riêng.
fn request(b: &Generated, seconds: usize, quick: bool) -> String {
    let mut bare = b.clone();
    let order: Vec<u32> = bare.ascendancy_nodes.drain(..).map(|a| a.hash).collect();
    let mut r = serde_json::to_value(pob_request(&bare)).unwrap();
    r["gear"] = "rare".into();
    r["asc_order"] = serde_json::json!(order);
    r["support_pool"] = serde_json::json!(support_pool(LEVEL));
    let known: Vec<u32> = data::graph().nodes.iter().map(|n| n.h).collect();
    r["known_nodes"] = serde_json::json!(known);
    r["extra_pool"] = serde_json::json!(extra_pool(LEVEL));
    r["weight"] = 0.6.into();
    r["seconds"] = seconds.into();
    r["quick"] = quick.into();
    r.to_string()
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
            let g = open(b).unwrap();
            let s = e
                .calc_gen(&serde_json::to_string(&pob_request(&g)).unwrap())
                .unwrap();
            let off = (s.dps / b.dps - 1.0).abs().max((s.ehp / b.ehp - 1.0).abs());
            if off > 0.05 {
                eprintln!(
                    "lệch: {} {} DPS {:.0} -> {:.0}, EHP {:.0} -> {:.0}",
                    b.class, g.main_skill.name, b.dps, s.dps, b.ehp, s.ehp
                );
            }
            usize::from(off > 0.05)
        })
        .into_iter()
        .sum();
        eprintln!("{} build, {bad} build lệch quá 5%", c.builds.len());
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
            e.lab_screen(&request(&b, 1, true))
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
            e.lab_build(&request(&b, 4, true))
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
            let r = e
                .lab_build(&request(&b, seconds, false))
                .map_err(|x| eprintln!("bỏ {} {asc}: {x}", s.name))
                .ok()?;
            let x = &r.after;
            let mut entry = Entry {
                class: c.name.clone(),
                ascendancy: b.ascendancy.clone(),
                level: LEVEL,
                style: style(&s.tags),
                weapon: r.weapon.clone(),
                minions: r.minions,
                nodes: r.nodes.clone(),
                gems: r.gems.clone(),
                auras: r.auras.iter().map(|a| a.id.clone()).collect(),
                extras: r
                    .combo
                    .iter()
                    .map(|c| Extra {
                        id: c.id.clone(),
                        role: serde_json::from_value(c.role.clone().into()).unwrap(),
                        gives: c.gives.clone(),
                    })
                    .collect(),
                gear: r
                    .items
                    .iter()
                    .map(|g| GearPiece {
                        slot: g.slot.clone(),
                        base: g.base.clone(),
                        implicit: g.implicit.clone(),
                        mods: g.mods.clone(),
                    })
                    .collect(),
                uniques: r
                    .uniques
                    .iter()
                    .map(|u| UniqueTip {
                        slot: u.slot.clone(),
                        name: u.name.clone(),
                        base: u.base.clone(),
                        gain: (u.gain * 1000.0).round() / 1000.0,
                    })
                    .collect(),
                dps: x.stats.dps.round(),
                ehp: x.stats.ehp.round(),
                life: x.stats.life.round(),
                energy_shield: x.stats.energy_shield.round(),
                shortage: x.attribute_shortage.round(),
                mana_uptime: (x.mana_uptime * 100.0).round() / 100.0,
                doubtful: false,
            };
            // Số ghi lại là số đo từ chính bản lưu, đúng như app sẽ tính lại.
            let g = open(&entry).ok()?;
            let s = e
                .calc_gen(&serde_json::to_string(&pob_request(&g)).unwrap())
                .ok()?;
            entry.dps = s.dps.round();
            entry.ehp = s.ehp.round();
            entry.life = s.life.round();
            entry.energy_shield = s.energy_shield.round();
            Some(entry)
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
