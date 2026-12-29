//! Kiểm bằng Path of Building thật: Inexorable Critical tính theo nhịp chí mạng của build chứ không theo mức 10 giây mặc định của PoB,
//! số giây người chơi tự nhập được giữ, và mọi viên support khác tên đều có trong danh sách thử. Workflow Codex chạy file này.
//! cargo run --release -p runeglass-pobengine --example crit -- <thư mục engine>
use runeglass_pobengine::advise::{Aim, CritRamp};
use runeglass_pobengine::Engine;
use serde_json::{json, Value};

const SPARK: &str = "Metadata/Items/Gems/SkillGemSpark";
const ASSAULT: &str = "Metadata/Items/Gem/SkillGemShadowAssault";
const PLAIN: &str = "Metadata/Items/Gems/SupportGemInevitableCritical";
const AVOWED: &str = "Metadata/Items/Gems/SupportGemInevitableCriticalTwo";

struct Shown {
    dps: f64,
    speed: f64,
    /// Tỉ lệ chí mạng mỗi đòn trúng, và tỉ lệ trúng, 0 đến 1.
    crit: f64,
    hit: f64,
    told: Option<CritRamp>,
}

fn show(e: &mut Engine, xml: &str) -> Shown {
    let c = e.character(xml, &[], &Aim::default()).unwrap();
    let s = &c.skills[0];
    Shown {
        dps: s.dps,
        speed: s.speed,
        crit: s.crit / 100.0,
        hit: s.hit / 100.0,
        told: c.assumes.crit_ramp,
    }
}

/// Người chơi tự nhập số giây chưa chí mạng trong PoB.
fn typed(xml: &str, seconds: f64) -> String {
    xml.replacen(
        "<ConfigSet id=\"1\"",
        &format!("<ConfigSet id=\"1\" title=\"x\"><Input name=\"SecondsSinceInevitableCrit\" number=\"{seconds}\"/></ConfigSet><ConfigSet id=\"9\""),
        1,
    )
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
        wrong += u32::from(!ok);
    };
    for (name, class, asc, weapon, defence, skill) in [
        (
            "Spark",
            "Sorceress",
            "Sorceress1",
            "Wand",
            "EnergyShield",
            SPARK,
        ),
        (
            "Shadow Assault",
            "Shadow",
            "Shadow1",
            "Dagger",
            "Evasion",
            ASSAULT,
        ),
    ] {
        let mut xml = |supports: &[&str]| {
            let gems = [&[skill], supports].concat();
            let req = json!({
                "class": class, "ascendancy_id": asc, "level": 80, "defence": defence, "nodes": [], "weapon": weapon,
                "gems": gems,
            });
            e.calc_gen(&req.to_string()).unwrap().xml.unwrap()
        };
        let (none, plain, avowed) = (xml(&[]), xml(&[PLAIN]), xml(&[AVOWED]));
        let none = show(&mut e, &none);
        check(
            none.told.is_none(),
            format!("{name}: không có support này thì không ghi giả định"),
        );
        for (support, xml, most) in [("viên thường", plain, 100.0), ("Avowed", avowed, 200.0)] {
            let now = show(&mut e, &xml);
            let at = |e: &mut Engine, s: f64| show(e, &typed(&xml, s));
            let (zero, full) = (at(&mut e, 0.0), at(&mut e, 9.0));
            check(
                (zero.dps / none.dps - 1.0).abs() < 1e-6 && zero.told.is_none() && full.told.is_none(),
                format!("{name}, {support}: tự nhập 0 giây thì như không gắn, và số tự nhập không phải giả định"),
            );
            let Some(told) = now.told else {
                check(false, format!("{name}, {support}: không ghi giả định"));
                continue;
            };
            // Mỗi đòn chí mạng với tỉ lệ trung bình f thì cứ 1/f đòn mới chí mạng một lần.
            let gap = 1.0 / (now.crit * now.hit * now.speed);
            check(
                (told.seconds.unwrap() / gap - 1.0).abs() < 0.02,
                format!("{name}, {support}: {:.2} giây một lần chí mạng, nhịp đánh và tỉ lệ hiện ra cho {gap:.2}", told.seconds.unwrap()),
            );
            check(
                told.inc > 0.0 && told.inc < most && told.most == most,
                format!(
                    "{name}, {support}: tăng {:.0}% trên tối đa {:.0}%",
                    told.inc, told.most
                ),
            );
            check(
                now.crit > zero.crit && now.crit < full.crit,
                format!(
                    "{name}, {support}: chí mạng {:.4}, giữa {:.4} và {:.4}",
                    now.crit, zero.crit, full.crit
                ),
            );
            check(
                now.dps != full.dps,
                format!(
                    "{name}, {support}: DPS {:.1}, không gắn {:.1}, theo mức 9 giây {:.1}",
                    now.dps, none.dps, full.dps
                ),
            );
        }
    }

    let known: Value = serde_json::from_str(&e.knowledge().unwrap()).unwrap();
    let pool = runeglass_buildgen::support_pool(100);
    for name in [
        "Phasing",
        "Inexorable Critical",
        "Avowed Inexorable Critical",
        "Brutality II",
        "Pure Brutality",
    ] {
        let id = known["supports"]
            .as_array()
            .unwrap()
            .iter()
            .find(|s| s["name"] == name)
            .unwrap();
        check(
            pool.iter().any(|p| id["id"] == p.as_str()),
            format!("{name} có trong danh sách thử"),
        );
    }
    std::process::exit(i32::from(wrong > 0));
}
