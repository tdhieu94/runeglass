export type Game = "poe1" | "poe2";

export interface Affix {
  kind: "prefix" | "suffix" | "implicit" | "unique" | "other";
  name?: string;
  tier?: number;
}

export interface ModLine {
  text: string;
  template: string;
  values: number[];
  kind: string;
  /** Khoảng roll [min, max] cho từng giá trị (chỉ khi sao chép bản nâng cao). */
  ranges?: [number, number][];
  affix?: Affix;
}

export interface ParsedItem {
  game: Game;
  item_class: string;
  rarity: string;
  name: string;
  base_type: string;
  item_level: number | null;
  quality: number | null;
  stack_size: [number, number] | null;
  gem_level: number | null;
  corrupted: boolean;
  unidentified: boolean;
  mirrored: boolean;
  influences: string[];
  /** Chỉ số game tính sẵn (DPS, giáp); chỉ gửi lại cho Rust. */
  props: Record<string, number>;
  mods: ModLine[];
}

export interface StatFilter {
  id: string;
  label: string;
  value: number;
  min: number | null;
  enabled: boolean;
  /** Vị trí các dòng mod gộp vào bộ lọc này. */
  lines: number[];
  weight: number;
}

export interface PriceCheckEvent {
  item: ParsedItem;
  filters: StatFilter[];
  is_map: boolean;
  danger: number[];
  worth: Worth | null;
}

/** Dòng nào đáng tiền, dòng nào là rác (`crates/trade/src/worth.rs`). */
export interface Worth {
  verdict: "keep" | "check" | "junk";
  good: number;
  /** Cùng thứ tự với `ParsedItem.mods`. */
  marks: (LineMark | null)[];
  missing: "speed" | "damage" | null;
  mixed: boolean;
  low_level: boolean;
}

export type LineMark = { kind: "good" } | { kind: "low"; keep: number } | { kind: "junk" };

export interface Listing {
  amount: number;
  currency: string;
  indexed: string | null;
  icon: string | null;
  item_level: number | null;
  seller: string | null;
}

export interface SearchResult {
  total: number;
  listings: Listing[];
  icon: string | null;
  trade_url: string;
  /** Dòng đã bỏ vì không có món nào đủ mọi dòng. */
  dropped: string[];
  estimate: { value: number; primary: string; secondary: string | null; rate: number | null } | null;
}

/** Hướng build người chơi chọn (crates/pobengine/src/advise.rs, `Aim`). */
export interface BuildAim {
  goal: "balanced" | "offence" | "defence";
  damage: string;
  style: string;
  fight: "both" | "clear" | "boss";
  /** `id` trong bosses.json; rỗng là chưa chọn. */
  boss: string;
}

export interface Settings {
  build_aim: BuildAim;
  league_poe1: string;
  league_poe2: string;
  price_api_url: string;
  language: string;
  client_log_enabled: boolean;
  client_log_poe1: string;
  client_log_poe2: string;
  trade_notify: boolean;
  map_danger_poe1: string[];
  map_danger_poe2: string[];
  show_dock: boolean;
  mod_tiers: boolean;
  item_fit_auto: boolean;
  pob_keep_warm: boolean;
  ui_zoom: number;
  price_key: string;
  hideout_key: string;
  wiki_key: string;
  data_update: boolean;
}

export interface TradeRequest {
  item: string;
  price: string | null;
  league: string;
  stash_tab: string | null;
  left: number | null;
  top: number | null;
}

export interface Whisper {
  game: Game;
  time: string;
  incoming: boolean;
  player: string;
  message: string;
  trade: TradeRequest | null;
}

export interface PriceRef {
  primary: string;
  value: number;
  secondary: string | null;
  secondary_value: number | null;
  confidence: number;
  category: string;
  updated_at: string;
  source: string;
}

export interface HistoryEntry {
  at: number;
  game: Game;
  name: string;
  base_type: string;
  rarity: string;
}

export interface League {
  id: string;
  text: string;
}

export interface WatchView {
  id: string;
  game: Game;
  name: string;
  base_type: string;
  rarity: string;
  item_class: string;
  added_at: number;
  added_value: number | null;
  primary: string | null;
  current: PriceRef | null;
  change_pct: number | null;
}

export interface UpdateInfo {
  current: string;
  available: string | null;
  notes: string | null;
}

export interface RateRow {
  name: string;
  value: number;
  secondary_value: number | null;
  confidence: number;
}

export interface RateBoard {
  league: string;
  primary: string;
  secondary: string | null;
  updated_at: string;
  source: string;
  rows: RateRow[];
}

/** Chữ có hai ngôn ngữ trong file dữ liệu. */
export type LocalText = { vi: string; en: string };

export interface ContentItem {
  name: string;
  /** Số món cần. */
  qty?: number;
  /** Dùng được khoảng mấy lượt. */
  uses?: number;
  /** Giá ghi lại trong tài liệu, cho món không có trên Currency Exchange. */
  seen?: number;
  rare: boolean;
  optional: boolean;
}

export interface ContentHourly {
  way: LocalText;
  div: number;
  cost: string;
}

export interface AtlasNodeRef {
  name: string;
  pick: LocalText | null;
}

export interface ContentLink {
  name: string;
  url: string;
}

export interface ContentSetup {
  kind: "atlas" | "master" | "tablet" | "waystone" | "hero";
  /** Dữ liệu game, trang hướng dẫn, AI suy ra, hoặc chưa có nguồn. */
  basis: "game" | "guide" | "guess" | "none";
  text: LocalText;
  nodes: AtlasNodeRef[];
  sources: ContentLink[];
}

export interface ContentAtlas {
  tree: LocalText[];
  path: AtlasNodeRef[];
  leagues: { name: LocalText; where: LocalText }[];
  masterRules: LocalText[];
  masters: { name: string; unlock: LocalText; steps: LocalText; good: LocalText; options: { name: string; effect: LocalText }[] }[];
  tabletRules: LocalText[];
  tabletLines: { want: LocalText; line: string }[];
  uniqueTablets: { name: string; effect: LocalText }[];
  waystone: LocalText[];
  sources: ContentLink[];
  nodes: Record<string, { effect: LocalText; needs: LocalText | null }>;
}

export interface ContentEntry {
  id: string;
  group: "map" | "league" | "trial" | "boss";
  level: "easy" | "medium" | "hard";
  name: LocalText;
  start: LocalText;
  steps: LocalText[];
  cost: ContentItem[];
  costNote: LocalText | null;
  sells: ContentItem[];
  setup: ContentSetup[];
  tip: LocalText | null;
  risk: LocalText | null;
  hourly: ContentHourly[];
  url: string | null;
}

export interface ContentBoss {
  name: string;
  keys: ContentItem[];
  from: LocalText;
  drops: ContentItem[];
  hourly: ContentHourly[];
  url: string | null;
}

/** Nội dung file poe2_content.json. */
export interface ContentBook {
  version: string;
  checked: string;
  hourlyFrom: { name: string; url: string; date: string };
  route: { title: LocalText; text: LocalText; contents: string[] }[];
  basics: LocalText[];
  selling: LocalText[];
  easyToMiss: ContentItem[];
  atlas: ContentAtlas;
  contents: ContentEntry[];
  bosses: ContentBoss[];
}

export interface ContentView {
  guide: ContentBook;
  prices: Record<string, { value: number; thin: boolean }>;
  rates: Record<string, number>;
  league: string;
  source: string;
  updated_at: string;
}

export interface PobGem {
  name: string;
  level: number;
  quality: number;
  enabled: boolean;
  support: boolean;
  game_id?: string | null;
}

export interface PobSkillGroup {
  label: string | null;
  slot: string | null;
  enabled: boolean;
  gems: PobGem[];
}

export interface PobItem {
  slot: string;
  rarity: string;
  name: string;
  base_type: string;
}

export interface PobBuild {
  game: Game;
  level: number;
  class_name: string;
  ascendancy: string | null;
  main_skill: string | null;
  skills: PobSkillGroup[];
  items: PobItem[];
  specs?: { title: string | null }[];
  active_spec?: number;
}

export interface PlannerResult {
  dir: string;
  files: string[];
  missing_nodes: number;
  missing_gems: number;
}

export interface PerfStats {
  memory_mb: number;
  cpu_pct: number | null;
  processes: number;
  pob_mb: number | null;
  windows: number;
}

export type Defence = "armour" | "evasion" | "energy_shield" | "armour_evasion" | "armour_energy_shield" | "evasion_energy_shield";

export interface GenClass {
  name: string;
  ascendancies: string[];
  defence: Defence;
}

export interface GenSkill {
  id: string;
  name: string;
  tags: string[];
  unlock: number;
  fits_class: boolean;
  icon: string;
}

export interface GenAlloc {
  id: string;
  name: string;
  notable: boolean;
  stats: string[];
  level: number;
}

export interface GenBuild {
  class: string;
  ascendancy_id: string;
  ascendancy: string;
  level: number;
  defence: Defence;
  main_skill: GemPick;
  supports: GemPick[];
  passives: GenAlloc[];
  ascendancy_nodes: GenAlloc[];
  keywords: string[];
  /** Aura/buff giữ Spirit đi kèm (chỉ build từ phòng thử). */
  auras?: GemPick[];
  extras?: { gem: GemPick; role: string; gives: string[]; supports: GemPick[]; pace?: Pace }[];
  gear?: GearPiece[];
  weapon?: string;
  /** Phần của skill dùng để tính DPS, ví dụ "Explosion". */
  part?: string;
  kit?: BuildKit;
}

/** Sát thương cả vòng đánh của skill chính (`Cycle` trong crates/buildgen/src/lab.rs). `dps` là 0 khi chưa ghép được. */
export interface SkillCycle {
  dps: number;
  part: string;
  part_dps: number;
  time: number;
  parts: { label: string; dps: number; hits?: number; delay?: number }[];
  uses?: string;
  needs: { label: string; why: string; dps: number }[];
  unsure?: boolean;
  chosen?: string;
}

/** Phần hoàn thiện của build app dựng (`Kit` trong crates/buildgen/src/lab.rs). */
export interface BuildKit {
  jewels: GearPiece[];
  runes: { slot: string; runes: string[]; lines: string[]; others: string[] }[];
  /** Cái đầu được tính vào chỉ số. */
  anoints: { name: string; lines: string[]; emotions: string[]; unmeasured: string[] }[];
  flasks: FlaskPick[];
}

/** Món rare nên tìm cho một ô, dòng quan trọng nhất đứng đầu. */
export interface GearPiece {
  slot: string;
  base: string;
  implicit: string[];
  mods: string[];
  /** Loại đồ theo PoB, để tìm trên trade. */
  kind: string;
  /** Điểm build tăng so với base trắng cùng loại. */
  gain: number;
  /** 0,1 = 10%. */
  dps_gain: number;
  hit_gain: number;
  /** Món đang mặc sẽ thay (chỉ cố vấn). */
  replaces?: string | null;
  /** Notable gần ổ jewel nhất. */
  place?: string | null;
  /** Tên, nếu là unique. */
  name?: string;
  /** Ba kết quả trước và sau khi thay (chỉ cố vấn). */
  results?: Results | null;
  /** Chỉ có với món cố vấn đề nghị. */
  reason?: Reason | null;
}

/** Giá một món tra trên trade; `price` theo đơn vị chính (`primary`). */
export interface GearTrade {
  url: string;
  total: number;
  /** Số dòng phải khớp trên tổng số dòng lọc được. */
  need: number;
  lines: number;
}

export interface GearPrice {
  total: number;
  price: number | null;
  primary: string;
  secondary: string | null;
  rate: number | null;
  loose: boolean;
  trade_url: string;
}

export interface GearPlan {
  buy: string[];
  later: string[];
  total: number;
  left: number;
}

export interface Paid {
  bare: number;
  drink: number;
}

/** Build phòng thử đã dựng sẵn, trong danh sách của một class. */
/** Lối chơi mà build được dựng cho (`Play` trong buildgen). */
export type LabPlay = "boss" | "clear" | "tank" | "cheap";

export interface LabCard {
  index: number;
  /** Người chơi tự dựng từ skill đã chọn. */
  mine?: boolean;
  class: string;
  level: number;
  skill: GemPick;
  auras: GemPick[];
  combo: { gem: GemPick; role: string }[];
  uniques: { slot: string; name: string; base: string; gain: number }[];
  ascendancy: string;
  style: { delivery: string; element: string };
  weapon: string;
  minions: number;
  dps: number;
  ehp: number;
  life: number;
  energy_shield: number;
  shortage: number;
  mana_uptime: number;
  /** Phần thời gian (0 đến 1) đủ Mana, trả nổi Life: không uống flask, và uống đều. Không có khi lúc nào cũng đủ. */
  mana?: Paid | null;
  life_cost?: Paid | null;
  fuel?: Fuel | null;
  /** Skill chính không dùng được lên boss đứng một mình: `dps` là 0. */
  alone?: Alone | null;
  /** Không có trong kho từ bản app cũ. */
  team?: Team | null;
  doubtful: boolean;
  /** Không có là đánh boss. */
  play?: LabPlay;
  /** Ước lượng số bầy quái dọn được mỗi phút. */
  packs?: number;
  /** Đòn lớn nhất chịu được của hệ thấp nhất; không có khi build lưu từ bản app cũ. */
  hit?: number;
  part?: string;
  /** Có khi build thuộc danh mục build soạn sẵn. */
  plan?: { id: string; vi: string; en: string; difficulty: number; note?: { vi: string; en: string } };
  directions?: { id: string; vi: string; en: string }[];
}

export interface EngineInfo {
  version: string;
  files: number;
  bytes: number;
}

export interface EngineStatus {
  installed: EngineInfo | null;
  running: boolean;
  installing: boolean;
}

export interface PobStats {
  dps: number;
  life: number;
  energy_shield: number;
  mana: number;
  ehp: number;
  armour: number;
  evasion: number;
  fire: number;
  cold: number;
  lightning: number;
  chaos: number;
  skill: string | null;
  ascendancy: string | null;
  /** Ước lượng số bầy quái dọn được mỗi phút (chỉ build tự tạo). */
  packs?: number | null;
  /** Đòn lớn nhất chịu được của hệ thấp nhất (chỉ build tự tạo). */
  hit?: number | null;
  /** Chỉ với build app dựng: khi có, `dps` là của cả vòng đánh. */
  cycle?: SkillCycle | null;
  /** Đòn Ambush mở đầu, chỉ với build app dựng. */
  ambush?: AmbushHit | null;
  /** Chỉ với build app dựng. */
  assumes?: Assumes | null;
}

export interface GemPick {
  id: string;
  name: string;
  text: string;
  unlock: number;
  icon: string;
}

export interface CharLevel {
  game: Game;
  character: string;
  class: string;
  level: number;
}

export interface GuideArea {
  id: string;
  name: string;
  level: number;
  safe: boolean;
}

/** auto = log báo xong, likely = mới thấy gặp boss, done/undone = người chơi tự chọn. */
export type QuestMark = "auto" | "likely" | "done" | "undone";

export type Follow = "none" | "book" | "plan";

/** Build đang theo khác class hoặc Ascendancy với build đã nhập (hoặc nhân vật đang chơi). */
export interface Clash {
  kind: "class" | "ascendancy";
  goal: string;
  yours: string;
}

export interface GuideState {
  /** "Build đang theo": chỉ `book` hoặc `plan` tương ứng có giá trị. */
  follow: Follow;
  plan: GenBuild | null;
  /** Đồ của `plan`, cùng dạng với đồ trong guide. */
  plan_items: GuideBookItem[];
  /** Tên guide đã nhập và build app dựng đã lưu, kể cả khi không theo. */
  saved_book: string | null;
  saved_plan: string | null;
  clash: Clash | null;
  character: CharLevel | null;
  area: GuideArea | null;
  /** Khu vực cốt truyện nhân vật hiện tại đã vào. */
  visited: string[];
  /** Trạng thái quest của nhân vật hiện tại, theo id. */
  quests: Record<string, QuestMark>;
  visible: boolean;
  /** Khung đang ở chế độ di chuyển (nhận chuột). */
  moving: boolean;
  /** Build guide nhiều giai đoạn đang theo. */
  book: GuideBook | null;
  /** Giai đoạn đã ghim; null = tự chọn theo act. */
  pinned: number | null;
  clock: GuideClock;
}

/** Đồng hồ act đọc từ giờ ghi trong Client.txt. */
export interface GuideClock {
  times: { secs: number[]; done: boolean };
  /** Giờ của dòng log gần nhất (giây, giờ máy). */
  last: number | null;
}

export interface TreeStep {
  h: number;
  name: string;
  kind: string;
  stats: string[];
}

/** Điểm passive kế tiếp theo guide (lệnh guide_tree). */
export interface TreePlan {
  exact: boolean;
  taken: number[];
  next: TreeStep[];
  next_asc: TreeStep[];
  drop: TreeStep[];
  done: number;
  total: number;
  unknown: number;
  ascendancy_id: string | null;
}

export interface GuideBookGem {
  id: string;
  name: string;
  icon: string;
}

export interface GuideBookSkill extends GuideBookGem {
  note: string | null;
  supports: GuideBookGem[];
}

export interface GuideBookNode {
  id: string;
  name: string;
  kind: "notable" | "keystone" | "ascendancy";
}

export interface GuideBookItem {
  slot: string;
  unique: string | null;
  base: string;
  lines: string[];
  from: number | null;
}

export interface GuideBookStage {
  title: string;
  acts: number[];
  endgame: boolean;
  /** [từ, đến] khi guide chia giai đoạn theo level; guide nhập từ bản cũ không có. */
  levels?: [number, number] | null;
  skills: GuideBookSkill[];
  passive_ids: string[];
  key_nodes: GuideBookNode[];
  items: GuideBookItem[];
}

export interface GuideBook {
  title: string;
  author: string;
  link: string;
  ascendancy: string;
  stages: GuideBookStage[];
  unknown: number;
}

export interface MapRun {
  game: Game;
  id: string;
  name: string;
  level: number;
  seed: number;
  started: number;
  last: number;
  in_map: number;
  entries: number;
}

export interface MapsView {
  game: Game;
  runs: MapRun[];
  idle_by_day: [string, number][];
  active: MapRun | null;
  active_since: number | null;
}

export interface Sheet {
  name: string;
  file: string;
  kind: "image" | "text";
  data: string;
}

/** Gói dữ liệu game tải lúc chạy (datapack.rs). */
export interface DataStatus {
  active: string[];
  pending: string[];
  checked: number;
  error: string | null;
  versions: DataVersion[];
}

export interface DataVersion {
  key: string;
  version: string;
  downloaded: boolean;
  next: string | null;
}

export type FilterStage = "leveling" | "early_maps" | "mid_maps" | "endgame";
export type Strictness = "relaxed" | "normal" | "strict";

/** Loot filter riêng của Runeglass (crates/trade/src/loot.rs). */
export interface LootView {
  levels: Strictness[] | null;
  stages: { stage: FilterStage; from: number; to: number }[];
  legend: { from: number; text: string; border: string; back: string }[];
}

export interface LootBuilt {
  path: string;
  version: string;
  league: string | null;
  updated_at: string | null;
}

export interface FilterAutoBuilt {
  game: Game;
  path: string;
  version: string | null;
}

/** Mana hoặc Life khi đánh liên tục (`MANA`, `LIFE` trong runeglass_pob.lua): tốn, hồi, và phần từ flask đang đeo mỗi giây (mỗi lần hồi `each`, uống `uses` lần trong trận `fight` giây); `bare`, `uptime`: phần thời gian trả nổi
 * khi không uống flask và khi uống đều, 0 đến 1. */
export interface Upkeep {
  cost: number;
  supply: number;
  flask: number;
  each: number;
  uses: number;
  fight: number;
  bare: number;
  uptime: number;
}

/** Chỗ yếu của build (crates/buildscore). */
export type Finding =
  | { kind: "resist"; element: "fire" | "cold" | "lightning"; value: number; missing: number }
  | ({ kind: "mana" } & Upkeep)
  | ({ kind: "life" } & Upkeep)
  | { kind: "spirit"; over: number }
  | { kind: "attribute"; attr: "str" | "dex" | "int"; have: number; need: number }
  | { kind: "recovery" }
  | { kind: "empty_slot"; slot: string };

// Món đồ Ctrl+D có hợp build không: PoB chấm theo hướng build như cố vấn (pobengine::advise::item_fit).
export type FitWarning =
  | { kind: "resist"; element: string; from: number; to: number }
  | { kind: "attribute"; attr: string; have: number; need: number }
  | { kind: "spirit"; over: number };

export interface FitSlot {
  slot: string;
  /** Notable gần ổ jewel nhất. */
  place: string | null;
  equipped: string | null;
  /** Cùng thang với `GearPiece.gain` của cố vấn, chỉ để xếp thứ tự. */
  gain: number;
  /** Điều kiện cứng bị phạm (`JUDGE.broken` trong runeglass_pob.lua). */
  broken: ("resist" | "attribute" | "spirit" | "mana" | "life" | "mana_dry" | "aim" | "charm" | "spare" | "area" | "usage")[];
  after: AdviceStats;
  /** `trade`: có kết quả tăng rõ nhưng mất mặt khác. */
  verdict: "upgrade" | "trade" | "same" | "worse";
  warnings: FitWarning[];
  /** So với món cố vấn đang tìm cho ô này. */
  want: { lines: { text: string; ok: boolean }[]; hits: number; wanted: boolean } | null;
  /** Chỉ có với flask và charm: chấm theo quy tắc vì PoB không đo được. */
  rule: FlaskRule | null;
}

/** Nên thêm dòng nào vào món đồ (`Craft` trong crates/pobengine/src/advise.rs); `gain` so với chính món đó, chỉ để xếp thứ tự. */
export interface Craft {
  known: boolean;
  magic: boolean;
  /** Đã đủ dòng Crafted, nên không gợi ý essence. */
  crafted: boolean;
  prefix: number;
  suffix: number;
  lines: { kind: "Prefix" | "Suffix"; text: string; gain: number }[];
  /** `worst` chỉ có với Perfect Essence: khi dòng tốt nhất bị bỏ. */
  essences: { name: string; text: string; gain: number; worst: number | null }[];
}

export interface ItemFit {
  item: string;
  aim: BuildAim;
  direction: BuildDirection;
  base: AdviceStats;
  slots: FitSlot[];
  best: number | null;
  /** Notable của dây chuyền đang đeo, đã tính như gắn lại lên dây mới. */
  instilled: string[];
  assumes: Assumes;
  /** `must`: thiếu dòng này thì phạm một điều kiện cứng. */
  lines: { text: string; gain: number; must: boolean }[];
  craft: Craft | null;
  /** Kết luận ở ô `best` dựa vào đâu. */
  reason: Reason | null;
  tested: Tested[];
  /** Cố vấn đã xem build này theo hướng đang chọn. */
  advised: boolean;
}

// Cố vấn cho build đã import (crates/pobengine/src/advise.rs).
/** `hit`: mức chịu đòn, chỉ để so với nhau. `uptime`, `uptime_bare`: phần thời gian đủ mana khi uống flask đều và khi không uống, 0 đến 1.
 * `shares`: phần của từng hệ trong DPS. `clear`: ước lượng tốc độ dọn quái, chỉ để so với nhau. */
/** Đòn Ambush app tính thêm (`AMBUSH` trong runeglass_pob.lua); `dps` là DPS lên boss khi tính cả đòn đó. */
export interface AmbushHit {
  skill: string;
  cooldown: number;
  /** Đánh boss thì mấy giây một đòn (hồi chiêu và thời gian trong Stealth); 0 khi số đo lưu từ bản cũ. */
  every: number;
  resets: boolean;
  hit: number;
  normal: number;
  darkness: number;
  /** `darkness` là mức đầy, cao hơn phần chắc chắn có (`Assumes.darkness`). */
  full: boolean;
  shades: number;
  dps: number;
  /** Lúc bật Eclipse (`Eclipse` trong crates/pobengine/src/advise.rs). Không nằm trong `dps`. */
  eclipse?: { skill: string; seconds: number; hit: number; dps: number; glory: number; again?: number | null } | null;
}

/** Kháng của boss đang tính. `resist`: mức chung; `pob_resist`: mức mặc định của Path of Building; `standard`: Path of Building đang đặt là boss thường. */
export interface BossResist {
  resist: number;
  dps: number;
  pob: number;
  pob_resist: number;
  standard: boolean;
  /** Hệ người chơi tự nhập trong Path of Building. */
  typed: string[];
  /** Boss người chơi chọn. `resist` null: chưa có đủ số. */
  chosen: { name: string; resist: Record<"fire" | "cold" | "lightning" | "chaos", number> | null } | null;
}

/** Giả định trong số đo vì chưa đo được trong game (`Assumes` trong crates/pobengine/src/advise.rs). `without`: DPS khi không có Purple Flame nào. */
export interface Assumes {
  mana?: Upkeep | null;
  /** Skill tốn Life khi đánh. */
  life?: Upkeep | null;
  /** Đòn lớn nhất chịu được khi Mana đầy lúc ăn đòn (số đang hiện) và khi Mana cạn. `short`: uống flask đều vẫn thiếu Mana. `later`: của build sau khi làm hết lời khuyên. */
  mana_full?: { hit: number; dry: number; short: boolean; later: boolean } | null;
  boss?: BossResist | null;
  /** Mức phạt kháng theo khu, khu coi như cùng level nhân vật. `unsure`: mức nếu tính theo Act. */
  penalty?: { level: number; value: number; next_level: number; next: number; unsure?: number | null } | null;
  /** Đòn Ambush coi như có `full` Darkness; chắc chắn có `sure`. */
  darkness?: { by: string; full: number; sure: number; hit: number; sure_hit: number; dps: number; sure_dps: number } | null;
  flames: { skill: string; count: number; dps: number; without: number; kept?: number | null } | null;
  shades: { counted: number; limit: number; blocked?: string | null } | null;
  stealth?: { skill: string } | null;
  /** Dòng "if Empowered" khi chỉ `share` (0 đến 1) số đòn là Empowered. 0: chưa tính được tỉ lệ, không cộng. */
  empowered?: { names: string[]; share: number } | null;
  /** Inexorable Critical: bao lâu mới chí mạng một lần (null: không bao giờ), % tăng tỉ lệ chí mạng trung bình trên mức tối đa `most`. */
  crit_ramp?: { support: string; seconds?: number | null; inc: number; most: number; less: number } | null;
  /** Support thêm điều kiện dùng vào skill chính. `counted`: số coi như lúc nào cũng đủ điều kiện; không thì số là khi không gắn chúng. */
  usage?: { names: string[]; counted: boolean } | null;
  /** Trạng thái chỉ có `share` (0 đến 1) thời gian; các số là trung bình theo phần đó. Chỉ có với build app dựng. */
  states?: { var: string; share: number }[];
  openers?: (Pace & { skill: string })[];
  fuel?: Fuel | null;
  alone?: Alone | null;
  minions?: Team | null;
  killed?: boolean;
  /** Skill tiêu charge flask: mỗi lần dùng tiêu `eaten`, trận `fight` giây đủ cho `uses` lần, tức `share` số lần dùng. `needed`: hết charge thì không dùng được skill. */
  fed?: { names: string[]; share: number; uses: number; eaten: number; fight: number; needed: boolean } | null;
  /** Support chưa biết nhóm (Category), coi như gắn chung được với viên khác. */
  category?: string[];
}

/** Nhịp bấm một skill phụ (`Pace` trong crates/buildgen/src/lab.rs). Không có `every`: đánh boss thì không nên bấm. */
export interface Pace {
  every?: number;
  /** Phần thời gian đánh mất vì bấm nó, 0 đến 1. */
  busy?: number;
  /** Vì sao không dùng được lên boss đứng một mình: "cull", "corpse". */
  alone?: string;
  /** Nhịp lúc chạy map, khi khác lúc đánh boss. */
  map?: number;
}
/** Charge, Infusion mà skill chính tiêu (`Fuel` trong crates/buildgen/src/lab.rs). */
export interface Fuel {
  kinds: {
    kind: string;
    /** Phần thời gian có cái để tiêu, 0 đến 1: đánh boss, và chạy map. */
    share: number;
    hunt?: number;
    ticked?: boolean;
    sources?: { skill: string; every: number; gain: number; busy?: number; timed?: boolean }[];
    blocked?: { skill: string; why: string }[];
  }[];
  required?: boolean;
  none?: string;
  without?: number;
  barrage?: number;
  mark?: number;
  /** Freezing Mark, Voltaic Mark: buff có bao nhiêu phần thời gian (`MarkBuff` trong crates/buildgen/src/lab.rs). */
  marks?: { skill: string; state: string; share: number; hunt?: number; every?: number; gap?: number; never?: boolean }[];
  /** Mana Tempest (`Storm` trong crates/buildgen/src/lab.rs). Build của người chơi chỉ có `base`, `grow`, `dry`, `attacks`. */
  storm?: { skill: string; share?: number; hunt?: number; every?: number; hold?: number; drain?: number; never?: boolean; base?: number; grow?: number; dry?: number; attacks?: boolean };
  /** "Barrage", "Mark", "Freeze", "Electrocute", "Storm": DPS đang hiện cộng skill này cho mọi đòn. */
  once?: string[];
  /** Build của người chơi: DPS theo ô đã tích trong PoB. */
  counted?: boolean;
}
/** Đội đệ của skill chính (`ASSUME.minions` trong runeglass_pob.lua). */
export interface Team {
  /** Đệ tạm thời thì là số con có mặt trung bình. */
  count: number;
  /** Đếm bằng cách nào: "spirit", "typed", "pack", "one", "fire", "swarm", "unknown". */
  how: string;
  cost?: number;
  spirit?: number;
  source?: string;
  rate?: number;
  lasts?: number;
  limit?: number;
  /** Phép tạo đệ bắn theo loạt: mỗi loạt mấy con. */
  burst?: number;
  /** Phần thời gian đệ có mặt (0 đến 1). */
  up: number;
  lives?: number;
  revive?: number;
  undying?: boolean;
  full: number;
  dps: number;
  each: number;
  life?: number;
  hit?: number;
  skill: string;
  commanded?: boolean;
  commands?: string[];
}
export interface Alone {
  skill: string;
  why: string;
  counted?: boolean;
}

/** Ba kết quả của build (`RESULT` trong runeglass_pob.lua), và né, chặn, EHP để riêng. */
export interface Outcome {
  /** DPS lên boss khi đánh lâu, đã trừ lúc thiếu Mana hoặc không trả nổi Life: uống flask đều, và không uống. */
  boss: number;
  boss_bare: number;
  /** Số đệ đang tính, chỉ có khi skill chính gọi đệ. */
  minions?: number | null;
  /** Đòn lớn nhất chịu được của từng hệ; null là miễn nhiễm. */
  hits: Record<string, number | null>;
  hit: number | null;
  /** `hit` khi Mana đã cạn; chỉ có khi Mana đỡ đòn mà đánh liên tục thiếu Mana. */
  hit_dry?: number | null;
  /** Các hệ có số thấp nhất đó. */
  lowest: string[];
  /** Số bầy mỗi phút, ước lượng. */
  packs: number;
  evade: number;
  block: number;
  ehp: number;
}
export interface Results {
  before: Outcome;
  after: Outcome;
}
export type AdviceStats = Omit<PobStats, "cycle" | "ambush" | "assumes"> & {
  result: Outcome;
  uptime: number;
  uptime_bare: number;
  /** Life tốn khi đánh liên tục; null khi skill không tốn Life. */
  life_use?: Upkeep | null;
  attribute_lack: number;
  shares: Record<string, number>;
  dot: number;
  crit: number;
  crit_effect: number;
  targets: number;
  /** Vùng ảnh hưởng của skill, 0 khi không có. */
  area: number;
  /** DPS cả vòng đánh, 0 khi skill chỉ có một phần. `dps` là số của Path of Building. */
  cycle: number;
  /** Sát thương đòn Ambush, 0 khi build không mở đầu bằng Ambush. */
  ambush: number;
  move: number;
};
/** Vì sao khuyên và tin tới đâu (crates/pobengine/src/reason.rs). `lines`: phần tạo ra thay đổi, `gain` là log và bằng 0 khi không đo riêng.
 * `missing`, `lost`: dòng số đo chưa tính của thứ mới và của thứ bị thay. `flips`: mức của giả định làm câu khuyên không còn đúng, `other` là
 * support app chọn ở mức đó. `rests`: giả định không có khoảng để thử. */
export interface Reason {
  trust: "measured" | "assumed" | "unsure";
  basis: "measured" | "rule" | "guide";
  lines: { text: string; on: BuildAxis | null; gain: number; need: string | null }[];
  missing: string[];
  lost: string[];
  /** Mặt trái và giới hạn khi dùng của thứ mới mà số đo chưa tính. */
  drawbacks: string[];
  rests: string[];
  flips: { id: string; value: number; other: string | null; limits: string[] }[];
  /** Trạng thái của quái đang tích sẵn trong Path of Building mà build không chắc tự gây ra được. */
  ticked: string[];
}
/** Khoảng đã thử của một giả định. */
export interface Tested {
  id: string;
  low: number;
  high: number;
  chosen: number;
}
export type AdviceStep = { after: AdviceStats; reason: Reason | null } & (
  | { kind: "gem_level" | "gem_quality"; gem: string; from: number; to: number }
  | { kind: "support"; from: string; to: string }
  | { kind: "support_add"; to: string; socket: number }
  | { kind: "passive"; add: string[]; remove: string[] }
  | { kind: "aura"; to: string; spirit: number }
  | { kind: "skill"; to: string; role: string }
);

export interface ArchetypeText {
  name: string;
  want: string;
  avoid?: string | null;
}
/** Hướng build trong danh mục (crates/buildgen/data/poe2_archetypes.json). */
export interface AdviceArchetype {
  id: string;
  nodes: number;
  info: { group: "delivery" | "mechanic" | "defence" | "stacking"; vi: ArchetypeText; en: ArchetypeText; pob?: "part" | "none" | null } | null;
}

/** Hướng đang theo (`type`, `style`) và hướng nhận ra từ build. */
export interface BuildDirection {
  type: string | null;
  style: string | null;
  seen_type: string | null;
  seen_style: string | null;
  clear: number;
}

/** Đồ cố vấn đang đề nghị tìm, còn giữ từ lần xem gần nhất. */
export interface GearWants {
  level: number;
  gear: GearPiece[];
  flasks: FlaskPick[];
}

/** Một lần uống flask: hồi trong giây đầu, tổng, và số lần uống ước lượng trong một trận boss (`uses`), trong chừng đó giây chạy map (`map`). */
export interface Heal {
  total: number;
  first: number;
  uses: number;
  map?: number | null;
}

/** Vì sao flask hoặc charm được chấm như vậy (`Why` trong crates/pobengine/src/advise.rs). */
export interface FlaskRule {
  why: "flask" | "useless" | "open" | "resist" | "capped" | "immune" | "dup" | "unique" | "fine";
  value: number | null;
  now?: Heal | null;
  new: Heal | null;
  /** Chỉ có với charm: chạy được mấy lần. */
  times?: { uses: number; map: number } | null;
}
export type FlaskPick = GearPiece & FlaskRule;
export interface Flasks {
  charm_slots: number;
  picks: FlaskPick[];
  kept: { slot: string; item: string; why: FlaskRule["why"] }[];
}

/** Build còn cách "Build đang theo" những gì (crates/pobengine/src/advise.rs). */
export interface Toward {
  same_skill: boolean;
  /** Support chưa gắn được. `with`: viên cùng Category đang chiếm chỗ. */
  later: { name: string; why: "level" | "category" | "full"; with?: string | null }[];
  nodes_left: number;
  skills: string[];
  ascendancy: string[];
  items: { slot: string; unique: string | null; base: string; lines: string[] }[];
}

/** Chỗ nên xem lại mà Path of Building không báo (`Notice` trong crates/pobengine/src/advise.rs). */
export type BuildNotice =
  | { kind: "idle"; name: string; need: string; spirit: number }
  | { kind: "rage"; from: string; name: string; slot: string; place: string | null; line: string };

/** Rune nên gắn vào một món; `now` và `runes` theo từng ô, "None" là ô trống. */
export interface AdviceRunes {
  slot: string;
  item: string;
  new_item: boolean;
  add_sockets: number;
  now: string[];
  runes: string[];
  lines: string[];
  gain: number;
  results: Results;
  others: { name: string; gain: number }[];
  reason: Reason | null;
}

/** Ba mặt của build: DPS, dọn quái, chịu đòn. */
export type BuildAxis = "dps" | "clear" | "hit";
type PartKind = "support" | "skill" | "keystone" | "notable" | "unique" | "pair" | "item" | "rare" | "anoint";
/** Thứ làm mặt `axis` mạnh lên nhưng có thể làm mặt khác yếu đi (`Trade` trong crates/pobengine/src/advise.rs). */
export interface Trade {
  kind: PartKind;
  name: string;
  axis: BuildAxis;
  from: string | null;
  /** Keystone đi kèm (kind "pair") và tác dụng của nó. */
  with: string | null;
  with_lines: string[];
  /** Đổi support: công dụng được thêm và mất đi (id trong codex/purposes.json). */
  gets: string[];
  gives: string[];
  slot: string | null;
  place: string | null;
  points: number;
  remove: string[];
  lines: string[];
  unmeasured: string[];
  variants: boolean;
  /** Số ngay trước khi thử, khi thứ này đo ở bước khác với `Trades.base` (món rare, anoint). */
  before: AdviceStats | null;
  after: AdviceStats;
  /** Điều kiện cứng bị phạm (`JUDGE.broken` trong runeglass_pob.lua), của món rare và của support thêm điều kiện dùng. */
  broken: FitSlot["broken"];
  reason: Reason | null;
}
/** `keys`: thứ build đang dựa vào, bỏ đi thì mặt `axis` mất `loss`. */
export interface Trades {
  picks: Trade[];
  keys: { kind: PartKind; name: string; axis: BuildAxis; without: Outcome; slot: string | null; place: string | null }[];
  /** Support nên thay ở skill phụ, đo bằng sát thương của chính skill đó. */
  skills: { skill: string; from: string; to: string; lines: string[]; before: AdviceStats; after: AdviceStats; reason: Reason | null }[];
  base: AdviceStats;
  close_base: AdviceStats | null;
}

export interface BuildAdvice {
  trades: Trades | null;
  dest_name: string | null;
  toward: Toward | null;
  /** Thay đổi PoB thấy lợi nhưng khác build đang theo, tính từ `off_from`. */
  off_dest: AdviceStep[];
  off_from: AdviceStats | null;
  /** Bước chưa thử hết vì chạm mức trần thời gian; trống là đã tìm hết. */
  cut: ("support" | "passive" | "aura" | "skill")[];
  tested: Tested[];
  skill: string;
  direction: BuildDirection;
  level: number;
  gem_level: number;
  gem_level_max: number;
  archetypes: AdviceArchetype[];
  before: AdviceStats;
  after_free: AdviceStats;
  after: AdviceStats;
  steps: AdviceStep[];
  runes: AdviceRunes[];
  /** Rune cho các ổ còn trống của đồ đang mặc. */
  runes_now: AdviceRunes[];
  /** Notable nên gắn lên dây chuyền (anoint); cái đầu nên chọn. */
  instil: {
    item: string;
    replaces: string | null;
    base: AdviceStats;
    picks: { name: string; lines: string[]; unmeasured: string[]; emotions: string[]; gain: number; after: AdviceStats; reason: Reason | null }[];
  } | null;
  /** Spirit còn trống mà Path of Building không đo được skill nào có ích, và các skill dùng được. */
  spare: { free: number; options: { name: string; spirit: number; text: string }[] } | null;
  notices: BuildNotice[];
  /** Level cao nhất gem chính dùng được mà cố vấn không tự đổi: được gì, mất gì. */
  gem_next: { dps_gain: number; cost_from: number; cost_to: number; lack: number } | null;
  /** Đòn Ambush mở đầu, khi skill chính là đòn đánh và build có skill vào Stealth. */
  ambush: AmbushHit | null;
  assumes: Assumes;
  /** Vòng đánh của skill chính trong build gốc. */
  cycle: SkillCycle | null;
  /** Dòng của skill chính và Ascendancy mà số đo chưa tính tới. */
  uncounted: { name: string; kind: "skill" | "ascendancy"; lines: string[]; off: boolean }[];
  /** Notable có dòng PoB không đọc được, nên không đề nghị bỏ. */
  kept_nodes: string[];
  /** Rune PoB không hiểu nên giữ nguyên. */
  runes_kept: string[];
  flasks: Flasks | null;
  /** Unique hơn cả món rare đề nghị cho ô đó; `unmeasured` là dòng PoB không hiểu. */
  uniques: (GearPiece & { name: string; unmeasured: string[]; variants: boolean })[];
  /** Giá rune và liquid emotion được nhắc tới. */
  prices: Record<string, PriceRef>;
  /** `better`: có món rare tầm trung đạt luật nhận thay đổi (`JUDGE`) khi thay món này. */
  slots: { slot: string; place: string | null; item: string | null; rarity: string | null; better: boolean }[];
  gear: GearPiece[];
  unmeasured: string[];
  impale: boolean;
  unspent: number;
  ascendancy_spent: number;
  ascendancy_expected: number;
  findings: Finding[];
  can_undo: boolean;
}

// Trang nhân vật (crates/pob/src/character.rs, crates/buildgen/src/art.rs).
export interface CharItem {
  slot: string;
  rarity: string;
  name: string;
  base_type: string;
  item_level: number | null;
  level_req: number | null;
  quality: number | null;
  sockets: string | null;
  runes: string[];
  props: [string, string][];
  enchants: string[];
  implicits: string[];
  explicits: string[];
  corrupted: boolean;
  icon: string;
}

export interface CharacterData {
  /** PlayerStat của PoB, ví dụ Life, FireResist. */
  stats: Record<string, number>;
  items: CharItem[];
  nodes: number[];
  attributes: Record<string, "str" | "dex" | "int">;
  /** Node thưởng quest có nhiều lựa chọn -> id lựa chọn đã nhận. */
  variants: Record<string, number>;
  updated: number | null;
}

export interface CharacterCalc {
  stats: Record<string, number>;
  skills: { group: number; name: string | null; dps: number; speed: number; crit: number; crit_multi: number; hit: number }[];
  /** Node không có trên bản đồ cây (thưởng quest). */
  nodes: { id: number; name: string; stats: string[] }[];
  assumes: Assumes;
}

export interface TreeMapNode {
  h: number;
  x: number;
  y: number;
  kind: "small" | "notable" | "keystone" | "jewel" | "attribute" | "class_start" | "asc_start";
  name: string;
  stats: string[];
  asc?: string;
  icon?: string;
}

export interface TreeMap {
  nodes: TreeMapNode[];
  /** [a, b] đoạn thẳng, [a, b, cx, cy] cung tròn. */
  edges: number[][];
  ascendancies: { id: string; name: string; image: string }[];
  /** Tên, chỉ số riêng của node theo class (tên) hoặc ascendancy (id). */
  swaps: { of: string; h: number; name: string; stats: string[] }[];
}
