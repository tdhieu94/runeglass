//! Kiểm bằng Path of Building thật cách tính Charge và Infusion mà skill chính tiêu (`FUEL` trong runeglass_pob.lua): có nguồn thì DPS tăng theo phần
//! thời gian đánh được phủ, tháo nguồn thì về đúng số không có, tạo thừa thì không tăng thêm; Eviscerate không có Charge thì không đánh được boss; skill
//! cần xác hay quái sắp chết không đánh được boss đứng một mình; Barrage chỉ làm mạnh một đòn; ô người chơi tự tích trong PoB thì giữ nguyên.
//! Workflow Codex chạy file này.
//! cargo run --release -p runeglass-pobengine --example fuel -- <thư mục engine>
use runeglass_buildgen::lab::Fuel;
use runeglass_pobengine::{
    advise::{item_fit, Aim},
    Engine, Stats,
};
use serde_json::json;
use std::sync::{
    atomic::{AtomicUsize, Ordering},
    Mutex,
};

const MARK: &str = "Metadata/Items/Gems/SkillGemSnipersMark";
const BARRAGE: &str = "Metadata/Items/Gems/SkillGemBarrage";
const EVISCERATE: &str = "Metadata/Items/Gems/SkillGemEviscerate";
const DASH: &str = "Metadata/Items/Gems/SkillGemRendingDash";
const SIPHONING: &str = "Metadata/Items/Gem/SkillGemSiphoningStrike";
const RITUAL: &str = "Metadata/Items/Gem/SkillGemProfaneRitual";
const WARP: &str = "Metadata/Items/Gems/SkillGemLightningWarp";
const GLACIAL: &str = "Metadata/Items/Gems/SkillGemGlacialLance";
const LIGHTNING_SPEAR: &str = "Metadata/Items/Gems/SkillGemLightningSpear";
const HOURGLASS: &str = "Metadata/Items/Gems/SupportGemHourglass";
const NO_INFUSION: &str = "-3 to maximum number of Elemental Infusions";
const ARC: &str = "Metadata/Items/Gems/SkillGemArc";
const ORB: &str = "Metadata/Items/Gems/SkillGemOrbOfStorms";

/// Một build tự đặt. mức app chọn: đồ chỉ để skill đánh được và có chí mạng, không phải build nên chơi.
struct Case {
    class: &'static str,
    weapon: &'static str,
    base: &'static str,
    gems: &'static [&'static str],
    source: &'static str,
    kind: &'static str,
    /// Dòng làm nhân vật không giữ được cái nào.
    none: &'static str,
    lines: &'static [&'static str],
}

const CASES: [Case; 6] = [
    // Mưa tên lúc nào cũng có sẵn thì thêm mũi tên chỉ làm nó kéo dài hơn; Hourglass cho nguội 10 giây nên kéo dài hơn mới có ích.
    Case {
        class: "Ranger",
        weapon: "Bow",
        base: "Guardian Bow",
        gems: &["Metadata/Items/Gems/SkillGemRainOfArrows", HOURGLASS],
        source: MARK,
        kind: "Frenzy",
        none: "-3 to Maximum Frenzy Charges",
        lines: &[
            "Adds 20 to 40 Physical Damage to Attacks",
            "+20% to Critical Hit Chance",
        ],
    },
    Case {
        class: "Huntress",
        weapon: "Spear",
        base: "Flying Spear",
        gems: &[GLACIAL],
        source: MARK,
        kind: "Frenzy",
        none: "-3 to Maximum Frenzy Charges",
        lines: &[
            "Adds 20 to 40 Physical Damage to Attacks",
            "+20% to Critical Hit Chance",
        ],
    },
    Case {
        class: "Monk",
        weapon: "Quarterstaff",
        base: "Aegis Quarterstaff",
        gems: &["Metadata/Items/Gems/SkillGemFallingThunder"],
        source: SIPHONING,
        kind: "Power",
        none: "-3 to Maximum Power Charges",
        lines: &[
            "Adds 1 to 400 Lightning Damage to Attacks",
            "2000% increased chance to Shock",
        ],
    },
    Case {
        class: "Witch",
        weapon: "Wand",
        base: "Dueling Wand",
        gems: &[ARC],
        source: ORB,
        kind: "Lightning",
        none: NO_INFUSION,
        lines: &["50% increased Spell Damage"],
    },
    // Living Bomb nổ khi đủ sát thương trong thời gian của nó, nên build phải đủ mạnh.
    Case {
        class: "Witch",
        weapon: "Wand",
        base: "Dueling Wand",
        gems: &["Metadata/Items/Gems/SkillGemComet"],
        source: "Metadata/Items/Gem/SkillGemLivingBombPlayer",
        kind: "Fire",
        none: NO_INFUSION,
        lines: &["60000% increased Spell Damage"],
    },
    Case {
        class: "Witch",
        weapon: "Wand",
        base: "Dueling Wand",
        gems: &["Metadata/Items/Gems/SkillGemSpark"],
        source: "Metadata/Items/Gems/SkillGemFrostBomb",
        kind: "Cold",
        none: NO_INFUSION,
        lines: &["50% increased Spell Damage"],
    },
];

fn measure(e: &mut Engine, c: &Case, extras: &[&str], more: &[&str]) -> Stats {
    let lines: Vec<&str> = c.lines.iter().chain(more).copied().collect();
    let req = json!({
        "class": c.class, "ascendancy_id": format!("{}1", c.class), "level": 80, "defence": "Evasion", "nodes": [], "weapon": c.weapon,
        "gems": c.gems, "extras": extras, "openers": extras, "gear": "rare",
        "items": [
            { "slot": "Weapon 1", "base": c.base, "implicit": [], "mods": [] },
            { "slot": "Amulet", "base": "Jade Amulet", "implicit": [], "mods": lines },
        ],
    });
    e.calc_gen(&req.to_string()).unwrap()
}

fn fuel(s: &Stats) -> Fuel {
    s.assumes.as_ref().unwrap().fuel.clone().unwrap_or_default()
}

/// Phần thời gian đánh có `kind`, và phần thời gian mất vì bấm skill phụ.
fn covered(s: &Stats, kind: &str) -> (f64, f64) {
    let share = fuel(s)
        .kinds
        .iter()
        .find(|k| k.kind == kind)
        .map_or(0.0, |k| k.share);
    let busy = s.assumes.as_ref().unwrap().openers.iter().map(|o| o.busy);
    (share, busy.sum())
}

type Lines = Vec<(bool, String)>;

/// Một skill có và không có nguồn.
fn one_case(e: &mut Engine, c: &Case) -> Lines {
    let mut out = Vec::new();
    let mut check = |ok: bool, what: String| out.push((ok, what));

    let name = c.gems[0].rsplit("SkillGem").next().unwrap();
    let with = measure(e, c, &[c.source], &[]);
    // Skill nguồn còn cho thứ khác (Sniper's Mark tăng sát thương chí mạng, Frost Bomb giảm kháng), nên số "không có" đo khi vẫn đeo nó mà không
    // giữ được Charge, Infusion nào.
    let none = measure(e, c, &[c.source], &[c.none]);
    let (share, busy) = covered(&with, c.kind);
    check(
            share > 0.0 && with.dps > none.dps && covered(&none, c.kind).0 == 0.0,
            format!(
                "{name}: nguồn {} phủ {share:.3} thời gian đánh, mất {busy:.3} thời gian bấm, DPS {:.1} lên {:.1}",
                c.kind, none.dps, with.dps
            ),
        );
    let without = fuel(&with).without.unwrap_or(0.0);
    check(
        (without / none.dps - 1.0).abs() < 0.01,
        format!(
            "{name}: app ghi không có {} thì {without:.1} DPS, đo riêng được {:.1}",
            c.kind, none.dps
        ),
    );
    let gone = measure(e, c, &[], &[]);
    check(
        fuel(&gone).kinds.iter().all(|k| k.share == 0.0) && gone.dps <= none.dps * 1.001,
        format!("{name}: tháo hẳn nguồn ra thì {:.1} DPS", gone.dps),
    );
    // DPS = phần thời gian đánh x (phần được phủ x DPS khi có + phần còn lại x DPS khi không có): tính ngược DPS khi có từ hai build tạo nhiều ít
    // khác nhau thì phải ra cùng một số.
    let extra = if c.none == NO_INFUSION {
        "100% chance when collecting an Elemental Infusion to gain an additional Elemental Infusion of the same type".to_string()
    } else {
        let k = c.kind;
        format!("100% chance when you gain a {k} Charge to gain an additional {k} Charge")
    };
    let double = measure(e, c, &[c.source], &[&extra]);
    let (wide, spent) = covered(&double, c.kind);
    let full = |s: &Stats, share: f64, busy: f64| {
        (s.dps / (1.0 - busy) - (1.0 - share) * none.dps) / share
    };
    let (one, two) = (full(&with, share, busy), full(&double, wide, spent));
    let note = format!("tạo gấp đôi: phủ {wide:.3}, mất {spent:.3}, DPS {:.1}; DPS khi lần dùng nào cũng có, tính ngược: {one:.1} và {two:.1}", double.dps);
    check(
        double.dps >= with.dps * 0.999 && double.dps <= one * 1.01,
        format!("{name}: {note}"),
    );
    // Bấm nguồn thưa đi một nửa thì được thêm thời gian đánh, nên so DPS trong lúc đánh skill chính.
    if share > 0.999 {
        check(
            (two / one - 1.0).abs() < 0.01,
            format!("{name}: đã đủ rồi thì tạo gấp đôi không làm đòn nào mạnh hơn: {one:.1} và {two:.1}"),
        );
    }
    out
}

/// Skill không dùng được lên boss, Barrage, và build của người chơi.
fn the_rest(e: &mut Engine) -> Lines {
    let mut out = Vec::new();
    let mut check = |ok: bool, what: String| out.push((ok, what));
    // Eviscerate cần Frenzy Charge mới dùng được. Rending Dash chỉ cho Charge khi giết quái, và Eviscerate không cho nhận Charge khi đang dùng nên
    // Sniper's Mark cũng không cho.
    let sword = |gem: &'static [&'static str], source| Case {
        class: "Duelist",
        weapon: "Two Hand Sword",
        base: "Greatsword",
        gems: gem,
        source,
        kind: "Frenzy",
        none: "",
        lines: &[
            "Adds 200 to 400 Physical Damage to Attacks",
            "+20% to Critical Hit Chance",
        ],
    };
    let c = sword(&[EVISCERATE], DASH);
    let (bare, dash) = (measure(e, &c, &[], &[]), measure(e, &c, &[MARK, DASH], &[]));
    let hunt = fuel(&dash).kinds.first().map_or(0.0, |k| k.hunt);
    check(
        bare.dps == 0.0 && dash.dps == 0.0 && fuel(&bare).required,
        format!(
            "Eviscerate không có nguồn Frenzy khi đánh boss: DPS {} và {}",
            bare.dps, dash.dps
        ),
    );
    check(
        hunt > 0.0 && bare.packs == Some(0.0) && dash.packs > Some(0.0),
        format!("Eviscerate khi chạy map với Rending Dash: có Charge {hunt:.3} thời gian đánh, bầy mỗi phút {:?}, không có nó {:?}", dash.packs, bare.packs),
    );

    // Skill cần xác hoặc quái sắp chết: đánh boss đứng một mình là 0, chạy map vẫn có số.
    let wand = |gems: &'static [&'static str]| Case {
        class: "Witch",
        weapon: "Wand",
        base: "Dueling Wand",
        gems,
        source: "",
        kind: "",
        none: "",
        lines: &["50% increased Spell Damage"],
    };
    for (gems, why) in [(&[RITUAL] as &[&str], "corpse"), (&[WARP], "cull")] {
        let s = measure(e, &wand(gems), &[], &[]);
        let told = s
            .assumes
            .as_ref()
            .unwrap()
            .alone
            .clone()
            .unwrap_or_default();
        check(
            s.dps == 0.0 && s.packs > Some(0.0) && told.why == why && !told.counted,
            format!(
                "{}: DPS lên boss {}, bầy mỗi phút {:?}, lý do {}",
                told.skill, s.dps, s.packs, told.why
            ),
        );
    }
    let s = measure(
        e,
        &wand(&[ARC]),
        &[WARP],
        &["900% increased chance to Shock"],
    );
    let warp = s
        .assumes
        .as_ref()
        .unwrap()
        .openers
        .iter()
        .find(|o| o.id == WARP)
        .cloned();
    check(
        warp.as_ref()
            .is_some_and(|o| o.every.is_none() && o.alone.as_deref() == Some("cull")),
        format!("Lightning Warp không giữ Shock trên boss được: {warp:?}"),
    );

    // Barrage làm mạnh một đòn mỗi lần bấm: DPS không được bằng số khi mọi đòn đều có, và không được thấp hơn khi không có nó.
    let spear = &CASES[1];
    let (plain, barrage) = (
        measure(e, spear, &[], &[]),
        measure(e, spear, &[BARRAGE], &[]),
    );
    let every = fuel(&barrage).barrage;
    check(
        barrage.dps >= plain.dps && barrage.dps < plain.dps * 1.5,
        format!(
            "Barrage: DPS {:.1} và {:.1} khi không có, bấm mỗi {every:?} giây",
            barrage.dps, plain.dps
        ),
    );

    // Lightning Spear không được thêm DPS lên boss từ Frenzy Charge, nên Charge của Sniper's Mark để cho Barrage.
    let bolt = Case {
        gems: &[LIGHTNING_SPEAR],
        ..CASES[1]
    };
    let (alone, both) = (
        measure(e, &bolt, &[MARK], &[]),
        measure(e, &bolt, &[MARK, BARRAGE], &[]),
    );
    let f = fuel(&both);
    check(
        both.dps > alone.dps && f.barrage.is_some() && f.kinds[0].share == 0.0,
        format!("Lightning Spear với Sniper's Mark: DPS {:.1}, thêm Barrage {:.1}, bấm Barrage mỗi {:?} giây", alone.dps, both.dps, f.barrage),
    );

    // Build của người chơi: ô Charge họ tích thì giữ, app chỉ nói đó là số theo ô đã tích.
    let xml = plain.xml.unwrap();
    check(
        !xml.contains("<Input name=\"useFrenzyCharges\""),
        "build app xuất ra không tự tích Charge".into(),
    );
    let ticked = xml.replacen(
        "<Config>",
        "<Config><Input name=\"useFrenzyCharges\" boolean=\"true\"/>",
        1,
    );
    let ticked = if ticked == xml {
        let at = xml
            .find("<ConfigSet")
            .and_then(|i| xml[i..].find('>').map(|j| i + j + 1))
            .expect("không thấy ConfigSet");
        format!(
            "{}<Input name=\"useFrenzyCharges\" boolean=\"true\"/>{}",
            &xml[..at],
            &xml[at..]
        )
    } else {
        ticked
    };
    let ring = "Rarity: MAGIC\nIron Ring\nItem Level: 80\nImplicits: 0\n+50 to maximum Life\n";
    let mut told = |xml: &str| -> Fuel {
        item_fit(e, xml, ring, &Aim::default())
            .unwrap()
            .assumes
            .fuel
            .unwrap_or_default()
    };
    let (off, on) = (told(&xml), told(&ticked));
    check(
        off.counted && !off.kinds[0].ticked && on.counted && on.kinds[0].ticked,
        format!(
            "build của người chơi: chưa tích {:?}, đã tích {:?}",
            off.kinds, on.kinds
        ),
    );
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
    // Bốn Path of Building chạy cùng lúc, mỗi cái nhận việc kế tiếp.
    let next = AtomicUsize::new(0);
    let done = Mutex::new(Vec::new());
    std::thread::scope(|s| {
        for _ in 0..4 {
            s.spawn(|| {
                let mut e = Engine::spawn(&exe, std::path::Path::new(&a[1])).unwrap();
                loop {
                    let i = next.fetch_add(1, Ordering::Relaxed);
                    let lines = match CASES.get(i) {
                        Some(c) => one_case(&mut e, c),
                        None if i == CASES.len() => the_rest(&mut e),
                        None => break,
                    };
                    done.lock().unwrap().push((i, lines));
                }
            });
        }
    });
    let mut done = done.into_inner().unwrap();
    done.sort_by_key(|x| x.0);
    let mut wrong = done.len() != CASES.len() + 1;
    for (ok, what) in done.into_iter().flat_map(|x| x.1) {
        println!("{} {what}", if ok { "đạt" } else { "SAI" });
        wrong |= !ok;
    }
    std::process::exit(i32::from(wrong));
}
