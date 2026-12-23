//! Điểm passive kế tiếp cần cộng để đi tới giai đoạn của guide đang theo.
//!
//! Chỉ tính toán để hiển thị. Node đã cộng lấy từ `Client.txt` (nếu người dùng bật); không có
//! thì coi như đã cộng xong giai đoạn trước của guide.

use crate::data::{graph, Graph, NodeKind};
use serde::Serialize;
use std::collections::{HashMap, HashSet, VecDeque};

#[derive(Debug, Clone, Serialize)]
pub struct TreeStep {
    pub h: u32,
    pub name: String,
    pub kind: NodeKind,
    pub stats: Vec<String>,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct TreePlan {
    /// Node đã cộng đọc được từ log; false = suy ra từ giai đoạn trước.
    pub exact: bool,
    /// Node đã cộng (hash), gồm cả ascendancy.
    pub taken: Vec<u32>,
    /// Node còn phải cộng theo thứ tự nên cộng, điểm kế tiếp ở đầu.
    pub next: Vec<TreeStep>,
    pub next_asc: Vec<TreeStep>,
    /// Đã cộng nhưng guide không dùng (cần hoàn điểm).
    pub drop: Vec<TreeStep>,
    /// Số node thường của giai đoạn đã cộng / tổng số.
    pub done: usize,
    pub total: usize,
    /// Node trong guide mà dữ liệu cây chưa có.
    pub unknown: usize,
    pub ascendancy_id: Option<String>,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct Target<'a> {
    /// Node của giai đoạn đang theo, thứ tự như trong guide.
    pub ids: &'a [String],
    /// Node của giai đoạn trước, dùng khi chưa biết người chơi đã cộng gì.
    pub prev: &'a [String],
    /// Node các giai đoạn sau: cộng sớm thì không tính là thừa.
    pub later: &'a [String],
    /// Tên hoặc id ascendancy.
    pub ascendancy: &'a str,
}

fn is_goal(k: NodeKind) -> bool {
    matches!(k, NodeKind::Notable | NodeKind::Keystone | NodeKind::Jewel)
}

fn is_start(k: NodeKind) -> bool {
    matches!(k, NodeKind::ClassStart | NodeKind::AscStart)
}

/// Các node trong `set` đi tới được từ `from` mà chỉ đi qua `set`.
fn reachable(g: &Graph, from: &HashSet<usize>, set: &HashSet<usize>) -> HashSet<usize> {
    let mut seen = HashSet::new();
    let mut queue: Vec<usize> = from.iter().copied().collect();
    while let Some(u) = queue.pop() {
        for &w in &g.adj[u] {
            if set.contains(&w) && !from.contains(&w) && seen.insert(w) {
                queue.push(w);
            }
        }
    }
    seen
}

/// Xếp thứ tự cộng: luôn đi đường ngắn nhất tới notable/keystone/ổ jewel gần nhất, node nhỏ còn
/// lại xếp sau. Node không nối được (dữ liệu cây thiếu) nằm cuối.
fn order(g: &Graph, mut inside: HashSet<usize>, want: &[usize]) -> Vec<usize> {
    let rank: HashMap<usize, usize> = want.iter().enumerate().map(|(k, &i)| (i, k)).collect();
    let mut left: HashSet<usize> = want.iter().copied().collect();
    let mut out = Vec::with_capacity(want.len());
    loop {
        let mut from: HashMap<usize, usize> = HashMap::new();
        let mut dist: HashMap<usize, usize> = HashMap::new();
        let mut queue = VecDeque::new();
        for &i in &left {
            if !g.locked(i, &inside) && g.adj[i].iter().any(|w| inside.contains(w)) {
                dist.insert(i, 0);
            }
        }
        let mut first: Vec<usize> = dist.keys().copied().collect();
        first.sort_by_key(|i| rank[i]);
        queue.extend(first.iter().copied());
        while let Some(u) = queue.pop_front() {
            for &w in &g.adj[u] {
                if left.contains(&w) && !dist.contains_key(&w) && !g.locked(w, &inside) {
                    dist.insert(w, dist[&u] + 1);
                    from.insert(w, u);
                    queue.push_back(w);
                }
            }
        }
        let goal = dist
            .iter()
            .filter(|(i, _)| is_goal(g.nodes[**i].kind))
            .min_by_key(|(i, d)| (**d, rank[*i]))
            .map(|(i, _)| *i)
            .or_else(|| first.first().copied());
        let Some(goal) = goal else { break };
        let mut path = vec![goal];
        while let Some(&p) = from.get(path.last().unwrap()) {
            path.push(p);
        }
        for i in path.into_iter().rev() {
            left.remove(&i);
            inside.insert(i);
            out.push(i);
        }
    }
    let mut rest: Vec<usize> = left.into_iter().collect();
    rest.sort_by_key(|i| rank[i]);
    out.extend(rest);
    out
}

/// `log`: id các node người chơi đã cộng theo `Client.txt` (rỗng nếu không biết).
pub fn plan(t: Target, log: &[String]) -> TreePlan {
    let g = graph();
    let by_id = crate::guidebook::node_index();
    let resolve = |ids: &[String]| -> (Vec<usize>, usize) {
        let mut seen = HashSet::new();
        let mut unknown = 0;
        let mut out = Vec::new();
        for id in ids {
            match by_id.get(id.as_str()) {
                Some(&i) if !is_start(g.nodes[i].kind) => {
                    if seen.insert(i) {
                        out.push(i);
                    }
                }
                Some(_) => {}
                None => unknown += 1,
            }
        }
        (out, unknown)
    };
    let (target, unknown) = resolve(t.ids);
    let (prev, _) = resolve(t.prev);
    let (later, _) = resolve(t.later);
    let (logged, _) = resolve(log);

    let found = g.classes.iter().find_map(|c| {
        let a = c
            .ascendancies
            .iter()
            .find(|a| a.name == t.ascendancy || a.id == t.ascendancy)?;
        Some((c, a))
    });
    let is_main = |i: &usize| g.nodes[*i].asc.is_none();
    let mut starts: HashSet<usize> = HashSet::new();
    match found {
        Some((c, a)) => {
            starts.extend(g.index.get(&c.start));
            starts.extend(g.index.get(&a.start));
        }
        // Guide không ghi ascendancy: lấy các điểm xuất phát mà guide có đi qua.
        None => starts.extend(target.iter().flat_map(|&i| {
            g.adj[i]
                .iter()
                .copied()
                .filter(|&w| is_start(g.nodes[w].kind))
        })),
    }

    // Log bị xoá bớt hoặc bật muộn thì danh sách sẽ đứt đoạn: khi đó không dùng một mình nó.
    let main_log: HashSet<usize> = logged.iter().copied().filter(is_main).collect();
    let linked = reachable(g, &starts, &main_log).len();
    let exact = !main_log.is_empty() && linked * 10 >= main_log.len() * 9;
    let mut taken: Vec<usize> = logged;
    if !exact {
        let have: HashSet<usize> = taken.iter().copied().collect();
        taken.extend(prev.iter().copied().filter(|i| !have.contains(i)));
    }
    let have: HashSet<usize> = taken.iter().copied().collect();
    let used: HashSet<usize> = target.iter().chain(&later).copied().collect();

    let inside: HashSet<usize> = starts.union(&have).copied().collect();
    let left: Vec<usize> = target
        .iter()
        .copied()
        .filter(|i| !have.contains(i))
        .collect();
    let (main, asc): (Vec<usize>, Vec<usize>) = left.into_iter().partition(is_main);
    let swaps = found
        .map(|(c, a)| g.swaps(&c.name, &a.id))
        .unwrap_or_default();
    let step = |i: usize| {
        let n = &g.nodes[i];
        let (name, stats) = swaps
            .get(&n.h)
            .map_or((&n.name, &n.stats), |s| (&s.name, &s.stats));
        TreeStep {
            h: n.h,
            name: name.clone(),
            kind: n.kind,
            stats: stats.clone(),
        }
    };
    let total = target.iter().filter(|i| is_main(i)).count();
    TreePlan {
        exact,
        taken: taken.iter().map(|&i| g.nodes[i].h).collect(),
        done: total - main.len(),
        total,
        next: order(g, inside.clone(), &main)
            .into_iter()
            .map(step)
            .collect(),
        next_asc: order(g, inside, &asc).into_iter().map(step).collect(),
        drop: taken
            .iter()
            .filter(|i| !used.contains(i))
            .map(|&i| step(i))
            .collect(),
        unknown,
        ascendancy_id: found.map(|(_, a)| a.id.clone()),
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn class_variants_resolve_and_show_their_own_text() {
        let ids = vec!["shadow_class_start25".to_string()];
        let p = super::plan(
            super::Target {
                ids: &ids,
                prev: &[],
                later: &[],
                ascendancy: "Assassin",
            },
            &[],
        );
        assert_eq!((p.unknown, p.next.len()), (0, 1));
        assert!(
            p.next[0].stats.iter().any(|s| s.contains("Opening Blow")),
            "{:?}",
            p.next[0].stats
        );
    }

    /// The Hollowkeeper chỉ mở sau khi cộng hai notable khác, dù guide ghi nó ở đầu.
    #[test]
    fn locked_nodes_come_after_what_opens_them() {
        let g = graph();
        let i = g
            .nodes
            .iter()
            .position(|n| n.name == "The Hollowkeeper")
            .unwrap();
        let needs: Vec<usize> = g.nodes[i].needs.iter().map(|h| g.index[h]).collect();
        assert_eq!(needs.len(), 2);
        let near = g.nodes[needs[0]]
            .adj
            .iter()
            .map(|h| g.index[h])
            .find(|&k| k != i)
            .unwrap();
        let far = g.nodes[needs[1]]
            .adj
            .iter()
            .map(|h| g.index[h])
            .find(|&k| k != i)
            .unwrap();
        let out = order(g, HashSet::from([near, far]), &[i, needs[0], needs[1]]);
        assert_eq!(out.len(), 3);
        assert_eq!(out[2], i);
    }

    use super::*;
    use crate::{generate, Generated, Request};

    fn build() -> Generated {
        generate(&Request {
            class: "Sorceress".into(),
            ascendancy: "Stormweaver".into(),
            main_skill: "Metadata/Items/Gems/SkillGemSpark".into(),
            level: 60,
            defence: None,
        })
        .unwrap()
    }

    fn ids(b: &Generated) -> Vec<String> {
        b.passives
            .iter()
            .chain(&b.ascendancy_nodes)
            .map(|a| a.id.clone())
            .collect()
    }

    /// Mỗi điểm kế tiếp phải nối với phần đã có, như luật cộng điểm trong game.
    fn assert_connected(p: &TreePlan, start: u32) {
        let g = graph();
        let mut have: HashSet<u32> = p.taken.iter().copied().chain([start]).collect();
        for s in &p.next {
            let n = &g.nodes[g.index[&s.h]];
            assert!(n.adj.iter().any(|w| have.contains(w)), "{} rời rạc", s.name);
            have.insert(s.h);
        }
    }

    #[test]
    fn from_scratch_covers_target_in_connected_order() {
        let b = build();
        let all = ids(&b);
        let start = graph()
            .classes
            .iter()
            .find(|c| c.name == b.class)
            .unwrap()
            .start;
        let t = Target {
            ids: &all,
            ascendancy: &b.ascendancy,
            ..Default::default()
        };
        let p = plan(t, &[]);
        assert!(!p.exact);
        assert_eq!(p.next.len(), b.passives.len());
        assert_eq!(p.next_asc.len(), b.ascendancy_nodes.len());
        assert_eq!((p.done, p.total, p.unknown), (0, b.passives.len(), 0));
        assert_connected(&p, start);
    }

    #[test]
    fn follows_the_log_and_flags_extra_points() {
        let b = build();
        let all = ids(&b);
        let g = graph();
        let start = g.classes.iter().find(|c| c.name == b.class).unwrap().start;
        let target: HashSet<u32> = b.passives.iter().map(|a| a.hash).collect();
        let mut log: Vec<String> = b.passives[..10].iter().map(|a| a.id.clone()).collect();
        // Một node thừa nối với phần đã cộng.
        let extra = b.passives[..10]
            .iter()
            .flat_map(|a| g.nodes[g.index[&a.hash]].adj.clone())
            .find(|h| !target.contains(h) && !is_start(g.nodes[g.index[h]].kind))
            .unwrap();
        log.push(g.nodes[g.index[&extra]].id.clone());
        let t = Target {
            ids: &all,
            ascendancy: &b.ascendancy,
            ..Default::default()
        };
        let p = plan(t, &log);
        assert!(p.exact);
        assert_eq!(p.done, 10);
        assert_eq!(p.drop.iter().map(|s| s.h).collect::<Vec<_>>(), [extra]);
        assert_connected(&p, start);
        // Node thừa nhưng giai đoạn sau cần thì không phải hoàn điểm.
        let later = [g.nodes[g.index[&extra]].id.clone()];
        assert!(plan(Target { later: &later, ..t }, &log).drop.is_empty());
    }

    #[test]
    fn broken_log_falls_back_to_previous_stage() {
        let b = build();
        let all = ids(&b);
        let prev: Vec<String> = b.passives[..20].iter().map(|a| a.id.clone()).collect();
        // Chỉ thấy vài node ở xa: log bật muộn.
        let log: Vec<String> = b.passives[25..30].iter().map(|a| a.id.clone()).collect();
        let t = Target {
            ids: &all,
            prev: &prev,
            ascendancy: &b.ascendancy,
            ..Default::default()
        };
        let p = plan(t, &log);
        assert!(!p.exact);
        assert_eq!(p.done, 25);
    }

    #[test]
    fn unknown_nodes_are_counted() {
        let p = plan(
            Target {
                ids: &["khong_co_node_nay".to_string()],
                ..Default::default()
            },
            &[],
        );
        assert_eq!((p.unknown, p.total, p.next.len()), (1, 0, 0));
    }
}
