//! Công cụ dev: tối ưu một build tự tạo bằng PoB đã cài.
//! cargo run -p runeglass-pobengine --example optimize -- <thư mục engine> <req.json>
fn main() {
    let a: Vec<String> = std::env::args().collect();
    if a.get(1).map(String::as_str) == Some(runeglass_pobengine::worker::FLAG) {
        std::process::exit(runeglass_pobengine::worker::run(std::path::Path::new(
            &a[2],
        )));
    }
    let req = std::fs::read_to_string(&a[2]).unwrap();
    let exe = std::env::current_exe().unwrap();
    let mut e = runeglass_pobengine::Engine::spawn(&exe, std::path::Path::new(&a[1])).unwrap();
    let t = std::time::Instant::now();
    let mut o = e.optimize(&req).unwrap();
    o.before.xml = None;
    o.after.xml = None;
    eprintln!("{:?}", t.elapsed());
    for l in &o.log {
        eprintln!("{l}");
    }
    eprintln!(
        "rounds {} evals {} nodes {}",
        o.rounds,
        o.evals,
        o.nodes.len()
    );
    eprintln!("trước: dps {:.0} ehp {:.0}", o.before.dps, o.before.ehp);
    eprintln!("sau:   dps {:.0} ehp {:.0}", o.after.dps, o.after.ehp);
    eprintln!("gems {:?}", o.gems);
}
