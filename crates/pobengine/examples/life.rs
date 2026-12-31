//! Kiểm bằng Path of Building thật: thứ đổi chi phí Mana sang Life không được coi là hết thiếu Mana mà không mất gì, và câu khuyên cần flask
//! Life đang chạy thì phải nói là đổi khi không uống. Số Life mất mỗi giây so với số Path of Building tự ghi trong file build. Workflow Codex
//! chạy file này.
//! cargo run --release -p runeglass-pobengine --example life -- <thư mục engine>
use runeglass_buildscore::{findings, Finding, Report};
use runeglass_pobengine::{
    advise::{advise, item_fit, Aim, Call, Change},
    reason::{Reason, Trust},
    Engine,
};
use serde_json::json;

const ASSAULT: &str = "Metadata/Items/Gem/SkillGemShadowAssault";
const RAPID: &str = "Metadata/Items/Gems/SupportGemMartialTempoTwo";
const AREA: &str = "Metadata/Items/Gems/SupportGemConcentratedEffect";
const LIFETAP: &str = "Metadata/Items/Gems/SupportGemLifetap";

/// Số PoB tự ghi trong file build.
fn stat(xml: &str, name: &str) -> f64 {
    xml.split(&format!("<PlayerStat stat=\"{name}\" value=\""))
        .nth(1)
        .and_then(|s| s.split('"').next()?.parse().ok())
        .unwrap_or(0.0)
}

fn ring(lines: &str) -> String {
    format!("Rarity: RARE\nThu\nIron Ring\nItem Level: 80\nImplicits: 0\n{lines}\n")
}

fn flips(r: &Option<Reason>, id: &str, value: f64) -> bool {
    r.as_ref()
        .is_some_and(|r| r.flips.iter().any(|f| f.id == id && f.value == value))
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    if a.get(1).map(String::as_str) == Some(runeglass_pobengine::worker::FLAG) {
        std::process::exit(runeglass_pobengine::worker::run(std::path::Path::new(
            &a[2],
        )));
    }
    let exe = std::env::current_exe().unwrap();
    let dir = std::path::Path::new(&a[1]);
    let mut e = Engine::spawn(&exe, dir).unwrap();
    let mut wrong = 0;
    let mut check = |ok: bool, what: String| {
        println!("{} {what}", if ok { "đạt" } else { "SAI" });
        wrong += i32::from(!ok);
    };
    let build = |e: &mut Engine, gems: &[&str]| {
        e.calc_gen(
            &json!({
                "class": "Shadow", "ascendancy_id": "Shadow1", "level": 80, "defence": "Evasion", "nodes": [], "weapon": "Dagger",
                "gems": gems, "extras": [], "gear": "rare",
            })
            .to_string(),
        )
        .unwrap()
    };
    let any: Aim = serde_json::from_value(json!({"damage": "any", "style": "any"})).unwrap();
    // Phòng thử build chọn Shade Dash vì phần đó mạnh hơn, mà riêng nó thì PoB không tính chi phí. Chọn lại đòn chính.
    let bare = build(&mut e, &[ASSAULT, RAPID, AREA])
        .xml
        .unwrap()
        .replacen(r#"mainActiveSkill="2""#, r#"mainActiveSkill="1""#, 1);
    // Chi phí gấp ba, để Blood Magic uống flask đều vẫn không trả nổi.
    let xml = e
        .equip_item(&bare, &ring("200% increased Cost of Skills"), "Ring 1")
        .unwrap();
    let xml = e.equip_item(&xml, &ring(""), "Ring 2").unwrap();

    // Cùng build đó, hồi rất nhiều Life: đánh liên tục được, nên DPS lên boss là mức khi không thiếu gì.
    let rich = e
        .equip_item(&xml, &ring("Regenerate 5000 Life per second"), "Ring 2")
        .unwrap();
    let start = item_fit(&mut e, &xml, &ring(""), &any).unwrap().base;
    check(
        start.uptime < 1.0 && start.life_use.is_none(),
        format!(
            "build thử thiếu Mana ({:.2}) và chưa tốn Life",
            start.uptime
        ),
    );
    // Một notable (gắn trên dây chuyền) và một món có Blood Magic. Dây và mũ chỉ có đúng dòng đó, nên không gì khác làm số đổi.
    for (name, item, slot) in [
        ("Price of Freedom", "Rarity: RARE\nThu\nStellar Amulet\nItem Level: 80\nImplicits: 1\n{enchant}Allocates Price of Freedom\n", "Amulet"),
        ("Blood Magic", "Rarity: RARE\nThu\nFace Mask\nItem Level: 80\nImplicits: 0\nBlood Magic\n", "Helmet"),
    ] {
        // Ô đó để trống trước, để chỉ so dòng đang thử.
        let blank = item.replace("Allocates Price of Freedom", "").replace("{enchant}", "").replace("Implicits: 1", "Implicits: 0").replace("Blood Magic\n", "");
        let on = e.equip_item(&xml, &blank, slot).unwrap();
        let paid = e.equip_item(&on, item, slot).unwrap();
        // PoB ghi số vào file trước khi tính lại món vừa thay, nên tính lại XML rồi mới đọc.
        let saved = e.calc_xml(&paid).unwrap().xml.unwrap_or(paid.clone());
        let saved = e.equip_item(&saved, &ring(""), "Ring 2").unwrap();
        let (cost, supply) = (
            stat(&saved, "LifePerSecondCost"),
            stat(&saved, "LifeRegenRecovery") + stat(&saved, "LifeLeechGainRate"),
        );
        let f = item_fit(&mut e, &on, item, &any).unwrap();
        let s = f.slots.iter().find(|s| s.slot == slot).unwrap();
        let life = s.after.life_use;
        check(
            cost > 0.0 && life.is_some_and(|l| (l.cost - cost).abs() < 0.01 && (l.supply - supply).abs() < 0.01),
            format!("{name}: {life:?}, PoB ghi mất {cost:.2} và hồi {supply:.2} mỗi giây"),
        );
        check(
            life.is_some_and(|l| {
                (l.bare - (supply / cost).min(1.0)).abs() < 0.001
                    && (l.uptime - ((supply + l.flask) / cost).min(1.0)).abs() < 0.001
            }),
            format!("{name}: trả nổi {:?}", life.map(|l| (l.bare, l.uptime))),
        );
        check(
            s.call != Call::Better && s.broken.iter().any(|b| b == "life"),
            format!("{name}: {:?}, {:?}", s.call, s.broken),
        );
        // DPS lên boss bằng DPS khi dư Life nhân phần thời gian trả nổi, tính riêng từ số của PoB.
        let on_rich = e.equip_item(&rich, &blank, slot).unwrap();
        let g = item_fit(&mut e, &on_rich, item, &any).unwrap();
        let full = g.slots.iter().find(|s| s.slot == slot).unwrap();
        let (mana, l) = (full.after.uptime, life.unwrap_or_default());
        check(
            (s.after.result.boss - full.after.result.boss / mana * mana.min(l.uptime)).abs()
                < 0.001 * full.after.result.boss,
            format!(
                "{name}: DPS lên boss {:.0}, dư Life thì {:.0}",
                s.after.result.boss, full.after.result.boss
            ),
        );
        // Hồi kịp Life thì vẫn là món đáng đổi: bản sửa không cấm Blood Magic.
        check(
            !full.broken.iter().any(|b| b == "life") && full.after.result.boss > g.base.result.boss,
            format!("{name}, hồi 5000 Life mỗi giây: {:?}, {:?}", full.call, full.broken),
        );
        if slot == "Helmet" {
            check(life.is_some_and(|l| l.uptime < 1.0), "Blood Magic: uống flask đều vẫn không trả nổi".into());
            check(full.call == Call::Better, "Blood Magic khi hồi kịp Life là nâng cấp".into());
            let r: Report = serde_json::from_str(&e.report(&paid).unwrap()).unwrap();
            check(
                findings(&r).iter().any(|f| matches!(f, Finding::Life(l) if (l.cost - cost).abs() < 0.01)),
                format!("Chỗ yếu nêu Life mất khi đánh: {:?}", r.life_use),
            );
        }
    }

    // Phòng thử build: Lifetap, và phần thời gian đánh được.
    let tapped = build(&mut e, &[ASSAULT, RAPID, LIFETAP]);
    let told = tapped.assumes.as_ref().unwrap().life;
    let cost = stat(tapped.xml.as_ref().unwrap(), "LifePerSecondCost");
    check(
        cost > 0.0 && told.is_some_and(|l| (l.cost - cost).abs() < 0.01 && l.bare < 1.0),
        format!("tab Tạo build, Lifetap: {told:?}, PoB ghi {cost:.2}"),
    );

    // Flask Life: PoB coi là đang chạy khi ô được tích hoặc flask đang đeo. Câu cần nó phải nói là đổi khi không uống.
    let fire = r#"<Input name="enemyFireResist""#;
    // Hai nhẫn trơn: ở trên một nhẫn làm tăng chi phí, thay nó ra là đã mạnh hơn dù không có flask.
    let plain = e.equip_item(&xml, &ring(""), "Ring 1").unwrap();
    let tick = |name: &str| {
        plain.replacen(
            fire,
            &format!(r#"<Input name="{name}" boolean="true"/>{fire}"#),
            1,
        )
    };
    let flask = "Rarity: NORMAL\nUltimate Life Flask\nItem Level: 80\nImplicits: 0\n";
    let worn = e.equip_item(&plain, flask, "Flask 1").unwrap();
    let worn = worn.replace(r#"name="Flask 1""#, r#"active="true" name="Flask 1""#);
    let used = "60% increased Damage if you've used a Life Flask in the past 8 seconds";
    for (name, build, line, wants) in [
        (
            "ô đang uống flask Life được tích",
            tick("conditionUsingLifeFlask"),
            used,
            true,
        ),
        ("flask Life đang đeo và bật", worn.clone(), used, true),
        (
            "dòng cần một flask bất kỳ, chỉ có flask Life",
            worn,
            "60% increased Damage during any Flask Effect",
            true,
        ),
        (
            "dòng không cần flask",
            tick("conditionUsingLifeFlask"),
            "60% increased Damage",
            false,
        ),
    ] {
        let f = item_fit(&mut e, &build, &ring(line), &any).unwrap();
        let why = &f.reason;
        check(
            f.slots[f.best.unwrap()].call == Call::Better
                && flips(why, "life_flask", 0.0) == wants
                && why
                    .as_ref()
                    .is_some_and(|w| (w.trust == Trust::Assumed) == wants),
            format!(
                "{name}: {:?}, đổi ở {:?}",
                f.slots[0].call,
                why.as_ref().map(|w| &w.flips)
            ),
        );
        check(
            f.tested
                .iter()
                .any(|t| t.id == "life_flask" && t.low == 0.0),
            format!("{name}: có thử khi không uống flask Life"),
        );
    }

    // Cố vấn, build thiếu Mana: Lifetap chỉ được nằm ở Đánh đổi, và phải nêu Life mất mỗi giây.
    let r = advise(&mut e, &xml, 80, &Aim::default(), None, 120).unwrap();
    let step = r.steps.iter().any(|s| {
        matches!(&s.change, Change::Support { to, .. } | Change::SupportAdd { to, .. } if to == "Lifetap")
    });
    check(!step, "Cố vấn không khuyên Lifetap như bước thường".into());
    let mut trades = 0;
    for p in r.trades.iter().flat_map(|t| &t.picks) {
        if p.after
            .life_use
            .is_some_and(|l| l.cost > 0.0 && l.bare < 1.0)
        {
            trades += 1;
            check(
                p.broken.iter().any(|b| b == "life"),
                format!(
                    "Đánh đổi {}: {:?}, {:?}",
                    p.name, p.after.life_use, p.broken
                ),
            );
        }
    }
    println!("{trades} thứ ở Đánh đổi tốn Life");
    std::process::exit(i32::from(wrong > 0));
}
