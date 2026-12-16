//! Dữ liệu nhúng: đồ thị cây passive (GGG) và bảng gem (RePoE), tạo trong CI bởi
//! `tools/datapack/tree.py` và `tools/datapack/gems.py`.

use serde::Deserialize;
use std::collections::HashMap;
use std::sync::OnceLock;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NodeKind {
    Small,
    Notable,
    Keystone,
    Jewel,
    Attribute,
    ClassStart,
    AscStart,
}

#[derive(Debug, Deserialize)]
pub struct Node {
    pub h: u32,
    pub id: String,
    pub name: String,
    pub kind: NodeKind,
    #[serde(default)]
    pub asc: Option<String>,
    #[serde(default)]
    pub stats: Vec<String>,
    pub adj: Vec<u32>,
}

#[derive(Debug, Clone, Deserialize, serde::Serialize)]
pub struct Ascendancy {
    pub id: String,
    pub name: String,
    pub start: u32,
}

#[derive(Debug, Clone, Deserialize, serde::Serialize)]
pub struct Class {
    pub name: String,
    pub start: u32,
    /// [str, dex, int] gốc của class.
    pub attributes: [u32; 3],
    pub ascendancies: Vec<Ascendancy>,
}

#[derive(Debug, Deserialize)]
struct GraphFile {
    version: String,
    classes: Vec<Class>,
    nodes: Vec<Node>,
}

pub struct Graph {
    pub version: String,
    pub classes: Vec<Class>,
    pub nodes: Vec<Node>,
    /// hash -> vị trí trong `nodes`.
    pub index: HashMap<u32, usize>,
    /// Cạnh theo vị trí.
    pub adj: Vec<Vec<usize>>,
}

pub fn graph() -> &'static Graph {
    static G: OnceLock<Graph> = OnceLock::new();
    G.get_or_init(|| {
        let f: GraphFile = serde_json::from_str(include_str!("../data/poe2_graph.json"))
            .expect("data/poe2_graph.json hỏng");
        let index: HashMap<u32, usize> =
            f.nodes.iter().enumerate().map(|(i, n)| (n.h, i)).collect();
        let adj = f
            .nodes
            .iter()
            .map(|n| n.adj.iter().filter_map(|h| index.get(h).copied()).collect())
            .collect();
        Graph {
            version: f.version,
            classes: f.classes,
            nodes: f.nodes,
            index,
            adj,
        }
    })
}

#[derive(Debug, Clone, Deserialize)]
pub struct Gem {
    pub id: String,
    pub name: String,
    pub support: bool,
    pub tags: Vec<String>,
    /// Trọng số yêu cầu [str, dex, int].
    pub attributes: [u32; 3],
    #[serde(default)]
    pub recommended: Vec<String>,
    #[serde(default)]
    pub lineage: bool,
}

impl Gem {
    pub fn has_tag(&self, t: &str) -> bool {
        self.tags.iter().any(|x| x == t)
    }
}

#[derive(Debug, Deserialize)]
struct GemFile {
    version: String,
    gems: Vec<Gem>,
}

pub struct Gems {
    pub version: String,
    pub list: Vec<Gem>,
    pub by_id: HashMap<String, usize>,
}

impl Gems {
    pub fn get(&self, id: &str) -> Option<&Gem> {
        self.by_id.get(id).map(|&i| &self.list[i])
    }
}

pub fn gems() -> &'static Gems {
    static G: OnceLock<Gems> = OnceLock::new();
    G.get_or_init(|| {
        let f: GemFile = serde_json::from_str(include_str!("../data/poe2_gems.json"))
            .expect("data/poe2_gems.json hỏng");
        let by_id = f
            .gems
            .iter()
            .enumerate()
            .map(|(i, g)| (g.id.clone(), i))
            .collect();
        Gems {
            version: f.version,
            list: f.gems,
            by_id,
        }
    })
}
