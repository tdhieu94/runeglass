//! Dữ liệu nhúng: đồ thị cây passive (GGG) và bảng gem (RePoE), tạo trong CI bởi
//! `tools/datapack/tree.py` và `tools/datapack/gems.py`.

use serde::Deserialize;
use std::collections::{HashMap, HashSet};
use std::sync::OnceLock;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, serde::Serialize)]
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
    /// Các node phải cộng trước thì node này mới mở.
    #[serde(default)]
    pub needs: Vec<u32>,
    /// Vị trí trên bản đồ cây.
    #[serde(default)]
    pub p: Option<[i32; 2]>,
    /// Đường nối cong: [node kia, tâm x, tâm y].
    #[serde(default)]
    pub arc: Vec<[i64; 3]>,
    /// Đường dẫn ảnh (chỉ notable và keystone).
    #[serde(default)]
    pub icon: String,
}

/// Node đổi tác dụng theo class hoặc ascendancy (cùng vị trí trên cây chung).
#[derive(Debug, Clone, Deserialize, serde::Serialize)]
pub struct Swap {
    pub h: u32,
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub stats: Vec<String>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub icon: String,
}

#[derive(Debug, Clone, Deserialize, serde::Serialize)]
pub struct Ascendancy {
    pub id: String,
    pub name: String,
    pub start: u32,
    #[serde(default)]
    pub image: String,
    #[serde(default, skip_serializing)]
    pub swap: Vec<Swap>,
}

#[derive(Debug, Clone, Deserialize, serde::Serialize)]
pub struct Class {
    pub name: String,
    pub start: u32,
    /// [str, dex, int] gốc của class.
    pub attributes: [u32; 3],
    pub ascendancies: Vec<Ascendancy>,
    #[serde(default, skip_serializing)]
    pub swap: Vec<Swap>,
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

impl Graph {
    /// Các node đổi tác dụng với class (và ascendancy, theo id hoặc tên) này.
    /// Node còn khoá: chưa cộng đủ các node mở nó.
    pub fn locked(&self, i: usize, have: &HashSet<usize>) -> bool {
        self.nodes[i]
            .needs
            .iter()
            .any(|h| self.index.get(h).is_none_or(|k| !have.contains(k)))
    }

    pub fn swaps(&self, class: &str, ascendancy: &str) -> HashMap<u32, &Swap> {
        let class = self.classes.iter().find(|c| c.name == class);
        let asc = class.and_then(|c| {
            c.ascendancies
                .iter()
                .find(|a| a.id == ascendancy || a.name == ascendancy)
        });
        class
            .into_iter()
            .flat_map(|c| &c.swap)
            .chain(asc.into_iter().flat_map(|a| &a.swap))
            .map(|s| (s.h, s))
            .collect()
    }

    pub(crate) fn all_swaps(&self) -> impl Iterator<Item = &Swap> {
        self.classes.iter().flat_map(|c| {
            c.swap
                .iter()
                .chain(c.ascendancies.iter().flat_map(|a| &a.swap))
        })
    }
}

static GRAPH_OVERRIDE: OnceLock<String> = OnceLock::new();
static GEMS_OVERRIDE: OnceLock<String> = OnceLock::new();

/// Dùng dữ liệu cây passive / gem mới hơn (tải lúc chạy) thay bản nhúng. Gọi trước lần
/// dùng đầu tiên; JSON hỏng thì vẫn dùng bản nhúng.
pub fn set_graph_override(json: String) {
    let _ = GRAPH_OVERRIDE.set(json);
}

pub fn set_gems_override(json: String) {
    let _ = GEMS_OVERRIDE.set(json);
}

pub(crate) fn load<T: serde::de::DeserializeOwned>(
    over: &OnceLock<String>,
    bundled: &str,
    name: &str,
) -> T {
    over.get()
        .and_then(|s| serde_json::from_str(s).ok())
        .unwrap_or_else(|| serde_json::from_str(bundled).unwrap_or_else(|_| panic!("{name} hỏng")))
}

pub fn graph() -> &'static Graph {
    static G: OnceLock<Graph> = OnceLock::new();
    G.get_or_init(|| {
        const BUNDLED: &str = include_str!("../data/poe2_graph.json");
        let mut f: GraphFile = load(&GRAPH_OVERRIDE, BUNDLED, "data/poe2_graph.json");
        // Bản tải về từ trước khi có vị trí node thì không vẽ được bản đồ: dùng bản nhúng.
        if f.nodes.iter().all(|n| n.p.is_none()) {
            f = load(&OnceLock::new(), BUNDLED, "data/poe2_graph.json");
        }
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
    /// Bậc gem (0 = nguồn đặc biệt, không cắt từ gem chưa cắt).
    #[serde(default)]
    pub tier: u32,
    /// Mô tả ngắn của support (tiếng Anh, từ dữ liệu game).
    #[serde(default)]
    pub text: String,
    /// Đường dẫn ảnh trong game, ví dụ "Art/2DArt/SkillIcons/SorceressSpark".
    #[serde(default)]
    pub icon: String,
}

/// Máy chủ ảnh của poe2db (bên thứ ba): ảnh gem/skill, vì GGG không có nguồn công khai cho loại ảnh này.
pub const ICON_HOST: &str = "https://cdn.poe2db.tw/image/";

/// Level nhân vật cần cho gem kỹ năng level 1..=20 (bảng của PoE2, giống dữ liệu PoB).
const GEM_LEVEL_REQ: [u32; 20] = [
    1, 3, 6, 10, 14, 18, 22, 26, 31, 36, 41, 46, 52, 58, 64, 66, 72, 78, 84, 90,
];

/// Level nhân vật ước tính khi bắt đầu nhặt được Uncut Support Gem bậc 1..=5
/// (theo level khu vực trong cốt truyện; chỉ là ước lượng).
const SUPPORT_TIER_LEVEL: [u32; 5] = [1, 10, 25, 45, 60];

impl Gem {
    pub fn has_tag(&self, t: &str) -> bool {
        self.tags.iter().any(|x| x == t)
    }

    /// Địa chỉ ảnh gem (rỗng nếu không có).
    pub fn icon_url(&self) -> String {
        if self.icon.is_empty() {
            String::new()
        } else {
            format!("{ICON_HOST}{}.webp", self.icon)
        }
    }

    /// Level nhân vật sớm nhất có thể dùng gem này (ước lượng).
    pub fn unlock_level(&self) -> u32 {
        if self.tier == 0 {
            return 1;
        }
        let i = self.tier as usize - 1;
        if self.support {
            SUPPORT_TIER_LEVEL[i.min(4)]
        } else {
            GEM_LEVEL_REQ[i.min(19)]
        }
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
        let f: GemFile = load(
            &GEMS_OVERRIDE,
            include_str!("../data/poe2_gems.json"),
            "data/poe2_gems.json",
        );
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
