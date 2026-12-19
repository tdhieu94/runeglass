//! Công cụ dev: chấm điểm một build PoB (file XML) bằng PoB đã cài.
//! cargo run -p runeglass-pobengine --example score -- <thư mục engine> <build.xml>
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
    let json = e.report(&xml).unwrap();
    eprintln!("report {:?}", t.elapsed());
    let r: runeglass_buildscore::Report = serde_json::from_str(&json).unwrap();
    let s = runeglass_buildscore::score(&r);
    println!("{}", serde_json::to_string_pretty(&s).unwrap());
}
