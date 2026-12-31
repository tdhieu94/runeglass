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
const LEVEL: u32 = 100;

fn main() {
    let a: Vec<String> = std::env::args().collect();
    if a.get(1).map(String::as_str) == Some(runeglass_pobengine::worker::FLAG) {
        std::process::exit(runeglass_pobengine::worker::run(std::path::Path::new(
            &a[2],
        )));
    }
    let exe = std::env::current_exe().unwrap();
    let mut e = Engine::spawn(&exe, std::path::Path::new(&a[1])).unwrap();
    // Build đủ support mà chưa cộng điểm passive nào: gần hết thời gian tìm nằm ở phần cộng điểm dư, nên chia giờ đều cho các bước
    // thì phần đó thiếu giờ và bài kiểm này đỏ.
    let (xml, level) = match a.get(2) {
        Some(path) => {
            let xml = std::fs::read_to_string(path).unwrap();
            let level = runeglass_pob::parse_xml(&xml).unwrap().level;
            (xml, level)
        }
        None => {
            let r = json!({
                "class": "Shadow", "ascendancy_id": "Shadow1", "level": LEVEL, "defence": "Evasion", "nodes": [], "weapon": "Dagger",
                "gems": [
                    "Metadata/Items/Gem/SkillGemShadowAssault",
                    "Metadata/Items/Gems/SupportGemMartialTempoTwo",
                    "Metadata/Items/Gems/SupportGemCloseCombatTwo",
                    "Metadata/Items/Gems/SupportGemBrutalityTwo",
                    "Metadata/Items/Gems/SupportGemBullseyeTwo",
                    "Metadata/Items/Gem/SupportGemHeft",
                ],
                "extras": [], "gear": "rare",
            });
            (e.calc_gen(&r.to_string()).unwrap().xml.unwrap(), LEVEL)
        }
    };
    let mut ask = |what: &str, seconds: usize| -> Advice {
        let t = Instant::now();
        let r = advise(&mut e, &xml, level, &Aim::default(), None, seconds).unwrap();
        println!(
            "{what}: tìm {:.1} trong {:.1} giây, {} bước, DPS {:.0} -> {:.0} -> {:.0}, dở {:?}",
            r.searched,
            t.elapsed().as_secs_f64(),
            r.steps.len(),
            r.before.stats.dps,
            r.after_free.stats.dps,
            r.after.stats.dps,
            r.cut,
        );
        r
    };
    let mut wrong = 0;
    let mut check = |ok: bool, what: &str| {
        println!("{} {what}", if ok { "đạt" } else { "SAI" });
        wrong += i32::from(!ok);
    };
    let same = |x: &Advice, y: &Advice| {
        let all = |a: &Advice| {
            let mut v = serde_json::to_value(a).unwrap();
            v.as_object_mut().unwrap().remove("searched");
            v
        };
        all(x) == all(y)
    };

    let free = ask("máy rảnh", NO_LIMIT);
    check(free.cut.is_empty(), "không chạm mức trần thì không báo dở");
    // Gấp đôi thời gian đã cần thì thừa cho cả phần tìm, nhưng chia ra từng bước thì bước lâu nhất sẽ thiếu.
    let tight = ask("mức trần vừa đủ", 2 * free.searched.ceil() as usize);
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
        let r = ask("máy bận", NO_LIMIT);
        stop.store(true, Ordering::Relaxed);
        r
    });
    check(same(&free, &busy), "lúc máy bận ra đúng lời khuyên đó");
    let none = ask("không có giờ", 0);
    check(
        ["support", "passive", "aura", "skill"]
            .iter()
            .all(|s| none.cut.iter().any(|c| c == s)),
        "chạm mức trần thì nêu đủ bước chưa tìm hết",
    );
    std::process::exit(i32::from(wrong > 0));
}
