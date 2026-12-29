//! Công cụ dev: "Hợp build?" có khớp với cố vấn không. Lấy từng món cố vấn đề nghị cho build XML, đưa lại như một món
//! người chơi vừa bấm Ctrl+D. Món nào cũng phải ra "nên đổi", vì hai bên dùng chung luật `JUDGE`.
//! Món đầu còn phải ra đúng điểm xếp thứ tự cố vấn đã báo; các món sau đo khi đã mặc món trước nên điểm đó có thể hơi khác.
//! cargo run --release -p runeglass-pobengine --example fit -- <thư mục engine> <build.xml> [item.txt]
use runeglass_pobengine::advise::{advise, item_fit, Aim, Call};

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
    let r = advise(&mut e, &xml, level, &aim, None, 120).unwrap();
    // Món đầu tiên cố vấn đo trên build sau các bước không cần mua đồ; các món sau đo khi đã thay món trước.
    let original = xml.clone();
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
        let same = s.call == Call::Better && (i > 0 || (s.gain - g.piece.gain).abs() < 0.005);
        off += usize::from(!same);
        println!(
            "{} {}: cố vấn {:.3}, Hợp build {:.3} {:?} {:?} ({:?}) {}",
            g.piece.slot,
            g.piece.base,
            g.piece.gain,
            s.gain,
            s.call,
            s.broken,
            t.elapsed(),
            if same { "khớp" } else { "LỆCH" }
        );
        // Đếm affix từ các dòng phải ra đúng số affix cố vấn đã ghép.
        let max = if g.piece.slot.starts_with("Jewel") {
            4
        } else {
            6
        };
        match &f.craft {
            Some(c) if c.known => {
                let count = max - c.prefix - c.suffix;
                let right = count as usize == g.piece.mods.len();
                off += usize::from(!right);
                println!(
                    "    craft: {count}/{} affix {}, {} dòng, {} essence",
                    g.piece.mods.len(),
                    if right { "đúng" } else { "LỆCH" },
                    c.lines.len(),
                    c.essences.len()
                );
            }
            _ => println!("    craft: không đoán được số affix"),
        }
        for l in &f.lines {
            println!("    {:+.3} {}", l.gain, l.text);
        }
        now = e.equip_item(&now, &text, &g.piece.slot).unwrap();
    }
    let geared = now;
    // Flask và charm: đo trên build sau các bước không cần mua đồ, thay dần từng món.
    let mut now = r.xml.clone().unwrap_or(original);
    let picks = r.flasks.map(|f| f.picks).unwrap_or_default();
    for p in &picks {
        let g = &p.item.piece;
        let text = format!(
            "Rarity: MAGIC\n{}\nItem Level: {level}\nImplicits: {}\n{}",
            g.base,
            g.implicit.len(),
            [g.implicit.clone(), g.mods.clone()].concat().join("\n")
        );
        let f = item_fit(&mut e, &now, &text, &aim).unwrap();
        let s = f.slots.iter().find(|s| s.slot == g.slot).unwrap();
        let same = (s.gain - g.gain).abs() < 0.005;
        off += usize::from(!same);
        println!(
            "{} {}: cố vấn {:.3}, Hợp build {:.3} {} | {} | {:?}",
            g.slot,
            g.base,
            g.gain,
            s.gain,
            if same { "khớp" } else { "LỆCH" },
            g.mods.join("; "),
            p.rule
        );
        now = e.equip_item(&now, &text, &g.slot).unwrap();
    }
    // Unique: đo sau khi đã thay đồ và jewel.
    for u in &r.uniques {
        let g = &u.piece;
        let text = format!(
            "Rarity: UNIQUE\n{}\n{}\nItem Level: {level}\nImplicits: {}\n{}",
            u.name,
            g.base,
            g.implicit.len(),
            [g.implicit.clone(), g.mods.clone()].concat().join("\n")
        );
        let f = item_fit(&mut e, &geared, &text, &aim).unwrap();
        let s = f.slots.iter().find(|s| s.slot == g.slot).unwrap();
        // Mức giữ hướng tính lại theo build mới, nên so số đo chứ không so mức tăng.
        let dps = s.after.stats.dps / f.base.stats.dps - 1.0;
        let hit = s.after.hit / f.base.hit - 1.0;
        let same = (dps - g.dps_gain).abs() < 0.01 && (hit - g.hit_gain).abs() < 0.01;
        off += usize::from(!same);
        println!(
            "{} {}: cố vấn {:.3} (DPS {:+.2}, chịu đòn {:+.2}), Hợp build {:.3} (DPS {:+.2}, chịu đòn {:+.2}) {} | không đo được: {}",
            g.slot,
            u.name,
            g.gain,
            g.dps_gain,
            g.hit_gain,
            s.gain,
            dps,
            hit,
            if same { "khớp" } else { "LỆCH" },
            u.unmeasured.join("; ")
        );
    }
    println!(
        "{} món, {off} lệch",
        r.gear.len() + picks.len() + r.uniques.len()
    );
    std::process::exit(i32::from(off > 0));
}
