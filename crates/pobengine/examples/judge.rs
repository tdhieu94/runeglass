//! Kiểm bằng Path of Building thật: lời khuyên nào của Cố vấn cũng làm ít nhất một trong ba kết quả tăng rõ và không kết quả nào giảm
//! quá mức, dù người chơi chọn mục tiêu nào; "Hợp build?" kết luận theo đúng luật đó. Workflow Codex chạy file này.
//! cargo run --release -p runeglass-pobengine --example judge -- <thư mục engine>
use runeglass_pobengine::{
    advise::{advise, item_fit, Advice, Aim, Call, Outcome},
    Engine,
};
use serde_json::json;
use std::collections::HashSet;

/// Mức tăng nhỏ nhất gọi là rõ (gem, passive), của jewel và của món đồ; mức giảm cho phép, thang log. giả định: clear_gain, allowed_fall
/// Chép riêng ở đây để nới số trong Lua thì kiểm tra này hỏng.
const SEEN: f64 = 0.005;
const SWAP: f64 = 0.01;
const ADD: f64 = 0.02;
const JEWEL: f64 = 0.04;
const GEAR: f64 = 0.08;
const FALL: f64 = 0.01;

/// Kết quả tăng nhiều nhất và giảm nhiều nhất, từ ba số hiện ra (đòn chịu được tính cả năm hệ).
fn change(a: &Outcome, b: &Outcome) -> (f64, f64) {
    let mut all = vec![(b.boss / a.boss).ln(), (b.packs / a.packs).ln()];
    for (k, x) in &a.hits {
        all.push(match (x, b.hits[k]) {
            (Some(x), Some(y)) => (y / x).ln(),
            (None, None) => 0.0,
            (None, Some(_)) => f64::NEG_INFINITY,
            (Some(_), None) => f64::INFINITY,
        });
    }
    let up = all.iter().copied().fold(0.0, f64::max);
    (up, -all.iter().copied().fold(0.0, f64::min))
}

/// Mọi thay đổi Cố vấn khuyên làm (không tính mục Đánh đổi): tên, mức phải đạt, trước, sau.
fn advised(a: &Advice) -> Vec<(String, f64, &Outcome, &Outcome)> {
    let mut out = Vec::new();
    let mut was = &a.before.result;
    for (i, s) in a.steps.iter().enumerate() {
        out.push((format!("bước {}", i + 1), SEEN, was, &s.after.result));
        was = &s.after.result;
    }
    for g in &a.gear {
        let r = g.results.as_ref().unwrap();
        let least = if g.piece.slot.starts_with("Jewel") {
            JEWEL
        } else {
            GEAR
        };
        out.push((format!("đồ {}", g.piece.slot), least, &r.before, &r.after));
    }
    for u in &a.uniques {
        let r = u.results.as_ref().unwrap();
        out.push((format!("unique {}", u.name), GEAR, &r.before, &r.after));
    }
    for r in &a.runes {
        out.push((
            format!("rune {}", r.slot),
            ADD,
            &r.results.before,
            &r.results.after,
        ));
    }
    if let Some(i) = &a.instil {
        for p in &i.picks {
            out.push((
                format!("anoint {}", p.name),
                ADD,
                &i.base.result,
                &p.after.result,
            ));
        }
    }
    out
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
    let r = json!({
        "class": "Shadow", "ascendancy_id": "Shadow1", "level": 80, "defence": "Evasion", "nodes": [], "weapon": "Dagger",
        "gems": ["Metadata/Items/Gem/SkillGemShadowAssault", "Metadata/Items/Gems/SupportGemMartialTempoTwo"],
        "extras": ["Metadata/Items/Gems/SkillGemShroud"], "gear": "rare",
    });
    let bare = e.calc_gen(&r.to_string()).unwrap().xml.unwrap();
    // Nhẫn thật thà đang đeo: món thử bên dưới bớt máu hay kháng của nó.
    let ring = |lines: &str| {
        format!("Rarity: RARE\nThu\nIron Ring\nItem Level: 80\nImplicits: 0\n{lines}\n")
    };
    let xml = e
        .equip_item(
            &bare,
            &ring("+120 to maximum Life\n+40% to Fire Resistance"),
            "Ring 1",
        )
        .unwrap();
    let aims: Vec<Aim> = [
        json!({}),
        json!({"goal": "offence", "fight": "boss"}),
        json!({"goal": "defence", "fight": "clear"}),
    ]
    .into_iter()
    .map(|v| serde_json::from_value(v).unwrap())
    .collect();

    // "Hợp build?": từng loại kết luận, và mục tiêu không đổi được kết luận.
    for (what, lines, want, broken) in [
        (
            "thêm DPS, giữ nguyên máu và kháng",
            "+120 to maximum Life\n+40% to Fire Resistance\n40% increased Damage",
            Call::Better,
            None,
        ),
        (
            "thêm nhiều DPS nhưng mất máu",
            "+40% to Fire Resistance\n200% increased Damage",
            Call::Trade,
            None,
        ),
        (
            "thêm nhiều DPS nhưng mất kháng",
            "+120 to maximum Life\n-100% to Fire Resistance\n200% increased Damage",
            Call::Trade,
            Some("resist"),
        ),
        ("chỉ mất máu", "+40% to Fire Resistance", Call::Worse, None),
        (
            "đúng món đang đeo",
            "+120 to maximum Life\n+40% to Fire Resistance",
            Call::Same,
            None,
        ),
    ] {
        for aim in &aims {
            let f = item_fit(&mut e, &xml, &ring(lines), aim).unwrap();
            let s = f.slots.iter().find(|s| s.slot == "Ring 1").unwrap();
            let (up, down) = change(&f.base.result, &s.after.result);
            check(
                s.call == want && broken.is_none_or(|b| s.broken.iter().any(|x| x == b)),
                format!(
                    "Hợp build, {what}: {:?} {:?}, tăng {up:.3}, giảm {down:.3}",
                    s.call, s.broken
                ),
            );
        }
    }

    // Mỗi mục tiêu một Path of Building riêng, chạy cùng lúc.
    let all: Vec<Advice> = std::thread::scope(|s| {
        let runs: Vec<_> = aims
            .iter()
            .map(|aim| {
                s.spawn(|| {
                    let mut e = Engine::spawn(&exe, std::path::Path::new(&a[1])).unwrap();
                    advise(&mut e, &xml, 80, aim, None, 120).unwrap()
                })
            })
            .collect();
        runs.into_iter().map(|t| t.join().unwrap()).collect()
    });
    for (aim, r) in aims.iter().zip(&all) {
        let all = advised(r);
        println!("{aim:?}: khuyên {} thay đổi", all.len());
        check(
            !r.steps.is_empty() && !r.gear.is_empty() && !r.runes.is_empty(),
            "có đủ gem hoặc passive, đồ và rune để kiểm".into(),
        );
        let mut better = HashSet::new();
        for (what, least, before, after) in &all {
            let (up, down) = change(before, after);
            check(
                up >= least - 1e-6 && down <= FALL + 1e-6,
                format!("{what}: tăng {up:.3}, giảm {down:.3}"),
            );
            better.insert(format!("{after:?}"));
        }
        // Thứ đã khuyên làm thì không nằm ở Đánh đổi, và thứ ở Đánh đổi có đủ số trước, sau.
        for p in r.trades.iter().flat_map(|t| &t.picks) {
            if let Some(before) = &p.before {
                let (up, _) = change(&before.result, &p.after.result);
                check(
                    up >= SWAP && !better.contains(&format!("{:?}", p.after.result)),
                    format!("đánh đổi {}: tăng {up:.3}", p.name),
                );
            }
        }
    }
    std::process::exit(i32::from(wrong > 0));
}
