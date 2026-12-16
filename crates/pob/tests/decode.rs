use runeglass_pob::{decode_xml, encode_xml, parse_code, raw_url, PobError, PobGame};

fn fixture(name: &str) -> String {
    std::fs::read_to_string(format!(
        "{}/tests/fixtures/{name}",
        env!("CARGO_MANIFEST_DIR")
    ))
    .unwrap()
}

#[test]
fn poe1_share_code_roundtrip_and_summary() {
    let xml = fixture("poe1.xml");
    let code = encode_xml(&xml);
    assert!(!code.contains('+') && !code.contains('/'));
    assert_eq!(decode_xml(&code).unwrap(), xml);
    // Mã dán vào thường bị xuống dòng hoặc thiếu padding.
    let messy = format!("  {}\n", code.trim_end_matches('='));
    let b = parse_code(&messy).unwrap();
    assert_eq!(b.game, PobGame::Poe1);
    assert_eq!(b.level, 94);
    assert_eq!(b.class_name, "Witch");
    assert_eq!(b.ascendancy.as_deref(), Some("Necromancer"));
    // SkillSet đang dùng là 2; nhóm chính là nhóm 2, gem active thứ 2.
    assert_eq!(b.skills.len(), 2);
    assert_eq!(b.main_skill.as_deref(), Some("Raise Zombie"));
    let g = &b.skills[1].gems;
    assert!(g[2].support && !g[0].support);
    assert!(!g[3].enabled);
    assert_eq!(b.skills[0].label.as_deref(), Some("Auras"));
    // Slot trống (itemId=0) bị bỏ qua.
    let items: Vec<_> = b
        .items
        .iter()
        .map(|i| {
            (
                i.slot.as_str(),
                i.rarity.as_str(),
                i.name.as_str(),
                i.base_type.as_str(),
            )
        })
        .collect();
    assert_eq!(
        items,
        vec![
            ("Body Armour", "unique", "Tabula Rasa", "Simple Robe"),
            ("Helmet", "rare", "Doom Visor", "Hubris Circlet"),
            (
                "Flask 1",
                "magic",
                "Seething Divine Life Flask of Staunching",
                "Seething Divine Life Flask of Staunching"
            ),
        ]
    );
}

#[test]
fn poe2_build() {
    let b = parse_code(&encode_xml(&fixture("poe2.xml"))).unwrap();
    assert_eq!(b.game, PobGame::Poe2);
    assert_eq!(b.main_skill.as_deref(), Some("Spark"));
    assert!(b.skills[0].gems[1].support);
    assert_eq!(b.items[0].name, "Ingenuity");
    assert_eq!(b.items[0].base_type, "Utility Belt");
}

#[test]
fn errors() {
    assert_eq!(parse_code("not base64 !!!"), Err(PobError::Base64));
    assert_eq!(parse_code("aGVsbG8"), Err(PobError::Inflate));
    assert!(matches!(
        parse_code(&encode_xml("<a>")),
        Err(PobError::Xml(_))
    ));
    assert_eq!(
        parse_code(&encode_xml("<PathOfBuilding/>")),
        Err(PobError::NoBuild)
    );
}

#[test]
fn share_links() {
    assert_eq!(
        raw_url("https://pobb.in/AbC-12_x").as_deref(),
        Some("https://pobb.in/AbC-12_x/raw")
    );
    assert_eq!(
        raw_url("https://pobb.in/AbC/raw").as_deref(),
        Some("https://pobb.in/AbC/raw")
    );
    assert_eq!(
        raw_url("https://pastebin.com/Xy12").as_deref(),
        Some("https://pastebin.com/raw/Xy12")
    );
    assert_eq!(
        raw_url("https://pastebin.com/raw/Xy12").as_deref(),
        Some("https://pastebin.com/raw/Xy12")
    );
    assert_eq!(
        raw_url("https://poe.ninja/pob/abc1").as_deref(),
        Some("https://poe.ninja/pob/raw/abc1")
    );
    assert_eq!(raw_url("https://evil.example/abc"), None);
    assert_eq!(raw_url("https://pobb.in/../x"), None);
    assert_eq!(raw_url("eNrtfQ"), None);
}
