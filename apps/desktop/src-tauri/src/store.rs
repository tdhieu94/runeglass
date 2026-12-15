//! Lưu trữ cục bộ dạng JSON (nhẹ, không cần SQLite ở giai đoạn này):
//! - settings.json trong thư mục config của app
//! - history.json trong thư mục data (tối đa HISTORY_MAX mục)
//! - cache/<tên>.json cho dữ liệu tĩnh tải từ trade API, có hạn dùng

use serde::{de::DeserializeOwned, Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

pub const HISTORY_MAX: usize = 200;

pub fn read_json<T: DeserializeOwned>(path: &Path) -> Option<T> {
    let bytes = std::fs::read(path).ok()?;
    serde_json::from_slice(&bytes).ok()
}

pub fn write_json<T: Serialize>(path: &Path, value: &T) -> std::io::Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    // Ghi ra file tạm rồi đổi tên để không bao giờ để lại file hỏng.
    let tmp = path.with_extension("json.tmp");
    std::fs::write(&tmp, serde_json::to_vec_pretty(value)?)?;
    std::fs::rename(tmp, path)
}

pub fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

#[derive(Serialize, Deserialize)]
struct Cached {
    fetched_at: u64,
    body: String,
}

/// Đọc cache nếu còn hạn.
pub fn cache_get(dir: &Path, name: &str, ttl: Duration) -> Option<String> {
    let c: Cached = read_json(&cache_path(dir, name))?;
    (now_secs().saturating_sub(c.fetched_at) < ttl.as_secs()).then_some(c.body)
}

/// Đọc cache kể cả khi hết hạn (dùng khi mạng lỗi).
pub fn cache_get_stale(dir: &Path, name: &str) -> Option<String> {
    read_json::<Cached>(&cache_path(dir, name)).map(|c| c.body)
}

pub fn cache_put(dir: &Path, name: &str, body: &str) {
    let _ = write_json(
        &cache_path(dir, name),
        &Cached {
            fetched_at: now_secs(),
            body: body.to_string(),
        },
    );
}

fn cache_path(dir: &Path, name: &str) -> PathBuf {
    dir.join("cache").join(format!("{name}.json"))
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HistoryEntry {
    pub at: u64,
    pub game: runeglass_parser::Game,
    pub name: String,
    pub base_type: String,
    pub rarity: runeglass_parser::Rarity,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cache_roundtrip_and_expiry() {
        let dir = std::env::temp_dir().join(format!("runeglass-test-{}", now_secs()));
        cache_put(&dir, "stats-poe2", "{}");
        assert_eq!(
            cache_get(&dir, "stats-poe2", Duration::from_secs(60)).as_deref(),
            Some("{}")
        );
        assert_eq!(cache_get(&dir, "stats-poe2", Duration::ZERO), None);
        assert_eq!(cache_get_stale(&dir, "stats-poe2").as_deref(), Some("{}"));
        let _ = std::fs::remove_dir_all(dir);
    }
}
