use runeglass_parser::{parse_item, pseudo_stats, Game, ModKind, ParseError, Rarity};

fn fixture(name: &str) -> String {
    let path = format!("{}/tests/fixtures/poe2/{name}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(path).expect("fixture")
}

#[test]
fn rare_ring() {
    let item = parse_item(&fixture("rare_ring.txt"), Game::Poe2).unwrap();
    assert_eq!(item.rarity, Rarity::Rare);
    assert_eq!(item.item_class, "Rings");
    assert_eq!(item.name, "Rapture Band");
    assert_eq!(item.base_type, "Amethyst Ring");
    assert_eq!(item.item_level, Some(81));
    assert_eq!(item.mods.len(), 5);
    assert_eq!(item.mods[0].kind, ModKind::Implicit);
    assert_eq!(item.mods[4].template, "+# to maximum Life");

    let pseudo = pseudo_stats(&item);
    let ele = pseudo
        .iter()
        .find(|p| p.id == "pseudo_total_elemental_resistance")
        .unwrap();
    assert_eq!(ele.value, 91.0);
    let all = pseudo
        .iter()
        .find(|p| p.id == "pseudo_total_resistance")
        .unwrap();
    assert_eq!(all.value, 102.0);
}

#[test]
fn unique_ring_skips_flavour_text() {
    let item = parse_item(&fixture("unique_ring.txt"), Game::Poe2).unwrap();
    assert_eq!(item.rarity, Rarity::Unique);
    assert_eq!(item.name, "Kalandra's Touch");
    assert!(item.mirrored);
    // "Reflects your other Ring" không có số nên bị coi là chữ mô tả ở giai đoạn 0.
    assert!(item.mods.iter().all(|m| !m.text.contains("Mirror, mirror")));
}

#[test]
fn currency_stack() {
    let item = parse_item(&fixture("currency.txt"), Game::Poe2).unwrap();
    assert_eq!(item.rarity, Rarity::Currency);
    assert_eq!(item.name, "Exalted Orb");
    assert_eq!(item.base_type, "Exalted Orb");
    assert_eq!(item.stack_size, Some((7, 20)));
    assert!(item.mods.is_empty());
}

#[test]
fn corrupted_amulet_with_all_res() {
    let item = parse_item(&fixture("corrupted_amulet.txt"), Game::Poe2).unwrap();
    assert!(item.corrupted);
    assert_eq!(item.quality, Some(20));
    assert_eq!(item.item_level, Some(82));
    let ele = pseudo_stats(&item)
        .into_iter()
        .find(|p| p.id == "pseudo_total_elemental_resistance")
        .unwrap();
    assert_eq!(ele.value, 75.0);
}

#[test]
fn magic_item_with_windows_line_endings() {
    let item = parse_item(&fixture("magic_crlf.txt"), Game::Poe2).unwrap();
    assert_eq!(item.rarity, Rarity::Magic);
    assert_eq!(item.name, "Sapphire Ring of the Whelpling");
    assert_eq!(item.mods.len(), 2);
}

#[test]
fn rejects_random_text() {
    assert_eq!(
        parse_item("hello world", Game::Poe2),
        Err(ParseError::NotAnItem)
    );
}

#[test]
fn magic_item_base_from_data_pack() {
    let text = "Item Class: Rings\nRarity: Magic\nGlowing Iron Ring of the Whale\n--------\nItem Level: 40\n--------\n+12 to maximum Life\n";
    let item = runeglass_parser::parse_item(text, runeglass_parser::Game::Poe2).unwrap();
    assert_eq!(item.name, "Glowing Iron Ring of the Whale");
    assert_eq!(item.base_type, "Iron Ring");
}

#[test]
fn waystone_danger_mods() {
    use runeglass_parser::mapwarn::{danger_indexes, default_patterns, is_map};
    let item = parse_item(&fixture("waystone.txt"), Game::Poe2).unwrap();
    assert!(is_map(&item));
    assert_eq!(item.mods.len(), 3);
    assert_eq!(
        danger_indexes(&item, &default_patterns(Game::Poe2)),
        vec![1]
    );
}

#[test]
fn rare_ring_advanced_matches_plain() {
    use runeglass_parser::AffixKind;
    let adv = parse_item(&fixture("rare_ring_advanced.txt"), Game::Poe2).unwrap();
    let plain = parse_item(&fixture("rare_ring.txt"), Game::Poe2).unwrap();
    assert_eq!(adv.mods.len(), plain.mods.len());
    for (a, p) in adv.mods.iter().zip(&plain.mods) {
        assert_eq!(a.text, p.text);
        assert_eq!(a.template, p.template);
        assert_eq!(a.values, p.values);
        assert_eq!(a.kind, p.kind);
    }
    assert_eq!(
        adv.mods[0].affix.as_ref().unwrap().kind,
        AffixKind::Implicit
    );
    let life = &adv.mods[4];
    let affix = life.affix.as_ref().unwrap();
    assert_eq!((affix.kind, affix.tier), (AffixKind::Prefix, Some(7)));
    assert_eq!(affix.name, "Virile");
    assert_eq!(life.ranges, vec![[60.0, 69.0]]);
    assert_eq!(adv.mods[1].affix.as_ref().unwrap().kind, AffixKind::Suffix);
    assert_eq!(pseudo_stats(&adv), pseudo_stats(&plain));
}
