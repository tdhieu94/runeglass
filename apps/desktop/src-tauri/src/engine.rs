//! Path of Building (PoE2) chạy ngầm để tính DPS/EHP/kháng.
//! Người dùng tự bấm cài (~38 MB tải từ GitHub của PoB, kiểm SHA-1 từng file).
//! Worker là chính Runeglass chạy với `--pob-worker`, chỉ tính toán: không mạng,
//! không đọc/ghi file game, không tương tác với game. Tự tắt sau 5 phút không dùng.

use crate::AppState;
use runeglass_pobengine::install::{self, Installed};
use runeglass_pobengine::{Engine, EngineError, Stats};
use serde::Serialize;
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter, Manager};

const IDLE: Duration = Duration::from_secs(5 * 60);

#[derive(Default)]
pub struct EngineSlot {
    inner: Mutex<Option<(Engine, Instant)>>,
    installing: Mutex<bool>,
}

#[derive(Serialize)]
pub struct EngineStatus {
    pub installed: Option<Installed>,
    pub running: bool,
    pub installing: bool,
}

pub fn status(state: &AppState) -> EngineStatus {
    EngineStatus {
        installed: install::installed(&state.paths.engine_dir),
        running: state.engine.inner.lock().unwrap().is_some(),
        installing: *state.engine.installing.lock().unwrap(),
    }
}

/// Tắt worker (nếu đang chạy).
pub fn stop(state: &AppState) {
    if state.engine.inner.lock().unwrap().take().is_some() {
        log::info!("tắt engine PoB");
    }
}

pub async fn install(app: &AppHandle) -> Result<Installed, String> {
    let state = app.state::<AppState>();
    {
        let mut busy = state.engine.installing.lock().unwrap();
        if *busy {
            return Err("đang cài engine".into());
        }
        *busy = true;
    }
    // Worker giữ lua51.dll: tắt trước khi thay file.
    stop(&state);
    let http = reqwest::Client::builder()
        .user_agent(runeglass_trade::user_agent(env!("CARGO_PKG_VERSION")))
        .connect_timeout(Duration::from_secs(15))
        .timeout(Duration::from_secs(120))
        .build()
        .map_err(|e| e.to_string());
    let dir = state.paths.engine_dir.clone();
    let r = match http {
        Ok(http) => {
            log::info!("cài engine PoB vào {}", dir.display());
            let a = app.clone();
            install::install(&http, &dir, move |p| {
                let _ = a.emit_to("main", "pob-engine-progress", p);
            })
            .await
            .map_err(|e| e.to_string())
        }
        Err(e) => Err(e),
    };
    *state.engine.installing.lock().unwrap() = false;
    match &r {
        Ok(i) => log::info!("đã cài engine PoB {} ({} file)", i.version, i.files),
        Err(e) => log::error!("cài engine PoB lỗi: {e}"),
    }
    r
}

pub fn remove(state: &AppState) -> Result<(), String> {
    stop(state);
    install::remove(&state.paths.engine_dir).map_err(|e| e.to_string())
}

fn exe() -> Result<PathBuf, String> {
    std::env::current_exe().map_err(|e| e.to_string())
}

/// Chạy `f` với worker (khởi động nếu chưa chạy). Chạy trên luồng riêng vì PoB mất vài giây.
pub async fn with_engine<T: Send + 'static>(
    app: &AppHandle,
    f: impl FnOnce(&mut Engine) -> Result<T, EngineError> + Send + 'static,
) -> Result<T, String> {
    let app = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let state = app.state::<AppState>();
        if *state.engine.installing.lock().unwrap() {
            return Err("đang cài engine, đợi chút".to_string());
        }
        let dir = &state.paths.engine_dir;
        if install::installed(dir).is_none() {
            return Err("chưa cài engine PoB".to_string());
        }
        let mut slot = state.engine.inner.lock().unwrap();
        if slot.is_none() {
            let t = Instant::now();
            let e = Engine::spawn(&exe()?, dir).map_err(|e| e.to_string())?;
            log::info!("khởi động engine PoB trong {:?}", t.elapsed());
            *slot = Some((e, Instant::now()));
        }
        let (engine, last) = slot.as_mut().unwrap();
        *last = Instant::now();
        let r = f(engine);
        // Worker chết hoặc trả lời hỏng: bỏ để lần sau khởi động lại.
        if let Err(EngineError::Io(e)) = &r {
            log::warn!("engine PoB lỗi, khởi động lại lần sau: {e}");
            *slot = None;
        }
        r.map_err(|e| e.to_string())
    })
    .await
    .map_err(|e| e.to_string())?
}

/// Tắt worker khi không dùng trong 5 phút để trả RAM.
pub fn reap_idle(app: AppHandle) {
    std::thread::spawn(move || loop {
        std::thread::sleep(Duration::from_secs(30));
        let state = app.state::<AppState>();
        let mut slot = state.engine.inner.lock().unwrap();
        if matches!(&*slot, Some((_, last)) if last.elapsed() > IDLE) {
            log::info!("engine PoB rảnh {} phút, tắt", IDLE.as_secs() / 60);
            *slot = None;
        }
    });
}

/// Chỉ số của build đã import (dùng XML gốc lưu lúc import).
pub async fn calc_imported(app: &AppHandle) -> Result<Stats, String> {
    let state = app.state::<AppState>();
    let xml = std::fs::read_to_string(&state.paths.build_xml_file)
        .map_err(|_| "chưa import build (hoặc cần import lại)".to_string())?;
    with_engine(app, move |e| e.calc_xml(&xml)).await
}

/// Chỉ số của build tự tạo (đã tối ưu hoặc chưa).
pub async fn calc_generated(
    app: &AppHandle,
    b: runeglass_buildgen::Generated,
) -> Result<Stats, String> {
    let json =
        serde_json::to_string(&runeglass_buildgen::pob_request(&b)).map_err(|e| e.to_string())?;
    let mut s = with_engine(app, move |e| e.calc_gen(&json)).await?;
    s.xml = None;
    Ok(s)
}

/// Mục tiêu tối ưu: trọng số giữa sát thương và phòng thủ.
#[derive(Debug, Clone, Copy, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Goal {
    Balanced,
    Offence,
    Defence,
}

impl Goal {
    fn weight(self) -> f64 {
        match self {
            Goal::Balanced => 0.5,
            Goal::Offence => 0.8,
            Goal::Defence => 0.2,
        }
    }
}

/// Thời gian tối ưu tối đa (giây CPU của PoB).
const OPTIMIZE_SECONDS: u32 = 20;

#[derive(Serialize)]
pub struct OptimizeResult {
    pub build: runeglass_buildgen::Generated,
    pub before: Stats,
    pub after: Stats,
    pub log: Vec<String>,
}

/// Tối ưu cây passive và support của build tự tạo bằng phép tính của PoB.
pub async fn optimize_generated(
    app: &AppHandle,
    b: runeglass_buildgen::Generated,
    goal: Goal,
) -> Result<OptimizeResult, String> {
    let mut req =
        serde_json::to_value(runeglass_buildgen::pob_request(&b)).map_err(|e| e.to_string())?;
    req["weight"] = goal.weight().into();
    req["seconds"] = OPTIMIZE_SECONDS.into();
    req["support_pool"] = runeglass_buildgen::support_pool().into();
    let json = req.to_string();
    let t = Instant::now();
    let mut o = with_engine(app, move |e| e.optimize(&json)).await?;
    log::info!(
        "tối ưu build {:?}: {} vòng, {} lần tính, {:?}; DPS {:.0} -> {:.0}, EHP {:.0} -> {:.0}",
        goal,
        o.rounds,
        o.evals,
        t.elapsed(),
        o.before.dps,
        o.after.dps,
        o.before.ehp,
        o.after.ehp
    );
    o.before.xml = None;
    o.after.xml = None;
    Ok(OptimizeResult {
        build: runeglass_buildgen::apply_optimized(&b, &o.nodes, &o.gems),
        before: o.before,
        after: o.after,
        log: o.log,
    })
}
