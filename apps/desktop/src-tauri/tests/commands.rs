//! Lệnh mới phải được khai báo ở ba nơi: `invoke_handler`, `build.rs` và capability của cửa sổ gọi nó.
//! Thiếu một nơi thì app vẫn biên dịch được nhưng bấm nút sẽ báo "not allowed by ACL".
//! Ngược lại, thứ giao diện không còn dùng (lệnh, chữ dịch) phải được bỏ, xem CLAUDE.md.

use std::path::Path;

fn read(path: &str) -> String {
    // Git trên Windows lấy file về với xuống dòng CRLF.
    std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(path))
        .unwrap()
        .replace("\r\n", "\n")
}

fn between<'a>(text: &'a str, start: &str, end: &str) -> &'a str {
    let from = text.find(start).expect(start) + start.len();
    &text[from..from + text[from..].find(end).expect(end)]
}

fn commands(main: &str) -> Vec<String> {
    let list: Vec<String> = between(main, "tauri::generate_handler![", "]")
        .split(',')
        .map(|l| l.trim().rsplit("::").next().unwrap().to_string())
        .filter(|n| !n.is_empty())
        .collect();
    assert!(list.len() > 50, "đọc được {} lệnh", list.len());
    list
}

/// Mã giao diện, không kể từ điển.
fn ui() -> String {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../src");
    std::fs::read_dir(dir)
        .unwrap()
        .map(|f| f.unwrap().path())
        .filter(|p| p.extension().is_some_and(|e| e == "vue" || e == "ts"))
        .filter(|p| !p.ends_with("i18n.ts"))
        .map(|p| std::fs::read_to_string(p).unwrap())
        .collect()
}

#[test]
fn every_command_has_a_caller() {
    let ui = ui();
    let unused: Vec<String> = commands(&read("src/main.rs"))
        .into_iter()
        .filter(|c| !ui.contains(&format!("\"{c}\"")) && !ui.contains(&format!("'{c}'")))
        .collect();
    assert!(unused.is_empty(), "không nơi nào gọi: {unused:?}");
}

#[test]
fn every_text_is_shown_somewhere() {
    let ui = ui();
    let dict = read("../src/i18n.ts");
    let vi = between(&dict, "const vi = {\n", "\n};");
    let used: std::collections::HashSet<&str> = ui
        .match_indices("t.")
        .filter(|(i, _)| !ui[..*i].ends_with(|c: char| c.is_alphanumeric() || c == '_'))
        .map(|(i, _)| {
            let rest = &ui[i + 2..];
            &rest[..rest
                .find(|c: char| !c.is_alphanumeric())
                .unwrap_or(rest.len())]
        })
        .collect();
    let unused: Vec<&str> = vi
        .lines()
        .filter(|l| l.starts_with("  ") && !l[2..].starts_with([' ', '}', '/']))
        .filter_map(|l| l[2..].split_once(':').map(|x| x.0))
        .filter(|k| !used.contains(k))
        .collect();
    assert!(used.len() > 300, "đọc được {} chữ", used.len());
    assert!(unused.is_empty(), "chữ không hiện ở đâu: {unused:?}");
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
    for name in commands(&main) {
        if !declared.contains(&format!("\"{name}\"")) {
            missing.push(format!("{name}: thiếu trong build.rs"));
        }
        if !allowed.contains(&format!("\"allow-{}\"", name.replace('_', "-"))) {
            missing.push(format!("{name}: thiếu trong capabilities"));
        }
    }
    assert!(missing.is_empty(), "{}", missing.join("\n"));
}

/// Tên các trường bắt buộc (`tên: kiểu`) trong thân của một `interface` hoặc `struct`.
fn fields(body: &str) -> Vec<&str> {
    body.lines()
        .filter_map(|l| {
            let l = l.trim();
            let name = l.strip_prefix("pub ").unwrap_or(l).split_once(':')?.0;
            let word = |c: char| c.is_ascii_alphanumeric() || c == '_';
            (!name.is_empty() && name.chars().all(word)).then_some(name)
        })
        .collect()
}

/// "Chỗ yếu": các loại Rust gửi, các loại khai báo ở `types.ts` và các loại có câu chữ phải trùng nhau. Loại chỉ còn ở một bên là câu
/// không bao giờ hiện, hoặc một dòng trống.
#[test]
fn every_weak_spot_kind_has_its_text() {
    let rust = read("../../../crates/buildscore/src/lib.rs");
    let types = read("../src/types.ts");
    let ui = read("../src/Advisor.vue");
    let quoted = |text: &str, before: &str| -> std::collections::BTreeSet<String> {
        text.split(before)
            .skip(1)
            .map(|s| s.split('"').next().unwrap().to_string())
            .collect()
    };
    let sent: std::collections::BTreeSet<String> = between(&rust, "pub enum Finding {\n", "\n}")
        .lines()
        .filter_map(|l| l.strip_prefix("    "))
        .filter(|l| l.starts_with(|c: char| c.is_ascii_uppercase()))
        .map(|l| {
            let name: String = l
                .chars()
                .take_while(|c| c.is_ascii_alphanumeric())
                .collect();
            let mut out = String::new();
            for c in name.chars() {
                if c.is_ascii_uppercase() && !out.is_empty() {
                    out.push('_');
                }
                out.push(c.to_ascii_lowercase());
            }
            out
        })
        .collect();
    assert!(sent.contains("empty_slot"), "{sent:?}");
    assert_eq!(
        sent,
        quoted(
            between(&types, "export type Finding =", ";\n\n"),
            "kind: \""
        )
    );
    assert_eq!(
        sent,
        quoted(between(&ui, "function findingText(", "\n}"), "case \"")
    );
}

/// Giao diện đọc một trường mà Rust không gửi thì Vue lỗi lúc vẽ và cả cửa sổ trống trơn
/// (`ItemFit.instilled`, 2026-12-26: bảng Ctrl+D biến mất ngay khi "Hợp build?" tính xong).
#[test]
fn the_ui_only_reads_fields_rust_sends() {
    let types = read("../src/types.ts");
    let mut compared = Vec::new();
    let mut missing = Vec::new();
    for f in std::fs::read_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join("src")).unwrap() {
        let path = f.unwrap().path();
        if path.extension().is_none_or(|e| e != "rs") {
            continue;
        }
        let code = std::fs::read_to_string(&path)
            .unwrap()
            .replace("\r\n", "\n");
        for part in code.split("\npub struct ").skip(1) {
            let Some((name, rest)) = part.split_once(" {\n") else {
                continue;
            };
            let body = rest.split("\n}").next().unwrap();
            let start = format!("\nexport interface {name} {{\n");
            // Có trường gộp (flatten) thì không đọc được đủ tên. `SearchResult` được `PriceSearch` gộp
            // thêm `estimate` trước khi gửi.
            if body.contains("flatten") || name == "SearchResult" || !types.contains(&start) {
                continue;
            }
            let sent = fields(body);
            compared.push(name.to_string());
            for want in fields(between(&types, &start, "\n}")) {
                if !sent.contains(&want) {
                    missing.push(format!("{name}.{want}"));
                }
            }
        }
    }
    assert!(compared.iter().any(|n| n == "ItemFit"), "{compared:?}");
    assert!(missing.is_empty(), "Rust không gửi: {missing:?}");
}
