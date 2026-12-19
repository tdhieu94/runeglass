//! Công cụ dev: "Hợp build?" cho một món đồ (text Ctrl+C) với build XML, rồi thử "Đã mặc".
//! cargo run -p runeglass-pobengine --example fit -- <thư mục engine> <build.xml> <item.txt>
use runeglass_buildscore::{fit, Report};

#[derive(serde::Deserialize)]
struct Slot {
    slot: String,
    equipped: Option<String>,
    stats: Report,
}
#[derive(serde::Deserialize)]
struct Raw {
    item: String,
    base: Report,
    slots: Vec<Slot>,
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    if a.get(1).map(String::as_str) == Some(runeglass_pobengine::worker::FLAG) {
        std::process::exit(runeglass_pobengine::worker::run(std::path::Path::new(
            &a[2],
        )));
    }
    let xml = std::fs::read_to_string(&a[2]).unwrap();
    let item = std::fs::read_to_string(&a[3]).unwrap();
    let exe = std::env::current_exe().unwrap();
    let mut e = runeglass_pobengine::Engine::spawn(&exe, std::path::Path::new(&a[1])).unwrap();
    let t = std::time::Instant::now();
    let raw: Raw = serde_json::from_str(&e.compare_item_raw(&xml, &item).unwrap()).unwrap();
    eprintln!("{:?} {}", t.elapsed(), raw.item);
    let mut best: Option<(f64, String)> = None;
    for s in &raw.slots {
        let f = fit::fit(&raw.base, &s.stats, 1.0);
        eprintln!(
            "{} (đang mặc {:?}): {:?} delta {:.1} dps {:+.1}% ehp {:+.1}% {:?}",
            s.slot, s.equipped, f.verdict, f.delta, f.dps_pct, f.ehp_pct, f.warnings
        );
        if best.as_ref().is_none_or(|b| f.delta > b.0) {
            best = Some((f.delta, s.slot.clone()));
        }
    }
    if let Some((_, slot)) = best {
        let new_xml = e.equip_item(&xml, &item, &slot).unwrap();
        let b = runeglass_pob::parse_xml(&new_xml).unwrap();
        eprintln!(
            "đã mặc vào {slot}: {} ký tự XML, {} món",
            new_xml.len(),
            b.items.len()
        );
        let again: Raw =
            serde_json::from_str(&e.compare_item_raw(&new_xml, &item).unwrap()).unwrap();
        for s in &again.slots {
            eprintln!("  sau khi mặc, {}: đang mặc {:?}", s.slot, s.equipped);
        }
    }
}
