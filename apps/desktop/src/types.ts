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
  mods: ModLine[];
}

export interface StatFilter {
  id: string;
  label: string;
  value: number;
  min: number | null;
  enabled: boolean;
}

export interface PriceCheckEvent {
  item: ParsedItem;
  filters: StatFilter[];
  pinned: boolean;
  is_map: boolean;
  danger: number[];
}

export interface Listing {
  amount: number;
  currency: string;
  indexed: string | null;
  icon: string | null;
  item_level: number | null;
  online: boolean;
}

export interface SearchResult {
  total: number;
  listings: Listing[];
  icon: string | null;
  trade_url: string;
}

export interface Settings {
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
  pinned_key: string;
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
  extras?: { gem: GemPick; role: string; gives: string[]; supports: GemPick[] }[];
  gear?: GearPiece[];
  weapon?: string;
  /** Phần của skill dùng để tính DPS, ví dụ "Explosion". */
  part?: string;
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

/** Build phòng thử đã dựng sẵn, trong danh sách của một class. */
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
  doubtful: boolean;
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
}

export interface SlotCompare {
  slot: string;
  equipped: string | null;
  stats: PobStats;
}

export interface ItemCompare {
  item: string;
  base: PobStats;
  slots: SlotCompare[];
}

export interface OptimizeResult {
  build: GenBuild;
  before: PobStats;
  after: PobStats;
  log: string[];
}

export interface Suggestion {
  skill: GenSkill;
  stats: PobStats;
  score: number;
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

export interface GuideState {
  plan: GenBuild | null;
  character: CharLevel | null;
  area: GuideArea | null;
  /** Khu vực cốt truyện nhân vật hiện tại đã vào. */
  visited: string[];
  /** Trạng thái quest của nhân vật hiện tại, theo id. */
  quests: Record<string, QuestMark>;
  visible: boolean;
  /** Khung đang ở chế độ di chuyển (nhận chuột). */
  moving: boolean;
  /** Build guide nhiều giai đoạn đang theo (ưu tiên hơn plan). */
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

export interface FilterAutoBuilt {
  game: Game;
  path: string;
  version: string | null;
}

// Chấm điểm build đã import (crates/buildscore).
export type ScoreKey = "resist" | "chaos" | "ehp" | "dps" | "defence" | "sustain";

export interface ScoreCategory {
  key: ScoreKey;
  weight: number;
  score: number;
}

export type ScoreSuggestion =
  | { kind: "resist"; element: "fire" | "cold" | "lightning"; value: number; missing: number; gain: number }
  | { kind: "chaos"; value: number; target: number; gain: number }
  | { kind: "ehp"; value: number; target: number; gain: number }
  | { kind: "dps"; value: number; target: number; gain: number }
  | { kind: "weak_hit"; damage: string; value: number; average: number; gain: number }
  | { kind: "mana"; cost: number; supply: number; gain: number }
  | { kind: "spirit"; over: number; gain: number }
  | { kind: "attribute"; attr: "str" | "dex" | "int"; have: number; need: number; gain: number }
  | { kind: "recovery"; gain: number }
  | { kind: "empty_slot"; slot: string; gain: number }
  | { kind: "weak_slot"; slot: string; item: string; loss_pct: number; gain: number };

export interface BuildScoreReport extends PobStats {
  level: number;
  max_hit: Record<"physical" | "fire" | "cold" | "lightning" | "chaos", number>;
  spirit: number;
  spirit_unreserved: number;
  mana_regen: number;
  mana_cost_per_sec: number;
}

// Dòng mod cần tìm cho từng ô đồ (PoB tính, crates/buildscore/src/weights.rs).
export interface ModWeight {
  id: string;
  text: string;
  weight: number;
  gain: number;
}

export interface SlotWeights {
  slot: string;
  item: string | null;
  base: string;
  category: string;
  current: number;
  mods: ModWeight[];
}

// Món đồ Ctrl+D có hợp build không (crates/buildscore/src/fit.rs).
export type FitWarning =
  | { kind: "resist"; element: string; from: number; to: number }
  | { kind: "attribute"; attr: string; have: number; need: number }
  | { kind: "spirit"; over: number };

export interface Fit {
  verdict: "upgrade" | "same" | "worse";
  delta: number;
  dps_pct: number;
  ehp_pct: number;
  warnings: FitWarning[];
}

export interface FitSlot {
  slot: string;
  equipped: string | null;
  stats: BuildScoreReport;
  fit: Fit;
  weights: SlotWeights | null;
}

export interface ItemFit {
  item: string;
  base: BuildScoreReport;
  slots: FitSlot[];
  best: number | null;
}

// Gợi ý chỉnh build đã import (passive + support), từng bước cộng dồn.
// Cố vấn cho build đã import (crates/pobengine/src/advise.rs).
/** `hit`: mức chịu đòn, chỉ để so với nhau. `uptime`: phần thời gian đủ mana, 0 đến 1.
 * `shares`: phần của từng hệ trong DPS. `clear`: ước lượng tốc độ dọn quái, chỉ để so với nhau. */
export type AdviceStats = PobStats & {
  hit: number;
  uptime: number;
  attribute_lack: number;
  shares: Record<string, number>;
  dot: number;
  crit: number;
  crit_effect: number;
  clear: number;
  targets: number;
  move: number;
};
export type AdviceStep = { after: AdviceStats } & (
  | { kind: "gem_level" | "gem_quality"; gem: string; from: number; to: number }
  | { kind: "support"; from: string; to: string }
  | { kind: "support_add"; to: string }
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

export interface BuildAdvice {
  skill: string;
  direction: { type: string | null; style: string | null; seen_type: string | null; seen_style: string | null; clear: number };
  level: number;
  gem_level: number;
  gem_level_max: number;
  archetypes: AdviceArchetype[];
  before: AdviceStats;
  after_free: AdviceStats;
  after: AdviceStats;
  steps: AdviceStep[];
  slots: { slot: string; item: string | null; rarity: string | null; gain: number }[];
  gear: GearPiece[];
  unmeasured: string[];
  impale: boolean;
  unspent: number;
  ascendancy_spent: number;
  ascendancy_expected: number;
  findings: ScoreSuggestion[];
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
