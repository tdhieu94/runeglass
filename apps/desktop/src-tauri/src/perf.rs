//! Giảm RAM khi cửa sổ không hiển thị và đo tài nguyên của chính Runeglass.

use serde::Serialize;
use std::sync::Mutex;
use std::time::Instant;

/// Báo WebView2 giảm bộ nhớ (low) khi cửa sổ ẩn/thu nhỏ, trở lại bình thường khi hiện.
/// WebView2 sẽ trả bớt bộ nhớ cho hệ thống; nội dung trang vẫn giữ nguyên.
pub fn set_low_memory(w: &tauri::WebviewWindow, low: bool) {
    #[cfg(windows)]
    {
        let _ = w.with_webview(move |pw| unsafe {
            use webview2_com::Microsoft::Web::WebView2::Win32::{
                ICoreWebView2_19, COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW,
                COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL,
            };
            use windows_core::Interface;
            let level = if low {
                COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW
            } else {
                COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL
            };
            if let Ok(core) = pw.controller().CoreWebView2() {
                if let Ok(c19) = core.cast::<ICoreWebView2_19>() {
                    let _ = c19.SetMemoryUsageTargetLevel(level);
                }
            }
        });
    }
    #[cfg(not(windows))]
    {
        let _ = (w, low);
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct PerfStats {
    pub memory_mb: f64,
    /// % CPU trung bình kể từ lần đo trước (100% = một nhân).
    pub cpu_pct: Option<f64>,
    pub processes: u32,
    /// RAM của worker PoB (đã tính trong memory_mb), None khi PoB không chạy.
    pub pob_mb: Option<f64>,
    /// Số cửa sổ WebView đang tồn tại (mỗi cửa sổ có tiến trình hiển thị riêng).
    pub windows: u32,
}

#[derive(Default)]
pub struct PerfSampler {
    last: Mutex<Option<(Instant, u64)>>,
}

impl PerfSampler {
    pub fn sample(&self, pob_pid: Option<u32>, windows: u32) -> Option<PerfStats> {
        let u = runeglass_gamewin::usage::self_usage()?;
        let now = Instant::now();
        let mut last = self.last.lock().unwrap();
        let cpu_pct = last.and_then(|(t, cpu)| {
            let wall = now.duration_since(t).as_secs_f64();
            (wall > 0.2).then(|| u.cpu_100ns.saturating_sub(cpu) as f64 / 1e7 / wall * 100.0)
        });
        *last = Some((now, u.cpu_100ns));
        Some(PerfStats {
            memory_mb: u.working_set as f64 / 1_048_576.0,
            cpu_pct,
            processes: u.processes,
            pob_mb: pob_pid
                .and_then(runeglass_gamewin::usage::process_memory)
                .map(|b| b as f64 / 1_048_576.0),
            windows,
        })
    }
}
