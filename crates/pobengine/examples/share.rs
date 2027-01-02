//! Kiểm bằng Path of Building thật các chỗ từng cho số cao hơn thật: trạng thái (Shock, vừa chí mạng...) chỉ có một phần thời gian, skill mở đường
//! mất thời gian bấm, Blind phải do skill gây thật, "vừa giết quái" không có khi đánh boss, skill tiêu charge flask để mạnh thêm, và charge từ giết
//! quái khi chọn flask, charm. Workflow Codex chạy file này.
//! cargo run --release -p runeglass-pobengine --example share -- <thư mục engine>
use runeglass_pobengine::{
    advise::{item_fit, Aim, FedLines, Rule},
    Engine, Stats,
};
use serde_json::json;

const FLURRY: &str = "Metadata/Items/Gems/SkillGemTempestFlurry";
const BELL: &str = "Metadata/Items/Gem/SkillGemTempestBell";
const STORM: &str = "Metadata/Items/Gem/SkillGemGatheringStorm";
const ASSAULT: &str = "Metadata/Items/Gem/SkillGemShadowAssault";
const PERFORATE: &str = "Metadata/Items/Gems/SkillGemPerforate";
const ARC: &str = "Metadata/Items/Gems/SkillGemArc";
const BLINDSIDE: &str = "Metadata/Items/Gem/SupportGemBlindside";
const GRENADE: &str = "Metadata/Items/Gem/SkillGemExplosiveGrenade";
const INEXORABLE: &str = "Metadata/Items/Gems/SupportGemInevitableCritical";
const SWORD: &str = "Greatsword";
/// Đường từ chỗ Duelist bắt đầu tới Guts and Glory. nguồn: codex/passives.json
const GUTS: [u32; 5] = [59779, 97, 14254, 13081, 44605];
const RAPID: &str = "Metadata/Items/Gems/SupportGemMartialTempoTwo";
const AMBROSIA: &str = "Metadata/Items/Gem/SupportGemAmbrosiaTwo";
/// Chép riêng ở đây để đổi số trong Lua thì kiểm tra này hỏng. giả định: fight_length
const FIGHT: f64 = 120.0;
/// Flask Mana 75 charge; Ambrosia II tiêu 35% mỗi lần. nguồn: codex/bases.json (Ultimate Mana Flask), codex/supports.json (Ambrosia II)
const CHARGES: f64 = 75.0;
const EATEN: f64 = 26.0;

fn main() {
    let a: Vec<String> = std::env::args().collect();
    if a.get(1).map(String::as_str) == Some(runeglass_pobengine::worker::FLAG) {
        std::process::exit(runeglass_pobengine::worker::run(std::path::Path::new(
            &a[2],
        )));
    }
    let exe = std::env::current_exe().unwrap();
    let mut e = Engine::spawn(&exe, std::path::Path::new(&a[1])).unwrap();
    let mut wrong = 0;
    let mut check = |ok: bool, what: String| {
        println!("{} {what}", if ok { "đạt" } else { "SAI" });
        wrong += i32::from(!ok);
    };

    // Tăng nhịp đánh từng 1%, đi qua đúng chỗ luật cũ bật Shock (trung bình một lần Shock trong thời gian nó kéo dài): DPS không được nhảy.
    // mức app chọn: đồ và số trên đồ tự đặt để tỉ lệ Shock nằm quanh chỗ đó.
    let shocking = |e: &mut Engine, faster: i32, damage: &str| -> Stats {
        e.calc_gen(
            &json!({
                "class": "Monk", "ascendancy_id": "Monk1", "level": 80, "defence": "Evasion", "nodes": [], "weapon": "Quarterstaff",
                "gems": [FLURRY], "extras": [], "gear": "rare",
                "items": [
                    { "slot": "Weapon 1", "base": "Dreaming Quarterstaff", "implicit": [], "mods": [damage, format!("{faster}% more Attack Speed")] },
                    { "slot": "Amulet", "base": "Jade Amulet", "implicit": [], "mods": ["3300% increased chance to Shock", "Adds 1 to 44 Lightning damage to Attacks"] },
                    { "slot": "Belt", "base": "Rawhide Belt", "implicit": ["Has 1 Charm Slot"], "mods": [] },
                ],
            })
            .to_string(),
        )
        .unwrap()
    };
    let shock = |s: &Stats| {
        let list = &s.assumes.as_ref().unwrap().states;
        list.iter()
            .find(|x| x.var == "conditionEnemyShocked")
            .map_or(1.0, |x| x.share)
    };
    // Tỉ lệ gây p nhỏ thì phần thời gian gần bằng 1 - e^(-số lần Shock trung bình), nên chỗ bật của luật cũ (một lần) là khoảng 63%.
    let edge = 1.0 - (-1.0f64).exp();
    let rows: Vec<Stats> = (0..=14)
        .map(|i| shocking(&mut e, i, "Adds 26 to 45 Physical Damage"))
        .collect();
    let (first, last) = (shock(&rows[0]), shock(rows.last().unwrap()));
    check(
        first < edge && last > edge,
        format!("dãy đo đi qua chỗ bật cũ: Shock có {first:.3} rồi {last:.3} thời gian"),
    );
    let jump = rows
        .windows(2)
        .map(|w| w[1].dps / w[0].dps - 1.0)
        .fold(0.0, |a: f64, b| a.max(b.abs()));
    check(
        jump <= 0.02,
        format!(
            "nhịp đánh tăng từng 1%: bước nhảy lớn nhất {:.2}%",
            jump * 100.0
        ),
    );
    check(
        rows.last().unwrap().dps > rows[0].dps,
        "đánh nhanh hơn thì DPS cao hơn".into(),
    );

    // Skill phụ chỉ được dùng lại khi trạng thái nó gây hết hạn, nên giữ Shock ít hơn hẳn khi chính nó là skill chính.
    let storm = |e: &mut Engine, gem: &str, extras: &[&str]| -> f64 {
        let s = e
            .calc_gen(
                &json!({
                    "class": "Monk", "ascendancy_id": "Monk1", "level": 80, "defence": "Evasion", "nodes": [], "weapon": "Quarterstaff",
                    "gems": [gem], "extras": extras, "gear": "rare",
                    "items": [
                        { "slot": "Weapon 1", "base": "Dreaming Quarterstaff", "implicit": [], "mods": ["Adds 26 to 45 Physical Damage"] },
                        { "slot": "Amulet", "base": "Jade Amulet", "implicit": [], "mods": ["900% increased chance to Shock"] },
                    ],
                })
                .to_string(),
            )
            .unwrap();
        shock(&s)
    };
    let (main, extra) = (storm(&mut e, STORM, &[]), storm(&mut e, BELL, &[STORM]));
    check(
        extra > 0.0 && main < 1.0 && extra < main / 2.0,
        format!("Gathering Storm giữ Shock {main:.3} thời gian khi là skill chính, {extra:.3} khi là skill phụ"),
    );

    // Skill mở đường: Arc gây Shock cho Perforate (đòn vật lý, tự nó không gây Shock được). Mỗi lần niệm là một lần không đâm.
    let opened = |e: &mut Engine, extras: &[&str], line: &str| -> Stats {
        e.calc_gen(
            &json!({
                "class": "Duelist", "ascendancy_id": "Duelist1", "level": 80, "defence": "Armour", "nodes": [], "weapon": "Two Hand Sword",
                "gems": [PERFORATE], "extras": extras, "openers": extras, "gear": "rare",
                "items": [
                    { "slot": "Weapon 1", "base": SWORD, "implicit": [], "mods": ["Adds 26 to 45 Physical Damage"] },
                    { "slot": "Amulet", "base": "Jade Amulet", "implicit": [], "mods": ["900% increased chance to Shock", "Adds 20000 to 40000 Lightning Damage to Spells", line] },
                ],
            })
            .to_string(),
        )
        .unwrap()
    };
    let opener = |s: &Stats| s.assumes.as_ref().unwrap().openers.first().cloned();
    let bare = opened(&mut e, &[], "");
    let (fast, slow) = (
        opened(&mut e, &[ARC], "100% more Cast Speed"),
        opened(&mut e, &[ARC], ""),
    );
    let pace = |s: &Stats| opener(s).map_or((1.0, 0.0), |o| (o.every.unwrap_or(1.0), o.busy));
    let ((f_every, f_busy), (s_every, s_busy)) = (pace(&fast), pace(&slow));
    check(
        fast.dps > bare.dps && f_busy > 0.0 && shock(&fast) > 0.0,
        format!(
            "Arc giữ Shock {:.3} thời gian, mất {:.1}% thời gian đâm: DPS {:.0} lên {:.0}",
            shock(&fast),
            f_busy * 100.0,
            bare.dps,
            fast.dps
        ),
    );
    check(
        slow.dps < fast.dps && (s_busy * s_every / (f_busy * f_every) - 2.0).abs() < 1e-6,
        format!(
            "niệm Arc lâu gấp đôi ({:.2} rồi {:.2} giây): DPS giảm từ {:.0} xuống {:.0}",
            f_busy * f_every,
            s_busy * s_every,
            fast.dps,
            slow.dps
        ),
    );
    // Tính tay: DPS = phần thời gian đâm x (phần có Shock x DPS khi có Shock + phần không có x DPS khi không có). Lấy DPS khi có Shock từ lần đo
    // thứ nhất rồi đoán lần thứ hai.
    let shocked =
        |x: &Stats, busy: f64| (x.dps / (1.0 - busy) - (1.0 - shock(x)) * bare.dps) / shock(x);
    let (one, two) = (shocked(&fast, f_busy), shocked(&slow, s_busy));
    check(
        one > bare.dps && (one / two - 1.0).abs() < 1e-3,
        format!("DPS khi đang có Shock tính ngược từ hai lần đo: {one:.1} và {two:.1}"),
    );
    let gone = opened(&mut e, &[ARC], "50% less Cast Speed");
    check(
        opener(&gone).is_none_or(|o| o.every.is_none()) && gone.dps == bare.dps,
        format!(
            "niệm quá lâu thì không đáng dùng, DPS đúng bằng khi tháo Arc: {:.1} và {:.1}",
            gone.dps, bare.dps
        ),
    );

    // Whirlwind gây Blind; Blindside tăng sát thương lên kẻ địch bị Blind nhưng chính nó không gây được.
    let blind = |e: &mut Engine, gems: &[&str]| -> f64 {
        e.calc_gen(
            &json!({
                "class": "Monk", "ascendancy_id": "Monk1", "level": 80, "defence": "Evasion", "nodes": [], "weapon": "Quarterstaff",
                "gems": gems, "extras": [], "gear": "rare",
            })
            .to_string(),
        )
        .unwrap()
        .dps
    };
    let (own, blindside) = (
        blind(&mut e, &[FLURRY]),
        blind(&mut e, &[FLURRY, BLINDSIDE]),
    );
    check(
        own > 0.0 && blindside == own,
        format!(
            "Blindside không có ai gây Blind cho thì không tăng gì: DPS {blindside:.1} và {own:.1}"
        ),
    );

    // Guts and Glory: "10% increased Damage if you've Killed Recently" chỉ có khi chạy map, vì đánh boss không có quái nào chết.
    // So với chính hai dòng còn lại của node đặt lên đồ.
    let killed = |e: &mut Engine, clear: f64, nodes: &[u32], lines: &[&str]| -> Stats {
        e.calc_gen(
            &json!({
                "class": "Duelist", "ascendancy_id": "Duelist1", "level": 80, "defence": "Armour", "nodes": nodes, "weapon": "Two Hand Sword",
                "gems": [PERFORATE], "extras": [], "gear": "rare", "clear": clear,
                "items": [
                    { "slot": "Weapon 1", "base": SWORD, "implicit": [], "mods": ["Adds 26 to 45 Physical Damage"] },
                    { "slot": "Amulet", "base": "Jade Amulet", "implicit": [], "mods": lines },
                ],
            })
            .to_string(),
        )
        .unwrap()
    };
    for clear in [0.0, 0.5] {
        let plain = killed(
            &mut e,
            clear,
            &GUTS[..4],
            &[
                "15% increased Attack Damage",
                "+5 to Strength and Dexterity",
            ],
        );
        let node = killed(&mut e, clear, &GUTS, &[]);
        check(
            node.dps == plain.dps && node.packs > plain.packs,
            format!(
                "Guts and Glory, lối chơi có phần dọn quái {clear}: DPS lên boss {:.1} và {:.1}, bầy mỗi phút {:.3} và {:.3}",
                node.dps, plain.dps, node.packs.unwrap(), plain.packs.unwrap()
            ),
        );
    }

    // Ambrosia II tiêu charge flask Mana: chỉ phần số lần dùng còn charge mới có thưởng.
    let fed = |e: &mut Engine, regen: f64, supports: &[&str]| -> (f64, Option<FedLines>) {
        let flask = if regen > 0.0 {
            json!([format!("Gains {regen} Charges per Second")])
        } else {
            json!([])
        };
        let gems = [&[ASSAULT, RAPID], supports].concat();
        let s = e
            .calc_gen(
                &json!({
                    "class": "Shadow", "ascendancy_id": "Shadow1", "level": 80, "defence": "Evasion", "nodes": [], "weapon": "Dagger",
                    "gems": gems, "extras": [], "gear": "rare",
                    "kit": { "flasks": [{ "slot": "Flask 2", "base": "Ultimate Mana Flask", "implicit": [], "mods": flask, "why": "flask" }] },
                })
                .to_string(),
            )
            .unwrap();
        (s.dps, s.assumes.unwrap().fed)
    };
    let (none, told) = fed(&mut e, 0.0, &[]);
    check(
        told.is_none(),
        "không có support tiêu charge thì không ghi gì".into(),
    );
    let runs: Vec<(f64, FedLines)> = [0.0, 2.0, 200.0]
        .iter()
        .map(|&regen| {
            let (dps, told) = fed(&mut e, regen, &[AMBROSIA]);
            (dps, told.unwrap())
        })
        .collect();
    for ((dps, told), regen) in runs.iter().zip([0.0, 2.0]) {
        let times = ((CHARGES + regen * FIGHT) / EATEN).floor();
        check(
            told.uses == times && told.eaten == EATEN && told.fight == FIGHT && told.share < 1.0,
            format!("tự hồi {regen} charge mỗi giây: DPS {dps:.0}, {told:?}, tính tay {times} lần"),
        );
    }
    let [low, mid, full] = &runs[..] else {
        unreachable!()
    };
    check(
        full.1.share == 1.0,
        format!(
            "tự hồi đủ thì mọi lần dùng đều có thưởng: DPS {:.0}",
            full.0
        ),
    );
    // Ba số nằm gần như trên một đường thẳng theo phần số lần có thưởng, và đầu kia là số không có thưởng.
    // mức app chọn: lệch dưới 0,5%, vì DPS cả vòng là tích của các số đã lấy trung bình.
    let slope = (full.0 - low.0) / (full.1.share - low.1.share);
    let line = low.0 + slope * (mid.1.share - low.1.share);
    let zero = low.0 - slope * low.1.share;
    check(
        slope > 0.0 && (line / mid.0 - 1.0).abs() < 5e-3 && (zero / none - 1.0).abs() < 5e-3,
        format!("DPS ở giữa {:.1}, theo đường thẳng {line:.1}; không thưởng {zero:.1}, không gắn support {none:.1}", mid.0),
    );

    // Charm: chạy map có charge từ giết quái, đánh boss thì không.
    // mức app chọn: sát thương tự đặt thật cao để build dọn được nhiều bầy.
    let xml = shocking(&mut e, 0, "Adds 26000 to 45000 Physical Damage")
        .xml
        .unwrap();
    let charm = |e: &mut Engine, line: &str| -> Rule {
        let item = format!("Rarity: MAGIC\nThawing Charm\nItem Level: 80\nImplicits: 0\n{line}\n");
        let f = item_fit(e, &xml, &item, &Aim::default()).unwrap();
        f.slots[f.best.unwrap()].rule.clone().unwrap()
    };
    let (plain, more) = (
        charm(&mut e, "").times.unwrap(),
        charm(&mut e, "50% increased Charges gained").times.unwrap(),
    );
    check(
        more.map > plain.map && more.uses == plain.uses,
        format!("charm có và không có \"increased Charges gained\": {more:?}, {plain:?}"),
    );
    let regen = charm(&mut e, "Gains 0.5 Charges per Second").times.unwrap();
    check(
        regen.uses > plain.uses && regen.map > plain.map,
        format!("charm tự hồi charge thì cả hai số tăng: {regen:?}"),
    );

    // Grenade có 50% nổ lần hai: đòn nổ mạnh thêm nhiều nhất 1,5 lần. Path of Building để phần thưởng đó lại sau mỗi lần tính nên nhân nhiều lần;
    // Inexorable Critical làm app tính lại đòn vài lần nên lỗi hiện ra.
    // mức app chọn: 50% là số ví dụ để kiểm, 1,52 chừa chỗ cho phần làm tròn của PoB.
    let grenade = |e: &mut Engine, more: &[&str]| -> f64 {
        let mods = [&["Adds 26 to 45 Physical Damage"], more].concat();
        e.calc_gen(
            &json!({
                "class": "Mercenary", "ascendancy_id": "Mercenary1", "level": 80, "defence": "Evasion", "nodes": [], "weapon": "Crossbow",
                "gems": [GRENADE, INEXORABLE], "extras": [], "gear": "rare",
                "items": [{ "slot": "Weapon 1", "base": "Trarthan Cannon", "implicit": [], "mods": mods }],
            })
            .to_string(),
        )
        .unwrap()
        .dps
    };
    let once = grenade(&mut e, &[]);
    let twice = grenade(
        &mut e,
        &["Grenades have 50% chance to activate a second time"],
    );
    check(
        twice > once && twice <= once * 1.52,
        format!(
            "Explosive Grenade có 50% nổ lần hai: DPS {twice:.0}, không có {once:.0}, gấp {:.2}",
            twice / once
        ),
    );
    std::process::exit(i32::from(wrong > 0));
}
