//! "Pseudo stat": gộp nhiều mod thành một tổng để tìm kiếm dễ hơn,
//! ví dụ tổng kháng nguyên tố. Trade site của GGG có cùng khái niệm.

use crate::{ModLine, ParsedItem};
use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct PseudoStat {
    /// Khoá ổn định, khớp tên pseudo trên trade site (ví dụ `pseudo_total_elemental_resistance`).
    pub id: &'static str,
    pub label: &'static str,
    pub value: f64,
}

fn single(m: &ModLine, template: &str) -> Option<f64> {
    (m.template == template)
        .then(|| m.values.first().copied())
        .flatten()
}

pub fn pseudo_stats(item: &ParsedItem) -> Vec<PseudoStat> {
    let mut fire = 0.0;
    let mut cold = 0.0;
    let mut lightning = 0.0;
    let mut chaos = 0.0;
    let mut life = 0.0;
    for m in &item.mods {
        fire += single(m, "+#% to Fire Resistance").unwrap_or(0.0);
        cold += single(m, "+#% to Cold Resistance").unwrap_or(0.0);
        lightning += single(m, "+#% to Lightning Resistance").unwrap_or(0.0);
        chaos += single(m, "+#% to Chaos Resistance").unwrap_or(0.0);
        life += single(m, "+# to maximum Life").unwrap_or(0.0);
        if let Some(v) = single(m, "+#% to all Elemental Resistances") {
            fire += v;
            cold += v;
            lightning += v;
        }
        if let Some(v) = single(m, "+#% to Fire and Cold Resistances") {
            fire += v;
            cold += v;
        }
        if let Some(v) = single(m, "+#% to Fire and Lightning Resistances") {
            fire += v;
            lightning += v;
        }
        if let Some(v) = single(m, "+#% to Cold and Lightning Resistances") {
            cold += v;
            lightning += v;
        }
    }
    let elemental = fire + cold + lightning;
    let mut out = Vec::new();
    if elemental > 0.0 {
        out.push(PseudoStat {
            id: "pseudo_total_elemental_resistance",
            label: "+#% total Elemental Resistance",
            value: elemental,
        });
    }
    if elemental + chaos > 0.0 && chaos > 0.0 {
        out.push(PseudoStat {
            id: "pseudo_total_resistance",
            label: "+#% total Resistance",
            value: elemental + chaos,
        });
    }
    if life > 0.0 {
        out.push(PseudoStat {
            id: "pseudo_total_life",
            label: "+# total maximum Life",
            value: life,
        });
    }
    out
}
