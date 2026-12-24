//! Hướng dẫn leveling trong game: khung overlay nhỏ bám góc cửa sổ game, hiện
//! gem/support/passive cần lấy theo build người dùng đã chọn, dựa trên level và
//! khu vực đọc từ Client.txt (người dùng tự bật).
//!
//! Chỉ HIỂN THỊ. Không gửi phím, không tương tác với game; khung không nhận chuột, trừ khi
//! người chơi bật chế độ di chuyển để kéo khung sang chỗ khác.

use crate::actclock::{self, ActTimes, Clock};
use crate::clientlog::{Area, LevelUp};
use crate::quests::{self, Mark, Marks};
use crate::{store, AppState};
use runeglass_buildgen::dest::{self, Clash, Dest};
use runeglass_buildgen::guidebook::{self, BuildFile, GuideBook};
use runeglass_buildgen::guidetree::{self, Target, TreePlan};
use runeglass_buildgen::Generated;
use runeglass_parser::Game;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use tauri::{AppHandle, Emitter, Manager, State};

pub const LABEL: &str = "guide";
const WIDTH: f64 = 340.0;
const HEIGHT: f64 = 860.0;

static MOVING: AtomicBool = AtomicBool::new(false);

#[derive(Default)]
pub struct GuideSlot {
    /// Build app dựng mà người dùng bấm theo.
    pub plan: Mutex<Option<Generated>>,
    pub follow: Mutex<Follow>,
    pub area: Mutex<Option<Area>>,
    /// id khu vực đang tạo, chờ dòng tên khu vực.
    pub pending: Mutex<Option<(String, u32)>>,
    /// Khu vực cốt truyện đã vào, theo tên nhân vật (lưu guide_progress.json).
    pub visited: Mutex<Visited>,
    /// Build guide nhiều giai đoạn người dùng đã nhập.
    pub book: Mutex<SavedBook>,
    pub clock: Mutex<Clock>,
    /// Lúc gửi đồng hồ act cho giao diện lần gần nhất.
    pub clock_sent: Mutex<Option<std::time::Instant>>,
}

/// "Build đang theo": nguồn duy nhất cho khung leveling, cây passive, hub, cố vấn và "Hợp build?".
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Follow {
    #[default]
    None,
    Book,
    Plan,
}

impl Follow {
    /// Bản cũ không lưu lựa chọn: guide đã nhập được ưu tiên hơn build app dựng.
    pub fn from_saved(book: bool, plan: bool) -> Follow {
        match (book, plan) {
            (true, _) => Follow::Book,
            (_, true) => Follow::Plan,
            _ => Follow::None,
        }
    }

    /// Thứ đang theo không còn nữa thì là không theo gì.
    fn valid(self, book: bool, plan: bool) -> Follow {
        match self {
            Follow::Book if book => self,
            Follow::Plan if plan => self,
            _ => Follow::None,
        }
    }
}

fn follow_file(state: &AppState) -> std::path::PathBuf {
    state.paths.guide_file.with_file_name("guide_follow.json")
}

pub fn read_follow(guide_file: &std::path::Path) -> Option<Follow> {
    store::read_json(&guide_file.with_file_name("guide_follow.json"))
}

fn set_follow(state: &AppState, f: Follow) -> Result<(), String> {
    store::write_json(&follow_file(state), &f).map_err(|e| e.to_string())?;
    *state.guide.follow.lock().unwrap() = f;
    Ok(())
}

fn following(state: &AppState) -> Follow {
    let book = state.guide.book.lock().unwrap().book.is_some();
    let plan = state.guide.plan.lock().unwrap().is_some();
    state.guide.follow.lock().unwrap().valid(book, plan)
}

fn followed_book(state: &AppState) -> Option<GuideBook> {
    (following(state) == Follow::Book)
        .then(|| state.guide.book.lock().unwrap().book.clone())
        .flatten()
}

fn followed_plan(state: &AppState) -> Option<Generated> {
    (following(state) == Follow::Plan)
        .then(|| state.guide.plan.lock().unwrap().clone())
        .flatten()
}

/// Build đang theo khác với nhân vật.
#[derive(Clone, Serialize)]
pub struct ClashView {
    pub kind: Clash,
    pub goal: String,
    pub yours: String,
}

fn clash(state: &AppState) -> Option<ClashView> {
    let goal = match (followed_book(state), followed_plan(state)) {
        (Some(b), _) => dest::book_class(&b),
        (_, Some(p)) => (p.class, p.ascendancy),
        _ => return None,
    };
    // Build đã nhập là thứ cố vấn dùng, nên so với nó trước.
    let build = state.build.lock().unwrap().clone();
    let yours = match build.filter(|b| b.game == runeglass_pob::PobGame::Poe2) {
        Some(b) => (b.class_name, b.ascendancy.unwrap_or_default()),
        None => dest::who(&state.levels.lock().unwrap().get(&Game::Poe2)?.class),
    };
    let kind = dest::clash((&goal.0, &goal.1), &yours.0, &yours.1)?;
    let name = |(class, asc): (String, String)| match kind {
        Clash::Class => class,
        Clash::Ascendancy => asc,
    };
    Some(ClashView {
        kind,
        goal: name(goal),
        yours: name(yours),
    })
}

/// Đích cho cố vấn. `stage`: giai đoạn của guide do giao diện chọn theo act. Khác class thì không có đích.
pub fn destination(state: &AppState, stage: Option<usize>, level: u32) -> Option<Dest> {
    if clash(state).is_some_and(|c| c.kind == Clash::Class) {
        return None;
    }
    match followed_book(state) {
        Some(b) => Dest::from_book(&b, stage?),
        None => followed_plan(state).map(|p| Dest::from_plan(&p, level)),
    }
}

/// Phân biệt build đang theo này với build khác, để biết danh sách đồ đang tìm còn đúng không.
pub fn follow_key(state: &AppState) -> Option<String> {
    match followed_book(state) {
        Some(b) => Some(format!("book|{}|{}", b.title, b.ascendancy)),
        None => followed_plan(state)
            .map(|p| format!("plan|{}|{}|{}", p.ascendancy_id, p.main_skill.id, p.level)),
    }
}

/// Guide đã nhập và giai đoạn người dùng ghim (None = tự chọn theo act).
#[derive(Default, Clone, Serialize, serde::Deserialize)]
pub struct SavedBook {
    #[serde(default)]
    pub book: Option<GuideBook>,
    #[serde(default)]
    pub pinned: Option<usize>,
}

/// Tiến độ lộ trình: tên nhân vật -> id khu vực cốt truyện đã vào (theo thứ tự lần đầu vào).
/// `last` là nhân vật thấy gần nhất, dùng khi app vừa mở chưa đọc được dòng lên cấp nào.
#[derive(Default, Serialize, serde::Deserialize)]
pub struct Visited {
    #[serde(default)]
    pub last: String,
    #[serde(default)]
    pub chars: BTreeMap<String, Vec<String>>,
    /// Quest đã xong theo nhân vật (tự nhận từ log hoặc người chơi đánh dấu).
    #[serde(default)]
    pub quests: BTreeMap<String, Marks>,
    /// Node passive đã cộng theo nhân vật (đọc từ log).
    #[serde(default)]
    pub passives: BTreeMap<String, Vec<String>>,
    /// Thời gian từng act theo nhân vật.
    #[serde(default)]
    pub acts: actclock::Times,
}

use crate::clientlog::is_campaign;

fn current_character(app: &AppHandle) -> String {
    let state = app.state::<AppState>();
    let seen = state
        .levels
        .lock()
        .unwrap()
        .get(&Game::Poe2)
        .map(|l| l.character.clone());
    seen.unwrap_or_else(|| state.guide.visited.lock().unwrap().last.clone())
}

/// Gọi khi Client.txt báo nhân vật PoE2 lên cấp: ghi nhớ nhân vật đang chơi.
pub fn on_level(app: &AppHandle, character: &str) {
    let state = app.state::<AppState>();
    {
        let mut v = state.guide.visited.lock().unwrap();
        let v = &mut *v;
        state
            .guide
            .clock
            .lock()
            .unwrap()
            .level(&mut v.acts, character);
        if v.last != character {
            v.last = character.to_string();
            let _ = store::write_json(&state.paths.guide_progress_file, &*v);
        }
    }
    broadcast(app);
}

#[derive(Clone, Serialize)]
pub struct GuideState {
    /// Build đang theo: đúng một trong `book` và `plan` có giá trị, hoặc không theo gì.
    pub follow: Follow,
    pub plan: Option<Generated>,
    /// Đồ của `plan`, cùng dạng với đồ trong guide.
    pub plan_items: Vec<guidebook::GuideItem>,
    /// Tên guide đã nhập và build app dựng đã lưu, để chọn theo cái nào.
    pub saved_book: Option<String>,
    pub saved_plan: Option<String>,
    pub clash: Option<ClashView>,
    pub character: Option<LevelUp>,
    pub area: Option<Area>,
    /// Khu vực cốt truyện nhân vật hiện tại đã vào.
    pub visited: Vec<String>,
    /// Trạng thái quest của nhân vật hiện tại.
    pub quests: Marks,
    pub visible: bool,
    /// Đang ở chế độ di chuyển khung (khung nhận chuột).
    pub moving: bool,
    pub book: Option<GuideBook>,
    /// Giai đoạn người dùng ghim; None = tự chọn theo act đang chơi.
    pub pinned: Option<usize>,
    pub clock: ClockView,
}

/// Đồng hồ act của nhân vật đang chơi.
#[derive(Clone, Default, Serialize)]
pub struct ClockView {
    pub times: ActTimes,
    /// Giờ của dòng log gần nhất (giây, giờ máy); giao diện tự chạy tiếp từ đây.
    pub last: Option<i64>,
}

fn clock_view(app: &AppHandle) -> ClockView {
    let state = app.state::<AppState>();
    let v = state.guide.visited.lock().unwrap();
    let c = state.guide.clock.lock().unwrap();
    ClockView {
        times: v.acts.get(&c.who).cloned().unwrap_or_default(),
        last: c.last,
    }
}

/// Có dòng log PoE2 mới lúc `t`: chạy đồng hồ act, 30 giây báo giao diện một lần.
pub fn on_time(app: &AppHandle, t: i64) {
    let state = app.state::<AppState>();
    {
        let mut v = state.guide.visited.lock().unwrap();
        state.guide.clock.lock().unwrap().tick(&mut v.acts, t);
    }
    let due = {
        let mut sent = state.guide.clock_sent.lock().unwrap();
        let due = sent.is_none_or(|s| s.elapsed().as_secs() >= 30);
        if due {
            *sent = Some(std::time::Instant::now());
        }
        due
    };
    if due {
        let _ = app.emit("guide-clock", clock_view(app));
    }
}

/// Nhân vật vừa cộng (`add`) hoặc hoàn một điểm passive.
pub fn on_passive(app: &AppHandle, add: bool, id: &str) {
    let who = current_character(app);
    if who.is_empty() {
        return;
    }
    let state = app.state::<AppState>();
    {
        let mut v = state.guide.visited.lock().unwrap();
        let list = v.passives.entry(who).or_default();
        let had = list.iter().any(|x| x == id);
        if had == add {
            return;
        }
        if add {
            list.push(id.to_string());
        } else {
            list.retain(|x| x != id);
        }
        let _ = store::write_json(&state.paths.guide_progress_file, &*v);
    }
    broadcast(app);
}

/// Điểm passive kế tiếp theo guide (giai đoạn `stage` do giao diện chọn) hoặc build đang theo.
#[tauri::command]
pub async fn guide_tree(app: AppHandle, stage: Option<usize>) -> Option<TreePlan> {
    let state = app.state::<AppState>();
    let who = current_character(&app);
    let taken = {
        let v = state.guide.visited.lock().unwrap();
        v.passives.get(&who).cloned().unwrap_or_default()
    };
    if let Some(book) = followed_book(&state) {
        let i = stage?;
        let now = book.stages.get(i)?;
        let later: Vec<String> = book.stages[i + 1..]
            .iter()
            .flat_map(|s| s.passive_ids.clone())
            .collect();
        let target = Target {
            ids: &now.passive_ids,
            prev: match i {
                0 => &[],
                _ => &book.stages[i - 1].passive_ids,
            },
            later: &later,
            ascendancy: &book.ascendancy,
        };
        return Some(guidetree::plan(target, &taken));
    }
    let plan = followed_plan(&state)?;
    let level = {
        let levels = state.levels.lock().unwrap();
        levels.get(&Game::Poe2).map(|l| l.level).unwrap_or(1)
    };
    let nodes = || plan.passives.iter().chain(&plan.ascendancy_nodes);
    let ids: Vec<String> = nodes().map(|a| a.id.clone()).collect();
    let prev: Vec<String> = nodes()
        .filter(|a| a.level <= level)
        .map(|a| a.id.clone())
        .collect();
    let target = Target {
        ids: &ids,
        prev: &prev,
        later: &[],
        ascendancy: &plan.ascendancy_id,
    };
    Some(guidetree::plan(target, &taken))
}

pub fn snapshot(app: &AppHandle) -> GuideState {
    let state = app.state::<AppState>();
    let character = state.levels.lock().unwrap().get(&Game::Poe2).cloned();
    let plan = followed_plan(&state);
    let saved_plan = state
        .guide
        .plan
        .lock()
        .unwrap()
        .as_ref()
        .map(|p| format!("{} · {} · {}", p.ascendancy, p.main_skill.name, p.level));
    let area = state.guide.area.lock().unwrap().clone();
    let (visited, quests) = {
        let v = state.guide.visited.lock().unwrap();
        let who = character
            .as_ref()
            .map(|c| c.character.as_str())
            .unwrap_or(v.last.as_str());
        (
            v.chars.get(who).cloned().unwrap_or_default(),
            v.quests.get(who).cloned().unwrap_or_default(),
        )
    };
    let saved = state.guide.book.lock().unwrap().clone();
    GuideState {
        follow: following(&state),
        plan_items: plan.as_ref().map(dest::plan_items).unwrap_or_default(),
        saved_book: saved.book.map(|b| b.title),
        saved_plan,
        clash: clash(&state),
        book: followed_book(&state),
        pinned: saved.pinned,
        clock: clock_view(app),
        plan,
        character,
        area,
        visited,
        quests,
        moving: MOVING.load(Ordering::SeqCst),
        visible: app
            .get_webview_window(LABEL)
            .and_then(|w| w.is_visible().ok())
            .unwrap_or(false),
    }
}

/// Gửi trạng thái mới cho khung leveling và cửa sổ chính.
pub fn broadcast(app: &AppHandle) {
    let s = snapshot(app);
    let _ = app.emit("guide-state", s);
}

/// Ghi nhận một dòng khu vực từ Client.txt PoE2.
pub fn on_area_line(app: &AppHandle, line: crate::clientlog::AreaLine) {
    use crate::clientlog::{is_safe_area, AreaLine};
    let state = app.state::<AppState>();
    match line {
        AreaLine::Generating(id, level, _) => {
            *state.guide.pending.lock().unwrap() = Some((id, level));
        }
        AreaLine::Name(name) => {
            let pending = state.guide.pending.lock().unwrap().take();
            // Không có dòng "Generating" đi trước (mở bản đồ act, dòng "You have entered" lặp
            // lại): vẫn đang ở khu vực cũ.
            if pending.is_none() && state.guide.area.lock().unwrap().is_some() {
                return;
            }
            let (id, level) = pending.unwrap_or_default();
            let safe = is_safe_area(&id);
            let who = current_character(app);
            {
                let mut visited = state.guide.visited.lock().unwrap();
                let visited = &mut *visited;
                state
                    .guide
                    .clock
                    .lock()
                    .unwrap()
                    .area(&mut visited.acts, &id);
                if !safe && is_campaign(&id) {
                    let list = visited.chars.entry(who).or_default();
                    if !list.contains(&id) {
                        list.push(id.clone());
                    }
                }
                // Ghi cả khi khu vực đã đi rồi, để giữ thời gian chơi act.
                let _ = store::write_json(&state.paths.guide_progress_file, &*visited);
            }
            *state.guide.area.lock().unwrap() = Some(Area {
                id,
                name,
                level,
                safe,
            });
            broadcast(app);
        }
    }
}

/// Một dòng Client.txt PoE2 có thể là dấu hiệu xong quest: cập nhật và lưu nếu đúng.
pub fn on_quest_event(app: &AppHandle, ev: &quests::Event) {
    let state = app.state::<AppState>();
    let area = state.guide.area.lock().unwrap().clone();
    let who = current_character(app);
    let Some(area) = area.filter(|_| !who.is_empty()) else {
        return;
    };
    {
        let mut v = state.guide.visited.lock().unwrap();
        let v = &mut *v;
        let visited = v.chars.get(&who).map(Vec::as_slice).unwrap_or(&[]);
        let marks = v.quests.entry(who).or_default();
        if !quests::apply(marks, visited, &area.id, ev) {
            return;
        }
        let _ = store::write_json(&state.paths.guide_progress_file, &*v);
    }
    broadcast(app);
}

/// Dòng lên cấp này có phải của nhân vật đang chơi không (xem `clientlog::is_own_level`).
pub fn is_own_level(
    app: &AppHandle,
    name: &str,
    others: &std::collections::HashSet<String>,
) -> bool {
    let state = app.state::<AppState>();
    let in_town = state
        .guide
        .area
        .lock()
        .unwrap()
        .as_ref()
        .is_some_and(|a| a.safe);
    let current = state
        .levels
        .lock()
        .unwrap()
        .get(&Game::Poe2)
        .map(|l| l.character.clone());
    crate::clientlog::is_own_level(name, current.as_deref(), in_town, others)
}

/// Gộp lịch sử đọc lại từ Client.txt (lúc vừa bật đọc log): khu vực đã đi trước đó
/// được tính vào lộ trình, khu vực hiện tại hiện ngay. Ghi file một lần.
pub fn apply_history(app: &AppHandle, h: &crate::clientlog::History) {
    use crate::clientlog::is_safe_area;
    let state = app.state::<AppState>();
    {
        let mut v = state.guide.visited.lock().unwrap();
        for (who, ids) in &h.visited {
            let list = v.chars.entry(who.clone()).or_default();
            for id in ids {
                if !list.contains(id) {
                    list.push(id.clone());
                }
            }
        }
        for (who, marks) in &h.quests {
            quests::merge(v.quests.entry(who.clone()).or_default(), marks);
        }
        for (who, nodes) in &h.passives {
            let list = v.passives.entry(who.clone()).or_default();
            list.retain(|id| nodes.get(id) != Some(&false));
            for (id, _) in nodes.iter().filter(|(_, on)| **on) {
                if !list.contains(id) {
                    list.push(id.clone());
                }
            }
        }
        actclock::merge(&mut v.acts, &h.acts);
        *state.guide.clock.lock().unwrap() = h.clock.clone();
        if let Some(lv) = &h.level {
            v.last = lv.character.clone();
        }
        let _ = store::write_json(&state.paths.guide_progress_file, &*v);
    }
    if let Some((id, level, name)) = &h.area {
        *state.guide.area.lock().unwrap() = Some(Area {
            id: id.clone(),
            name: name.clone(),
            level: *level,
            safe: is_safe_area(id),
        });
    }
    broadcast(app);
}

/// Đặt khung ở góc trên bên phải vùng client của cửa sổ game (nếu thấy game).
/// Không thấy game (bấm từ cửa sổ chính) thì đặt ở góc phải màn hình chính.
fn place(w: &tauri::WebviewWindow) {
    let Some(area) = crate::winpos::area(w) else {
        return;
    };
    let (left, top, width, height) = (area.x, area.y, area.width, area.height);
    let scale = w.scale_factor().unwrap_or(1.0);
    let zoom = crate::zoom(w);
    let panel = (WIDTH * zoom * scale) as i32;
    let tall = ((HEIGHT * zoom * scale) as i32).min((height - (120.0 * scale) as i32).max(1));
    let _ = w.set_size(tauri::PhysicalSize::new(panel as u32, tall as u32));
    let margin = (16.0 * scale) as i32;
    let x = (left + width - panel - margin).max(left);
    let y = top + (120.0 * scale) as i32;
    crate::winpos::place(w, area, (panel, tall), (x, y));
}

/// Đặt lại vị trí nếu đang hiện (người chơi vừa đưa các cửa sổ về mặc định).
pub fn replace(app: &AppHandle) {
    if let Some(w) = app.get_webview_window(LABEL) {
        if w.is_visible().unwrap_or(false) {
            place(&w);
        }
    }
}

/// Bật/tắt chế độ di chuyển: bình thường chuột đi xuyên qua khung, bật lên thì khung nhận
/// chuột để kéo được. Khung đang ẩn thì hiện ra.
pub fn set_moving(app: &AppHandle, on: bool) {
    let visible = app
        .get_webview_window(LABEL)
        .is_some_and(|w| w.is_visible().unwrap_or(false));
    if on && !visible {
        set_visible(app, true);
    }
    let Some(w) = app.get_webview_window(LABEL) else {
        return;
    };
    MOVING.store(on, Ordering::SeqCst);
    crate::lazywin::set_click_through(&w, !on);
    broadcast(app);
}

pub fn toggle_moving(app: &AppHandle) {
    set_moving(app, !MOVING.load(Ordering::SeqCst));
}

#[tauri::command]
// async: có thể phải tạo lại cửa sổ, xem `guide_show`.
pub async fn guide_move(app: AppHandle, on: bool) {
    set_moving(&app, on);
}

pub fn set_visible(app: &AppHandle, show: bool) {
    // Tạo khi mở; khi ẩn mà cửa sổ chưa có thì không cần tạo.
    let w = if show {
        crate::lazywin::ensure(app, LABEL)
    } else {
        app.get_webview_window(LABEL)
    };
    let Some(w) = w else {
        return;
    };
    if show {
        place(&w);
        crate::perf::set_low_memory(&w, false);
        crate::lazywin::show_quiet(&w);
    } else {
        // Lần mở sau khung lại để chuột đi xuyên qua.
        MOVING.store(false, Ordering::SeqCst);
        crate::lazywin::set_click_through(&w, true);
        crate::lazywin::hide_quiet(&w);
        crate::perf::set_low_memory(&w, true);
    }
    broadcast(app);
}

pub fn toggle(app: &AppHandle) {
    let visible = app
        .get_webview_window(LABEL)
        .and_then(|w| w.is_visible().ok())
        .unwrap_or(false);
    set_visible(app, !visible);
}

#[tauri::command]
pub async fn guide_get(app: AppHandle) -> GuideState {
    snapshot(&app)
}

#[tauri::command]
pub fn guide_set(
    app: AppHandle,
    state: State<'_, AppState>,
    plan: Generated,
) -> Result<(), String> {
    store::write_json(&state.paths.guide_file, &plan).map_err(|e| e.to_string())?;
    *state.guide.plan.lock().unwrap() = Some(plan);
    set_follow(&state, Follow::Plan)?;
    broadcast(&app);
    Ok(())
}

/// Chọn "Build đang theo". Guide và build đã lưu vẫn còn để chọn lại.
#[tauri::command]
pub fn guide_follow(
    app: AppHandle,
    state: State<'_, AppState>,
    follow: Follow,
) -> Result<(), String> {
    set_follow(&state, follow)?;
    broadcast(&app);
    Ok(())
}

#[tauri::command]
// async: có thể phải tạo lại cửa sổ (đã bị đóng sau 10 phút ẩn). Tạo cửa sổ trong lệnh
// đồng bộ (chạy trên luồng giao diện) làm treo app trên Windows.
pub async fn guide_show(app: AppHandle, show: bool) {
    set_visible(&app, show);
}

/// Xoá tiến độ lộ trình của nhân vật hiện tại (bắt đầu lại từ Act 1).
#[tauri::command]
pub fn guide_reset_route(app: AppHandle, state: State<'_, AppState>) {
    let who = current_character(&app);
    {
        let mut visited = state.guide.visited.lock().unwrap();
        visited.chars.remove(&who);
        visited.quests.remove(&who);
        visited.passives.remove(&who);
        visited.acts.remove(&who);
        let _ = store::write_json(&state.paths.guide_progress_file, &*visited);
    }
    broadcast(&app);
}

/// Người chơi tự đánh dấu / bỏ đánh dấu một quest của nhân vật hiện tại.
#[tauri::command]
pub fn guide_quest_set(
    app: AppHandle,
    state: State<'_, AppState>,
    id: String,
    done: bool,
) -> Result<(), String> {
    if !quests::quests().iter().any(|q| q.id == id) {
        return Err(format!("không có quest {id}"));
    }
    let who = current_character(&app);
    {
        let mut v = state.guide.visited.lock().unwrap();
        let mark = if done { Mark::Done } else { Mark::Undone };
        v.quests.entry(who).or_default().insert(id, mark);
        store::write_json(&state.paths.guide_progress_file, &*v).map_err(|e| e.to_string())?;
    }
    broadcast(&app);
    Ok(())
}

/// Nhập guide từ các file .build người dùng chọn (nội dung đọc ở giao diện).
#[tauri::command]
pub fn guidebook_import(
    app: AppHandle,
    state: State<'_, AppState>,
    files: Vec<BuildFile>,
    title: String,
) -> Result<GuideBook, String> {
    let book = guidebook::import(&files, &title).map_err(|e| e.to_string())?;
    log::info!(
        "nhập guide {:?}: {} giai đoạn, {} gem/node không tra được",
        book.title,
        book.stages.len(),
        book.unknown
    );
    let saved = SavedBook {
        book: Some(book.clone()),
        pinned: None,
    };
    store::write_json(&state.paths.guidebook_file, &saved).map_err(|e| e.to_string())?;
    *state.guide.book.lock().unwrap() = saved;
    set_follow(&state, Follow::Book)?;
    broadcast(&app);
    Ok(book)
}

#[tauri::command]
pub fn guidebook_clear(app: AppHandle, state: State<'_, AppState>) {
    let _ = std::fs::remove_file(&state.paths.guidebook_file);
    *state.guide.book.lock().unwrap() = SavedBook::default();
    broadcast(&app);
}

/// Ghim một giai đoạn (ví dụ khi đã vào endgame), hoặc None để tự chọn theo act.
#[tauri::command]
pub fn guidebook_pin(app: AppHandle, state: State<'_, AppState>, stage: Option<usize>) {
    {
        let mut saved = state.guide.book.lock().unwrap();
        let n = saved.book.as_ref().map(|b| b.stages.len()).unwrap_or(0);
        saved.pinned = stage.filter(|&i| i < n);
        let _ = store::write_json(&state.paths.guidebook_file, &*saved);
    }
    broadcast(&app);
}

#[cfg(test)]
mod tests {
    use super::{is_campaign, Follow};

    #[test]
    fn follows_one_thing_and_keeps_the_old_choice() {
        // Cài đặt của bản cũ: có guide thì guide đang được theo.
        assert_eq!(Follow::from_saved(true, true), Follow::Book);
        assert_eq!(Follow::from_saved(false, true), Follow::Plan);
        // Có guide mà bấm theo build app dựng thì theo build đó.
        assert_eq!(Follow::Plan.valid(true, true), Follow::Plan);
        // Xoá guide đang theo: không tự nhảy sang build khác.
        assert_eq!(Follow::Book.valid(false, true), Follow::None);
    }

    #[test]
    fn campaign_ids() {
        assert!(is_campaign("G1_1"));
        assert!(is_campaign("G4_8b"));
        assert!(!is_campaign("MapHideout"));
        assert!(!is_campaign("G_Endgame_Town"));
        assert!(!is_campaign("G"));
    }
}
