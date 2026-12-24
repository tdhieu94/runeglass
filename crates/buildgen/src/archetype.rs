//! Danh mục hướng build PoE2 (`data/poe2_archetypes.json`): cách đánh, cơ chế sát thương, phòng thủ, dồn chỉ số.
//! Mỗi hướng ghi cách nhận ra nó trong build (`rule`, chấm bằng PoB ở `AIM.archetypes`), nên ưu tiên gì, tránh gì.
//! Bản đọc được: `docs/BUILD_ARCHETYPES.md`, tạo bằng `tools/archetypes_doc.py`.

use serde::{Deserialize, Serialize};
use std::sync::OnceLock;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Text {
    pub name: String,
    pub want: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub avoid: Option<String>,
}

/// Cách nhận ra: chỉ cần một dấu hiệu chắc chắn, hoặc đủ `min` điểm từ node, support, vũ khí.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Rule {
    /// Skill chính có đủ mọi tag của một nhóm.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<Vec<String>>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub weapon: Vec<String>,
    /// Chữ trong chỉ số của node passive.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub nodes: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub keystones: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub supports: Vec<String>,
    /// Gem bất kỳ đang bật.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub gems: Vec<String>,
    /// Ailment chiếm từ 20% DPS.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub share: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub style: Option<String>,
    /// Chỉ số thứ nhất gấp ít nhất bao nhiêu lần chỉ số thứ hai.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ratio: Option<(String, String, f64)>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub floor: Option<(String, f64)>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Archetype {
    pub id: String,
    /// delivery, mechanic, defence, stacking.
    pub group: String,
    pub rule: Rule,
    pub vi: Text,
    pub en: Text,
    /// Node có các chữ này thì cố vấn không đề nghị bỏ.
    #[serde(default)]
    pub keep: Vec<String>,
    /// "part": PoB tính được một phần; "none": PoB chưa tính.
    #[serde(default)]
    pub pob: Option<String>,
    /// Skill tiêu biểu.
    #[serde(default)]
    pub skills: Vec<String>,
}

#[derive(Deserialize)]
struct File {
    archetypes: Vec<Archetype>,
}

pub fn all() -> &'static [Archetype] {
    static A: OnceLock<Vec<Archetype>> = OnceLock::new();
    A.get_or_init(|| {
        serde_json::from_str::<File>(include_str!("../data/poe2_archetypes.json"))
            .expect("data/poe2_archetypes.json")
            .archetypes
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::{gems, graph, NodeKind};

    /// Danh mục phải khớp dữ liệu game đang dùng: patch đổi tên thì test này báo.
    #[test]
    fn catalog_matches_game_data() {
        let ids: std::collections::HashSet<_> = all().iter().map(|a| &a.id).collect();
        assert_eq!(ids.len(), all().len());
        for a in all() {
            for w in a.rule.nodes.iter().chain(&a.keep) {
                assert!(
                    graph()
                        .nodes
                        .iter()
                        .any(|n| n.stats.iter().any(|s| s.contains(w))),
                    "{}: không node nào có chữ {w}",
                    a.id
                );
            }
            for k in &a.rule.keystones {
                assert!(
                    graph()
                        .nodes
                        .iter()
                        .any(|n| n.kind == NodeKind::Keystone && n.name == *k),
                    "{}: không có keystone {k}",
                    a.id
                );
            }
            for w in &a.rule.supports {
                assert!(
                    gems().list.iter().any(|g| g.support && g.name.contains(w)),
                    "{}: không có support {w}",
                    a.id
                );
            }
            for s in &a.skills {
                assert!(
                    gems().list.iter().any(|g| !g.support && g.name == *s),
                    "{}: không có skill {s}",
                    a.id
                );
            }
            for t in a.rule.tags.iter().flatten() {
                assert!(
                    gems().list.iter().any(|g| g.tags.contains(t)),
                    "{}: không có tag {t}",
                    a.id
                );
            }
        }
    }
}
