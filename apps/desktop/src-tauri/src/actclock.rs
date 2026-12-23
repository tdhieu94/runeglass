//! Đồng hồ chạy act: cộng dồn thời gian chơi từng act PoE2 từ giờ ghi ở đầu mỗi dòng
//! `Client.txt` (người dùng tự bật). Chỉ đọc log và hiển thị.
//!
//! Thời gian tính cho act cao nhất đã tới, kể cả lúc về thị trấn hay hideout. Hai dòng log cách
//! nhau quá `GAP` thì coi là đã nghỉ chơi và bỏ qua khoảng đó. Vào endgame thì dừng.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Khoảng lặng dài nhất vẫn tính là đang chơi (giây).
pub const GAP: i64 = 15 * 60;

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ActTimes {
    /// Số giây từng act, act 1 ở đầu.
    pub secs: Vec<u32>,
    /// Đã tới endgame.
    #[serde(default)]
    pub done: bool,
}

impl ActTimes {
    pub fn total(&self) -> u64 {
        self.secs.iter().map(|&s| s as u64).sum()
    }
}

/// Tên nhân vật -> thời gian. Tên rỗng là nhân vật mới chưa lên cấp nên log chưa cho biết tên.
pub type Times = BTreeMap<String, ActTimes>;

#[derive(Debug, Clone, Default)]
pub struct Clock {
    pub who: String,
    pub last: Option<i64>,
}

fn act_of(id: &str) -> Option<usize> {
    let n: usize = id.strip_prefix('G')?.split_once('_')?.0.parse().ok()?;
    (1..=10).contains(&n).then_some(n)
}

fn is_endgame(id: &str) -> bool {
    id.starts_with("G_Endgame") || crate::clientlog::is_map_area(id)
}

impl Clock {
    /// Có một dòng log mới lúc `t`.
    pub fn tick(&mut self, times: &mut Times, t: i64) {
        let gap = t - self.last.replace(t).unwrap_or(t);
        if !(1..=GAP).contains(&gap) {
            return;
        }
        if let Some(a) = times.get_mut(&self.who).filter(|a| !a.done) {
            if let Some(s) = a.secs.last_mut() {
                *s += gap as u32;
            }
        }
    }

    /// Vào khu vực `id` (gọi `tick` trước).
    pub fn area(&mut self, times: &mut Times, id: &str) {
        let old = times.get(&self.who);
        // Vào khu vực mở đầu trong khi nhân vật đang theo dõi đã đi xa hơn: nhân vật mới.
        if id == "G1_1" && old.is_some_and(|a| a.done || a.secs.len() > 1) {
            self.who.clear();
            times.remove("");
        }
        if let Some(act) = act_of(id) {
            let a = times.entry(self.who.clone()).or_default();
            if !a.done && a.secs.len() < act {
                a.secs.resize(act, 0);
            }
        } else if is_endgame(id) {
            if let Some(a) = times.get_mut(&self.who) {
                a.done = true;
            }
        }
    }

    /// Nhân vật `name` vừa lên cấp: từ đây tính cho nhân vật này.
    pub fn level(&mut self, times: &mut Times, name: &str) {
        if self.who == name {
            return;
        }
        if self.who.is_empty() {
            if let Some(new) = times.remove("") {
                let a = times.entry(name.to_string()).or_default();
                if a.done || a.secs.len() > new.secs.len() {
                    // Nhân vật cũ quay lại act 1: không xoá thời gian đã có.
                } else if a.secs.len() == new.secs.len() {
                    for (x, y) in a.secs.iter_mut().zip(new.secs) {
                        *x += y;
                    }
                } else {
                    *a = new;
                }
            }
        }
        self.who = name.to_string();
    }
}

/// Gộp kết quả đọc lại toàn bộ log vào số đã lưu: lấy bên nào ghi được nhiều hơn.
pub fn merge(saved: &mut Times, from_log: &Times) {
    for (who, t) in from_log {
        let s = saved.entry(who.clone()).or_default();
        if t.total() >= s.total() {
            *s = t.clone();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_per_act_and_skips_breaks() {
        let (mut c, mut t) = (Clock::default(), Times::new());
        c.tick(&mut t, 1000);
        c.area(&mut t, "G1_1");
        c.tick(&mut t, 1100);
        c.level(&mut t, "Mira");
        c.tick(&mut t, 1300);
        c.area(&mut t, "G2_1");
        // Nghỉ hai tiếng: không tính.
        c.tick(&mut t, 1300 + 7200);
        c.tick(&mut t, 1300 + 7200 + 60);
        // Quay lại act 1 và về hideout vẫn tính cho act 2.
        c.area(&mut t, "G1_town");
        c.tick(&mut t, 1300 + 7200 + 90);
        c.area(&mut t, "HideoutFelled");
        c.tick(&mut t, 1300 + 7200 + 100);
        c.area(&mut t, "G_Endgame_Town");
        c.tick(&mut t, 1300 + 7200 + 200);
        let m = &t["Mira"];
        assert_eq!(m.secs, [300, 100]);
        assert!(m.done);
        assert!(!t.contains_key(""));
    }

    #[test]
    fn new_character_is_not_counted_for_the_old_one() {
        let mut t = Times::from([(
            "Bran".to_string(),
            ActTimes {
                secs: vec![10, 20, 30],
                done: true,
            },
        )]);
        let mut c = Clock {
            who: "Bran".into(),
            last: Some(0),
        };
        c.tick(&mut t, 5);
        c.area(&mut t, "G1_1");
        c.tick(&mut t, 65);
        assert_eq!(t[""].secs, [60]);
        c.level(&mut t, "Mira");
        c.tick(&mut t, 70);
        assert_eq!(t["Mira"].secs, [65]);
        assert_eq!(t["Bran"].secs, [10, 20, 30]);
    }

    #[test]
    fn history_never_shrinks_saved_times() {
        let one = |n| ActTimes {
            secs: vec![n],
            done: false,
        };
        let mut saved = Times::from([("a".into(), one(100)), ("b".into(), one(10))]);
        merge(
            &mut saved,
            &Times::from([("a".into(), one(5)), ("b".into(), one(50))]),
        );
        assert_eq!((saved["a"].secs[0], saved["b"].secs[0]), (100, 50));
    }
}
