//! Công cụ dev: "Hợp build?" có khớp với cố vấn không. Lấy từng món cố vấn đề nghị cho build XML, đưa lại như một món
//! người chơi vừa bấm Ctrl+D. Món đầu phải ra đúng mức tăng cố vấn đã báo. Các món sau được so khi đã mặc món trước,
//! mà mức giữ hướng tính lại theo build mới, nên con số có thể hơi khác nhưng vẫn phải là đáng đổi.
//! cargo run --release -p runeglass-pobengine --example fit -- <thư mục engine> <build.xml> [item.txt]
use runeglass_pobengine::advise::{advise, item_fit, Aim};

fn main() {
    let a: Vec<String> = std::env::args().collect();
    if a.get(1).map(String::as_str) == Some(runeglass_pobengine::worker::FLAG) {
        std::process::exit(runeglass_pobengine::worker::run(std::path::Path::new(
            &a[2],
        )));
    }
    let xml = std::fs::read_to_string(&a[2]).unwrap();
    let aim: Aim = std::env::var("AIM")
        .map(|s| serde_json::from_str(&s).unwrap())
        .unwrap_or_default();
    let exe = std::env::current_exe().unwrap();
    let mut e = runeglass_pobengine::Engine::spawn(&exe, std::path::Path::new(&a[1])).unwrap();
    if let Some(path) = a.get(3) {
        let item = std::fs::read_to_string(path).unwrap();
        let t = std::time::Instant::now();
        let f = item_fit(&mut e, &xml, &item, &aim).unwrap();
        eprintln!("{:?}", t.elapsed());
        println!("{}", serde_json::to_string_pretty(&f).unwrap());
        return;
    }
    let level = runeglass_pob::parse_xml(&xml).unwrap().level;
    let r = advise(&mut e, &xml, level, &aim, None, 15).unwrap();
    // Món đầu tiên cố vấn đo trên build sau các bước không cần mua đồ; các món sau đo khi đã thay món trước.
    let mut now = r.xml.clone().unwrap_or(xml);
    let mut off = 0;
    for (i, g) in r.gear.iter().enumerate() {
        let text = format!(
            "Rarity: RARE\nThu\n{}\nItem Level: {level}\nImplicits: {}\n{}",
            g.piece.base,
            g.piece.implicit.len(),
            [g.piece.implicit.clone(), g.piece.mods.clone()]
                .concat()
                .join("\n")
        );
        let t = std::time::Instant::now();
        let f = item_fit(&mut e, &now, &text, &aim).unwrap();
        let s = f.slots.iter().find(|s| s.slot == g.piece.slot).unwrap();
        let same = (s.gain - g.piece.gain).abs() < 0.005 || i > 0 && s.gain >= f.min_gain;
        off += usize::from(!same);
        println!(
            "{} {}: cố vấn {:.3}, Hợp build {:.3} ({:?}) {}",
            g.piece.slot,
            g.piece.base,
            g.piece.gain,
            s.gain,
            t.elapsed(),
            if same { "khớp" } else { "LỆCH" }
        );
        for l in &f.lines {
            println!("    {:+.3} {}", l.gain, l.text);
        }
        now = e.equip_item(&now, &text, &g.piece.slot).unwrap();
    }
    println!("{} món, {off} lệch", r.gear.len());
    std::process::exit(i32::from(off > 0));
}
