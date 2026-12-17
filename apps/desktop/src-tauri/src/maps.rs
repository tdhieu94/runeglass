//! Theo dõi phiên farm map từ Client.txt (người dùng tự bật): mỗi instance map
//! (id khu vực + seed) là một lượt; cộng thời gian ở trong map, và thời gian ở
//! town/hideout giữa các map. Chỉ đọc log và hiển thị, không tương tác với game.

use crate::clientlog::{is_map_area, is_safe_area, AreaLine};
use runeglass_parser::Game;
use serde::{Deserialize, Serialize};

/// Giữ tối đa bấy nhiêu lượt map gần nhất.
pub const RUNS_MAX: usize = 1000;
/// Khoảng trống lớn hơn mức này giữa hai dòng log thì coi như nghỉ (không cộng giờ).
const IDLE_GAP: i64 = 15 * 60;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MapRun {
    pub game: Game,
    pub id: String,
    pub name: String,
    pub level: u32,
    pub seed: u64,
    /// Giây theo đồng hồ log (giờ máy) lúc vào map lần đầu.
    pub started: i64,
    /// Lần cuối còn ở trong map.
    pub last: i64,
    /// Tổng giây ở trong map (không tính lúc về hideout giữa chừng).
    pub in_map: i64,
    /// Số lần vào lại instance này (qua portal).
    pub entries: u32,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Tracker {
    pub runs: Vec<MapRun>,
    /// Giây ở town/hideout giữa các map, theo ngày "2026/12/17".
    #[serde(default)]
    pub idle_by_day: Vec<(String, i64)>,
    #[serde(skip)]
    pending: Option<(String, u32, u64)>,
    /// Khu vực hiện tại: (id, seed, lúc vào).
    #[serde(skip)]
    here: Option<(String, u64, i64)>,
}

impl Tracker {
    /// Xử lý một dòng khu vực; trả về true nếu dữ liệu đổi (cần lưu/gửi UI).
    pub fn on_line(&mut self, game: Game, time: i64, day: &str, line: AreaLine) -> bool {
        match line {
            AreaLine::Generating(id, level, seed) => {
                self.pending = Some((id, level, seed));
                false
            }
            AreaLine::Name(name) => {
                let Some((id, level, seed)) = self.pending.take() else {
                    return false;
                };
                let mut changed = self.leave(time, day);
                if is_map_area(&id) {
                    match self
                        .runs
                        .iter_mut()
                        .find(|r| r.game == game && r.id == id && r.seed == seed && seed != 0)
                    {
                        Some(r) => {
                            r.entries += 1;
                            r.last = time;
                        }
                        None => {
                            self.runs.push(MapRun {
                                game,
                                id: id.clone(),
                                name,
                                level,
                                seed,
                                started: time,
                                last: time,
                                in_map: 0,
                                entries: 1,
                            });
                            if self.runs.len() > RUNS_MAX {
                                self.runs.remove(0);
                            }
                        }
                    }
                    changed = true;
                }
                self.here = Some((id, seed, time));
                changed
            }
        }
    }

    /// Rời khu vực hiện tại lúc `time`: cộng thời gian vào lượt map hoặc thời gian chờ.
    fn leave(&mut self, time: i64, day: &str) -> bool {
        let Some((id, seed, since)) = self.here.take() else {
            return false;
        };
        let spent = time - since;
        if !(0..=IDLE_GAP).contains(&spent) {
            return false;
        }
        if is_map_area(&id) {
            if let Some(r) = self
                .runs
                .iter_mut()
                .rev()
                .find(|r| r.id == id && r.seed == seed)
            {
                r.in_map += spent;
                r.last = time;
                return true;
            }
        } else if is_safe_area(&id) && self.runs.last().is_some_and(|r| time - r.last < IDLE_GAP) {
            match self.idle_by_day.iter_mut().find(|(d, _)| d == day) {
                Some((_, s)) => *s += spent,
                None => self.idle_by_day.push((day.to_string(), spent)),
            }
            if self.idle_by_day.len() > 60 {
                self.idle_by_day.remove(0);
            }
            return true;
        }
        false
    }

    /// Lượt map đang chạy (đang ở trong map): (lượt, giây đã ở trong lần vào này).
    pub fn active(&self) -> Option<(&MapRun, i64)> {
        let (id, seed, since) = self.here.as_ref()?;
        let r = self
            .runs
            .iter()
            .rev()
            .find(|r| &r.id == id && r.seed == *seed)?;
        Some((r, *since))
    }

    pub fn clear(&mut self) {
        self.runs.clear();
        self.idle_by_day.clear();
        self.here = None;
    }
}

// ---- Kết nối với app (lưu file, gửi UI, lệnh) ----

use crate::{store, AppState};
use std::collections::HashMap;
use tauri::{AppHandle, Emitter, Manager, State};

pub type Trackers = HashMap<Game, Tracker>;

#[derive(Clone, Serialize)]
pub struct MapsView {
    pub game: Game,
    /// Mới nhất trước, tối đa 300 lượt.
    pub runs: Vec<MapRun>,
    pub idle_by_day: Vec<(String, i64)>,
    pub active: Option<MapRun>,
    /// Lúc vào lần gần nhất của lượt đang chạy (giây theo đồng hồ log).
    pub active_since: Option<i64>,
}

fn view(t: &Tracker, game: Game) -> MapsView {
    let (active, active_since) = match t.active() {
        Some((r, since)) => (Some(r.clone()), Some(since)),
        None => (None, None),
    };
    MapsView {
        game,
        runs: t.runs.iter().rev().take(300).cloned().collect(),
        idle_by_day: t.idle_by_day.clone(),
        active,
        active_since,
    }
}

/// Gọi từ vòng đọc Client.txt cho mỗi dòng khu vực.
pub fn on_area_line(app: &AppHandle, game: Game, raw: &str, line: AreaLine) {
    let Some(time) = crate::clientlog::line_time(raw) else {
        return;
    };
    let day = raw.get(..10).unwrap_or_default().to_string();
    let state = app.state::<AppState>();
    let snapshot = {
        let mut all = state.maps.lock().unwrap();
        let t = all.entry(game).or_default();
        if !t.on_line(game, time, &day, line) {
            return;
        }
        let v = view(t, game);
        let _ = store::write_json(&state.paths.maps_file, &*all);
        v
    };
    let _ = app.emit("maps-update", snapshot);
}

#[tauri::command]
pub fn maps_get(state: State<'_, AppState>, game: Game) -> MapsView {
    let all = state.maps.lock().unwrap();
    match all.get(&game) {
        Some(t) => view(t, game),
        None => view(&Tracker::default(), game),
    }
}

#[tauri::command]
pub fn maps_clear(app: AppHandle, state: State<'_, AppState>, game: Game) {
    let v = {
        let mut all = state.maps.lock().unwrap();
        let t = all.entry(game).or_default();
        t.clear();
        let v = view(t, game);
        let _ = store::write_json(&state.paths.maps_file, &*all);
        v
    };
    let _ = app.emit("maps-update", v);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn enter(t: &mut Tracker, time: i64, id: &str, seed: u64, name: &str) {
        t.on_line(
            Game::Poe2,
            time,
            "2026/12/17",
            AreaLine::Generating(id.into(), 70, seed),
        );
        t.on_line(Game::Poe2, time, "2026/12/17", AreaLine::Name(name.into()));
    }

    #[test]
    fn counts_runs_and_time_across_portals() {
        let mut t = Tracker::default();
        enter(&mut t, 0, "HideoutFelled", 1, "Felled Hideout");
        enter(&mut t, 30, "MapBluff", 77, "Bluff");
        enter(&mut t, 230, "HideoutFelled", 1, "Felled Hideout");
        enter(&mut t, 260, "MapBluff", 77, "Bluff"); // vào lại cùng instance
        enter(&mut t, 360, "HideoutFelled", 1, "Felled Hideout");
        enter(&mut t, 400, "MapCrypt", 88, "Crypt");
        assert_eq!(t.runs.len(), 2);
        assert_eq!((t.runs[0].in_map, t.runs[0].entries), (300, 2));
        assert_eq!(t.idle_by_day, vec![("2026/12/17".to_string(), 70)]);
        let (active, since) = t.active().unwrap();
        assert_eq!((active.name.as_str(), since), ("Crypt", 400));
    }

    #[test]
    fn ignores_campaign_and_long_gaps() {
        let mut t = Tracker::default();
        enter(&mut t, 0, "G1_4", 5, "Clearfell");
        assert!(t.runs.is_empty());
        enter(&mut t, 10, "MapBluff", 9, "Bluff");
        enter(&mut t, 10 + 3600, "HideoutFelled", 1, "Felled Hideout");
        assert_eq!(t.runs[0].in_map, 0, "AFK một giờ không tính");
    }
}
