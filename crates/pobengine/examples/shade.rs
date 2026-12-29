//! Kiểm bằng Path of Building thật: Shade không lặp lại đòn khi support thêm điều kiện dùng, đường chắc chắn vào Stealth được chọn
//! trước Shadowstep, và app không thử Dauntless trên skill có hồi chiêu. Workflow Codex chạy file này.
//! cargo run --release -p runeglass-pobengine --example shade -- <thư mục engine>
use runeglass_pobengine::{
    advise::{item_fit, Aim, Shades},
    Engine, Stats,
};
use serde_json::{json, Value};

const ASSAULT: &str = "Metadata/Items/Gem/SkillGemShadowAssault";
const SHROUD: &str = "Metadata/Items/Gems/SkillGemShroud";
const SHADOWSTEP: &str = "Metadata/Items/Gem/SkillGemShadowstep";
const RAPID: &str = "Metadata/Items/Gems/SupportGemMartialTempoTwo";
const DAUNTLESS: &str = "Metadata/Items/Gem/SupportGemDauntless";

fn request(main: &str, supports: &[&str], extras: &[&str]) -> Value {
    let gems = [&[main], supports].concat();
    json!({
        "class": "Shadow", "ascendancy_id": "Shadow1", "level": 80, "defence": "Evasion", "nodes": [], "weapon": "Dagger",
        "gems": gems, "extras": extras,
    })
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
    let measure = |e: &mut Engine, supports: &[&str], extras: &[&str]| -> Stats {
        let mut r = request(ASSAULT, supports, extras);
        r["gear"] = "rare".into();
        e.calc_gen(&r.to_string()).unwrap()
    };
    let mut wrong = Vec::new();
    let mut check = |ok: bool, what: String| {
        println!("{} {what}", if ok { "đạt" } else { "SAI" });
        if !ok {
            wrong.push(what);
        }
    };

    // Không support nào thêm điều kiện: một Shade lặp lại đòn.
    let s = measure(&mut e, &[RAPID], &[SHROUD]);
    let (ambush, assumes) = (s.ambush.unwrap(), s.assumes.unwrap());
    let shades = assumes.shades.unwrap();
    check(
        ambush.shades == 1 && shades.counted == 1 && shades.blocked.is_none(),
        format!("Rapid Attacks: {} Shade", ambush.shades),
    );
    check(
        ambush.skill == "Shroud" && assumes.stealth.is_none(),
        format!("vào Stealth bằng {}", ambush.skill),
    );

    // Mọi support gắn được vào đòn cận chiến mà thêm điều kiện dùng, kể cả điều kiện Glory. Đo như build của người chơi: phòng thử build
    // tháo các viên này ra khi đo (`usage.rs` kiểm), còn file build nó ghi thì vẫn có chúng.
    let ring = "Rarity: RARE\nThu\nIron Ring\nItem Level: 80\nImplicits: 0\n";
    let worn = |e: &mut Engine, support: &str| -> (f64, Shades) {
        let xml = measure(e, &[support], &[SHROUD]).xml.unwrap();
        let f = item_fit(e, &xml, ring, &Aim::default()).unwrap();
        (f.base.ambush, f.assumes.shades.unwrap())
    };
    let (_, free) = worn(&mut e, RAPID);
    check(
        free.counted == 1 && free.blocked.is_none(),
        format!(
            "Rapid Attacks, build của người chơi: {} Shade",
            free.counted
        ),
    );
    let mut seen = 0;
    let known: Value = serde_json::from_str(&e.knowledge().unwrap()).unwrap();
    for x in known["supports"].as_array().unwrap() {
        let adds = x["adds"].as_array().into_iter().flatten();
        if !adds
            .into_iter()
            .any(|t| t == "HasUsageCondition" || t == "CanGainGlory")
        {
            continue;
        }
        let name = x["name"].as_str().unwrap();
        // Echoing Cry chỉ gắn được vào Warcry, nên ở đây không có tác dụng gì.
        if name == "Echoing Cry" {
            continue;
        }
        let (hit, shades) = worn(&mut e, x["id"].as_str().unwrap());
        seen += 1;
        check(
            hit > 0.0 && shades.counted == 0 && shades.blocked.as_deref() == Some(name),
            format!(
                "{name}: {} Shade, chặn bởi {:?}",
                shades.counted, shades.blocked
            ),
        );
    }
    check(
        seen >= 11,
        format!("đã thử {seen} support thêm điều kiện dùng"),
    );

    // Shadowstep hồi nhanh hơn Shroud, nhưng chưa chắc đưa vào Stealth.
    for both in [[SHROUD, SHADOWSTEP], [SHADOWSTEP, SHROUD]] {
        let s = measure(&mut e, &[RAPID], &both);
        let skill = s.ambush.unwrap().skill;
        check(
            skill == "Shroud" && s.assumes.unwrap().stealth.is_none(),
            format!("có cả Shroud và Shadowstep: chọn {skill}"),
        );
    }
    let s = measure(&mut e, &[RAPID], &[SHADOWSTEP]);
    let told = s.assumes.unwrap().stealth.map(|s| s.skill);
    check(
        told.as_deref() == Some("Shadowstep"),
        format!("chỉ có Shadowstep: giả định {told:?}"),
    );

    // Dauntless: thử trên skill không hồi chiêu, không thử trên skill có hồi chiêu.
    for (main, cooldown) in [(ASSAULT, false), (SHROUD, true)] {
        let xml = e
            .calc_gen(&request(main, &[], &[]).to_string())
            .unwrap()
            .xml
            .unwrap();
        let req = json!({ "xml": xml, "seconds": 10, "top": 5, "level": 80, "support_pool": [DAUNTLESS, RAPID] });
        let r: Value = serde_json::from_str(&e.synergy(&req.to_string()).unwrap()).unwrap();
        let tried = |id: &str| {
            r["singles"]
                .as_array()
                .unwrap()
                .iter()
                .any(|x| x["id"] == id)
        };
        check(
            tried(RAPID) && tried(DAUNTLESS) != cooldown,
            format!(
                "Dauntless trên skill {} hồi chiêu: {}",
                if cooldown { "có" } else { "không" },
                if tried(DAUNTLESS) {
                    "có thử"
                } else {
                    "không thử"
                }
            ),
        );
    }
    std::process::exit(i32::from(!wrong.is_empty()));
}
