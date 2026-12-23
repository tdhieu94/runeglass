//! Công cụ dev: affix tốt nhất ra được trên một loại đồ.
//! cargo run -p runeglass-buildmind --example affixes -- <items.json> "Amethyst Ring" [item level]
use runeglass_buildmind::items::Items;

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let i = Items::parse(&std::fs::read_to_string(&a[1]).unwrap()).unwrap();
    let base = i.base(&a[2]).expect("loại đồ");
    let level = a.get(3).map_or(82, |s| s.parse().unwrap());
    println!("{base:?}\nmỗi bên tối đa {}", base.rare_side());
    for x in i.best_affixes(base, level) {
        let note = if x.unknown.is_empty() {
            ""
        } else {
            "  (PoB không hiểu)"
        };
        println!(
            "{:?} ilvl {} {}{note}",
            x.kind,
            x.level,
            x.lines.join(" / ")
        );
    }
}
