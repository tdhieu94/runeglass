//! Kiểm bằng Path of Building thật ba chỗ từng cho số cao hơn thật: trạng thái (Shock, vừa chí mạng...) chỉ có một phần thời gian, skill tiêu
//! charge flask để mạnh thêm, và charge từ giết quái khi chọn flask, charm. Workflow Codex chạy file này.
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
    std::process::exit(i32::from(wrong > 0));
}
