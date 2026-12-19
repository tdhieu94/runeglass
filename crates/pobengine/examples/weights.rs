//! Công cụ dev: dòng mod cần tìm cho từng ô của một build PoB (file XML) bằng PoB đã cài.
//! cargo run -p runeglass-pobengine --example weights -- <thư mục engine> <build.xml>
fn main() {
    let a: Vec<String> = std::env::args().collect();
    if a.get(1).map(String::as_str) == Some(runeglass_pobengine::worker::FLAG) {
        std::process::exit(runeglass_pobengine::worker::run(std::path::Path::new(
            &a[2],
        )));
    }
    let xml = std::fs::read_to_string(&a[2]).unwrap();
    let exe = std::env::current_exe().unwrap();
    let mut e = runeglass_pobengine::Engine::spawn(&exe, std::path::Path::new(&a[1])).unwrap();
    let t = std::time::Instant::now();
    let json = e.slot_weights(&xml, 1.0, 0.5).unwrap();
    eprintln!("slot_weights {:?}", t.elapsed());
    let w: runeglass_buildscore::weights::Weights = serde_json::from_str(&json).unwrap();
    for s in &w.slots {
        println!(
            "{} ({:?}, {}) current {:.1}",
            s.slot, s.item, s.category, s.current
        );
        for l in runeglass_buildscore::weights::lines(s).iter().take(6) {
            println!("  {:?} {:.1} {}", l.need, l.gain, l.text);
        }
    }
    if let Some(s) = w.slots.first() {
        println!(
            "{}",
            runeglass_buildscore::weights::trade_query(s, Some(70))
        );
    }
}
