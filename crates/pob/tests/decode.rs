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

#[test]
fn poe2_build_planner_export() {
    use runeglass_pob::planner::{export, file_name, PlannerError};
    let b = runeglass_pob::parse_xml(&fixture("poe2.xml")).unwrap();
    assert_eq!(b.specs.len(), 2);
    assert_eq!(b.active_spec, 1);
    let spec = &b.specs[1];
    assert_eq!(spec.title.as_deref(), Some("Endgame"));
    assert_eq!(spec.weapon_sets.get(&7246), Some(&1));
    assert_eq!(
        spec.notes.get(&2857).map(String::as_str),
        Some("Lấy trước act 3")
    );

    let e = export(&b, b.active_spec, "Spark Stormweaver").unwrap();
    // Hash 1 không có trong cây; 70000 là node cluster jewel nên bị bỏ qua, không tính là thiếu.
    assert_eq!(e.missing_nodes, 1);
    let json = serde_json::to_value(&e.build).unwrap();
    assert_eq!(json["ascendancy"], "Sorceress1");
    assert_eq!(
        json["passives"],
        serde_json::json!([
            "lightning14",
            {"id": "AscendancySorceress1Notable5", "additional_text": "Lấy trước act 3"},
            {"id": "AscendancySorceress1Small2", "weapon_set": 1}
        ])
    );
    assert_eq!(
        json["skills"],
        serde_json::json!([{
            "id": "Metadata/Items/Gems/SkillGemSpark",
            "additional_text": "Level 19, 20% Quality",
            "support_skills": ["Metadata/Items/Gem/SupportGemLightningInfusion"]
        }])
    );
    assert_eq!(
        json["inventory_slots"],
        serde_json::json!([{
            "inventory_id": "Belt1", "slot_x": 0, "unique_name": "Ingenuity",
            "additional_text": "Ingenuity\nUtility Belt"
        }])
    );
    assert_eq!(e.missing_gems, 0);

    // Định dạng PoB cũ: không có ascendancyInternalId, tra theo tên ascendancy của build.
    let old = export(&b, 0, "x").unwrap();
    assert_eq!(old.build.ascendancy.as_deref(), Some("Sorceress1"));
    assert_eq!(old.build.passives.len(), 1);

    let p1 = runeglass_pob::parse_xml(&fixture("poe1.xml")).unwrap();
    assert_eq!(export(&p1, 0, "x").unwrap_err(), PlannerError::NotPoe2);
    assert_eq!(file_name("Spark Stormweaver"), "Spark Stormweaver.build");
}
