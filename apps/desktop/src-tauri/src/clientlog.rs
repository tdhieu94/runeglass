//! Đọc log `Client.txt` của game (tuỳ chọn, mặc định TẮT) để báo whisper mua bán.
//!
//! - Chỉ đọc file log mà game tự ghi ra; không đọc bộ nhớ, không sửa file game.
//! - Chỉ HIỂN THỊ thông tin (danh sách trong cửa sổ chính + thông báo Windows).
//!   Không gửi phím, không gõ chat, không kích hoạt bất kỳ hành động nào trong game.
//! - Chỉ đọc phần log mới ghi thêm từ lúc bật, không quét lại lịch sử cũ.

use runeglass_parser::Game;
use serde::Serialize;
use std::collections::{BTreeMap, HashSet};
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};

/// Mỗi lần đọc tối đa từng này byte mới; nếu log tăng nhanh hơn thì bỏ phần cũ.
const MAX_CHUNK: u64 = 1 << 20;

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Whisper {
    pub game: Game,
    /// Thời điểm theo log, dạng "2026/12/15 22:10:01".
    pub time: String,
    /// true = người khác nhắn cho mình (@From), false = mình nhắn đi (@To).
    pub incoming: bool,
    pub player: String,
    pub message: String,
    pub trade: Option<TradeRequest>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct TradeRequest {
    pub item: String,
    /// Ví dụ "150 chaos" hoặc "5 divine"; None nếu người mua không ghi giá.
    pub price: Option<String>,
    pub league: String,
    pub stash_tab: Option<String>,
    pub left: Option<u32>,
    pub top: Option<u32>,
}

/// Phân tích một dòng Client.txt; trả về Some nếu là whisper.
pub fn parse_line(game: Game, line: &str) -> Option<Whisper> {
    let line = line.trim_end_matches(['\r', '\n']);
    // "2026/12/15 22:10:01 123456 cff945b9 [INFO Client 1234] @From Tên: nội dung"
    let time = line.get(..19)?.to_string();
    let rest = &line[line.find("] ")? + 2..];
    let (incoming, rest) = match rest.strip_prefix("@From ") {
        Some(r) => (true, r),
        None => (false, rest.strip_prefix("@To ")?),
    };
    let (who, message) = rest.split_once(": ")?;
    // Bỏ tag guild "<GUILD> " nếu có.
    let player = match who.strip_prefix('<').and_then(|w| w.split_once("> ")) {
        Some((_, name)) => name,
        None => who,
    }
    .trim()
    .to_string();
    if player.is_empty() {
        return None;
    }
    let message = message.trim().to_string();
    let trade = parse_trade(&message);
    Some(Whisper {
        game,
        time,
        incoming,
        player,
        message,
        trade,
    })
}

/// Nhân vật lên cấp, từ dòng ": Tên (Class) is now level 68".
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct LevelUp {
    pub game: Game,
    pub character: String,
    pub class: String,
    pub level: u32,
}

pub fn parse_level(game: Game, line: &str) -> Option<LevelUp> {
    let line = line.trim_end_matches(['\r', '\n']);
    let rest = &line[line.find("] : ")? + 4..];
    let (who, lvl) = rest.rsplit_once(" is now level ")?;
    let level = lvl.trim().parse().ok()?;
    let (character, class) = who.rsplit_once(" (")?;
    let class = class.strip_suffix(')')?;
    if character.is_empty() || character.contains(' ') {
        return None;
    }
    Some(LevelUp {
        game,
        character: character.to_string(),
        class: class.to_string(),
        level,
    })
}

/// Khu vực nhân vật vừa vào, ghép từ hai dòng game tự ghi:
/// `Generating level 12 area "G1_4" with seed 123` (id + level khu vực) và
/// `[SCENE] Set Source [Clearfell]` hoặc `: You have entered Clearfell.` (tên).
#[derive(Debug, Clone, PartialEq, Default, Serialize)]
pub struct Area {
    pub id: String,
    pub name: String,
    pub level: u32,
    /// Thị trấn hoặc hideout (không có quái).
    pub safe: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub enum AreaLine {
    /// Bắt đầu tạo khu vực mới: (id, level khu vực, seed của instance).
    Generating(String, u32, u64),
    /// Tên khu vực vừa vào.
    Name(String),
}

pub fn parse_area(line: &str) -> Option<AreaLine> {
    let line = line.trim_end_matches(['\r', '\n']);
    let rest = &line[line.find("] ")? + 2..];
    if let Some(r) = rest.strip_prefix("Generating level ") {
        let (lvl, r) = r.split_once(" area \"")?;
        let (id, r) = r.split_once('"')?;
        let seed = r
            .trim_start()
            .strip_prefix("with seed ")
            .and_then(|x| x.trim().parse().ok())
            .unwrap_or(0);
        return Some(AreaLine::Generating(
            id.to_string(),
            lvl.trim().parse().ok()?,
            seed,
        ));
    }
    let name = if let Some(r) = rest.strip_prefix("[SCENE] Set Source [") {
        r.strip_suffix(']')?
    } else {
        rest.strip_prefix(": You have entered ")?
            .strip_suffix('.')?
    };
    let name = name.trim();
    if name.is_empty() || name.starts_with('(') {
        return None;
    }
    Some(AreaLine::Name(name.to_string()))
}

/// Cộng hoặc hoàn điểm passive: `Successfully allocated passive skill id: strength89, name: …`.
/// Trả về (true = cộng, id node).
pub fn parse_passive(line: &str) -> Option<(bool, &str)> {
    let i = line.find("[INFO Client ")?;
    let rest = &line[i..];
    let rest = rest[rest.find("] ")? + 2..].strip_prefix("Successfully ")?;
    let (verb, rest) = rest.split_once(" passive skill id: ")?;
    let add = match verb {
        "allocated" => true,
        "unallocated" | "deallocated" | "refunded" => false,
        _ => return None,
    };
    let id = rest.split(',').next()?.trim();
    (!id.is_empty()).then_some((add, id))
}

/// Map (PoE1 và PoE2 đều đặt id khu vực map bắt đầu bằng "Map").
pub fn is_map_area(id: &str) -> bool {
    id.starts_with("Map") && !is_safe_area(id)
}

/// Thời điểm ở đầu dòng log ("2026/12/17 10:00:00"), đổi ra giây (giờ máy, không múi giờ).
pub fn line_time(line: &str) -> Option<i64> {
    let t = line.get(..19)?;
    let num = |a: usize, b: usize| t.get(a..b)?.parse::<i64>().ok();
    let (y, mo, d) = (num(0, 4)?, num(5, 7)?, num(8, 10)?);
    let (h, mi, se) = (num(11, 13)?, num(14, 16)?, num(17, 19)?);
    if !(1..=12).contains(&mo) || !(1..=31).contains(&d) {
        return None;
    }
    // Số ngày kể từ 1970-01-01 (thuật toán days_from_civil).
    let y2 = if mo <= 2 { y - 1 } else { y };
    let era = y2.div_euclid(400);
    let yoe = y2 - era * 400;
    let mp = (mo + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146097 + doe - 719468;
    Some(days * 86400 + h * 3600 + mi * 60 + se)
}

pub fn is_safe_area(id: &str) -> bool {
    let id = id.to_ascii_lowercase();
    id.contains("town") || id.contains("hideout")
}

/// Dòng "is now level" cũng hiện cho người chơi khác ở gần. Bỏ người đã thấy vào/rời khu
/// vực, và ở thị trấn (game không báo ai vào) chỉ nhận đúng nhân vật đang theo dõi.
pub fn is_own_level(
    name: &str,
    current: Option<&str>,
    in_town: bool,
    others: &HashSet<String>,
) -> bool {
    match current {
        Some(c) if c == name => true,
        Some(_) if in_town => false,
        _ => !others.contains(name),
    }
}

/// Khu vực cốt truyện PoE2: id dạng G<act>_… (không gồm thị trấn).
pub fn is_campaign(id: &str) -> bool {
    id.starts_with('G') && id[1..].starts_with(|c: char| c.is_ascii_digit())
}

/// Những gì đọc lại được từ lịch sử Client.txt: level, khu vực gần nhất và các khu vực
/// cốt truyện từng vào theo nhân vật. Chỉ dùng để hiển thị.
#[derive(Debug, Default)]
pub struct History {
    pub level: Option<LevelUp>,
    /// (id, level khu vực, tên) của khu vực vào gần nhất.
    pub area: Option<(String, u32, String)>,
    pub visited: BTreeMap<String, Vec<String>>,
    /// Quest nhận ra từ log, theo nhân vật.
    pub quests: BTreeMap<String, crate::quests::Marks>,
    /// Node passive theo nhân vật: id -> đang cộng (true) hay đã hoàn điểm (false).
    pub passives: BTreeMap<String, BTreeMap<String, bool>>,
    pub acts: crate::actclock::Times,
    pub clock: crate::actclock::Clock,
    pending: Option<(String, u32)>,
    others: HashSet<String>,
}

impl History {
    /// `fallback` là nhân vật dùng cho các khu vực vào trước dòng lên cấp đầu tiên.
    pub fn feed(&mut self, game: Game, line: &str, fallback: &str) {
        if game == Game::Poe2 {
            if let Some(t) = line_time(line) {
                self.clock.tick(&mut self.acts, t);
            }
        }
        if let Some(lv) = parse_level(game, line) {
            let current = self.level.as_ref().map(|l| l.character.as_str());
            let in_town = self.area.as_ref().is_some_and(|a| is_safe_area(&a.0));
            if game != Game::Poe2 || is_own_level(&lv.character, current, in_town, &self.others) {
                if game == Game::Poe2 {
                    self.clock.level(&mut self.acts, &lv.character);
                }
                self.level = Some(lv);
            }
            return;
        }
        if game != Game::Poe2 {
            return;
        }
        if let Some(name) = crate::quests::parse_other_player(line) {
            self.others.insert(name.to_string());
            return;
        }
        let who = self
            .level
            .as_ref()
            .map(|l| l.character.as_str())
            .unwrap_or(fallback);
        if let (false, Some((add, id))) = (who.is_empty(), parse_passive(line)) {
            self.passives
                .entry(who.to_string())
                .or_default()
                .insert(id.to_string(), add);
        }
        if let Some(ev) = crate::quests::parse_event(line) {
            if let (false, Some((area, ..))) = (who.is_empty(), &self.area) {
                let visited = self.visited.get(who).map(Vec::as_slice).unwrap_or(&[]);
                let marks = self.quests.entry(who.to_string()).or_default();
                crate::quests::apply(marks, visited, area, &ev);
            }
            return;
        }
        match parse_area(line) {
            Some(AreaLine::Generating(id, level, _)) => self.pending = Some((id, level)),
            Some(AreaLine::Name(name)) => {
                // Tên không kèm dòng "Generating" (mở bản đồ act, dòng "You have entered"
                // lặp lại) không phải là đổi khu vực.
                if self.pending.is_none() && self.area.is_some() {
                    return;
                }
                let (id, level) = self.pending.take().unwrap_or_default();
                self.clock.area(&mut self.acts, &id);
                if !is_safe_area(&id) && is_campaign(&id) {
                    let who = self
                        .level
                        .as_ref()
                        .map(|l| l.character.as_str())
                        .unwrap_or(fallback);
                    if !who.is_empty() {
                        let list = self.visited.entry(who.to_string()).or_default();
                        if !list.contains(&id) {
                            list.push(id.clone());
                        }
                    }
                }
                self.area = Some((id, level, name));
            }
            None => {}
        }
    }
}

/// Đọc lại tối đa phần này ở cuối file khi vừa bật (Client.txt có thể lên tới vài GB).
pub const HISTORY_MAX: u64 = 200 * 1024 * 1024;

/// Đọc lại file tới `end` (tối đa `HISTORY_MAX` cuối, đọc tuần tự, không giữ cả file
/// trong bộ nhớ).
pub fn scan_history(path: &Path, end: u64, game: Game, fallback: &str) -> History {
    use std::io::BufRead;
    let mut h = History::default();
    h.clock.who = fallback.to_string();
    let Ok(mut f) = std::fs::File::open(path) else {
        return h;
    };
    let start = end.saturating_sub(HISTORY_MAX);
    if f.seek(SeekFrom::Start(start)).is_err() {
        return h;
    }
    let mut r = std::io::BufReader::with_capacity(1 << 16, f.take(end - start));
    let mut buf = Vec::new();
    if start > 0 {
        // Dòng đầu có thể bị cắt giữa chừng.
        let _ = r.read_until(b'\n', &mut buf);
    }
    loop {
        buf.clear();
        match r.read_until(b'\n', &mut buf) {
            Ok(0) | Err(_) => break,
            Ok(_) => h.feed(game, &String::from_utf8_lossy(&buf), fallback),
        }
    }
    h
}

/// Nhận dạng các mẫu tin nhắn mua bán tiếng Anh do trade site tạo ra.
pub fn parse_trade(msg: &str) -> Option<TradeRequest> {
    // Mẫu đổi currency: "Hi, I'd like to buy your 10 Divine Orb for my 1500 Chaos Orb in Standard."
    if let Some(r) = msg.strip_prefix("Hi, I'd like to buy your ") {
        let (item, r) = r.split_once(" for my ")?;
        let (price, league) = r.rsplit_once(" in ")?;
        return Some(TradeRequest {
            item: item.to_string(),
            price: Some(price.to_string()),
            league: league.trim_end_matches('.').to_string(),
            stash_tab: None,
            left: None,
            top: None,
        });
    }
    // Mẫu item: "Hi, I would like to buy your <item> listed for <giá> in <league> (stash tab "<tab>"; position: left X, top Y)"
    let r = msg.strip_prefix("Hi, I would like to buy your ")?;
    let (head, tail) = match r.find(" (stash tab \"") {
        Some(i) => (&r[..i], Some(&r[i + 13..])),
        None => (r, None),
    };
    let (item, price, league) = if let Some((item, r)) = head.split_once(" listed for ") {
        let (price, league) = r.rsplit_once(" in ")?;
        (item, Some(price.to_string()), league)
    } else {
        let (item, league) = head.rsplit_once(" in ")?;
        (item, None, league)
    };
    let (mut stash_tab, mut left, mut top) = (None, None, None);
    if let Some(t) = tail {
        if let Some((tab, pos)) = t.split_once("\"; position: left ") {
            stash_tab = Some(tab.to_string());
            if let Some((l, t2)) = pos.split_once(", top ") {
                left = l.trim().parse().ok();
                top = t2
                    .chars()
                    .take_while(|c| c.is_ascii_digit())
                    .collect::<String>()
                    .parse()
                    .ok();
            }
        }
    }
    Some(TradeRequest {
        item: item.to_string(),
        price,
        league: league.trim_end_matches('.').to_string(),
        stash_tab,
        left,
        top,
    })
}

/// Theo dõi phần mới ghi thêm của một file log.
pub struct Tail {
    pub path: PathBuf,
    offset: u64,
    partial: Vec<u8>,
    /// Chưa đọc lại phần cuối file (level, khu vực gần nhất) sau khi mở.
    pub backfill: bool,
}

impl Tail {
    /// Bắt đầu từ cuối file: chỉ đọc những gì game ghi thêm sau thời điểm này.
    pub fn open_at_end(path: PathBuf) -> Self {
        let offset = std::fs::metadata(&path).map(|m| m.len()).unwrap_or(0);
        Self {
            path,
            offset,
            partial: Vec::new(),
            backfill: true,
        }
    }

    /// Vị trí bắt đầu đọc (cuối file lúc mở).
    pub fn offset(&self) -> u64 {
        self.offset
    }

    /// Trả về các dòng hoàn chỉnh mới xuất hiện kể từ lần đọc trước.
    pub fn poll(&mut self) -> std::io::Result<Vec<String>> {
        let len = std::fs::metadata(&self.path)?.len();
        if len < self.offset {
            // File bị xoá/tạo lại (người chơi dọn log): đọc lại từ đầu file mới.
            self.offset = 0;
            self.partial.clear();
        }
        if len == self.offset {
            return Ok(Vec::new());
        }
        if len - self.offset > MAX_CHUNK {
            self.offset = len - MAX_CHUNK;
            self.partial.clear();
        }
        let mut f = std::fs::File::open(&self.path)?;
        f.seek(SeekFrom::Start(self.offset))?;
        let mut buf = Vec::with_capacity((len - self.offset) as usize);
        f.take(len - self.offset).read_to_end(&mut buf)?;
        self.offset += buf.len() as u64;
        self.partial.extend_from_slice(&buf);
        let mut lines = Vec::new();
        while let Some(i) = self.partial.iter().position(|&b| b == b'\n') {
            let line: Vec<u8> = self.partial.drain(..=i).collect();
            lines.push(String::from_utf8_lossy(&line).into_owned());
        }
        Ok(lines)
    }
}

/// Thư mục cha thường chứa bản cài game (bản standalone, Steam, Epic) trên các ổ đĩa.
fn install_roots() -> Vec<PathBuf> {
    let mut out = Vec::new();
    for drive in ["C", "D", "E", "F", "G", "H"] {
        let d = PathBuf::from(format!("{drive}:\\"));
        for sub in [
            "Program Files (x86)\\Grinding Gear Games",
            "Program Files\\Grinding Gear Games",
            "Grinding Gear Games",
            "Program Files (x86)\\Steam\\steamapps\\common",
            "Program Files\\Steam\\steamapps\\common",
            "SteamLibrary\\steamapps\\common",
            "Steam\\steamapps\\common",
            "Program Files\\Epic Games",
            "Epic Games",
            "Games",
        ] {
            out.push(d.join(sub));
        }
    }
    out
}

/// Tên thư mục cài có phải của game này không. Bản cài của GGG có thể có hậu tố,
/// ví dụ "Path of Exile 2 - poe2_production".
fn is_game_folder(game: Game, name: &str) -> bool {
    let n = name.to_ascii_lowercase();
    match game {
        Game::Poe2 => n.starts_with("path of exile 2") || n.starts_with("pathofexile2"),
        Game::Poe1 => {
            (n.starts_with("path of exile") && !n.starts_with("path of exile 2"))
                || (n.starts_with("pathofexile") && !n.starts_with("pathofexile2"))
        }
    }
}

/// Các Client.txt tìm được ở những nơi cài đặt phổ biến.
pub fn candidate_paths(game: Game) -> Vec<PathBuf> {
    let mut out = Vec::new();
    for root in install_roots() {
        let Ok(rd) = std::fs::read_dir(&root) else {
            continue;
        };
        for e in rd.flatten() {
            let name = e.file_name().to_string_lossy().into_owned();
            if is_game_folder(game, &name) {
                out.push(e.path().join("logs").join("Client.txt"));
            }
        }
    }
    out
}

/// Client.txt của game, ưu tiên file vừa được ghi gần nhất (nếu cài nhiều bản).
pub fn detect(game: Game) -> Option<PathBuf> {
    candidate_paths(game)
        .into_iter()
        .filter_map(|p| {
            let t = std::fs::metadata(&p).ok()?.modified().ok()?;
            Some((t, p))
        })
        .max_by_key(|(t, _)| *t)
        .map(|(_, p)| p)
}

#[cfg(test)]
mod tests {
    use super::*;

    const P1: &str = "2026/12/15 22:10:01 123456789 cff945b9 [INFO Client 1234] @From <GUILD> Seller_Name: Hi, I would like to buy your Tabula Rasa Simple Robe listed for 12 chaos in Settlers (stash tab \"~price 12 chaos\"; position: left 5, top 3)\r\n";

    #[test]
    fn game_folders() {
        assert!(is_game_folder(
            Game::Poe2,
            "Path of Exile 2 - poe2_production"
        ));
        assert!(is_game_folder(Game::Poe2, "Path of Exile 2"));
        assert!(is_game_folder(Game::Poe2, "PathOfExile2"));
        assert!(!is_game_folder(Game::Poe1, "Path of Exile 2"));
        assert!(is_game_folder(Game::Poe1, "Path of Exile"));
        assert!(is_game_folder(Game::Poe1, "PathOfExile"));
        assert!(!is_game_folder(Game::Poe2, "Path of Exile"));
    }

    #[test]
    fn parses_incoming_trade_whisper() {
        let w = parse_line(Game::Poe1, P1).unwrap();
        assert!(w.incoming);
        assert_eq!(w.player, "Seller_Name");
        assert_eq!(w.time, "2026/12/15 22:10:01");
        let t = w.trade.unwrap();
        assert_eq!(t.item, "Tabula Rasa Simple Robe");
        assert_eq!(t.price.as_deref(), Some("12 chaos"));
        assert_eq!(t.league, "Settlers");
        assert_eq!(t.stash_tab.as_deref(), Some("~price 12 chaos"));
        assert_eq!((t.left, t.top), (Some(5), Some(3)));
    }

    #[test]
    fn parses_poe2_trade_with_league_containing_in() {
        let line = "2026/12/15 22:11:00 1 a [INFO Client 9] @From Buyer: Hi, I would like to buy your Ingenuity Belt listed for 3 divine in Conquerors of Wraeclast (stash tab \"Shop\"; position: left 1, top 12)";
        let t = parse_line(Game::Poe2, line).unwrap().trade.unwrap();
        assert_eq!(t.item, "Ingenuity Belt");
        assert_eq!(t.price.as_deref(), Some("3 divine"));
        assert_eq!(t.league, "Conquerors of Wraeclast");
        assert_eq!((t.left, t.top), (Some(1), Some(12)));
    }

    #[test]
    fn parses_trade_without_price_and_exchange() {
        let t = parse_trade("Hi, I would like to buy your Kaom's Heart Glorious Plate in Standard (stash tab \"x\"; position: left 2, top 4)").unwrap();
        assert_eq!(t.price, None);
        assert_eq!(t.league, "Standard");
        let t = parse_trade(
            "Hi, I'd like to buy your 10 Divine Orb for my 1500 Chaos Orb in Hardcore Settlers.",
        )
        .unwrap();
        assert_eq!(t.item, "10 Divine Orb");
        assert_eq!(t.price.as_deref(), Some("1500 Chaos Orb"));
        assert_eq!(t.league, "Hardcore Settlers");
        assert_eq!(t.stash_tab, None);
    }

    #[test]
    fn outgoing_and_plain_whispers() {
        let w = parse_line(
            Game::Poe1,
            "2026/12/15 22:12:00 1 a [INFO Client 9] @To Friend: hello there",
        )
        .unwrap();
        assert!(!w.incoming);
        assert_eq!(w.player, "Friend");
        assert_eq!(w.message, "hello there");
        assert!(w.trade.is_none());
    }

    #[test]
    fn level_up_lines() {
        let l = parse_level(
            Game::Poe1,
            "2026/12/16 09:00:00 1 a [INFO Client 9] : Hieu_Witch (Necromancer) is now level 68\r\n",
        )
        .unwrap();
        assert_eq!(
            (l.character.as_str(), l.class.as_str(), l.level),
            ("Hieu_Witch", "Necromancer", 68)
        );
        // Chat của người chơi khác giả dạng không khớp (có khoảng trắng trong "tên", hoặc không phải dòng hệ thống).
        assert_eq!(
            parse_level(
                Game::Poe1,
                "2026/12/16 09:00:00 1 a [INFO Client 9] #Global: x (y) is now level 99"
            ),
            None
        );
        assert_eq!(
            parse_level(
                Game::Poe1,
                "2026/12/16 09:00:00 1 a [INFO Client 9] : a b (c) is now level 9"
            ),
            None
        );
    }

    #[test]
    fn area_lines() {
        assert_eq!(
            parse_area("2026/12/17 10:00:00 1 a [DEBUG Client 9] Generating level 12 area \"G1_4\" with seed 2934\r\n"),
            Some(AreaLine::Generating("G1_4".into(), 12, 2934))
        );
        assert_eq!(
            parse_area("2026/12/17 10:00:01 1 a [INFO Client 9] [SCENE] Set Source [Clearfell]"),
            Some(AreaLine::Name("Clearfell".into()))
        );
        assert_eq!(
            parse_area(
                "2026/12/15 22:12:00 1 a [INFO Client 9] : You have entered Lioneye's Watch."
            ),
            Some(AreaLine::Name("Lioneye's Watch".into()))
        );
        assert_eq!(
            parse_area("2026/12/17 10:00:01 1 a [INFO Client 9] [SCENE] Set Source [(null)]"),
            None
        );
        assert_eq!(
            parse_area("2026/12/17 10:00:01 1 a [INFO Client 9] #Global: You have entered X."),
            None
        );
        assert!(is_safe_area("G1_town") && is_safe_area("HideoutFelled") && !is_safe_area("G1_4"));
        assert!(is_map_area("MapBluff") && !is_map_area("G1_4") && !is_map_area("MapHideout"));
        assert_eq!(line_time("1970/01/02 00:00:10 x"), Some(86410));
        assert_eq!(
            line_time("2026/12/17 10:00:00 x").unwrap()
                - line_time("2026/12/16 23:59:00 x").unwrap(),
            36060
        );
    }

    #[test]
    fn ignores_other_lines() {
        for l in [
            "2026/12/15 22:12:00 1 a [INFO Client 9] : You have entered Lioneye's Watch.",
            "2026/12/15 22:12:00 1 a [INFO Client 9] #Global: hi",
            "short",
            "",
        ] {
            assert_eq!(parse_line(Game::Poe1, l), None, "{l}");
        }
    }

    #[test]
    fn tail_reads_only_new_complete_lines() {
        let dir = std::env::temp_dir().join(format!("runeglass-tail-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let p = dir.join("Client.txt");
        std::fs::write(&p, "old line\n").unwrap();
        let mut t = Tail::open_at_end(p.clone());
        assert!(t.poll().unwrap().is_empty());
        use std::io::Write;
        let mut f = std::fs::OpenOptions::new().append(true).open(&p).unwrap();
        f.write_all(b"new 1\nnew 2 part").unwrap();
        assert_eq!(t.poll().unwrap(), vec!["new 1\n"]);
        f.write_all(b"ial\n").unwrap();
        assert_eq!(t.poll().unwrap(), vec!["new 2 partial\n"]);
        // File bị tạo lại ngắn hơn: đọc từ đầu.
        std::fs::write(&p, "fresh\n").unwrap();
        assert_eq!(t.poll().unwrap(), vec!["fresh\n"]);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn history_marks_quests_for_the_right_character() {
        let p = "2026/12/20 10:00:00 1 a [INFO Client 1] ";
        let g = |lv: u32, id: &str| {
            format!("2026/12/20 10:00:00 1 a [DEBUG Client 1] Generating level {lv} area \"{id}\" with seed 5")
        };
        let mut h = History::default();
        for l in [
            g(1, "G1_1"),
            format!("{p}[SCENE] Set Source [The Riverbank]"),
            format!("{p}: Shin (Monk) is now level 2"),
            g(2, "G1_2"),
            format!("{p}[SCENE] Set Source [Clearfell]"),
            // Mở bản đồ act không làm mất khu vực đang đứng.
            format!("{p}[SCENE] Set Source [Act 1]"),
            format!("{p}Beira of the Rotten Pack: Invader!"),
            g(10, "G1_11"),
            format!("{p}[SCENE] Set Source [Hunting Grounds]"),
            format!("{p}: Mira has joined the area."),
            format!("{p}: Mira (Witch) is now level 12"),
            format!("{p}: You have received 2 Passive Skill Points."),
            format!("{p}: You have received 2 Weapon Set Passive Skill Points."),
            g(15, "G1_town"),
            format!("{p}[SCENE] Set Source [Clearfell Encampment]"),
            format!("{p}: Stranger (Deadeye) is now level 40"),
        ] {
            h.feed(Game::Poe2, &l, "");
        }
        assert_eq!(h.level.as_ref().unwrap().character, "Shin");
        assert_eq!(h.quests.keys().collect::<Vec<_>>(), ["Shin"]);
        use crate::quests::Mark;
        assert_eq!(h.quests["Shin"]["a1-beira"], Mark::Likely);
        assert_eq!(h.quests["Shin"]["a1-crowbell"], Mark::Auto);
        assert_eq!(h.quests["Shin"].len(), 2);
        assert_eq!(h.visited["Shin"], vec!["G1_2", "G1_11"]);
    }

    #[test]
    fn history_counts_zones_before_enabling() {
        let log = "\
2026/12/17 13:00:00 1 a [DEBUG Client 1] Generating level 1 area \"G1_1\" with seed 5
2026/12/17 13:00:01 1 a [INFO Client 1] [SCENE] Set Source [(null)]
2026/12/17 13:00:01 1 a [INFO Client 1] [SCENE] Set Source [The Riverbank]
2026/12/17 13:05:00 1 a [INFO Client 1] : Shin_MonkS (Monk) is now level 2
2026/12/17 13:10:00 1 a [DEBUG Client 1] Generating level 3 area \"G1_2\" with seed 7
2026/12/17 13:10:01 1 a [INFO Client 1] [SCENE] Set Source [Clearfell]
2026/12/17 13:20:00 1 a [DEBUG Client 1] Generating level 15 area \"G1_town\" with seed 1
2026/12/17 13:20:01 1 a [INFO Client 1] [SCENE] Set Source [Clearfell Encampment]
";
        let dir = std::env::temp_dir().join(format!("rg-hist-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let p = dir.join("Client.txt");
        std::fs::write(&p, log).unwrap();
        let h = scan_history(&p, log.len() as u64, Game::Poe2, "Shin_MonkS");
        assert_eq!(h.level.as_ref().unwrap().level, 2);
        assert_eq!(h.visited["Shin_MonkS"], vec!["G1_1", "G1_2"]);
        let (id, lvl, name) = h.area.unwrap();
        assert_eq!(
            (id.as_str(), lvl, name.as_str()),
            ("G1_town", 15, "Clearfell Encampment")
        );
        let _ = std::fs::remove_dir_all(dir);
    }
}
