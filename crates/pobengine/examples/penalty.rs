//! Kiểm bằng Path of Building thật: mức phạt kháng theo level khu trong từ điển. Cùng một build, đổi level thì kháng đổi đúng mức phạt;
//! mức người chơi chọn trong PoB được giữ; Chaos không đổi; số app đặt không lọt vào build lưu lại. Workflow Codex chạy file này.
//! cargo run --release -p runeglass-pobengine --example penalty -- <thư mục engine>
use runeglass_pobengine::{advise::Aim, Engine};

const SPARK: &str = "Metadata/Items/Gems/SkillGemSpark";
const FORMULAS: &str = include_str!("../../buildgen/data/codex/formulas.json");
const RING: &str =
    "Item Class: Rings\nRarity: Rare\nThu\nRuby Ring\n--------\nItem Level: 60\n--------\n+10% to Cold Resistance";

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
        wrong += usize::from(!ok);
    };
    let json: serde_json::Value = serde_json::from_str(FORMULAS).unwrap();
    let steps: Vec<(u32, f64)> =
        serde_json::from_value(json["constants"]["resist_penalty_by_area_level"].clone()).unwrap();
    let at = |level: u32| steps.iter().rfind(|s| s.0 <= level).unwrap().1;

    let build = |e: &mut Engine, level: u32| {
        let req = serde_json::json!({
            "class": "Sorceress", "ascendancy_id": "Sorceress1", "level": level, "defence": "EnergyShield", "nodes": [],
            "weapon": "Wand", "gems": [SPARK],
        });
        e.calc_gen(&req.to_string()).unwrap()
    };
    // Build gốc chưa ghi mức phạt, như file của người chưa chọn gì trong PoB. Chỉ đổi level.
    let end = build(&mut e, 90).xml.unwrap();
    check(
        !end.contains("resistancePenalty"),
        "build level 90 không ghi mức phạt, vì trùng mặc định của PoB".into(),
    );
    let leveled = |level: u32| end.replacen("level=\"90\"", &format!("level=\"{level}\""), 1);
    let resists = |e: &mut Engine, xml: &str| {
        let r: serde_json::Value = serde_json::from_str(&e.report(xml).unwrap()).unwrap();
        ["fire", "cold", "lightning", "chaos"].map(|k| r[k].as_f64().unwrap())
    };
    let last = resists(&mut e, &end);
    let mut levels: Vec<u32> = steps.iter().flat_map(|s| [s.0.max(2) - 1, s.0]).collect();
    levels.push(46);
    for level in levels {
        let got = resists(&mut e, &leveled(level));
        let up = at(level) - at(90);
        check(
            got[..3].iter().zip(&last).all(|(g, l)| g - l == up) && got[3] == last[3],
            format!(
                "level {level}: phạt {}%, kháng {got:?} so với {last:?}",
                at(level)
            ),
        );
    }

    // Lời nói cho người chơi, ở trang nhân vật và "Hợp build?".
    let aim = Aim::default();
    for (level, unsure) in [
        (40, None),
        (45, Some(-20.0)),
        (46, Some(-20.0)),
        (60, Some(-40.0)),
    ] {
        let c = e.character(&leveled(level), &[], &aim).unwrap().assumes;
        let f = runeglass_pobengine::advise::item_fit(&mut e, &leveled(level), RING, &aim).unwrap();
        let p = c.penalty.clone().unwrap();
        check(
            p.value == at(level)
                && p.level == level
                && p.unsure == unsure
                && p.next == at(p.next_level),
            format!("level {level}: nói {p:?}"),
        );
        check(
            c.penalty == f.assumes.penalty,
            format!("level {level}: \"Hợp build?\" nói cùng mức"),
        );
    }
    let none = e.character(&end, &[], &aim).unwrap().assumes.penalty;
    check(none.is_none(), "level 90: không có gì để nói".into());

    // Mức người chơi chọn trong PoB.
    let chosen = leveled(40).replacen(
        "</ConfigSet>",
        r#"<Input name="resistancePenalty" number="0"/></ConfigSet>"#,
        1,
    );
    let got = resists(&mut e, &chosen);
    let said = e.character(&chosen, &[], &aim).unwrap().assumes.penalty;
    check(
        got[0] - last[0] == 60.0 && said.is_none(),
        format!("người chơi chọn 0%: {got:?}"),
    );

    // Build app dựng ghi sẵn mức phạt để mở trong PoB ra cùng số; build của người chơi thì không bị ghi thêm.
    let s = build(&mut e, 40);
    check(
        s.xml
            .unwrap()
            .contains(r#"name="resistancePenalty" number="-20""#)
            && s.assumes.unwrap().penalty.is_some(),
        "build app dựng ở level 40 ghi sẵn -20%".into(),
    );
    let saved = e.equip_item(&leveled(40), RING, "Ring 1").unwrap();
    check(
        !saved.contains("resistancePenalty"),
        "mặc một món vào build của người chơi: file lưu lại không có mức app đặt".into(),
    );
    if wrong > 0 {
        eprintln!("{wrong} mục sai");
        std::process::exit(1);
    }
}
