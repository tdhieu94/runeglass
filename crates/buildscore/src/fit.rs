//! Kết luận một món đồ có hợp build không: so build khi thay món đó vào một ô với build hiện tại.

use crate::{categories, CatKey, Report, RES_CAP};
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

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Fit {
    pub verdict: Verdict,
    /// Điểm build thay đổi (cùng thang với điểm chấm build).
    pub delta: f64,
    /// Phần trăm thay đổi DPS và EHP.
    pub dps_pct: f64,
    pub ehp_pct: f64,
    pub warnings: Vec<Warning>,
}

/// Thay đổi điểm DPS/EHP không chặn ở 0 và 100 (cùng độ dốc với mục chấm điểm),
/// để món đồ vẫn được tính khi build đang xa mốc.
fn log_points(before: f64, after: f64, weight: f64) -> f64 {
    if before <= 0.0 || after <= 0.0 {
        return 0.0;
    }
    weight * 100.0 * (after / before).ln() / 4f64.ln()
}

fn pct(before: f64, after: f64) -> f64 {
    if before > 0.0 {
        ((after / before - 1.0) * 1000.0).round() / 10.0
    } else {
        0.0
    }
}

/// So build sau khi thay món (`after`) với build hiện tại (`base`).
/// `threshold`: điểm tăng tối thiểu để tính là nâng cấp (mặc định 1).
pub fn fit(base: &Report, after: &Report, threshold: f64) -> Fit {
    let bench = crate::bench_at(crate::benchmarks(), base.level.max(1));
    let a = categories(base, &bench);
    let b = categories(after, &bench);
    let mut delta = 0.0;
    for (x, y) in a.iter().zip(&b) {
        match x.key {
            CatKey::Dps => delta += log_points(base.dps, after.dps, x.weight),
            CatKey::Ehp => delta += log_points(base.ehp, after.ehp, x.weight),
            _ => delta += x.weight * (y.score - x.score),
        }
    }
    let delta = (delta * 10.0).round() / 10.0;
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
    let verdict = if delta.abs() < threshold {
        Verdict::Same
    } else if delta >= threshold && warnings.is_empty() {
        Verdict::Upgrade
    } else {
        Verdict::Worse
    };
    Fit {
        verdict,
        delta,
        dps_pct: pct(base.dps, after.dps),
        ehp_pct: pct(base.ehp, after.ehp),
        warnings,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Attributes, MaxHit};

    fn base() -> Report {
        Report {
            level: 70,
            dps: 1000.0,
            ehp: 2000.0,
            fire: 75.0,
            cold: 75.0,
            lightning: 40.0,
            chaos: 0.0,
            max_hit: MaxHit {
                physical: 1000.0,
                fire: 1000.0,
                cold: 1000.0,
                lightning: 1000.0,
                chaos: 1000.0,
            },
            mana_regen: 50.0,
            life_regen: 10.0,
            attributes: Attributes {
                dex: 100.0,
                req_dex: 90.0,
                ..Default::default()
            },
            ..Default::default()
        }
    }

    #[test]
    fn more_damage_far_below_benchmark_still_counts() {
        let mut after = base();
        after.dps = 1100.0;
        let f = fit(&base(), &after, 1.0);
        // 0.25 * 100 * ln(1.1) / ln(4) = 1.72
        assert_eq!(f.delta, 1.7);
        assert_eq!(f.verdict, Verdict::Upgrade);
        assert_eq!(f.dps_pct, 10.0);
    }

    #[test]
    fn tiny_change_is_same() {
        let mut after = base();
        after.ehp = 2020.0;
        assert_eq!(fit(&base(), &after, 1.0).verdict, Verdict::Same);
    }

    #[test]
    fn resist_drop_below_cap_blocks_upgrade() {
        let mut after = base();
        after.dps = 1500.0;
        after.fire = 60.0;
        let f = fit(&base(), &after, 1.0);
        assert!(f.delta > 1.0);
        assert_eq!(f.verdict, Verdict::Worse);
        assert_eq!(
            f.warnings,
            vec![Warning::Resist {
                element: "fire".into(),
                from: 75.0,
                to: 60.0
            }]
        );
    }

    #[test]
    fn filling_missing_resist_is_upgrade() {
        let mut after = base();
        after.lightning = 75.0;
        let f = fit(&base(), &after, 1.0);
        assert_eq!(f.verdict, Verdict::Upgrade);
        assert!(f.warnings.is_empty());
    }

    #[test]
    fn newly_unmet_attribute_is_warned() {
        let mut after = base();
        after.attributes.dex = 80.0;
        after.dps = 2000.0;
        let f = fit(&base(), &after, 1.0);
        assert_eq!(f.verdict, Verdict::Worse);
        assert!(
            matches!(&f.warnings[0], Warning::Attribute { attr, need, .. } if attr == "dex" && *need == 90.0)
        );
    }
}
