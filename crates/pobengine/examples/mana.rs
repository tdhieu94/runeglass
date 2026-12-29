//! Kiểm bằng Path of Building thật: mọi nơi trong app cho cùng một kết quả đủ hay thiếu Mana, và mức hồi gồm cả leech đúng như số
//! PoB tự ghi trong file build. Workflow Codex chạy file này.
//! cargo run --release -p runeglass-pobengine --example mana -- <thư mục engine> [build.xml]
use runeglass_buildscore::{findings, Finding, Report, Upkeep};
use runeglass_pobengine::{
    advise::{item_fit, Aim},
    Engine,
};
use serde_json::json;

const ASSAULT: &str = "Metadata/Items/Gem/SkillGemShadowAssault";
const RAPID: &str = "Metadata/Items/Gems/SupportGemMartialTempoTwo";
const LIFE_RING: &str = "Rarity: RARE\nThu leech\nIron Ring\nItem Level: 80\nImplicits: 0\nLeech 10% of Physical Attack Damage as Life\n";
const RING: &str = "Rarity: RARE\nThu\nIron Ring\nItem Level: 80\nImplicits: 0\n";

/// Số PoB tự ghi trong file build.
fn stat(xml: &str, name: &str) -> f64 {
    xml.split(&format!("<PlayerStat stat=\"{name}\" value=\""))
        .nth(1)
        .and_then(|s| s.split('"').next()?.parse().ok())
        .unwrap_or(0.0)
}

fn same(a: f64, b: f64) -> bool {
    (a - b).abs() < 0.001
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
    let builds = match a.get(2) {
        Some(path) => vec![std::fs::read_to_string(path).unwrap()],
        None => {
            // Dao găm có dòng leech Mana.
            let s = e
                .calc_gen(
                    &json!({
                        "class": "Shadow", "ascendancy_id": "Shadow1", "level": 80, "defence": "Evasion", "nodes": [],
                        "weapon": "Dagger", "gems": [ASSAULT, RAPID], "extras": [], "gear": "rare",
                    })
                    .to_string(),
                )
                .unwrap();
            let lab = s.assumes.unwrap().mana.unwrap();
            let xml = s.xml.unwrap();
            check(
                same(lab.cost, stat(&xml, "ManaPerSecondCost")),
                format!("tab Tạo build: {lab:?}"),
            );
            vec![xml]
        }
    };
    for xml in builds {
        let r: Report = serde_json::from_str(&e.report(&xml).unwrap()).unwrap();
        // Tính lại XML bằng PoB đang cài rồi đọc số nó tự ghi, không đọc số cũ trong file.
        let saved = e.calc_xml(&xml).unwrap().xml.unwrap_or_else(|| xml.clone());
        let (cost, regen, leech) = (
            stat(&saved, "ManaPerSecondCost"),
            stat(&saved, "ManaRegenRecovery"),
            stat(&saved, "ManaLeechGainRate"),
        );
        let m = r.mana_use;
        check(leech > 0.0, format!("build thử có leech Mana: {leech:.2}"));
        check(
            same(m.cost, cost) && same(m.supply, regen + leech),
            format!(
                "tốn {:.2}, hồi {:.2}; PoB ghi {cost:.2} và {:.2}",
                m.cost,
                m.supply,
                regen + leech
            ),
        );
        check(
            same(m.bare, (m.supply / cost).min(1.0))
                && same(m.uptime, ((m.supply + m.flask) / cost).min(1.0)),
            format!("đủ {:.3} và {:.3}", m.bare, m.uptime),
        );
        let shown = findings(&r).into_iter().find_map(|f| {
            if let Finding::Mana(x) = f {
                Some(x)
            } else {
                None
            }
        });
        check(
            shown == (m.bare < 1.0).then_some(m),
            format!("Chỗ yếu: {shown:?}"),
        );
        // Leech máu: "Chỗ yếu" đọc đúng số PoB tự ghi, không phải 0.
        let xml_life = e.equip_item(&xml, LIFE_RING, "Ring 1").unwrap();
        let r: Report = serde_json::from_str(&e.report(&xml_life).unwrap()).unwrap();
        // PoB ghi số vào file trước khi tính lại món vừa thay, nên số của build này nằm ở lần ghi kế tiếp.
        let saved = e.equip_item(&xml_life, RING, "Ring 2").unwrap();
        let leech = stat(&saved, "LifeLeechGainRate");
        check(
            leech > 0.0 && same(r.life_leech, leech),
            format!("leech Life {:.2}, PoB ghi {leech:.2}", r.life_leech),
        );
        // "Hợp build?" với một nhẫn trắng: build gốc và giả định phải ra đúng hai mức đó.
        let f = item_fit(&mut e, &xml, RING, &Aim::default()).unwrap();
        check(
            same(f.base.uptime, m.uptime) && same(f.base.uptime_bare, m.bare),
            format!(
                "Hợp build: {:.3} và {:.3}",
                f.base.uptime_bare, f.base.uptime
            ),
        );
        let short = m.bare < 1.0 || f.slots.iter().any(|s| s.after.uptime_bare < 1.0);
        let told = f.assumes.mana;
        check(
            told.is_some() == short
                && told.is_none_or(|x: Upkeep| same(x.bare, m.bare) && same(x.uptime, m.uptime)),
            format!("giả định về flask: {told:?}"),
        );
    }
    std::process::exit(i32::from(wrong > 0));
}
