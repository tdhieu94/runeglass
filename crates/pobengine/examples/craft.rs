//! Kiểm bằng Path of Building thật mục "Craft tiếp" của "Hợp build?": món đã đủ dòng Crafted thì không gợi ý essence, và số chỗ trống
//! tính cả dòng cho thêm hoặc bớt chỗ. Workflow Codex chạy file này.
//! cargo run --release -p runeglass-pobengine --example craft -- <thư mục engine>
use runeglass_buildgen::{lab, pob_request};
use runeglass_pobengine::advise::{item_fit, Aim, Craft};
use runeglass_pobengine::Engine;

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
        wrong += usize::from(!ok);
    };
    // Build có sẵn dùng dao và có jewel, để món thử nào cũng có ô mặc.
    let entry = lab::catalog()
        .builds
        .iter()
        .find(|b| b.weapon == "Dagger" && b.kit.as_ref().is_some_and(|k| !k.jewels.is_empty()))
        .expect("kho build có build dùng dao và jewel");
    let req = serde_json::to_string(&pob_request(&lab::open(entry).unwrap())).unwrap();
    let xml = e.calc_gen(&req).unwrap().xml.unwrap();
    let mut craft = |rarity: &str, base: &str, lines: &[&str]| -> Craft {
        let item = format!(
            "Item Class: X\nRarity: {rarity}\nThu\n{base}\n--------\nItem Level: 82\n--------\n{}",
            lines.join("\n")
        );
        item_fit(&mut e, &xml, &item, &Aim::default())
            .unwrap()
            .craft
            .unwrap()
    };

    // Dòng Crafted: mỗi món một dòng, trừ khi có dòng cho phép thêm.
    let dagger = "Obsidian Dagger";
    let plain = craft("Rare", dagger, &["+12 to Dexterity"]);
    check(
        plain.known && !plain.crafted && !plain.essences.is_empty(),
        format!("dao chưa có dòng Crafted: gợi ý {:?}", names(&plain)),
    );
    let made = craft("Rare", dagger, &["+12 to Dexterity (crafted)"]);
    check(
        made.known && made.crafted && made.essences.is_empty() && !made.lines.is_empty(),
        format!("dao đã có dòng Crafted: gợi ý {:?}", names(&made)),
    );
    let more = craft(
        "Rare",
        dagger,
        &[
            "Can have 1 additional Crafted Modifier (rune)",
            "--------",
            "+12 to Dexterity (crafted)",
        ],
    );
    check(
        !more.crafted && names(&more) == names(&plain),
        format!("dao có Astrid's Creativity: gợi ý {:?}", names(&more)),
    );
    let breach = craft(
        "Rare",
        "Ruby Ring",
        &["+20% to Maximum Quality (fractured)", "+12 to Dexterity"],
    );
    check(
        breach.known && breach.crafted && (breach.prefix, breach.suffix) == (2, 2),
        "dòng của Essence of the Breach chiếm chỗ Crafted dù game ghi Fractured".into(),
    );

    // Số chỗ trống.
    let jewel = "10% increased Attack Damage";
    for (what, rarity, base, lines, want) in [
        ("jewel thường", "Rare", "Emerald", vec![jewel], (1, 2)),
        (
            "jewel có +1 prefix (dòng đó là suffix)",
            "Rare",
            "Emerald",
            vec![jewel, "+1 Prefix Modifier allowed (fractured)"],
            (2, 1),
        ),
        (
            "jewel có +1 suffix (dòng đó là prefix)",
            "Rare",
            "Emerald",
            vec![jewel, "+1 Suffix Modifier allowed (crafted)"],
            (0, 3),
        ),
        (
            "Dusk Ring",
            "Rare",
            "Dusk Ring",
            vec![
                "+1 Prefix Modifier allowed (implicit)",
                "-1 Suffix Modifier allowed (implicit)",
                "--------",
                "+12 to Dexterity",
            ],
            (4, 1),
        ),
        (
            "nhẫn gắn Serle's Triumph",
            "Rare",
            "Ruby Ring",
            vec![
                "+1 Suffix Modifier allowed (rune)",
                "--------",
                "+12 to Dexterity",
            ],
            (3, 3),
        ),
        (
            "nhẫn thường",
            "Rare",
            "Ruby Ring",
            vec!["+12 to Dexterity"],
            (3, 2),
        ),
    ] {
        let c = craft(rarity, base, &lines);
        check(
            c.known && (c.prefix, c.suffix) == want,
            format!(
                "{what}: còn {} prefix, {} suffix, đúng ra {want:?}",
                c.prefix, c.suffix
            ),
        );
    }
    if wrong > 0 {
        eprintln!("{wrong} mục sai");
        std::process::exit(1);
    }
}

fn names(c: &Craft) -> Vec<&str> {
    c.essences.iter().map(|e| e.name.as_str()).collect()
}
