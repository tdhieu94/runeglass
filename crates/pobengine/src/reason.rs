//! Lý do và mức tin của một câu khuyên. `TRUST` trong runeglass_pob.lua đo và ghi chú, ở đây kết luận mức tin.
use runeglass_buildgen::codex;
use serde::{Deserialize, Serialize};

use crate::advise::Axis;

/// Tin câu khuyên tới đâu.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Trust {
    /// Theo số đo của Path of Building, vẫn đúng trong cả khoảng đã thử.
    Measured,
    /// Dựa vào giả định: ở mức khác của nó, câu này không còn đúng.
    Assumed,
    /// Không đủ căn cứ.
    #[default]
    Unsure,
}

/// Câu khuyên đến từ đâu.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Basis {
    #[default]
    Measured,
    /// Quy tắc của app, vì Path of Building không đo được (flask, charm, skill di chuyển).
    Rule,
    /// Bước đi tới "Build đang theo", trong khi số đo không đạt luật `JUDGE`.
    Guide,
}

/// Một phần của thay đổi và mặt nó làm tăng nhiều nhất. `gain` là log; 0 khi app chỉ nêu dòng chứ không đo riêng từng dòng.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ReasonLine {
    pub text: String,
    #[serde(default)]
    pub on: Option<Axis>,
    #[serde(default)]
    pub gain: f64,
    /// Thiếu phần này thì phạm điều kiện cứng nào (`JUDGE.broken`).
    #[serde(default)]
    pub need: Option<String>,
}

/// Mức của một giả định làm câu khuyên không còn đúng. `other`: ở mức đó app chọn support này.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Flip {
    /// Id trong `assumptions` của tools/knowledge/sources.json.
    pub id: String,
    pub value: f64,
    #[serde(default)]
    pub other: Option<String>,
}

/// Khoảng đã thử của một giả định, và mức app đang dùng.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Tested {
    pub id: String,
    pub low: f64,
    pub high: f64,
    pub chosen: f64,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Reason {
    pub trust: Trust,
    pub basis: Basis,
    pub lines: Vec<ReasonLine>,
    /// Dòng số đo chưa tính: của thứ mới, và của thứ bị thay.
    pub missing: Vec<String>,
    pub lost: Vec<String>,
    /// Giả định câu này dựa vào mà không có khoảng để thử.
    pub rests: Vec<String>,
    pub flips: Vec<Flip>,
}

impl Reason {
    pub(crate) fn rule() -> Self {
        Self {
            basis: Basis::Rule,
            ..Self::default()
        }
    }

    /// Bỏ dòng không đổi sát thương hay sống sót, rồi kết luận mức tin.
    pub(crate) fn settle(&mut self) {
        self.missing.retain(|l| codex::matters(l));
        self.lost.retain(|l| codex::matters(l));
        self.trust = if self.basis != Basis::Measured || !self.lost.is_empty() {
            Trust::Unsure
        } else if !self.flips.is_empty() || !self.rests.is_empty() {
            Trust::Assumed
        } else {
            Trust::Measured
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(json: &str) -> Reason {
        let mut r: Reason = serde_json::from_str(json).unwrap();
        r.settle();
        r
    }

    #[test]
    fn trust_follows_the_notes() {
        let level = |json: &str| read(json).trust;
        assert_eq!(level(r#"{"basis":"measured"}"#), Trust::Measured);
        assert_eq!(level(r#"{"rests":["pack_hits"]}"#), Trust::Assumed);
        assert_eq!(
            level(r#"{"flips":[{"id":"mana_flask","value":0,"other":"Lifetap"}]}"#),
            Trust::Assumed
        );
        assert_eq!(level(r#"{"basis":"rule"}"#), Trust::Unsure);
        assert_eq!(level(r#"{"basis":"guide"}"#), Trust::Unsure);
    }

    #[test]
    fn an_uncounted_line_of_the_old_thing_means_not_enough_ground() {
        let r = read(r#"{"lost":["Deal 20% more Damage while in the mood"]}"#);
        assert_eq!(r.trust, Trust::Unsure);
        // Của thứ mới thì chỉ nói ra: số đo không tính công cho nó.
        let r = read(r#"{"missing":["Deal 20% more Damage while in the mood"]}"#);
        assert_eq!((r.trust, r.missing.len()), (Trust::Measured, 1));
    }
}
