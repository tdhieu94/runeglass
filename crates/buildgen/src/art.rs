//! Ảnh item và bản đồ cây passive cho trang nhân vật.

use crate::data::{graph, NodeKind, ICON_HOST};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::sync::OnceLock;

#[derive(Deserialize)]
struct ItemArt {
    bases: HashMap<String, String>,
    uniques: HashMap<String, String>,
}

static ART_OVERRIDE: OnceLock<String> = OnceLock::new();

/// Bảng ảnh item mới hơn (tải lúc chạy); gọi trước lần dùng đầu tiên.
pub fn set_item_art_override(json: String) {
    let _ = ART_OVERRIDE.set(json);
}

fn item_table() -> &'static ItemArt {
    static T: OnceLock<ItemArt> = OnceLock::new();
    T.get_or_init(|| {
        crate::data::load(
            &ART_OVERRIDE,
            include_str!("../data/poe2_item_art.json"),
            "data/poe2_item_art.json",
        )
    })
}

/// Địa chỉ ảnh của món đồ (rỗng nếu không biết). Đồ magic có tên kèm tiền tố/hậu tố,
/// nên tìm base dài nhất nằm trong tên.
pub fn item_icon(rarity: &str, name: &str, base: &str) -> String {
    let t = item_table();
    let path = (rarity == "unique")
        .then(|| t.uniques.get(name))
        .flatten()
        .or_else(|| t.bases.get(base))
        .or_else(|| {
            let padded = format!(" {base} ");
            t.bases
                .iter()
                .filter(|(b, _)| padded.contains(&format!(" {b} ")))
                .max_by_key(|(b, _)| b.len())
                .map(|(_, p)| p)
        });
    path.map(|p| format!("{ICON_HOST}Art/2DItems/{p}.webp"))
        .unwrap_or_default()
}

#[derive(Serialize)]
pub struct MapNode {
    pub h: u32,
    pub x: i32,
    pub y: i32,
    pub kind: NodeKind,
    pub name: &'static str,
    pub stats: &'static [String],
    #[serde(skip_serializing_if = "Option::is_none")]
    pub asc: Option<&'static str>,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub icon: String,
}

#[derive(Serialize)]
pub struct MapAscendancy {
    pub id: &'static str,
    pub name: &'static str,
    pub image: String,
}

#[derive(Serialize)]
pub struct MapSwap {
    /// Tên class hoặc id ascendancy.
    pub of: &'static str,
    pub h: u32,
    pub name: &'static str,
    pub stats: &'static [String],
}

#[derive(Serialize)]
pub struct TreeMap {
    pub nodes: Vec<MapNode>,
    /// [a, b] là đoạn thẳng; [a, b, cx, cy] là cung tròn quanh (cx, cy).
    pub edges: Vec<Vec<i64>>,
    pub ascendancies: Vec<MapAscendancy>,
    /// Node có tên và chỉ số riêng cho một class hoặc ascendancy.
    pub swaps: Vec<MapSwap>,
}

/// Bản đồ cây passive để vẽ: node có vị trí, đường nối, ảnh ascendancy.
pub fn tree_map() -> TreeMap {
    let g = graph();
    let image = |p: &str| {
        if p.is_empty() {
            String::new()
        } else {
            format!("{ICON_HOST}{p}.webp")
        }
    };
    let mut nodes = Vec::new();
    let mut edges = Vec::new();
    let mut curved = HashSet::new();
    for n in &g.nodes {
        // Hình trang trí (mastery) không có vị trí; node lẻ không nối với đâu thì bỏ.
        let Some([x, y]) =
            n.p.filter(|_| !(n.adj.is_empty() && n.kind == NodeKind::Small))
        else {
            continue;
        };
        nodes.push(MapNode {
            h: n.h,
            x,
            y,
            kind: n.kind,
            name: &n.name,
            stats: &n.stats,
            asc: n.asc.as_deref(),
            icon: image(&n.icon),
        });
        for &[to, cx, cy] in &n.arc {
            let to = to as u32;
            if curved.insert((n.h.min(to), n.h.max(to))) {
                edges.push(vec![n.h.into(), to.into(), cx, cy]);
            }
        }
    }
    let drawn: HashSet<u32> = nodes.iter().map(|n| n.h).collect();
    edges.retain(|e: &Vec<i64>| e[..2].iter().all(|&h| drawn.contains(&(h as u32))));
    for n in g.nodes.iter().filter(|n| drawn.contains(&n.h)) {
        for &o in n.adj.iter().filter(|&&o| n.h < o && drawn.contains(&o)) {
            if !curved.contains(&(n.h, o)) {
                edges.push(vec![n.h.into(), o.into()]);
            }
        }
    }
    let ascendancies = g
        .classes
        .iter()
        .flat_map(|c| &c.ascendancies)
        .map(|a| MapAscendancy {
            id: &a.id,
            name: &a.name,
            image: image(&a.image),
        })
        .collect();
    let swaps = g
        .classes
        .iter()
        .flat_map(|c| {
            let own = c.swap.iter().map(|s| (c.name.as_str(), s));
            let asc = c
                .ascendancies
                .iter()
                .flat_map(|a| a.swap.iter().map(|s| (a.id.as_str(), s)));
            own.chain(asc)
        })
        .map(|(of, s)| MapSwap {
            of,
            h: s.h,
            name: &s.name,
            stats: &s.stats,
        })
        .collect();
    TreeMap {
        nodes,
        edges,
        ascendancies,
        swaps,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn item_icons_for_base_unique_and_magic() {
        let url = item_icon("rare", "Dragon Fang", "Phantom Kris");
        assert!(url.starts_with("https://cdn.poe2db.tw/image/Art/2DItems/Weapons/"));
        assert!(url.ends_with(".webp"));
        assert!(item_icon("unique", "Wings of Caelyn", "Rusted Greathelm").contains("/Uniques/"));
        // Tên magic: lấy base dài nhất ("Transcendent Life Flask"), không phải base ngắn hơn.
        let magic = "Compact Transcendent Life Flask of the Medic";
        assert_eq!(
            item_icon("magic", magic, magic),
            item_icon("normal", "x", "Transcendent Life Flask")
        );
        assert_eq!(item_icon("rare", "x", "Không có"), "");
    }

    #[test]
    fn tree_map_has_positions_and_valid_edges() {
        let m = tree_map();
        assert!(m.nodes.len() > 3000, "{}", m.nodes.len());
        let ids: HashSet<i64> = m.nodes.iter().map(|n| n.h.into()).collect();
        assert!(m
            .edges
            .iter()
            .all(|e| ids.contains(&e[0]) && ids.contains(&e[1]) && (e.len() == 2 || e.len() == 4)));
        assert!(m.edges.iter().any(|e| e.len() == 4));
        assert!(m.ascendancies.iter().all(|a| !a.image.is_empty()));
    }
}
