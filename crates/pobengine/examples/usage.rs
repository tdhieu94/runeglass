//! Kiểm bằng Path of Building thật: phòng thử build đo theo cùng ba kết quả và cùng luật với Cố vấn. Support thêm điều kiện dùng không được
//! tính vào số của build có sẵn, và các bản dựng được so bằng `JUDGE.pick` chứ không bằng EHP, kể cả bản phải uống flask Mana. Workflow Codex chạy file này.
//! cargo run --release -p runeglass-pobengine --example usage -- <thư mục engine>
use runeglass_buildgen::{
    lab::{catalog, Delivery, Entry, Play},
    support_pool,
};
use runeglass_pobengine::{
    advise::{item_fit, Aim},
    lab::{full, one_each, pick, remeasure, short_resist, Built},
    Engine, Stats,
};
use serde_json::json;

const ASSAULT: &str = "Metadata/Items/Gem/SkillGemShadowAssault";
const RAPID: &str = "Metadata/Items/Gems/SupportGemMartialTempoTwo";
const HIT_AND_RUN: &str = "Metadata/Items/Gem/SupportGemHitAndRun";
const RING: &str = "Rarity: RARE\nThu\nIron Ring\nItem Level: 80\nImplicits: 0\n";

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
    let measure = |e: &mut Engine, supports: &[&str]| -> Stats {
        let gems = [&[ASSAULT], supports].concat();
        let r = json!({
            "class": "Shadow", "ascendancy_id": "Shadow1", "level": 80, "defence": "Evasion", "nodes": [], "weapon": "Dagger",
            "gems": gems, "extras": [], "gear": "rare",
        });
        e.calc_gen(&r.to_string()).unwrap()
    };

    // Phòng thử: số bằng đúng khi không gắn viên đó, và app nói ra. Build của người chơi: PoB vẫn tính nó, và app nói là đang giả định.
    let plain = measure(&mut e, &[RAPID]);
    check(
        plain.assumes.as_ref().unwrap().usage.is_none(),
        "không có support nào thêm điều kiện thì không ghi gì".into(),
    );
    for (name, id) in [
        ("Hit and Run", HIT_AND_RUN),
        ("Dauntless", "Metadata/Items/Gem/SupportGemDauntless"),
        ("Cadence", "Metadata/Items/Gem/SupportGemCadence"),
        (
            "Meginord's Pride",
            "Metadata/Items/Gem/SupportGemMeginordsPride",
        ),
    ] {
        let s = measure(&mut e, &[RAPID, id]);
        let told = s.assumes.as_ref().unwrap().usage.clone();
        check(
            s.dps == plain.dps
                && told
                    .as_ref()
                    .is_some_and(|u| u.names == [name] && !u.counted),
            format!(
                "{name}, phòng thử: DPS {:.0}, không gắn {:.0}, {told:?}",
                s.dps, plain.dps
            ),
        );
        let f = item_fit(&mut e, s.xml.as_ref().unwrap(), RING, &Aim::default()).unwrap();
        let told = f.assumes.usage.clone();
        check(
            told.as_ref()
                .is_some_and(|u| u.names == [name] && u.counted),
            format!("{name}, build của người chơi: {told:?}"),
        );
    }

    // So các bản dựng: từ số đo thật, chỉ đổi đúng một thứ mỗi lần.
    let hit = plain.hit.unwrap();
    check(
        hit > 0.0 && plain.mark["boss"].is_number(),
        format!("đòn lớn nhất chịu được {hit:.0}"),
    );
    let with = |change: &dyn Fn(&mut Stats)| {
        let mut s = plain.clone();
        change(&mut s);
        s
    };
    let stronger = |s: &mut Stats, by: f64| {
        s.dps *= by;
        s.mark["boss"] = (s.mark["boss"].as_f64().unwrap() + by.ln()).into();
    };
    let tougher = |s: &mut Stats, by: f64| {
        s.hit = s.hit.map(|h| h * by);
        for k in ["hit", "Physical", "Fire", "Cold", "Lightning", "Chaos"] {
            s.mark[k] = (s.mark[k].as_f64().unwrap() + by.ln()).into();
        }
    };
    // mức app chọn: số ví dụ để kiểm luật.
    let more_ehp = with(&|s| s.ehp *= 10.0);
    let bit_more = with(&|s| stronger(s, 1.005));
    let more_dps = with(&|s| stronger(s, 1.2));
    let glass = with(&|s| {
        stronger(s, 1.2);
        tougher(s, 0.95);
    });
    let tank = with(&|s| {
        stronger(s, 0.9);
        tougher(s, 1.1);
    });
    let no_resist = with(&|s| {
        stronger(s, 10.0);
        s.mark["FireResist"] = (s.mark["FireResist"].as_f64().unwrap().min(75.0) - 20.0).into();
    });
    let no_attribute = with(&|s| {
        stronger(s, 10.0);
        s.mark["lack"] = (s.mark["lack"].as_f64().unwrap() + 5.0).into();
    });
    let immune = with(&|s| {
        stronger(s, 1.2);
        s.mark["Chaos"] = serde_json::Value::Null;
    });
    for (what, play, other, wins) in [
        (
            "EHP gấp 10, ba kết quả như cũ",
            Play::Tank,
            &more_ehp,
            false,
        ),
        ("DPS hơn 0,5%", Play::Boss, &bit_more, false),
        ("DPS hơn 20%", Play::Boss, &more_dps, true),
        ("DPS hơn 20%, trâu", Play::Tank, &more_dps, true),
        ("thêm 20% DPS, mất 5% chịu đòn", Play::Boss, &glass, true),
        (
            "thêm 10% chịu đòn, mất 10% DPS, đánh boss",
            Play::Boss,
            &tank,
            false,
        ),
        (
            "thêm 10% chịu đòn, mất 10% DPS, trâu",
            Play::Tank,
            &tank,
            true,
        ),
        (
            "DPS gấp 10 nhưng thiếu kháng",
            Play::Boss,
            &no_resist,
            false,
        ),
        (
            "DPS gấp 10 nhưng thiếu thuộc tính",
            Play::Boss,
            &no_attribute,
            false,
        ),
        ("DPS hơn 20% và miễn nhiễm Chaos", Play::Boss, &immune, true),
    ] {
        for first in [true, false] {
            let list = if first {
                [(&plain, 1.0), (other, 1.0)]
            } else {
                [(other, 1.0), (&plain, 1.0)]
            };
            // Ngang nhau thì bản đứng trước ở lại, nên chỉ xét khi bản gốc đứng trước.
            if !first && !wins && what.contains("như cũ") || !first && what.contains("0,5%") {
                continue;
            }
            let i = pick(&mut e, play, &list).unwrap();
            check(
                (i == usize::from(first)) == wins,
                format!("{what}, {play:?}: chọn bản {}", i + 1),
            );
        }
    }
    // Kho nhận build phải uống flask Mana mới đủ, nhưng gần ngang thì nhường bản không cần flask. mức app chọn: số ví dụ để kiểm luật.
    let mana = |by: f64, regen: f64, flask: f64| {
        with(&|s| {
            stronger(s, by);
            s.mark["ManaPerSecondCost"] = 40.0.into();
            s.mark["ManaLeechGainRate"] = 0.0.into();
            s.mark["ManaRegenRecovery"] = regen.into();
            s.mark["FlaskMana"] = flask.into();
        })
    };
    let free = mana(1.0, 50.0, 0.0);
    // Mức gần ngang là 20% DPS ở mọi lối chơi, dù trọng số DPS của từng lối chơi khác nhau.
    let (under, over) = (mana(1.15, 20.0, 20.0), mana(1.25, 20.0, 20.0));
    for (what, play, other, wins) in [
        (
            "cần flask Mana, mạnh gấp 3",
            Play::Boss,
            &mana(3.0, 20.0, 20.0),
            true,
        ),
        ("cần flask Mana, hơn 15% DPS", Play::Boss, &under, false),
        ("cần flask Mana, hơn 25% DPS", Play::Boss, &over, true),
        ("cần flask Mana, hơn 15% DPS", Play::Cheap, &under, false),
        ("cần flask Mana, hơn 25% DPS", Play::Cheap, &over, true),
        ("cần flask Mana, hơn 15% DPS", Play::Tank, &under, false),
        ("cần flask Mana, hơn 25% DPS", Play::Tank, &over, true),
        (
            "uống vẫn thiếu Mana, mạnh gấp 3",
            Play::Boss,
            &mana(3.0, 20.0, 10.0),
            false,
        ),
    ] {
        for first in [true, false] {
            let list = if first {
                [(&free, 1.0), (other, 1.0)]
            } else {
                [(other, 1.0), (&free, 1.0)]
            };
            let i = pick(&mut e, play, &list).unwrap();
            check(
                (i == usize::from(first)) == wins,
                format!(
                    "{what}, {play:?}, so với bản không cần flask: chọn bản {}",
                    i + 1
                ),
            );
        }
    }
    let three = [(&no_resist, 1.0), (&plain, 1.0), (&more_dps, 1.0)];
    check(
        pick(&mut e, Play::Boss, &three).unwrap() == 2,
        "ba bản: bỏ bản thiếu kháng, rồi lấy bản hơn hẳn".into(),
    );

    // Gộp kho: bản cũ còn Hit and Run, bản mới thì không. Cả hai đều phải được thay trước khi so, nên bản nào thắng thì thẻ cũng sạch.
    // Hit and Run chỉ gắn được vào đòn đánh (nguồn: crates/buildgen/data/codex/supports.json), nên lấy build đánh thường làm mẫu, không lấy phép.
    let sound = catalog().builds.iter().find(|b| {
        b.plan.is_none()
            && b.play == Play::Boss
            && matches!(
                b.style.delivery,
                Delivery::Slam | Delivery::Strike | Delivery::Melee | Delivery::Projectile
            )
            && b.gems.len() > 4
            && b.team.is_none()
            && b.mana.is_none()
    });
    let clean = sound.unwrap();
    let mut held = clean.clone();
    held.gems.retain(|g| g != HIT_AND_RUN);
    held.gems.pop();
    held.gems.push(HIT_AND_RUN.into());
    let usage = |s: &Stats| s.assumes.as_ref().unwrap().usage.clone();
    let before = full(&mut e, &held).unwrap();
    check(
        usage(&before).is_some_and(|u| !u.counted),
        format!("bản cũ: {:?}, DPS {:.0}", usage(&before), before.dps),
    );
    let old = remeasure(&mut e, &held).unwrap();
    let same_else = |x: &Entry| {
        let kept = held.gems.iter().filter(|g| *g != HIT_AND_RUN);
        kept.clone().all(|g| x.gems.contains(g))
            && x.auras == held.auras
            && x.gear.len() == held.gear.len()
    };
    check(
        !old.entry.gems.iter().any(|g| g == HIT_AND_RUN)
            && old.entry.gems.len() == held.gems.len()
            && support_pool(held.level).contains(old.entry.gems.last().unwrap())
            && same_else(&old.entry)
            && old.now.dps > before.dps,
        format!(
            "thay Hit and Run bằng {}: DPS {:.0}, các viên khác giữ nguyên",
            old.entry.gems.last().unwrap(),
            old.now.dps
        ),
    );
    // Bản mới yếu hơn rồi mạnh hơn bản cũ. mức app chọn: số ví dụ để kiểm.
    for (by, wins) in [(0.5, false), (2.0, true)] {
        let mut new: Built = old.clone();
        new.entry.ascendancy = "bản mới".into();
        stronger(&mut new.now, by);
        let one = one_each(&mut e, Play::Boss, vec![old.clone(), new]).unwrap();
        check(
            one.len() == 1
                && (one[0].entry.ascendancy == "bản mới") == wins
                && !one[0].entry.gems.iter().any(|g| g == HIT_AND_RUN)
                && usage(&one[0].now).is_none(),
            format!(
                "bản mới mạnh gấp {by}: bản {} thắng, không còn support có điều kiện",
                if wins { "mới" } else { "cũ" }
            ),
        );
    }

    // Build đang đủ Mana khi uống đều, mà viên thay hay phần hoàn thiện mới dễ làm thiếu: không được mất nó. Bản chép từ kho ngày 2/1/2027.
    let slam: Entry = serde_json::from_str(include_str!("data/held_slam.json")).unwrap();
    let after = remeasure(&mut e, &slam).unwrap();
    check(
        after.entry.barred().is_none()
            && after.entry.mana_uptime == 1.0
            && usage(&after.now).is_none()
            && !after.entry.gems.iter().any(|g| g == HIT_AND_RUN),
        format!(
            "Supercharged Slam dọn quái: bị loại {:?}, đủ Mana {:.2}, DPS {:.0}, kho ghi {:.0}, support {:?}",
            after.entry.barred(),
            after.entry.mana_uptime,
            after.now.dps,
            slam.kit.as_ref().unwrap().dps,
            &after.entry.gems[1..]
        ),
    );

    // Build còn 74% kháng Fire: gộp kho phải chọn lại rune và jewel cho đủ 75%. Bản chép từ kho ngày 2/1/2027.
    let thin: Entry = serde_json::from_str(include_str!("data/short_resist.json")).unwrap();
    let was = short_resist(&full(&mut e, &thin).unwrap());
    let after = remeasure(&mut e, &thin).unwrap();
    check(
        was > 0.0 && short_resist(&after.now) == 0.0 && after.entry.barred().is_none(),
        format!(
            "Perfect Strike thiếu {was} điểm kháng, gộp xong còn thiếu {}, DPS {:.0}, kho ghi {:.0}",
            short_resist(&after.now),
            after.now.dps,
            thin.kit.as_ref().unwrap().dps
        ),
    );
    std::process::exit(i32::from(wrong > 0));
}
