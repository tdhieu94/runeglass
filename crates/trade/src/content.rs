//! Content endgame của PoE2 và cách kiếm tiền từ chúng: cách chơi, vốn, món bán được, chìa khoá boss.
//! Nội dung viết tay trong `data/poe2_content.json`, sửa theo bản vá (xem docs/CONTENT_GUIDE.md).
//! Giá không nằm trong file: app ghép giá đang có vào lúc mở. Riêng món không bán trên Currency
//! Exchange (unique, Tablet) có `seen`, giá ghi lại ngày `checked`, chỉ dùng khi không có nguồn nào khác.

use crate::ninja::PriceTable;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

const BUNDLED: &str = include_str!("../data/poe2_content.json");
/// Cả giờ đổi chưa tới từng này divine thì giá dễ lệch xa, app ghi "ít giao dịch".
const THIN: f64 = 1.0;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Text {
    pub vi: String,
    pub en: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Item {
    pub name: String,
    /// Số món cần (chìa khoá boss).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub qty: Option<u32>,
    /// Dùng được khoảng mấy lượt (Tablet).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub uses: Option<u32>,
    /// Divine một món vào ngày `checked`, cho món không có trên Currency Exchange.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seen: Option<f64>,
    /// Giải hiếm, đừng tính vào thu nhập đều.
    #[serde(default)]
    pub rare: bool,
    /// Không có cũng chơi được, nên không tính vào vốn.
    #[serde(default)]
    pub optional: bool,
}

/// Thu nhập một trang hướng dẫn ước tính.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Hourly {
    pub way: Text,
    pub div: f64,
    pub cost: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Group {
    Map,
    League,
    Trial,
    Boss,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Level {
    Easy,
    Medium,
    Hard,
}

/// Chuẩn bị phần nào.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Atlas,
    Master,
    Tablet,
    Waystone,
    Hero,
}

/// Lời khuyên dựa vào đâu; app luôn ghi ra.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Basis {
    /// Dữ liệu game hoặc patch note.
    Game,
    /// Trang hướng dẫn, có `sources`.
    Guide,
    /// AI chọn theo mô tả trong game, chưa có hướng dẫn xác nhận.
    Guess,
    /// Chưa tìm được nguồn.
    None,
}

/// Một node trên cây Atlas; tác dụng ở `Atlas::nodes`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NodeRef {
    pub name: String,
    /// Lựa chọn nên lấy, với node có nhiều lựa chọn.
    #[serde(default)]
    pub pick: Option<Text>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Link {
    pub name: String,
    pub url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Setup {
    pub kind: Kind,
    pub basis: Basis,
    pub text: Text,
    /// Theo thứ tự nên lấy.
    #[serde(default)]
    pub nodes: Vec<NodeRef>,
    #[serde(default)]
    pub sources: Vec<Link>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Node {
    pub effect: Text,
    /// Phải làm gì trước mới mở được.
    #[serde(default)]
    pub needs: Option<Text>,
}

/// Thứ có tên trong game kèm tác dụng: lựa chọn của Master, unique Tablet.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Named {
    pub name: String,
    pub effect: Text,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Master {
    pub name: String,
    pub unlock: Text,
    pub steps: Text,
    pub good: Text,
    pub options: Vec<Named>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LeagueTree {
    pub name: Text,
    #[serde(rename = "where")]
    pub place: Text,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TabletLine {
    pub want: Text,
    /// Nguyên văn trong game.
    pub line: String,
}

/// Phần chuẩn bị chung: cây Atlas, Atlas Master, Tablet, Waystone.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Atlas {
    pub tree: Vec<Text>,
    pub path: Vec<NodeRef>,
    pub leagues: Vec<LeagueTree>,
    pub master_rules: Vec<Text>,
    pub masters: Vec<Master>,
    pub tablet_rules: Vec<Text>,
    pub tablet_lines: Vec<TabletLine>,
    pub unique_tablets: Vec<Named>,
    pub waystone: Vec<Text>,
    pub sources: Vec<Link>,
    pub nodes: BTreeMap<String, Node>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Content {
    pub id: String,
    pub group: Group,
    pub level: Level,
    pub name: Text,
    pub start: Text,
    pub steps: Vec<Text>,
    pub cost: Vec<Item>,
    /// Thứ phải có mà app không tra được giá.
    #[serde(default, rename = "costNote")]
    pub cost_note: Option<Text>,
    /// Món bán đại diện đứng đầu.
    pub sells: Vec<Item>,
    pub setup: Vec<Setup>,
    #[serde(default)]
    pub tip: Option<Text>,
    #[serde(default)]
    pub risk: Option<Text>,
    #[serde(default)]
    pub hourly: Vec<Hourly>,
    #[serde(default)]
    pub url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Boss {
    pub name: String,
    pub keys: Vec<Item>,
    pub from: Text,
    pub drops: Vec<Item>,
    #[serde(default)]
    pub hourly: Vec<Hourly>,
    #[serde(default)]
    pub url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Step {
    pub title: Text,
    pub text: Text,
    /// id các content nên chơi ở bước này.
    pub contents: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Source {
    pub name: String,
    pub url: String,
    pub date: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ContentGuide {
    /// Bản vá mới nhất đã đối chiếu.
    pub version: String,
    /// Ngày đối chiếu, cũng là ngày của các giá `seen`.
    pub checked: String,
    pub hourly_from: Source,
    pub route: Vec<Step>,
    pub basics: Vec<Text>,
    pub selling: Vec<Text>,
    pub easy_to_miss: Vec<Item>,
    pub atlas: Atlas,
    pub contents: Vec<Content>,
    pub bosses: Vec<Boss>,
}

/// Giá một món, theo divine.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ContentPrice {
    pub value: f64,
    /// Ít người đổi trong giờ này nên giá dễ lệch.
    pub thin: bool,
}

impl ContentGuide {
    /// Bản tải về, hoặc bản nhúng khi bản tải về hỏng, khác định dạng hay cũ hơn (app vừa cập nhật).
    pub fn load(downloaded: Option<&str>) -> Self {
        let bundled: Self = serde_json::from_str(BUNDLED).expect("poe2_content.json hỏng");
        downloaded
            .and_then(|s| serde_json::from_str::<Self>(s).ok())
            .filter(|d| d.checked >= bundled.checked)
            .unwrap_or(bundled)
    }

    fn items(&self) -> impl Iterator<Item = &Item> {
        let contents = self
            .contents
            .iter()
            .flat_map(|c| c.cost.iter().chain(&c.sells));
        let bosses = self
            .bosses
            .iter()
            .flat_map(|b| b.keys.iter().chain(&b.drops));
        contents.chain(bosses).chain(&self.easy_to_miss)
    }

    /// Giá của mọi món được nhắc tới, lấy từ bảng đầu tiên có món đó. Bảng phải tính theo divine.
    pub fn prices(&self, tables: &[&PriceTable]) -> BTreeMap<String, ContentPrice> {
        let tablets = self.atlas.unique_tablets.iter().map(|t| &t.name);
        self.items()
            .map(|i| &i.name)
            .chain(tablets)
            .filter_map(|name| {
                let p = tables
                    .iter()
                    .filter(|t| t.primary == "divine")
                    .find_map(|t| t.named(name))?;
                let price = ContentPrice {
                    value: p.value,
                    thin: p.source == crate::exchange::SOURCE && p.confidence < THIN,
                };
                Some((name.clone(), price))
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::PriceEntry;
    use runeglass_parser::Game;

    fn table(source: &str, rows: &[(&str, f64, f64)]) -> PriceTable {
        let mut t = PriceTable::empty("Foo");
        t.primary = "divine".into();
        t.source = source.into();
        t.entries = rows
            .iter()
            .map(|(name, value, confidence)| PriceEntry {
                name: name.to_string(),
                base_type: None,
                variant: None,
                category: String::new(),
                value: *value,
                confidence: *confidence,
            })
            .collect();
        t
    }

    #[test]
    fn every_reference_exists() {
        let g = ContentGuide::load(None);
        let ids: Vec<&str> = g.contents.iter().map(|c| c.id.as_str()).collect();
        for (i, id) in ids.iter().enumerate() {
            assert!(!ids[..i].contains(id), "trùng id {id}");
        }
        assert!(
            g.contents.is_sorted_by_key(|c| c.level),
            "xếp từ dễ đến khó"
        );
        for id in g.route.iter().flat_map(|s| &s.contents) {
            assert!(ids.contains(&id.as_str()), "lộ trình nhắc {id}");
        }
        for c in &g.contents {
            assert!(!c.steps.is_empty(), "{} thiếu cách chơi", c.id);
            assert!(!c.setup.is_empty(), "{} thiếu phần chuẩn bị", c.id);
            assert!(c.setup.is_sorted_by_key(|s| s.kind), "{}", c.id);
            for s in &c.setup {
                // Lời khuyên lấy từ hướng dẫn phải có link để người chơi kiểm lại.
                assert!(
                    s.basis != Basis::Guide || !s.sources.is_empty(),
                    "{}: {}",
                    c.id,
                    s.text.vi
                );
            }
        }
        let setups = g.contents.iter().flat_map(|c| &c.setup);
        for n in setups.flat_map(|s| &s.nodes).chain(&g.atlas.path) {
            assert!(g.atlas.nodes.contains_key(&n.name), "node {}", n.name);
        }
    }

    /// Workflow Data pack bỏ qua test này để bản vá đổi tên món không chặn dữ liệu mới; summary.py ghi
    /// tên bị thiếu vào PR.
    #[test]
    fn names_match_the_exchange() {
        for i in ContentGuide::load(None).items() {
            let known = crate::exchange::has_name(Game::Poe2, &i.name);
            // Có `seen` là món bán ngoài Currency Exchange; không có thì phải tra được giá.
            assert_eq!(known, i.seen.is_none(), "{}", i.name);
        }
    }

    #[test]
    fn first_table_with_the_item_wins() {
        let g = ContentGuide::load(None);
        let ggg = table(
            "ggg",
            &[("Omen of Light", 14.0, 900.0), ("Bat Idol", 4.0, 0.5)],
        );
        let ninja = table(
            "poe.ninja",
            &[("Omen of Light", 9.0, 9.0), ("Abyss Tablet", 0.2, 0.5)],
        );
        let p = g.prices(&[&ggg, &ninja]);
        assert_eq!(p["Omen of Light"].value, 14.0);
        assert!(p["Bat Idol"].thin && !p["Omen of Light"].thin && !p["Abyss Tablet"].thin);
        assert!(!p.contains_key("Simulacrum"));
    }

    #[test]
    fn broken_or_old_download_falls_back() {
        let bundled = ContentGuide::load(None);
        assert_eq!(ContentGuide::load(Some("{}")).checked, bundled.checked);
        let dated = |d: &str| BUNDLED.replace(&bundled.checked, d);
        let get = |d: &str| ContentGuide::load(Some(&dated(d))).checked;
        assert_eq!(get("2020-01-01"), bundled.checked);
        assert_eq!(get("2099-01-01"), "2099-01-01");
    }
}
