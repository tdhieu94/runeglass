fn main() {
    let a: Vec<String> = std::env::args().collect();
    let t = std::time::Instant::now();
    let b = runeglass_buildgen::generate(&runeglass_buildgen::Request {
        class: a[1].clone(),
        ascendancy: a[2].clone(),
        main_skill: a[3].clone(),
        level: a[4].parse().unwrap(),
        defence: None,
    })
    .unwrap();
    eprintln!("{:?}", t.elapsed());
    println!(
        "{} {} {:?} kw={:?}",
        b.ascendancy, b.main_skill.name, b.defence, b.keywords
    );
    println!(
        "supports: {:?}",
        b.supports.iter().map(|s| &s.name).collect::<Vec<_>>()
    );
    for p in b.passives.iter().filter(|p| p.notable) {
        println!("  L{:>2} {} | {}", p.level, p.name, p.stats.join(" / "));
    }
    println!(
        "asc: {:?}",
        b.ascendancy_nodes
            .iter()
            .map(|p| &p.name)
            .collect::<Vec<_>>()
    );
}
