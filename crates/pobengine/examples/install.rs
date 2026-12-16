//! Công cụ dev: tải engine PoB vào một thư mục rồi tính thử một build tự tạo (JSON).
//! cargo run -p runeglass-pobengine --example install -- <thư mục> [req.json]
//! Trên Linux cần RUNEGLASS_LUA_LIB (libluajit.so) và RUNEGLASS_LUA_CPATH (lua-utf8.so).
use std::path::PathBuf;

#[tokio::main]
async fn main() {
    let a: Vec<String> = std::env::args().collect();
    // Worker chạy chính example này với cờ --pob-worker.
    if a.get(1).map(String::as_str) == Some(runeglass_pobengine::worker::FLAG) {
        std::process::exit(runeglass_pobengine::worker::run(std::path::Path::new(
            &a[2],
        )));
    }
    let dir = PathBuf::from(&a[1]);
    let http = reqwest::Client::new();
    let t = std::time::Instant::now();
    let mut last = 0;
    let info = runeglass_pobengine::install::install(&http, &dir, |p| {
        if p.done >= last + 200 || p.done == p.total {
            last = p.done;
            eprintln!("{}/{}", p.done, p.total);
        }
    })
    .await
    .unwrap();
    eprintln!("{info:?} trong {:?}", t.elapsed());
    if let Some(req) = a.get(2) {
        let req = std::fs::read_to_string(req).unwrap();
        let exe = std::env::current_exe().unwrap();
        let t = std::time::Instant::now();
        let mut e = runeglass_pobengine::Engine::spawn(&exe, &dir).unwrap();
        eprintln!("khởi động {:?}", t.elapsed());
        let t = std::time::Instant::now();
        let mut s = e.calc_gen(&req).unwrap();
        let xml = s.xml.take().unwrap_or_default();
        eprintln!("tính {:?}: {s:?}", t.elapsed());
        let s2 = e.calc_xml(&xml).unwrap();
        eprintln!("tính lại từ XML: dps {:.0} ehp {:.0}", s2.dps, s2.ehp);
    }
}
