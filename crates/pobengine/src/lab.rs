//! Dựng một build hoàn chỉnh từ class, Ascendancy và skill chính bằng phép tính của PoB.
//! Dùng chung cho danh sách build có sẵn (example `lab`) và build người chơi tự chọn skill trong app.

use crate::{Engine, EngineError, LabBuild, LabStats};
use runeglass_buildgen::{
    ascendancy_points, data, generate,
    lab::{extra_pool, open, style, Entry, Extra, GearPiece, Plan, UniqueTip},
    pob_request, support_pool, Defence, Generated, Request,
};

/// Phần của DPS trong điểm mục tiêu; còn lại là phòng thủ.
pub const WEIGHT: f64 = 0.6;

fn bad(e: impl std::fmt::Display) -> EngineError {
    EngineError::Io(format!("build phòng thử lỗi: {e}"))
}

/// Yêu cầu cho phòng thử: cây chưa có điểm Ascendancy, thứ tự gợi ý gửi riêng.
/// `quick`: chỉ chọn Ascendancy, để so các Ascendancy với nhau.
pub fn request(b: &Generated, seconds: usize, quick: bool) -> Result<String, EngineError> {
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
    r["weight"] = WEIGHT.into();
    r["seconds"] = seconds.into();
    r["quick"] = quick.into();
    Ok(r.to_string())
}

/// Yêu cầu tính lại một build đã lưu, chưa có phần hoàn thiện.
fn bare(entry: &Entry) -> Result<serde_json::Value, EngineError> {
    let mut b = open(entry).map_err(bad)?;
    b.kit = None;
    let mut r = serde_json::to_value(pob_request(&b)).map_err(bad)?;
    r["weight"] = WEIGHT.into();
    Ok(r)
}

/// Thêm jewel, rune, anoint, flask và charm vào build, rồi đo lại mọi chỉ số.
pub fn complete(engine: &mut Engine, entry: &mut Entry) -> Result<(), EngineError> {
    let mut r = bare(entry)?;
    let known: Vec<u32> = data::graph().nodes.iter().map(|n| n.h).collect();
    r["known_nodes"] = serde_json::json!(known);
    let out = engine.lab_kit(&r.to_string())?;
    entry.nodes = out.nodes;
    entry.kit = None;
    measure(engine, entry)?;
    entry.kit = Some(out.kit);
    let full = pob_request(&open(entry).map_err(bad)?);
    let s = engine.calc_gen(&serde_json::to_string(&full).map_err(bad)?)?;
    if let Some(k) = &mut entry.kit {
        (k.dps, k.ehp) = (s.dps.round(), s.ehp.round());
        (k.life, k.energy_shield) = (s.life.round(), s.energy_shield.round());
        for j in &mut k.jewels {
            j.piece.gain = (j.piece.gain * 1000.0).round() / 1000.0;
        }
    }
    Ok(())
}

/// Số ghi lại là số đo từ chính bản lưu, đúng như app sẽ tính lại.
fn measure(engine: &mut Engine, entry: &mut Entry) -> Result<(), EngineError> {
    let s = engine.calc_gen(&bare(entry)?.to_string())?;
    entry.dps = s.dps.round();
    entry.opener_dps = s.ambush.as_ref().map_or(0.0, |a| a.dps.round());
    entry.ehp = s.ehp.round();
    entry.life = s.life.round();
    entry.energy_shield = s.energy_shield.round();
    weigh(engine, entry)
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

/// Điểm của một build trong phòng thử, cùng cách chấm với `choose`.
pub fn strength(dps: f64, ehp: f64) -> f64 {
    WEIGHT * dps.max(1.0).ln() + (1.0 - WEIGHT) * ehp.max(1.0).ln()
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

/// Dựng thử từ mọi điểm xuất phát, giữ bản mạnh nhất; skill đánh được từ Stealth thì thử thêm một lượt dồn cho đòn Ambush. `req` lập yêu cầu cho một điểm xuất phát.
fn best_start(
    engine: &mut Engine,
    b: &Generated,
    fixed: bool,
    req: impl Fn(&Generated) -> Result<String, EngineError>,
) -> Result<LabBuild, EngineError> {
    let value = |r: &LabBuild| {
        strength(
            r.after.stats.boss_dps() * r.after.mana_uptime,
            r.after.stats.ehp,
        ) - 0.02 * r.after.attribute_shortage
    };
    let mut best: Option<(f64, LabBuild, String)> = None;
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
                let v = value(&r);
                if best.as_ref().is_none_or(|(x, ..)| v > *x) {
                    best = Some((v, r, body));
                }
            }
            Err(e) => failed = Some(e),
        }
    }
    if let Some((v, r, body)) = &mut best {
        if r.can_ambush {
            let mut again: serde_json::Value = serde_json::from_str(body).map_err(bad)?;
            again["ambush"] = true.into();
            // Lượt thử thêm: không dựng được thì vẫn còn bản đã có.
            if let Ok(x) = engine.lab_build(&again.to_string()) {
                if value(&x) > *v {
                    *r = x;
                }
            }
        }
    }
    match (best, failed) {
        (Some((_, r, _)), _) => Ok(r),
        (None, Some(e)) => Err(e),
        (None, None) => unreachable!("luôn có ít nhất một điểm xuất phát"),
    }
}

/// Dựng build đầy đủ: Ascendancy, support, aura, skill phụ, trang bị, passive.
/// Thử từ hai đến ba điểm xuất phát, `seconds` là cho mỗi điểm; `fixed` thì chỉ dùng kiểu phòng thủ của `b`. `b.weapon` để trống thì PoB tự chọn loại vũ khí. `tags` là tag của skill chính.
pub fn build(
    engine: &mut Engine,
    b: &Generated,
    tags: &[String],
    seconds: usize,
    fixed: bool,
) -> Result<Entry, EngineError> {
    let r = best_start(engine, b, fixed, |g| request(g, seconds, false))?;
    finish(engine, b, tags, r)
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
        serde_json::from_str(&request(b, seconds, false)?).map_err(bad)?;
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
    let r = best_start(engine, &b, false, |g| {
        Ok(plan_json(plan, g, seconds)?.to_string())
    })?;
    let tags = data::gems()
        .get(&plan.skill)
        .map(|g| g.tags.clone())
        .unwrap_or_default();
    let mut entry = finish(engine, &b, &tags, r)?;
    entry.plan = Some(plan.info.clone());
    Ok(entry)
}

fn finish(
    engine: &mut Engine,
    b: &Generated,
    tags: &[String],
    r: LabBuild,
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
        mana_uptime: (x.mana_uptime * 100.0).round() / 100.0,
        doubtful: false,
        plan: None,
        part: r.part.clone(),
        kit: None,
    };
    complete(engine, &mut entry)?;
    Ok(entry)
}
