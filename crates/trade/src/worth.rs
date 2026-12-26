//! Dòng nào của món đồ đáng tiền, dòng nào là rác, và món đó có đáng tra giá không.
//! Mốc nằm ở `data/line_worth.json`: phần lớn là bậc thứ ba từ trên xuống của affix trong từ điển
//! (`crates/buildgen/data/codex/affixes.json`), chọn cho đồ cuối game. Đây là mốc chọn tay để người mới
//! biết món nào đáng xem tiếp, không phải giá bán đo từ thị trường. Món có hợp build không thì "Hợp build?" trả lời.

use crate::shopping::class_category;
use runeglass_parser::{Game, ModKind, ModLine, ParsedItem, Rarity};
use serde::{Deserialize, Serialize};
use std::sync::OnceLock;

/// Kiểu build cần dòng này. Hai kiểu trên một món thì hiếm người mua cần cả hai.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
enum Style {
    Attack,
    Spell,
    Minion,
}

/// Dòng chủ lực của ô: thiếu nó thì món khó bán dù các dòng khác tốt.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Main {
    /// Giày: tốc độ chạy.
    Speed,
    /// Vũ khí đánh thường: dòng sát thương.
    Damage,
}

#[derive(Debug, Deserialize)]
struct Good {
    /// Loại đồ theo trang trade.
    on: Vec<String>,
    lines: Vec<String>,
    /// Từ mức này trở lên là dòng ngon. Dòng "# to #" tính theo trung bình hai số.
    keep: f64,
    #[serde(default)]
    style: Option<Style>,
    #[serde(default)]
    main: Option<Main>,
    /// Một mình dòng này cũng đủ để nên tra giá.
    #[serde(default)]
    alone: bool,
}

#[derive(Debug, Deserialize)]
struct Junk {
    has: String,
    /// Chỉ là rác khi thấp hơn mức này.
    #[serde(default)]
    below: Option<f64>,
}

#[derive(Debug, Deserialize)]
struct Table {
    good: Vec<Good>,
    junk: Vec<Junk>,
}

fn table() -> &'static Table {
    static TABLE: OnceLock<Table> = OnceLock::new();
    TABLE.get_or_init(|| {
        serde_json::from_str(include_str!("../data/line_worth.json")).expect("data/line_worth.json")
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum Mark {
    Good,
    /// Đúng loại dòng người mua tìm nhưng số còn thấp hơn `keep`.
    Low {
        keep: f64,
    },
    Junk,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Verdict {
    /// Từ ba dòng ngon hợp nhau.
    Keep,
    /// Hai dòng ngon, hoặc một dòng rất được tìm.
    Check,
    Junk,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Worth {
    pub verdict: Verdict,
    /// Số dòng ngon cùng phục vụ một kiểu build.
    pub good: usize,
    /// Độ quan trọng của từng dòng khi tìm giá: 3 là dòng quyết định giá, 0 là dòng bình thường.
    #[serde(skip)]
    pub weights: Vec<u8>,
    /// Cùng thứ tự với `ParsedItem::mods`; None là dòng bình thường hoặc chưa có mốc.
    pub marks: Vec<Option<Mark>>,
    /// Dòng chủ lực đang thiếu.
    pub missing: Option<Main>,
    /// Có dòng ngon của hai kiểu build khác nhau, nên `good` ít hơn số dòng được đánh dấu.
    pub mixed: bool,
    /// Đồ cấp thấp không ra được bậc cao, mà mốc tính cho đồ cuối game.
    pub low_level: bool,
}

/// Dưới item level này thì nhiều dòng chưa ra được tới mốc (Movement Speed 30% cần đúng 65).
const ENDGAME: u32 = 65;

/// Dòng cộng vào giá trị món đồ. Implicit có sẵn trên base, rune và enchant thì ai cũng gắn được.
fn counts(kind: ModKind) -> bool {
    matches!(
        kind,
        ModKind::Explicit | ModKind::Crafted | ModKind::Fractured | ModKind::Desecrated
    )
}

fn value(m: &ModLine) -> f64 {
    m.values.iter().sum::<f64>() / m.values.len().max(1) as f64
}

/// None: món không chấm theo dòng được (unique, đồ trắng, chưa giám định, PoE1, loại đồ chưa có mốc).
pub fn worth(item: &ParsedItem) -> Option<Worth> {
    if item.game != Game::Poe2
        || item.unidentified
        || !matches!(item.rarity, Rarity::Rare | Rarity::Magic)
    {
        return None;
    }
    let category = class_category(&item.item_class)?;
    let rules: Vec<&Good> = table()
        .good
        .iter()
        .filter(|g| g.on.iter().any(|c| c == category))
        .collect();
    if rules.is_empty() {
        return None;
    }
    let mut marks = vec![None; item.mods.len()];
    let mut weights = vec![0; item.mods.len()];
    let mut seen: Vec<&str> = Vec::new();
    let (mut neutral, mut styles) = (0, [0usize; 3]);
    let (mut alone, mut main) = (false, false);
    for (i, m) in item.mods.iter().enumerate() {
        if !counts(m.kind) {
            continue;
        }
        // Hai affix có thể cho cùng một dòng: người mua nhìn tổng, và chỉ đếm một lần.
        let same = |o: &&ModLine| counts(o.kind) && o.template == m.template;
        let total: f64 = item.mods.iter().filter(same).map(value).sum();
        let rule = rules
            .iter()
            .find(|g| g.lines.iter().any(|l| l.eq_ignore_ascii_case(&m.template)));
        let Some(rule) = rule else {
            let text = m.template.to_ascii_lowercase();
            let junk = table().junk.iter().any(|j| {
                text.contains(&j.has.to_ascii_lowercase()) && j.below.is_none_or(|b| total < b)
            });
            marks[i] = junk.then_some(Mark::Junk);
            continue;
        };
        main |= rule.main.is_some();
        if total < rule.keep {
            marks[i] = Some(Mark::Low { keep: rule.keep });
            weights[i] = 1;
            continue;
        }
        marks[i] = Some(Mark::Good);
        weights[i] = if rule.alone || rule.main.is_some() {
            3
        } else {
            2
        };
        if seen.contains(&m.template.as_str()) {
            continue;
        }
        seen.push(&m.template);
        alone |= rule.alone;
        match rule.style {
            Some(s) => styles[s as usize] += 1,
            None => neutral += 1,
        }
    }
    let good = neutral + styles.iter().max().unwrap_or(&0);
    let missing = rules.iter().find_map(|g| g.main).filter(|_| !main);
    let verdict = match good {
        3.. if missing.is_none() => Verdict::Keep,
        2.. => Verdict::Check,
        _ if alone => Verdict::Check,
        _ => Verdict::Junk,
    };
    Some(Worth {
        verdict,
        good,
        weights,
        marks,
        missing,
        mixed: styles.iter().filter(|n| **n > 0).count() > 1,
        low_level: item.item_level.is_some_and(|l| l < ENDGAME),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use runeglass_parser::parse_item;

    fn check(class: &str, rarity: &str, mods: &str) -> Option<Worth> {
        let text = format!(
            "Item Class: {class}\nRarity: {rarity}\nDoom Thing\nSome Base\n--------\nItem Level: 80\n--------\n{mods}\n"
        );
        worth(&parse_item(&text, Game::Poe2).unwrap())
    }

    #[test]
    fn three_good_lines_are_worth_keeping() {
        let w = check(
            "Boots",
            "Rare",
            "30% increased Movement Speed\n+112 to maximum Life\n+38% to Fire Resistance\n+12% to Cold Resistance\n+90 to Stun Threshold\n+60 to maximum Mana",
        )
        .unwrap();
        assert_eq!((w.verdict, w.good), (Verdict::Keep, 3));
        let g = Some(Mark::Good);
        assert_eq!(
            w.marks,
            [
                g,
                g,
                g,
                Some(Mark::Low { keep: 31.0 }),
                Some(Mark::Junk),
                None
            ]
        );
        assert_eq!((w.missing, w.mixed, w.low_level), (None, false, false));
    }

    #[test]
    fn boots_without_speed_are_never_a_sure_keep() {
        let w = check(
            "Boots",
            "Rare",
            "+112 to maximum Life\n+38% to Fire Resistance\n+40% to Cold Resistance",
        )
        .unwrap();
        assert_eq!(
            (w.verdict, w.good, w.missing),
            (Verdict::Check, 3, Some(Main::Speed))
        );
        // Có dòng chủ lực dù thấp thì không báo thiếu.
        let w = check(
            "Boots",
            "Rare",
            "10% increased Movement Speed\n+5 to Strength",
        )
        .unwrap();
        assert_eq!((w.verdict, w.missing), (Verdict::Junk, None));
        assert_eq!(w.marks[1], Some(Mark::Junk));
    }

    #[test]
    fn lines_of_two_playstyles_do_not_add_up() {
        let w = check(
            "Rings",
            "Rare",
            "Adds 2 to 45 Lightning damage to Attacks\n18% increased Cast Speed\n+90 to maximum Life",
        )
        .unwrap();
        assert_eq!((w.verdict, w.good, w.mixed), (Verdict::Check, 2, true));
    }

    #[test]
    fn one_rare_line_is_enough_to_check() {
        for rarity in ["Magic", "Rare"] {
            let w = check("Amulets", rarity, "+3 to Level of all Spell Skills").unwrap();
            assert_eq!((w.verdict, w.good), (Verdict::Check, 1));
        }
    }

    #[test]
    fn same_line_twice_is_summed_and_counted_once() {
        let w = check(
            "Helmets",
            "Rare",
            "+80 to maximum Life\n+45 to maximum Life",
        )
        .unwrap();
        assert_eq!(w.good, 1);
        assert_eq!(w.marks, [Some(Mark::Good), Some(Mark::Good)]);
    }

    #[test]
    fn implicit_and_rune_lines_are_not_judged() {
        let w = check(
            "Rings",
            "Rare",
            "+40% to Fire Resistance (implicit)\n+40% to Cold Resistance (rune)",
        )
        .unwrap();
        assert_eq!((w.good, w.marks), (0, vec![None, None]));
    }

    #[test]
    fn no_verdict_where_there_is_no_rule() {
        assert!(check("Quivers", "Rare", "+30 to Dexterity").is_none());
        assert!(check("Boots", "Unique", "30% increased Movement Speed").is_none());
        assert!(check("Boots", "Rare", "Unidentified").is_none());
    }

    /// Thẻ mà affix trong từ điển dùng để biết ra được trên loại đồ nào.
    fn tags(category: &str) -> Vec<&str> {
        let (group, name) = category.split_once('.').unwrap();
        let base = match name {
            "chest" => "body_armour",
            "buckler" => "shield",
            "onesword" | "twosword" => "sword",
            "oneaxe" | "twoaxe" => "axe",
            "onemace" | "twomace" => "mace",
            n => n,
        };
        let mut out = vec![base];
        match group {
            "armour" => out.extend(["armour", "int_armour", "str_int_armour", "dex_int_armour"]),
            "weapon" => {
                if !matches!(name, "wand" | "staff" | "sceptre") {
                    out.push("weapon");
                }
                match name {
                    "bow" => out.push("ranged"),
                    "crossbow" => out.extend(["ranged", "two_hand_weapon"]),
                    "staff" | "warstaff" | "talisman" => out.push("two_hand_weapon"),
                    n if n.starts_with("two") => out.push("two_hand_weapon"),
                    _ => out.push("one_hand_weapon"),
                }
            }
            _ => {}
        }
        out
    }

    /// "(30-35)" thành "30": mức thấp nhất của bậc.
    fn low_end(line: &str) -> String {
        let mut out = String::new();
        let mut rest = line;
        while let Some((before, after)) = rest.split_once('(') {
            let (range, tail) = after.split_once(')').unwrap();
            out += before;
            out += range.split('-').next().unwrap();
            rest = tail;
        }
        out + rest
    }

    /// Mốc phải là mức thấp nhất của một bậc có thật trên loại đồ đó. Bản game mới đổi số thì test này
    /// báo để sửa `line_worth.json`.
    #[test]
    fn every_threshold_is_a_real_tier() {
        #[derive(Deserialize)]
        struct Affix {
            pool: String,
            lines: Vec<String>,
            on: Vec<String>,
            #[serde(default)]
            except: Vec<String>,
        }
        let affixes: Vec<Affix> =
            serde_json::from_str(include_str!("../../buildgen/data/codex/affixes.json")).unwrap();
        let tiers: Vec<(ModLine, &Affix)> = affixes
            .iter()
            .filter(|a| a.pool == "Item" && a.lines.len() == 1)
            .map(|a| (ModLine::parse(&low_end(&a.lines[0])), a))
            .collect();
        let mut wrong = Vec::new();
        for g in &table().good {
            for (c, l) in
                g.on.iter()
                    .flat_map(|c| g.lines.iter().map(move |l| (c, l)))
            {
                let t = tags(c);
                let any = |list: &[String]| list.iter().any(|x| t.contains(&x.as_str()));
                if !tiers.iter().any(|(m, a)| {
                    m.template.eq_ignore_ascii_case(l)
                        && any(&a.on)
                        && !any(&a.except)
                        && value(m) == g.keep
                }) {
                    wrong.push(format!("{c}: {l} từ {}", g.keep));
                }
            }
        }
        for j in &table().junk {
            if !tiers.iter().any(|(m, _)| {
                m.template
                    .to_ascii_lowercase()
                    .contains(&j.has.to_ascii_lowercase())
            }) && j.has != "Light Radius"
            {
                wrong.push(format!("rác: {}", j.has));
            }
        }
        assert!(
            wrong.is_empty(),
            "không có bậc nào như vậy:\n{}",
            wrong.join("\n")
        );
    }
}
