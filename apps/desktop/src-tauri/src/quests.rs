//! Theo dõi quest cốt truyện PoE2 từ Client.txt (người dùng tự bật).
//!
//! Từ bản 1.0 game không ghi dòng "quest hoàn thành". Dấu hiệu dùng được:
//! - `: You have received 2 Passive Skill Points.` (điểm passive từ quest);
//! - lời thoại của vài boss/NPC trong đúng khu vực;
//! - điểm ascendancy đầu tiên được cộng (đã qua Trial of the Sekhemas).
//!
//! Các quest còn lại không có dấu vết trong log nên người chơi tự đánh dấu. Quest cốt
//! truyện chính được giao diện suy ra từ khu vực đã vào (`doneBy`). Chỉ đọc và hiển thị.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::sync::OnceLock;

#[derive(Debug, Deserialize)]
pub struct Npc {
    pub who: String,
    /// Phần đầu câu thoại; rỗng = câu nào cũng được.
    pub says: String,
    /// true: câu chỉ nói sau khi thắng. false: mới biết là đã gặp boss.
    pub sure: bool,
}

#[derive(Debug, Deserialize)]
pub struct Quest {
    pub id: String,
    pub act: u32,
    pub areas: Vec<String>,
    /// Thưởng 2 điểm passive (có dòng log).
    #[serde(default)]
    pub points: bool,
    /// Khu vực thường đứng lúc nhận điểm (trả quest ở thị trấn thì là thị trấn).
    #[serde(default)]
    pub land: Vec<String>,
    #[serde(default)]
    pub npc: Vec<Npc>,
    #[serde(default)]
    pub ascend: bool,
}

#[derive(Deserialize)]
struct Pack {
    quests: Vec<Quest>,
}

pub fn quests() -> &'static [Quest] {
    static Q: OnceLock<Vec<Quest>> = OnceLock::new();
    Q.get_or_init(|| {
        serde_json::from_str::<Pack>(include_str!("../../src/data/poe2_quests.json"))
            .expect("poe2_quests.json")
            .quests
    })
}

/// Trạng thái đã lưu của một quest. Không có = chưa biết.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Mark {
    /// Log cho biết đã xong.
    Auto,
    /// Log chỉ cho biết có thể đã xong (đã gặp boss).
    Likely,
    /// Người chơi tự đánh dấu xong.
    Done,
    /// Người chơi tự bỏ đánh dấu.
    Undone,
}

pub type Marks = BTreeMap<String, Mark>;

fn is_done(m: Option<&Mark>) -> bool {
    matches!(m, Some(Mark::Auto | Mark::Done))
}

#[derive(Debug, Clone, PartialEq)]
pub enum Event {
    Points,
    Ascend,
    Npc(String, String),
}

/// Phần nội dung sau `[INFO Client 1234] `.
fn body(line: &str) -> Option<&str> {
    let i = line.find("[INFO Client ")?;
    let rest = &line[i..];
    Some(rest[rest.find("] ")? + 2..].trim_end_matches(['\r', '\n']))
}

pub fn parse_event(line: &str) -> Option<Event> {
    let b = body(line)?;
    if b == ": You have received 2 Passive Skill Points." {
        return Some(Event::Points);
    }
    if b.starts_with("Successfully allocated passive skill id: Ascendancy") {
        return Some(Event::Ascend);
    }
    // Chat của người chơi có tiền tố (#, $, %, &, @) nên không trùng tên NPC.
    let (who, says) = b.split_once(": ")?;
    quests()
        .iter()
        .flat_map(|q| &q.npc)
        .any(|n| n.who == who)
        .then(|| Event::Npc(who.to_string(), says.to_string()))
}

/// Người khác vào/rời khu vực: `: Tên has joined the area.`
pub fn parse_other_player(line: &str) -> Option<&str> {
    let b = body(line)?.strip_prefix(": ")?;
    b.strip_suffix(" has joined the area.")
        .or_else(|| b.strip_suffix(" has left the area."))
}

/// G2_3a -> G2_3 (khớp canonicalArea ở actRoute.ts).
fn canonical(id: &str) -> &str {
    let b = id.as_bytes();
    match b {
        [.., d, c] if d.is_ascii_digit() && c.is_ascii_lowercase() => &id[..id.len() - 1],
        _ => id,
    }
}

fn act_of(area: &str) -> Option<u32> {
    if area == "G_Endgame_Town" {
        return Some(6);
    }
    area.strip_prefix('G')?.split_once('_')?.0.parse().ok()
}

/// Quest vừa nhận điểm: ưu tiên quest trả thưởng đúng ở khu vực đang đứng, rồi tới quest
/// duy nhất còn dở trong act, rồi trong cả cốt truyện. Có hơn một khả năng thì không đoán.
fn points_quest(marks: &Marks, visited: &[String], area: &str) -> Option<(&'static Quest, Mark)> {
    let open: Vec<&Quest> = quests()
        .iter()
        .filter(|q| q.points && !is_done(marks.get(&q.id)))
        .filter(|q| {
            q.areas
                .iter()
                .any(|a| a == area || visited.iter().any(|v| canonical(v) == a))
        })
        .collect();
    let only = |list: Vec<&'static Quest>| (list.len() == 1).then(|| list[0]);
    let here: Vec<_> = open
        .iter()
        .copied()
        .filter(|q| q.land.iter().any(|l| l == area))
        .collect();
    if !here.is_empty() {
        return only(here).map(|q| (q, Mark::Auto));
    }
    let act = act_of(area);
    let in_act: Vec<_> = open
        .iter()
        .copied()
        .filter(|q| Some(q.act) == act)
        .collect();
    if !in_act.is_empty() {
        return only(in_act).map(|q| (q, Mark::Auto));
    }
    only(open).map(|q| (q, Mark::Likely))
}

/// Áp một dòng log vào trạng thái quest. Trả về true nếu có thay đổi.
pub fn apply(marks: &mut Marks, visited: &[String], area: &str, ev: &Event) -> bool {
    let area = canonical(area);
    let hit = match ev {
        Event::Points => points_quest(marks, visited, area),
        Event::Ascend => quests().iter().find(|q| q.ascend).map(|q| (q, Mark::Auto)),
        Event::Npc(who, says) => quests().iter().find_map(|q| {
            if !q.areas.iter().any(|a| a == area) {
                return None;
            }
            let n = q
                .npc
                .iter()
                .find(|n| n.who == *who && says.starts_with(&n.says))?;
            Some((q, if n.sure { Mark::Auto } else { Mark::Likely }))
        }),
    };
    let Some((q, mark)) = hit else {
        return false;
    };
    let old = marks.get(&q.id).copied();
    // Đã xong thì giữ nguyên; gặp lại boss không ghi đè lựa chọn của người chơi.
    if is_done(old.as_ref()) || old == Some(mark) || (mark == Mark::Likely && old.is_some()) {
        return false;
    }
    marks.insert(q.id.clone(), mark);
    true
}

/// Gộp kết quả đọc lại lịch sử log. Lựa chọn tay của người chơi luôn được giữ.
pub fn merge(saved: &mut Marks, from_log: &Marks) {
    for (id, m) in from_log {
        match saved.get(id) {
            None => {}
            Some(Mark::Likely) if *m == Mark::Auto => {}
            _ => continue,
        }
        saved.insert(id.clone(), *m);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PRE: &str = "2026/12/20 10:00:00 111 a1b2c3d4 [INFO Client 42] ";

    fn ev(body: &str) -> Option<Event> {
        parse_event(&format!("{PRE}{body}\r\n"))
    }

    fn vis(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn data_uses_known_areas() {
        let acts: serde_json::Value =
            serde_json::from_str(include_str!("../../src/data/poe2_acts.json")).unwrap();
        let mut known = vec!["G_Endgame_Town".to_string()];
        for a in acts["acts"].as_array().unwrap() {
            known.push(a["town"]["id"].as_str().unwrap().into());
            for x in a["areas"].as_array().unwrap() {
                known.push(x["id"].as_str().unwrap().into());
            }
        }
        let mut ids = std::collections::HashSet::new();
        for q in quests() {
            assert!(ids.insert(&q.id), "trùng id {}", q.id);
            assert!(!q.areas.is_empty());
            for a in q.areas.iter().chain(&q.land) {
                assert!(known.contains(a), "{}: {a}", q.id);
            }
            assert_eq!(q.points, !q.land.is_empty(), "{}", q.id);
        }
        // Node thưởng: mỗi node một quest, và có trong bảng thưởng.
        let raw: serde_json::Value =
            serde_json::from_str(include_str!("../../src/data/poe2_quests.json")).unwrap();
        let rewards: serde_json::Value =
            serde_json::from_str(include_str!("../../src/data/poe2_quest_rewards.json")).unwrap();
        let mut nodes = std::collections::HashSet::new();
        for q in raw["quests"].as_array().unwrap() {
            if let Some(n) = q["node"].as_u64() {
                assert!(nodes.insert(n), "trùng node {n}");
                assert!(rewards["nodes"][n.to_string()]["name"].is_string(), "{n}");
            }
        }
        assert_eq!(nodes.len(), 16);
        // 12 lần +2 điểm trong cốt truyện 1.0.
        assert_eq!(quests().iter().filter(|q| q.points).count(), 12);
    }

    #[test]
    fn parses_only_system_and_npc_lines() {
        assert_eq!(
            ev(": You have received 2 Passive Skill Points."),
            Some(Event::Points)
        );
        for l in [
            ": You have received 2 Weapon Set Passive Skill Points.",
            ": You have received a Passive Skill Point.",
            "Testa: You have received 2 Passive Skill Points.",
            "@From Beira of the Rotten Pack: hi",
            "#Hinekora: The warrior emerges",
        ] {
            assert_eq!(ev(l), None, "{l}");
        }
        assert!(matches!(
            ev("Hinekora: The warrior emerges."),
            Some(Event::Npc(..))
        ));
        assert_eq!(
            ev("Successfully allocated passive skill id: AscendancyMonk1Notable2, name: X"),
            Some(Event::Ascend)
        );
        assert_eq!(
            parse_other_player(&format!("{PRE}: Mira has joined the area.\r\n")),
            Some("Mira")
        );
        assert_eq!(
            parse_other_player(&format!("{PRE}%Bran: Mira has joined the area.")),
            None
        );
    }

    #[test]
    fn full_campaign_points_land_on_their_quests() {
        // (khu vực đã vào thêm, nơi nhận điểm, quest): nơi nhận đo từ log 1.0.
        let steps = [
            ("G1_11", "G1_11", "a1-crowbell"),
            ("G1_13_1", "G1_town", "a1-lute"),
            ("G2_4_1", "G2_4_1", "a2-kabala"),
            ("G2_8", "G2_town", "a2-letter"),
            ("G3_3", "G3_2_1", "a3-silverfist"),
            ("G3_16", "G3_16", "a3-sacrifice"),
            ("G4_4_3", "G4_4_3", "a4-ancestors"),
            ("G4_2_2", "G4_town", "a4-mists"),
            ("G5_6", "G5_town", "a5-thrax"),
            ("G5_4", "G5_4", "a5-armando"),
            ("G6_5", "G6_3", "a6-oriana"),
            ("G6_6_2", "G_Endgame_Town", "a6-beast"),
        ];
        let (mut marks, mut visited) = (Marks::new(), Vec::new());
        for (go, at, id) in steps {
            visited.push(go.to_string());
            assert!(apply(&mut marks, &visited, at, &Event::Points), "{id}");
            assert_eq!(marks.get(id), Some(&Mark::Auto), "{id}");
        }
        assert_eq!(marks.len(), 12);
        assert!(!apply(&mut marks, &visited, "G1_11", &Event::Points));
    }

    #[test]
    fn points_do_not_guess() {
        let mut m = Marks::new();
        // Hai quest cùng dở, đứng ở nơi không gợi ý được gì.
        let v = vis(&["G1_11", "G1_13_1"]);
        assert!(!apply(&mut m, &v, "G1_15", &Event::Points));
        // Chưa tới Ogham Farmlands thì điểm nhận ở trại là của Crowbell.
        assert!(apply(&mut m, &vis(&["G1_11"]), "G1_town", &Event::Points));
        assert_eq!(m.get("a1-crowbell"), Some(&Mark::Auto));
        // Dùng sách muộn, đã sang act khác: chỉ ghi là "có thể".
        assert!(apply(&mut m, &vis(&["G1_13_1"]), "G2_1", &Event::Points));
        assert_eq!(m.get("a1-lute"), Some(&Mark::Likely));
    }

    #[test]
    fn npc_needs_the_right_area() {
        let mut m = Marks::new();
        let e = ev("Beira of the Rotten Pack: Invader!").unwrap();
        assert!(!apply(&mut m, &[], "G1_4", &e));
        assert!(apply(&mut m, &[], "G1_2", &e));
        assert_eq!(m.get("a1-beira"), Some(&Mark::Likely));
        let e = ev("The King in the Mists: We will meet again...").unwrap();
        assert!(apply(&mut m, &[], "G1_12", &e));
        assert_eq!(m.get("a1-mists"), Some(&Mark::Auto));
        let e = ev("The King in the Mists: Welcome").unwrap();
        assert!(!apply(&mut Marks::new(), &[], "G1_12", &e));
    }

    #[test]
    fn manual_choice_survives_history() {
        let mut saved = Marks::from([
            ("a".to_string(), Mark::Undone),
            ("b".to_string(), Mark::Likely),
            ("c".to_string(), Mark::Done),
        ]);
        let log = ["a", "b", "c", "d"].map(|k| (k.to_string(), Mark::Auto));
        merge(&mut saved, &Marks::from(log));
        assert_eq!(saved["a"], Mark::Undone);
        assert_eq!(saved["b"], Mark::Auto);
        assert_eq!(saved["c"], Mark::Done);
        assert_eq!(saved["d"], Mark::Auto);
    }

    #[test]
    fn variants_share_an_id() {
        assert_eq!(canonical("G2_3a"), "G2_3");
        assert_eq!(canonical("G4_11_1b"), "G4_11_1");
        assert_eq!(canonical("G1_town"), "G1_town");
    }
}
