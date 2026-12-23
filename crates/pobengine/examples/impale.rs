//! Công cụ dev: số liệu hit gốc cho vòng Impale của một build.
//! cargo run -p runeglass-pobengine --example impale -- <thư mục engine> <build.xml>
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
    let req = serde_json::json!({ "xml": xml, "ablate": true });
    println!("{}", e.impale(&req.to_string()).unwrap());
    eprintln!("{:?}", t.elapsed());
}
