//! Kiểm bằng Path of Building thật: Mana và Life mỗi giây từ flask đang đeo đúng bằng số tính tay từ chữ trên món đồ, không đeo flask thì
//! bằng 0, và câu nào app ghi là chỉ đúng ở trận ngắn hay trận dài thì thật sự đổi ở độ dài đó. Workflow Codex chạy file này.
//! cargo run --release -p runeglass-pobengine --example flask -- <thư mục engine>
use runeglass_buildscore::{Report, Upkeep};
use runeglass_pobengine::{
    advise::{item_fit, Aim, Call, ItemFit},
    Engine,
};
use serde_json::json;

const ASSAULT: &str = "Metadata/Items/Gem/SkillGemShadowAssault";
const RAPID: &str = "Metadata/Items/Gems/SupportGemMartialTempoTwo";
const AMBROSIA: &str = "Metadata/Items/Gem/SupportGemAmbrosiaTwo";
/// Độ dài trận app dùng, và hai mức thử lại. Chép riêng ở đây để đổi số trong Lua thì kiểm tra này hỏng. giả định: fight_length
const FIGHT: f64 = 120.0;
const SHORT: f64 = 45.0;
const LONG: f64 = 180.0;
/// Số trên flask chưa có dòng nào. nguồn: codex/bases.json (Ultimate Mana Flask, Transcendent Life Flask)
const MANA: f64 = 310.0;
const LIFE: f64 = 840.0;
/// 75 charge, tốn 10 mỗi lần. nguồn: codex/bases.json
const USES: f64 = 7.0;

fn magic(base: &str, lines: &str) -> String {
    format!("Rarity: MAGIC\n{base}\nItem Level: 80\nImplicits: 0\n{lines}\n")
}
fn ring(lines: &str) -> String {
    format!("Rarity: RARE\nThu\nIron Ring\nItem Level: 80\nImplicits: 0\n{lines}\n")
}
/// Flask Mana hồi thêm `more` phần trăm mỗi lần.
fn mana_flask(more: f64) -> String {
    magic(
        "Ultimate Mana Flask",
        &format!("{more:.0}% increased Amount Recovered"),
    )
}

/// Bỏ trống một ô đồ trong file build.
fn empty(xml: &str, slot: &str) -> String {
    let mut out: Vec<String> = Vec::new();
    for line in xml.lines() {
        let gone = line.contains("<Slot ") && line.contains(&format!(r#"name="{slot}""#));
        if !gone {
            out.push(line.into());
        }
    }
    out.join("\n")
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 0.01
}
fn better(f: &ItemFit) -> bool {
    f.slots[f.best.unwrap()].call == Call::Better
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
        wrong += i32::from(!ok);
    };
    // Riêng Shade Dash thì PoB không tính chi phí, nên luôn chọn đòn chính.
    let build = |e: &mut Engine, gems: &[&str]| {
        e.calc_gen(
            &json!({
                "class": "Shadow", "ascendancy_id": "Shadow1", "level": 80, "defence": "Evasion", "nodes": [], "weapon": "Dagger",
                "gems": gems, "extras": [], "gear": "rare",
            })
            .to_string(),
        )
        .unwrap()
        .xml
        .unwrap()
        .replacen(r#"mainActiveSkill="2""#, r#"mainActiveSkill="1""#, 1)
    };
    let read = |e: &mut Engine, xml: &str| -> Report {
        serde_json::from_str(&e.report(xml).unwrap()).unwrap()
    };
    let as_hand = |u: &Upkeep, each: f64, uses: f64| {
        near(u.each, each)
            && near(u.uses, uses)
            && near(u.fight, FIGHT)
            && near(u.flask, each * uses / FIGHT)
            && near(u.uptime, ((u.supply + u.flask) / u.cost).min(1.0))
            && near(u.bare, (u.supply / u.cost).min(1.0))
    };

    let bare = build(&mut e, &[ASSAULT, RAPID]);
    let mut xml = bare;
    for (item, slot) in [
        // Tốn khoảng 80 Mana mỗi giây: thiếu ở trận 120 giây, đủ ở trận 45 giây.
        (
            ring("20% increased Cost of Skills").replace("Iron Ring", "Lapis Amulet"),
            "Amulet",
        ),
        (ring(""), "Ring 1"),
        (ring(""), "Ring 2"),
        (
            magic("Transcendent Life Flask", "57% increased Amount Recovered"),
            "Flask 1",
        ),
        (mana_flask(67.0), "Flask 2"),
    ] {
        xml = e.equip_item(&xml, &item, slot).unwrap();
    }
    let belt = |e: &mut Engine, line: &str| {
        e.equip_item(
            &xml,
            &format!("Rarity: RARE\nThu\nRawhide Belt\nItem Level: 80\nImplicits: 0\n{line}\n"),
            "Belt",
        )
        .unwrap()
    };

    // Mana: số trên flask, rồi thắt lưng.
    let plain = belt(&mut e, "");
    let m = read(&mut e, &plain).mana_use;
    check(
        as_hand(&m, MANA * 1.67, USES),
        format!("flask Mana +67%: {m:?}"),
    );
    let faster = belt(&mut e, "33% increased Flask Mana Recovery rate");
    let m = read(&mut e, &faster).mana_use;
    check(
        as_hand(&m, MANA * 1.67, USES),
        format!("thắt lưng hồi nhanh hơn, không nhiều hơn: {:.2}", m.flask),
    );
    let bigger = belt(&mut e, "35% increased Mana Recovery from Flasks");
    let m = read(&mut e, &bigger).mana_use;
    check(
        as_hand(&m, MANA * 1.67 * 1.35, USES),
        format!("thắt lưng hồi thêm 35%: {:.2}", m.flask),
    );
    let filling = belt(&mut e, "Flasks gain 0.25 charges per Second");
    let m = read(&mut e, &filling).mana_use;
    check(
        as_hand(&m, MANA * 1.67, 10.0),
        format!("thêm 30 charge trong trận: {} lần", m.uses),
    );

    // Không đeo flask nào.
    let none = empty(&empty(&plain, "Flask 1"), "Flask 2");
    let m = read(&mut e, &none).mana_use;
    check(
        m.cost > 0.0 && m.flask == 0.0 && m.uses == 0.0 && m.uptime == m.bare,
        format!("không có flask Mana: {m:?}"),
    );
    let only_life = read(&mut e, &empty(&plain, "Flask 2")).mana_use;
    check(
        only_life.flask == 0.0,
        "chỉ có flask Life thì không có Mana từ flask".into(),
    );

    // Life: cùng cách tính, khi skill tốn Life.
    let blood = e
        .equip_item(&plain, &ring("Skills cost Life instead of Mana"), "Ring 1")
        .unwrap();
    let l = read(&mut e, &blood).life_use;
    check(
        l.cost > 0.0 && as_hand(&l, LIFE * 1.57, USES),
        format!("flask Life +57%: {l:?}"),
    );
    let l = read(&mut e, &empty(&blood, "Flask 1")).life_use;
    check(
        l.cost > 0.0 && l.flask == 0.0 && l.uptime == l.bare,
        format!("không có flask Life: {l:?}"),
    );

    // Skill tự tiêu charge của flask Mana thì không còn để uống.
    let eats = build(&mut e, &[ASSAULT, RAPID, AMBROSIA]);
    let eats = e.equip_item(&eats, &mana_flask(67.0), "Flask 2").unwrap();
    let m = read(&mut e, &eats).mana_use;
    check(
        m.cost > 0.0 && m.flask == 0.0,
        format!("Ambrosia tiêu charge flask Mana: {m:?}"),
    );

    // Độ dài trận. Số lần uống không đổi (charge chặn), nên trận 45 giây cho đúng bằng flask hồi gấp 120/45 lần ở trận 120 giây: đeo flask
    // như vậy rồi hỏi lại phải ra đúng điều app ghi.
    let any: Aim = serde_json::from_value(json!({"damage": "any", "style": "any"})).unwrap();
    let mut turned = [0, 0];
    for more in [20, 60] {
        let line = format!("{more}% increased Mana Regeneration Rate");
        let f = item_fit(&mut e, &plain, &ring(&line), &any).unwrap();
        let why = f.reason.as_ref().unwrap();
        for (i, seconds) in [SHORT, LONG].into_iter().enumerate() {
            let more = 167.0 * FIGHT / seconds - 100.0;
            let other = e.equip_item(&plain, &mana_flask(more), "Flask 2").unwrap();
            let real = item_fit(&mut e, &other, &ring(&line), &any).unwrap();
            let slot = &f.slots[f.best.unwrap()].slot;
            let there = real.slots.iter().find(|s| &s.slot == slot).unwrap();
            let turns = (there.call == Call::Better) != better(&f);
            turned[i] += i32::from(turns);
            let told = why
                .flips
                .iter()
                .any(|x| x.id == "fight_length" && x.value == seconds);
            check(
                turns == told,
                format!(
                    "{line}: {:?} ở trận {FIGHT} giây, {:?} ở trận {seconds} giây, app ghi đổi: {told}",
                    f.slots[f.best.unwrap()].call, there.call
                ),
            );
        }
    }
    check(
        turned[0] > 0 && turned[1] > 0,
        format!("có món chỉ hợp ở trận ngắn hay trận dài: {turned:?}"),
    );
    std::process::exit(i32::from(wrong > 0));
}
