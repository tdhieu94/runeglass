//! Công cụ dev: dựng lại từ điển game trong crates/buildgen/data/codex từ dữ liệu của PoB (mỗi mục một dòng).
//! Chạy lại khi PoB ra bản mới hoặc khi sửa purposes.json.
//! cargo run --release -p runeglass-pobengine --example codex -- <thư mục engine> <thư mục ghi ra>
use std::io::Write;

/// Lua không báo lỗi khi gọi một `SkillType` không tồn tại: luật dùng nó cứ thế không bao giờ chạy.
/// PoB đổi tên loại skill thì dừng ở đây, trước khi bản mới vào từ điển.
fn check_skill_types(engine: &std::path::Path) {
    let global = std::fs::read_to_string(engine.join("src/Data/Global.lua")).unwrap();
    let known = global.split("\nSkillType = {").nth(1).unwrap();
    let known = &known[..known.find("\n}").unwrap()];
    let known: Vec<&str> = known
        .lines()
        .filter_map(|l| Some(l.split_once('=')?.0.trim()))
        .collect();
    for (file, lua) in [
        ("runeglass_pob.lua", runeglass_pobengine::worker::SCRIPT),
        ("cycles.lua", runeglass_pobengine::worker::CYCLES),
    ] {
        for rest in lua.split("SkillType.").skip(1) {
            let end = rest
                .find(|c: char| !c.is_ascii_alphanumeric())
                .unwrap_or(rest.len());
            let name = &rest[..end];
            assert!(
                known.contains(&name),
                "{file}: PoB không có SkillType.{name}"
            );
        }
    }
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    if a.get(1).map(String::as_str) == Some(runeglass_pobengine::worker::FLAG) {
        std::process::exit(runeglass_pobengine::worker::run(std::path::Path::new(
            &a[2],
        )));
    }
    let exe = std::env::current_exe().unwrap();
    let out = std::path::Path::new(&a[2]);
    check_skill_types(std::path::Path::new(&a[1]));
    let mut e = runeglass_pobengine::Engine::spawn(&exe, std::path::Path::new(&a[1])).unwrap();
    let files = runeglass_buildgen::codex::build(&e.codex().unwrap()).unwrap();
    for (name, list) in &files {
        let mut f = std::io::BufWriter::new(
            std::fs::File::create(out.join(format!("{name}.json"))).unwrap(),
        );
        for (i, v) in list.iter().enumerate() {
            write!(f, "{}\n{v}", if i == 0 { "[" } else { "," }).unwrap();
        }
        writeln!(f, "\n]").unwrap();
    }
    // Bản PoB đã dùng, để workflow Codex biết khi nào phải dựng lại.
    if let Some(i) = runeglass_pobengine::install::installed(std::path::Path::new(&a[1])) {
        let v = serde_json::json!({ "version": i.version });
        std::fs::write(out.join("version.json"), format!("{v}\n")).unwrap();
    }
    let unread = files["lines"]
        .iter()
        .filter(|l| l["unread"] == true)
        .count();
    for (name, list) in &files {
        println!("{name}: {}", list.len());
    }
    println!("chưa đọc được: {unread} dòng");
}
