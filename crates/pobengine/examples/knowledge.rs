//! Công cụ dev: xuất kiến thức game từ PoB, hoặc đo mức hợp nhau quanh một build.
//! cargo run -p runeglass-pobengine --example knowledge -- <thư mục engine> [items | build.xml | req.json] [giây]
fn main() {
    let a: Vec<String> = std::env::args().collect();
    if a.get(1).map(String::as_str) == Some(runeglass_pobengine::worker::FLAG) {
        std::process::exit(runeglass_pobengine::worker::run(std::path::Path::new(
            &a[2],
        )));
    }
    let exe = std::env::current_exe().unwrap();
    let mut e = runeglass_pobengine::Engine::spawn(&exe, std::path::Path::new(&a[1])).unwrap();
    let t = std::time::Instant::now();
    let out = match a.get(2) {
        None => e.knowledge().unwrap(),
        Some(x) if x == "items" => e.items().unwrap(),
        Some(path) => {
            let text = std::fs::read_to_string(path).unwrap();
            let mut req = if text.trim_start().starts_with('{') {
                serde_json::from_str(&text).unwrap()
            } else {
                serde_json::json!({ "xml": text })
            };
            let level = req["level"].as_u64().unwrap_or(75) as u32;
            req["support_pool"] = serde_json::json!(runeglass_buildgen::support_pool(level));
            // Đặt MODE=map hoặc MODE=boss để bật các điều kiện build tạo được.
            if let Ok(mode) = std::env::var("MODE") {
                req["conditions"] = true.into();
                req["mode"] = mode.into();
            }
            req["seconds"] = a
                .get(3)
                .and_then(|s| s.parse::<f64>().ok())
                .unwrap_or(30.0)
                .into();
            e.synergy(&req.to_string()).unwrap()
        }
    };
    eprintln!("{:?}", t.elapsed());
    println!("{out}");
}
