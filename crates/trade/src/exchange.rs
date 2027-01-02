//! Tỷ giá từ API Currency Exchange chính thức của GGG (công khai, không cần đăng nhập).
//!
//! Mỗi giờ GGG công bố một bản tổng hợp giao dịch của mọi league. Giá một món = tổng số
//! Divine/Exalted/Chaos đã trả chia cho tổng số món đã đổi trong giờ đó.

use crate::ninja::{PriceEntry, PriceTable};
use runeglass_parser::Game;
use serde::Deserialize;
use std::collections::HashMap;
use std::sync::OnceLock;

pub const SOURCE: &str = "ggg";
const HOUR: u64 = 3600;
const PREFIX: &str = "Metadata/Items/";
const DIVINE: &str = "Metadata/Items/Currency/CurrencyModValues";
const CHAOS: &str = "Metadata/Items/Currency/CurrencyRerollRare";
const EXALTED: &str = "Metadata/Items/Currency/CurrencyAddModToRare";

#[derive(Deserialize)]
struct Names {
    groups: HashMap<String, HashMap<String, String>>,
}

static OVERRIDE: OnceLock<HashMap<Game, String>> = OnceLock::new();

/// Bảng tên mới hơn (tải lúc chạy); gọi trước lần dùng đầu tiên.
pub fn set_names_override(json: HashMap<Game, String>) {
    let _ = OVERRIDE.set(json);
}

/// id bỏ tiền tố -> (nhóm, tên).
fn names(game: Game) -> &'static HashMap<String, (String, String)> {
    static POE1: OnceLock<HashMap<String, (String, String)>> = OnceLock::new();
    static POE2: OnceLock<HashMap<String, (String, String)>> = OnceLock::new();
    let (cell, bundled) = match game {
        Game::Poe1 => (&POE1, include_str!("../data/poe1_exchange.json")),
        Game::Poe2 => (&POE2, include_str!("../data/poe2_exchange.json")),
    };
    cell.get_or_init(|| {
        let pack: Names = OVERRIDE
            .get()
            .and_then(|m| serde_json::from_str(m.get(&game)?).ok())
            .unwrap_or_else(|| serde_json::from_str(bundled).expect("bảng tên exchange hỏng"));
        pack.groups
            .into_iter()
            .flat_map(|(g, items)| {
                items
                    .into_iter()
                    .map(move |(id, name)| (id, (g.clone(), name)))
            })
            .collect()
    })
}

/// Món này có bán trên Currency Exchange không.
pub fn has_name(game: Game, name: &str) -> bool {
    names(game).values().any(|(_, n)| n == name)
}

/// Giờ (Unix, tròn giờ) của bản tổng hợp gần nhất có thể đã công bố.
pub fn latest_hour(now: u64) -> u64 {
    (now / HOUR).saturating_sub(1) * HOUR
}

pub fn url(game: Game, hour: u64) -> String {
    let realm = match game {
        Game::Poe1 => "",
        Game::Poe2 => "/poe2",
    };
    format!("https://web.poecdn.com/api/currency-exchange{realm}/{hour}")
}

#[derive(Deserialize)]
struct Digest {
    next_change_id: u64,
    #[serde(default)]
    markets: Vec<Market>,
}

#[derive(Deserialize)]
struct Market {
    league: String,
    market_pair: Vec<String>,
    #[serde(default)]
    volume_traded: HashMap<String, f64>,
}

/// "Covens of Umbra" khớp "Covens": API đôi khi ghi tên league ngắn hơn trang trade.
fn same_league(wanted: &str, api: &str) -> bool {
    let (w, a) = (wanted.to_lowercase(), api.to_lowercase());
    w == a || (!a.is_empty() && w.starts_with(&format!("{a} ")))
}

/// Giờ dạng "2026-12-23T09:00:00Z".
fn iso(secs: u64) -> String {
    let days = (secs / 86400) as i64;
    let z = days + 719468;
    let era = z.div_euclid(146097);
    let doe = z.rem_euclid(146097);
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    let s = secs % 86400;
    format!(
        "{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z",
        s / 3600,
        s / 60 % 60,
        s % 60
    )
}

/// Bảng giá của `league` từ bản tổng hợp giờ `hour`. None: giờ này chưa công bố, hoặc league
/// không có giao dịch (ví dụ SSF, private league).
pub fn table(
    game: Game,
    league: &str,
    hour: u64,
    json: &str,
) -> Result<Option<PriceTable>, serde_json::Error> {
    let d: Digest = serde_json::from_str(json)?;
    if d.next_change_id <= hour {
        return Ok(None);
    }
    let exact = d.markets.iter().any(|m| m.league == league);
    // (a, b) với lượng đã đổi của từng bên, trong league đang xem.
    let trades: Vec<(&str, f64, &str, f64)> = d
        .markets
        .iter()
        .filter(|m| {
            if exact {
                m.league == league
            } else {
                same_league(league, &m.league)
            }
        })
        .filter_map(|m| {
            let [a, b] = m.market_pair.as_slice() else {
                return None;
            };
            let vol = |id: &String| m.volume_traded.get(id).copied().filter(|v| *v > 0.0);
            Some((a.as_str(), vol(a)?, b.as_str(), vol(b)?))
        })
        .collect();

    let (primary, primary_name, others) = match game {
        Game::Poe1 => (CHAOS, "chaos", [(DIVINE, "divine"), (EXALTED, "exalted")]),
        Game::Poe2 => (DIVINE, "divine", [(EXALTED, "exalted"), (CHAOS, "chaos")]),
    };
    // Giá của các đồng dùng để trả, tính theo đồng chính.
    let mut units = HashMap::from([(primary, 1.0)]);
    let mut rates = HashMap::new();
    for (id, name) in others {
        let v = trades.iter().find_map(|&(a, va, b, vb)| {
            if (a, b) == (id, primary) {
                Some(vb / va)
            } else if (b, a) == (id, primary) {
                Some(va / vb)
            } else {
                None
            }
        });
        if let Some(v) = v {
            units.insert(id, v);
            rates.insert(name.to_string(), 1.0 / v);
        }
    }
    // id -> (tổng đã trả quy ra đồng chính, tổng số món).
    let mut sums: HashMap<&str, (f64, f64)> = HashMap::new();
    for &(a, va, b, vb) in &trades {
        for (item, n, unit, paid) in [(a, va, b, vb), (b, vb, a, va)] {
            if let Some(u) = units.get(unit).filter(|_| !units.contains_key(item)) {
                let s = sums.entry(item).or_default();
                s.0 += paid * u;
                s.1 += n;
            }
        }
    }
    for (id, v) in units.iter().filter(|(id, _)| **id != primary) {
        let n: f64 = trades
            .iter()
            .map(|&(a, va, b, vb)| {
                if a == *id {
                    va
                } else if b == *id {
                    vb
                } else {
                    0.0
                }
            })
            .sum();
        sums.insert(id, (n * v, n));
    }
    let names = names(game);
    let entries: Vec<PriceEntry> = sums
        .into_iter()
        .filter_map(|(id, (paid, n))| {
            let (group, name) = names.get(id.strip_prefix(PREFIX)?)?;
            Some(PriceEntry {
                name: name.clone(),
                base_type: None,
                variant: None,
                category: group.clone(),
                value: paid / n,
                confidence: paid,
            })
        })
        .collect();
    if entries.is_empty() {
        return Ok(None);
    }
    Ok(Some(PriceTable {
        league: league.to_string(),
        primary: primary_name.into(),
        secondary: Some(others[0].1.to_string()).filter(|s| rates.contains_key(s)),
        rates,
        updated_at: iso(hour + HOUR),
        source: SOURCE.into(),
        entries,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    const H: u64 = 1_798_016_400;

    fn digest(next: u64) -> String {
        let m = |league: &str, a: &str, va: u32, b: &str, vb: u32| {
            serde_json::json!({
                "league": league, "market_id": format!("{a}|{b}"), "market_pair": [a, b],
                "volume_traded": {a: va, b: vb}
            })
        };
        let vaal = "Metadata/Items/Currency/CurrencyCorrupt";
        serde_json::json!({"next_change_id": next, "markets": [
            m("Standard", EXALTED, 3000, DIVINE, 10),
            m("Foo", CHAOS, 200, DIVINE, 10),
            m("Foo", EXALTED, 1000, DIVINE, 10),
            m("Foo", EXALTED, 100, vaal, 50),
            m("Foo", vaal, 50, DIVINE, 1),
            m("Foo", "Metadata/Items/Currency/KhongCo", 5, DIVINE, 1),
            m("Foo", vaal, 0, CHAOS, 0),
        ]})
        .to_string()
    }

    #[test]
    fn volume_weighted_prices() {
        let t = table(Game::Poe2, "Foo", H, &digest(H + HOUR))
            .unwrap()
            .unwrap();
        assert_eq!((t.primary.as_str(), t.source.as_str()), ("divine", "ggg"));
        assert!((t.rates["exalted"] - 100.0).abs() < 1e-9);
        assert!((t.rates["chaos"] - 20.0).abs() < 1e-9);
        let get = |n: &str| t.entries.iter().find(|e| e.name == n).unwrap();
        // 100 exalted (1 divine) cho 50 cái và 1 divine cho 50 cái: 0.02 divine một cái.
        assert!((get("Vaal Orb").value - 0.02).abs() < 1e-9);
        assert!((get("Exalted Orb").value - 0.01).abs() < 1e-9);
        assert_eq!(t.entries.len(), 3);
        let board = t.currency_board(40);
        assert!(board.rows.iter().any(|r| r.name == "Divine Orb"));
        assert_eq!(board.source, "ggg");
    }

    #[test]
    fn unpublished_hour_and_unknown_league() {
        assert!(table(Game::Poe2, "Foo", H, &digest(H)).unwrap().is_none());
        assert!(table(Game::Poe2, "SSF Foo", H, &digest(H + HOUR))
            .unwrap()
            .is_none());
        assert!(table(Game::Poe2, "Foo of Bar", H, &digest(H + HOUR))
            .unwrap()
            .is_some());
        assert!(table(Game::Poe2, "Foo", H, "x").is_err());
    }

    #[test]
    fn urls_and_time() {
        assert_eq!(latest_hour(H + 10), H - HOUR);
        assert!(url(Game::Poe2, H).ends_with("/currency-exchange/poe2/1798016400"));
        assert!(url(Game::Poe1, H).ends_with("/currency-exchange/1798016400"));
        assert_eq!(iso(951_782_400), "2000-02-29T00:00:00Z");
        assert_eq!(iso(H), "2026-12-23T09:00:00Z");
    }

    #[test]
    fn bundled_names() {
        for g in [Game::Poe1, Game::Poe2] {
            for id in [DIVINE, CHAOS, EXALTED] {
                assert_eq!(names(g)[&id[PREFIX.len()..]].0, "Currency");
            }
        }
    }
}
