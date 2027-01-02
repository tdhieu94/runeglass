//! Chạy Path of Building (PoE2) không giao diện để tính DPS, EHP, kháng… cho build.
//!
//! - `install`: tải/cập nhật engine vào thư mục dữ liệu của app.
//! - `manifest`: chọn file cần tải từ manifest chính thức của PoB (kiểm SHA-1).
//! - `worker`: tiến trình con chạy trong thư mục `src` của PoB, nạp `lua51.dll` đi kèm PoB,
//!   nhận yêu cầu JSON qua stdin, trả kết quả qua stdout. Tách tiến trình để PoB (vài trăm MB RAM)
//!   không nằm trong app chính và có thể tắt khi rảnh.
//! - `Engine`: phía app, khởi chạy và nói chuyện với worker.
//!
//! Chỉ tính toán trên máy người dùng; không đọc/ghi file game, không tương tác với game.

pub mod advise;
pub mod install;
mod job;
pub mod lab;
pub mod lua;
pub mod manifest;
pub mod reason;
pub mod worker;

use serde::{Deserialize, Serialize};
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};

#[derive(Debug, thiserror::Error)]
pub enum EngineError {
    #[error("manifest PoB không hợp lệ: {0}")]
    Manifest(String),
    #[error("lỗi Lua: {0}")]
    Lua(String),
    #[error("engine PoB: {0}")]
    Io(String),
}

/// Tiền tố đánh dấu dòng trả lời của worker (PoB có thể in log ra stdout).
pub const REPLY_PREFIX: &str = "\u{1}RG ";

#[derive(Debug, Serialize, Deserialize)]
pub struct Request {
    pub op: String,
    pub arg: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Reply {
    #[serde(default)]
    pub ok: Option<String>,
    #[serde(default)]
    pub err: Option<String>,
}

/// Chỉ số PoB tính được.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Stats {
    pub dps: f64,
    pub life: f64,
    pub energy_shield: f64,
    pub mana: f64,
    pub ehp: f64,
    pub armour: f64,
    pub evasion: f64,
    pub fire: f64,
    pub cold: f64,
    pub lightning: f64,
    pub chaos: f64,
    #[serde(default)]
    pub skill: Option<String>,
    #[serde(default)]
    pub ascendancy: Option<String>,
    /// XML PoB của build (chỉ với build tự tạo), để mở/chia sẻ bằng PoB.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub xml: Option<String>,
    /// Vòng đánh của skill chính (chỉ với build tự tạo); khi có, `dps` là của cả vòng.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cycle: Option<runeglass_buildgen::lab::Cycle>,
    /// Đòn Ambush mở đầu (chỉ với build tự tạo); không nằm trong `dps`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ambush: Option<advise::Ambush>,
    /// Giả định trong các số trên (chỉ với build tự tạo).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub assumes: Option<advise::Assumes>,
    /// Ước lượng số bầy quái dọn được mỗi phút (chỉ với build tự tạo), chỉ để so các build với nhau.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub packs: Option<f64>,
    /// Đòn lớn nhất chịu được của hệ thấp nhất (chỉ với build tự tạo); không có khi miễn nhiễm mọi hệ.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hit: Option<f64>,
    /// Skill và node Ascendancy có dòng chưa được tính (chỉ với build tự tạo), như `Advice::uncounted`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub uncounted: Vec<advise::Uncounted>,
    /// Các số của luật chung (`JUDGE.mark`), để so các bản dựng bằng `lab::pick`. Không gửi cho giao diện.
    #[serde(default, skip_serializing)]
    pub mark: serde_json::Value,
}

impl Stats {
    /// DPS lên boss, tính cả đòn Ambush nếu build mở đầu bằng nó.
    pub fn boss_dps(&self) -> f64 {
        self.ambush.as_ref().map_or(self.dps, |a| a.dps)
    }

    /// Sức tấn công theo lối chơi. DPS lên boss trừ lúc hết mana (`uptime`); bầy mỗi phút thì không, vì chạy giữa hai bầy vẫn hồi mana (`RESULT.packs`).
    pub fn offence(&self, play: runeglass_buildgen::lab::Play, uptime: f64) -> f64 {
        play.offence(self.boss_dps() * uptime, self.packs.unwrap_or(0.0))
    }
}

/// Chỉ số trong phòng thử build: thêm Spirit, thuộc tính và mana.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct LabStats {
    #[serde(flatten)]
    pub stats: Stats,
    pub spirit: f64,
    pub spirit_free: f64,
    /// Tổng Str/Dex/Int còn thiếu để dùng gem và đồ.
    pub attribute_shortage: f64,
    /// Phần thời gian đủ Mana và trả nổi Life để dùng skill chính (0..1), khi uống flask đều (`LIFE.sustain`).
    pub mana_uptime: f64,
}

impl LabStats {
    /// Xem `Stats::offence`.
    pub fn offence(&self, play: runeglass_buildgen::lab::Play) -> f64 {
        self.stats.offence(play, self.mana_uptime)
    }
}

/// Kết quả của `Engine::lab_pick`.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct LabPick {
    /// Vị trí các bản còn lại, theo thứ tự đã gửi.
    pub keep: Vec<usize>,
    /// Hơn nhau từ mức này (log) mới gọi là rõ (`JUDGE.UP.swap`).
    pub least: f64,
}

/// Kết quả của `Engine::lab_swap`.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct LabSwap {
    /// Tên các support thêm điều kiện dùng đã được thay; trống thì build không có viên nào.
    pub held: Vec<String>,
    /// Skill chính và support sau khi thay.
    pub gems: Vec<String>,
    /// Skill chính và support khi chỉ bỏ các viên đó ra, không thay bằng gì.
    pub without: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LabPart {
    pub label: String,
    pub dps: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LabScreen {
    pub weapon: String,
    /// Số đệ giữ được bằng Spirit (1 với skill thường).
    pub minions: u32,
    pub stats: LabStats,
    /// DPS của từng phần skill, chỉ có khi yêu cầu `all_parts`.
    #[serde(default)]
    pub parts: Vec<LabPart>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LabAura {
    pub id: String,
    pub name: String,
    pub spirit: f64,
}

/// Skill phụ và vai trò: curse, mark, buff, opener (mở đường), move (di chuyển, chọn theo luật).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LabCombo {
    pub id: String,
    pub name: String,
    pub role: String,
    /// Mức tăng mục tiêu đo bằng PoB (0 với skill di chuyển).
    pub gain: f64,
    /// Điều kiện trên kẻ địch mà skill này tạo ra cho skill chính.
    #[serde(default)]
    pub gives: Vec<String>,
}

/// Món rare chọn cho một ô, dòng quan trọng nhất đứng đầu.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LabGear {
    pub slot: String,
    pub base: String,
    pub implicit: Vec<String>,
    pub mods: Vec<String>,
}

/// Một món làm build mạnh lên bao nhiêu so với base trắng cùng loại.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LabGain {
    pub slot: String,
    /// Loại đồ theo PoB, quarterstaff là "Warstaff".
    pub kind: String,
    /// Điểm mục tiêu tăng thêm; cộng được giữa các món.
    pub gain: f64,
    pub dps: f64,
    pub hit: f64,
}

/// Unique hơn món rare ở cùng ô; `gain` là mức tăng mục tiêu.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LabUnique {
    pub slot: String,
    pub name: String,
    pub base: String,
    pub gain: f64,
}

/// Điều kiện build tạo được và skill tạo ra nó.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LabCondition {
    pub var: String,
    pub why: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LabBuild {
    pub weapon: String,
    #[serde(default)]
    pub part: Option<String>,
    pub minions: u32,
    /// Có skill vào Stealth dùng được nhưng lượt này chưa chọn, vì lúc đầu chưa có ích.
    #[serde(default)]
    pub can_ambush: bool,
    /// Hash node passive và Ascendancy.
    pub nodes: Vec<u32>,
    /// Gem chính rồi các support.
    pub gems: Vec<String>,
    pub auras: Vec<LabAura>,
    /// Skill phụ đi cùng skill chính.
    pub combo: Vec<LabCombo>,
    pub items: Vec<LabGear>,
    pub uniques: Vec<LabUnique>,
    pub conditions: Vec<LabCondition>,
    pub before: LabStats,
    pub after: LabStats,
    #[serde(default)]
    pub log: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LabKit {
    /// Cây sau khi cộng thêm ổ jewel.
    pub nodes: Vec<u32>,
    #[serde(flatten)]
    pub kit: runeglass_buildgen::lab::Kit,
}

fn parse<T: serde::de::DeserializeOwned>(out: &str) -> Result<T, EngineError> {
    serde_json::from_str(out).map_err(|e| EngineError::Io(format!("kết quả PoB lạ: {e}")))
}

/// DPS của một nhóm kỹ năng khi chọn nó làm kỹ năng chính.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SkillDps {
    /// Vị trí nhóm (1-based) trong bộ kỹ năng đang dùng.
    pub group: usize,
    #[serde(default)]
    pub name: Option<String>,
    pub dps: f64,
    pub speed: f64,
    pub crit: f64,
    pub crit_multi: f64,
    pub hit: f64,
}

/// Node passive PoB biết tên nhưng bản xuất cây của GGG không có (ví dụ thưởng quest).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NamedNode {
    pub id: u32,
    pub name: String,
    #[serde(default)]
    pub stats: Vec<String>,
}

/// Số liệu cho trang nhân vật. Khoá của `stats` giống PlayerStat trong XML PoB.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CharacterCalc {
    #[serde(default)]
    pub stats: std::collections::BTreeMap<String, f64>,
    #[serde(default)]
    pub skills: Vec<SkillDps>,
    #[serde(default)]
    pub nodes: Vec<NamedNode>,
    /// Phần kháng của boss, phạt kháng và Inexorable Critical, tính cho skill chính.
    #[serde(default)]
    pub assumes: advise::Assumes,
}

/// Thư mục engine đã cài đủ để chạy chưa.
pub fn installed(dir: &Path) -> bool {
    dir.join("src/Launch.lua").is_file() && dir.join("runtime/lua51.dll").is_file()
}

pub struct Engine {
    child: Child,
    stdin: ChildStdin,
    stdout: BufReader<ChildStdout>,
    pub dir: PathBuf,
    /// Giữ job object sống cùng worker (Windows); đóng job thì worker cũng tắt.
    _job: Option<job::Job>,
}

impl Engine {
    /// PID của tiến trình worker (để hiển thị RAM).
    pub fn pid(&self) -> u32 {
        self.child.id()
    }

    /// Chạy `exe --pob-worker <dir>` (exe là chính app).
    pub fn spawn(exe: &Path, dir: &Path) -> Result<Engine, EngineError> {
        let mut cmd = Command::new(exe);
        cmd.arg(worker::FLAG)
            .arg(dir)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null());
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            const CREATE_NO_WINDOW: u32 = 0x0800_0000;
            cmd.creation_flags(CREATE_NO_WINDOW);
        }
        let mut child = cmd
            .spawn()
            .map_err(|e| EngineError::Io(format!("không chạy được worker: {e}")))?;
        let job = job::Job::confine(&child);
        let stdin = child
            .stdin
            .take()
            .ok_or_else(|| EngineError::Io("thiếu stdin".into()))?;
        let stdout = BufReader::new(
            child
                .stdout
                .take()
                .ok_or_else(|| EngineError::Io("thiếu stdout".into()))?,
        );
        let mut e = Engine {
            child,
            stdin,
            stdout,
            dir: dir.to_path_buf(),
            _job: job,
        };
        // Dòng đầu tiên: kết quả khởi động PoB.
        e.read_reply()?;
        Ok(e)
    }

    fn read_reply(&mut self) -> Result<String, EngineError> {
        let mut line = String::new();
        loop {
            line.clear();
            let n = self
                .stdout
                .read_line(&mut line)
                .map_err(|e| EngineError::Io(e.to_string()))?;
            if n == 0 {
                return Err(EngineError::Io("worker đã thoát".into()));
            }
            if let Some(json) = line.trim_end().strip_prefix(REPLY_PREFIX) {
                let r: Reply =
                    serde_json::from_str(json).map_err(|e| EngineError::Io(e.to_string()))?;
                return match (r.ok, r.err) {
                    (Some(ok), _) => Ok(ok),
                    (_, Some(err)) => Err(EngineError::Lua(err)),
                    _ => Err(EngineError::Io("trả lời rỗng".into())),
                };
            }
        }
    }

    pub fn call(&mut self, op: &str, arg: &str) -> Result<String, EngineError> {
        let req = serde_json::to_string(&Request {
            op: op.into(),
            arg: arg.into(),
        })
        .map_err(|e| EngineError::Io(e.to_string()))?;
        writeln!(self.stdin, "{req}").map_err(|e| EngineError::Io(e.to_string()))?;
        self.stdin
            .flush()
            .map_err(|e| EngineError::Io(e.to_string()))?;
        self.read_reply()
    }

    fn stats(&mut self, op: &str, arg: &str) -> Result<Stats, EngineError> {
        let out = self.call(op, arg)?;
        serde_json::from_str(&out).map_err(|e| EngineError::Io(format!("kết quả PoB lạ: {e}")))
    }

    /// Tính chỉ số cho XML PoB (build đã import).
    pub fn calc_xml(&mut self, xml: &str) -> Result<Stats, EngineError> {
        self.stats("calc_xml", xml)
    }

    /// Tính chỉ số cho build tự tạo: JSON {class, ascendancy_id, level, defence, nodes, gems}.
    pub fn calc_gen(&mut self, req_json: &str) -> Result<Stats, EngineError> {
        let mut s = self.stats("calc_gen", req_json)?;
        advise::Uncounted::keep_what_matters(&mut s.uncounted);
        Ok(s)
    }
}

impl Engine {
    /// DPS từng kỹ năng, chỉ số và tên các node `nodes` cho trang nhân vật.
    /// `aim` cho biết đang đánh boss nào, để DPS ở đây bằng DPS ở Cố vấn.
    pub fn character(
        &mut self,
        xml: &str,
        nodes: &[u32],
        aim: &advise::Aim,
    ) -> Result<CharacterCalc, EngineError> {
        let arg =
            serde_json::json!({ "xml": xml, "nodes": nodes, "boss": aim.enemy() }).to_string();
        let out = self.call("character", &arg)?;
        serde_json::from_str(&out).map_err(|e| EngineError::Io(format!("kết quả PoB lạ: {e}")))
    }

    /// Số liệu để tìm chỗ yếu của build XML (JSON, xem `runeglass_buildscore::Report`).
    pub fn report(&mut self, xml: &str) -> Result<String, EngineError> {
        self.call("report", xml)
    }

    /// Thay món đồ (text Ctrl+C) vào ô `slot` của build XML; trả XML mới do PoB ghi.
    pub fn equip_item(
        &mut self,
        xml: &str,
        item_text: &str,
        slot: &str,
    ) -> Result<String, EngineError> {
        let arg = serde_json::json!({ "xml": xml, "item": item_text, "slot": slot }).to_string();
        self.call("equip_item", &arg)
    }

    /// Kiến thức game (kỹ năng, support, passive kèm mod và điều kiện) từ dữ liệu của PoB đang
    /// cài; JSON cho `runeglass_buildmind::Knowledge`.
    pub fn knowledge(&mut self) -> Result<String, EngineError> {
        self.call("knowledge", "")
    }

    /// Từ điển game (class, skill, support, passive, đồ, dòng chỉ số), nguyên văn từ dữ liệu của PoB; xem example `codex`.
    pub fn codex(&mut self) -> Result<String, EngineError> {
        self.call("codex", "")
    }

    /// Đo tác động riêng lẻ và theo cặp của support, aura, notable quanh kỹ năng chính.
    /// JSON `{xml}` hoặc PobRequest, thêm `{seconds, support_pool, top}`.
    pub fn synergy(&mut self, req_json: &str) -> Result<String, EngineError> {
        self.call("synergy", req_json)
    }

    /// Điều kiện build thật sự tạo ra (PoB mặc định tắt hết): JSON `{xml, mode}`, mode "map" hoặc "boss".
    pub fn conditions(&mut self, req_json: &str) -> Result<String, EngineError> {
        self.call("conditions", req_json)
    }

    /// Phòng thử build, bước nhanh: chỉ số của một skill với đồ rare tầm trung và vũ khí hợp nhất.
    pub fn lab_screen(&mut self, req_json: &str) -> Result<LabScreen, EngineError> {
        self.call("lab_screen", req_json).and_then(|s| parse(&s))
    }

    /// Phòng thử build: dựng build hoàn chỉnh (Ascendancy, support, aura, passive) bằng phép tính PoB.
    pub fn lab_build(&mut self, req_json: &str) -> Result<LabBuild, EngineError> {
        self.call("lab_build", req_json).and_then(|s| parse(&s))
    }

    /// Đóng góp của từng món trong build phòng thử: JSON `{…PobRequest có items, weight}`.
    pub fn lab_gains(&mut self, req_json: &str) -> Result<Vec<LabGain>, EngineError> {
        self.call("lab_gains", req_json).and_then(|s| parse(&s))
    }

    /// Các bản dựng cho cùng một chỗ, theo luật nhận thay đổi của Cố vấn (`JUDGE.pick`): bản nào còn lại. `marks` là `Stats::mark`.
    pub fn lab_pick(&mut self, marks: &[serde_json::Value]) -> Result<LabPick, EngineError> {
        let marks = serde_json::json!(marks).to_string();
        self.call("lab_pick", &marks).and_then(|s| parse(&s))
    }

    /// Thay các support thêm điều kiện dùng của build đã lưu, giữ nguyên phần còn lại. JSON `{…PobRequest có kit, weight, support_pool}`.
    pub fn lab_swap(&mut self, req_json: &str) -> Result<LabSwap, EngineError> {
        self.call("lab_swap", req_json).and_then(|s| parse(&s))
    }

    /// Hoàn thiện build phòng thử: jewel, rune, anoint, flask, charm. JSON `{…PobRequest có items, weight}`.
    pub fn lab_kit(&mut self, req_json: &str) -> Result<LabKit, EngineError> {
        self.call("lab_kit", req_json).and_then(|s| parse(&s))
    }

    /// Kiến thức trang bị: loại đồ, affix, unique (JSON của `runeglass_buildmind::items::Items`).
    pub fn items(&mut self) -> Result<String, EngineError> {
        self.call("items", "")
    }

    /// Số liệu hit gốc để tính vòng Impale (PoB chưa tính): JSON `{xml, ablate}`.
    pub fn impale(&mut self, req_json: &str) -> Result<String, EngineError> {
        self.call("impale", req_json)
    }
}

impl Drop for Engine {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}
