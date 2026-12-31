//! Kiểm bằng Path of Building thật cách tính Charge và Infusion mà skill chính tiêu (`FUEL` trong runeglass_pob.lua): có nguồn thì DPS tăng theo phần
//! thời gian đánh được phủ, tháo nguồn thì về đúng số không có, tạo thừa thì không tăng thêm; Eviscerate không có Charge thì không đánh được boss; skill
//! cần xác hay quái sắp chết không đánh được boss đứng một mình; Barrage, Sniper's Mark chỉ làm mạnh một đòn mỗi lần bấm, không bấm thì như tháo ra, và
//! Cố vấn không khuyên thêm chúng bằng số của PoB; Freezing Mark, Voltaic Mark chỉ cho buff trong phần thời gian sau khi boss dính Freeze, Electrocute,
//! không gây được thì DPS như khi tháo ra; ô người chơi tự tích trong PoB thì giữ nguyên.
//! Mana Tempest hút Mana ngày càng nhiều nên chỉ có trong phần thời gian build nuôi nổi, không nuôi nổi thì DPS, Mana và số bầy như khi tháo ra.
//! Workflow Codex chạy file này.
//! cargo run --release -p runeglass-pobengine --example fuel -- <thư mục engine>
use runeglass_buildgen::lab::{Fuel, MarkBuff, Storm};
use runeglass_pobengine::{
    advise::{advise, item_fit, Aim},
    Engine, Stats,
};
use serde_json::json;
use std::sync::{
    atomic::{AtomicUsize, Ordering},
    Mutex,
};

const MARK: &str = "Metadata/Items/Gems/SkillGemSnipersMark";
const FREEZING: &str = "Metadata/Items/Gem/SkillGemFreezingMark";
const VOLTAIC: &str = "Metadata/Items/Gem/SkillGemVoltaicMark";
const ELECTROCUTE: &str = "Metadata/Items/Gems/SupportGemElectrocute";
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
const TEMPEST: &str = "Metadata/Items/Gems/SkillGemManaTempest";
const LIFETAP: &str = "Metadata/Items/Gems/SupportGemLifetap";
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

/// Sniper's Mark và Barrage chỉ làm mạnh một đòn mỗi lần bấm.
fn once(e: &mut Engine) -> Lines {
    let mut out = Vec::new();
    let mut check = |ok: bool, what: String| out.push((ok, what));
    // Lightning Spear không được thêm DPS lên boss từ Frenzy Charge, nên mark chỉ còn phần chí mạng.
    let spear = |lines: &'static [&'static str]| Case {
        gems: &[LIGHTNING_SPEAR],
        lines,
        ..CASES[1]
    };
    // Chí mạng hiếm: mark không đáng bấm, DPS phải đúng bằng khi tháo nó ra.
    let c = spear(&["Adds 20 to 40 Physical Damage to Attacks"]);
    let (with, gone) = (measure(e, &c, &[MARK], &[]), measure(e, &c, &[], &[]));
    check(
        fuel(&with).mark.is_none() && (with.dps / gone.dps - 1.0).abs() < 1e-6,
        format!(
            "Sniper's Mark không đáng bấm: DPS {:.2}, tháo ra {:.2}, bấm mỗi {:?} giây",
            with.dps,
            gone.dps,
            fuel(&with).mark
        ),
    );
    // Chí mạng nhiều, sát thương chí mạng thấp: mark thêm nhiều cho mỗi đòn chí mạng, nhưng 6 giây mới một đòn.
    let c = spear(&[
        "Adds 20 to 40 Physical Damage to Attacks",
        "+60% to Critical Hit Chance",
        "300% increased Critical Damage Bonus",
    ]);
    let (with, gone) = (measure(e, &c, &[MARK], &[]), measure(e, &c, &[], &[]));
    let gain = with.dps / gone.dps - 1.0;
    // Một đòn mỗi 6 giây, trong khi 6 giây có hơn 6 đòn: không thể thêm quá một phần mười.
    check(
        (-1e-6..0.1).contains(&gain),
        format!(
            "Sniper's Mark khi chí mạng nhiều: DPS {:.1}, tháo ra {:.1}, bấm mỗi {:?} giây",
            with.dps,
            gone.dps,
            fuel(&with).mark
        ),
    );
    // Giữ được 3 Charge mà mark cho 3 một lần: dòng cho thêm một cái không thêm được gì, giữ được 4 thì có.
    let glacial = &CASES[1];
    let more = "50% chance when you gain a Frenzy Charge to gain an additional Frenzy Charge";
    let gain = |s: &Stats| fuel(s).kinds[0].sources[0].gain;
    let plain = measure(e, glacial, &[MARK], &[]);
    let capped = measure(e, glacial, &[MARK], &[more]);
    let four = measure(e, glacial, &[MARK], &[more, "+1 to Maximum Frenzy Charges"]);
    check(
        (gain(&capped) / gain(&plain) - 1.0).abs() < 1e-6 && gain(&four) > gain(&plain) * 1.1,
        format!(
            "Glacial Lance, mỗi lần đặt mark được {:.3} Charge; thêm dòng cho một cái nữa {:.3}; giữ được 4 thì {:.3}",
            gain(&plain),
            gain(&capped),
            gain(&four)
        ),
    );
    out
}

/// Freezing Mark, Voltaic Mark chỉ cho buff 10 giây sau khi boss đang bị mark dính Freeze, Electrocute.
fn buffs(e: &mut Engine) -> Lines {
    let mut out = Vec::new();
    let mut check = |ok: bool, what: String| out.push((ok, what));
    let mark = |s: &Stats| -> MarkBuff { fuel(s).marks.first().cloned().unwrap_or_default() };
    let bow = |gems: &'static [&'static str], lines: &'static [&'static str]| Case {
        class: "Ranger",
        weapon: "Bow",
        base: "Guardian Bow",
        gems,
        source: "",
        kind: "",
        none: "",
        lines,
    };
    const PHYSICAL: &[&str] = &["Adds 20 to 40 Physical Damage to Attacks"];
    const COLD: &[&str] = &["Adds 40000 to 60000 Cold Damage to Attacks"];
    const LIGHTNING: &[&str] = &["Adds 40000 to 60000 Lightning Damage to Attacks"];
    const ARROW: &str = "Metadata/Items/Gems/SkillGemLightningArrow";
    // Không có sát thương Cold; Lightning thường không tích Electrocute; có Cold nhưng yếu.
    for (what, c, gem, never) in [
        ("không có Cold", bow(&[ARROW], PHYSICAL), FREEZING, true),
        ("Lightning thường", bow(&[ARROW], LIGHTNING), VOLTAIC, true),
        (
            "Cold quá ít",
            bow(&[ARROW], &["Adds 1 to 2 Cold Damage to Attacks"]),
            FREEZING,
            false,
        ),
    ] {
        let (with, gone) = (measure(e, &c, &[gem], &[]), measure(e, &c, &[], &[]));
        let m = mark(&with);
        check(
            m.share == 0.0
                && m.every.is_none()
                && m.never == never
                && !m.skill.is_empty()
                && (with.dps / gone.dps - 1.0).abs() < 1e-6,
            format!(
                "{what}: DPS với mark {:.2}, tháo ra {:.2}: {m:?}",
                with.dps, gone.dps
            ),
        );
    }
    // Buff có một phần thời gian: số khi luôn có buff đo riêng bằng một dòng trên đồ, không qua gem mark.
    for (what, c, gem, line) in [
        (
            "Freezing Mark",
            bow(&[ARROW], COLD),
            FREEZING,
            "Gain 30% of Damage as Extra Cold Damage",
        ),
        (
            "Voltaic Mark với support Electrocute",
            bow(&[ARROW, ELECTROCUTE], LIGHTNING),
            VOLTAIC,
            "Gain 30% of Damage as Extra Lightning Damage",
        ),
    ] {
        let with = measure(e, &c, &[gem], &[]);
        let (off, on) = (measure(e, &c, &[], &[]), measure(e, &c, &[], &[line]));
        let m = mark(&with);
        // mức app chọn: 0,5 giây mỗi lần đặt. nguồn: codex/skills.json (cast)
        let free = 1.0 - m.every.map_or(0.0, |v| 0.5 / v);
        let want = free * (off.dps + m.share * (on.dps - off.dps));
        check(
            m.share > 0.05
                && m.share < 0.95
                && with.dps > off.dps
                && with.dps < on.dps
                && (with.dps / want - 1.0).abs() < 0.01,
            format!("{what}: không buff {:.0}, luôn có buff {:.0}, app ra {:.0}, tính tay {want:.0}: {m:?}", off.dps, on.dps, with.dps),
        );
    }
    out
}

/// Mana Tempest: đứng càng lâu càng tốn Mana, nên phần thời gian có bão do Mana hồi còn thừa quyết định.
fn storm(e: &mut Engine) -> Lines {
    let mut out = Vec::new();
    let mut check = |ok: bool, what: String| out.push((ok, what));
    let caster = |gems: &'static [&'static str], lines: &'static [&'static str]| Case {
        class: "Sorceress",
        weapon: "Wand",
        base: "Dueling Wand",
        gems,
        source: "",
        kind: "",
        none: "",
        lines,
    };
    const INT: &str = "+300 to Intelligence";
    let of = |s: &Stats| -> Storm { fuel(s).storm.unwrap_or_default() };
    let mana = |s: &Stats| s.assumes.as_ref().unwrap().mana.unwrap();
    let same = |a: f64, b: f64| (a - b).abs() <= 1e-6 * b.abs().max(1.0);

    // Mana hồi tăng dần: bão đứng được lâu hơn. Số khi luôn có bão đo riêng bằng một dòng trên đồ (gem level 16 cho 70%), không qua gem.
    // nguồn: codex/skill_levels.json (Mana Tempest)
    let c = caster(&[ARC], &[INT]);
    let mut last = Storm::default();
    for regen in [
        "Regenerate 60 Mana per second",
        "Regenerate 90 Mana per second",
        "Regenerate 150 Mana per second",
    ] {
        let (with, off) = (
            measure(e, &c, &[TEMPEST], &[regen]),
            measure(e, &c, &[], &[regen]),
        );
        let on = measure(
            e,
            &c,
            &[],
            &[regen, "Gain 70% of Damage as Extra Lightning Damage"],
        );
        let (s, m, plain) = (of(&with), mana(&with), mana(&off));
        let (every, hold) = (s.every.unwrap_or(f64::INFINITY), s.hold.unwrap_or(0.0));
        // Bấm 0,6 giây, đi hết bán kính 26 ở tốc độ gốc 37, còn lại 2 giây, hồi chiêu 1 giây, 1% Mana tối đa và 30% của phần đã tiêu.
        // nguồn: codex/skills.json (Mana Tempest); hằng số `base_speed` trong Data/Misc.lua của Path of Building
        let leave = 26.0 / 37.0;
        let free = 1.0 - (0.6 + leave) / every;
        let share = (hold + 2.0) / (every - 0.6 - leave);
        let want = free * (off.dps + share * (on.dps - off.dps));
        let drained = 0.01 * with.mana * (hold + leave)
            + 0.3 * plain.cost * (hold * hold / 2.0 + hold * leave);
        // Lúc bấm bão và bước ra thì không tiêu Mana cho skill chính.
        let cost = plain.cost * free + drained / every;
        check(
            with.dps > off.dps
                && with.dps < on.dps
                && (with.dps / want - 1.0).abs() < 0.01
                && (m.cost / cost - 1.0).abs() < 0.01
                && m.uptime >= 1.0
                && s.share >= last.share - 0.02,
            format!(
                "Mana Tempest, {regen}: tháo ra {:.0}, luôn có bão {:.0}, app ra {:.0}, tính tay {want:.0}; Mana tiêu {:.1} thành {:.1}, tính tay {:.1}: {s:?}",
                off.dps, on.dps, with.dps, plain.cost, m.cost, cost
            ),
        );
        last = s;
    }
    // Bone Cage là spell Physical: chỉ gây Shock được nhờ sát thương Lightning của bão. Số khi luôn có bão đo bằng dòng trên đồ như ở trên, nên Shock của
    // nó cũng có suốt. Phần đánh trong bão phải bằng đúng số đó, và Shock còn lại một lúc sau khi bước ra. Elemental Focus thì không gây được.
    const CAGE: &str = "Metadata/Items/Gem/SkillGemBoneCage";
    const FOCUS: &str = "Metadata/Items/Gems/SupportGemElementalFocus";
    let shock = |s: &Stats| {
        s.assumes
            .iter()
            .flat_map(|a| &a.states)
            .find(|x| x.var == "conditionEnemyShocked")
            .map_or(0.0, |x| x.share)
    };
    for (gems, focus) in [(&[CAGE][..], false), (&[CAGE, FOCUS][..], true)] {
        let c = Case {
            gems,
            ..caster(
                &[],
                &[
                    INT,
                    "40000% increased chance to Shock",
                    "Regenerate 90 Mana per second",
                ],
            )
        };
        let (with, off) = (measure(e, &c, &[TEMPEST], &[]), measure(e, &c, &[], &[]));
        let on = measure(
            e,
            &c,
            &[],
            &["Gain 70% of Damage as Extra Lightning Damage"],
        );
        let s = of(&with);
        let every = s.every.unwrap_or(f64::INFINITY);
        let free = 1.0 - (0.6 + 26.0 / 37.0) / every;
        let (inside, plain) = (free * s.share * on.dps, free * (1.0 - s.share) * off.dps);
        let (a, b, c) = (shock(&with), shock(&off), shock(&on));
        let ok = if focus {
            a == 0.0 && c == 0.0
        } else {
            b == 0.0 && c > 0.8 && a > s.share * c * 0.99 && a < c
        };
        check(
            ok && s.share > 0.0
                && with.dps > (inside + plain) * 0.99
                && with.dps < free * on.dps * 1.01,
            format!(
                "Mana Tempest, Bone Cage{}: Shock {a:.3} (tháo bão {b:.3}, luôn có bão {c:.3}); DPS {:.0}, riêng phần trong bão {inside:.0}, thêm phần ngoài bão không Shock {:.0}, luôn có bão {:.0}: {s:?}",
                if focus { " có Elemental Focus" } else { "" }, with.dps, inside + plain, on.dps
            ),
        );
    }
    // Không còn Mana thừa, attack, spell trả bằng Life: như khi tháo gem ra.
    let bow = Case {
        class: "Ranger",
        weapon: "Bow",
        base: "Guardian Bow",
        gems: &["Metadata/Items/Gems/SkillGemLightningArrow"],
        source: "",
        kind: "",
        none: "",
        lines: &["Adds 20 to 40 Lightning Damage to Attacks", INT],
    };
    const PLENTY: &str = "Regenerate 150 Mana per second";
    for (what, c, more, never) in [
        (
            "thiếu Mana",
            &c,
            "100% reduced Mana Regeneration Rate\n100% reduced Mana Recovery from Flasks",
            false,
        ),
        ("attack", &bow, PLENTY, true),
        (
            "spell trả bằng Life",
            &caster(&[ARC, LIFETAP], &[INT]),
            PLENTY,
            true,
        ),
    ] {
        let (with, off) = (
            measure(e, c, &[TEMPEST], &[more]),
            measure(e, c, &[], &[more]),
        );
        let s = of(&with);
        let cost = |s: &Stats| s.assumes.as_ref().unwrap().mana.map_or(0.0, |m| m.cost);
        check(
            s.every.is_none()
                && s.never == never
                && !s.skill.is_empty()
                && same(with.dps, off.dps)
                && same(cost(&with), cost(&off))
                && same(with.packs.unwrap(), off.packs.unwrap()),
            format!(
                "Mana Tempest, {what}: DPS {:.2} và {:.2}, Mana tiêu {:.2} và {:.2}, bầy {:?} và {:?}: {s:?}",
                with.dps, off.dps, cost(&with), cost(&off), with.packs, off.packs
            ),
        );
    }
    // Build của người chơi: giữ số của PoB, nói bão cần thêm bao nhiêu Mana và bao lâu thì cạn.
    let ring = "Rarity: MAGIC\nIron Ring\nItem Level: 80\nImplicits: 0\n+50 to maximum Life\n";
    let worn = measure(e, &c, &[TEMPEST], &[]);
    let xml = worn.xml.clone().unwrap();
    let told = item_fit(e, &xml, ring, &Aim::default()).unwrap().assumes;
    let (m, told) = (told.mana.unwrap(), told.fuel.unwrap_or_default());
    let s = told.storm.clone().unwrap_or_default();
    let (base, grow, dry) = (
        s.base.unwrap_or(0.0),
        s.grow.unwrap_or(0.0),
        s.dry.unwrap_or(0.0),
    );
    // Mana đầy bằng đúng phần đã hút và đã tiêu trừ phần hồi, tới lúc cạn.
    let spent = (base + m.cost - m.supply - m.flask) * dry + grow * dry * dry / 2.0;
    check(
        told.counted
            && told.once == ["Storm"]
            && same(base, 0.01 * worn.mana)
            && same(grow, 0.3 * m.cost)
            && (spent / worn.mana - 1.0).abs() < 0.01,
        format!("build đang gắn Mana Tempest: {:?} {s:?}, tới lúc cạn đã dùng {spent:.0} trên {:.0} Mana", told.once, worn.mana),
    );
    // Cố vấn không khuyên thêm bằng số của PoB, dù số đó tăng nhiều.
    let bare = measure(e, &c, &[], &[]).xml.unwrap();
    let r = advise(e, &bare, 80, &Aim::default(), None, 120).unwrap();
    let steps = serde_json::to_value(&r.steps).unwrap();
    check(
        !steps.as_array().unwrap().is_empty()
            && !serde_json::to_string(&r).unwrap().contains("Mana Tempest"),
        format!(
            "Cố vấn cho build spell chưa có Mana Tempest: {} bước, không bước nào thêm nó",
            steps.as_array().unwrap().len()
        ),
    );
    // The Thaumic Draw: PoB không đọc dòng cho Attack, app nói ra chứ không cộng.
    let xml = measure(e, &bow, &[], &[]).xml.unwrap();
    let quiver = "Rarity: UNIQUE\nThe Thaumic Draw\nVolant Quiver\nItem Level: 80\nImplicits: 0\nGrants Skill: Level 20 Mana Tempest\nBenefits granted by Mana Tempest also apply to Attacks\n";
    let fit = item_fit(e, &xml, quiver, &Aim::default()).unwrap();
    check(
        fit.assumes.fuel.unwrap_or_default().storm.is_none(),
        "Attack không có The Thaumic Draw: không ghi gì về bão".into(),
    );
    let at = xml.find("<Items").unwrap();
    let start = at + xml[at..].find('>').unwrap() + 1;
    // PoB ghi sẵn ô Weapon 2 trống: thay chính ô đó.
    let name = xml.find("name=\"Weapon 2\"").unwrap();
    let slot = xml[..name].rfind("<Slot").unwrap();
    let end = slot + xml[slot..].find("/>").unwrap() + 2;
    let mut with = xml.clone();
    with.replace_range(slot..end, "<Slot name=\"Weapon 2\" itemId=\"990\"/>");
    with.insert_str(start, &format!("\n<Item id=\"990\">\n{quiver}</Item>\n"));
    let s = item_fit(e, &with, ring, &Aim::default())
        .unwrap()
        .assumes
        .fuel
        .and_then(|f| f.storm)
        .unwrap_or_default();
    check(
        s.attacks,
        format!("Attack có The Thaumic Draw: app nói phần đó chưa được tính: {s:?}"),
    );
    out
}

/// Cố vấn chấm bằng số của PoB, mà số đó cộng Barrage và các mark cho mọi đòn: không khuyên thêm, và build đang gắn thì nói ra.
fn advisor(e: &mut Engine) -> Lines {
    let mut out = Vec::new();
    let mut check = |ok: bool, what: String| out.push((ok, what));
    let c = Case {
        class: "Ranger",
        weapon: "Bow",
        base: "Guardian Bow",
        gems: &["Metadata/Items/Gems/SkillGemLightningArrow"],
        source: "",
        kind: "",
        none: "",
        lines: &[
            "Adds 20 to 40 Lightning Damage to Attacks",
            "+20% to Critical Hit Chance",
            // Đủ thuộc tính cho skill ngoài class, để còn skill khác được khuyên.
            "+200 to all Attributes",
        ],
    };
    let xml = measure(e, &c, &[], &[]).xml.unwrap();
    let r = advise(e, &xml, 80, &Aim::default(), None, 120).unwrap();
    let text = serde_json::to_string(&r).unwrap();
    // Skill nào đó phải được khuyên thêm, không thì bài này không kiểm được gì.
    let steps = serde_json::to_value(&r.steps).unwrap();
    let steps = steps.as_array().unwrap();
    let skills: Vec<&str> = steps.iter().filter_map(|s| s["kind"].as_str()).collect();
    check(
        skills.contains(&"skill") && !text.contains("Barrage\"")
            && !["Sniper's Mark", "Freezing Mark", "Voltaic Mark"]
                .iter()
                .any(|m| text.contains(m)),
        format!("Cố vấn cho build cung không có Barrage: các bước {skills:?}, không bước nào thêm Barrage hay một mark"),
    );
    let worn = measure(e, &c, &[BARRAGE, MARK], &[]).xml.unwrap();
    let ring = "Rarity: MAGIC\nIron Ring\nItem Level: 80\nImplicits: 0\n+50 to maximum Life\n";
    let told = item_fit(e, &worn, ring, &Aim::default())
        .unwrap()
        .assumes
        .fuel
        .unwrap_or_default();
    check(
        told.counted && told.once == ["Barrage", "Mark"],
        format!(
            "build đang gắn Barrage và Sniper's Mark thì app nói DPS cao hơn thật: {:?}",
            told.once
        ),
    );
    for (gem, state) in [(FREEZING, "Freeze"), (VOLTAIC, "Electrocute")] {
        let worn = measure(e, &c, &[gem], &[]).xml.unwrap();
        let told = item_fit(e, &worn, ring, &Aim::default())
            .unwrap()
            .assumes
            .fuel
            .unwrap_or_default();
        check(
            told.counted && told.once == [state],
            format!(
                "build đang gắn mark gây {state} thì app nói DPS cao hơn thật: {:?}",
                told.once
            ),
        );
    }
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
                        None => match i - CASES.len() {
                            0 => advisor(&mut e),
                            1 => the_rest(&mut e),
                            2 => once(&mut e),
                            3 => buffs(&mut e),
                            4 => storm(&mut e),
                            _ => break,
                        },
                    };
                    done.lock().unwrap().push((i, lines));
                }
            });
        }
    });
    let mut done = done.into_inner().unwrap();
    done.sort_by_key(|x| x.0);
    let mut wrong = done.len() != CASES.len() + 5;
    for (ok, what) in done.into_iter().flat_map(|x| x.1) {
        println!("{} {what}", if ok { "đạt" } else { "SAI" });
        wrong |= !ok;
    }
    std::process::exit(i32::from(wrong));
}
