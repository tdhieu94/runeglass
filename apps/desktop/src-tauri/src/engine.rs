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
        // PoB đang tính (giữ khoá) thì coi như đang chạy, không chờ.
        running: state
            .engine
            .inner
            .try_lock()
            .map(|g| g.is_some())
            .unwrap_or(true),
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

/// Lúc mở app: nếu PoB có bản mới thì tự cập nhật (chỉ tải các file đã đổi).
pub fn update_on_start(app: AppHandle) {
    tauri::async_runtime::spawn(async move {
        let (dir, http) = {
            let state = app.state::<AppState>();
            (state.paths.engine_dir.clone(), state.http.clone())
        };
        match install::update_available(&http, &dir).await {
            Ok(Some(v)) => {
                log::info!("PoB có bản mới ({v}), tự cập nhật");
                match install(&app).await {
                    Ok(i) => {
                        let _ = app.emit_to("main", "pob-engine-updated", &i);
                    }
                    Err(e) => log::warn!("tự cập nhật PoB lỗi: {e}"),
                }
            }
            Ok(None) => {}
            Err(e) => log::warn!("không kiểm tra được bản PoB mới: {e}"),
        }
    });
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

/// PID của worker PoB đang chạy (không chờ nếu engine đang bận).
pub fn worker_pid(state: &AppState) -> Option<u32> {
    let slot = state.engine.inner.try_lock().ok()?;
    slot.as_ref().map(|(e, _)| e.pid())
}

/// Tắt worker khi không dùng trong 5 phút để trả RAM.
pub fn reap_idle(app: AppHandle) {
    std::thread::spawn(move || loop {
        std::thread::sleep(Duration::from_secs(30));
        let state = app.state::<AppState>();
        // Đang chơi (cửa sổ game ở trước) và bật "giữ PoB chạy": không tắt, để Ctrl+D so đồ nhanh.
        let keep = state.settings.lock().unwrap().pob_keep_warm
            && runeglass_gamewin::foreground_game().is_some();
        let mut slot = state.engine.inner.lock().unwrap();
        if keep {
            if let Some((_, last)) = slot.as_mut() {
                *last = Instant::now();
            }
        } else if matches!(&*slot, Some((_, last)) if last.elapsed() > IDLE) {
            log::info!("engine PoB rảnh {} phút, tắt", IDLE.as_secs() / 60);
            *slot = None;
        }
    });
}

/// Số liệu trang nhân vật của build đã import: PoB tính lại chỉ số và DPS từng kỹ năng,
/// và cho tên các node không có trên bản đồ cây (thưởng quest).
pub async fn character(app: &AppHandle) -> Result<runeglass_pobengine::CharacterCalc, String> {
    let xml = crate::pob::saved_xml(&app.state::<AppState>())?;
    let index = &runeglass_buildgen::data::graph().index;
    let mut nodes = runeglass_pob::character::parse(&xml)
        .map_err(|e| e.to_string())?
        .nodes;
    nodes.retain(|n| !index.contains_key(n));
    with_engine(app, move |e| e.character(&xml, &nodes)).await
}

/// Một lần chấm điểm, lưu để so với lần sau.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ScorePoint {
    pub at: u64,
    pub total: f64,
    pub level: u32,
    pub dps: f64,
    pub ehp: f64,
    #[serde(default)]
    pub skill: Option<String>,
    #[serde(default)]
    pub ascendancy: Option<String>,
}

#[derive(Serialize)]
pub struct BuildScore {
    pub score: runeglass_buildscore::Score,
    pub report: runeglass_buildscore::Report,
    /// Lần chấm trước của cùng build (cùng ascendancy và kỹ năng chính).
    pub previous: Option<ScorePoint>,
    pub at: u64,
}

const SCORE_HISTORY_MAX: usize = 30;

/// Chấm điểm build đã import bằng PoB trên máy; lưu lại để lần sau thấy tiến hay lùi.
pub async fn score_imported(app: &AppHandle) -> Result<BuildScore, String> {
    let state = app.state::<AppState>();
    let xml = std::fs::read_to_string(&state.paths.build_xml_file)
        .map_err(|_| "chưa import build PoB (hoặc cần import lại)".to_string())?;
    let json = with_engine(app, move |e| e.report(&xml)).await?;
    let report: runeglass_buildscore::Report =
        serde_json::from_str(&json).map_err(|e| format!("kết quả PoB lạ: {e}"))?;
    let score = runeglass_buildscore::score(&report);
    let at = crate::store::now_secs();
    let file = state
        .paths
        .build_xml_file
        .with_file_name("score_history.json");
    let mut hist: Vec<ScorePoint> = crate::store::read_json(&file).unwrap_or_default();
    let previous = hist
        .iter()
        .rev()
        .find(|p| p.skill == report.skill && p.ascendancy == report.ascendancy)
        .cloned();
    hist.push(ScorePoint {
        at,
        total: score.total,
        level: report.level,
        dps: report.dps,
        ehp: report.ehp,
        skill: report.skill.clone(),
        ascendancy: report.ascendancy.clone(),
    });
    let excess = hist.len().saturating_sub(SCORE_HISTORY_MAX);
    hist.drain(..excess);
    if let Err(e) = crate::store::write_json(&file, &hist) {
        log::warn!("không lưu được lịch sử điểm build: {e}");
    }
    log::info!("chấm điểm build: {} (level {})", score.total, report.level);
    Ok(BuildScore {
        score,
        report,
        previous,
        at,
    })
}

/// Hệ số DPS/EHP khi đo giá trị dòng mod: "balanced" như PoB mặc định, hoặc nghiêng một phía.
fn weight_goal(goal: &str) -> (f64, f64) {
    match goal {
        "offence" => (1.0, 0.2),
        "defence" => (0.3, 1.0),
        _ => (1.0, 0.5),
    }
}

#[derive(serde::Serialize, serde::Deserialize)]
struct WeightsCache {
    key: String,
    weights: runeglass_buildscore::weights::Weights,
}

fn weights_key(xml: &str, goal: &str) -> String {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    xml.hash(&mut h);
    format!("{goal}-{:016x}-{}", h.finish(), env!("CARGO_PKG_VERSION"))
}

/// Trọng số dòng mod cho từng ô của build đã import. Lưu theo build + mục tiêu, nên lần sau có ngay;
/// `refresh` = tính lại (ví dụ sau khi PoB cập nhật).
pub async fn slot_weights(
    app: &AppHandle,
    goal: String,
    refresh: bool,
) -> Result<runeglass_buildscore::weights::Weights, String> {
    let state = app.state::<AppState>();
    let xml = std::fs::read_to_string(&state.paths.build_xml_file)
        .map_err(|_| "chưa import build PoB (tab Build)".to_string())?;
    let file = state
        .paths
        .build_xml_file
        .with_file_name("slot_weights.json");
    let key = weights_key(&xml, &goal);
    if !refresh {
        if let Some(c) = crate::store::read_json::<WeightsCache>(&file).filter(|c| c.key == key) {
            return Ok(c.weights);
        }
    }
    let (dps, ehp) = weight_goal(&goal);
    let t = Instant::now();
    let json = with_engine(app, move |e| e.slot_weights(&xml, dps, ehp)).await?;
    let weights: runeglass_buildscore::weights::Weights =
        serde_json::from_str(&json).map_err(|e| format!("kết quả PoB lạ: {e}"))?;
    log::info!(
        "tính dòng cần tìm cho {} ô trong {:?}",
        weights.slots.len(),
        t.elapsed()
    );
    if let Err(e) = crate::store::write_json(
        &file,
        &WeightsCache {
            key,
            weights: weights.clone(),
        },
    ) {
        log::warn!("không lưu được dòng cần tìm: {e}");
    }
    Ok(weights)
}

#[derive(serde::Deserialize)]
struct RawSlot {
    slot: String,
    #[serde(default)]
    equipped: Option<String>,
    stats: runeglass_buildscore::Report,
}

#[derive(serde::Deserialize)]
struct RawCompare {
    item: String,
    base: runeglass_buildscore::Report,
    #[serde(default)]
    slots: Vec<RawSlot>,
}

#[derive(Serialize)]
pub struct FitSlot {
    pub slot: String,
    pub equipped: Option<String>,
    pub stats: runeglass_buildscore::Report,
    pub fit: runeglass_buildscore::fit::Fit,
    /// Dòng mod cần tìm cho ô này (để gắn nhãn Cần / Có ích / Thừa).
    pub weights: Option<runeglass_buildscore::weights::SlotWeights>,
}

#[derive(Serialize)]
pub struct ItemFit {
    pub item: String,
    pub base: runeglass_buildscore::Report,
    pub slots: Vec<FitSlot>,
    /// Ô lợi nhất khi mặc món này.
    pub best: Option<usize>,
}

/// Món đồ vừa Ctrl+D có hợp build đã import không: PoB tính build khi thay món vào từng ô
/// mặc được, chấm thay đổi, kèm dòng cần tìm của ô (tính một lần rồi lưu theo build).
/// Chỉ dùng chữ đã đọc từ clipboard lúc bấm phím; không đọc thêm gì từ game.
pub async fn item_fit(app: &AppHandle) -> Result<ItemFit, String> {
    let state = app.state::<AppState>();
    let (game, text) = state
        .last_item
        .lock()
        .unwrap()
        .clone()
        .ok_or_else(|| "chưa có món đồ nào (bấm Ctrl+D trên món đồ trước)".to_string())?;
    if game != runeglass_parser::Game::Poe2 {
        return Err("kiểm tra đồ hiện chỉ hỗ trợ PoE2".into());
    }
    let xml = std::fs::read_to_string(&state.paths.build_xml_file)
        .map_err(|_| "chưa import build PoB (tab Build)".to_string())?;
    let json = with_engine(app, move |e| e.compare_item_raw(&xml, &text)).await?;
    let raw: RawCompare =
        serde_json::from_str(&json).map_err(|e| format!("kết quả PoB lạ: {e}"))?;
    let weights = match cached_weights(app) {
        Some(w) => Some(w),
        None if raw.slots.is_empty() => None,
        None => slot_weights(app, "balanced".into(), false).await.ok(),
    };
    let slots: Vec<FitSlot> = raw
        .slots
        .into_iter()
        .map(|s| FitSlot {
            fit: runeglass_buildscore::fit::fit(&raw.base, &s.stats, 1.0),
            weights: weights
                .as_ref()
                .and_then(|w| w.slots.iter().find(|x| x.slot == s.slot).cloned()),
            slot: s.slot,
            equipped: s.equipped,
            stats: s.stats,
        })
        .collect();
    let best = slots
        .iter()
        .enumerate()
        .max_by(|a, b| a.1.fit.delta.total_cmp(&b.1.fit.delta))
        .map(|(i, _)| i);
    Ok(ItemFit {
        item: raw.item,
        base: raw.base,
        slots,
        best,
    })
}

/// Dòng cần tìm đã lưu cho đúng build đang import (mục tiêu nào cũng được).
fn cached_weights(app: &AppHandle) -> Option<runeglass_buildscore::weights::Weights> {
    let state = app.state::<AppState>();
    let xml = std::fs::read_to_string(&state.paths.build_xml_file).ok()?;
    let file = state
        .paths
        .build_xml_file
        .with_file_name("slot_weights.json");
    let c: WeightsCache = crate::store::read_json(&file)?;
    let want = weights_key(&xml, "");
    // Khoá = "<mục tiêu>-<băm build>-<phiên bản>": bỏ phần mục tiêu khi so.
    let tail = |k: &str| k.split_once('-').map(|x| x.1.to_string());
    (tail(&c.key) == tail(&want)).then_some(c.weights)
}

/// "Đã mặc món này": thay món vừa Ctrl+D vào ô `slot` của build đã lưu (PoB ghi lại XML).
pub async fn equip_last_item(
    app: &AppHandle,
    slot: String,
) -> Result<runeglass_pob::Build, String> {
    let state = app.state::<AppState>();
    let (game, text) = state
        .last_item
        .lock()
        .unwrap()
        .clone()
        .ok_or_else(|| "chưa có món đồ nào".to_string())?;
    if game != runeglass_parser::Game::Poe2 {
        return Err("chỉ hỗ trợ PoE2".into());
    }
    let xml = std::fs::read_to_string(&state.paths.build_xml_file)
        .map_err(|_| "chưa import build PoB (tab Build)".to_string())?;
    let s = slot.clone();
    let new_xml = with_engine(app, move |e| e.equip_item(&xml, &text, &s)).await?;
    let build = replace_build(app, &new_xml)?;
    log::info!("đã thay món vào ô {slot} của build đã lưu");
    Ok(build)
}

/// So sánh món đồ kiểm giá gần nhất với đồ đang mặc trong build đã import.
pub async fn compare_last_item(
    app: &AppHandle,
) -> Result<runeglass_pobengine::ItemCompare, String> {
    let state = app.state::<AppState>();
    let (game, text) = state
        .last_item
        .lock()
        .unwrap()
        .clone()
        .ok_or_else(|| "chưa có món đồ nào (bấm Ctrl+D trên món đồ trước)".to_string())?;
    if game != runeglass_parser::Game::Poe2 {
        return Err("so sánh đồ hiện chỉ hỗ trợ PoE2".into());
    }
    let xml = std::fs::read_to_string(&state.paths.build_xml_file)
        .map_err(|_| "chưa import build PoB (tab Build)".to_string())?;
    with_engine(app, move |e| e.compare_item(&xml, &text)).await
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
    req["support_pool"] = runeglass_buildgen::support_pool(b.level).into();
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

/// Thời gian tối ưu support, aura, skill phụ và cây; phần chọn trang bị chạy tới khi xong.
const FULL_SECONDS: usize = 12;

/// Dựng build đầy đủ (trang bị, aura, skill phụ...) từ skill người chơi chọn, giống build có sẵn.
pub async fn full_build(
    app: &AppHandle,
    req: runeglass_buildgen::Request,
) -> Result<runeglass_buildgen::lab::Card, String> {
    use runeglass_buildgen::{data, generate, lab};
    let base = generate(&req).map_err(|e| e.to_string())?;
    let tags = data::gems()
        .get(&base.main_skill.id)
        .map(|g| g.tags.clone())
        .unwrap_or_default();
    let t = Instant::now();
    let mut entry = with_engine(app, move |e| {
        runeglass_pobengine::lab::build(e, &base, &tags, FULL_SECONDS)
    })
    .await?;
    entry.doubtful = lab::suspicious(&entry.class, entry.dps);
    log::info!("dựng build đầy đủ trong {:?}", t.elapsed());
    lab::card(0, &entry).ok_or_else(|| "build không có skill chính".to_string())
}

/// Số kỹ năng tối đa thử khi gợi ý (mỗi kỹ năng PoB tính khoảng 0,5 giây).
const SUGGEST_MAX: usize = 120;
/// Kỹ năng nổ xác: PoB giả định luôn có xác to nên DPS bị thổi phồng, không đưa vào gợi ý.
const SUGGEST_SKIP_TAGS: &[&str] = &["detonator"];
const SUGGEST_TOP: usize = 5;

#[derive(Serialize)]
pub struct Suggestion {
    pub skill: runeglass_buildgen::SkillInfo,
    pub stats: Stats,
    pub score: f64,
}

#[derive(Clone, Serialize)]
struct SuggestProgress {
    done: usize,
    total: usize,
}

fn score(s: &Stats, w: f64) -> f64 {
    w * (s.dps.max(0.0) + 1.0).ln() + (1.0 - w) * (s.ehp.max(0.0) + 1.0).ln()
}

pub async fn suggest(
    app: &AppHandle,
    class: &str,
    ascendancy: &str,
    stage: runeglass_buildgen::Stage,
) -> Result<Vec<Suggestion>, String> {
    use runeglass_buildgen::{generate, pob_request, skills_for, Request};
    let skills: Vec<_> = skills_for(class, Some(stage))
        .map_err(|e| e.to_string())?
        .into_iter()
        .filter(|s| s.fits_class)
        .filter(|s| {
            !s.tags
                .iter()
                .any(|t| SUGGEST_SKIP_TAGS.contains(&t.as_str()))
        })
        .take(SUGGEST_MAX)
        .collect();
    let total = skills.len();
    let w = stage.weight();
    let t = Instant::now();
    let mut out = Vec::new();
    for (i, skill) in skills.into_iter().enumerate() {
        let req = Request {
            class: class.into(),
            ascendancy: ascendancy.into(),
            main_skill: skill.id.clone(),
            level: stage.level(),
            defence: None,
        };
        let r = match generate(&req) {
            Ok(b) => {
                let json = serde_json::to_string(&pob_request(&b)).map_err(|e| e.to_string())?;
                with_engine(app, move |e| e.calc_gen(&json)).await
            }
            Err(e) => Err(e.to_string()),
        };
        let _ = app.emit_to(
            "main",
            "buildgen-suggest-progress",
            SuggestProgress { done: i + 1, total },
        );
        match r {
            Ok(stats) if stats.dps <= 0.0 => log::info!("gợi ý: bỏ {} (DPS 0)", skill.name),
            Ok(mut stats) => {
                stats.xml = None;
                let score = score(&stats, w);
                out.push(Suggestion {
                    skill,
                    stats,
                    score,
                });
            }
            // Một kỹ năng lỗi không làm hỏng cả danh sách; lỗi engine thì dừng.
            Err(e) if e.contains("chưa cài") || e.contains("đang cài") => return Err(e),
            Err(e) => log::warn!("gợi ý: bỏ {} ({e})", skill.name),
        }
    }
    out.sort_by(|a, b| b.score.total_cmp(&a.score));
    out.truncate(SUGGEST_TOP);
    log::info!(
        "gợi ý build {class}/{ascendancy} {stage:?}: {total} kỹ năng trong {:?}",
        t.elapsed()
    );
    Ok(out)
}

/// Mã chia sẻ Path of Building của build tự tạo, để dán vào PoB trên máy (Import from code)
/// và xem đầy đủ cây passive, gem, phép tính.
pub async fn pob_code(app: &AppHandle, b: runeglass_buildgen::Generated) -> Result<String, String> {
    let json =
        serde_json::to_string(&runeglass_buildgen::pob_request(&b)).map_err(|e| e.to_string())?;
    let s = with_engine(app, move |e| e.calc_gen(&json)).await?;
    let xml = s.xml.ok_or("PoB không trả về XML")?;
    Ok(runeglass_pob::encode_xml(&xml))
}

// ===== Gợi ý chỉnh build đã import (passive + support) =====

/// Số lần đổi passive tối đa mỗi lần gợi ý (mỗi lần = vài điểm passive).
const TWEAK_MAX_STEPS: u32 = 8;

#[derive(Debug, Clone, Serialize, serde::Deserialize)]
pub struct TweakStep {
    /// "passive" hoặc "support".
    pub kind: String,
    #[serde(default)]
    pub add: Vec<String>,
    #[serde(default)]
    pub remove: Vec<String>,
    #[serde(default)]
    pub from: Option<String>,
    #[serde(default)]
    pub to: Option<String>,
    pub after: Stats,
}

#[derive(serde::Deserialize)]
struct RawTweak {
    before: Stats,
    after: Stats,
    #[serde(default)]
    steps: Vec<TweakStep>,
    #[serde(default)]
    xml: Option<String>,
}

/// Bản build sau khi đổi, chờ người dùng bấm áp dụng.
#[derive(serde::Serialize, serde::Deserialize)]
struct PendingTweak {
    /// Băm build.xml lúc gợi ý: build đổi rồi thì bản này không còn đúng.
    source: String,
    xml: String,
}

#[derive(Serialize)]
pub struct BuildTweak {
    pub before: Stats,
    pub after: Stats,
    pub steps: Vec<TweakStep>,
    /// Có bản build trước lần áp dụng gần nhất để hoàn tác.
    pub can_undo: bool,
}

fn tweak_files(state: &AppState) -> (PathBuf, PathBuf) {
    let dir = &state.paths.build_xml_file;
    (
        dir.with_file_name("build_tweak.json"),
        dir.with_file_name("build_prev.xml"),
    )
}

fn source_key(xml: &str) -> String {
    weights_key(xml, "tweak")
}

/// Gợi ý đổi passive và support cho build đã import, theo mục tiêu. Không ghi đè build:
/// bản sau khi đổi được giữ riêng cho tới khi người dùng bấm áp dụng.
pub async fn suggest_tweaks(app: &AppHandle, goal: Goal) -> Result<BuildTweak, String> {
    let state = app.state::<AppState>();
    let xml = std::fs::read_to_string(&state.paths.build_xml_file)
        .map_err(|_| "chưa import build PoB (tab Build)".to_string())?;
    let level = state
        .build
        .lock()
        .unwrap()
        .as_ref()
        .map(|b| b.level)
        .unwrap_or(100);
    let source = source_key(&xml);
    let req = serde_json::json!({
        "xml": xml,
        "weight": goal.weight(),
        "seconds": OPTIMIZE_SECONDS,
        "support_pool": runeglass_buildgen::support_pool(level),
        "max_steps": TWEAK_MAX_STEPS,
    })
    .to_string();
    let t = Instant::now();
    let json = with_engine(app, move |e| e.suggest_build(&req)).await?;
    let raw: RawTweak = serde_json::from_str(&json).map_err(|e| format!("kết quả PoB lạ: {e}"))?;
    log::info!(
        "gợi ý chỉnh build {:?}: {} bước, {:?}; DPS {:.0} -> {:.0}, EHP {:.0} -> {:.0}",
        goal,
        raw.steps.len(),
        t.elapsed(),
        raw.before.dps,
        raw.after.dps,
        raw.before.ehp,
        raw.after.ehp
    );
    let (pending, prev) = tweak_files(&state);
    match raw.xml {
        Some(x) if !raw.steps.is_empty() => {
            crate::store::write_json(&pending, &PendingTweak { source, xml: x })
                .map_err(|e| e.to_string())?;
        }
        _ => {
            let _ = std::fs::remove_file(&pending);
        }
    }
    Ok(BuildTweak {
        before: raw.before,
        after: raw.after,
        steps: raw.steps,
        can_undo: prev.exists(),
    })
}

fn pending_tweak(state: &AppState) -> Result<PendingTweak, String> {
    let (pending, _) = tweak_files(state);
    let p: PendingTweak =
        crate::store::read_json(&pending).ok_or("chưa có gợi ý nào (bấm Gợi ý trước)")?;
    let cur = std::fs::read_to_string(&state.paths.build_xml_file).unwrap_or_default();
    if p.source != source_key(&cur) {
        return Err("build đã đổi từ lúc gợi ý, hãy bấm Gợi ý lại".into());
    }
    Ok(p)
}

/// Ghi XML mới làm build đã lưu (build.xml + build.json) và báo cửa sổ chính.
fn replace_build(app: &AppHandle, xml: &str) -> Result<runeglass_pob::Build, String> {
    let state = app.state::<AppState>();
    let build = runeglass_pob::parse_xml(xml).map_err(|e| e.to_string())?;
    std::fs::write(&state.paths.build_xml_file, xml).map_err(|e| e.to_string())?;
    let _ = crate::store::write_json(&state.paths.build_file, &build);
    *state.build.lock().unwrap() = Some(build.clone());
    let _ = app.emit_to("main", "pob-build-changed", &build);
    Ok(build)
}

/// Áp dụng gợi ý vào build đã lưu; giữ bản cũ để hoàn tác.
pub fn apply_tweak(app: &AppHandle) -> Result<runeglass_pob::Build, String> {
    let state = app.state::<AppState>();
    let p = pending_tweak(&state)?;
    let (pending, prev) = tweak_files(&state);
    std::fs::copy(&state.paths.build_xml_file, &prev).map_err(|e| e.to_string())?;
    let build = replace_build(app, &p.xml)?;
    let _ = std::fs::remove_file(&pending);
    log::info!("đã áp dụng gợi ý chỉnh build");
    Ok(build)
}

/// Quay lại build trước lần áp dụng gần nhất.
pub fn undo_tweak(app: &AppHandle) -> Result<runeglass_pob::Build, String> {
    let state = app.state::<AppState>();
    let (pending, prev) = tweak_files(&state);
    let xml = std::fs::read_to_string(&prev).map_err(|_| "không có bản để hoàn tác".to_string())?;
    let build = replace_build(app, &xml)?;
    let _ = std::fs::remove_file(&prev);
    let _ = std::fs::remove_file(&pending);
    Ok(build)
}

/// Mã PoB của build sau khi đổi, để dán vào PoB (Import from code) xem kỹ trước khi làm theo.
pub fn tweak_code(app: &AppHandle) -> Result<String, String> {
    let state = app.state::<AppState>();
    Ok(runeglass_pob::encode_xml(&pending_tweak(&state)?.xml))
}
