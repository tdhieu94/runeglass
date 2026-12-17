//! Công cụ dev: so sánh một món đồ (text Ctrl+C) với build tự tạo.
//! cargo run -p runeglass-pobengine --example compare -- <thư mục engine> <req.json> <item.txt>
fn main() {
    let a: Vec<String> = std::env::args().collect();
    if a.get(1).map(String::as_str) == Some(runeglass_pobengine::worker::FLAG) {
        std::process::exit(runeglass_pobengine::worker::run(std::path::Path::new(
            &a[2],
        )));
    }
    let req = std::fs::read_to_string(&a[2]).unwrap();
    let item = std::fs::read_to_string(&a[3]).unwrap();
    let exe = std::env::current_exe().unwrap();
    let mut e = runeglass_pobengine::Engine::spawn(&exe, std::path::Path::new(&a[1])).unwrap();
    let xml = e.calc_gen(&req).unwrap().xml.unwrap();
    let t = std::time::Instant::now();
    let c = e.compare_item(&xml, &item).unwrap();
    eprintln!("{:?}", t.elapsed());
    eprintln!("{}: dps {:.0} ehp {:.0}", c.item, c.base.dps, c.base.ehp);
    for s in &c.slots {
        eprintln!(
            "{} (đang mặc {:?}): dps {:.0} ehp {:.0} life {:.0} es {:.0} fire {:.0}",
            s.slot,
            s.equipped,
            s.stats.dps,
            s.stats.ehp,
            s.stats.life,
            s.stats.energy_shield,
            s.stats.fire
        );
    }
}
