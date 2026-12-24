//! Kết luận một món đồ có hợp build không, từ mức tăng PoB đo theo hướng build và số liệu trước, sau.

use crate::{Report, RES_CAP};
use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Verdict {
    Upgrade,
    Same,
    Worse,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Warning {
    /// Kháng đang đủ 75% mà thay món này thì tụt xuống dưới.
    Resist { element: String, from: f64, to: f64 },
    /// Thay món này thì không đủ thuộc tính để mặc đồ hoặc dùng gem.
    Attribute { attr: String, have: f64, need: f64 },
    /// Thay món này thì dùng quá Spirit.
    Spirit { over: f64 },
}

/// Những thứ hỏng khi thay món (`after`) so với build hiện tại (`base`).
pub fn warnings(base: &Report, after: &Report) -> Vec<Warning> {
    let mut warnings = Vec::new();
    for (element, from, to) in [
        ("fire", base.fire, after.fire),
        ("cold", base.cold, after.cold),
        ("lightning", base.lightning, after.lightning),
    ] {
        if from >= RES_CAP && to < RES_CAP {
            warnings.push(Warning::Resist {
                element: element.into(),
                from,
                to,
            });
        }
    }
    let (ba, aa) = (&base.attributes, &after.attributes);
    for (attr, bh, bn, ah, an) in [
        ("str", ba.str, ba.req_str, aa.str, aa.req_str),
        ("dex", ba.dex, ba.req_dex, aa.dex, aa.req_dex),
        ("int", ba.int, ba.req_int, aa.int, aa.req_int),
    ] {
        if an > ah && bn <= bh {
            warnings.push(Warning::Attribute {
                attr: attr.into(),
                have: ah,
                need: an,
            });
        }
    }
    if after.spirit_unreserved < 0.0 && base.spirit_unreserved >= 0.0 {
        warnings.push(Warning::Spirit {
            over: -after.spirit_unreserved,
        });
    }
    warnings
}

/// `gain`: build tăng bao nhiêu; `min_gain`: ngưỡng đáng đổi. Cả hai do PoB đo cùng cách với cố vấn, đã trừ
/// phần kháng tụt. Thiếu thuộc tính hoặc Spirit thì không mặc được nên không bao giờ là nâng cấp.
pub fn verdict(gain: f64, min_gain: f64, warnings: &[Warning]) -> Verdict {
    let unusable = warnings
        .iter()
        .any(|w| !matches!(w, Warning::Resist { .. }));
    if unusable || gain <= -min_gain {
        Verdict::Worse
    } else if gain >= min_gain {
        Verdict::Upgrade
    } else {
        Verdict::Same
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Attributes;

    fn base() -> Report {
        Report {
            fire: 75.0,
            cold: 75.0,
            lightning: 40.0,
            attributes: Attributes {
                dex: 100.0,
                req_dex: 90.0,
                ..Default::default()
            },
            ..Default::default()
        }
    }

    #[test]
    fn verdict_follows_the_measured_gain() {
        assert_eq!(verdict(0.05, 0.04, &[]), Verdict::Upgrade);
        assert_eq!(verdict(0.03, 0.04, &[]), Verdict::Same);
        assert_eq!(verdict(-0.03, 0.04, &[]), Verdict::Same);
        assert_eq!(verdict(-0.05, 0.04, &[]), Verdict::Worse);
    }

    #[test]
    fn resist_drop_below_cap_is_warned_but_not_decided_twice() {
        let mut after = base();
        after.fire = 60.0;
        after.lightning = 30.0;
        let w = warnings(&base(), &after);
        // Sét vốn đã thiếu nên không nhắc lại.
        assert_eq!(
            w,
            [Warning::Resist {
                element: "fire".into(),
                from: 75.0,
                to: 60.0
            }]
        );
        assert_eq!(verdict(0.5, 0.04, &w), Verdict::Upgrade);
    }

    #[test]
    fn item_that_cannot_be_worn_is_never_an_upgrade() {
        let mut after = base();
        after.attributes.dex = 80.0;
        let w = warnings(&base(), &after);
        assert!(
            matches!(&w[..], [Warning::Attribute { attr, need, .. }] if attr == "dex" && *need == 90.0)
        );
        assert_eq!(verdict(0.5, 0.04, &w), Verdict::Worse);
    }
}
