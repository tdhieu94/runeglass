//! Kiểm bằng Path of Building thật: lời khuyên nào của Cố vấn cũng làm ít nhất một trong ba kết quả tăng rõ và không kết quả nào giảm
//! quá mức, dù người chơi chọn mục tiêu nào; "Hợp build?" kết luận theo đúng luật đó. Workflow Codex chạy file này.
//! cargo run --release -p runeglass-pobengine --example judge -- <thư mục engine>
use runeglass_pobengine::{
    advise::{advise, item_fit, Advice, Aim, Call, Change, Outcome, PartKind},
    Engine,
};
use serde_json::json;
use std::collections::HashSet;

/// Mức tăng nhỏ nhất gọi là rõ (gem, đổi passive), của jewel và của món đồ; mức giảm cho phép, thang log. giả định: clear_gain, allowed_fall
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

/// Bước chỉ cộng điểm passive còn dư, không bỏ node nào: số điểm đã cộng.
fn spent(c: &Change) -> usize {
    match c {
        Change::Passive { add, remove } if remove.is_empty() => add.len(),
        _ => 0,
    }
}

/// Điểm dư không cộng thì phí, nên bước cộng nó chỉ cần có ích ở một mặt nào đó, kể cả né, chặn, EHP.
fn useful(a: &Outcome, b: &Outcome) -> bool {
    change(a, b).0 > 0.0 || b.evade > a.evade || b.block > a.block || b.ehp > a.ehp
}

/// Mọi thay đổi Cố vấn khuyên làm (không tính mục Đánh đổi): tên, mức phải đạt, trước, sau.
fn advised(a: &Advice) -> Vec<(String, f64, &Outcome, &Outcome)> {
    let mut out = Vec::new();
    let mut was = &a.before.result;
    for (i, s) in a.steps.iter().enumerate() {
        let least = if spent(&s.change) > 0 { 0.0 } else { SEEN };
        out.push((format!("bước {}", i + 1), least, was, &s.after.result));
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

/// Chữ trên gem có nói skill không dùng được, hoặc cần gom đủ Combo, Glory mới dùng được không. nguồn: codex/supports.json, `lines`
fn limits_use(lines: &serde_json::Value) -> bool {
    lines.as_array().into_iter().flatten().any(|l| {
        let l = l.as_str().unwrap().to_lowercase();
        l.contains("cannot be used un")
            || l.contains("become usable after")
            || l.contains("are unusable for")
            || l.contains("expend all combo on use")
            || (l.starts_with("supported skills require ")
                && l.ends_with(" to use")
                && !l.contains("less"))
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
    // Support chỉ cho dùng skill khi đủ điều kiện: PoB tính như đánh liên tục. Đọc từ chữ trên gem, không đọc luật trong Lua.
    let known: serde_json::Value =
        serde_json::from_str(include_str!("../../buildgen/data/codex/supports.json")).unwrap();
    let limited: Vec<&str> = known
        .as_array()
        .unwrap()
        .iter()
        .filter(|x| limits_use(&x["lines"]))
        .map(|x| x["name"].as_str().unwrap())
        .collect();
    check(
        limited.len() >= 13,
        format!("có điều kiện dùng: {limited:?}"),
    );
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
    let mut asked = 0;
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
                up >= least - 1e-6 && down <= FALL + 1e-6 && useful(before, after),
                format!("{what}: tăng {up:.3}, giảm {down:.3}"),
            );
            better.insert(format!("{after:?}"));
        }
        // Build này chưa cộng node nào. Điểm còn dư phải được cộng cả khi ba kết quả không tăng rõ, chỉ EHP, né hay hệ khác tăng.
        let mut was = &r.before.result;
        let (mut points, mut small) = (0, 0);
        for s in &r.steps {
            let n = spent(&s.change);
            points += n;
            if n > 0 && change(was, &s.after.result).0 < SEEN {
                small += n;
            }
            was = &s.after.result;
        }
        check(
            small > 0 && points <= r.unspent as usize,
            format!(
                "cộng {points} trong {} điểm passive còn dư, {small} điểm không làm ba kết quả tăng rõ",
                r.unspent
            ),
        );
        // Ô mà món rare tốt nhất được mặt này mất mặt kia thì phải nêu ở Đánh đổi. Mỗi ô nêu một lần, và mặt tăng đủ mức của loại đồ đó.
        let rares: Vec<_> = r
            .trades
            .iter()
            .flat_map(|t| &t.picks)
            .filter(|p| matches!(p.kind, PartKind::Rare))
            .collect();
        for p in &rares {
            let slot = p.slot.as_deref().unwrap();
            let least = if slot.starts_with("Jewel") {
                JEWEL
            } else {
                GEAR
            };
            let (up, _) = change(&p.before.as_ref().unwrap().result, &p.after.result);
            check(
                up >= least - 1e-6 && rares.iter().filter(|x| x.slot == p.slot).count() == 1,
                format!("đánh đổi ô {slot}: tăng {up:.3}"),
            );
        }
        // Support có điều kiện dùng: không bao giờ là một bước, chỉ nằm ở Đánh đổi và phải ghi rõ điều kiện.
        for s in &r.steps {
            if let Change::Support { to, .. } | Change::SupportAdd { to, .. } = &s.change {
                check(
                    !limited.contains(&to.as_str()),
                    format!("bước thường {to}: không có điều kiện dùng"),
                );
            }
        }
        for p in r.trades.iter().flat_map(|t| &t.picks) {
            if matches!(p.kind, PartKind::Support) {
                let has = limited.contains(&p.name.as_str());
                asked += u32::from(has);
                check(
                    has == p.broken.iter().any(|b| b == "usage"),
                    format!("đánh đổi {}: {:?}", p.name, p.broken),
                );
            }
        }
        for s in r.trades.iter().flat_map(|t| &t.skills) {
            check(
                !limited.contains(&s.to.as_str()),
                format!("skill phụ {}: không có điều kiện dùng", s.to),
            );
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
    check(
        asked > 0,
        format!("{asked} support có điều kiện dùng nằm ở Đánh đổi"),
    );
    std::process::exit(i32::from(wrong > 0));
}
