//! Kiểm bằng Path of Building thật: Cố vấn dừng khi đã thử hết chứ không theo đồng hồ, nên máy bận hay rảnh, mức trần rộng hay
//! vừa đủ đều ra cùng lời khuyên; chạm mức trần thì phải nói bước nào chưa tìm hết. Workflow Codex chạy file này.
//! cargo run --release -p runeglass-pobengine --example complete -- <thư mục engine> [build.xml]
use runeglass_pobengine::advise::{advise, Advice, Aim};
use runeglass_pobengine::Engine;
use serde_json::json;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;

/// Rộng tới mức không lượt nào chạm.
const NO_LIMIT: usize = 3600;

fn main() {
    let a: Vec<String> = std::env::args().collect();
    if a.get(1).map(String::as_str) == Some(runeglass_pobengine::worker::FLAG) {
        std::process::exit(runeglass_pobengine::worker::run(std::path::Path::new(
            &a[2],
        )));
    }
    let exe = std::env::current_exe().unwrap();
    let mut e = Engine::spawn(&exe, std::path::Path::new(&a[1])).unwrap();
    // Build chưa cộng điểm passive nào, thiếu support và skill phụ: bước nào của Cố vấn cũng có nhiều thứ để thử.
    let (xml, level) = match a.get(2) {
        Some(path) => {
            let xml = std::fs::read_to_string(path).unwrap();
            let level = runeglass_pob::parse_xml(&xml).unwrap().level;
            (xml, level)
        }
        None => {
            let r = json!({
                "class": "Shadow", "ascendancy_id": "Shadow1", "level": 40, "defence": "Evasion", "nodes": [], "weapon": "Dagger",
                "gems": ["Metadata/Items/Gem/SkillGemShadowAssault", "Metadata/Items/Gems/SupportGemMartialTempoTwo"],
                "extras": [], "gear": "rare",
            });
            (e.calc_gen(&r.to_string()).unwrap().xml.unwrap(), 40)
        }
    };
    let mut ask = |what: &str, seconds: usize| -> (Advice, usize) {
        let t = Instant::now();
        let r = advise(&mut e, &xml, level, &Aim::default(), None, seconds).unwrap();
        println!(
            "{what}: {:.1} giây, {} bước, DPS {:.0} -> {:.0} -> {:.0}, dở {:?}",
            t.elapsed().as_secs_f64(),
            r.steps.len(),
            r.before.stats.dps,
            r.after_free.stats.dps,
            r.after.stats.dps,
            r.cut,
        );
        (r, t.elapsed().as_secs() as usize + 1)
    };
    let mut wrong = 0;
    let mut check = |ok: bool, what: &str| {
        println!("{} {what}", if ok { "đạt" } else { "SAI" });
        wrong += i32::from(!ok);
    };
    let same = |x: &Advice, y: &Advice| {
        serde_json::to_string(x).unwrap() == serde_json::to_string(y).unwrap()
    };

    let (free, took) = ask("máy rảnh", NO_LIMIT);
    check(free.cut.is_empty(), "không chạm mức trần thì không báo dở");
    // Phần tìm nằm gọn trong cả lượt xem, nên mức trần bằng cả lượt là vừa đủ. Chia giờ cho từng bước thì ở đây sẽ thiếu.
    let (tight, _) = ask("mức trần vừa đủ", took);
    check(same(&free, &tight), "mức trần vừa đủ ra đúng lời khuyên đó");
    let stop = AtomicBool::new(false);
    let busy = std::thread::scope(|s| {
        for _ in 0..std::thread::available_parallelism().map_or(4, |n| n.get()) {
            s.spawn(|| {
                while !stop.load(Ordering::Relaxed) {
                    std::hint::spin_loop();
                }
            });
        }
        let r = ask("máy bận", NO_LIMIT).0;
        stop.store(true, Ordering::Relaxed);
        r
    });
    check(same(&free, &busy), "lúc máy bận ra đúng lời khuyên đó");
    let (none, _) = ask("không có giờ", 0);
    check(
        ["support", "passive", "aura", "skill"]
            .iter()
            .all(|s| none.cut.iter().any(|c| c == s)),
        "chạm mức trần thì nêu đủ bước chưa tìm hết",
    );
    std::process::exit(i32::from(wrong > 0));
}
