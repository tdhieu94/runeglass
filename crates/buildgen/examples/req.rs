//! In JSON gửi cho PoB chạy ngầm: `cargo run -p runeglass-buildgen --example req -- Sorceress Stormweaver Spark 90`.
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let b = runeglass_buildgen::generate(&runeglass_buildgen::Request {
        class: a[1].clone(),
        ascendancy: a[2].clone(),
        main_skill: a[3].clone(),
        level: a[4].parse().unwrap(),
        defence: None,
    })
    .unwrap();
    println!(
        "{}",
        serde_json::to_string(&runeglass_buildgen::pob_request(&b)).unwrap()
    );
}
