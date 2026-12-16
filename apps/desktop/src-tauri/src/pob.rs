//! Import build từ Path of Building. Chỉ chạy khi người dùng bấm Import:
//! giải mã mã chia sẻ, hoặc tải mã thô từ link pobb.in / pastebin / poe.ninja.
//! Không gọi tới máy chủ GGG, không tương tác với game.

use crate::{store, AppState};
use runeglass_pob::Build;
use std::time::Duration;

pub async fn import(state: &AppState, input: &str) -> Result<Build, String> {
    let input = input.trim();
    let code = match runeglass_pob::raw_url(input) {
        Some(url) => {
            log::info!("tải mã PoB từ {url}");
            let resp = state
                .http
                .get(&url)
                .timeout(Duration::from_secs(15))
                .send()
                .await
                .map_err(|e| format!("không tải được link: {e}"))?;
            if !resp.status().is_success() {
                return Err(format!("link trả về {}", resp.status()));
            }
            resp.text().await.map_err(|e| e.to_string())?
        }
        None if input.starts_with("http") => {
            return Err("chỉ hỗ trợ link pobb.in, pastebin.com và poe.ninja/pob".into())
        }
        None => input.to_string(),
    };
    let build = runeglass_pob::parse_code(&code).map_err(|e| e.to_string())?;
    let _ = store::write_json(&state.paths.build_file, &build);
    *state.build.lock().unwrap() = Some(build.clone());
    Ok(build)
}
