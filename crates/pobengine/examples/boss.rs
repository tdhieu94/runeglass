//! Kiểm bằng Path of Building thật: kháng của boss. Chưa chọn boss thì boss thường, Pinnacle và Uber cùng mức chung; chọn boss thì
//! DPS bằng đúng DPS khi tự nhập kháng của boss đó vào PoB; số người chơi nhập luôn được giữ. Workflow Codex chạy file này.
//! cargo run --release -p runeglass-pobengine --example boss -- <thư mục engine>
use runeglass_buildgen::codex::{bosses, Resist};
use runeglass_pobengine::advise::{item_fit, Aim, BossResist};
use runeglass_pobengine::Engine;

const SPARK: &str = "Metadata/Items/Gems/SkillGemSpark";
const FIREBALL: &str = "Metadata/Items/Gem/SkillGemFireball";
const RING: &str = "Rarity: RARE\nTest Loop\nIron Ring\n--------\n+30 to maximum Life\n";

/// Đặt loại kẻ địch và kháng tự nhập (theo thứ tự Fire, Cold, Lightning, Chaos) vào build.
fn config(xml: &str, kind: Option<&str>, typed: &[(&str, f64)]) -> String {
    let start = xml.find("<Config").unwrap();
    let end = xml.find("</Config>").unwrap() + "</Config>".len();
    let mut inputs = String::new();
    if let Some(kind) = kind {
        inputs += &format!(r#"<Input name="enemyIsBoss" string="{kind}"/>"#);
    }
    for (element, value) in typed {
        inputs += &format!(r#"<Input name="enemy{element}Resist" number="{value}"/>"#);
    }
    format!(
        r#"{}<Config activeConfigSet="1"><ConfigSet id="1">{inputs}</ConfigSet></Config>{}"#,
        &xml[..start],
        &xml[end..]
    )
}

fn all(r: Resist) -> [(&'static str, f64); 4] {
    [
        ("Fire", r.fire),
        ("Cold", r.cold),
        ("Lightning", r.lightning),
        ("Chaos", r.chaos),
    ]
}

fn against(id: &str) -> Aim {
    Aim {
        boss: id.into(),
        ..Aim::default()
    }
}

/// DPS của skill chính và lời app nói về kháng.
fn dps(e: &mut Engine, xml: &str, id: &str) -> (f64, Option<BossResist>) {
    let c = e.character(xml, &[], &against(id)).unwrap();
    (c.skills[0].dps, c.assumes.boss)
}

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
    let same = |a: f64, b: f64| a > 0.0 && (a - b).abs() < 1e-6 * b;

    for (skill, class, weapon) in [
        (SPARK, "Sorceress", "Wand"),
        (FIREBALL, "Sorceress", "Staff"),
    ] {
        let req = serde_json::json!({
            "class": class, "ascendancy_id": "Sorceress1", "level": 80, "defence": "EnergyShield", "nodes": [],
            "weapon": weapon, "gems": [skill],
        });
        let built = e.calc_gen(&req.to_string()).unwrap().xml.unwrap();
        let name = skill.rsplit("SkillGem").next().unwrap();

        // Mức chung, lấy từ chính build app dựng: file đó ghi sẵn ba hệ.
        let mut at = Vec::new();
        for kind in ["Boss", "Pinnacle", "Uber"] {
            let level = dps(&mut e, &built, "").1.map_or(11.0, |b| b.resist);
            // Lệch một chút để app coi là số tự nhập: ba hệ đúng bằng mức chung là dấu của build app dựng.
            let near = level + 1e-9;
            let typed = [("Fire", near), ("Cold", near), ("Lightning", near)];
            let (got, note) = dps(&mut e, &config(&built, Some(kind), &[]), "");
            let want = dps(&mut e, &config(&built, Some(kind), &typed), "").0;
            check(
                same(got, want),
                format!("{name}, {kind}: {got:.1}, tự nhập {level}% ra {want:.1}"),
            );
            let default = if kind == "Boss" { 30.0 } else { 50.0 };
            check(
                note.as_ref().is_some_and(|n| {
                    n.pob_resist == default && n.pob < n.dps && n.standard == (kind == "Boss")
                }),
                format!("{name}, {kind}: lời giả định nêu mức {default}% của PoB"),
            );
            at.push(got);
        }
        let unset = dps(&mut e, &config(&built, None, &[]), "").0;
        check(
            same(unset, at[1]),
            format!("{name}: chưa đặt loại boss là Pinnacle"),
        );
        let (normal, note) = dps(&mut e, &config(&built, Some("None"), &[]), "");
        let zero = [("Fire", 0.0), ("Cold", 0.0), ("Lightning", 0.0)];
        let want = dps(&mut e, &config(&built, Some("None"), &zero), "").0;
        check(
            same(normal, want) && note.is_none(),
            format!("{name}: quái thường không bị đặt kháng của boss"),
        );

        // Boss đã chọn: như tự nhập từng số của boss đó.
        let plain = config(&built, None, &[]);
        for b in bosses() {
            let resist = b.resist.unwrap();
            let (got, note) = dps(&mut e, &plain, &b.id);
            let want = dps(&mut e, &config(&built, None, &all(resist)), "").0;
            let (said, typed) = note.map_or((None, vec![]), |n| (n.chosen, n.typed));
            check(
                same(got, want)
                    && said.is_some_and(|c| c.resist == Some(resist))
                    && typed.is_empty(),
                format!("{name}, {}: {got:.1}, tự nhập ra {want:.1}", b.name),
            );
        }
        let back = dps(&mut e, &plain, "").0;
        check(
            same(back, unset),
            format!("{name}: bỏ chọn boss thì về mức chung"),
        );
        let ours = dps(&mut e, &built, "DemonClawBoss").0;
        let ash = dps(&mut e, &plain, "DemonClawBoss").0;
        check(
            same(ours, ash),
            format!("{name}: build app dựng cũng theo boss đã chọn"),
        );

        // Số tự nhập thắng boss đã chọn, và app nói rõ hệ nào.
        let typed = [("Fire", 60.0), ("Lightning", 60.0)];
        let mine = config(&built, None, &typed);
        let (got, note) = dps(&mut e, &mine, "DemonClawBoss");
        let want = dps(&mut e, &mine, "").0;
        let said = note.unwrap().typed;
        check(
            same(got, want) && said == ["fire", "lightning"],
            format!("{name}: giữ kháng tự nhập {said:?}"),
        );

        // Tự nhập một hệ mà chưa chọn boss: hệ còn lại vẫn ở mức chung, và người chơi phải thấy điều đó. Skill một hệ thì nhập hệ khác, để
        // phần còn là giả định làm đổi DPS.
        let mine = config(&built, None, &[("Cold", 60.0)]);
        let (got, note) = dps(&mut e, &mine, "");
        check(
            note.as_ref().is_some_and(|n| {
                same(n.dps, got) && n.pob < n.dps && n.chosen.is_none() && n.typed == ["cold"]
            }),
            format!("{name}: chỉ nhập Cold thì vẫn nêu giả định {note:?}"),
        );
        let three = [("Fire", 60.0), ("Cold", 60.0), ("Lightning", 60.0)];
        let (_, note) = dps(&mut e, &config(&built, None, &three), "");
        check(
            note.is_none(),
            format!("{name}: tự nhập đủ ba hệ thì không còn giả định"),
        );

        // "Hợp build?" dùng lại build đang mở: đổi boss vẫn phải ra số mới.
        for id in [
            "",
            "DemonClawBoss",
            "ArbiterofDivinity_",
            "",
            "DemonClawBoss",
        ] {
            let fit = item_fit(&mut e, &plain, RING, &against(id)).unwrap();
            let want = dps(&mut e, &plain, id).0;
            check(
                same(fit.base.stats.dps, want),
                format!("{name}, Hợp build?, boss {id:?}: {:.1}", fit.base.stats.dps),
            );
        }
        // Lần thử cuối không gọi lệnh nào khác xen giữa, nên build không được nạp lại nếu app quên mất boss.
        let fits: Vec<f64> = ["", "DemonClawBoss", ""]
            .iter()
            .map(|id| {
                let f = item_fit(&mut e, &plain, RING, &against(id)).unwrap();
                f.base.stats.dps
            })
            .collect();
        check(
            same(fits[0], unset) && same(fits[1], ash) && same(fits[2], unset),
            format!("{name}, Hợp build? liên tiếp: {fits:.1?}"),
        );
    }
    if wrong > 0 {
        eprintln!("{wrong} mục sai");
        std::process::exit(1);
    }
}
