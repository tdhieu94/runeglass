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
    /// Điều kiện và mặt trái của `other` mà số đo chưa tính.
    #[serde(default)]
    pub limits: Vec<String>,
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
    /// Dòng của thứ mới mà số đo chưa tính và là mặt trái, kể cả giới hạn khi dùng (tách khỏi `missing`).
    pub drawbacks: Vec<String>,
    /// Giả định câu này dựa vào mà không có khoảng để thử.
    pub rests: Vec<String>,
    pub flips: Vec<Flip>,
    /// Trạng thái của quái ("Ignited"...) mà thay đổi này cần: ô đó đang tích sẵn trong PoB, còn build không chắc tự gây ra được.
    pub ticked: Vec<String>,
}

impl Reason {
    pub(crate) fn rule() -> Self {
        Self {
            basis: Basis::Rule,
            ..Self::default()
        }
    }

    /// Tách mặt trái ra, bỏ dòng còn lại không đổi sát thương hay sống sót, rồi kết luận mức tin.
    /// `shown`: dòng chưa tính mà thẻ của câu khuyên đã hiện sẵn, nên chỉ lấy thêm mặt trái ở đó.
    pub(crate) fn settle(&mut self, shown: &[String]) {
        let (drawbacks, missing) = std::mem::take(&mut self.missing)
            .into_iter()
            .partition(|l| codex::drawback(l));
        self.drawbacks = drawbacks;
        self.missing = missing;
        for l in shown.iter().filter(|l| codex::drawback(l)) {
            if !self.drawbacks.contains(l) {
                self.drawbacks.push(l.clone());
            }
        }
        self.missing.retain(|l| codex::matters(l));
        self.lost.retain(|l| codex::matters(l));
        for f in &mut self.flips {
            f.limits.retain(|l| codex::drawback(l));
        }
        // Dòng chưa ai đọc được thì không biết nó có lợi hay có hại.
        let unread = self.missing.iter().chain(shown).any(|l| codex::unread(l));
        self.trust = if self.basis != Basis::Measured
            || !self.lost.is_empty()
            || !self.drawbacks.is_empty()
            || unread
        {
            Trust::Unsure
        } else if !self.flips.is_empty() || !self.rests.is_empty() || !self.ticked.is_empty() {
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
        r.settle(&[]);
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
        assert_eq!(level(r#"{"ticked":["Ignited"]}"#), Trust::Assumed);
        assert_eq!(level(r#"{"basis":"rule"}"#), Trust::Unsure);
        assert_eq!(level(r#"{"basis":"guide"}"#), Trust::Unsure);
    }

    #[test]
    fn an_uncounted_line_of_the_old_thing_means_not_enough_ground() {
        let r = read(r#"{"lost":["Deal 20% more Damage while in the mood"]}"#);
        assert_eq!(r.trust, Trust::Unsure);
    }

    /// Dòng chưa tính của thứ mới: có lợi thì chỉ nói ra, vì số đo không tính công cho nó; mặt trái và giới hạn khi dùng thì số đo cao hơn
    /// thực tế, nên không đủ căn cứ.
    #[test]
    fn uncounted_lines_of_the_new_thing_are_told_apart() {
        let new = |line: &str| {
            let r = read(&serde_json::json!({ "missing": [line] }).to_string());
            (r.trust, r.missing.len(), r.drawbacks.len())
        };
        assert_eq!(
            new("Deal 20% more Damage while in the mood"),
            (Trust::Measured, 1, 0)
        );
        assert_eq!(
            new("Supported Skills deal 20% less Damage"),
            (Trust::Unsure, 0, 1)
        );
        // Hit and Run.
        assert_eq!(
            new("Supported Skills become usable after you have moved 10 metres\nSupported Skills become unusable again after use"),
            (Trust::Unsure, 0, 1)
        );
        // Không ai đọc được thì cũng không chắc là có lợi.
        assert_eq!(new("Zzyzx qwv"), (Trust::Unsure, 1, 0));
        // Thông số riêng thì không cần nói.
        assert_eq!(new("Teleports 4.9 metres"), (Trust::Measured, 0, 0));
    }

    #[test]
    fn lines_the_card_already_shows_still_count() {
        let mut r = Reason::default();
        let shown = [
            "Cannot use Life Flasks",
            "Damage of Enemies Hitting you is Unlucky",
        ];
        r.settle(&shown.map(str::to_owned));
        assert_eq!(
            (r.trust, r.drawbacks, r.missing.len()),
            (Trust::Unsure, vec![shown[0].to_owned()], 0)
        );
    }

    #[test]
    fn the_other_pick_keeps_only_its_limits() {
        let r = read(
            r#"{"flips":[{"id":"fight_length","value":45,"other":"Hit and Run","limits":["Supported Skills become usable after you have moved 10 metres","Deal 20% more Damage while in the mood"]}]}"#,
        );
        assert_eq!((r.trust, r.flips[0].limits.len()), (Trust::Assumed, 1));
    }
}
