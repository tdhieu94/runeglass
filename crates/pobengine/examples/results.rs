//! Kiểm bằng Path of Building thật: ba kết quả hiện ra (DPS lên boss, đòn lớn nhất chịu được, bầy mỗi phút) là số PoB tự ghi trong file
//! build hoặc tính thẳng từ đó. Đổi hướng build chỉ đổi cách chấm, không được đổi ba số này. Workflow Codex chạy file này.
//! cargo run --release -p runeglass-pobengine --example results -- <thư mục engine>
use runeglass_buildscore::{findings, Report};
use runeglass_pobengine::{
    advise::{advise, item_fit, Advice, Aim, Outcome},
    Engine,
};
use serde_json::json;
use std::collections::HashSet;

const HITS: [&str; 5] = ["Physical", "Fire", "Cold", "Lightning", "Chaos"];
/// Nhẫn làm đổi cả ba mặt: đánh nhanh hơn, thêm máu, thêm kháng Chaos.
const RING: &str = "Rarity: RARE\nThu\nIron Ring\nItem Level: 80\nImplicits: 0\n12% increased Attack Speed\n12% increased Cast Speed\n+90 to maximum Life\n+20% to Chaos Resistance\n";
/// Nhẫn không có dòng nào.
const PLAIN: &str = "Rarity: NORMAL\nIron Ring\nItem Level: 80\nImplicits: 0\n";
/// Làm phép tốn mana tới mức uống flask đều vẫn thiếu. Dòng chỉ để kiểm, không phải affix của game.
const COSTLY: &str = "Rarity: RARE\nThu mana\nIron Ring\nItem Level: 80\nImplicits: 0\n300% increased Mana Cost of Skills\n";
/// Miễn nhiễm Chaos: PoB trả đòn lớn nhất là vô cực, sang JSON thành null. Dòng chỉ để kiểm, không phải affix của game.
const IMMUNE: &str =
    "Rarity: RARE\nThu Chaos\nIron Ring\nItem Level: 80\nImplicits: 0\nChaos Inoculation\n";
/// Bấm skill vào Stealth mất bao lâu. giả định: stealth_enter
const ENTER: f64 = 0.5;

/// Số PoB tự ghi trong file build.
fn stat(xml: &str, name: &str) -> f64 {
    xml.split(&format!("<PlayerStat stat=\"{name}\" value=\""))
        .nth(1)
        .and_then(|s| s.split('"').next()?.parse().ok())
        .unwrap_or(0.0)
}

fn same(a: f64, b: f64) -> bool {
    (a - b).abs() <= 1e-6 * a.abs().max(b.abs()).max(1.0)
}

/// Đủ số, và số thấp nhất đúng là của các hệ được nêu.
fn whole(o: &Outcome) -> bool {
    let least = o.hits.values().flatten().copied().fold(f64::MAX, f64::min);
    let named: HashSet<&str> = o.lowest.iter().map(String::as_str).collect();
    let right: HashSet<&str> = HITS
        .into_iter()
        .filter(|k| o.hits.get(*k) == Some(&Some(least)))
        .collect();
    o.boss > 0.0
        && o.boss_bare <= o.boss
        && o.packs > 0.0
        && o.ehp > 0.0
        && o.hits.len() == 5
        && o.hit == Some(least)
        && named == right
}

/// Mọi chỗ Cố vấn nêu một thay đổi: (tên, trước, sau).
fn changes(a: &Advice) -> Vec<(String, &Outcome, &Outcome)> {
    let mut out = Vec::new();
    let mut was = &a.before.result;
    for (i, s) in a.steps.iter().enumerate() {
        out.push((format!("bước {}", i + 1), was, &s.after.result));
        was = &s.after.result;
    }
    for g in &a.gear {
        let r = g.results.as_ref().expect("món đồ thiếu ba kết quả");
        out.push((format!("đồ {}", g.piece.slot), &r.before, &r.after));
    }
    for u in &a.uniques {
        let r = u.results.as_ref().expect("unique thiếu ba kết quả");
        out.push((format!("unique {}", u.name), &r.before, &r.after));
    }
    for r in a.runes_now.iter().chain(&a.runes) {
        out.push((
            format!("rune {}", r.slot),
            &r.results.before,
            &r.results.after,
        ));
    }
    if let Some(i) = &a.instil {
        for p in &i.picks {
            out.push((
                format!("anoint {}", p.name),
                &i.base.result,
                &p.after.result,
            ));
        }
    }
    if let Some(t) = &a.trades {
        for p in &t.picks {
            out.push((
                format!("đánh đổi {}", p.name),
                &p.before.as_ref().unwrap_or(&t.base).result,
                &p.after.result,
            ));
        }
        for s in &t.skills {
            out.push((
                format!("skill phụ {}", s.skill),
                &s.before.result,
                &s.after.result,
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
    // Mỗi hướng là một cách chấm khác nhau, nhiều hướng ngược hẳn với build.
    let aims: Vec<Aim> = [
        json!({}),
        json!({"goal": "offence", "damage": "Fire", "style": "dot", "fight": "clear"}),
        json!({"goal": "defence", "damage": "Chaos", "style": "crit", "fight": "boss"}),
        json!({"damage": "any", "style": "any"}),
    ]
    .into_iter()
    .map(|v| serde_json::from_value(v).unwrap())
    .collect();
    let mut stealth = String::new();
    for (what, class, asc, weapon, defence, gems, extras) in [
        (
            "Stealth",
            "Shadow",
            "Shadow1",
            "Dagger",
            "Evasion",
            &[
                "Metadata/Items/Gem/SkillGemShadowAssault",
                "Metadata/Items/Gems/SupportGemMartialTempoTwo",
            ][..],
            &["Metadata/Items/Gems/SkillGemShroud"][..],
        ),
        (
            "phép Cold",
            "Sorceress",
            "Sorceress1",
            "Staff",
            "Energy Shield",
            &["Metadata/Items/Gems/SkillGemComet"],
            &[],
        ),
        (
            "minion",
            "Witch",
            "Witch1",
            "Sceptre",
            "Energy Shield",
            &["Metadata/Items/Gems/SkillGemSkeletalSniper"],
            &[],
        ),
    ] {
        let r = json!({
            "class": class, "ascendancy_id": asc, "level": 80, "defence": defence, "nodes": [], "weapon": weapon, "gems": gems,
            "extras": extras, "gear": "rare",
        });
        let made = e.calc_gen(&r.to_string()).unwrap();
        let ambush = made.ambush.clone();
        let mut xml = made.xml.unwrap();
        // Số build app dựng ghi trong file có thể là trung bình của nhiều lần tính (Blind của Shroud chỉ có một phần thời gian), nên đeo một nhẫn để
        // PoB tính lại một lần với đúng các ô đang bật.
        let ring = match what {
            "phép Cold" => Some(COSTLY),
            "Stealth" => Some(PLAIN),
            _ => None,
        };
        if let Some(ring) = ring {
            xml = e.equip_item(&xml, ring, "Ring 2").unwrap();
        }
        // Tính lại bằng PoB đang cài rồi đọc số nó tự ghi.
        let mut saved = e.calc_xml(&xml).unwrap().xml.unwrap_or_else(|| xml.clone());
        if let Some(ring) = ring {
            // PoB ghi số vào file trước khi tính lại món vừa thay, nên đeo lại đúng nhẫn đó thì file mới có số của build này.
            saved = e.equip_item(&xml, ring, "Ring 2").unwrap();
        }
        let fits: Vec<_> = aims
            .iter()
            .map(|aim| item_fit(&mut e, &xml, RING, aim).unwrap())
            .collect();
        let (base, first) = (&fits[0].base, &fits[0].base.result);
        println!("{what}: {first:?}");
        for f in &fits {
            check(whole(&f.base.result), format!("{what}: đủ ba số"));
            check(
                f.base.result == *first,
                format!("{what}: đổi hướng build không đổi ba số"),
            );
            check(
                f.slots.len() == fits[0].slots.len()
                    && f.slots
                        .iter()
                        .zip(&fits[0].slots)
                        .all(|(x, y)| whole(&x.after.result) && x.after.result == y.after.result),
                format!("{what}: số sau khi đeo nhẫn cũng vậy"),
            );
        }
        for k in HITS {
            let pob = stat(&saved, &format!("{k}MaximumHitTaken"));
            check(
                pob > 0.0 && first.hits[k].is_some_and(|v| same(v, pob)),
                format!("{what}, đòn {k}: {:?}, PoB ghi {pob}", first.hits[k]),
            );
        }
        check(
            same(first.ehp, stat(&saved, "TotalEHP")),
            format!("{what}: EHP {:.0}", first.ehp),
        );
        // DPS cả vòng, cộng đòn Ambush theo nhịp, rồi trừ lúc thiếu Mana: tính lại từ số PoB ghi và số nhịp của đòn Ambush.
        let steady = if base.cycle > 0.0 {
            base.cycle
        } else {
            base.stats.dps
        };
        let full = ambush.as_ref().map_or(steady, |m| {
            let busy = ENTER + 1.0 / stat(&saved, "Speed");
            steady + (base.ambush - steady * busy).max(0.0) / m.every
        });
        check(
            ambush.is_some() == (what == "Stealth"),
            format!("{what}: đòn Ambush"),
        );
        check(
            same(first.boss, full * base.uptime) && same(first.boss_bare, full * base.uptime_bare),
            format!(
                "{what}: DPS lên boss {:.1} và {:.1}, tính lại {:.1} và {:.1}",
                first.boss,
                first.boss_bare,
                full * base.uptime,
                full * base.uptime_bare
            ),
        );
        check(
            first.minions.is_some() == (what == "minion"),
            format!("{what}: DPS của cả đội đệ, có số đệ"),
        );
        if what == "phép Cold" {
            check(
                base.uptime_bare < base.uptime && base.uptime < 1.0,
                format!("build thử thiếu Mana cả khi uống flask: {:.2}", base.uptime),
            );
        }
        if what == "Stealth" {
            stealth = xml;
        }
    }

    // "Chỗ yếu" vẫn đọc được khi miễn nhiễm một hệ, và chỉ nêu số chứ không gọi đòn hay kháng Chaos là yếu.
    let xml = e.equip_item(&stealth, IMMUNE, "Ring 1").unwrap();
    let hits = item_fit(&mut e, &xml, RING, &aims[0])
        .unwrap()
        .base
        .result
        .hits;
    check(
        hits["Chaos"].is_none() && hits["Physical"].is_some(),
        format!("miễn nhiễm Chaos: {hits:?}"),
    );
    for (what, xml) in [("miễn nhiễm Chaos", &xml), ("Stealth", &stealth)] {
        let read = serde_json::from_str::<Report>(&e.report(xml).unwrap());
        let kinds = read.map(|r| {
            findings(&r)
                .iter()
                .map(|f| serde_json::to_value(f).unwrap()["kind"].clone())
                .collect::<Vec<_>>()
        });
        check(
            kinds
                .as_ref()
                .is_ok_and(|k| !k.iter().any(|x| x == "weak_hit" || x == "chaos")),
            format!("{what}, chỗ yếu: {kinds:?}"),
        );
    }

    let r = advise(&mut e, &stealth, 80, &aims[1], None, 120).unwrap();
    let all = changes(&r);
    println!("Cố vấn nêu {} thay đổi", all.len());
    check(
        !r.steps.is_empty() && !r.gear.is_empty() && !r.runes.is_empty() && r.trades.is_some(),
        "lời khuyên có đủ các phần để kiểm".into(),
    );
    for (what, before, after) in &all {
        check(
            whole(before) && whole(after) && before != after,
            format!(
                "{what}: {:.0} → {:.0}, {:?} {:?} → {:?} {:?}, {:.1} → {:.1}",
                before.boss,
                after.boss,
                before.lowest,
                before.hit,
                after.lowest,
                after.hit,
                before.packs,
                after.packs
            ),
        );
    }
    // Đồ thay dần từng món: món sau bắt đầu từ chỗ món trước để lại.
    check(
        r.gear.windows(2).all(|w| {
            let end = |i: usize| w[i].results.as_ref().unwrap();
            w[1].piece.slot.starts_with("Jewel") || end(0).after == end(1).before
        }),
        "món sau nối tiếp món trước".into(),
    );
    std::process::exit(i32::from(wrong > 0));
}
