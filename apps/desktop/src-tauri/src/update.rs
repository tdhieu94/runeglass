//! Tự động cập nhật qua GitHub Releases (tauri-plugin-updater).
//! Bản cập nhật được ký bằng khoá riêng của dự án; app chỉ cài bản có chữ ký khớp
//! khoá công khai trong tauri.conf.json. Chỉ kiểm tra khi người dùng bấm nút.

use serde::Serialize;
use tauri::AppHandle;
use tauri_plugin_updater::UpdaterExt;

#[derive(Serialize)]
pub struct UpdateInfo {
    pub current: String,
    pub available: Option<String>,
    pub notes: Option<String>,
}

#[tauri::command]
pub async fn update_check(app: AppHandle) -> Result<UpdateInfo, String> {
    let current = app.package_info().version.to_string();
    let update = app
        .updater()
        .map_err(|e| e.to_string())?
        .check()
        .await
        .map_err(|e| {
            log::warn!("kiểm tra cập nhật lỗi: {e}");
            e.to_string()
        })?;
    Ok(UpdateInfo {
        current,
        available: update.as_ref().map(|u| u.version.clone()),
        notes: update.and_then(|u| u.body),
    })
}

#[tauri::command]
pub async fn update_install(app: AppHandle) -> Result<(), String> {
    let Some(update) = app
        .updater()
        .map_err(|e| e.to_string())?
        .check()
        .await
        .map_err(|e| e.to_string())?
    else {
        return Ok(());
    };
    log::info!("cài bản cập nhật {}", update.version);
    update
        .download_and_install(|_, _| {}, || {})
        .await
        .map_err(|e| {
            log::error!("cài cập nhật lỗi: {e}");
            e.to_string()
        })?;
    app.restart();
}
