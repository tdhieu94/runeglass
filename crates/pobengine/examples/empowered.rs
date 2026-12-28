//! Kiểm bằng Path of Building thật: dòng "if Empowered" (Unerring Power, Rakiata's Flow, Aftershock của Empowered Slam) chỉ được cộng theo
//! tỉ lệ đòn Empowered thật khi Empowered đến theo nhịp, và giữ nguyên số của PoB khi mọi đòn đều Empowered. Workflow Codex chạy file này.
//! cargo run --release -p runeglass-pobengine --example empowered -- <thư mục engine>
use runeglass_pobengine::Engine;
use serde_json::json;

const CALL: &str = "Metadata/Items/Gem/SupportGemAncestralCallTwo";
const FIST: &str = "Metadata/Items/Gems/SupportGemFistOfWarTwo";
const UNERRING: &str = "Metadata/Items/Gem/SupportGemUnerringPower";
const RAKIATA: &str = "Metadata/Items/Gem/SupportGemRakiatasFlow";
const STRIKE: &str = "Metadata/Items/Gems/SkillGemBoneshatter";
const SLAM: &str = "Metadata/Items/Gems/SkillGemRollingSlam";
/// Dòng của The Empty Roar.
const EVERY: &str = "All Attacks count as Empowered Attacks";
const AFTERSHOCK: &str = "25% Surpassing chance for Empowered Slams to cause an Aftershock";

const FIRE: &str = "Adds 300 to 300 Fire Damage";

struct Seen {
    cost: f64,
    accuracy: f64,
    speed: f64,
    dps: f64,
    /// Tên các dòng và phần đòn Empowered mà app báo cho người chơi.
    told: Option<(Vec<String>, f64)>,
}

/// Búa hai tay có thêm `lines`. `told` lấy từ lần dựng build, trước khi đổi búa.
fn see(e: &mut Engine, skill: &str, supports: &[&str], lines: &[&str]) -> Seen {
    let mut gems = vec![skill];
    gems.extend(supports);
    let built = e
        .calc_gen(
            &json!({
                "class": "Warrior", "ascendancy_id": "Warrior1", "level": 80, "defence": "Armour", "nodes": [],
                "weapon": "Two Hand Mace", "gems": gems, "extras": [], "gear": "rare",
            })
            .to_string(),
        )
        .unwrap();
    let mace = format!(
        "Rarity: RARE\nThu\nMassive Greathammer\nItem Level: 80\nImplicits: 0\n{}\n",
        lines.join("\n")
    );
    // PoB ghi chỉ số lúc nạp build, trước khi đổi đồ. Đổi hai lần thì lần sau mới ghi số của búa này.
    let mut xml = built.xml.unwrap();
    for _ in 0..2 {
        xml = e.equip_item(&xml, &mace, "Weapon 1").unwrap();
    }
    let stat = |name: &str| -> f64 {
        xml.split(&format!("<PlayerStat stat=\"{name}\" value=\""))
            .nth(1)
            .and_then(|s| s.split('"').next()?.parse().ok())
            .unwrap_or(0.0)
    };
    Seen {
        cost: stat("ManaCost"),
        accuracy: stat("MainHandAccuracy"),
        speed: stat("Speed"),
        dps: stat("TotalDPS"),
        told: built.assumes.unwrap().empowered.map(|l| (l.names, l.share)),
    }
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
    let near = |a: f64, b: f64| (a - b).abs() <= 0.002 * b.abs().max(1.0);
    // (tên, skill, viên Boost, số giây giữa hai lần Boost theo gem, support có dòng "if Empowered", dòng trên búa)
    let cases = [
        (
            "Ancestral Call II, Unerring Power",
            STRIKE,
            CALL,
            3.0,
            Some(UNERRING),
            None,
        ),
        (
            "Ancestral Call II, Rakiata's Flow",
            STRIKE,
            CALL,
            3.0,
            Some(RAKIATA),
            None,
        ),
        (
            "Fist of War II, Unerring Power",
            SLAM,
            FIST,
            4.0,
            Some(UNERRING),
            None,
        ),
        (
            "Fist of War II, Aftershock của Empowered Slam",
            SLAM,
            FIST,
            4.0,
            None,
            Some(AFTERSHOCK),
        ),
    ];
    for (name, skill, boost, every, support, line) in cases {
        let supports: Vec<&str> = [boost].into_iter().chain(support).collect();
        let lines: Vec<&str> = [FIRE].into_iter().chain(line).collect();
        let some = see(&mut e, skill, &supports, &lines);
        // Có dòng của The Empty Roar: mọi đòn đều Empowered, PoB cộng đủ.
        let all = see(&mut e, skill, &supports, &[&lines[..], &[EVERY]].concat());
        // Không có Boost: không đòn nào Empowered. Viên Boost cũng đổi cost và sát thương nên phải so với chính nó khi thiếu dòng cần đo.
        let base = see(&mut e, skill, &[boost], &[FIRE]);
        let share = (1.0 / some.speed / every).min(1.0);
        check(
            share > 0.05 && share < 0.95,
            format!("{name}: {:.0}% số đòn là Empowered", share * 100.0),
        );
        if support == Some(UNERRING) {
            check(
                all.cost < base.cost && all.accuracy > base.accuracy,
                format!(
                    "{name}, mọi đòn Empowered: cost {} còn {}, Accuracy {} lên {}",
                    base.cost, all.cost, base.accuracy, all.accuracy
                ),
            );
            check(
                near(some.cost, base.cost + share * (all.cost - base.cost)),
                format!("{name}, theo nhịp: cost {:.2}", some.cost),
            );
            check(
                near(
                    some.accuracy,
                    base.accuracy + share * (all.accuracy - base.accuracy),
                ),
                format!("{name}, theo nhịp: Accuracy {:.1}", some.accuracy),
            );
        }
        if support != Some(RAKIATA) {
            check(
                all.dps > base.dps,
                format!(
                    "{name}, mọi đòn Empowered: DPS {:.1} lên {:.1}",
                    base.dps, all.dps
                ),
            );
        }
        check(
            some.dps < all.dps
                && (support == Some(RAKIATA)
                    || near(some.dps, base.dps + share * (all.dps - base.dps))),
            format!("{name}, theo nhịp: DPS {:.1}", some.dps),
        );
        if let Some(gem) = support {
            let (names, told) = some.told.clone().unwrap_or_default();
            check(
                names.len() == 1 && told > 0.0 && told < 1.0,
                format!("{name}, báo cho người chơi: {names:?} {told:.3} ({gem})"),
            );
        }
    }
    // Không có nguồn nào làm đòn Empowered: không cộng gì, và không có gì để báo.
    let (without, with) = (
        see(&mut e, STRIKE, &[], &[FIRE]),
        see(&mut e, STRIKE, &[UNERRING], &[FIRE]),
    );
    check(
        near(with.cost, without.cost)
            && near(with.accuracy, without.accuracy)
            && with.told.is_none(),
        format!("Unerring Power, không có Empowered: cost {}", with.cost),
    );
    std::process::exit(i32::from(wrong > 0));
}
