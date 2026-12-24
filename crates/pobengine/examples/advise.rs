//! Công cụ dev: cố vấn cho một build XML.
//! cargo run --release -p runeglass-pobengine --example advise -- <thư mục engine> <build.xml> [weight] [hệ|auto|any] [crit|dot|auto|any] [dọn quái 0..1]
fn main() {
    let a: Vec<String> = std::env::args().collect();
    if a.get(1).map(String::as_str) == Some(runeglass_pobengine::worker::FLAG) {
        std::process::exit(runeglass_pobengine::worker::run(std::path::Path::new(
            &a[2],
        )));
    }
    let xml = std::fs::read_to_string(&a[2]).unwrap();
    let weight = a.get(3).and_then(|s| s.parse().ok()).unwrap_or(0.5);
    let mut aim = runeglass_pobengine::advise::Aim::default();
    if let Some(v) = a.get(4) {
        aim.damage = v.clone();
    }
    if let Some(v) = a.get(5) {
        aim.style = v.clone();
    }
    if let Some(v) = a.get(6) {
        aim.clear = v.parse().unwrap();
    }
    let level = runeglass_pob::parse_xml(&xml).unwrap().level;
    let exe = std::env::current_exe().unwrap();
    let mut e = runeglass_pobengine::Engine::spawn(&exe, std::path::Path::new(&a[1])).unwrap();
    let t = std::time::Instant::now();
    let r = runeglass_pobengine::advise::advise(&mut e, &xml, level, weight, &aim, 15).unwrap();
    eprintln!("{:?}", t.elapsed());
    // Tính lại hai bản đã lưu: phải ra đúng chỉ số đã báo.
    for (name, x, want) in [
        ("sau phần miễn phí", r.xml.as_ref(), &r.after_free),
        ("sau tất cả", Some(&r.xml_full), &r.after),
    ] {
        if let Some(x) = x {
            let s = e.calc_xml(x).unwrap();
            eprintln!(
                "{name}: báo EHP {:.0} máu {:.0}, tính lại DPS {:.0} EHP {:.0} máu {:.0}",
                want.stats.ehp, want.stats.life, s.dps, s.ehp, s.life
            );
        }
    }
    let mut v = serde_json::to_value(&r).unwrap();
    if let Ok(path) = std::env::var("SAVE") {
        std::fs::write(path, &r.xml_full).unwrap();
    }
    for k in ["xml", "xml_full"] {
        v.as_object_mut().unwrap().remove(k);
    }
    println!("{}", serde_json::to_string_pretty(&v).unwrap());
}
