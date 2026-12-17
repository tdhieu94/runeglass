//! Chọn file cần tải từ `manifest.xml` của Path of Building PoE2 (cùng cách bộ cập nhật của PoB).
//! Chỉ lấy mã Lua, dữ liệu của cây passive mới nhất và vài DLL runtime cần để chạy không giao diện;
//! bỏ ảnh và dữ liệu cây của các bản cũ, nên chỉ còn khoảng 36 MB.

use crate::EngineError;

/// Nhánh phát hành của PoB PoE2.
pub const MANIFEST_URL: &str =
    "https://raw.githubusercontent.com/PathOfBuildingCommunity/PathOfBuilding-PoE2/master/manifest.xml";

/// DLL runtime cần cho chế độ không giao diện (Windows).
const RUNTIME_DLLS: &[&str] = &[
    "lua51.dll",
    "lua-utf8.dll",
    "vcruntime140.dll",
    "vcruntime140_1.dll",
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileEntry {
    /// Đường dẫn tương đối trong thư mục engine, ví dụ "src/Modules/Main.lua".
    pub path: String,
    pub url: String,
    pub sha1: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Manifest {
    pub version: String,
    pub files: Vec<FileEntry>,
}

fn is_image(name: &str) -> bool {
    let n = name.to_ascii_lowercase();
    [
        ".png", ".jpg", ".jpeg", ".webp", ".dds", ".zst", ".ttf", ".otf",
    ]
    .iter()
    .any(|e| n.ends_with(e))
}

/// Thư mục cây passive mới nhất ("1_0" > "0_5"…).
fn is_version(v: &str) -> bool {
    let mut it = v.split('_');
    matches!((it.next(), it.next(), it.next()), (Some(a), Some(b), None)
        if !a.is_empty() && !b.is_empty()
            && a.chars().all(|c| c.is_ascii_digit()) && b.chars().all(|c| c.is_ascii_digit()))
}

fn latest_tree(names: &[&str]) -> Option<String> {
    names
        .iter()
        .filter_map(|n| n.strip_prefix("TreeData/"))
        .filter_map(|rest| rest.split_once('/').map(|(v, _)| v))
        .filter(|v| is_version(v))
        .max_by_key(|v| {
            let (a, b) = v.split_once('_').unwrap_or(("0", "0"));
            (a.parse::<u32>().unwrap_or(0), b.parse::<u32>().unwrap_or(0))
        })
        .map(String::from)
}

/// Đường dẫn an toàn: không tuyệt đối, không "..", chỉ ký tự thường gặp.
fn safe_path(p: &str) -> bool {
    !p.is_empty()
        && !p.starts_with('/')
        && !p.contains('\\')
        && !p.contains(':')
        && p.split('/')
            .all(|seg| !seg.is_empty() && seg != "." && seg != "..")
}

pub fn parse(xml: &str, branch: &str) -> Result<Manifest, EngineError> {
    let doc = roxmltree::Document::parse(xml).map_err(|e| EngineError::Manifest(e.to_string()))?;
    let root = doc.root_element();
    let version = root
        .children()
        .find(|c| c.has_tag_name("Version"))
        .and_then(|v| v.attribute("number"))
        .ok_or_else(|| EngineError::Manifest("thiếu Version".into()))?
        .to_string();
    let mut sources = std::collections::HashMap::new();
    for s in root.children().filter(|c| c.has_tag_name("Source")) {
        if let (Some(part), Some(url)) = (s.attribute("part"), s.attribute("url")) {
            // Bỏ nguồn runtime của nền tảng khác (hiện PoB chỉ có win32).
            if s.attribute("platform").is_some_and(|p| p != "win32") {
                continue;
            }
            sources.insert(part.to_string(), url.replace("{branch}", branch));
        }
    }
    let files: Vec<roxmltree::Node> = root.children().filter(|c| c.has_tag_name("File")).collect();
    let names: Vec<&str> = files.iter().filter_map(|f| f.attribute("name")).collect();
    let tree = latest_tree(&names);
    let mut out = Vec::new();
    for f in files {
        let (Some(name), Some(part), Some(sha1)) = (
            f.attribute("name"),
            f.attribute("part"),
            f.attribute("sha1"),
        ) else {
            continue;
        };
        if !safe_path(name) || sha1.len() != 40 || !sha1.chars().all(|c| c.is_ascii_hexdigit()) {
            continue;
        }
        let path = match part {
            "program" | "tree" => {
                if is_image(name) {
                    continue;
                }
                if let Some(rest) = name.strip_prefix("TreeData/") {
                    if let Some((v, _)) = rest.split_once('/') {
                        if is_version(v) && Some(v) != tree.as_deref() {
                            continue;
                        }
                    }
                }
                format!("src/{name}")
            }
            "runtime" => {
                let keep = name.starts_with("lua/")
                    || RUNTIME_DLLS.iter().any(|d| d.eq_ignore_ascii_case(name));
                if !keep {
                    continue;
                }
                format!("runtime/{name}")
            }
            _ => continue,
        };
        let Some(base) = sources.get(part) else {
            continue;
        };
        out.push(FileEntry {
            path,
            url: format!("{base}{name}"),
            sha1: sha1.to_ascii_lowercase(),
        });
    }
    if !out.iter().any(|f| f.path == "src/Launch.lua")
        || !out.iter().any(|f| f.path == "runtime/lua51.dll")
    {
        return Err(EngineError::Manifest(
            "manifest thiếu Launch.lua hoặc lua51.dll".into(),
        ));
    }
    Ok(Manifest {
        version,
        files: out,
    })
}

/// SHA-1 dạng hex của nội dung file.
/// Dấu vân tay của cả bộ file: đổi khi PoB đổi bất kỳ file nào (kể cả khi số phiên bản
/// chưa tăng), dùng để biết bản đã cài còn mới không.
pub fn fingerprint(m: &Manifest) -> String {
    let mut s = sha1_smol::Sha1::new();
    for f in &m.files {
        s.update(f.path.as_bytes());
        s.update(f.sha1.as_bytes());
    }
    s.digest().to_string()
}

pub fn sha1_hex(bytes: &[u8]) -> String {
    sha1_smol::Sha1::from(bytes).digest().to_string()
}

/// Khớp SHA-1 như PoB: chấp nhận cả nội dung gốc lẫn bản đổi `\n` thành `\r\n`.
pub fn sha1_matches(expected: &str, bytes: &[u8]) -> bool {
    if sha1_hex(bytes).eq_ignore_ascii_case(expected) {
        return true;
    }
    let mut crlf = Vec::with_capacity(bytes.len() + bytes.len() / 20);
    for &b in bytes {
        if b == b'\n' {
            crlf.push(b'\r');
        }
        crlf.push(b);
    }
    sha1_hex(&crlf).eq_ignore_ascii_case(expected)
}

#[cfg(test)]
mod tests {
    use super::*;

    const XML: &str = r#"<?xml version='1.0' encoding='UTF-8'?>
<PoBVersion>
	<Version number="0.26.0" />
	<Source part="default" url="https://x/{branch}/" />
	<Source part="runtime" platform="win32" url="https://x/{branch}/runtime/" />
	<Source part="program" url="https://x/{branch}/src/" />
	<Source part="tree" url="https://x/{branch}/src/" />
	<File name="changelog.txt" part="default" sha1="ed83382c26fee520b2827e6c23873ff782642d56" />
	<File name="Launch.lua" part="program" sha1="1111111111111111111111111111111111111111" />
	<File name="Assets/icon.png" part="program" sha1="2222222222222222222222222222222222222222" />
	<File name="TreeData/0_5/tree.lua" part="tree" sha1="3333333333333333333333333333333333333333" />
	<File name="TreeData/1_0/tree.lua" part="tree" sha1="4444444444444444444444444444444444444444" />
	<File name="TreeData/1_0/skills-3.png" part="tree" sha1="5555555555555555555555555555555555555555" />
	<File name="TreeData/legion/x.lua" part="tree" sha1="6666666666666666666666666666666666666666" />
	<File name="lua51.dll" part="runtime" runtime="win32" sha1="7777777777777777777777777777777777777777" />
	<File name="glfw3.dll" part="runtime" runtime="win32" sha1="8888888888888888888888888888888888888888" />
	<File name="lua/dkjson.lua" part="runtime" runtime="win32" sha1="9999999999999999999999999999999999999999" />
	<File name="../evil.lua" part="program" sha1="aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa" />
</PoBVersion>"#;

    #[test]
    fn selects_needed_files() {
        let m = parse(XML, "master").unwrap();
        assert_eq!(m.version, "0.26.0");
        let paths: Vec<&str> = m.files.iter().map(|f| f.path.as_str()).collect();
        assert_eq!(
            paths,
            vec![
                "src/Launch.lua",
                "src/TreeData/1_0/tree.lua",
                "src/TreeData/legion/x.lua",
                "runtime/lua51.dll",
                "runtime/lua/dkjson.lua",
            ]
        );
        assert_eq!(m.files[0].url, "https://x/master/src/Launch.lua");
        assert_eq!(m.files[3].url, "https://x/master/runtime/lua51.dll");
    }

    #[test]
    fn rejects_incomplete_manifest() {
        assert!(parse("<PoBVersion><Version number=\"1\"/></PoBVersion>", "master").is_err());
    }

    #[test]
    fn sha1() {
        assert_eq!(sha1_hex(b"abc"), "a9993e364706816aba3e25717850c26c9cd0d89d");
        assert!(sha1_matches(&sha1_hex(b"a\r\nb"), b"a\nb"));
        assert!(!sha1_matches(&sha1_hex(b"x"), b"a\nb"));
    }
}
