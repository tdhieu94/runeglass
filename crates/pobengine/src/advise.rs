//! Cố vấn cho build người chơi đang dùng: PoB thử từng thay đổi trên bản sao trong bộ nhớ.
//! "Hợp build?" cho một món đồ (`item_fit`) dùng chung hướng build và cách chấm với cố vấn.

use crate::reason::{Reason, Tested};
use crate::{Engine, EngineError, Stats};
use runeglass_buildgen::{
    archetype, ascendancy_points, codex, data,
    dest::{pob_slot, Dest},
    lab::{extra_pool, GearPiece},
    support_pool,
};
use serde::{Deserialize, Serialize};

/// Ba kết quả của build, và né, chặn, EHP để riêng (`RESULT` trong runeglass_pob.lua): số của PoB hoặc tính thẳng từ đó, không trọng số.
/// Màn hình chỉ hiện các số này, không hiện điểm chấm.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Outcome {
    /// DPS lên boss khi đánh lâu, đã trừ lúc thiếu Mana hoặc không trả nổi Life: khi uống flask đều, và khi không uống.
    pub boss: f64,
    pub boss_bare: f64,
    /// Số đệ đang tính; None khi skill chính không gọi đệ.
    pub minions: Option<f64>,
    /// Đòn lớn nhất chịu được của từng hệ; None là miễn nhiễm.
    pub hits: std::collections::BTreeMap<String, Option<f64>>,
    /// Số thấp nhất trong `hits`, và các hệ có số đó.
    pub hit: Option<f64>,
    pub lowest: Vec<String>,
    /// `hit` khi Mana đã cạn. Chỉ có khi Mana đỡ đòn thay Life mà đánh liên tục thiếu Mana, kể cả khi uống flask đều.
    pub hit_dry: Option<f64>,
    /// Số bầy quái dọn được mỗi phút, ước lượng; không trừ lúc thiếu Mana.
    pub packs: f64,
    /// Tỉ lệ né và chặn (%).
    pub evade: f64,
    pub block: f64,
    pub ehp: f64,
}

/// Ba kết quả trước và sau một thay đổi.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Results {
    pub before: Outcome,
    pub after: Outcome,
}

/// Chỉ số sau một thay đổi; `hit` là điểm phòng thủ (chỉ để tính `GearPiece::hit_gain`, không hiện ra), `uptime` là phần thời gian đủ mana (0 đến 1) khi uống flask đều,
/// `uptime_bare` là khi không uống flask (`MANA` trong runeglass_pob.lua).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Snapshot {
    #[serde(flatten)]
    pub stats: Stats,
    #[serde(default)]
    pub result: Outcome,
    #[serde(default)]
    pub hit: f64,
    #[serde(default)]
    pub uptime: f64,
    #[serde(default)]
    pub uptime_bare: f64,
    /// Life tốn khi đánh liên tục (`LIFE` trong runeglass_pob.lua); None khi skill không tốn Life.
    #[serde(default)]
    pub life_use: Option<runeglass_buildscore::Upkeep>,
    /// Tổng số điểm thuộc tính còn thiếu so với yêu cầu của gem và đồ.
    #[serde(default)]
    pub attribute_lack: f64,
    /// Phần của từng hệ trong DPS ("Chaos" -> 0.8) và phần của sát thương theo thời gian.
    #[serde(default)]
    pub shares: std::collections::BTreeMap<String, f64>,
    #[serde(default)]
    pub dot: f64,
    /// Tỉ lệ chí mạng (%), và chí mạng nhân sát thương trung bình lên bao nhiêu lần.
    #[serde(default)]
    pub crit: f64,
    #[serde(default)]
    pub crit_effect: f64,
    /// Ước lượng số quái trúng mỗi đòn, chỉ để so các phương án.
    #[serde(default)]
    pub targets: f64,
    /// Vùng ảnh hưởng của skill (bình phương bán kính, mét); 0 khi skill không có vùng.
    #[serde(default)]
    pub area: f64,
    /// DPS cả vòng đánh của skill chính; 0 khi skill chỉ có một phần hoặc chưa rõ cách ghép. `dps` vẫn là số của PoB.
    #[serde(default)]
    pub cycle: f64,
    /// Sát thương đòn Ambush; 0 khi build không mở đầu bằng Ambush.
    #[serde(default)]
    pub ambush: f64,
    /// Tốc độ chạy so với gốc (1.3 = +30%).
    #[serde(default)]
    pub r#move: f64,
}

/// Mục tiêu: phần của sát thương so với phòng thủ.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Goal {
    #[default]
    Balanced,
    Offence,
    Defence,
}

/// Build đánh gì là chính.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Fight {
    #[default]
    Both,
    Clear,
    Boss,
}

/// Hướng build người chơi chọn. Lưu trong cài đặt của app; mọi chỗ chấm build đang dùng
/// (cố vấn, "Hợp build?", danh sách đồ cần tìm) đều đọc từ đây.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Aim {
    pub goal: Goal,
    /// "auto" (theo build), "any" (không ưu tiên), hoặc Physical, Fire, Cold, Lightning, Chaos.
    pub damage: String,
    /// "auto", "any", "crit" hoặc "dot".
    pub style: String,
    pub fight: Fight,
    /// `id` của boss trong từ điển (`codex::bosses`) để tính theo kháng của nó; trống là chưa chọn, dùng mức chung.
    pub boss: String,
}

impl Default for Aim {
    fn default() -> Self {
        Aim {
            goal: Goal::default(),
            damage: "auto".into(),
            style: "auto".into(),
            fight: Fight::default(),
            boss: String::new(),
        }
    }
}

impl Aim {
    /// Phần của sát thương trong điểm mục tiêu. giả định: aim_weight
    pub fn weight(&self) -> f64 {
        match self.goal {
            Goal::Balanced => 0.5,
            Goal::Offence => 0.8,
            Goal::Defence => 0.2,
        }
    }

    /// Phần của tốc độ dọn quái trong điểm tấn công, 0 (chỉ boss) đến 1. giả định: aim_clear
    pub fn clear(&self) -> f64 {
        match self.fight {
            Fight::Both => 0.3,
            Fight::Clear => 0.7,
            Fight::Boss => 0.0,
        }
    }

    /// Boss đang chọn; None khi chưa chọn hoặc từ điển không còn boss đó.
    pub fn enemy(&self) -> Option<&'static codex::Boss> {
        codex::bosses().iter().find(|b| b.id == self.boss)
    }

    /// Phần chung của mọi yêu cầu chấm build người chơi gửi cho PoB.
    fn request(&self, xml: &str) -> serde_json::Value {
        serde_json::json!({
            "xml": xml,
            "weight": self.weight(),
            "damage": self.damage,
            "style": self.style,
            "clear": self.clear(),
            "boss": self.enemy(),
            "archetypes": archetype::all(),
        })
    }
}

/// Một hướng trong danh mục mà build đang theo.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Archetype {
    pub id: String,
    /// Số node passive nói về hướng này.
    pub nodes: u32,
    pub points: u32,
    /// Nội dung lấy từ danh mục.
    #[serde(default)]
    pub info: Option<archetype::Archetype>,
}

/// Hướng đã dùng khi xem, và hướng nhận ra từ build.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Direction {
    pub r#type: Option<String>,
    pub style: Option<String>,
    pub seen_type: Option<String>,
    pub seen_style: Option<String>,
    pub clear: f64,
}

/// Một thay đổi không cần mua đồ, theo thứ tự nên làm.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Change {
    GemLevel {
        gem: String,
        from: f64,
        to: f64,
    },
    GemQuality {
        gem: String,
        from: f64,
        to: f64,
    },
    Support {
        from: String,
        to: String,
    },
    /// `socket`: đây là support thứ mấy của skill. PoB không biết gem có mấy ổ, nên người chơi có thể phải mở thêm.
    SupportAdd {
        to: String,
        #[serde(default)]
        socket: u32,
    },
    Passive {
        add: Vec<String>,
        remove: Vec<String>,
    },
    Aura {
        to: String,
        spirit: f64,
    },
    Skill {
        to: String,
        role: String,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Step {
    #[serde(flatten)]
    pub change: Change,
    pub after: Snapshot,
    /// Vì sao khuyên và tin tới đâu. None: số đo lưu từ bản cũ.
    #[serde(default)]
    pub reason: Option<Reason>,
}

/// Một ô đang mặc. `better`: có món rare tầm trung đạt luật `JUDGE` khi thay món này.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Worn {
    pub slot: String,
    /// Notable gần ổ jewel nhất, để biết là ổ nào.
    #[serde(default)]
    pub place: Option<String>,
    #[serde(default)]
    pub item: Option<String>,
    #[serde(default)]
    pub rarity: Option<String>,
    #[serde(default)]
    pub better: bool,
}

/// Món nên thay vào, xếp theo mức có ích.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Upgrade {
    #[serde(flatten)]
    pub piece: GearPiece,
    #[serde(default)]
    pub replaces: Option<String>,
    /// Như `Worn::place`.
    #[serde(default)]
    pub place: Option<String>,
    /// None với flask và charm, vì PoB không đo được chúng.
    #[serde(default)]
    pub results: Option<Results>,
    /// Vì sao khuyên và tin tới đâu. None: số đo lưu từ bản cũ.
    #[serde(default)]
    pub reason: Option<Reason>,
}

/// Chỗ nên xem lại mà PoB không báo (`CHECK` trong runeglass_pob.lua).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Notice {
    /// Skill giữ Spirit nhưng build không có `need` để nó chạy; bỏ đi được lại `spirit`.
    Idle {
        name: String,
        need: String,
        #[serde(default)]
        spirit: f64,
    },
    /// Dòng cho Rage trong build dùng Darkness: hai thứ tranh chỗ nhau. `from`: "item", "passive", "support" (`slot` là skill nó gắn
    /// vào) hoặc "skill".
    Rage {
        #[serde(default = "from_item")]
        from: String,
        name: String,
        #[serde(default)]
        slot: String,
        #[serde(default)]
        place: Option<String>,
        line: String,
    },
}

fn from_item() -> String {
    "item".into()
}

/// Level cao nhất gem chính dùng được mà cố vấn không tự đổi, và lý do.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct GemNext {
    pub dps_gain: f64,
    pub cost_from: f64,
    pub cost_to: f64,
    /// Số điểm thuộc tính còn thiếu.
    pub lack: f64,
}

/// Đòn Ambush mở đầu của build gốc (`AMBUSH` trong runeglass_pob.lua): PoB không tính, app tính thêm.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Ambush {
    /// Skill dùng để vào Stealth, thời gian hồi (giây), và giết quái có hồi ngay không.
    pub skill: String,
    pub cooldown: f64,
    /// Đánh boss thì bao nhiêu giây một đòn: hồi chiêu cộng thời gian ở trong Stealth. 0 khi số đo lưu từ bản cũ.
    #[serde(default)]
    pub every: f64,
    pub resets: bool,
    /// Sát thương đòn Ambush với `darkness`, và của một đòn thường.
    pub hit: f64,
    pub normal: f64,
    pub darkness: f64,
    /// `darkness` là mức đầy, cao hơn phần chắc chắn có (`Assumes::darkness`).
    #[serde(default)]
    pub full: bool,
    /// Số Shade lặp lại đòn (đã nằm trong `hit`).
    #[serde(default)]
    pub shades: u32,
    /// DPS lên boss khi tính cả đòn Ambush mỗi lần vào Stealth.
    #[serde(default)]
    pub dps: f64,
    /// Eclipse, khi build có. Không nằm trong `dps`.
    #[serde(default)]
    pub eclipse: Option<Eclipse>,
}

/// Lúc bật Eclipse, đòn nào cũng là Ambush với Darkness tối đa: kéo dài bao lâu nếu không nhận thêm Darkness, sát thương mỗi đòn, DPS
/// trong lúc đó, và số Glory cần để bật lại. `again`: lâu nhất bao nhiêu giây thì đủ Glory, nếu chỉ kể Darkness tự hồi và nhận khi vào Stealth.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Eclipse {
    pub skill: String,
    pub seconds: f64,
    pub hit: f64,
    pub dps: f64,
    pub glory: f64,
    #[serde(default)]
    pub again: Option<f64>,
}

/// Thứ phụ thuộc cách chơi mà chưa đo được trong game, số đo phải chọn một mức (`ASSUME` trong runeglass_pob.lua).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Assumes {
    pub mana: Option<runeglass_buildscore::Upkeep>,
    /// Skill tốn Life khi đánh.
    pub life: Option<runeglass_buildscore::Upkeep>,
    pub mana_full: Option<ManaFull>,
    pub boss: Option<BossResist>,
    pub penalty: Option<ResistPenalty>,
    pub darkness: Option<Darkness>,
    pub flames: Option<Flames>,
    pub shades: Option<Shades>,
    pub stealth: Option<UnsureStealth>,
    pub empowered: Option<EmpoweredLines>,
    pub crit_ramp: Option<CritRamp>,
    pub usage: Option<UsageLimits>,
    /// Trạng thái chỉ có một phần thời gian: số đang hiện là trung bình theo phần đó. Chỉ có với build app dựng.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub states: Vec<StateShare>,
    /// Skill mở đường: dùng lại bao lâu một lần để giữ trạng thái, mất bao nhiêu thời gian đánh. Chỉ có với build app dựng.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub openers: Vec<OpenerPace>,
    /// Build có dòng chỉ mạnh khi vừa giết quái: chỉ tính cho số bầy dọn mỗi phút, không tính cho DPS lên boss.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub killed: Option<bool>,
    pub fed: Option<FedLines>,
    /// Charge, Infusion mà skill chính tiêu.
    pub fuel: Option<runeglass_buildgen::lab::Fuel>,
    /// Skill chính không làm gì được boss đứng một mình.
    pub alone: Option<runeglass_buildgen::lab::Alone>,
    /// Skill chính gọi đệ: đang tính mấy con và vì sao, DPS khi cả đội còn sống và theo giả định.
    pub minions: Option<runeglass_buildgen::lab::Team>,
    /// Support chưa biết nhóm (Category) mà build hoặc lời khuyên đang dùng, coi như gắn chung được với viên khác.
    pub category: Vec<String>,
}

/// Một trạng thái (Shock, vừa chí mạng...) build tự gây được một phần thời gian (`UPTIME` trong runeglass_pob.lua). `var`: tên ô trong PoB.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StateShare {
    pub var: String,
    /// 0 đến 1.
    pub share: f64,
}

/// Một skill mở đường (`PACE` trong runeglass_pob.lua): cứ `every` giây dùng một lần, None là bấm nó thì đánh boss yếu đi nên số đo coi như không
/// dùng. `busy` (0 đến 1): phần thời gian đánh mất vì bấm nó, 0 khi tay người chơi rảnh.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OpenerPace {
    pub skill: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub every: Option<f64>,
    pub busy: f64,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub id: String,
    /// Không dùng được lên boss đứng một mình: "cull" cần quái sắp chết, "corpse" cần xác (`FUEL_ALONE` trong cycles.lua).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub alone: Option<String>,
    /// Nhịp lúc chạy map, chỉ có khi nó khác lúc đánh boss.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub map: Option<f64>,
}

/// Skill chính tiêu charge flask để mạnh thêm (`DRINK.install`): mỗi lần dùng tiêu `eaten` charge, trong trận `fight` giây đủ cho `uses` lần, tức
/// `share` (0 đến 1) số lần dùng.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FedLines {
    pub names: Vec<String>,
    pub share: f64,
    pub uses: f64,
    pub eaten: f64,
    pub fight: f64,
    /// Hết charge thì không dùng được skill nữa, chứ không chỉ mất phần mạnh thêm.
    #[serde(default)]
    pub needed: bool,
}

/// Support thêm điều kiện dùng vào skill chính (`USAGE`): PoB tính như đánh liên tục.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct UsageLimits {
    pub names: Vec<String>,
    /// Số đang hiện có tính các viên đó, như thể lúc nào cũng đủ điều kiện. `false`: số là khi không gắn chúng (phòng thử build).
    pub counted: bool,
}

/// PoB coi Mana luôn đầy lúc ăn đòn (`ASSUME.mana_full`): đòn lớn nhất chịu được khi Mana đầy và khi Mana cạn. Chỉ có khi build để Mana đỡ
/// thay Life và không uống flask thì thiếu Mana.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ManaFull {
    pub hit: f64,
    pub dry: f64,
    /// Uống flask Mana đều mà đánh liên tục vẫn thiếu Mana.
    #[serde(default)]
    pub short: bool,
    /// Build hiện tại chưa có, lời khuyên mới thêm vào: hai số là của build sau khi làm hết.
    #[serde(default)]
    pub later: bool,
}

/// Mức phạt kháng Fire, Cold, Lightning theo khu (`ASSUME.penalty`). Chỉ có khi nhân vật chưa tới mức cuối và người chơi chưa tự chọn
/// mức khác trong PoB.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ResistPenalty {
    /// Level khu đang tính, lấy bằng level nhân vật.
    pub level: u32,
    /// Số âm hoặc 0 (%).
    pub value: f64,
    /// Từ khu level này thì mức phạt thành `next`.
    pub next_level: u32,
    pub next: f64,
    /// Khu level này chưa rõ tính theo level hay theo Act: mức nếu tính theo Act.
    #[serde(default)]
    pub unsure: Option<f64>,
}

/// Kháng của boss đang tính: DPS với mức app dùng và DPS với mức mặc định của PoB.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BossResist {
    /// Mức chung cho Fire, Cold, Lightning (%), dùng khi chưa có số riêng của boss.
    pub resist: f64,
    pub dps: f64,
    pub pob: f64,
    /// Mức mặc định của PoB cho loại boss đang chọn trong PoB (%). Build lưu từ bản cũ chỉ có mức 50% của boss đỉnh.
    #[serde(default = "pinnacle_default")]
    pub pob_resist: f64,
    /// PoB đang đặt là boss thường (Standard Boss).
    #[serde(default)]
    pub standard: bool,
    /// Hệ người chơi tự nhập kháng trong PoB ("fire"...): theo số đó, không theo mức chung hay boss đã chọn.
    #[serde(default)]
    pub typed: Vec<String>,
    /// Boss người chơi chọn; None là đang dùng mức chung.
    #[serde(default)]
    pub chosen: Option<ChosenBoss>,
}

fn pinnacle_default() -> f64 {
    // nguồn: Path of Building PoE2 0.28.1, `enemyIsBoss` trong Modules/ConfigOptions.lua
    50.0
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ChosenBoss {
    pub name: String,
    /// None: từ điển chưa đủ số kháng của boss này, đang dùng mức chung.
    #[serde(default)]
    pub resist: Option<codex::Resist>,
}

/// Purple Flame: số ngọn đang tính, DPS với số đó và DPS khi không nhặt ngọn nào. `kept`: trung bình giữ được nếu nhặt hết ngay khi hiện.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Flames {
    pub skill: String,
    pub count: f64,
    pub dps: f64,
    pub without: f64,
    #[serde(default)]
    pub kept: Option<f64>,
}

/// Đòn Ambush coi như có đủ Darkness tối đa. `by`: lấy từ quái bị Engulfed bằng cách nào ("impale" hoặc "consume"). `sure`: phần chắc
/// chắn có mỗi lần (tự hồi, nhận khi vào Stealth), kèm sát thương đòn Ambush và DPS lên boss ở mức đó.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Darkness {
    pub by: String,
    pub full: f64,
    pub sure: f64,
    pub hit: f64,
    pub sure_hit: f64,
    pub dps: f64,
    pub sure_dps: f64,
}

/// Số Shade lặp lại đòn đang tính, và số Shade tối đa build giữ được. `blocked`: support thêm điều kiện dùng vào skill chính, nên
/// `counted` là 0.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Shades {
    pub counted: u32,
    pub limit: u32,
    #[serde(default)]
    pub blocked: Option<String>,
}

/// Build chỉ có một đường vào Stealth, và chưa chắc skill đó đưa vào Stealth (`AMBUSH.UNSURE` trong runeglass_pob.lua).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct UnsureStealth {
    pub skill: String,
}

/// Support hoặc node có dòng "if Empowered" trong khi skill chính chỉ Empowered một phần số đòn (`EMPOWER` trong runeglass_pob.lua).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EmpoweredLines {
    pub names: Vec<String>,
    /// Phần số đòn là Empowered (0 đến 1). 0: chưa tính được tỉ lệ nên không cộng dòng đó.
    pub share: f64,
}

/// Inexorable Critical: tỉ lệ chí mạng tăng dần tới lần chí mạng kế tiếp, tính theo nhịp của build (`INEXORABLE` trong runeglass_pob.lua).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CritRamp {
    pub support: String,
    /// Bao lâu mới chí mạng một lần (giây). None: không bao giờ chí mạng.
    #[serde(default)]
    pub seconds: Option<f64>,
    /// % tăng tỉ lệ chí mạng trung bình, và mức tối đa của support.
    pub inc: f64,
    pub most: f64,
    /// Critical Damage Bonus bị giảm trung bình bao nhiêu % (Avowed).
    pub less: f64,
}

/// Skill hoặc node Ascendancy có dòng mà cả PoB lẫn app chưa tính (`CODEX.uncounted` trong runeglass_pob.lua).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Uncounted {
    pub name: String,
    /// "skill" hoặc "ascendancy".
    pub kind: String,
    pub lines: Vec<String>,
    /// App biết tính các dòng này, nhưng build chưa bật "Have you Crit Recently?" trong PoB.
    #[serde(default)]
    pub off: bool,
}

impl Uncounted {
    /// Chỉ giữ dòng làm đổi sát thương hoặc độ sống sót.
    pub(crate) fn keep_what_matters(list: &mut Vec<Uncounted>) {
        for u in list.iter_mut() {
            u.lines.retain(|l| codex::matters(l));
        }
        list.retain(|u| !u.lines.is_empty());
    }
}

/// Rune nên gắn vào một món. Các danh sách tính theo từng ô, "None" là ô trống.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Runes {
    pub slot: String,
    /// Món đang mặc, hoặc loại đồ của món cố vấn đề nghị (`new_item`).
    pub item: String,
    pub new_item: bool,
    /// Số ô phải mở thêm bằng Artificer's Orb.
    pub add_sockets: u32,
    pub now: Vec<String>,
    pub runes: Vec<String>,
    /// Dòng món đồ có nhờ các rune này.
    pub lines: Vec<String>,
    pub gain: f64,
    #[serde(default)]
    pub results: Results,
    /// Rune khác cũng tốt, để chọn theo giá.
    pub others: Vec<OtherRune>,
    /// Vì sao khuyên và tin tới đâu. None: số đo lưu từ bản cũ.
    #[serde(default)]
    pub reason: Option<Reason>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OtherRune {
    pub name: String,
    pub gain: f64,
}

/// Notable nên gắn lên dây chuyền bằng liquid emotion (anoint). `base` là chỉ số trước khi gắn.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Instil {
    pub item: String,
    /// Notable đang gắn sẽ mất, khi dây chuyền hết chỗ.
    #[serde(default)]
    pub replaces: Option<String>,
    pub base: Snapshot,
    /// Cái đầu nên gắn; các cái sau cũng tốt, để chọn theo giá.
    pub picks: Vec<InstilPick>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InstilPick {
    pub name: String,
    pub lines: Vec<String>,
    /// Dòng PoB không hiểu.
    pub unmeasured: Vec<String>,
    pub emotions: Vec<String>,
    pub gain: f64,
    pub after: Snapshot,
    /// Vì sao khuyên và tin tới đâu. None: số đo lưu từ bản cũ.
    #[serde(default)]
    pub reason: Option<Reason>,
}

/// Spirit còn trống mà PoB không đo được skill nào có ích; `options` chạy được với build, để người chơi tự chọn.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpareSpirit {
    pub free: f64,
    pub options: Vec<SpareSkill>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpareSkill {
    pub name: String,
    pub spirit: f64,
    /// Mô tả trong game.
    pub text: String,
}

/// Một lần uống flask hồi được gì. `uses`: số lần uống ước lượng trong một trận boss, `map`: trong chừng đó giây chạy map (thêm charge từ giết quái).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Heal {
    pub total: f64,
    /// Hồi trong giây đầu.
    pub first: f64,
    pub uses: f64,
    /// Không có khi lưu từ bản app cũ.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub map: Option<f64>,
}

/// Charm chạy được mấy lần trong một trận boss, và trong chừng đó giây chạy map.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Times {
    pub uses: f64,
    pub map: f64,
}

/// Vì sao một flask hoặc charm được chấm như vậy. PoB không đo được chúng nên cố vấn dùng quy tắc
/// (`FLASK` trong runeglass_pob.lua).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Why {
    /// Flask: so lượng hồi.
    #[default]
    Flask,
    /// Build không có máu (hoặc mana) để hồi.
    Useless,
    /// Build chưa miễn nhiễm thứ charm này chặn; `value` là phần trăm tránh được.
    Open,
    /// Kháng còn thiếu; `value` là kháng hiện có.
    Resist,
    Capped,
    Immune,
    /// Ô khác đã có charm cùng loại.
    Dup,
    /// Hiệu ứng riêng của unique không được tính.
    Unique,
    Fine,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Rule {
    pub why: Why,
    pub value: Option<f64>,
    pub now: Option<Heal>,
    pub new: Option<Heal>,
    /// Chỉ có với charm.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub times: Option<Times>,
}

/// Flask hoặc charm nên có; `gain` theo thang riêng, không cộng với trang bị.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FlaskPick {
    #[serde(flatten)]
    pub item: Upgrade,
    #[serde(flatten)]
    pub rule: Rule,
}

/// Unique đáng thử: hơn cả món rare cố vấn đề nghị cho ô đó.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UniquePick {
    #[serde(flatten)]
    pub piece: GearPiece,
    pub name: String,
    /// Dòng PoB không hiểu: món có thể hơn hoặc kém con số đo được.
    #[serde(default)]
    pub unmeasured: Vec<String>,
    /// Món có nhiều phiên bản; `piece.mods` là phiên bản đã đo.
    #[serde(default)]
    pub variants: bool,
    #[serde(default)]
    pub results: Option<Results>,
    /// Vì sao khuyên và tin tới đâu. None: số đo lưu từ bản cũ.
    #[serde(default)]
    pub reason: Option<Reason>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FlaskKept {
    pub slot: String,
    pub item: String,
    pub why: Why,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Flasks {
    /// Số charm build mang được theo PoB.
    pub charm_slots: u32,
    pub picks: Vec<FlaskPick>,
    pub kept: Vec<FlaskKept>,
}

/// Ba mặt của build, đúng ba kết quả ở `Outcome`: DPS lên boss, dọn quái, chịu đòn.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Axis {
    Dps,
    Clear,
    Hit,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PartKind {
    Support,
    Skill,
    Keystone,
    Notable,
    Unique,
    /// Unique đi cùng keystone, chỉ mạnh khi có cả hai.
    Pair,
    /// Món đang mặc: unique hoặc jewel.
    Item,
    /// Món rare tầm trung cho một ô.
    Rare,
    /// Notable gắn lên dây chuyền.
    Anoint,
}

/// Một thứ làm mặt `axis` mạnh hẳn lên nhưng có thể làm mặt khác yếu đi. Chỉ nêu, không tự áp dụng.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Trade {
    pub kind: PartKind,
    pub name: String,
    pub axis: Axis,
    /// Support hoặc món đồ bị thay.
    #[serde(default)]
    pub from: Option<String>,
    /// Keystone đi kèm (`PartKind::Pair`) và tác dụng của nó.
    #[serde(default)]
    pub with: Option<String>,
    #[serde(default)]
    pub with_lines: Vec<String>,
    /// Đổi support: công dụng được thêm và mất đi (id trong `runeglass_buildgen::codex::purposes`).
    #[serde(default)]
    pub gets: Vec<String>,
    #[serde(default)]
    pub gives: Vec<String>,
    #[serde(default)]
    pub slot: Option<String>,
    #[serde(default)]
    pub place: Option<String>,
    /// Số điểm passive phải chuyển sang, và các node bỏ đi để có số điểm đó.
    #[serde(default)]
    pub points: u32,
    #[serde(default)]
    pub remove: Vec<String>,
    /// Tác dụng game ghi, và các dòng PoB không hiểu.
    #[serde(default)]
    pub lines: Vec<String>,
    #[serde(default)]
    pub unmeasured: Vec<String>,
    #[serde(default)]
    pub variants: bool,
    /// Chỉ số ngay trước khi thử, khi thứ này đo ở bước khác với `Trades::base` (món rare, anoint).
    #[serde(default)]
    pub before: Option<Snapshot>,
    pub after: Snapshot,
    /// Điều kiện cứng bị phạm (`JUDGE.broken`), của món rare và của support thêm điều kiện dùng: có thứ không giảm số nào mà vẫn là đánh đổi vì điều này.
    #[serde(default)]
    pub broken: Vec<String>,
    /// Vì sao khuyên và tin tới đâu. None: số đo lưu từ bản cũ.
    #[serde(default)]
    pub reason: Option<Reason>,
}

/// Thứ build đang dựa vào: bỏ đi thì mặt `axis` sụp, và ba kết quả còn `without` (so với `Trades::base`). Xếp theo mức mất.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Key {
    pub kind: PartKind,
    pub name: String,
    pub axis: Axis,
    #[serde(default)]
    pub without: Outcome,
    #[serde(default)]
    pub slot: Option<String>,
    #[serde(default)]
    pub place: Option<String>,
}

/// Support nên thay ở một skill phụ, đo bằng sát thương của chính skill đó.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SkillFix {
    pub skill: String,
    pub from: String,
    pub to: String,
    #[serde(default)]
    pub lines: Vec<String>,
    pub before: Snapshot,
    pub after: Snapshot,
    /// Vì sao khuyên và tin tới đâu. None: số đo lưu từ bản cũ.
    #[serde(default)]
    pub reason: Option<Reason>,
}

/// Đánh đổi và chìa khoá của build (`TRADE` trong runeglass_pob.lua).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Trades {
    pub picks: Vec<Trade>,
    pub keys: Vec<Key>,
    #[serde(default)]
    pub skills: Vec<SkillFix>,
    pub base: Snapshot,
    /// Với skill cận chiến, support được đo khi áp sát quái: chỉ số gốc ở khoảng cách đó.
    #[serde(default)]
    pub close_base: Option<Snapshot>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Advice {
    pub skill: String,
    #[serde(default)]
    pub direction: Direction,
    /// Hướng build nhận ra trong danh mục (`buildgen::archetype`), rõ nhất đứng đầu.
    #[serde(default)]
    pub archetypes: Vec<Archetype>,
    /// Level gem chính sau các bước, và level cao nhất nhân vật dùng được khi đủ thuộc tính.
    pub gem_level: u32,
    pub gem_level_max: u32,
    /// Chỉ số mở rộng của build gốc (`runeglass_buildscore::Report`).
    pub report: serde_json::Value,
    pub before: Snapshot,
    pub after_free: Snapshot,
    pub after: Snapshot,
    pub steps: Vec<Step>,
    pub slots: Vec<Worn>,
    /// Đồ mặc và jewel.
    pub gear: Vec<Upgrade>,
    #[serde(default)]
    pub runes: Vec<Runes>,
    /// Rune cho các ổ còn trống của đồ đang mặc: gắn được ngay.
    #[serde(default)]
    pub runes_now: Vec<Runes>,
    #[serde(default)]
    pub instil: Option<Instil>,
    #[serde(default)]
    pub spare: Option<SpareSpirit>,
    #[serde(default)]
    pub notices: Vec<Notice>,
    #[serde(default)]
    pub gem_next: Option<GemNext>,
    #[serde(default)]
    pub ambush: Option<Ambush>,
    /// Vòng đánh của skill chính trong build gốc.
    #[serde(default)]
    pub cycle: Option<runeglass_buildgen::lab::Cycle>,
    /// Notable có dòng PoB không đọc được, nên không đề nghị bỏ.
    #[serde(default)]
    pub kept_nodes: Vec<String>,
    #[serde(default)]
    pub assumes: Assumes,
    /// Dòng của các skill đang bật và Ascendancy mà số đo chưa tính tới.
    #[serde(default)]
    pub uncounted: Vec<Uncounted>,
    /// Rune đang gắn mà PoB không hiểu, nên giữ nguyên.
    #[serde(default)]
    pub runes_kept: Vec<String>,
    #[serde(default)]
    pub flasks: Option<Flasks>,
    #[serde(default)]
    pub uniques: Vec<UniquePick>,
    #[serde(default)]
    pub trades: Option<Trades>,
    /// Có khi đang theo guide hoặc build app dựng.
    #[serde(default)]
    pub toward: Option<Toward>,
    /// Thay đổi PoB đo thấy lợi nhưng khác đích: không áp dụng. `off_from` là chỉ số trước bước đầu.
    #[serde(default)]
    pub off_dest: Vec<Step>,
    #[serde(default)]
    pub off_from: Option<Snapshot>,
    /// Bước chưa thử hết vì chạm mức trần thời gian: "support", "passive", "aura", "skill". Trống: đã tìm hết.
    #[serde(default)]
    pub cut: Vec<String>,
    /// Các giả định đã thử lại ở mức thấp và mức cao cho từng câu khuyên.
    #[serde(default)]
    pub tested: Vec<Tested>,
    /// Số giây đã tìm ở phần có mức trần.
    #[serde(default)]
    pub searched: f64,
    /// Support PoB không đo được tác dụng, nên giữ nguyên.
    pub unmeasured: Vec<String>,
    /// Build dựa vào Impale mà PoB chưa tính.
    pub impale: bool,
    /// Số điểm passive chắc chắn còn dư (chưa kể điểm thưởng từ quest).
    pub unspent: u32,
    pub ascendancy_spent: u32,
    /// Số điểm Ascendancy thường có ở level này.
    #[serde(default)]
    pub ascendancy_expected: u32,
    /// Build sau các bước không cần mua đồ.
    #[serde(default)]
    pub xml: Option<String>,
    /// Build kèm cả đồ giả định.
    pub xml_full: String,
}

impl Advice {
    fn settle_reasons(&mut self) {
        for p in self.flasks.iter_mut().flat_map(|f| &mut f.picks) {
            p.item.reason = Some(Reason::rule());
        }
        let trades = self.trades.iter_mut();
        let (mut picks, mut skills) = (Vec::new(), Vec::new());
        for t in trades {
            picks.extend((t.picks.iter_mut()).map(|p| (&mut p.reason, &p.unmeasured[..])));
            skills.extend(t.skills.iter_mut().map(|s| (&mut s.reason, &[][..])));
        }
        // Lý do, và dòng PoB không hiểu mà thẻ của câu đó đã hiện sẵn.
        let all = (self.steps.iter_mut().map(|s| (&mut s.reason, &[][..])))
            .chain(self.gear.iter_mut().map(|g| (&mut g.reason, &[][..])))
            .chain((self.uniques.iter_mut()).map(|u| (&mut u.reason, &u.unmeasured[..])))
            .chain(self.runes.iter_mut().map(|r| (&mut r.reason, &[][..])))
            .chain((self.runes_now.iter_mut()).map(|r| (&mut r.reason, &[][..])))
            .chain(
                (self.instil.iter_mut())
                    .flat_map(|i| i.picks.iter_mut())
                    .map(|p| (&mut p.reason, &p.unmeasured[..])),
            )
            .chain(picks)
            .chain(skills);
        for (reason, shown) in all {
            if let Some(r) = reason {
                r.settle(shown);
            }
        }
    }
}

/// Build của người chơi còn cách "Build đang theo" những gì. `Advice::steps` là các bước đi tới đó.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Toward {
    /// Đích có dùng skill chính của người chơi không; không thì chưa so được support.
    pub same_skill: bool,
    /// Support của đích chưa gắn được, kèm lý do.
    pub later: Vec<Later>,
    /// Số node passive của đích còn chưa cộng sau các bước trên.
    pub nodes_left: u32,
    /// Skill và node Ascendancy của đích mà build chưa có.
    pub skills: Vec<String>,
    pub ascendancy: Vec<String>,
    /// Đồ của đích, theo tên ô của PoB.
    #[serde(default)]
    pub items: Vec<DestItem>,
}

/// Vì sao một support của đích chưa gắn được (`DEST.why_not` trong runeglass_pob.lua).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Later {
    pub name: String,
    pub why: LaterWhy,
    /// Viên cùng Category đang chiếm chỗ.
    #[serde(default)]
    pub with: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LaterWhy {
    /// Chưa đủ level.
    Level,
    /// Cùng Category với viên đang gắn, game không cho đi chung.
    Category,
    /// Hết ô support.
    Full,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DestItem {
    pub slot: String,
    pub unique: Option<String>,
    pub base: String,
    pub lines: Vec<String>,
}

fn dest_items(d: &Dest) -> Vec<DestItem> {
    d.items
        .iter()
        .filter_map(|i| {
            Some(DestItem {
                slot: pob_slot(&i.slot)?.to_string(),
                unique: i.unique.clone(),
                base: i.base.clone(),
                lines: i.lines.clone(),
            })
        })
        .collect()
}

/// `seconds`: mức trần cho gem, passive, aura và skill phụ, chạm trần thì ghi vào `Advice::cut`; trang bị chạy tới khi xong. `dest`: "Build đang theo", nếu có.
pub fn advise(
    engine: &mut Engine,
    xml: &str,
    level: u32,
    aim: &Aim,
    dest: Option<&Dest>,
    seconds: usize,
) -> Result<Advice, EngineError> {
    let Some(dest) = dest else {
        return ask(engine, xml, level, aim, seconds, serde_json::json!({}));
    };
    let items = dest_items(dest);
    let uniques: Vec<&DestItem> = items.iter().filter(|i| i.unique.is_some()).collect();
    let toward = serde_json::json!({ "dest": {
        "skills": dest.skills,
        "nodes": dest.nodes,
        "later": dest.later,
        "uniques": uniques,
    }});
    let mut a = ask(engine, xml, level, aim, seconds, toward)?;
    if let Some(t) = &mut a.toward {
        t.items = items;
    }
    // Chỗ PoB thấy hơn đích, chỉ để tham khảo. Không tính được thì vẫn còn phần chính.
    let xml = a.xml.clone().unwrap_or_else(|| xml.to_string());
    let free = serde_json::json!({ "free_only": true });
    if let Ok(o) = ask(engine, &xml, level, aim, seconds, free) {
        a.unmeasured = o.unmeasured;
        a.kept_nodes = o.kept_nodes;
        a.off_dest = o.steps;
        a.off_from = Some(o.before);
        // Mỗi lượt có mức trần riêng, nên ghi lượt lâu hơn.
        a.searched = a.searched.max(o.searched);
        for stage in o.cut {
            if !a.cut.contains(&stage) {
                a.cut.push(stage);
            }
        }
    }
    Ok(a)
}

fn ask(
    engine: &mut Engine,
    xml: &str,
    level: u32,
    aim: &Aim,
    seconds: usize,
    extra: serde_json::Value,
) -> Result<Advice, EngineError> {
    let known: Vec<u32> = data::graph().nodes.iter().map(|n| n.h).collect();
    let mut req = aim.request(xml);
    req["seconds"] = seconds.into();
    req["support_pool"] = support_pool(level).into();
    req["purposes"] = codex::supports()
        .iter()
        .map(|s| (s.id.clone(), serde_json::json!(s.meaning)))
        .collect::<serde_json::Map<_, _>>()
        .into();
    req["extra_pool"] = extra_pool(level).into();
    req["known_nodes"] = known.into();
    for (k, v) in extra.as_object().into_iter().flatten() {
        req[k] = v.clone();
    }
    let out = engine.call("advise", &req.to_string())?;
    let mut a: Advice = crate::parse(&out)?;
    for f in &mut a.archetypes {
        f.info = archetype::all().iter().find(|x| x.id == f.id).cloned();
    }
    a.ascendancy_expected = ascendancy_points(level) as u32;
    Uncounted::keep_what_matters(&mut a.uncounted);
    a.settle_reasons();
    Ok(a)
}

/// Kết luận theo luật `JUDGE` trong runeglass_pob.lua, dùng chung cho Cố vấn và "Hợp build?".
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Call {
    /// Có kết quả tăng rõ, không kết quả nào giảm quá mức, không phạm điều kiện cứng.
    Better,
    /// Có kết quả tăng rõ nhưng mất mặt khác.
    Trade,
    Same,
    Worse,
}

/// Một món đồ mặc vào một ô của build.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FitSlot {
    /// Tên ô theo PoB, ví dụ "Ring 1", hoặc "Jewel 1234" với ổ jewel trên cây.
    pub slot: String,
    /// Như `Worn::place`.
    #[serde(default)]
    pub place: Option<String>,
    /// Món đang mặc ở ô đó (None = ô trống).
    #[serde(default)]
    pub equipped: Option<String>,
    /// Điểm gộp tăng bao nhiêu, cùng thang với `GearPiece::gain` của cố vấn. Chỉ để xếp thứ tự, kết luận là `call`.
    pub gain: f64,
    pub call: Call,
    /// Điều kiện cứng bị phạm (`JUDGE.broken`): "resist", "attribute", "spirit", "mana", "life", "aim", "charm", "spare", "area", "usage". Thêm
    /// "mana_dry": chỉ đứng được khi Mana còn đầy lúc ăn đòn, mà build đánh liên tục thì thiếu Mana.
    #[serde(default)]
    pub broken: Vec<String>,
    pub after: Snapshot,
    /// Chỉ số mở rộng (`runeglass_buildscore::Report`).
    pub report: serde_json::Value,
    /// Chỉ có với flask và charm.
    #[serde(default)]
    pub rule: Option<Rule>,
}

/// Một dòng của món đồ. `gain`: thiếu dòng này thì kết quả mất nhiều nhất mất bao nhiêu (log).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FitLine {
    pub text: String,
    pub gain: f64,
    /// Thiếu dòng này thì phạm một điều kiện cứng (`JUDGE.broken`).
    #[serde(default)]
    pub must: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ItemFit {
    pub item: String,
    pub direction: Direction,
    pub base: Snapshot,
    pub report: serde_json::Value,
    /// Ô lợi nhất khi mặc món này; `lines` tính cho ô đó.
    #[serde(default)]
    pub best: Option<usize>,
    /// Notable của dây chuyền đang đeo, đã tính như gắn lại lên dây mới.
    #[serde(default)]
    pub instilled: Vec<String>,
    #[serde(default)]
    pub assumes: Assumes,
    pub slots: Vec<FitSlot>,
    pub lines: Vec<FitLine>,
    /// Craft tiếp món này; None với đồ không craft được, flask và charm.
    #[serde(default)]
    pub craft: Option<Craft>,
    /// Kết luận ở ô `best` dựa vào đâu.
    #[serde(default)]
    pub reason: Option<Reason>,
    /// Các giả định đã thử lại ở mức thấp và mức cao cho kết luận này.
    #[serde(default)]
    pub tested: Vec<Tested>,
}

/// Nên thêm dòng nào vào món đồ. `gain` là điểm gộp tăng so với chính món đó, chỉ để xếp thứ tự. Không có tỉ lệ ra vì dữ liệu không có.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Craft {
    /// false: không đoán được món có mấy prefix, suffix từ các dòng game ghi.
    pub known: bool,
    pub magic: bool,
    /// Món đã đủ dòng Crafted (mỗi món một dòng, trừ khi có dòng cho thêm), nên không gợi ý essence.
    pub crafted: bool,
    /// Số chỗ còn trống (đồ magic tính theo giới hạn khi lên rare), đã tính dòng thêm hoặc bớt chỗ.
    pub prefix: u32,
    pub suffix: u32,
    pub lines: Vec<CraftLine>,
    pub essences: Vec<CraftEssence>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CraftLine {
    /// "Prefix" hoặc "Suffix".
    pub kind: String,
    pub text: String,
    pub gain: f64,
}

/// Essence chắc chắn thêm dòng `text`. `worst`: có với Perfect Essence, mức giảm nặng nhất của một kết quả khi dòng tốt bị bỏ (0 khi
/// không khả năng nào giảm quá mức); `gain` khi đó là trung bình.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CraftEssence {
    pub name: String,
    pub text: String,
    pub gain: f64,
    #[serde(default)]
    pub worst: Option<f64>,
}

/// Món đồ (chữ Ctrl+C của game) có hợp build không, theo cùng hướng và cách chấm với `advise`.
pub fn item_fit(
    engine: &mut Engine,
    xml: &str,
    item: &str,
    aim: &Aim,
) -> Result<ItemFit, EngineError> {
    let mut req = aim.request(xml);
    req["item"] = item.into();
    let mut fit: ItemFit = crate::parse(&engine.call("item_fit", &req.to_string())?)?;
    if let Some(r) = &mut fit.reason {
        r.settle(&[]);
    }
    Ok(fit)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_chosen_boss_sends_its_own_resistances() {
        let mut aim = Aim::default();
        assert!(aim.request("")["boss"].is_null());
        aim.boss = "DemonClawBoss".into();
        let sent = &aim.request("")["boss"];
        assert_eq!(sent["name"], "The Arbiter of Ash");
        let raw: serde_json::Value =
            serde_json::from_str(include_str!("../../buildgen/data/codex/bosses.json")).unwrap();
        let ash = raw["items"]
            .as_array()
            .unwrap()
            .iter()
            .find(|b| b["id"] == "DemonClawBoss")
            .unwrap();
        for e in ["fire", "cold", "lightning", "chaos"] {
            assert_eq!(sent["resist"][e].as_f64(), ash["resist"][e].as_f64(), "{e}");
        }
        // Boss không còn trong từ điển: về mức chung.
        aim.boss = "Gone".into();
        assert!(aim.request("")["boss"].is_null());
    }

    #[test]
    fn a_note_saved_by_an_older_version_still_reads() {
        let b: BossResist = serde_json::from_str(r#"{"resist":11,"dps":2,"pob":1}"#).unwrap();
        assert_eq!((b.pob_resist, b.chosen), (50.0, None));
    }

    #[test]
    fn missing_settings_mean_the_default_direction() {
        // Cài đặt của bản cũ chưa có mục này, hoặc chỉ có vài trường.
        assert_eq!(serde_json::from_str::<Aim>("{}").unwrap(), Aim::default());
        let a: Aim = serde_json::from_str(r#"{"damage":"Chaos","fight":"clear"}"#).unwrap();
        assert_eq!((a.damage.as_str(), a.style.as_str()), ("Chaos", "auto"));
        assert_eq!((a.weight(), a.clear()), (0.5, 0.7));
    }

    #[test]
    fn reads_what_the_lua_side_sends() {
        let s: Step = serde_json::from_str(
            r#"{"kind":"support_add","to":"Heft","after":{"dps":1,"ehp":2,"life":3,"energy_shield":0,"mana":0,"armour":0,"evasion":0,"fire":0,"cold":0,"lightning":0,"chaos":0,"hit":4}}"#,
        )
        .unwrap();
        assert!(matches!(s.change, Change::SupportAdd { ref to, socket: 0 } if to == "Heft"));
        assert_eq!(s.after.hit, 4.0);
        let u: Upgrade = serde_json::from_str(
            r#"{"slot":"Belt","base":"Plate Belt","implicit":[],"mods":["+149 to maximum Life"],"kind":"Belt","gain":0.2,"dps_gain":0,"hit_gain":0.1,"replaces":"Old Belt"}"#,
        )
        .unwrap();
        assert_eq!(u.piece.kind, "Belt");
        assert_eq!(u.replaces.as_deref(), Some("Old Belt"));
        let r: Runes = serde_json::from_str(
            r#"{"slot":"Boots","item":"Old Boots","new_item":false,"add_sockets":1,"now":["None"],"runes":["Iron Rune"],"lines":["+14% to Fire Resistance"],"gain":0.03,"results":{"before":{"hit":5},"after":{"hit":6,"hits":{"Fire":6,"Chaos":null},"lowest":["Fire"]}},"others":[{"name":"Body Rune","gain":0.02}]}"#,
        )
        .unwrap();
        assert_eq!((r.now[0].as_str(), r.others.len()), ("None", 1));
        assert_eq!(
            (r.results.before.hit, r.results.after.hit),
            (Some(5.0), Some(6.0))
        );
        assert_eq!(r.results.after.hits["Chaos"], None);
        let f: Flasks = serde_json::from_str(
            r#"{"charm_slots":2,"kept":[{"slot":"Charm 2","item":"X","why":"immune"}],"picks":[{"slot":"Flask 1","base":"Ultimate Life Flask","implicit":[],"mods":["Instant Recovery"],"kind":"Life Flask","gain":0.4,"dps_gain":0,"hit_gain":0,"why":"flask","new":{"pool":"life","total":460,"first":460,"uses":10,"full":2000}}]}"#,
        )
        .unwrap();
        assert_eq!(f.kept[0].why, Why::Immune);
        assert_eq!(f.picks[0].item.piece.kind, "Life Flask");
        assert_eq!(f.picks[0].rule.new.unwrap().first, 460.0);
        let snap = r#"{"dps":1,"ehp":2,"life":3,"energy_shield":0,"mana":0,"armour":0,"evasion":0,"fire":0,"cold":0,"lightning":0,"chaos":0,"area":4}"#;
        let t: Trades = serde_json::from_str(&format!(
            r#"{{"base":{snap},"keys":[{{"kind":"item","name":"X","axis":"hit","slot":"Belt"}}],"picks":[{{"kind":"support","name":"Chain III","from":"Heft","axis":"clear","lines":["Chains"],"after":{snap}}}]}}"#
        ))
        .unwrap();
        let n: Vec<Notice> = serde_json::from_str(
            r#"[{"kind":"idle","name":"Jagged Edge","need":"Impale","spirit":27},{"kind":"rage","name":"X","slot":"Jewel 1","line":"Gain 1 Rage on Melee Hit"}]"#,
        )
        .unwrap();
        assert!(matches!(&n[0], Notice::Idle { need, .. } if need == "Impale"));
        assert!(matches!(&n[1], Notice::Rage { place: None, .. }));
        assert_eq!((t.keys[0].axis, t.picks[0].axis), (Axis::Hit, Axis::Clear));
        assert_eq!((t.picks[0].after.area, t.close_base.is_none()), (4.0, true));
    }
}
