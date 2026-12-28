//! Công cụ dev: số liệu trang nhân vật (DPS từng kỹ năng) của một build PoB (file XML).
//! cargo run -p runeglass-pobengine --example character -- <thư mục engine> <build.xml> [id node,…]
//! AIM='{"boss":"DemonClawBoss"}': tính theo kháng của boss đó.
fn main() {
    let a: Vec<String> = std::env::args().collect();
    if a.get(1).map(String::as_str) == Some(runeglass_pobengine::worker::FLAG) {
        std::process::exit(runeglass_pobengine::worker::run(std::path::Path::new(
            &a[2],
        )));
    }
    let xml = std::fs::read_to_string(&a[2]).unwrap();
    let nodes: Vec<u32> = a
        .get(3)
        .map(|s| s.split(',').filter_map(|n| n.parse().ok()).collect())
        .unwrap_or_default();
    let aim = std::env::var("AIM")
        .map(|s| serde_json::from_str(&s).unwrap())
        .unwrap_or_default();
    let exe = std::env::current_exe().unwrap();
    let mut e = runeglass_pobengine::Engine::spawn(&exe, std::path::Path::new(&a[1])).unwrap();
    let t = std::time::Instant::now();
    let c = e.character(&xml, &nodes, &aim).unwrap();
    eprintln!("character {:?}", t.elapsed());
    println!("{}", serde_json::to_string_pretty(&c).unwrap());
}
