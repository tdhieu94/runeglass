//! Kiểm bằng Path of Building thật cách đếm đệ (`MINION` trong runeglass_pob.lua): thêm Spirit đủ một con thì DPS cả đội tăng đúng phần của một con,
//! aura giữ thêm Spirit thì số đệ giảm đúng, không có đệ nào thì DPS bằng 0; Raging Spirits theo phép Fire có trong build, gồm Mana của phép đó, và
//! phòng thử tự chọn phép đó; Ravenous Swarm theo số con ghi trên gem; đệ có mặt bao lâu theo
//! thời gian hồi sinh; phòng thử build, Cố vấn, "Hợp build?" và trang nhân vật đếm cùng số đệ, ra cùng DPS cho build trong kho.
//! Workflow Codex chạy file này.
//! cargo run --release -p runeglass-pobengine --example minion -- <thư mục engine>
use runeglass_buildgen::{
    lab::{catalog, open, plans, Team},
    pob_request,
};
use runeglass_pobengine::{
    advise::{advise, item_fit, Aim},
    lab::{build_plan, full},
    Engine, Stats,
};
use serde_json::json;
use std::sync::{
    atomic::{AtomicUsize, Ordering},
    Mutex,
};

const SNIPER: &str = "Metadata/Items/Gems/SkillGemSkeletalSniper";
const WOLVES: &str = "Metadata/Items/Gems/SkillGemWolfPack";
const REAVER: &str = "Metadata/Items/Gems/SkillGemSkeletalReaver";
const SPIRITS: &str = "Metadata/Items/Gem/SkillGemRagingSpirits";
const DJINN: &str = "Metadata/Items/Gem/SkillGemAscendancySummonFireDjinn";
const FIREBALL: &str = "Metadata/Items/Gem/SkillGemFireball";
const FUSILLADE: &str = "Metadata/Items/Gems/SkillGemEmberFusillade";
const FLAME_WALL: &str = "Metadata/Items/Gems/SkillGemFlameWall";
const TORNADO: &str = "Metadata/Items/Gems/SkillGemTornado";
const SWARM: &str = "Metadata/Items/Gem/SkillGemRavenousSwarm";
const WIND_DANCER: &str = "Metadata/Items/Gem/SkillGemWindDancer";
/// Nhẫn chỉ để "Hợp build?" có món mà xem.
const RING: &str =
    "Rarity: RARE\nTest\nIron Ring\n--------\nItem Level: 80\n--------\n+30 to maximum Life";

type Lines = Vec<(bool, String)>;

fn measure(e: &mut Engine, gem: &str, extras: &[&str], auras: &[&str], lines: &[&str]) -> Stats {
    measure_at(e, 80, gem, extras, auras, lines)
}

fn measure_at(
    e: &mut Engine,
    level: u32,
    gem: &str,
    extras: &[&str],
    auras: &[&str],
    lines: &[&str],
) -> Stats {
    let req = json!({
        "class": "Witch", "ascendancy_id": "Witch1", "level": level, "defence": "Energy Shield", "nodes": [], "weapon": "Sceptre",
        "gems": [gem], "extras": extras, "auras": auras, "gear": "rare",
        "items": [
            { "slot": "Weapon 1", "base": "Rattling Sceptre", "implicit": [], "mods": [] },
            { "slot": "Amulet", "base": "Jade Amulet", "implicit": [], "mods": lines },
        ],
    });
    e.calc_gen(&req.to_string()).unwrap()
}

fn team(s: &Stats) -> Team {
    s.assumes.as_ref().unwrap().minions.clone().unwrap()
}

fn close(a: f64, b: f64, by: f64) -> bool {
    (a - b).abs() <= by * b.abs().max(1.0)
}

fn spirit(e: &mut Engine) -> Lines {
    let mut out = Vec::new();
    let mut check = |ok: bool, what: String| out.push((ok, what));
    // mức app chọn: 100 Spirit chỉ để có vài đệ.
    let base = measure(e, SNIPER, &[], &[], &["+100 to Spirit"]);
    let m = team(&base);
    let cost = m.cost.unwrap();
    check(
        m.how == "spirit" && m.count >= 2.0 && m.count == (m.spirit / cost).floor(),
        format!("{} Spirit, mỗi con giữ {cost}: {} đệ", m.spirit, m.count),
    );
    check(
        close(base.dps, m.count * m.each * m.up, 1e-6),
        format!(
            "DPS {:.1} = {} đệ x {:.1} x {:.4} thời gian có mặt",
            base.dps, m.count, m.each, m.up
        ),
    );
    // Thiếu bao nhiêu thì đủ một con nữa: thêm đúng chừng đó.
    let lack = (m.count + 1.0) * cost - m.spirit;
    let more = measure(
        e,
        SNIPER,
        &[],
        &[],
        &[&format!("+{} to Spirit", 100.0 + lack)],
    );
    let almost = measure(
        e,
        SNIPER,
        &[],
        &[],
        &[&format!("+{} to Spirit", 99.0 + lack)],
    );
    let (n, a) = (team(&more), team(&almost));
    check(
        n.count == m.count + 1.0 && close(n.full - m.full, m.each, 1e-6),
        format!(
            "thêm {lack} Spirit: {} đệ, DPS cả đội tăng {:.1}, một đệ là {:.1}",
            n.count,
            n.full - m.full,
            m.each
        ),
    );
    check(
        a.count == m.count && close(a.full, m.full, 1e-6),
        format!("thiếu 1 Spirit nữa mới đủ: vẫn {} đệ", a.count),
    );
    // Aura giữ thêm Spirit. nguồn: codex/skills.json (Wind Dancer: 30 Spirit)
    let with = measure(e, SNIPER, &[], &[WIND_DANCER], &["+100 to Spirit"]);
    let w = team(&with);
    let left = ((m.spirit - 30.0) / cost).floor();
    check(
        w.count == left && left < m.count && close(w.full, left * m.each, 1e-6),
        format!(
            "Wind Dancer giữ 30 Spirit: còn {} đệ, DPS cả đội {:.1}",
            w.count, w.full
        ),
    );
    let none = measure(e, SNIPER, &[], &[], &["-500 to Spirit"]);
    check(
        team(&none).count == 0.0 && none.dps == 0.0,
        format!("không đủ Spirit cho con nào: DPS {}", none.dps),
    );
    // Hồi sinh nhanh hơn thì có mặt nhiều hơn; DPS cả đội còn sống không đổi.
    let fast = measure(
        e,
        SNIPER,
        &[],
        &[],
        &["+100 to Spirit", "Minions Revive 50% faster"],
    );
    let f = team(&fast);
    check(
        f.revive < m.revive && f.up > m.up && close(f.full, m.full, 1e-6),
        format!(
            "hồi sinh {:?} xuống {:?} giây: có mặt {:.3} lên {:.3}",
            m.revive, f.revive, m.up, f.up
        ),
    );
    check(
        m.commands == ["Gas Arrow"],
        format!("skill Command không được tính: {:?}", m.commands),
    );
    out
}

/// Loạt 10 con, dò từng bước nhỏ của loạt thứ 11: loạt mới tới thì con cũ vượt giới hạn mất, loạt cũ hết hạn thì thiếu.
/// nguồn: blazing_cluster_delay_between_projectiles_ms trong file gem của PoB (0,1 giây giữa hai Ember)
fn watch(m: &Team) -> f64 {
    let (every, lasts, limit) = (10.0 / m.rate.unwrap(), m.lasts.unwrap(), m.limit.unwrap());
    (0..1000)
        .map(|k| {
            let at = every * (10.0 + f64::from(k) / 1000.0);
            let alive = (0..110)
                .map(|i| f64::from(i / 10) * every + f64::from(i % 10) * 0.1)
                .filter(|born| *born <= at && at < born + lasts)
                .count();
            (alive as f64).min(limit) / 1000.0
        })
        .sum()
}

fn others(e: &mut Engine) -> Lines {
    let mut out = Vec::new();
    let mut check = |ok: bool, what: String| out.push((ok, what));
    let bare = measure(e, SPIRITS, &[], &[], &[]);
    check(
        bare.dps == 0.0 && team(&bare).how == "fire" && team(&bare).count == 0.0,
        format!(
            "Raging Spirits không có phép Fire: {} con, DPS {}",
            team(&bare).count,
            bare.dps
        ),
    );
    let cast = measure(e, SPIRITS, &[FIREBALL], &[], &[]);
    let quick = measure(e, SPIRITS, &[FIREBALL], &[], &["50% increased Cast Speed"]);
    let (c, q) = (team(&cast), team(&quick));
    let made = |m: &Team| (m.rate.unwrap() * m.lasts.unwrap()).min(m.limit.unwrap());
    check(
        c.count > 0.0 && close(c.count, made(&c), 1e-6) && close(cast.dps, c.count * c.each, 1e-6),
        format!(
            "với {:?}: {:.2} con mỗi giây x {:.2} giây = {:.2} con, DPS {:.1}",
            c.source,
            c.rate.unwrap(),
            c.lasts.unwrap(),
            c.count,
            cast.dps
        ),
    );
    check(
        q.count > c.count
            && q.count <= q.limit.unwrap()
            && close(quick.dps / cast.dps, q.count / c.count, 1e-3),
        format!("bấm nhanh hơn: {:.2} con, DPS {:.1}", q.count, quick.dps),
    );
    // Phép phải bấm thì tốn Mana như khi chính nó là skill chính và bấm liên tục.
    let mana = |s: &Stats| s.assumes.as_ref().unwrap().mana.unwrap();
    let alone = measure(e, FIREBALL, &[], &[], &[]);
    check(
        mana(&cast).cost > 0.0 && close(mana(&cast).cost, mana(&alone).cost, 1e-6),
        format!(
            "Mana mỗi giây của Fireball khi tạo Raging Spirits {:.1}, khi là skill chính {:.1}",
            mana(&cast).cost,
            mana(&alone).cost
        ),
    );
    // nguồn: codex/skills.json (Ember Fusillade: 0,4 giây mỗi lần dùng, dồn tối đa 10 Ember, bay lên 1,3 giây rồi mới bắn)
    let volley = team(&measure(e, SPIRITS, &[FUSILLADE], &[], &[]));
    let by_hand = 10.0 / (10.0 * 0.4 + 1.3);
    check(
        close(volley.rate.unwrap(), by_hand, 0.01),
        format!(
            "Ember Fusillade: {:.3} con mỗi giây, tính tay {by_hand:.3}",
            volley.rate.unwrap()
        ),
    );
    let seen = watch(&volley);
    check(
        volley.burst == Some(10.0) && close(volley.count, seen, 0.005),
        format!(
            "Ember Fusillade bắn theo loạt: {:.3} con có mặt, dò từng bước {seen:.3}, ra đều thì {:.3}",
            volley.count,
            (volley.rate.unwrap() * volley.lasts.unwrap()).min(volley.limit.unwrap())
        ),
    );
    // Giới hạn lớn hơn một loạt thì hai cách tính khác nhau. nguồn: notable Expendable Army
    let more = team(&measure(
        e,
        SPIRITS,
        &[FUSILLADE],
        &[],
        &[
            "Temporary Minion Skills have +2 to Limit of Minions summoned",
            "20% increased Minion Duration",
        ],
    ));
    let (got, seen) = (more.count, watch(&more));
    let even = (more.rate.unwrap() * more.lasts.unwrap()).min(more.limit.unwrap());
    check(
        more.limit == Some(12.0) && close(got, seen, 0.005) && got < even * 0.95,
        format!(
            "giới hạn 12 con: {got:.3} con có mặt, dò từng bước {seen:.3}, ra đều thì {even:.3}"
        ),
    );
    let both = team(&measure(e, SPIRITS, &[FIREBALL, FUSILLADE], &[], &[]));
    check(
        both.source == volley.source && close(both.count, volley.count, 1e-6),
        format!("có cả hai phép: tính {:?}", both.source),
    );
    for (name, id) in [("Tornado", TORNADO), ("Flame Wall", FLAME_WALL)] {
        let unsure = team(&measure(e, SPIRITS, &[id], &[], &[]));
        check(
            unsure.how == "unknown" && unsure.count == 1.0,
            format!(
                "{name} chưa đủ căn cứ: {} con, {}",
                unsure.count, unsure.how
            ),
        );
    }
    let pack = team(&measure(e, WOLVES, &[], &[], &["+100 to Spirit"]));
    let wide = team(&measure(e, WOLVES, &[], &[], &["+300 to Spirit"]));
    check(
        pack.how == "pack" && pack.count > 1.0 && wide.count == pack.count,
        format!(
            "Wolf Pack: {} con, thêm Spirit vẫn {} con",
            pack.count, wide.count
        ),
    );
    let djinn = team(&measure(e, DJINN, &[], &[], &[]));
    check(
        !djinn.commanded
            && djinn.undying
            && djinn.up == 1.0
            && djinn.commands.iter().any(|c| c == "Ruzhan's Brand"),
        format!(
            "Ruzhan: tính {}, chưa tính {:?}",
            djinn.skill, djinn.commands
        ),
    );
    out
}

/// Ravenous Swarm: số con ghi trên gem theo level, mỗi 0,5 giây thêm một con.
fn swarm(e: &mut Engine) -> Lines {
    let mut out = Vec::new();
    let mut last: Option<(f64, f64, f64)> = None;
    // nguồn: chỉ số ravenous_swarm_maximum_swarm_count trong file gem của PoB: level gem 1 tới 8 là 3 con, 9 tới 16 là 4, 17 trở lên là 5. Level gem là
    // level nhân vật chia 5.
    for (level, want) in [(40, 3.0), (45, 4.0), (80, 4.0), (85, 5.0)] {
        let s = measure_at(e, level, SWARM, &[], &[], &[]);
        let m = team(&s);
        out.push((
            m.how == "swarm" && m.count == want && close(s.dps, want * m.each, 0.01),
            format!(
                "Ravenous Swarm, gem level {}: {} con x {:.2} = DPS {:.2}",
                level / 5,
                m.count,
                m.each,
                s.dps
            ),
        ));
        out.push((
            close(m.rate.unwrap(), 2.0, 1e-6),
            format!("mỗi giây thêm {} con", m.rate.unwrap()),
        ));
        if let Some((count, each, dps)) = last {
            out.push((
                close(s.dps / dps, want / count * (m.each / each), 0.01),
                format!(
                    "từ {count} lên {want} con: DPS gấp {:.3}, số con gấp {:.3}, mỗi con gấp {:.3}",
                    s.dps / dps,
                    want / count,
                    m.each / each
                ),
            ));
        }
        last = Some((want, m.each, s.dps));
    }
    out
}

/// Phòng thử dựng build Raging Spirits của danh mục: tự chọn một phép Fire, bỏ phép đó ra thì DPS về 0.
fn sparks(e: &mut Engine) -> Lines {
    let mut out = Vec::new();
    let mut check = |ok: bool, what: String| out.push((ok, what));
    let plan = plans().iter().find(|p| p.skill == SPIRITS).unwrap();
    // mức app chọn: 3 giây mỗi điểm xuất phát, chỉ để xem phòng thử chọn skill nào
    let b = build_plan(e, plan, 90, 3).unwrap();
    let fire: Vec<&str> = b
        .extras
        .iter()
        .filter(|x| x.gives.iter().any(|g| g == "RagingSpirits"))
        .map(|x| x.id.as_str())
        .collect();
    let s = full(e, &b).unwrap();
    check(
        fire.len() == 1 && s.dps > 0.0,
        format!("dựng Raging Spirits: phép {fire:?}, DPS {:.0}", s.dps),
    );
    let pace = b.extras.iter().find(|x| x.id == fire[0]).unwrap();
    check(
        pace.pace
            .as_ref()
            .is_some_and(|p| p.every.is_some_and(|v| v > 0.0) && p.busy > 0.0),
        format!("thẻ ghi nhịp bấm phép đó: {:?}", pace.pace),
    );
    let m = team(&s);
    let share = runeglass_pobengine::lab::uptime(&s);
    check(
        close(s.dps, m.count * m.each, 1e-3),
        format!(
            "{:.2} con x {:.0} = {:.0}, đủ Mana {share:.2} thời gian",
            m.count, m.each, s.dps
        ),
    );
    let mut without = b.clone();
    without.extras.retain(|x| x.id != fire[0]);
    let none = full(e, &without).unwrap();
    check(
        none.dps == 0.0 && team(&none).count == 0.0,
        format!("bỏ phép đó ra: DPS {}", none.dps),
    );
    out
}

/// Build trong kho: mọi nơi đếm cùng số đệ.
fn stored(e: &mut Engine, gem: &str) -> Lines {
    let mut out = Vec::new();
    let mut check = |ok: bool, what: String| out.push((ok, what));
    let c = catalog();
    let b = c.builds.iter().find(|b| b.gems[0] == gem).unwrap();
    let name = gem.rsplit("SkillGem").next().unwrap();
    let s = e
        .calc_gen(&serde_json::to_string(&pob_request(&open(b).unwrap())).unwrap())
        .unwrap();
    let (xml, lab) = (s.xml.clone().unwrap(), team(&s));
    let kit = b.kit.as_ref().unwrap();
    check(
        close(s.dps, kit.dps, 0.01) && b.team.as_ref().is_some_and(|m| m.count == lab.count),
        format!(
            "{name}: {} đệ, DPS {:.0}, kho ghi {:.0}",
            lab.count, s.dps, kit.dps
        ),
    );
    // Người chơi mở build đó, và cùng build mà không ghi số đệ.
    let aim = Aim::default();
    for (what, xml) in [
        ("ghi số đệ", xml.clone()),
        ("không ghi", uncounted(&xml, "1")),
    ] {
        let fit = item_fit(e, &xml, RING, &aim).unwrap();
        let m = fit.assumes.minions.clone().unwrap();
        check(
            m.count == lab.count
                && fit.base.result.minions == Some(lab.count)
                && close(m.dps, lab.dps, 0.01),
            format!(
                "{name}, {what}: \"Hợp build?\" tính {} đệ ({}), DPS {:.0}, phòng thử {:.0}",
                m.count, m.how, m.dps, lab.dps
            ),
        );
    }
    let sheet = e.character(&xml, &[], &aim).unwrap();
    let main = sheet.skills.iter().map(|x| x.dps).fold(0.0, f64::max);
    check(
        sheet
            .assumes
            .minions
            .as_ref()
            .is_some_and(|m| m.count == lab.count)
            && close(main, lab.dps, 0.01),
        format!("{name}: trang nhân vật {main:.0} DPS"),
    );
    if gem == SNIPER {
        // Người chơi chỉ gọi 3 con.
        let m = item_fit(e, &uncounted(&xml, "3"), RING, &aim)
            .unwrap()
            .assumes
            .minions
            .unwrap();
        check(
            m.count == 3.0 && m.how == "typed" && close(m.full, 3.0 * lab.each, 0.01),
            format!(
                "{name}, người chơi ghi 3: {} đệ, cả đội {:.0} DPS",
                m.count, m.full
            ),
        );
        let a = advise(e, &uncounted(&xml, "1"), 80, &aim, None, 120).unwrap();
        let m = a.assumes.minions.clone().unwrap();
        check(
            m.count == lab.count
                && close(m.dps, lab.dps, 0.01)
                && a.before.result.minions == Some(lab.count),
            format!(
                "{name}: Cố vấn tính {} đệ, DPS {:.0}, phòng thử {:.0}",
                m.count, m.dps, lab.dps
            ),
        );
        check(
            a.tested
                .iter()
                .any(|t| t.id == "minion_lives" && t.low == 10.0 && t.high == 120.0),
            format!("{name}: Cố vấn thử lại ở hai đầu thời gian sống của đệ"),
        );
    }
    out
}

/// Ghi số khác vào ô Count của gem đệ. Gem khác trong build app dựng luôn là 1.
fn uncounted(xml: &str, to: &str) -> String {
    let mut out = String::new();
    let mut rest = xml;
    while let Some(i) = rest.find(" count=\"") {
        let from = i + " count=\"".len();
        let end = from + rest[from..].find('"').unwrap();
        out.push_str(&rest[..from]);
        out.push_str(if &rest[from..end] == "1" { "1" } else { to });
        rest = &rest[end..];
    }
    out + rest
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    if a.get(1).map(String::as_str) == Some(runeglass_pobengine::worker::FLAG) {
        std::process::exit(runeglass_pobengine::worker::run(std::path::Path::new(
            &a[2],
        )));
    }
    let exe = std::env::current_exe().unwrap();
    let next = AtomicUsize::new(0);
    let done = Mutex::new(Vec::new());
    std::thread::scope(|s| {
        for _ in 0..4 {
            s.spawn(|| {
                let mut e = Engine::spawn(&exe, std::path::Path::new(&a[1])).unwrap();
                loop {
                    let i = next.fetch_add(1, Ordering::Relaxed);
                    let lines = match i {
                        // Việc lâu nhất làm trước.
                        0 => sparks(&mut e),
                        1 => spirit(&mut e),
                        2 => others(&mut e),
                        3 => stored(&mut e, WOLVES),
                        4 => stored(&mut e, REAVER),
                        5 => swarm(&mut e),
                        6 => stored(&mut e, SNIPER),
                        _ => break,
                    };
                    done.lock().unwrap().push((i, lines));
                }
            });
        }
    });
    let mut done = done.into_inner().unwrap();
    done.sort_by_key(|x| x.0);
    let mut wrong = done.len() != 7;
    for (ok, what) in done.into_iter().flat_map(|x| x.1) {
        println!("{} {what}", if ok { "đạt" } else { "SAI" });
        wrong |= !ok;
    }
    std::process::exit(i32::from(wrong));
}
