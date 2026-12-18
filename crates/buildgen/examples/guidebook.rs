//! Thử đọc một thư mục guide: cargo run -p runeglass-buildgen --example guidebook -- <thư mục>
use runeglass_buildgen::guidebook::{import, BuildFile};

fn main() {
    let dir = std::env::args().nth(1).expect("cần đường dẫn thư mục");
    let files: Vec<BuildFile> = std::fs::read_dir(&dir)
        .unwrap()
        .filter_map(|e| e.ok())
        .map(|e| BuildFile {
            name: e.file_name().to_string_lossy().into_owned(),
            text: std::fs::read_to_string(e.path()).unwrap_or_default(),
        })
        .collect();
    let book = import(&files, "").unwrap();
    if std::env::var_os("JSON").is_some() {
        println!("{}", serde_json::to_string(&book).unwrap());
        return;
    }
    println!(
        "{} · {} · {} · unknown {}",
        book.title, book.ascendancy, book.author, book.unknown
    );
    for s in &book.stages {
        println!(
            "\n== {} acts {:?} endgame {} | {} passives, key: {}",
            s.title,
            s.acts,
            s.endgame,
            s.passive_ids.len(),
            s.key_nodes
                .iter()
                .map(|n| format!("{} ({})", n.name, n.kind))
                .collect::<Vec<_>>()
                .join(", ")
        );
        for k in &s.skills {
            println!(
                "  {} [{}]",
                k.name,
                k.supports
                    .iter()
                    .map(|g| g.name.as_str())
                    .collect::<Vec<_>>()
                    .join(", ")
            );
        }
        for i in &s.items {
            println!(
                "  {} {:?} {} {:?} {:?}",
                i.slot, i.unique, i.base, i.from, i.lines
            );
        }
    }
}
