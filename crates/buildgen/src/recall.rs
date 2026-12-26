//! Bài học từ các build đã dựng: với một skill, thứ gì từng có ích cho những build giống nó.
//! Chỉ để chọn thứ đáng đo trước; PoB vẫn chấm mọi lựa chọn. Bài học rút thẳng từ kho build đã lưu (`Catalog`), nên kho được
//! dựng lại thì bài học đổi theo, không có file riêng phải giữ cho khớp.

use crate::{
    data,
    lab::{style, Entry},
};
use serde::Serialize;
use std::collections::HashMap;

/// Đo trên kho 262 build, giấu skill đang hỏi: 30 support đầu gồm 91% support mà build cuối cùng dùng, 1000 node đầu gồm 93%.
const SUPPORTS: usize = 30;
const NODES: usize = 1000;

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Recall {
    /// Support, xếp theo mức hay dùng ở build giống nhất.
    pub supports: Vec<String>,
    /// Skill phụ mọi build từng giữ lại.
    pub extras: Vec<String>,
    /// Hash node passive.
    pub nodes: Vec<u32>,
}

/// Hai build giống nhau tới đâu: cùng skill, cách đánh, hệ sát thương, vũ khí.
fn alike(e: &Entry, skill: &str, weapon: Option<&str>) -> u32 {
    let s = data::gems()
        .get(skill)
        .map(|g| style(&g.tags))
        .unwrap_or(e.style);
    1 + 6 * u32::from(e.gems.first().is_some_and(|g| g == skill))
        + 3 * u32::from(e.style.delivery == s.delivery)
        + 3 * u32::from(e.style.element == s.element)
        + 2 * u32::from(weapon == Some(e.weapon.as_str()))
}

fn top<T: Ord + Clone>(votes: HashMap<T, u32>, n: usize) -> Vec<T> {
    let mut l: Vec<(T, u32)> = votes.into_iter().collect();
    l.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    l.truncate(n);
    l.into_iter().map(|(k, _)| k).collect()
}

/// Bài học cho `skill` của `class`; None khi kho chưa có build nào.
pub fn recall(builds: &[&Entry], class: &str, skill: &str, weapon: Option<&str>) -> Option<Recall> {
    if builds.is_empty() {
        return None;
    }
    let (mut supports, mut extras, mut nodes) = (HashMap::new(), HashMap::new(), HashMap::new());
    for e in builds {
        let near = alike(e, skill, weapon);
        for g in e.gems.iter().skip(1) {
            *supports.entry(g.clone()).or_insert(0) += near;
        }
        for x in &e.extras {
            *extras.entry(x.id.clone()).or_insert(0) += near;
        }
        // Cây chung cho mọi class nhưng điểm xuất phát khác nhau: node hay dùng ở class khác thường quá xa.
        let near = near + 6 * u32::from(e.class == class);
        for n in &e.nodes {
            *nodes.entry(*n).or_insert(0) += near;
        }
    }
    Some(Recall {
        supports: top(supports, SUPPORTS),
        extras: top(extras, usize::MAX),
        nodes: top(nodes, NODES),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lab::catalog;

    #[test]
    fn a_hidden_skill_still_gets_most_of_what_its_build_used() {
        let all = &catalog().builds;
        let (mut hit, mut total) = (0, 0);
        for b in all.iter().step_by(13) {
            let others: Vec<&Entry> = all.iter().filter(|e| e.gems[0] != b.gems[0]).collect();
            let r = recall(&others, &b.class, &b.gems[0], Some(&b.weapon)).unwrap();
            assert!(r.supports.len() <= SUPPORTS && r.nodes.len() <= NODES);
            total += b.gems.len() - 1;
            hit += b.gems[1..]
                .iter()
                .filter(|g| r.supports.contains(g))
                .count();
        }
        assert!(hit * 10 >= total * 8, "chỉ nhớ {hit}/{total} support");
    }

    #[test]
    fn builds_like_this_one_come_first() {
        let all = &catalog().builds;
        let b = &all[0];
        let r = recall(
            &all.iter().collect::<Vec<_>>(),
            &b.class,
            &b.gems[0],
            Some(&b.weapon),
        )
        .unwrap();
        assert!(b.gems[1..].iter().all(|g| r.supports.contains(g)));
        assert_eq!(recall(&[], &b.class, &b.gems[0], None), None);
    }
}
