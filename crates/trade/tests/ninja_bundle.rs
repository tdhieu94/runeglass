use runeglass_parser::{parse_item, Game};
use runeglass_trade::PriceTable;

fn bundle(name: &str) -> PriceTable {
    let path = format!("{}/tests/fixtures/{name}", env!("CARGO_MANIFEST_DIR"));
    PriceTable::from_bundle(&std::fs::read_to_string(path).unwrap()).unwrap()
}

#[test]
fn poe1_bundle_chaos_primary_with_divine() {
    let t = bundle("bundle_poe1.json");
    assert_eq!(t.primary, "chaos");
    assert_eq!(t.secondary.as_deref(), Some("divine"));

    let divine = parse_item(
        "Item Class: Stackable Currency\nRarity: Currency\nDivine Orb\n--------\nStack Size: 1/10\n",
        Game::Poe1,
    )
    .unwrap();
    let p = t.lookup(&divine).unwrap();
    assert_eq!(p.value, 830.0);
    assert!((p.secondary_value.unwrap() - 1.0).abs() < 0.01);

    let mb = parse_item(
        "Item Class: Belts\nRarity: Unique\nMageblood\nHeavy Belt\n--------\nItem Level: 84\n",
        Game::Poe1,
    )
    .unwrap();
    assert_eq!(t.lookup(&mb).unwrap().value, 2639400.0);

    // Nhiều biến thể: chọn bản có nhiều listing nhất.
    let hh = parse_item(
        "Item Class: Belts\nRarity: Unique\nFoulborn Headhunter\nLeather Belt\n",
        Game::Poe1,
    )
    .unwrap();
    assert_eq!(t.lookup(&hh).unwrap().confidence, 78.0);
}

#[test]
fn poe2_bundle_divine_primary_with_exalted() {
    let t = bundle("bundle_poe2.json");
    assert_eq!(t.primary, "divine");
    assert_eq!(t.secondary.as_deref(), Some("exalted"));
    let ex = parse_item(
        "Item Class: Stackable Currency\nRarity: Currency\nExalted Orb\n--------\nStack Size: 3/20\n",
        Game::Poe2,
    )
    .unwrap();
    let p = t.lookup(&ex).unwrap();
    assert!((p.secondary_value.unwrap() - 1.0).abs() < 0.05);
    let kt = parse_item(
        "Item Class: Rings\nRarity: Unique\nKalandra's Touch\nRing\n",
        Game::Poe2,
    )
    .unwrap();
    assert!(t.lookup(&kt).is_some());
}

#[test]
fn currency_board_sorted_with_primary_row() {
    for (file, primary) in [
        ("bundle_poe1.json", "Chaos Orb"),
        ("bundle_poe2.json", "Divine Orb"),
    ] {
        let b = bundle(file).currency_board(30);
        assert!(!b.rows.is_empty(), "{file}");
        assert!(b.rows.len() <= 31);
        let p = b.rows.iter().find(|r| r.name == primary).expect(primary);
        assert_eq!(p.value, 1.0);
        assert!(
            b.rows.windows(2).all(|w| w[0].value >= w[1].value),
            "{file}"
        );
    }
    // Giới hạn nhỏ vẫn giữ dòng primary để quy đổi.
    let b = bundle("bundle_poe1.json").currency_board(1);
    assert!(b.rows.iter().any(|r| r.name == "Chaos Orb"));
}
