//! Tải engine PoB theo manifest: dựng trong thư mục tạm, kiểm SHA-1 từng file, xong mới thay thư mục cũ.
//! File đã có và còn đúng SHA-1 thì chép lại, không tải lại.

use crate::manifest::{self, FileEntry, Manifest};
use crate::EngineError;
use futures_util::stream::{self, StreamExt};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// File ghi sau khi cài xong; có file này mới coi là cài đủ.
pub const MARKER: &str = "runeglass-engine.json";
const PARALLEL: usize = 8;
const MAX_FILE: usize = 64 * 1024 * 1024;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Installed {
    /// Phiên bản PoB.
    pub version: String,
    pub files: usize,
    pub bytes: u64,
    /// `manifest::fingerprint` của bộ file đã cài (bản cài cũ không có).
    #[serde(default)]
    pub fingerprint: Option<String>,
}

#[derive(Debug, Clone, Copy, Serialize)]
pub struct Progress {
    pub done: usize,
    pub total: usize,
}

/// Thông tin bản đã cài (None nếu chưa cài đủ).
pub fn installed(dir: &Path) -> Option<Installed> {
    let text = std::fs::read_to_string(dir.join(MARKER)).ok()?;
    let info: Installed = serde_json::from_str(&text).ok()?;
    crate::installed(dir).then_some(info)
}

fn io(e: impl std::fmt::Display) -> EngineError {
    EngineError::Io(e.to_string())
}

fn staging(dir: &Path) -> PathBuf {
    let mut s = dir.as_os_str().to_owned();
    s.push(".new");
    PathBuf::from(s)
}

fn old(dir: &Path) -> PathBuf {
    let mut s = dir.as_os_str().to_owned();
    s.push(".old");
    PathBuf::from(s)
}

pub async fn fetch_manifest(http: &reqwest::Client) -> Result<Manifest, EngineError> {
    let xml = http
        .get(manifest::MANIFEST_URL)
        .send()
        .await
        .and_then(|r| r.error_for_status())
        .map_err(io)?
        .text()
        .await
        .map_err(io)?;
    let m = manifest::parse(&xml, "master")?;
    // Tải file theo tag của bản phát hành (vd v0.27.0) thay vì nhánh master, để cả bộ file
    // khớp đúng một bản PoB dù master có commit mới giữa chừng. Không có tag thì dùng master.
    let tag = format!("v{}", m.version);
    let tagged = manifest::MANIFEST_URL.replace("/master/", &format!("/{tag}/"));
    match http.head(&tagged).send().await {
        Ok(r) if r.status().is_success() => manifest::parse(&xml, &tag),
        _ => Ok(m),
    }
}

async fn download(http: &reqwest::Client, f: &FileEntry) -> Result<Vec<u8>, EngineError> {
    let mut last = String::new();
    for attempt in 0u64..3 {
        if attempt > 0 {
            tokio::time::sleep(std::time::Duration::from_millis(500 * attempt)).await;
        }
        let r = async {
            let resp = http.get(&f.url).send().await?.error_for_status()?;
            resp.bytes().await
        }
        .await;
        match r {
            Ok(b) if b.len() > MAX_FILE => return Err(io(format!("{} quá lớn", f.path))),
            Ok(b) if manifest::sha1_matches(&f.sha1, &b) => return Ok(b.to_vec()),
            Ok(_) => last = format!("{}: sai SHA-1", f.path),
            Err(e) => last = format!("{}: {e}", f.path),
        }
    }
    Err(io(last))
}

fn write(base: &Path, rel: &str, bytes: &[u8]) -> Result<(), EngineError> {
    let out = base.join(rel);
    if let Some(p) = out.parent() {
        std::fs::create_dir_all(p).map_err(io)?;
    }
    std::fs::write(&out, bytes).map_err(io)
}

/// Cài hoặc cập nhật engine vào `dir`. `progress` được gọi sau mỗi file.
/// Bản PoB mới hơn bản đã cài? Trả về phiên bản mới nếu có (chỉ tải manifest).
pub async fn update_available(
    http: &reqwest::Client,
    dir: &Path,
) -> Result<Option<String>, EngineError> {
    let Some(cur) = installed(dir) else {
        return Ok(None);
    };
    let m = fetch_manifest(http).await?;
    let fp = manifest::fingerprint(&m);
    Ok((cur.fingerprint.as_deref() != Some(fp.as_str())).then_some(m.version))
}

pub async fn install(
    http: &reqwest::Client,
    dir: &Path,
    mut progress: impl FnMut(Progress),
) -> Result<Installed, EngineError> {
    let m = fetch_manifest(http).await?;
    let stage = staging(dir);
    let _ = std::fs::remove_dir_all(&stage);
    std::fs::create_dir_all(&stage).map_err(io)?;
    let total = m.files.len();
    let mut done = 0;
    let mut bytes = 0u64;
    let mut need = Vec::new();
    for f in &m.files {
        match std::fs::read(dir.join(&f.path)) {
            Ok(b) if manifest::sha1_matches(&f.sha1, &b) => {
                write(&stage, &f.path, &b)?;
                bytes += b.len() as u64;
                done += 1;
            }
            _ => need.push(f.clone()),
        }
    }
    progress(Progress { done, total });
    // Mục sở hữu + client clone: future phải Send để chạy trong lệnh Tauri.
    let mut results = stream::iter(need.into_iter().map(|f| {
        let http = http.clone();
        async move { download(&http, &f).await.map(|b| (f, b)) }
    }))
    .buffer_unordered(PARALLEL);
    while let Some(r) = results.next().await {
        let (f, b) = match r {
            Ok(v) => v,
            Err(e) => {
                drop(results);
                let _ = std::fs::remove_dir_all(&stage);
                return Err(e);
            }
        };
        write(&stage, &f.path, &b)?;
        bytes += b.len() as u64;
        done += 1;
        progress(Progress { done, total });
    }
    let info = Installed {
        fingerprint: Some(manifest::fingerprint(&m)),
        version: m.version,
        files: total,
        bytes,
    };
    write(
        &stage,
        MARKER,
        serde_json::to_string(&info).map_err(io)?.as_bytes(),
    )?;
    // Đổi thư mục: cũ -> .old, mới -> chính, rồi xoá bản cũ.
    let old = old(dir);
    let _ = std::fs::remove_dir_all(&old);
    if dir.exists() {
        std::fs::rename(dir, &old).map_err(io)?;
    }
    if let Err(e) = std::fs::rename(&stage, dir) {
        let _ = std::fs::rename(&old, dir);
        return Err(io(e));
    }
    let _ = std::fs::remove_dir_all(&old);
    Ok(info)
}

/// Gỡ engine (xoá thư mục).
pub fn remove(dir: &Path) -> Result<(), EngineError> {
    for d in [dir.to_path_buf(), staging(dir), old(dir)] {
        if d.exists() {
            std::fs::remove_dir_all(&d).map_err(io)?;
        }
    }
    Ok(())
}
