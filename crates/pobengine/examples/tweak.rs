//! Công cụ dev: gợi ý chỉnh passive/support cho build XML.
//! cargo run -p runeglass-pobengine --example tweak -- <thư mục engine> <build.xml> [weight] [level]
fn main() {
    let a: Vec<String> = std::env::args().collect();
    if a.get(1).map(String::as_str) == Some(runeglass_pobengine::worker::FLAG) {
        std::process::exit(runeglass_pobengine::worker::run(std::path::Path::new(
            &a[2],
        )));
    }
    let xml = std::fs::read_to_string(&a[2]).unwrap();
    let weight: f64 = a.get(3).and_then(|s| s.parse().ok()).unwrap_or(0.5);
    let level: u32 = a.get(4).and_then(|s| s.parse().ok()).unwrap_or(70);
    let pool = runeglass_buildgen::support_pool(level);
    let req = serde_json::json!({ "xml": xml, "weight": weight, "seconds": 20, "support_pool": pool, "max_steps": 8 });
    let exe = std::env::current_exe().unwrap();
    let mut e = runeglass_pobengine::Engine::spawn(&exe, std::path::Path::new(&a[1])).unwrap();
    let t = std::time::Instant::now();
    let out = e.suggest_build(&req.to_string()).unwrap();
    eprintln!("{:?}", t.elapsed());
    let mut v: serde_json::Value = serde_json::from_str(&out).unwrap();
    if let Some(x) = v.get("xml").and_then(|x| x.as_str()) {
        let b = runeglass_pob::parse_xml(x).unwrap();
        let code = runeglass_pob::encode_xml(x);
        eprintln!(
            "xml mới: {} món, mã PoB {} ký tự",
            b.items.len(),
            code.len()
        );
        // Tính lại XML mới: phải ra đúng chỉ số cuối cùng.
        let again = e.calc_xml(x).unwrap();
        eprintln!("tính lại: dps {:.0} ehp {:.0}", again.dps, again.ehp);
    }
    v.as_object_mut().unwrap().remove("xml");
    println!("{}", serde_json::to_string_pretty(&v).unwrap());
}
