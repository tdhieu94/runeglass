//! Path of Building (PoE2) chạy ngầm để tính DPS/EHP/kháng.
//! Người dùng tự bấm cài (~38 MB tải từ GitHub của PoB, kiểm SHA-1 từng file).
//! Worker là chính Runeglass chạy với `--pob-worker`, chỉ tính toán: không mạng,
//! không đọc/ghi file game, không tương tác với game. Tự tắt sau 5 phút không dùng.

use crate::AppState;
use runeglass_buildgen::lab::GearPiece;
use runeglass_buildscore::fit::{self, Verdict, Warning};
use runeglass_pobengine::advise::{Aim, Call, FlaskPick, Upgrade};
use runeglass_pobengine::install::{self, Installed};
use runeglass_pobengine::{Engine, EngineError, Stats};
use runeglass_trade::shopping::{coverage, Coverage, Want};
use serde::Serialize;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Mutex, MutexGuard, TryLockError};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter, Manager};

const IDLE: Duration = Duration::from_secs(5 * 60);

type Worker = Option<(Engine, Instant)>;

#[derive(Default)]
pub struct EngineSlot {
    inner: Mutex<Worker>,
    /// PoB thứ hai, chỉ khởi động khi có việc ngắn (Ctrl+D) đến lúc `inner` bận việc lâu; hết việc lâu thì tắt để trả RAM.
    spare: Mutex<Worker>,
    /// Số việc lâu (Cố vấn, dựng build) đang chạy hoặc đang chờ `inner`.
    long: AtomicUsize,
    installing: Mutex<bool>,
    /// Các dòng của món đồ xem gần nhất (`item_fit`), để biết món vừa mặc có phải món cố vấn tìm không.
    last_lines: Mutex<Vec<String>>,
}

impl EngineSlot {
    /// Chỗ chạy cho một việc. Việc ngắn không bao giờ chờ việc lâu; hai việc ngắn thì chờ nhau.
    fn take(&self, long: bool) -> MutexGuard<'_, Worker> {
        if long {
            return self.inner.lock().unwrap();
        }
        match self.inner.try_lock() {
            Ok(slot) => slot,
            Err(TryLockError::WouldBlock) if self.long.load(Ordering::SeqCst) > 0 => {
                self.spare.lock().unwrap()
            }
            Err(_) => self.inner.lock().unwrap(),
        }
    }

    /// Báo có việc lâu, tính cả lúc còn chờ khoá, để việc ngắn tới sau không xếp hàng sau nó.
    fn long_job(&self) -> LongJob<'_> {
        self.long.fetch_add(1, Ordering::SeqCst);
        LongJob(self)
    }

    /// Tắt PoB thứ hai nếu không còn việc lâu nào và nó đang rảnh.
    fn drop_spare(&self) {
        if self.long.load(Ordering::SeqCst) == 0 {
            if let Ok(mut spare) = self.spare.try_lock() {
                if spare.take().is_some() {
                    log::info!("tắt engine PoB thứ hai");
                }
            }
        }
    }
}

struct LongJob<'a>(&'a EngineSlot);

impl Drop for LongJob<'_> {
    fn drop(&mut self) {
        self.0.long.fetch_sub(1, Ordering::SeqCst);
        self.0.drop_spare();
    }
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
    for slot in [&state.engine.inner, &state.engine.spare] {
        if slot.lock().unwrap().take().is_some() {
            log::info!("tắt engine PoB");
        }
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
/// Dành cho việc xong trong vài giây; đang có việc lâu thì chạy bằng PoB thứ hai thay vì chờ.
pub async fn with_engine<T: Send + 'static>(
    app: &AppHandle,
    f: impl FnOnce(&mut Engine) -> Result<T, EngineError> + Send + 'static,
) -> Result<T, String> {
    run_engine(app, false, f).await
}

/// Như `with_engine`, cho việc giữ PoB hàng chục giây trở lên (Cố vấn, dựng build đầy đủ).
async fn with_engine_long<T: Send + 'static>(
    app: &AppHandle,
    f: impl FnOnce(&mut Engine) -> Result<T, EngineError> + Send + 'static,
) -> Result<T, String> {
    run_engine(app, true, f).await
}

async fn run_engine<T: Send + 'static>(
    app: &AppHandle,
    long: bool,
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
        // Khai báo trước `slot` để khoá được nhả trước khi báo hết việc lâu.
        let _job = long.then(|| state.engine.long_job());
        let mut slot = state.engine.take(long);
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
        drop(slot);
        // Lúc hết việc lâu mà PoB thứ hai còn đang tính thì tắt ở đây.
        state.engine.drop_spare();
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
    let aim = aim(&app.state::<AppState>());
    with_engine(app, move |e| e.character(&xml, &nodes, &aim)).await
}

/// Băm build đã lưu: biết build có đổi từ lúc xem không.
fn source_key(xml: &str) -> String {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    xml.hash(&mut h);
    format!("{:016x}-{}", h.finish(), env!("CARGO_PKG_VERSION"))
}

/// Hướng build người chơi chọn. Nguồn duy nhất cho cố vấn, "Hợp build?" và danh sách đồ cần tìm.
fn aim(state: &AppState) -> Aim {
    state.settings.lock().unwrap().build_aim.clone()
}

/// Đồ cố vấn đề nghị cho build đã lưu. Còn dùng được sau khi áp dụng gem, passive hoặc thay từng món;
/// nhập build khác hay đổi hướng thì hết hiệu lực.
#[derive(Clone, Serialize, serde::Deserialize)]
pub struct Wants {
    aim: Aim,
    /// "Build đang theo" lúc xem.
    #[serde(default)]
    follow: Option<String>,
    pub level: u32,
    pub gear: Vec<Upgrade>,
    /// Flask và charm, chấm theo quy tắc riêng nên để riêng.
    #[serde(default)]
    pub flasks: Vec<FlaskPick>,
}

fn wants_file(state: &AppState) -> PathBuf {
    state.paths.build_xml_file.with_file_name("gear_wants.json")
}

pub fn wants(state: &AppState) -> Option<Wants> {
    crate::store::read_json::<Wants>(&wants_file(state))
        .filter(|w| w.aim == aim(state) && w.follow == crate::guide::follow_key(state))
        .filter(|w| !w.gear.is_empty() || !w.flasks.is_empty())
}

/// Build khác được nhập hoặc xoá: mọi thứ tính từ build cũ bỏ theo.
pub fn forget_build(state: &AppState) {
    let (pending, prev) = tweak_files(state);
    for f in [wants_file(state), pending, prev] {
        let _ = std::fs::remove_file(f);
    }
}

/// Jewel gắn ổ nào cũng được, nên so với mọi jewel đang tìm; đồ mặc thì so đúng ô.
fn wanted_for<'a>(w: &'a Wants, slot: &str, have: &[String]) -> Option<(&'a Upgrade, Coverage)> {
    let jewel = |s: &str| s.starts_with("Jewel ");
    w.gear
        .iter()
        .filter(|u| u.piece.slot == slot || jewel(slot) && jewel(&u.piece.slot))
        .map(|u| (u, coverage(&want_of(u), have)))
        // Bằng nhau thì lấy đúng ô.
        .max_by_key(|(u, c)| (c.hits, u.piece.slot == slot))
}

/// Vừa mặc `text` vào ô `slot`: flask hoặc charm này coi như đã có. Charm cùng loại ở ô nào cũng được.
fn settled(want: &GearPiece, slot: &str, text: &str) -> bool {
    text.contains(&want.base) && (want.slot == slot || want.kind == "Charm")
}

fn want_of(u: &Upgrade) -> Want {
    Want {
        slot: u.piece.slot.clone(),
        kind: u.piece.kind.clone(),
        base: u.piece.base.clone(),
        name: None,
        implicit: u.piece.implicit.clone(),
        mods: u.piece.mods.clone(),
    }
}

#[derive(Serialize)]
pub struct FitSlot {
    #[serde(flatten)]
    pub fit: runeglass_pobengine::advise::FitSlot,
    pub verdict: Verdict,
    pub warnings: Vec<Warning>,
    /// So với món cố vấn đề nghị cho ô này, nếu có.
    pub want: Option<Coverage>,
}

#[derive(Serialize)]
pub struct ItemFit {
    pub item: String,
    /// Hướng đã dùng: lựa chọn của người chơi và hướng PoB nhận ra.
    pub aim: Aim,
    pub direction: runeglass_pobengine::advise::Direction,
    pub base: runeglass_pobengine::advise::Snapshot,
    pub slots: Vec<FitSlot>,
    /// Ô lợi nhất khi mặc món này; `lines` tính cho ô đó.
    pub best: Option<usize>,
    /// Notable của dây chuyền đang đeo, đã tính như gắn lại lên dây mới.
    pub instilled: Vec<String>,
    /// Giả định trong các số của build đang mặc.
    pub assumes: runeglass_pobengine::advise::Assumes,
    pub lines: Vec<runeglass_pobengine::advise::FitLine>,
    pub craft: Option<runeglass_pobengine::advise::Craft>,
    /// Kết luận ở ô `best` dựa vào đâu, và các giả định đã thử.
    pub reason: Option<runeglass_pobengine::reason::Reason>,
    pub tested: Vec<runeglass_pobengine::reason::Tested>,
    /// Cố vấn đã xem build này theo hướng đang chọn.
    pub advised: bool,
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
    let (s, worn) = (slot.clone(), text.clone());
    let new_xml = with_engine(app, move |e| e.equip_item(&xml, &text, &s)).await?;
    let build = replace_build(app, &new_xml)?;
    // Đã có món cố vấn đề nghị cho ô này thì thôi tìm; món khác thì vẫn tìm tiếp.
    if let Some(mut w) = wants(&state) {
        let have = state.engine.last_lines.lock().unwrap().clone();
        let got = wanted_for(&w, &slot, &have)
            .filter(|(_, c)| c.wanted)
            .map(|(u, _)| u.piece.slot.clone());
        if let Some(got) = got {
            w.gear.retain(|u| u.piece.slot != got);
        }
        w.flasks.retain(|f| !settled(&f.item.piece, &slot, &worn));
        for u in w.gear.iter_mut().filter(|u| u.piece.slot == slot) {
            u.replaces = None;
        }
        let _ = crate::store::write_json(&wants_file(&state), &w);
    }
    log::info!("đã thay món vào ô {slot} của build đã lưu");
    Ok(build)
}

/// Món đồ vừa Ctrl+D có hợp build đã import không: PoB tính build khi thay món vào từng ô mặc được,
/// chấm theo đúng hướng và cách đo của cố vấn, rồi so với món cố vấn đang tìm.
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
    let aim = aim(&state);
    let used = aim.clone();
    let raw = with_engine(app, move |e| {
        runeglass_pobengine::advise::item_fit(e, &xml, &text, &used)
    })
    .await?;
    let have: Vec<String> = raw.lines.iter().map(|l| l.text.clone()).collect();
    let wants = wants(&state);
    let base = report(raw.report)?;
    let mut slots = Vec::new();
    for mut s in raw.slots {
        let after = report(s.report.take())?;
        let warnings = fit::warnings(&base, &after);
        slots.push(FitSlot {
            verdict: fit::verdict(
                match s.call {
                    Call::Better => Verdict::Upgrade,
                    Call::Trade => Verdict::Trade,
                    Call::Same => Verdict::Same,
                    Call::Worse => Verdict::Worse,
                },
                &warnings,
            ),
            warnings,
            want: wants
                .as_ref()
                .and_then(|w| wanted_for(w, &s.slot, &have))
                .map(|(_, c)| c),
            fit: s,
        });
    }
    *state.engine.last_lines.lock().unwrap() = have;
    Ok(ItemFit {
        item: raw.item,
        aim,
        direction: raw.direction,
        base: raw.base,
        slots,
        best: raw.best,
        instilled: raw.instilled,
        assumes: raw.assumes,
        lines: raw.lines,
        craft: raw.craft,
        reason: raw.reason,
        tested: raw.tested,
        advised: wants.is_some(),
    })
}

fn report(v: serde_json::Value) -> Result<runeglass_buildscore::Report, String> {
    serde_json::from_value(v).map_err(|e| format!("kết quả PoB lạ: {e}"))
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

/// Thời gian tối ưu aura, skill phụ và cây cho mỗi điểm xuất phát; phần chọn trang bị và support chạy tới khi xong.
const FULL_SECONDS: usize = 12;

/// Dựng build đầy đủ (trang bị, aura, skill phụ...) từ skill người chơi chọn, giống build có sẵn.
pub async fn full_build(
    app: &AppHandle,
    req: runeglass_buildgen::Request,
    play: runeglass_buildgen::lab::Play,
) -> Result<runeglass_buildgen::lab::Card, String> {
    use runeglass_buildgen::{data, generate, lab};
    let base = generate(&req).map_err(|e| e.to_string())?;
    let tags = data::gems()
        .get(&base.main_skill.id)
        .map(|g| g.tags.clone())
        .unwrap_or_default();
    // Người chơi đã chọn kiểu phòng thủ thì giữ đúng kiểu đó.
    let fixed = req.defence.is_some();
    let t = Instant::now();
    let mut entry = with_engine_long(app, move |e| {
        runeglass_pobengine::lab::build(e, &base, &tags, FULL_SECONDS, fixed, play)
    })
    .await?;
    entry.doubtful = lab::suspicious(&entry.class, entry.dps);
    log::info!("dựng build đầy đủ trong {:?}", t.elapsed());
    lab::card(0, &entry).ok_or_else(|| "build không có skill chính".to_string())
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

// ===== Cố vấn cho build đã import =====

/// Mức trần cho phần gem, passive, aura và skill phụ, để app không treo; phần này dừng khi đã thử hết, và chạm trần thì màn hình
/// nói là chưa tìm hết (`Advice::cut`). Phần trang bị luôn chạy tới khi xong. giả định: advise_limit
const ADVISE_SECONDS: usize = 120;

/// Bản build sau khi đổi, chờ người dùng bấm áp dụng.
#[derive(serde::Serialize, serde::Deserialize)]
struct PendingTweak {
    /// Băm build.xml lúc gợi ý: build đổi rồi thì bản này không còn đúng.
    source: String,
    /// Sau các bước không cần mua đồ: bản dùng khi bấm áp dụng. None: không có bước nào.
    #[serde(default)]
    xml: Option<String>,
    /// Kèm cả đồ nên mua, để xem trong PoB.
    #[serde(default)]
    xml_full: Option<String>,
}

#[derive(Serialize)]
pub struct BuildAdvice {
    #[serde(flatten)]
    pub advice: runeglass_pobengine::advise::Advice,
    pub level: u32,
    /// Tên đích đã dùng ("Act 3, 4"); None khi không theo gì hoặc khác class.
    pub dest_name: Option<String>,
    /// Chỗ yếu của build đang dùng.
    pub findings: Vec<runeglass_buildscore::Finding>,
    /// Giá các rune và liquid emotion được nhắc tới; thứ chưa có giá thì không có mặt.
    pub prices: std::collections::BTreeMap<String, runeglass_trade::PriceRef>,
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

/// Xem build đã import, thử từng thay đổi rồi xếp thứ tự nên làm. Không ghi đè build:
/// bản sau khi đổi được giữ riêng cho tới khi người dùng bấm áp dụng.
/// `stage`: giai đoạn đang theo của guide (nếu theo guide).
pub async fn advise(app: &AppHandle, stage: Option<usize>) -> Result<BuildAdvice, String> {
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
    let aim = aim(&state);
    let used = aim.clone();
    let follow = crate::guide::follow_key(&state);
    let dest = crate::guide::destination(&state, stage, level);
    let dest_name = dest.as_ref().map(|d| d.name.clone());
    let t = Instant::now();
    let mut advice = with_engine_long(app, move |e| {
        runeglass_pobengine::advise::advise(e, &xml, level, &used, dest.as_ref(), ADVISE_SECONDS)
    })
    .await?;
    log::info!(
        "cố vấn build {:?}: {} bước, {} món, tìm {:.0} giây, cả lượt {:?}",
        aim,
        advice.steps.len(),
        advice.gear.len(),
        advice.searched,
        t.elapsed(),
    );
    if !advice.cut.is_empty() {
        log::warn!(
            "cố vấn chạm mức trần {ADVISE_SECONDS} giây ở {:?}",
            advice.cut
        );
    }
    // Trong lúc Cố vấn tính vẫn mặc món mới hoặc nhập build khác được: lời khuyên cho bản cũ thì bỏ.
    let now = std::fs::read_to_string(&state.paths.build_xml_file).unwrap_or_default();
    if source_key(&now) != source {
        return Err("build đã đổi trong lúc xem, hãy bấm xem lại".into());
    }
    let report = report(advice.report.take())?;
    let (pending, prev) = tweak_files(&state);
    let tweak = PendingTweak {
        source,
        xml: advice.xml.take(),
        xml_full: Some(std::mem::take(&mut advice.xml_full)),
    };
    crate::store::write_json(&pending, &tweak).map_err(|e| e.to_string())?;
    let list = Wants {
        aim,
        follow,
        level,
        gear: advice.gear.clone(),
        flasks: advice
            .flasks
            .as_ref()
            .map(|f| f.picks.clone())
            .unwrap_or_default(),
    };
    crate::store::write_json(&wants_file(&state), &list).map_err(|e| e.to_string())?;
    let prices = named_prices(&state, &advice).await;
    Ok(BuildAdvice {
        prices,
        findings: runeglass_buildscore::findings(&report),
        advice,
        level,
        dest_name,
        can_undo: prev.exists(),
    })
}

/// Giá rune và emotion từ bảng tỷ giá app đã dùng cho currency (không gọi trade API). Không có mạng thì chỉ thiếu giá.
async fn named_prices(
    state: &AppState,
    advice: &runeglass_pobengine::advise::Advice,
) -> std::collections::BTreeMap<String, runeglass_trade::PriceRef> {
    let game = runeglass_parser::Game::Poe2;
    let Ok(Some(table)) = crate::prices::rates_for(state, game).await else {
        return Default::default();
    };
    let runes = advice.runes.iter().chain(&advice.runes_now);
    let picks = advice.instil.iter().flat_map(|i| &i.picks);
    runes
        .flat_map(|r| r.runes.iter().chain(r.others.iter().map(|o| &o.name)))
        .chain(picks.flat_map(|p| &p.emotions))
        .filter_map(|n| Some((n.clone(), table.named(n)?)))
        .collect()
}

fn pending_tweak(state: &AppState) -> Result<PendingTweak, String> {
    let (pending, _) = tweak_files(state);
    let p: PendingTweak = crate::store::read_json(&pending)
        .ok_or("chưa có lời khuyên nào (bấm Xem build giúp tôi trước)")?;
    let cur = std::fs::read_to_string(&state.paths.build_xml_file).unwrap_or_default();
    if p.source != source_key(&cur) {
        return Err("build đã đổi từ lúc xem, hãy bấm xem lại".into());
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
    crate::guide::broadcast(app);
    Ok(build)
}

/// Áp dụng gợi ý vào build đã lưu; giữ bản cũ để hoàn tác.
pub fn apply_tweak(app: &AppHandle) -> Result<runeglass_pob::Build, String> {
    let state = app.state::<AppState>();
    let xml = pending_tweak(&state)?
        .xml
        .ok_or("không có thay đổi nào để áp dụng")?;
    let (pending, prev) = tweak_files(&state);
    std::fs::copy(&state.paths.build_xml_file, &prev).map_err(|e| e.to_string())?;
    let build = replace_build(app, &xml)?;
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
    let p = pending_tweak(&state)?;
    let xml = p.xml_full.or(p.xml).ok_or("không có build để chép")?;
    Ok(runeglass_pob::encode_xml(&xml))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn upgrade(slot: &str, kind: &str, line: &str) -> Upgrade {
        serde_json::from_value(serde_json::json!({
            "slot": slot, "base": kind, "kind": kind, "mods": [line]
        }))
        .unwrap()
    }

    /// Cố vấn giữ PoB tới vài phút: Ctrl+D phải có chỗ chạy ngay, kể cả khi Cố vấn còn đang chờ khoá.
    #[test]
    fn a_short_job_never_waits_for_a_long_one() {
        let slot = std::sync::Arc::new(EngineSlot::default());
        let quick = |slot: &std::sync::Arc<EngineSlot>| {
            let (tx, rx) = std::sync::mpsc::channel();
            let slot = slot.clone();
            std::thread::spawn(move || {
                drop(slot.take(false));
                let _ = tx.send(());
            });
            rx.recv_timeout(Duration::from_secs(2)).is_ok()
        };
        let running = slot.take(false);
        // Việc ngắn đang chạy, không có việc lâu: xếp hàng, không mở thêm PoB.
        assert!(!quick(&slot));
        let job = slot.long_job();
        assert!(quick(&slot));
        drop(running);
        let held = slot.take(true);
        assert!(quick(&slot));
        drop(held);
        drop(job);
        assert_eq!(slot.long.load(Ordering::SeqCst), 0);
        assert!(quick(&slot));
    }

    #[test]
    fn a_wanted_jewel_fits_any_socket() {
        let w = Wants {
            aim: Aim::default(),
            follow: None,
            level: 90,
            gear: vec![
                upgrade("Ring 1", "Ring", "+40% to Fire Resistance"),
                upgrade("Jewel 1", "Jewel", "15% increased Critical Damage Bonus"),
                upgrade("Jewel 2", "Jewel", "10% increased Armour"),
            ],
            flasks: vec![],
        };
        let have = ["15% increased Critical Damage Bonus".to_string()];
        let (u, c) = wanted_for(&w, "Jewel 2", &have).unwrap();
        assert_eq!((u.piece.slot.as_str(), c.wanted), ("Jewel 1", true));
        // Đồ mặc thì chỉ so đúng ô.
        assert!(wanted_for(&w, "Ring 2", &have).is_none());
        assert!(!wanted_for(&w, "Ring 1", &have).unwrap().1.wanted);
    }

    #[test]
    fn wearing_the_charm_ends_the_search_for_it() {
        let charm = upgrade("Charm 1", "Stone Charm", "x").piece;
        let charm = GearPiece {
            kind: "Charm".into(),
            ..charm
        };
        assert!(settled(
            &charm,
            "Charm 2",
            "Analyst's Stone Charm of the Brook"
        ));
        assert!(!settled(&charm, "Charm 1", "Thawing Charm"));
    }
}
