//! Lệnh mới phải được khai báo ở ba nơi: `invoke_handler`, `build.rs` và capability của cửa sổ gọi nó.
//! Thiếu một nơi thì app vẫn biên dịch được nhưng bấm nút sẽ báo "not allowed by ACL".

use std::path::Path;

fn read(path: &str) -> String {
    std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(path)).unwrap()
}

fn between<'a>(text: &'a str, start: &str, end: &str) -> &'a str {
    let from = text.find(start).expect(start) + start.len();
    &text[from..from + text[from..].find(end).expect(end)]
}

#[test]
fn every_command_is_declared_and_allowed() {
    let main = read("src/main.rs");
    let build = read("build.rs");
    let declared = between(&build, "const COMMANDS: &[&str] = &[", "];");
    let mut allowed = String::new();
    for f in std::fs::read_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join("capabilities")).unwrap()
    {
        allowed += &std::fs::read_to_string(f.unwrap().path()).unwrap();
    }
    let mut missing = Vec::new();
    let mut count = 0;
    for line in between(&main, "tauri::generate_handler![", "]").split(',') {
        let name = line.trim().rsplit("::").next().unwrap();
        if name.is_empty() {
            continue;
        }
        count += 1;
        if !declared.contains(&format!("\"{name}\"")) {
            missing.push(format!("{name}: thiếu trong build.rs"));
        }
        if !allowed.contains(&format!("\"allow-{}\"", name.replace('_', "-"))) {
            missing.push(format!("{name}: thiếu trong capabilities"));
        }
    }
    assert!(count > 50, "đọc được {count} lệnh");
    assert!(missing.is_empty(), "{}", missing.join("\n"));
}
