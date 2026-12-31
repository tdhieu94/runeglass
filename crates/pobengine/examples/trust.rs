//! Kiểm bằng Path of Building thật: mức tin của câu khuyên nói đúng số nào làm nó đổi. Mỗi điều app ghi được kiểm lại bằng cách khác: tự
//! nhập kháng của boss hay số Purple Flame vào build rồi hỏi lại, và so với DPS khi không uống flask. Workflow Codex chạy file này.
//! cargo run --release -p runeglass-pobengine --example trust -- <thư mục engine>
use runeglass_buildgen::codex;
use runeglass_pobengine::{
    advise::{advise, item_fit, Advice, Aim, Call, Change, ItemFit, Outcome},
    reason::{Basis, Flip, Reason, Trust},
    Engine,
};
use serde_json::json;

const ASSAULT: &str = "Metadata/Items/Gem/SkillGemShadowAssault";
const RAPID: &str = "Metadata/Items/Gems/SupportGemMartialTempoTwo";
const AREA: &str = "Metadata/Items/Gems/SupportGemConcentratedEffect";
const CRESCENDO: &str = "Metadata/Items/Gems/SupportGemCrescendoTwo";
const SHROUD: &str = "Metadata/Items/Gems/SkillGemShroud";
const BREACH: &str = "Metadata/Items/Gem/SkillGemAscendancyIntoTheBreach";
/// Mức giảm cho phép, thang log. Chép riêng ở đây để nới số trong Lua thì kiểm tra này hỏng. giả định: allowed_fall
const FALL: f64 = 0.01;

/// Kết luận ở ô nhẫn 1, và app có ghi là nó đổi khi giả định `id` ở mức `value` không.
fn better(f: &ItemFit) -> bool {
    f.slots[f.best.unwrap()].call == Call::Better
}
/// Dòng chưa tính của thứ mới mà chưa ai đọc được: không biết có lợi hay có hại.
fn unread(r: &Reason) -> bool {
    r.missing.iter().any(|l| codex::unread(l))
}
fn flips(r: &Reason, id: &str, value: f64) -> bool {
    r.flips.iter().any(|f| f.id == id && f.value == value)
}

/// Mức tin phải đúng với các ghi chú đi kèm.
fn honest(r: &Reason) -> bool {
    match r.trust {
        Trust::Measured => {
            r.basis == Basis::Measured
                && r.flips.is_empty()
                && r.rests.is_empty()
                && r.lost.is_empty()
                && r.drawbacks.is_empty()
                && !unread(r)
        }
        Trust::Assumed => !r.flips.is_empty() || !r.rests.is_empty(),
        // Dòng chưa đọc được có thể nằm ở chỗ khác của thẻ (`unmeasured`).
        Trust::Unsure => {
            r.basis != Basis::Measured || !r.lost.is_empty() || !r.drawbacks.is_empty() || unread(r)
        }
    }
}

/// Mọi câu khuyên trong một lượt Cố vấn, kèm lý do.
fn all(a: &Advice) -> Vec<(String, &Option<Reason>)> {
    let mut out: Vec<(String, &Option<Reason>)> = Vec::new();
    out.extend(
        a.steps
            .iter()
            .map(|s| (format!("{:?}", s.change), &s.reason)),
    );
    out.extend(
        a.gear
            .iter()
            .map(|g| (format!("đồ {}", g.piece.slot), &g.reason)),
    );
    out.extend(
        a.uniques
            .iter()
            .map(|u| (format!("unique {}", u.name), &u.reason)),
    );
    out.extend(
        a.runes
            .iter()
            .chain(&a.runes_now)
            .map(|r| (format!("rune {}", r.slot), &r.reason)),
    );
    if let Some(i) = &a.instil {
        out.extend(
            i.picks
                .iter()
                .map(|p| (format!("anoint {}", p.name), &p.reason)),
        );
    }
    if let Some(f) = &a.flasks {
        out.extend(
            f.picks
                .iter()
                .map(|p| (format!("flask {}", p.item.piece.slot), &p.item.reason)),
        );
    }
    if let Some(t) = &a.trades {
        out.extend(
            t.picks
                .iter()
                .map(|p| (format!("đánh đổi {}", p.name), &p.reason)),
        );
        out.extend(
            t.skills
                .iter()
                .map(|s| (format!("skill phụ {}", s.to), &s.reason)),
        );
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
    let bare = e
        .calc_gen(
            &json!({
                "class": "Shadow", "ascendancy_id": "Shadow1", "level": 80, "defence": "Evasion", "nodes": [], "weapon": "Dagger",
                "gems": [ASSAULT, RAPID, AREA, CRESCENDO], "extras": [SHROUD, BREACH], "gear": "rare",
            })
            .to_string(),
        )
        .unwrap()
        .xml
        .unwrap();
    // Nhẫn đang đeo; món thử bên dưới có đúng hai dòng đó và thêm một dòng sát thương.
    let ring = |line: &str| {
        format!("Rarity: RARE\nThu\nIron Ring\nItem Level: 80\nImplicits: 0\n+120 to maximum Life\n+40% to Fire Resistance\n{line}\n")
    };
    let xml = e.equip_item(&bare, &ring(""), "Ring 1").unwrap();
    let aim = Aim::default();

    // Cố vấn chạy ở một Path of Building riêng, cùng lúc với phần "Hợp build?" bên dưới.
    let r = std::thread::scope(|s| {
        let advice = s.spawn(|| {
            let mut e = Engine::spawn(&exe, std::path::Path::new(&a[1])).unwrap();
            advise(&mut e, &xml, 80, &aim, None, 120).unwrap()
        });

        // "Hợp build?": app nói món này đổi kết luận ở mức nào của giả định thì tự nhập đúng mức đó vào build phải thấy đúng như vậy.
        let resist = |n: u32| {
            ["Fire", "Cold", "Lightning"]
                .iter()
                .fold(xml.clone(), |x, el| {
                    x.replace(
                        &format!(r#"<Input name="enemy{el}Resist" number="11"/>"#),
                        &format!(r#"<Input name="enemy{el}Resist" number="{n}"/>"#),
                    )
                })
        };
        let fire = r#"<Input name="enemyFireResist""#;
        let flames = xml.replacen(
            fire,
            &format!(r#"<Input name="purpleFlameStacks" number="0"/>{fire}"#),
            1,
        );
        let ends = [
            ("boss_resist", 0.0, resist(0)),
            ("boss_resist", 30.0, resist(30)),
            ("flames_full", 0.0, flames),
        ];
        check(
            ends.iter().all(|x| x.2 != xml),
            "đổi được kháng của boss và số Purple Flame trong build thử".into(),
        );
        // Hệ và kiểu để "Không ưu tiên": hướng tự nhận đọc từ build, nên tự nhập số khác thì hướng cũng có thể khác.
        let any: Aim = serde_json::from_value(json!({"damage": "any", "style": "any"})).unwrap();
        let mut seen = vec![0; ends.len()];
        // Các mức quanh ngưỡng "đáng đổi" của món đồ.
        let rings = [(4, 8), (4, 9), (5, 9), (5, 10), (12, 24)];
        for (low, high) in rings {
            let line = format!("Adds {low} to {high} Fire damage to Attacks");
            let f = item_fit(&mut e, &xml, &ring(&line), &any).unwrap();
            let why = f.reason.as_ref().unwrap();
            check(
                honest(why),
                format!("{line}: {:?}, {:?}", f.slots[0].call, why.trust),
            );
            for (i, (id, value, changed)) in ends.iter().enumerate() {
                let real = item_fit(&mut e, changed, &ring(&line), &any).unwrap();
                let slot = &f.slots[f.best.unwrap()].slot;
                let same_slot = real.slots.iter().find(|s| &s.slot == slot).unwrap();
                let turns = (same_slot.call == Call::Better) != better(&f);
                seen[i] += u32::from(turns);
                check(
                    turns == flips(why, id, *value),
                    format!(
                        "{line}: {id} = {value} {}",
                        if turns {
                            "đổi kết luận"
                        } else {
                            "không đổi kết luận"
                        }
                    ),
                );
            }
        }
        check(
            seen.iter().all(|n| *n > 0),
            format!("mức nào cũng có món đổi kết luận: {seen:?}"),
        );
        // Tự nhập đủ ba hệ thì kháng của boss không còn là giả định.
        let f = item_fit(&mut e, &resist(30), &ring("+50 to maximum Life"), &aim).unwrap();
        check(
            !f.tested.iter().any(|t| t.id == "boss_resist")
                && f.tested.iter().any(|t| t.id == "mana_flask"),
            "tự nhập đủ kháng của boss thì không thử kháng nữa".into(),
        );
        // Mana đỡ đòn thay Life: PoB coi Mana luôn đầy. Build thiếu Mana khi không uống flask phải nêu flask, build dư Mana thì không.
        let shield = "40% of Damage is taken from Mana before Life";
        let rich = e
            .equip_item(
                &xml,
                &ring("Regenerate 500 Mana per second\n+400 to maximum Mana"),
                "Ring 2",
            )
            .unwrap();
        let poor = e
            .equip_item(&xml, &ring("+400 to maximum Mana"), "Ring 2")
            .unwrap();
        let used = r#"<Input name="conditionUsedManaFlaskInPast8Sec" boolean="true"/>"#;
        let drinks = rich.replacen(fire, &format!("{used}{fire}"), 1);
        let after_flask = format!("{shield} if you've used a Mana Flask in the past 8 seconds");
        // Người chơi tự tích "đang uống flask mana" trong PoB: mức thử không có flask cũng phải bỏ ô đó.
        let drinking = rich.replacen(
            fire,
            &format!(r#"<Input name="conditionUsingManaFlask" boolean="true"/>{fire}"#),
            1,
        );
        let in_flask = format!("{shield} during effect of any Mana Flask");
        // Uống flask đều mà vẫn thiếu Mana thì Mana không còn để đỡ: thêm nữa cũng không phải là nâng cấp, và app nói đúng lý do đó.
        let on = e.equip_item(&poor, &ring(""), "Ring 1").unwrap();
        let f = item_fit(&mut e, &on, &ring(shield), &any).unwrap();
        let (slot, base) = (&f.slots[0], &f.base.result);
        let dry = slot.after.result.hit_dry;
        check(
            slot.slot == "Ring 1"
                && slot.call == Call::Trade
                && slot.broken.iter().any(|b| b == "mana_dry"),
            format!(
                "thiếu Mana cả khi uống flask: \"{shield}\" là {:?}, {:?}",
                slot.call, slot.broken
            ),
        );
        // Số khi Mana cạn đúng bằng số khi không có dòng đó, và số chính vẫn như Path of Building.
        check(
            dry.zip(base.hit).is_some_and(|(x, y)| (x - y).abs() < 1.0)
                && slot.after.result.hit > base.hit,
            format!(
                "đòn lớn nhất {:?}, khi Mana cạn {dry:?}, không có dòng đó {:?}",
                slot.after.result.hit, base.hit
            ),
        );
        check(
            f.assumes.mana.is_some_and(|m| m.uptime < 1.0),
            format!("build thử thiếu Mana: {:?}", f.assumes.mana),
        );
        // Chỉ thiếu khi không uống flask.
        let flask = e
            .equip_item(
                &xml,
                &ring("Regenerate 30 Mana per second\n+400 to maximum Mana"),
                "Ring 2",
            )
            .unwrap();
        for (name, build, line, wants, full) in [
            ("đủ Mana nhờ flask", &flask, shield, true, true),
            ("dư Mana", &rich, shield, false, false),
            (
                "dư Mana, dòng cần vừa uống flask",
                &drinks,
                &after_flask,
                true,
                true,
            ),
            (
                "dư Mana, dòng cần đang uống flask",
                &drinking,
                &in_flask,
                true,
                true,
            ),
        ] {
            let on = e.equip_item(build, &ring(""), "Ring 1").unwrap();
            let f = item_fit(&mut e, &on, &ring(line), &any).unwrap();
            // Ô nhẫn 2 đang đeo nhẫn Mana, nên ô đáng đổi phải là ô 1.
            let slot = &f.slots[f.best.unwrap()];
            let why = f.reason.as_ref().unwrap();
            check(
                slot.slot == "Ring 1" && better(&f) && honest(why),
                format!("{name}: \"{line}\" đáng đổi ở {}", slot.slot),
            );
            check(
                flips(why, "mana_flask", 0.0) == wants
                    && why.rests.iter().any(|r| r == "mana_full") == full
                    && (why.trust == Trust::Assumed) == wants,
                format!(
                    "{name}: {:?}, đổi ở {:?}, dựa vào {:?}",
                    why.trust, why.flips, why.rests
                ),
            );
        }
        // Mana cạn thì build chỉ chịu được đúng bằng khi không có dòng đó: đo bằng cách bỏ hẳn dòng, không qua phần tính lại của app.
        let worn = e.equip_item(&poor, &ring(shield), "Ring 1").unwrap();
        let f = item_fit(&mut e, &worn, &ring("+50 to maximum Life"), &any).unwrap();
        let without = item_fit(&mut e, &poor, &ring("+50 to maximum Life"), &any).unwrap();
        let told = f.assumes.mana_full.as_ref();
        check(
            told.is_some_and(|m| {
                (m.hit - f.base.result.hit.unwrap()).abs() < 1.0
                    && (m.dry - without.base.result.hit.unwrap()).abs() < 1.0
                    && m.dry < 0.95 * m.hit
            }),
            format!(
                "Mana cạn: {told:?}, không có dòng đó thì {:?}",
                without.base.result.hit
            ),
        );
        check(
            without.assumes.mana_full.is_none(),
            "không có Mana đỡ đòn thì không ghi giả định đó".into(),
        );
        advice.join().unwrap()
    });

    let list = all(&r);
    for (what, why) in &list {
        check(
            why.as_ref().is_some_and(honest),
            format!("{what}: {:?}", why.as_ref().map(|w| w.trust)),
        );
    }
    let ids: Vec<&str> = r.tested.iter().map(|t| t.id.as_str()).collect();
    check(
        [
            "mana_flask",
            "shades",
            "pack_walk",
            "flames_full",
            "boss_resist",
        ]
        .iter()
        .all(|id| ids.contains(id)),
        format!("đã thử {ids:?}"),
    );
    // Ca của PR 129: khi Life mất chưa được tính, Lifetap từng hơn Efficiency II ở mức không uống flask Mana. Nay Lifetap đổi thiếu Mana lấy mất
    // Life, nên ở mức nào cũng không được chọn như bước thường.
    let efficiency = r
        .steps
        .iter()
        .find(|s| matches!(&s.change, Change::Support { to, .. } | Change::SupportAdd { to, .. } if to == "Efficiency II"))
        .and_then(|s| s.reason.as_ref());
    let lifetap =
        |f: &Flip| f.id == "mana_flask" && f.value == 0.0 && f.other.as_deref() == Some("Lifetap");
    check(
        efficiency.is_some_and(|w| !w.flips.iter().any(lifetap)),
        format!(
            "Efficiency II không thua Lifetap: {:?}",
            efficiency.map(|w| &w.flips)
        ),
    );
    // Bước nào làm DPS khi không uống flask giảm quá mức cho phép thì phải ghi là dựa vào Mana từ flask.
    let bare = |a: &Outcome, b: &Outcome| (b.boss_bare / a.boss_bare).ln();
    let mut was = &r.before.result;
    for s in &r.steps {
        let fall = -bare(was, &s.after.result);
        if fall > FALL {
            check(
                s.reason
                    .as_ref()
                    .is_some_and(|w| flips(w, "mana_flask", 0.0)),
                format!("{:?}: không uống flask thì mất {fall:.3}", s.change),
            );
        }
        was = &s.after.result;
    }
    // Đổi support và cộng passive phải nêu được dòng nào tạo ra thay đổi.
    for s in &r.steps {
        if matches!(
            s.change,
            Change::Support { .. } | Change::SupportAdd { .. } | Change::Passive { .. }
        ) {
            let w = s.reason.as_ref().unwrap();
            check(
                !w.lines.is_empty() || !w.missing.is_empty(),
                format!("{:?}: có nêu dòng", s.change),
            );
        }
    }
    std::process::exit(i32::from(wrong > 0));
}
