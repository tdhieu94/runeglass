use runeglass_parser::{parse_item, Game, ModKind, Rarity};

fn fixture(name: &str) -> String {
    let path = format!("{}/tests/fixtures/poe1/{name}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(path).expect("fixture")
}

#[test]
fn rare_helmet_with_influence_and_synthesised_base() {
    let item = parse_item(&fixture("rare_helmet.txt"), Game::Poe1).unwrap();
    assert_eq!(item.rarity, Rarity::Rare);
    assert_eq!(item.name, "Havoc Crown");
    assert_eq!(item.base_type, "Hubris Circlet");
    assert_eq!(item.item_level, Some(86));
    assert_eq!(item.quality, Some(20));
    assert_eq!(item.influences, vec!["Shaper", "Synthesised"]);
    assert_eq!(item.mods.len(), 6);
    assert_eq!(item.mods[0].kind, ModKind::Implicit);
    assert_eq!(item.mods[5].kind, ModKind::Crafted);
}

#[test]
fn gem_level_ignores_requirement_level() {
    let item = parse_item(&fixture("gem.txt"), Game::Poe1).unwrap();
    assert_eq!(item.rarity, Rarity::Gem);
    assert_eq!(item.name, "Vaal Arc");
    assert_eq!(item.gem_level, Some(20));
    assert_eq!(item.quality, Some(20));
    assert!(item.corrupted);
}

#[test]
fn normal_superior_prefix_removed() {
    let item = parse_item(&fixture("normal_superior.txt"), Game::Poe1).unwrap();
    assert_eq!(item.base_type, "Vaal Regalia");
    assert!(item.mods.is_empty());
}

#[test]
fn magic_flask_base() {
    let item = parse_item(&fixture("magic_flask.txt"), Game::Poe1).unwrap();
    assert_eq!(item.base_type, "Divine Life Flask");
    assert_eq!(item.mods.len(), 3);
}

#[test]
fn blighted_map() {
    let item = parse_item(&fixture("blighted_map.txt"), Game::Poe1).unwrap();
    assert_eq!(item.base_type, "Cursed Crypt Map");
    assert_eq!(item.mods.len(), 3);
}

#[test]
fn currency_stack() {
    let item = parse_item(&fixture("currency.txt"), Game::Poe1).unwrap();
    assert_eq!(item.rarity, Rarity::Currency);
    assert_eq!(item.base_type, "Divine Orb");
    assert_eq!(item.stack_size, Some((7, 10)));
    assert!(item.mods.is_empty());
}

#[test]
fn map_danger_mods() {
    use runeglass_parser::mapwarn::{danger_indexes, default_patterns, is_map};
    let item = parse_item(&fixture("blighted_map.txt"), Game::Poe1).unwrap();
    assert!(is_map(&item));
    // "Players have 60% less Recovery Rate…" khớp danh sách mặc định.
    assert_eq!(
        danger_indexes(&item, &default_patterns(Game::Poe1)),
        vec![1]
    );
    // Cụm từ dạng mẫu có `#`, không phân biệt hoa thường.
    let pats = vec!["MONSTERS DEAL #% EXTRA".to_string(), "  ".to_string()];
    assert_eq!(danger_indexes(&item, &pats), vec![0]);
    // Không phải map thì không cảnh báo.
    let gem = parse_item(&fixture("gem.txt"), Game::Poe1).unwrap();
    assert!(danger_indexes(&gem, &["a".to_string()]).is_empty());
}
