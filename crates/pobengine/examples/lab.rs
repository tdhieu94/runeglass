//! Công cụ dev: phòng thử build. Với mỗi class, đo mọi skill bằng PoB, chọn các build khác kiểu
//! nhau rồi tối ưu từng build.
//! cargo run --release -p runeglass-pobengine --example lab -- <thư mục engine> <file.json ra> <số tiến trình> [class...]
//! `lab -- <thư mục engine> check <file.json>`: tính lại từng build đã lưu, báo build nào lệch số.
//! `lab -- <thư mục engine> one <class> <ascendancy> <id gem> [level]`: dựng một build, in ra JSON.
//! `lab -- <thư mục engine> gains <file.json>`: tính lại đóng góp của từng món đồ, ghi đè file.
//! `lab -- <thư mục engine> numbers <file.json>`: chỉ đo lại số của từng build theo cách tính hiện tại (kèm dấu DPS cao bất thường), giữ nguyên build và danh sách.
//! `lab -- <thư mục engine> parts <poe2_plans.json>`: DPS từng phần skill của các build trong danh mục.
//! `lab -- <thư mục engine> plans <file.json>`: dựng lại các build của danh mục (poe2_plans.json), ghi vào file.
//! `lab -- <thư mục engine> kit <file.json> [số build]`: làm lại phần jewel, rune, anoint, flask, charm; không dựng lại build.
//! `lab -- <thư mục engine> classes`: in tên các class dạng JSON, để lịch chạy định kỳ (.github/workflows/lab.yml) chia việc.
//! `lab -- <thư mục engine> merge <file cũ> <file mới>...`: đo lại mọi build bằng cách tính hiện tại, giữ bản tốt hơn cho mỗi
//! skill, ghi vào file cũ. Build không mở được nữa (gem đã bị game bỏ) thì loại ra và báo. Lượt tìm sau không phải lúc nào cũng hơn lượt trước, nên dựng lại kho thì ghi ra file mới rồi gộp.
//! Mỗi build được thử từ vài kiểu phòng thủ rồi giữ bản mạnh nhất, nên cả kho mất vài giờ trên 4 nhân. Build xong tới đâu ghi
//! tới đó vào `<file.json ra>.partial`; chạy lại cùng lệnh thì làm tiếp, xong thì file đó được xoá.
//! SECONDS=25 đổi thời gian tối ưu mỗi build; BUILDS đổi số build mỗi class (mặc định 10 cho đánh boss, 3 cho lối chơi khác).
//! RUNEGLASS_LAB_SEED=<số> cho lượt này thử skill và gem khác lượt trước.
//! PLAY=clear, tank hoặc cheap: tìm build cho lối chơi đó thay vì đánh boss, ghi ra file mới rồi `merge` vào kho.
use runeglass_buildgen::{
    classes, data, generate,
    lab::{
        can_be_main, choose_all, is_plan, keep_unpaid, open, outliers, plans, style, Candidate,
        Catalog, Entry, Plan, Play,
    },
    pob_request, skills_for, Generated, Request, SkillInfo, Stage,
};
use runeglass_pobengine::{lab, Engine, LabBuild, LabScreen, Stats};
use std::{
    collections::HashSet,
    hash::{Hash, Hasher},
    io::Write,
    sync::Mutex,
};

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

/// Lối chơi cần dựng: PLAY=boss (mặc định), clear, tank hoặc cheap.
fn play() -> Play {
    std::env::var("PLAY").map_or(Play::Boss, |v| serde_json::from_value(v.into()).unwrap())
}

/// Lượt có hạt giống thì xê dịch điểm đo nhanh tối đa 30%, để mỗi lượt dựng đầy đủ vài skill khác lượt trước. Chỉ quyết định skill
/// nào được dựng; bản dựng xong vẫn do PoB chấm và `merge` giữ bản mạnh hơn.
fn shake(seed: u64, skill: &str, asc: &str) -> f64 {
    if seed == 0 {
        return 1.0;
    }
    let mut h = std::hash::DefaultHasher::new();
    (seed, skill, asc).hash(&mut h);
    0.7 + 0.6 * (h.finish() % 1000) as f64 / 999.0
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
    play: Play,
) -> Candidate {
    Candidate {
        skill: skill.id.clone(),
        ascendancy: asc.into(),
        style: style(&skill.tags),
        weapon: weapon.into(),
        dps: s.offence(play),
        mark: play.mark(
            s.stats.boss_dps() * s.mana_uptime,
            s.stats.packs.unwrap_or(0.0),
            s.stats.hit.unwrap_or(f64::MAX),
        ),
        hit: s.stats.hit.unwrap_or(f64::MAX),
        shortage: s.attribute_shortage,
        fit: skill.fit,
    }
}

/// Kết quả của build kèm phần hoàn thiện, đúng như app tính lại.
fn full(e: &mut Engine, b: &Entry) -> Result<Stats, String> {
    let g = open(b).map_err(|x| x.to_string())?;
    e.calc_gen(&serde_json::to_string(&pob_request(&g)).unwrap())
        .map_err(|x| x.to_string())
}

/// Một build đã lưu và số đo lúc này, để so theo luật chung.
#[derive(Clone)]
struct Built {
    entry: Entry,
    now: Stats,
}

/// Đo lại một build đã lưu. Cách tính đã đổi với build này thì chọn lại phần hoàn thiện theo số mới.
fn remeasure(e: &mut Engine, b: &Entry) -> Result<Built, String> {
    let mut b = b.clone();
    if let Some((x, y)) = b.clash() {
        return Err(format!("{} và {} cùng nhóm", gem_name(x), gem_name(y)));
    }
    let mut now = full(e, &b)?;
    if off(&b, &now) > 0.01 {
        lab::complete(e, &mut b).map_err(|x| x.to_string())?;
        now = full(e, &b)?;
    }
    lab::write_upkeep(&mut b, &now);
    // DPS và EHP không cho thấy cách tính đòn Ambush đã đổi, nên build có đòn này luôn đo lại phần đó.
    if b.packs == 0.0 || b.hit == 0.0 || b.opener_dps > 0.0 {
        lab::count_extras(e, &mut b).map_err(|x| x.to_string())?;
    }
    Ok(Built { entry: b, now })
}

fn off(b: &Entry, s: &Stats) -> f64 {
    let (dps, ehp) = b.kit.as_ref().map_or((b.dps, b.ehp), |k| (k.dps, k.ehp));
    (s.dps / dps - 1.0).abs().max((s.ehp / ehp - 1.0).abs())
}

/// Hai bản dựng của cùng một chỗ trong kho: cùng build của danh mục, hoặc cùng skill, class và lối chơi.
fn same(a: &Entry, b: &Entry) -> bool {
    let id = |e: &Entry| e.plan.as_ref().map(|p| p.id.clone());
    (a.play, &a.class, &a.gems[0], id(a)) == (b.play, &b.class, &b.gems[0], id(b))
}

/// Mỗi chỗ trong kho giữ một bản, chọn bằng luật chung của Cố vấn (`lab::pick`). Bản đứng trước (đang có) thắng khi hai bản ngang nhau,
/// nếu không thì lịch chạy định kỳ sẽ đổi qua đổi lại mãi.
fn one_each(e: &mut Engine, play: Play, all: Vec<Built>) -> Vec<Built> {
    let mut spots: Vec<Vec<Built>> = Vec::new();
    for b in all {
        match spots.iter_mut().find(|s| same(&s[0].entry, &b.entry)) {
            Some(s) => s.push(b),
            None => spots.push(vec![b]),
        }
    }
    spots
        .into_iter()
        .map(|mut s| {
            let list: Vec<_> = s.iter().map(|b| (&b.now, lab::uptime(&b.now))).collect();
            let i = lab::pick(e, play, &list).unwrap();
            s.swap_remove(i)
        })
        .collect()
}

/// Gộp hai kho theo từng lối chơi. Build tìm được khi nhắm đánh boss mà dọn quái nhanh hoặc trâu hơn cả bản dựng riêng thì
/// cũng được vào danh sách đó; đồ rẻ thì không, vì hai bên không cùng mức đồ.
/// `unpaid`: build cũ không trả nổi Mana hoặc Life, chỉ ở lại khi chưa có build thay (`keep_unpaid`).
fn merge(e: &mut Engine, old: &[Built], new: &[Built], unpaid: &[Entry]) -> Vec<Entry> {
    let of = |play: Play| -> Vec<Built> {
        let mine = |b: &&Built| b.entry.play == play;
        old.iter()
            .filter(mine)
            .chain(new.iter().filter(mine))
            .cloned()
            .collect()
    };
    let boss = merge_play(e, of(Play::Boss), Play::Boss);
    let mut out: Vec<Entry> = boss.iter().map(|b| b.entry.clone()).collect();
    for play in [Play::Clear, Play::Tank, Play::Cheap] {
        let mut all = of(play);
        if play != Play::Cheap {
            all.extend(
                boss.iter()
                    .filter(|b| b.entry.plan.is_none() && !b.entry.doubtful)
                    .map(|b| Built {
                        entry: Entry {
                            play,
                            ..b.entry.clone()
                        },
                        now: b.now.clone(),
                    }),
            );
        }
        out.extend(merge_play(e, all, play).into_iter().map(|b| b.entry));
    }
    let n = out.len();
    keep_unpaid(&mut out, unpaid);
    for b in &out[n..] {
        eprintln!(
            "giữ lại {} {} ({:?}): chưa có build thay",
            b.class,
            gem_name(&b.gems[0]),
            b.play
        );
    }
    mark_all(&mut out);
    out
}

/// Gắn lại dấu ngờ cho cả kho theo số hiện có. Build đánh boss so với nhau trong cùng class; vài build mỗi class của lối chơi khác
/// không đủ để biết số nào là lạ, nên so với danh sách đánh boss.
fn mark_all(builds: &mut [Entry]) {
    let boss: Vec<(String, f64)> = builds
        .iter()
        .filter(|e| e.play == Play::Boss && e.plan.is_none())
        .map(|e| (e.class.clone(), e.dps))
        .collect();
    for e in builds.iter_mut().filter(|e| e.plan.is_none()) {
        let mut dps: Vec<f64> = boss
            .iter()
            .filter(|(class, _)| *class == e.class)
            .map(|(_, dps)| *dps)
            .collect();
        if e.play != Play::Boss {
            dps.push(e.dps);
        }
        // `outliers` so từng số với mốc của cả nhóm, nên lấy đúng dòng của build này.
        let i = dps.iter().position(|d| *d == e.dps).unwrap();
        e.doubtful = outliers(&dps)[i];
    }
}

/// Số build tự tìm của mỗi class cho một lối chơi. Danh sách đánh boss dài hơn vì là danh sách chính.
fn per_class(play: Play) -> usize {
    env("BUILDS", if play == Play::Boss { 10 } else { 3 })
}

/// Mỗi chỗ lấy một bản (`one_each`); build của danh mục giữ hết, build tự tìm thì chọn lại từ các bản đó.
fn merge_play(e: &mut Engine, all: Vec<Built>, play: Play) -> Vec<Built> {
    let (plans, all): (Vec<Built>, Vec<Built>) = one_each(e, play, all)
        .into_iter()
        .partition(|b| b.entry.plan.is_some());
    let (mine, cands): (Vec<Vec<&Built>>, Vec<Vec<Candidate>>) = classes()
        .iter()
        .map(|c| {
            let skills = skills_for(&c.name, Some(Stage::Endgame)).unwrap();
            all.iter()
                .filter(|b| b.entry.class == c.name)
                .filter_map(|b| {
                    let e = &b.entry;
                    let s = skills.iter().find(|s| s.id == e.gems[0])?;
                    Some((
                        b,
                        Candidate {
                            skill: s.id.clone(),
                            ascendancy: e.ascendancy.clone(),
                            style: e.style,
                            weapon: e.weapon.clone(),
                            mark: play.mark(e.boss_dps() * e.mana_uptime, e.packs, e.hit),
                            dps: play.offence(e.boss_dps() * e.mana_uptime, e.packs),
                            hit: e.hit,
                            shortage: e.shortage,
                            fit: s.fit,
                        },
                    ))
                })
                .unzip()
        })
        .unzip();
    let mut out = Vec::new();
    for (mine, picks) in mine.iter().zip(choose_all(&cands, per_class(play), play)) {
        let mut picked: Vec<Built> = picks.into_iter().map(|i| mine[i].clone()).collect();
        mark_odd(picked.iter_mut().map(|b| &mut b.entry).collect());
        out.extend(picked);
    }
    out.extend(plans);
    out
}

/// So với chính các build đã tối ưu của class: con số lạ thì gắn dấu ngờ.
fn mark_odd(builds: Vec<&mut Entry>) {
    let dps: Vec<f64> = builds.iter().map(|e| e.dps).collect();
    for (e, odd) in builds.into_iter().zip(outliers(&dps)) {
        e.doubtful = odd;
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
    if a[2] == "classes" {
        let names: Vec<String> = classes().into_iter().map(|c| c.name).collect();
        println!("{}", serde_json::to_string(&names).unwrap());
        return;
    }
    if a[2] == "check" {
        let c: Catalog = Catalog::parse(&std::fs::read_to_string(&a[3]).unwrap()).unwrap();
        let mut engines: Vec<Engine> = (0..4)
            .map(|_| Engine::spawn(&exe, std::path::Path::new(&a[1])).unwrap())
            .collect();
        let bad: usize = spread(&mut engines, &c.builds, |e, b| {
            let s = full(e, b).unwrap();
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
        let read = |p: &String| -> Vec<Entry> {
            Catalog::parse(&std::fs::read_to_string(p).unwrap())
                .unwrap()
                .builds
        };
        let old = read(&a[3]);
        // Nhiều file mới có thể chép nguyên phần không dựng lại của kho: chỉ đo mỗi build một lần.
        let mut seen: HashSet<String> = old
            .iter()
            .map(|b| serde_json::to_string(b).unwrap())
            .collect();
        let new: Vec<Entry> = a[4..]
            .iter()
            .flat_map(read)
            .filter(|b| seen.insert(serde_json::to_string(b).unwrap()))
            .collect();
        let mut engines: Vec<Engine> = (0..env("WORKERS", 4))
            .map(|_| Engine::spawn(&exe, std::path::Path::new(&a[1])).unwrap())
            .collect();
        let mut measure = |l: &[Entry]| -> Vec<Built> {
            spread(&mut engines, l, |e, b| {
                remeasure(e, b)
                    .map_err(|x| {
                        eprintln!("loại {} {}: {x}", b.class, gem_name(&b.gems[0]));
                    })
                    .ok()
            })
            .into_iter()
            .flatten()
            .collect()
        };
        let (mut old, mut new) = (measure(&old), measure(&new));
        // Build không đạt điều kiện vào danh sách thì không được giành chỗ của bản dùng được.
        let sound = |b: &Built| {
            let flaw = b.entry.barred();
            if let Some(x) = &flaw {
                eprintln!("loại {} {}: {x}", b.entry.class, gem_name(&b.entry.gems[0]));
            }
            flaw.is_none()
        };
        let unpaid: Vec<Entry> = old
            .iter()
            .map(|b| &b.entry)
            .filter(|b| b.plan.is_none() && b.starved().is_some())
            .cloned()
            .collect();
        old.retain(sound);
        new.retain(sound);
        let builds = merge(&mut engines[0], &old, &new, &unpaid);
        let known: Vec<&Entry> = old
            .iter()
            .chain(&new)
            .map(|b| &b.entry)
            .chain(&unpaid)
            .collect();
        let builds = spread(&mut engines, &builds, |e, b| {
            let mut b = b.clone();
            // Mượn từ danh sách đánh boss: đóng góp của từng món phải chấm lại theo lối chơi mới.
            if !known
                .iter()
                .any(|k| (k.play, &k.gems, &k.nodes) == (b.play, &b.gems, &b.nodes))
            {
                lab::weigh(e, &mut b).unwrap();
            }
            b
        });
        let version = data::graph().version.clone();
        std::fs::write(&a[3], Catalog::new(version, builds).to_json().unwrap()).unwrap();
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
        let entry = lab::build(&mut e, &b, tags, env("SECONDS", 12), false, play()).unwrap();
        println!("{}", serde_json::to_string_pretty(&entry).unwrap());
        eprintln!("{:?}", t.elapsed());
        return;
    }
    if a[2] == "gains" {
        let c: Catalog = Catalog::parse(&std::fs::read_to_string(&a[3]).unwrap()).unwrap();
        let mut engines: Vec<Engine> = (0..4)
            .map(|_| Engine::spawn(&exe, std::path::Path::new(&a[1])).unwrap())
            .collect();
        let builds = spread(&mut engines, &c.builds, |e, b| {
            let mut b = b.clone();
            lab::weigh(e, &mut b).unwrap();
            b
        });
        let out = Catalog::new(c.version, builds);
        std::fs::write(&a[3], out.to_json().unwrap()).unwrap();
        return;
    }
    if a[2] == "kit" {
        let c: Catalog = Catalog::parse(&std::fs::read_to_string(&a[3]).unwrap()).unwrap();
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
        std::fs::write(&a[3], Catalog::new(c.version, builds).to_json().unwrap()).unwrap();
        return;
    }
    if a[2] == "numbers" {
        let c: Catalog = Catalog::parse(&std::fs::read_to_string(&a[3]).unwrap()).unwrap();
        let mut engines: Vec<Engine> = (0..env("WORKERS", 4))
            .map(|_| Engine::spawn(&exe, std::path::Path::new(&a[1])).unwrap())
            .collect();
        let mut builds = spread(&mut engines, &c.builds, |e, b| {
            let mut b = b.clone();
            lab::renumber(e, &mut b).unwrap();
            b
        });
        mark_all(&mut builds);
        std::fs::write(&a[3], Catalog::new(c.version, builds).to_json().unwrap()).unwrap();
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
                let r = lab::build_plan(e, p, LEVEL, env("SECONDS", 25));
                match &r {
                    Ok(x) => {
                        eprintln!(
                    "{:<44} {:<16} DPS {:>8.0} (kèm Ambush {:.0}) EHP {:>6.0} thiếu {:>3.0} mana {:.2} x{} | {}",
                    p.info.id,
                    x.weapon,
                    x.dps,
                    x.opener_dps,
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
        let mut c: Catalog = Catalog::parse(&std::fs::read_to_string(&a[3]).unwrap()).unwrap();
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
        std::fs::write(&a[3], c.to_json().unwrap()).unwrap();
        return;
    }
    let play = play();
    let workers: usize = a[3].parse().unwrap();
    let mut engines: Vec<Engine> = (0..workers)
        .map(|_| Engine::spawn(&exe, std::path::Path::new(&a[1])).unwrap())
        .collect();
    let t = std::time::Instant::now();
    let all: Vec<_> = classes()
        .into_iter()
        .filter(|c| a.len() <= 4 || a[4..].contains(&c.name))
        .collect();

    // 1. Đo nhanh mọi skill hợp class.
    let skills: Vec<(usize, SkillInfo)> = all
        .iter()
        .enumerate()
        .flat_map(|(k, c)| {
            skills_for(&c.name, Some(Stage::Endgame))
                .unwrap()
                .into_iter()
                .filter(|s| s.fits_class && can_be_main(&s.tags) && is_plan(&s.id))
                .map(move |s| (k, s))
        })
        .collect();
    let screens: Vec<Option<LabScreen>> = spread(&mut engines, &skills, |e, (k, s)| {
        let b = build(&all[*k].name, &all[*k].ascendancies[0], &s.id);
        e.lab_screen(&lab::request(&b, 1, true, play).unwrap())
            .map_err(|x| eprintln!("bỏ {}: {x}", s.name))
            .ok()
    });
    let mut found: Vec<Vec<(&SkillInfo, String)>> = vec![Vec::new(); all.len()];
    let mut cands: Vec<Vec<Candidate>> = vec![Vec::new(); all.len()];
    for ((k, s), screen) in skills.iter().zip(&screens) {
        if let Some(x) = screen {
            cands[*k].push(candidate(s, "", &x.weapon, &x.stats, play));
            found[*k].push((s, x.weapon.clone()));
        }
    }
    if std::env::var("SHOW").is_ok() {
        for (c, l) in all.iter().zip(&cands) {
            let mut l: Vec<_> = l.iter().collect();
            l.sort_by(|a, b| b.dps.total_cmp(&a.dps));
            for x in l {
                eprintln!(
                    "  {} {:>9.0} {:>6.0} thiếu {:>3.0} {:?} {} {}",
                    c.name, x.dps, x.hit, x.shortage, x.style, x.weapon, x.skill
                );
            }
        }
    }

    // 2. Các skill đáng xem, thử với từng Ascendancy.
    let pairs: Vec<(usize, &SkillInfo, &String, &String)> =
        choose_all(&cands, env("SHORT", 20), play)
            .iter()
            .enumerate()
            .flat_map(|(k, short)| {
                let (found, c) = (&found[k], &all[k]);
                short.iter().flat_map(move |&i| {
                    c.ascendancies
                        .iter()
                        .map(move |x| (k, found[i].0, &found[i].1, x))
                })
            })
            .collect();
    eprintln!(
        "đo {} skill, thử {} cặp skill và Ascendancy ({:?})",
        skills.len(),
        pairs.len(),
        t.elapsed()
    );
    let quick: Vec<Option<LabBuild>> = spread(&mut engines, &pairs, |e, &(k, s, weapon, asc)| {
        let mut b = build(&all[k].name, asc, &s.id);
        b.weapon = Some(weapon.clone());
        e.lab_build(&lab::request(&b, 4, true, play).unwrap())
            .map_err(|x| eprintln!("bỏ {} {asc}: {x}", s.name))
            .ok()
    });
    let mut kept: Vec<Vec<usize>> = vec![Vec::new(); all.len()];
    let mut cands: Vec<Vec<Candidate>> = vec![Vec::new(); all.len()];
    for (i, q) in quick.iter().enumerate() {
        if let Some(q) = q {
            let (k, s, _, asc) = pairs[i];
            let mut c = candidate(s, asc, &q.weapon, &q.after, play);
            c.dps *= shake(lab::seed(), &s.id, asc);
            cands[k].push(c);
            kept[k].push(i);
        }
    }
    let picks: Vec<usize> = choose_all(&cands, per_class(play), play)
        .into_iter()
        .zip(&kept)
        .flat_map(|(p, kept)| p.into_iter().map(|i| kept[i]).collect::<Vec<_>>())
        .collect();
    let mut names: Vec<&str> = picks.iter().map(|&i| pairs[i].1.id.as_str()).collect();
    names.sort_unstable();
    names.dedup();
    eprintln!(
        "chọn {} build, {} skill khác nhau ({:?})",
        picks.len(),
        names.len(),
        t.elapsed()
    );

    // 3. Dựng đầy đủ, ghi dần để dừng giữa chừng không mất.
    let partial = format!("{}.partial", a[2]);
    let before: Vec<Entry> = std::fs::read_to_string(&partial)
        .unwrap_or_default()
        .lines()
        .filter_map(|l| serde_json::from_str(l).ok())
        .collect();
    let file = Mutex::new(
        std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&partial)
            .unwrap(),
    );
    let seconds = env("SECONDS", 25);
    let done: Vec<Option<Entry>> = spread(&mut engines, &picks, |e, &i| {
        let (k, s, weapon, asc) = pairs[i];
        let class = &all[k].name;
        if let Some(x) = before
            .iter()
            .find(|x| &x.class == class && x.gems[0] == s.id && &x.ascendancy == asc)
        {
            return Some(x.clone());
        }
        let mut b = build(class, asc, &s.id);
        b.weapon = Some(weapon.clone());
        let x = lab::build(e, &b, &s.tags, seconds, false, play)
            .map_err(|x| eprintln!("bỏ {} {asc}: {x}", s.name))
            .ok()?;
        writeln!(
            file.lock().unwrap(),
            "{}",
            serde_json::to_string(&x).unwrap()
        )
        .unwrap();
        show(&x);
        Some(x)
    });
    let mut done: Vec<Entry> = done.into_iter().flatten().collect();
    let mut builds = Vec::new();
    for c in &all {
        let mut mine: Vec<Entry> = done.extract_if(.., |e| e.class == c.name).collect();
        mark_odd(mine.iter_mut().collect());
        builds.extend(mine);
    }
    let out = Catalog::new(runeglass_buildgen::data::graph().version.clone(), builds);
    std::fs::write(&a[2], out.to_json().unwrap()).unwrap();
    std::fs::remove_file(&partial).unwrap();
    eprintln!("xong sau {:?}", t.elapsed());
}

fn show(e: &Entry) {
    eprintln!(
        "  {:<10} {:<28} {:<20} {:<15} DPS {:>7.0} dọn {:>5.1} EHP {:>6.0} thiếu {:>3.0} mana {:.2} x{} aura {} | {}",
        e.class,
        gem_name(&e.gems[0]),
        e.ascendancy,
        e.weapon,
        e.dps,
        e.packs,
        e.ehp,
        e.shortage,
        e.mana_uptime,
        e.minions,
        e.auras.iter().map(|a| gem_name(a)).collect::<Vec<_>>().join(", "),
        e.extras
            .iter()
            .map(|x| format!("{:?} {}", x.role, gem_name(&x.id)))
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
