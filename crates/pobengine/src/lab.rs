//! Dựng một build hoàn chỉnh từ class, Ascendancy và skill chính bằng phép tính của PoB.
//! Dùng chung cho danh sách build có sẵn (example `lab`) và build người chơi tự chọn skill trong app.

use crate::{Engine, EngineError, LabBuild, LabStats, Stats};
use runeglass_buildgen::{
    ascendancy_points, data, generate,
    lab::{
        catalog, extra_pool, open, style, Entry, Extra, Fuel, GearPiece, Kit, Pace, Paid, Plan,
        Play, Team, UniqueTip,
    },
    pob_request,
    recall::recall,
    support_pool, Defence, Generated, Request,
};

/// Cách chấm của lối chơi, gửi kèm mọi yêu cầu cho phòng thử.
fn aim(r: &mut serde_json::Value, play: Play) {
    r["weight"] = play.weight().into();
    r["clear"] = play.clear().into();
    r["cheap"] = play.cheap().into();
}

fn bad(e: impl std::fmt::Display) -> EngineError {
    EngineError::Io(format!("build phòng thử lỗi: {e}"))
}

/// Số hạt giống của lượt dựng (RUNEGLASS_LAB_SEED). Mỗi số cho bộ dựng đo một nhóm thứ lạ khác, để lượt chạy định kỳ sau không
/// lặp lại lượt trước. App không đặt nên luôn là 0.
pub fn seed() -> u64 {
    std::env::var("RUNEGLASS_LAB_SEED")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(0)
}

/// Yêu cầu cho phòng thử: cây chưa có điểm Ascendancy, thứ tự gợi ý gửi riêng.
/// `quick`: chỉ chọn Ascendancy, để so các Ascendancy với nhau. Dựng đầy đủ thì kèm bài học từ kho build (`learned`).
pub fn request(
    b: &Generated,
    seconds: usize,
    quick: bool,
    play: Play,
) -> Result<String, EngineError> {
    let mut bare = b.clone();
    let order: Vec<u32> = bare.ascendancy_nodes.drain(..).map(|a| a.hash).collect();
    let mut r = serde_json::to_value(pob_request(&bare)).map_err(bad)?;
    r["gear"] = "rare".into();
    r["asc_points"] = ascendancy_points(b.level).into();
    r["asc_order"] = serde_json::json!(order);
    r["support_pool"] = serde_json::json!(support_pool(b.level));
    let known: Vec<u32> = data::graph().nodes.iter().map(|n| n.h).collect();
    r["known_nodes"] = serde_json::json!(known);
    r["extra_pool"] = serde_json::json!(extra_pool(b.level));
    aim(&mut r, play);
    r["seconds"] = seconds.into();
    r["quick"] = quick.into();
    if !quick {
        let builds: Vec<&Entry> = catalog().builds.iter().collect();
        let known = recall(&builds, &b.class, &b.main_skill.id, b.weapon.as_deref());
        r["seed"] = (seed() % 1000).into();
        r["learned"] = serde_json::to_value(known).map_err(bad)?;
    }
    Ok(r.to_string())
}

/// Yêu cầu tính lại một build đã lưu, chưa có phần hoàn thiện. Chỉ giữ hai flask của nó: DPS của Mana Tempest theo Mana từ flask, nên số trước và sau
/// phần hoàn thiện phải đo với cùng một flask. Charm, jewel, rune, anoint thì bỏ.
fn bare(entry: &Entry) -> Result<serde_json::Value, EngineError> {
    let mut b = open(entry).map_err(bad)?;
    b.kit = b.kit.and_then(|k| {
        let flasks: Vec<_> = k
            .flasks
            .into_iter()
            .filter(|f| f.piece.slot.starts_with("Flask"))
            .collect();
        (!flasks.is_empty()).then(|| Kit {
            flasks,
            ..Kit::default()
        })
    });
    let mut r = serde_json::to_value(pob_request(&b)).map_err(bad)?;
    aim(&mut r, entry.play);
    Ok(r)
}

/// Thêm jewel, rune, anoint, flask và charm vào build, rồi đo lại mọi chỉ số.
pub fn complete(engine: &mut Engine, entry: &mut Entry) -> Result<Stats, EngineError> {
    let now = fit_kit(engine, entry)?;
    weigh(engine, entry)?;
    Ok(now)
}

/// Như `complete`, chưa ghi đóng góp của từng món (`weigh`): đủ để biết build có vào được kho không. Còn hệ dưới 75% kháng thì chọn lại một
/// lượt, lần này bù kháng trước.
fn fit_kit(engine: &mut Engine, entry: &mut Entry) -> Result<Stats, EngineError> {
    let old = entry.clone();
    let now = fit_once(engine, entry, false)?;
    if short_resist(&now) == 0.0 {
        return Ok(now);
    }
    let mut filled = old;
    let s = fit_once(engine, &mut filled, true)?;
    if short_resist(&s) < short_resist(&now)
        && (filled.barred().is_none() || entry.barred().is_some())
    {
        *entry = filled;
        return Ok(s);
    }
    Ok(now)
}

/// Kháng nguyên tố của build còn thiếu bao nhiêu điểm so với 75%, cộng cả ba hệ.
pub fn short_resist(s: &Stats) -> f64 {
    ["FireResist", "ColdResist", "LightningResist"]
        .iter()
        // nguồn: crates/buildgen/data/codex/formulas.json, mức tối đa thường là 75%
        .map(|k| (75.0 - s.mark[k].as_f64().unwrap_or(75.0)).max(0.0))
        .sum()
}

fn fit_once(engine: &mut Engine, entry: &mut Entry, fill: bool) -> Result<Stats, EngineError> {
    let mut r = bare(entry)?;
    r["fill"] = fill.into();
    let known: Vec<u32> = data::graph().nodes.iter().map(|n| n.h).collect();
    r["known_nodes"] = serde_json::json!(known);
    let out = engine.lab_kit(&r.to_string())?;
    entry.nodes = out.nodes;
    entry.kit = Some(out.kit);
    measure_bare(engine, entry)?;
    let now = measure_kit(engine, entry)?;
    if let Some(k) = &mut entry.kit {
        for j in &mut k.jewels {
            j.piece.gain = (j.piece.gain * 1000.0).round() / 1000.0;
        }
    }
    Ok(now)
}

/// Support thêm điều kiện dùng (`USAGE` trong `runeglass_pob.lua`) không được tính vào số của build, nên không được nằm trên thẻ: thay bằng viên
/// được tính, rồi hoàn thiện và đo lại. Build không có viên nào thì để nguyên. Trả tên các viên đã thay và số đo sau khi thay. Khi gộp kho phải gọi cho cả bản cũ lẫn
/// bản mới trước khi so, vì bản nào cũng có thể thắng.
pub fn swap_held(
    engine: &mut Engine,
    entry: &mut Entry,
) -> Result<Option<(Vec<String>, Stats)>, EngineError> {
    let mut r = serde_json::to_value(pob_request(&open(entry).map_err(bad)?)).map_err(bad)?;
    aim(&mut r, entry.play);
    r["support_pool"] = serde_json::json!(support_pool(entry.level));
    let out = engine.lab_swap(&r.to_string())?;
    if out.held.is_empty() {
        return Ok(None);
    }
    let old = entry.clone();
    entry.gems = out.gems;
    let mut now = fit_kit(engine, entry)?;
    // Viên mới hoặc phần hoàn thiện mới tốn thêm Mana thì build có khi không còn đạt điều kiện vào kho. Lùi từng bước: giữ phần hoàn thiện cũ, rồi
    // chỉ bỏ viên cũ ra (số đúng bằng số đang ghi trong kho), rồi bỏ viên và chọn lại phần hoàn thiện.
    if entry.barred().is_some() {
        for (gems, anew) in [
            (&entry.gems.clone(), false),
            (&out.without, false),
            (&out.without, true),
        ] {
            let mut x = Entry {
                gems: gems.clone(),
                ..old.clone()
            };
            let s = if anew {
                fit_kit(engine, &mut x)?
            } else {
                measure_bare(engine, &mut x)?;
                measure_kit(engine, &mut x)?
            };
            if x.barred().is_none() {
                (*entry, now) = (x, s);
                break;
            }
        }
    }
    weigh(engine, entry)?;
    Ok(Some((out.held, now)))
}

fn round_packs(v: Option<f64>) -> f64 {
    (v.unwrap_or(0.0) * 10.0).round() / 10.0
}

/// Miễn nhiễm mọi hệ thì không có số: ghi 0, như build chưa đo.
fn round_hit(v: Option<f64>) -> f64 {
    v.unwrap_or(0.0).round()
}

/// Số của build chưa kèm phần hoàn thiện. Số ghi lại là số đo từ chính bản lưu, đúng như app sẽ tính lại.
fn measure_bare(engine: &mut Engine, entry: &mut Entry) -> Result<(), EngineError> {
    let s = engine.calc_gen(&bare(entry)?.to_string())?;
    entry.dps = s.dps.round();
    entry.opener_dps = s.ambush.as_ref().map_or(0.0, |a| a.dps.round());
    entry.packs = round_packs(s.packs);
    entry.hit = round_hit(s.hit);
    entry.ehp = s.ehp.round();
    entry.life = s.life.round();
    entry.energy_shield = s.energy_shield.round();
    Ok(())
}

/// Phần thời gian đánh được khi đánh liên tục (0 đến 1): trả nổi cả Mana lẫn Life, như `LIFE.sustain` trong `runeglass_pob.lua`.
pub fn uptime(s: &Stats) -> f64 {
    s.assumes.as_ref().map_or(1.0, |a| {
        [a.mana, a.life]
            .iter()
            .flatten()
            .fold(1.0, |least: f64, x| least.min(x.uptime))
    })
}

/// Ghi phần thời gian trả nổi Mana và Life của build kèm phần hoàn thiện.
pub fn write_upkeep(entry: &mut Entry, s: &Stats) {
    // Chưa đủ thì không được làm tròn thành đủ.
    let round = |v: f64| {
        if v < 1.0 {
            (v * 100.0).round().min(99.0) / 100.0
        } else {
            1.0
        }
    };
    let paid = |x: Option<runeglass_buildscore::Upkeep>| {
        x.filter(|x| x.bare < 1.0 || x.uptime < 1.0).map(|x| Paid {
            bare: round(x.bare),
            drink: round(x.uptime),
        })
    };
    entry.mana_uptime = round(uptime(s));
    entry.mana = paid(s.assumes.as_ref().and_then(|a| a.mana));
    entry.life_cost = paid(s.assumes.as_ref().and_then(|a| a.life));
}

/// Ghi nhịp bấm từng skill phụ, Charge, Infusion, đội đệ của skill chính, và thứ có dòng chưa tính, để thẻ nói được mà không cần PoB.
fn write_rhythm(entry: &mut Entry, s: &Stats) {
    let a = s.assumes.as_ref();
    let round = |v: f64, n: f64| (v * n).round() / n;
    for x in &mut entry.extras {
        let o = a.and_then(|a| a.openers.iter().find(|o| o.id == x.id));
        x.pace = o.map(|o| Pace {
            every: o.every.map(|v| round(v, 10.0)),
            busy: round(o.busy, 1000.0),
            alone: o.alone.clone(),
            map: o.map.map(|v| round(v, 10.0)),
        });
    }
    entry.fuel = a.and_then(|a| a.fuel.as_ref()).map(Fuel::stored);
    entry.alone = a.and_then(|a| a.alone.clone());
    entry.uncounted = Vec::new();
    for u in &s.uncounted {
        if !entry.uncounted.contains(&u.name) {
            entry.uncounted.push(u.name.clone());
        }
    }
    entry.team = a.and_then(|a| a.minions.as_ref()).map(Team::stored);
    if let Some(m) = &entry.team {
        entry.minions = m.count.round() as u32;
    }
}

/// Đo lại mọi số của một build đã lưu bằng cách tính hiện tại, giữ nguyên gem, cây, đồ và phần hoàn thiện.
pub fn renumber(engine: &mut Engine, entry: &mut Entry) -> Result<Stats, EngineError> {
    measure_bare(engine, entry)?;
    weigh(engine, entry)?;
    measure_kit(engine, entry)
}

/// Số của build kèm phần hoàn thiện, ghi vào `kit`.
fn measure_kit(engine: &mut Engine, entry: &mut Entry) -> Result<Stats, EngineError> {
    let full = pob_request(&open(entry).map_err(bad)?);
    let s = engine.calc_gen(&serde_json::to_string(&full).map_err(bad)?)?;
    if let Some(k) = &mut entry.kit {
        (k.dps, k.ehp) = (s.dps.round(), s.ehp.round());
        (k.life, k.energy_shield) = (s.life.round(), s.energy_shield.round());
        k.packs = round_packs(s.packs);
        k.hit = round_hit(s.hit);
    }
    write_upkeep(entry, &s);
    write_rhythm(entry, &s);
    Ok(s)
}

/// Đo lại số bầy dọn được, đòn Ambush và đòn lớn nhất chịu được của build đã lưu từ trước khi app đo chúng, hoặc bằng cách tính cũ.
pub fn count_extras(engine: &mut Engine, entry: &mut Entry) -> Result<(), EngineError> {
    let s = engine.calc_gen(&bare(entry)?.to_string())?;
    entry.opener_dps = s.ambush.as_ref().map_or(0.0, |a| a.dps.round());
    entry.packs = round_packs(s.packs);
    entry.hit = round_hit(s.hit);
    let full = pob_request(&open(entry).map_err(bad)?);
    let s = engine.calc_gen(&serde_json::to_string(&full).map_err(bad)?)?;
    if let Some(k) = &mut entry.kit {
        k.packs = round_packs(s.packs);
        k.hit = round_hit(s.hit);
    }
    Ok(())
}

/// Kết quả của build kèm phần hoàn thiện, đúng như app tính lại.
pub fn full(e: &mut Engine, b: &Entry) -> Result<Stats, EngineError> {
    let g = open(b).map_err(bad)?;
    e.calc_gen(&serde_json::to_string(&pob_request(&g)).map_err(bad)?)
}

/// Một build đã lưu và số đo lúc này, để so theo luật chung.
#[derive(Clone)]
pub struct Built {
    pub entry: Entry,
    pub now: Stats,
}

/// Đo lại một build đã lưu. Support thêm điều kiện dùng thì thay trước khi so (`swap_held`). Cách tính đã đổi với build này thì chọn lại phần hoàn thiện theo số mới.
pub fn remeasure(e: &mut Engine, b: &Entry) -> Result<Built, EngineError> {
    let mut b = b.clone();
    if let Some((x, y)) = b.clash() {
        return Err(bad(format!("{x} và {y} cùng nhóm")));
    }
    let mut now = full(e, &b)?;
    let held = |s: &Stats| s.assumes.as_ref().is_some_and(|a| a.usage.is_some());
    if held(&now) {
        let Some((names, after)) = swap_held(e, &mut b)? else {
            return Err(bad("không thấy support có điều kiện để thay"));
        };
        if held(&after) {
            return Err(bad(format!("chưa thay được {}", names.join(", "))));
        }
        now = after;
    }
    // Kháng chưa tới 75% cũng chọn lại, để rune và jewel bù.
    if off(&b, &now) > 0.01 || short_resist(&now) > 0.0 {
        now = complete(e, &mut b)?;
    }
    write_upkeep(&mut b, &now);
    write_rhythm(&mut b, &now);
    // DPS và EHP không cho thấy cách tính đòn Ambush đã đổi, nên build có đòn này luôn đo lại phần đó.
    if b.packs == 0.0 || b.hit == 0.0 || b.opener_dps > 0.0 {
        count_extras(e, &mut b)?;
    }
    Ok(Built { entry: b, now })
}

pub fn off(b: &Entry, s: &Stats) -> f64 {
    let (dps, ehp) = b.kit.as_ref().map_or((b.dps, b.ehp), |k| (k.dps, k.ehp));
    (s.dps / dps - 1.0).abs().max((s.ehp / ehp - 1.0).abs())
}

/// Hai bản dựng của cùng một chỗ trong kho: cùng build của danh mục, hoặc cùng skill, class và lối chơi.
fn same(a: &Entry, b: &Entry) -> bool {
    let id = |e: &Entry| e.plan.as_ref().map(|p| p.id.clone());
    (a.play, &a.class, &a.gems[0], id(a)) == (b.play, &b.class, &b.gems[0], id(b))
}

/// Mỗi chỗ trong kho giữ một bản, chọn bằng luật chung của Cố vấn (`pick`). Bản đứng trước (đang có) thắng khi hai bản ngang nhau,
/// nếu không thì lịch chạy định kỳ sẽ đổi qua đổi lại mãi.
pub fn one_each(e: &mut Engine, play: Play, all: Vec<Built>) -> Result<Vec<Built>, EngineError> {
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
            let list: Vec<_> = s.iter().map(|b| (&b.now, uptime(&b.now))).collect();
            let i = pick(e, play, &list)?;
            Ok(s.swap_remove(i))
        })
        .collect()
}

/// Ghi đóng góp của từng món vào build.
pub fn weigh(engine: &mut Engine, entry: &mut Entry) -> Result<(), EngineError> {
    let r = bare(entry)?;
    let gains = engine.lab_gains(&r.to_string())?;
    let round = |v: f64| (v * 1000.0).round() / 1000.0;
    for p in &mut entry.gear {
        if let Some(g) = gains.iter().find(|g| g.slot == p.slot) {
            p.kind = g.kind.clone();
            p.gain = round(g.gain);
            p.dps_gain = round(g.dps);
            p.hit_gain = round(g.hit);
        }
    }
    Ok(())
}

/// Các kiểu phòng thủ đáng thử làm điểm xuất phát. Bộ dựng build cải thiện từng bước nên nơi bắt đầu quyết định nơi dừng.
/// Đo 8 build mẫu với cả sáu kiểu: kiểu tốt nhất hầu như luôn là kiểu của class, Evasion hoặc Energy Shield.
fn starts(own: Defence) -> Vec<Defence> {
    let mut list = vec![own];
    for d in [Defence::Evasion, Defence::EnergyShield] {
        if d != own {
            list.push(d);
        }
    }
    list
}

/// Bản nào đáng giữ trong các bản dựng cho cùng một chỗ (cùng skill, class và lối chơi), kèm phần thời gian đủ mana của từng bản.
/// Theo luật nhận thay đổi của Cố vấn trên ba kết quả (`JUDGE.pick` trong runeglass_pob.lua): bỏ bản phạm điều kiện cứng, bỏ bản mà có bản
/// khác hơn hẳn. Các bản còn lại là đánh đổi của nhau, lúc đó lối chơi chọn (`Play::strength`). Ngang nhau thì giữ bản đứng trước.
pub fn pick(engine: &mut Engine, play: Play, list: &[(&Stats, f64)]) -> Result<usize, EngineError> {
    if list.len() < 2 {
        return Ok(0);
    }
    let value = |i: usize| {
        let (s, uptime) = list[i];
        // Miễn nhiễm mọi hệ thì đòn chịu được là vô cực.
        play.strength(s.offence(play, uptime), s.hit.unwrap_or(f64::MAX))
    };
    let marks: Vec<_> = (0..list.len())
        .map(|i| {
            let mut m = list[i].0.mark.clone();
            m["strength"] = value(i).into();
            m["weight"] = play.weight().into();
            m
        })
        .collect();
    let rule = engine.lab_pick(&marks)?;
    let mut best = *rule
        .keep
        .first()
        .ok_or_else(|| bad("luật không giữ bản nào"))?;
    for &i in &rule.keep[1..] {
        if value(i) >= value(best) + rule.least {
            best = i;
        }
    }
    Ok(best)
}

fn pick_build(engine: &mut Engine, play: Play, list: &[LabBuild]) -> Result<usize, EngineError> {
    let list: Vec<_> = list
        .iter()
        .map(|r| (&r.after.stats, r.after.mana_uptime))
        .collect();
    pick(engine, play, &list)
}

/// Dựng thử từ mọi điểm xuất phát, giữ bản `pick` chọn; skill đánh được từ Stealth thì thử thêm một lượt dồn cho đòn Ambush. `req` lập yêu cầu cho một điểm xuất phát.
fn best_start(
    engine: &mut Engine,
    b: &Generated,
    fixed: bool,
    play: Play,
    req: impl Fn(&Generated) -> Result<String, EngineError>,
) -> Result<LabBuild, EngineError> {
    let mut done: Vec<LabBuild> = Vec::new();
    let mut bodies = Vec::new();
    let mut failed = None;
    let list = if fixed {
        vec![b.defence]
    } else {
        starts(b.defence)
    };
    for d in list {
        let mut g = generate(&Request {
            class: b.class.clone(),
            ascendancy: b.ascendancy_id.clone(),
            main_skill: b.main_skill.id.clone(),
            level: b.level,
            defence: Some(d),
        })
        .map_err(bad)?;
        g.weapon = b.weapon.clone();
        let body = req(&g)?;
        match engine.lab_build(&body) {
            Ok(r) => {
                done.push(r);
                bodies.push(body);
            }
            Err(e) => failed = Some(e),
        }
    }
    if done.is_empty() {
        return Err(failed.expect("luôn có ít nhất một điểm xuất phát"));
    }
    let i = pick_build(engine, play, &done)?;
    let best = done.swap_remove(i);
    if best.can_ambush {
        let mut again: serde_json::Value = serde_json::from_str(&bodies[i]).map_err(bad)?;
        again["ambush"] = true.into();
        // Lượt thử thêm: không dựng được thì vẫn còn bản đã có.
        if let Ok(x) = engine.lab_build(&again.to_string()) {
            let mut both = vec![best, x];
            let i = pick_build(engine, play, &both)?;
            return Ok(both.swap_remove(i));
        }
    }
    Ok(best)
}

/// Dựng build đầy đủ: Ascendancy, support, aura, skill phụ, trang bị, passive.
/// Thử từ hai đến ba điểm xuất phát, `seconds` là cho mỗi điểm; `fixed` thì chỉ dùng kiểu phòng thủ của `b`. `b.weapon` để trống thì PoB tự chọn loại vũ khí. `tags` là tag của skill chính.
pub fn build(
    engine: &mut Engine,
    b: &Generated,
    tags: &[String],
    seconds: usize,
    fixed: bool,
    play: Play,
) -> Result<Entry, EngineError> {
    let r = best_start(engine, b, fixed, play, |g| request(g, seconds, false, play))?;
    finish(engine, b, tags, r, play)
}

/// Yêu cầu cho một build của danh mục: giữ skill, vũ khí, tay trái và hướng sát thương đã định.
pub fn plan_request(
    plan: &Plan,
    level: u32,
    seconds: usize,
) -> Result<(Generated, serde_json::Value), EngineError> {
    let mut b = generate(&Request {
        class: plan.class.clone(),
        ascendancy: plan.ascendancy.clone(),
        main_skill: plan.skill.clone(),
        level,
        defence: None,
    })
    .map_err(bad)?;
    b.weapon = plan.weapon.clone();
    let r = plan_json(plan, &b, seconds)?;
    Ok((b, r))
}

fn plan_json(plan: &Plan, b: &Generated, seconds: usize) -> Result<serde_json::Value, EngineError> {
    let mut r: serde_json::Value =
        serde_json::from_str(&request(b, seconds, false, Play::Boss)?).map_err(bad)?;
    r["keep_weapon"] = plan.weapon.is_some().into();
    for (key, v) in [
        ("offhand", &plan.offhand),
        ("part", &plan.part),
        ("damage", &plan.damage),
        ("style", &plan.style),
    ] {
        if let Some(v) = v {
            r[key] = v.as_str().into();
        }
    }
    Ok(r)
}

/// Dựng một build của danh mục.
pub fn build_plan(
    engine: &mut Engine,
    plan: &Plan,
    level: u32,
    seconds: usize,
) -> Result<Entry, EngineError> {
    let (b, _) = plan_request(plan, level, seconds)?;
    let r = best_start(engine, &b, false, Play::Boss, |g| {
        Ok(plan_json(plan, g, seconds)?.to_string())
    })?;
    let tags = data::gems()
        .get(&plan.skill)
        .map(|g| g.tags.clone())
        .unwrap_or_default();
    let mut entry = finish(engine, &b, &tags, r, Play::Boss)?;
    entry.plan = Some(plan.info.clone());
    Ok(entry)
}

fn finish(
    engine: &mut Engine,
    b: &Generated,
    tags: &[String],
    r: LabBuild,
    play: Play,
) -> Result<Entry, EngineError> {
    let x: &LabStats = &r.after;
    let mut entry = Entry {
        class: b.class.clone(),
        ascendancy: b.ascendancy.clone(),
        level: b.level,
        style: style(tags),
        weapon: r.weapon.clone(),
        minions: r.minions,
        nodes: r.nodes.clone(),
        gems: r.gems.clone(),
        auras: r.auras.iter().map(|a| a.id.clone()).collect(),
        extras: r
            .combo
            .iter()
            .map(|c| {
                Ok(Extra {
                    id: c.id.clone(),
                    role: serde_json::from_value(c.role.clone().into()).map_err(bad)?,
                    gives: c.gives.clone(),
                    pace: None,
                })
            })
            .collect::<Result<_, EngineError>>()?,
        gear: r
            .items
            .iter()
            .map(|g| GearPiece {
                slot: g.slot.clone(),
                base: g.base.clone(),
                implicit: g.implicit.clone(),
                mods: g.mods.clone(),
                ..Default::default()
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
        dps: 0.0,
        opener_dps: 0.0,
        ehp: 0.0,
        life: 0.0,
        energy_shield: 0.0,
        shortage: x.attribute_shortage.round(),
        // Ghi khi đo kèm phần hoàn thiện (`complete`).
        mana_uptime: 0.0,
        mana: None,
        life_cost: None,
        doubtful: false,
        plan: None,
        part: r.part.clone(),
        kit: None,
        play,
        packs: 0.0,
        hit: 0.0,
        fuel: None,
        alone: None,
        team: None,
        uncounted: Vec::new(),
    };
    complete(engine, &mut entry)?;
    Ok(entry)
}
