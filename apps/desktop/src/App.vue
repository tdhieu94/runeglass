<script setup lang="ts">
import { iconFor, loadIcons } from "./icons";
import { computed, onMounted, onUnmounted, ref, watch } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { openUrl } from "@tauri-apps/plugin-opener";
import { getVersion } from "@tauri-apps/api/app";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { setLang, t } from "./i18n";
import { isEndgameArea, pickStage, slotName, stageView } from "./guideBook";
import { routeView } from "./actRoute";
import RegexTool from "./RegexTool.vue";
import QuestList from "./QuestList.vue";
import CharacterView from "./CharacterView.vue";
import type { BuildTweak, TweakStep, BuildScore, ScoreSuggestion, SlotWeights, EngineStatus, Game, GenBuild, GenClass, GenSkill, HistoryEntry, League, PerfStats, PlannerResult, OptimizeResult, PobBuild, PobStats, LabCard, GearPiece, GearPrice, GearPlan, Suggestion, RateBoard, Settings, UpdateInfo, WatchView, Whisper, GuideState, MapsView, MapRun, DataStatus, FilterAutoBuilt } from "./types";

const game = ref<Game | null>(null);
const history = ref<HistoryEntry[]>([]);
const leagues = ref<Record<Game, League[]>>({ poe1: [], poe2: [] });
const leagueError = ref<string | null>(null);
const leaguesLoading = ref(false);
const logDir = ref("");
const watchList = ref<WatchView[]>([]);
const watchLoading = ref(false);
let watchTimer: number | undefined;
const appVersion = ref("");
const updateInfo = ref<UpdateInfo | null>(null);
const updateBusy = ref<"" | "check" | "install">("");
const updateError = ref<string | null>(null);

// Kiểm tra khi người dùng bấm, và một lần lúc mở app nếu bật tự cập nhật theo bản vá.
async function checkUpdate() {
  updateBusy.value = "check";
  updateError.value = null;
  try {
    updateInfo.value = await invoke<UpdateInfo>("update_check");
  } catch (e) {
    updateError.value = String(e);
  } finally {
    updateBusy.value = "";
  }
}

const dataStatus = ref<DataStatus | null>(null);
const dataBusy = ref(false);
const filterAuto = ref<FilterAutoBuilt | null>(null);
async function checkData() {
  dataBusy.value = true;
  try {
    dataStatus.value = await invoke<DataStatus>("datapack_check");
  } finally {
    dataBusy.value = false;
  }
}
const dataVersion = (key: string) => dataStatus.value?.versions.find((v) => v.key === key) ?? null;
const dataChecked = computed(() =>
  dataStatus.value?.checked ? new Date(dataStatus.value.checked * 1000).toLocaleString() : null,
);

async function installUpdate() {
  updateBusy.value = "install";
  updateError.value = null;
  try {
    await invoke("update_install");
  } catch (e) {
    updateError.value = String(e);
    updateBusy.value = "";
  }
}
const savedNote = ref(false);
const lastError = ref<string | null>(null);
/** Đưa icon, overlay trung tâm và khung leveling về vị trí mặc định. */
const winResetNote = ref("");
async function resetWindows() {
  winResetNote.value = await invoke("windows_reset").then(() => t.winResetDone, String);
  setTimeout(() => (winResetNote.value = ""), 2500);
}
const settings = ref<Settings>({
  league_poe1: "Standard",
  league_poe2: "Standard",
  price_api_url: "",
  language: "vi",
  client_log_enabled: false,
  client_log_poe1: "",
  client_log_poe2: "",
  trade_notify: true,
  map_danger_poe1: [],
  map_danger_poe2: [],
  show_dock: true,
  mod_tiers: true,
  data_update: true,
  item_fit_auto: true,
  pob_keep_warm: true,
  ui_zoom: 100,
  price_key: "Ctrl+D",
  pinned_key: "Ctrl+Alt+D",
  hideout_key: "F5",
  wiki_key: "Alt+W",
});
const dangerKey = (g: Game): "map_danger_poe1" | "map_danger_poe2" => (g === "poe1" ? "map_danger_poe1" : "map_danger_poe2");
const dangerText = (g: Game) => settings.value[dangerKey(g)].join("\n");
function setDanger(g: Game, text: string) {
  settings.value[dangerKey(g)] = text
    .split("\n")
    .map((l) => l.trim())
    .filter((l) => l);
}
const whispers = ref<Whisper[]>([]);
type Tab = "overview" | "trade" | "maps" | "prices" | "build" | "gen" | "settings";
const tab = ref<Tab>("overview");
// Icon menu: nét SVG 24x24 tự vẽ, không dùng ảnh của game.
// more: tab ít dùng, xếp riêng dưới mục "Công cụ khác" ở thanh bên.
const tabs: { id: Tab; label: () => string; sub: () => string; icon: string; more?: boolean }[] = [
  { id: "overview", label: () => t.overview, sub: () => t.subOverview, icon: "M4 13h6V4H4zM14 20h6v-9h-6zM4 20h6v-3H4zM14 4v3h6V4z" },
  { id: "trade", label: () => t.tabTrade, sub: () => t.subTrade, icon: "M4 5h16v11H9l-5 4z" },
  { id: "maps", label: () => t.tabMaps, sub: () => t.subMaps, icon: "M3 6l6-2 6 2 6-2v14l-6 2-6-2-6 2zM9 4v14M15 6v14" , more: true },
  { id: "prices", label: () => t.tabPrices, sub: () => t.subPrices, icon: "M4 19V9M10 19V5M16 19v-7M22 19H2" },
  { id: "build", label: () => t.tabBuild, sub: () => t.subBuild, icon: "M12 3l8 4.5v9L12 21l-8-4.5v-9zM12 12l8-4.5M12 12v9M12 12L4 7.5" },
  { id: "gen", label: () => t.tabGen, sub: () => t.subGen, icon: "M12 3v4M12 17v4M3 12h4M17 12h4M6 6l2.5 2.5M15.5 15.5L18 18M6 18l2.5-2.5M15.5 8.5L18 6" , more: true },
  { id: "settings", label: () => t.tabSettings, sub: () => t.subSettings, icon: "M12 9a3 3 0 1 0 0 6 3 3 0 0 0 0-6zM12 2v3M12 19v3M2 12h3M19 12h3M4.9 4.9l2.1 2.1M17 17l2.1 2.1M4.9 19.1L7 17M17 7l2.1-2.1" },
];
const current = computed(() => tabs.find((x) => x.id === tab.value)!);
const mainTabs = tabs.filter((x) => !x.more);
const moreTabs = tabs.filter((x) => x.more);
const perfStats = ref<PerfStats | null>(null);
let perfTimer: number | undefined;
// Chỉ đo khi tab Cài đặt đang mở và cửa sổ đang hiện, để không tốn CPU khi không cần.
async function samplePerf() {
  if (tab.value !== "settings" || document.visibilityState !== "visible") return;
  perfStats.value = (await invoke<PerfStats | null>("perf_stats").catch(() => null)) ?? perfStats.value;
}
const fmtCpu = (p: number | null) => (p === null ? "…" : `${p.toFixed(1)}%`);
const pobInput = ref("");
const pobBuild = ref<PobBuild | null>(null);
const pobBusy = ref(false);
const pobError = ref<string | null>(null);
// Đã có build thì ô dán mã thu gọn, bấm "Dán mã mới" để mở.
const pobOpen = ref(false);
// Mã PoB không có tên nhân vật: lấy tên trong Client.txt khi đúng class hoặc ascendancy của build.
const pobName = computed(() => {
  const c = guide.value?.character;
  const b = pobBuild.value;
  return b?.game === "poe2" && c && (c.class === b.ascendancy || c.class === b.class_name) ? c.character : null;
});

async function importPob() {
  pobBusy.value = true;
  pobError.value = null;
  try {
    pobBuild.value = await invoke<PobBuild>("pob_import", { input: pobInput.value });
    pobInput.value = "";
    pobOpen.value = false;
  } catch (e) {
    pobError.value = String(e);
  } finally {
    pobBusy.value = false;
  }
}

// Ảnh gem của build đã import (ảnh trên máy chủ poe2db).
const pobIcons = ref<Record<string, string>>({});
watch(pobBuild, async (b) => {
  const ids = [...new Set((b?.skills ?? []).flatMap((g) => g.gems.map((x) => x.game_id).filter((x): x is string => !!x)))];
  pobIcons.value = ids.length ? ((await invoke<Record<string, string>>("gem_icons", { ids }).catch(() => ({}))) ?? {}) : {};
}, { immediate: true });

// Build Planner (PoE2): "" = mọi cây, còn lại là vị trí cây.
const bpName = ref("");
const bpSpec = ref<string>("");
const bpResult = ref<PlannerResult | null>(null);
const bpError = ref<string | null>(null);
watch(pobBuild, (b) => {
  bpResult.value = null;
  bpError.value = null;
  if (!b) return;
  bpName.value = [b.ascendancy ?? b.class_name, b.main_skill].filter(Boolean).join(" ");
  bpSpec.value = String(b.active_spec ?? 0);
});
async function exportPlanner() {
  bpResult.value = null;
  bpError.value = null;
  try {
    bpResult.value = await invoke<PlannerResult>("planner_export", {
      name: bpName.value,
      spec: bpSpec.value === "" ? null : Number(bpSpec.value),
    });
  } catch (e) {
    bpError.value = String(e);
  }
}

// Trình tạo build: chỉ tính trên máy.
const genClasses = ref<GenClass[]>([]);
const genClass = ref("");
const genAsc = ref("");
const genSkills = ref<GenSkill[]>([]);
const genSkill = ref("");
const genQuery = ref("");
const genLevel = ref(90);
const genDefence = ref("");
const genResult = ref<GenBuild | null>(null);
const guide = ref<GuideState | null>(null);
// Phiên farm map (đọc từ Client.txt qua backend).
const msGame = ref<Game>("poe2");
const ms = ref<MapsView | null>(null);
const msRange = ref<"today" | "week" | "all">("today");
const nowLocal = ref(localNow());
let msTimer: number | undefined;
function localNow() {
  // Đồng hồ log là giờ máy không kèm múi giờ; quy cùng hệ để so sánh.
  return Math.floor(Date.now() / 1000) - new Date().getTimezoneOffset() * 60;
}
const dayOf = (secs: number) => new Date(secs * 1000).toISOString().slice(0, 10).replace(/-/g, "/");
async function loadMaps(g: Game = msGame.value) {
  msGame.value = g;
  ms.value = (await step("maps_get", () => invoke<MapsView>("maps_get", { game: g }))) ?? null;
}
async function clearMaps() {
  await step("maps_clear", () => invoke("maps_clear", { game: msGame.value }));
}
const msRuns = computed<MapRun[]>(() => {
  const runs = ms.value?.runs ?? [];
  if (msRange.value === "all") return runs;
  const today = dayOf(nowLocal.value);
  const from = msRange.value === "today" ? today : dayOf(nowLocal.value - 6 * 86400);
  return runs.filter((r) => dayOf(r.started) >= from);
});
const msActiveSecs = computed(() => {
  const a = ms.value?.active;
  const since = ms.value?.active_since;
  return a && since !== null && since !== undefined ? a.in_map + Math.max(0, nowLocal.value - since) : 0;
});
const msStats = computed(() => {
  const runs = msRuns.value;
  const inMap = runs.reduce((t, r) => t + r.in_map, 0) + (ms.value?.active && runs.some((r) => r.seed === ms.value?.active?.seed) ? msActiveSecs.value - ms.value.active.in_map : 0);
  const days = new Set(runs.map((r) => dayOf(r.started)));
  const idle = (ms.value?.idle_by_day ?? []).filter(([d]) => days.has(d)).reduce((t, [, s]) => t + s, 0);
  const done = runs.filter((r) => r.in_map > 0);
  const total = inMap + idle;
  return {
    count: runs.length,
    avg: done.length ? done.reduce((t, r) => t + r.in_map, 0) / done.length : 0,
    rate: total > 60 ? (runs.length * 3600) / total : 0,
    share: total ? (100 * inMap) / total : 0,
  };
});
const fmtDur = (s: number) => {
  s = Math.round(s);
  const h = Math.floor(s / 3600), m = Math.floor((s % 3600) / 60), x = s % 60;
  return h ? `${h}:${String(m).padStart(2, "0")}:${String(x).padStart(2, "0")}` : `${m}:${String(x).padStart(2, "0")}`;
};
const fmtClock = (secs: number) => new Date(secs * 1000).toISOString().slice(11, 16);
watch(
  () => tab.value === "maps" && !!ms.value?.active,
  (on) => {
    window.clearInterval(msTimer);
    if (on) msTimer = window.setInterval(() => (nowLocal.value = localNow()), 1000);
  },
);
const sheetCount = ref(0);
const noteTitle = ref("");
const noteText = ref("");
const noteMsg = ref("");
async function loadSheetCount() {
  sheetCount.value = ((await invoke<unknown[]>("sheets_list").catch(() => [])) ?? []).length;
}
async function openSheets() {
  await step("sheets_open_folder", () => invoke("sheets_open_folder"));
}
async function saveNote() {
  const file = await step("sheets_save_note", () => invoke<string>("sheets_save_note", { title: noteTitle.value, text: noteText.value }));
  if (file) {
    noteMsg.value = t.sheetsSaved(file);
    noteTitle.value = "";
    noteText.value = "";
    loadSheetCount();
  }
}
const route = computed(() => routeView(guide.value?.visited ?? [], guide.value?.area?.id ?? null));
// Build guide nhiều giai đoạn (file .build tải từ trang guide).
const bookMsg = ref("");
const bookFolderInput = ref<HTMLInputElement | null>(null);
const bookFilesInput = ref<HTMLInputElement | null>(null);
const bookStageIdx = computed(() => {
  const b = guide.value?.book;
  if (!b) return -1;
  const lv = guide.value?.character?.level ?? 1;
  return pickStage(b, route.value.act.act, lv, isEndgameArea(guide.value?.area?.id ?? null, lv), guide.value?.pinned ?? null);
});
const bookView = computed(() => (guide.value?.book ? stageView(guide.value.book, bookStageIdx.value) : null));
async function onBookFiles(e: Event) {
  const input = e.target as HTMLInputElement;
  const list = [...(input.files ?? [])].filter((f) => f.name.toLowerCase().endsWith(".build"));
  input.value = "";
  if (!list.length) {
    bookMsg.value = t.bookNone;
    return;
  }
  const files = await Promise.all(list.map(async (f) => ({ name: f.name, text: await f.text() })));
  const rel = (list[0] as File & { webkitRelativePath?: string }).webkitRelativePath ?? "";
  const title = rel.includes("/") ? rel.split("/")[0] : "";
  bookMsg.value = "";
  try {
    const book = await invoke<{ stages: unknown[]; unknown: number }>("guidebook_import", { files, title });
    bookMsg.value = t.bookImported(book.stages.length) + (book.unknown ? ` ${t.bookUnknown(book.unknown)}` : "");
  } catch (err) {
    bookMsg.value = String(err);
  }
}
async function pinStage(stage: number | null) {
  await step("guidebook_pin", () => invoke("guidebook_pin", { stage }));
}
async function clearBook() {
  await step("guidebook_clear", () => invoke("guidebook_clear"));
  bookMsg.value = "";
}
async function resetRoute() {
  await step("guide_reset_route", () => invoke("guide_reset_route"));
}
const guideFollowing = computed(() => {
  const p = guide.value?.plan;
  const g = genResult.value;
  return !!p && !!g && p.ascendancy_id === g.ascendancy_id && p.main_skill.id === g.main_skill.id && p.level === g.level;
});
async function followGen() {
  if (!genResult.value) return;
  await step("guide_set", () => invoke("guide_set", { plan: genResult.value }));
}
async function showTree() {
  await step("tree_show", () => invoke("tree_show", { show: true }));
}
async function showGuide(show: boolean) {
  await step("guide_show", () => invoke("guide_show", { show }));
}
async function clearGuide() {
  await step("guide_clear", () => invoke("guide_clear"));
}
const genError = ref<string | null>(null);
const genSent = ref<string | null>(null);
const genName = ref("");
const genAscList = computed(() => genClasses.value.find((c) => c.name === genClass.value)?.ascendancies ?? []);
const genSkillList = computed(() => {
  const q = genQuery.value.trim().toLowerCase();
  return q ? genSkills.value.filter((s) => s.name.toLowerCase().includes(q)) : genSkills.value;
});
const genNotables = computed(() => genResult.value?.passives.filter((p) => p.notable) ?? []);
async function loadGenClasses() {
  if (genClasses.value.length) return;
  genClasses.value = (await step("buildgen_classes", () => invoke<GenClass[]>("buildgen_classes"))) ?? [];
  if (!genClass.value && genClasses.value.length) genClass.value = genClasses.value[0].name;
}
// Giai đoạn: "" = tự chọn level; còn lại đặt level, lọc kỹ năng/support và mục tiêu tối ưu.
type GenStage = "" | "leveling" | "early_maps" | "endgame";
const genStage = ref<GenStage>("");
const STAGE_LEVEL: Record<Exclude<GenStage, "">, number> = { leveling: 55, early_maps: 75, endgame: 92 };
const STAGE_GOAL: Record<Exclude<GenStage, "">, "balanced" | "offence" | "defence"> = { leveling: "offence", early_maps: "balanced", endgame: "balanced" };
async function loadGenSkills() {
  const c = genClass.value;
  genSkills.value = c
    ? ((await step("buildgen_skills", () => invoke<GenSkill[]>("buildgen_skills", { class: c, stage: genStage.value || null }))) ?? [])
    : [];
  if (genSkill.value && !genSkills.value.some((s) => s.id === genSkill.value)) genSkill.value = "";
}
watch(genClass, async () => {
  genAsc.value = genAscList.value[0] ?? "";
  genSkill.value = "";
  genResult.value = null;
  genSuggest.value = [];
  await loadGenSkills();
});
watch(genAsc, () => (genSuggest.value = []));
watch(genStage, async (st) => {
  if (st) {
    genLevel.value = STAGE_LEVEL[st];
    genGoal.value = STAGE_GOAL[st];
  }
  genSuggest.value = [];
  await loadGenSkills();
});
const genFitCount = computed(() => genSkills.value.filter((s) => s.fits_class).length);

// Phòng thử build: các build khác kiểu nhau đã được dựng và đo sẵn cho từng class.
const labCards = ref<LabCard[]>([]);
const labError = ref<string | null>(null);
watch(genClass, async (c) => {
  labError.value = null;
  try {
    const cards = c ? await invoke<LabCard[]>("buildlab_list", { class: c }) : [];
    if (genClass.value === c) labCards.value = cards;
  } catch (e) {
    labCards.value = [];
    labError.value = String(e);
  }
});
// PoB gọi chung gậy phép và quarterstaff là "Staff"; build đánh thường dùng quarterstaff.
function weaponName(weapon: string, delivery: string | undefined) {
  return weapon === "Staff" && !["spell", "spell_projectile"].includes(delivery ?? "") ? "Quarterstaff" : weapon;
}
const labOpened = ref<LabCard | null>(null);
/** "conditionEnemyShocked" -> "Shocked". */
const givesText = (v: string) => v.replace(/^conditionEnemy/, "").replace(/([a-z])([A-Z])/g, "$1 $2");
async function openLab(card: LabCard) {
  labError.value = null;
  genSent.value = null;
  try {
    genResult.value = card.mine
      ? await invoke<GenBuild>("buildlab_open_saved", { entry: card })
      : await invoke<GenBuild>("buildlab_open", { index: card.index });
    genName.value = `${card.ascendancy} ${card.skill.name}`;
    labOpened.value = card;
  } catch (e) {
    labError.value = String(e);
  }
}
// Build đầy đủ dựng từ skill người chơi chọn; lưu trên máy để lần sau khỏi dựng lại.
const MINE_KEY = "lab-mine";
const MINE_MAX = 30;
const myCards = ref<LabCard[]>(JSON.parse(localStorage.getItem(MINE_KEY) ?? "[]"));
const myClassCards = computed(() => myCards.value.filter((c) => c.class === genClass.value));
const sameMine = (a: LabCard, b: LabCard) => a.skill.id === b.skill.id && a.ascendancy === b.ascendancy && a.level === b.level;
function saveMine(list: LabCard[]) {
  myCards.value = list.slice(0, MINE_MAX);
  localStorage.setItem(MINE_KEY, JSON.stringify(myCards.value));
}
const fullBusy = ref(false);
async function buildFull() {
  genError.value = null;
  fullBusy.value = true;
  try {
    const card: LabCard = { ...(await invoke<LabCard>("buildlab_build", { req: genRequest() })), mine: true };
    saveMine([card, ...myCards.value.filter((c) => !sameMine(c, card))]);
    await openLab(card);
  } catch (e) {
    genError.value = String(e);
  } finally {
    fullBusy.value = false;
  }
}

// Giá đồ của build phòng thử và thứ tự nên mua. Chỉ gọi trang trade khi người dùng bấm.
const gearPrices = ref<Record<string, GearPrice>>({});
const gearErrors = ref<Record<string, string>>({});
const gearOwned = ref<string[]>([]);
const gearBusy = ref<string | null>(null);
const gearStep = ref<{ n: number; all: number } | null>(null);
const gearStop = ref(false);
const gearBudget = ref(1);
const gearUnit = ref<"primary" | "secondary">("primary");
const gearPlan = ref<GearPlan | null>(null);
const labGear = computed(() => genResult.value?.gear ?? []);
const gearKey = computed(() => (labOpened.value && labGear.value.length ? `lab-owned:${labOpened.value.ascendancy}:${labOpened.value.skill.id}:${labOpened.value.level}` : null));
watch(genResult, (now, before) => {
  if (now?.gear === before?.gear) return;
  gearPrices.value = {};
  gearErrors.value = {};
  gearStop.value = true;
});
watch(gearKey, (k) => (gearOwned.value = k ? JSON.parse(localStorage.getItem(k) ?? "[]") : []));
function saveOwned() {
  if (gearKey.value) localStorage.setItem(gearKey.value, JSON.stringify(gearOwned.value));
}
const gearRate = computed(() => Object.values(gearPrices.value)[0] ?? null);
function gearMoney(v: number) {
  const r = gearRate.value;
  if (r?.secondary && r.rate && v < 1) return `${fmtN(Math.round(v * r.rate))} ${r.secondary}`;
  return `${Number(v.toFixed(v < 10 ? 1 : 0))} ${r?.primary ?? "divine"}`;
}
const gainText = (v: number) => `+${(v * 100).toFixed(0)}%`;
function gearWhy(g: GearPiece) {
  const out: string[] = [];
  if (g.dps_gain >= 0.01) out.push(t.gpDps(gainText(g.dps_gain)));
  if (g.hit_gain >= 0.01) out.push(t.gpHit(gainText(g.hit_gain)));
  // Phần điểm không đến từ DPS và chịu đòn là phần bù chỗ thiếu.
  if (g.gain - 0.6 * Math.log(1 + Math.max(0, g.dps_gain)) - 0.4 * Math.log(1 + Math.max(0, g.hit_gain)) > 0.15) out.push(t.gpNeeds);
  return out.join(", ");
}
async function priceGear(g: GearPiece) {
  const build = genResult.value;
  if (!build || gearBusy.value) return;
  gearBusy.value = g.slot;
  delete gearErrors.value[g.slot];
  try {
    const p = await invoke<GearPrice>("gear_price", { want: g, level: build.level });
    if (genResult.value?.gear === build.gear) gearPrices.value[g.slot] = p;
  } catch (e) {
    if (genResult.value?.gear === build.gear) gearErrors.value[g.slot] = String(e);
  } finally {
    gearBusy.value = null;
  }
}
async function priceAllGear() {
  const list = labGear.value.filter((g) => !gearOwned.value.includes(g.slot) && !gearPrices.value[g.slot]);
  gearStop.value = false;
  for (const [i, g] of list.entries()) {
    if (gearStop.value) break;
    gearStep.value = { n: i + 1, all: list.length };
    await priceGear(g);
    // Trang trade từ chối thì dừng, không gọi tiếp.
    if (gearErrors.value[g.slot]) break;
  }
  gearStep.value = null;
}
const gearUnpriced = computed(() => labGear.value.filter((g) => !gearOwned.value.includes(g.slot) && gearPrices.value[g.slot]?.price == null).length);
watch([gearPrices, gearOwned, gearBudget, gearUnit], async () => {
  const offers = labGear.value
    .filter((g) => !gearOwned.value.includes(g.slot))
    .flatMap((g) => {
      const price = gearPrices.value[g.slot]?.price;
      return price ? [{ slot: g.slot, gain: g.gain, price }] : [];
    });
  if (!offers.length) {
    gearPlan.value = null;
    return;
  }
  const amount = Number(gearBudget.value) || 0;
  const budget = gearUnit.value === "secondary" ? amount / (gearRate.value?.rate || 1) : amount;
  gearPlan.value = await invoke<GearPlan>("gear_plan", { offers, budget });
}, { deep: true });

// Gợi ý: PoB tính từng kỹ năng hợp class ở giai đoạn đã chọn, lấy 5 build điểm cao nhất.
const genSuggest = ref<Suggestion[]>([]);
const genSuggestBusy = ref(false);
const genSuggestProgress = ref<{ done: number; total: number } | null>(null);
async function suggestGen() {
  if (!genStage.value) return;
  genSuggestBusy.value = true;
  genSuggestProgress.value = null;
  genError.value = null;
  try {
    genSuggest.value = await invoke<Suggestion[]>("buildgen_suggest", { class: genClass.value, ascendancy: genAsc.value, stage: genStage.value });
  } catch (e) {
    genError.value = String(e);
  } finally {
    genSuggestBusy.value = false;
    genSuggestProgress.value = null;
  }
}
async function useSuggestion(sg: Suggestion) {
  genQuery.value = "";
  genSkill.value = sg.skill.id;
  await runGen();
}
watch(tab, (v) => {
  if (v === "gen") loadGenClasses();
  if (v === "gen" || v === "build") loadEngine();
});
function genRequest() {
  return {
    class: genClass.value,
    ascendancy: genAsc.value,
    main_skill: genSkill.value,
    level: Math.min(100, Math.max(2, Math.round(genLevel.value || 90))),
    defence: genDefence.value || null,
  };
}
async function runGen() {
  genError.value = null;
  genSent.value = null;
  try {
    genResult.value = await invoke<GenBuild>("buildgen_generate", { req: genRequest() });
    labOpened.value = null;
    genName.value = `${genResult.value.ascendancy} ${genResult.value.main_skill.name}`;
  } catch (e) {
    genError.value = String(e);
  }
}
async function sendGen() {
  genError.value = null;
  try {
    genSent.value = await invoke<string>("buildgen_export", { build: genResult.value, name: genName.value });
  } catch (e) {
    genError.value = String(e);
  }
}

// Path of Building chạy ngầm: người dùng tự bấm cài, tự bấm tính.
const engine = ref<EngineStatus | null>(null);
const engProgress = ref<{ done: number; total: number } | null>(null);
const engError = ref<string | null>(null);
const genStats = ref<PobStats | null>(null);
const genStatsBusy = ref(false);
const genStatsError = ref<string | null>(null);
const engReady = computed(() => !!engine.value?.installed && !engine.value.installing);
const engMb = (b: number) => (b / 1048576).toFixed(0);
const fmtN = (n: number) => Math.round(n).toLocaleString();
async function loadEngine() {
  engine.value = await invoke<EngineStatus>("pob_engine_status").catch(() => null);
}
async function installEngine() {
  engError.value = null;
  engProgress.value = { done: 0, total: 0 };
  if (engine.value) engine.value.installing = true;
  try {
    await invoke("pob_engine_install");
  } catch (e) {
    engError.value = String(e);
  } finally {
    engProgress.value = null;
    await loadEngine();
  }
}
async function removeEngine() {
  engError.value = null;
  try {
    await invoke("pob_engine_remove");
  } catch (e) {
    engError.value = String(e);
  }
  genStats.value = null;
  await loadEngine();
}
// Chấm điểm build đã import: PoB tính, crate buildscore chấm 6 mục và xếp việc nên sửa.
const score = ref<BuildScore | null>(null);
const scoreBusy = ref(false);
const scoreError = ref<string | null>(null);
async function runScore() {
  scoreBusy.value = true;
  scoreError.value = null;
  try {
    score.value = await invoke<BuildScore>("build_score");
  } catch (e) {
    scoreError.value = String(e);
  } finally {
    scoreBusy.value = false;
  }
}
const pobSlotName = (s: string) => t.scSlots[s] ?? s;
function todoText(x: ScoreSuggestion): string {
  switch (x.kind) {
    case "resist":
      return t.scResist(t.scEl[x.element], Math.round(x.value), Math.round(x.missing));
    case "chaos":
      return t.scChaos(Math.round(x.value), Math.round(x.target));
    case "ehp":
      return t.scEhp(fmtN(x.value), fmtN(x.target));
    case "dps":
      return t.scDps(fmtN(x.value), fmtN(x.target));
    case "weak_hit":
      return t.scWeakHit(t.scEl[x.damage] ?? x.damage, fmtN(x.value), fmtN(x.average));
    case "mana":
      return t.scMana(x.cost.toFixed(0), x.supply.toFixed(0));
    case "spirit":
      return t.scSpirit(Math.round(x.over));
    case "attribute":
      return t.scAttrLine(t.scAttr[x.attr], Math.round(x.have), Math.round(x.need));
    case "recovery":
      return t.scRecovery;
    case "empty_slot":
      return t.scEmpty(pobSlotName(x.slot));
    case "weak_slot":
      return t.scWeakSlot(pobSlotName(x.slot), x.item, x.loss_pct);
  }
}
const scoreTodos = computed(() => (score.value?.score.suggestions ?? []).slice(0, 5));
// Nhân vật trong Client.txt đã lên level cao hơn build import từ 5 trở lên: nhắc dán lại mã PoB.
const scoreStale = computed(() => {
  const built = score.value?.report.level ?? pobBuild.value?.level;
  const now = guide.value?.character?.level;
  return built && now && now >= built + 5 ? { built, now } : null;
});
const scoreClass = (v: number) => (v >= 80 ? "up" : v >= 50 ? "mid" : "down");
// Gợi ý đổi passive/support cho build đã import: PoB thử trên bản sao, chỉ ghi build khi bấm áp dụng.
const twGoal = ref("balanced");
const tw = ref<BuildTweak | null>(null);
const twBusy = ref(false);
const twError = ref<string | null>(null);
const twMsg = ref<string | null>(null);
const twCanUndo = ref(false);
async function twCall<T>(f: () => Promise<T>, msg: string | null = null): Promise<T | undefined> {
  twBusy.value = true;
  twError.value = null;
  twMsg.value = null;
  try {
    const r = await f();
    twMsg.value = msg;
    return r;
  } catch (e) {
    twError.value = String(e);
  } finally {
    twBusy.value = false;
  }
}
async function runTweak() {
  tw.value = null;
  const r = await twCall(() => invoke<BuildTweak>("build_tweak_suggest", { goal: twGoal.value }));
  if (r) {
    tw.value = r;
    twCanUndo.value = r.can_undo;
  }
}
async function applyTweak() {
  if (await twCall(() => invoke("build_tweak_apply"), t.twApplied)) {
    tw.value = null;
    twCanUndo.value = true;
  }
}
async function undoTweak() {
  if (await twCall(() => invoke("build_tweak_undo"), t.twUndone)) {
    tw.value = null;
    twCanUndo.value = false;
  }
}
async function copyTweak() {
  await twCall(async () => navigator.clipboard.writeText(await invoke<string>("build_tweak_code")), t.twCodeCopied);
}
const twPrev = (i: number) => (i === 0 ? tw.value!.before : tw.value!.steps[i - 1].after);
function pctText(a: number, b: number): string {
  if (a <= 0) return b > 0 ? "+" : "0%";
  const p = (100 * (b - a)) / a;
  return `${p >= 0 ? "+" : ""}${p.toFixed(1)}%`;
}
function twDelta(a: PobStats, b: PobStats) {
  const out: { label: string; text: string; good: boolean }[] = [];
  if (Math.abs(b.dps - a.dps) > a.dps * 0.001) out.push({ label: "DPS", text: pctText(a.dps, b.dps), good: b.dps > a.dps });
  if (Math.abs(b.ehp - a.ehp) > a.ehp * 0.001) out.push({ label: "EHP", text: pctText(a.ehp, b.ehp), good: b.ehp > a.ehp });
  return out;
}
const twStepText = (x: TweakStep) =>
  x.kind === "support" ? `${t.twSupport} ${x.from} → ${x.to}` : `${t.twAdd} ${x.add.join(", ")}; ${t.twRemove} ${x.remove.join(", ")}`;
// Dòng mod cần tìm cho từng ô: PoB đo giá trị từng dòng; lưu theo build nên lần sau có ngay.
const swGoal = ref("balanced");
const swSlots = ref<SlotWeights[] | null>(null);
const swBusy = ref(false);
const swError = ref<string | null>(null);
const swTrading = ref<string | null>(null);
const swCopied = ref<string | null>(null);
async function runWeights(refresh: boolean) {
  swBusy.value = true;
  swError.value = null;
  try {
    swSlots.value = (await invoke<{ slots: SlotWeights[] }>("slot_weights", { goal: swGoal.value, refresh })).slots;
  } catch (e) {
    swError.value = String(e);
  } finally {
    swBusy.value = false;
  }
}
interface SwLine {
  text: string;
  gain: number;
  need: boolean;
}
// Gộp dòng cùng chữ (explicit/implicit), nhãn Cần = ít nhất một nửa giá trị dòng tốt nhất (như crate buildscore).
function swLines(s: SlotWeights): SwLine[] {
  const out: SwLine[] = [];
  for (const m of s.mods) {
    if (m.gain <= 0) continue;
    const old = out.find((l) => l.text === m.text);
    if (old) old.gain = Math.max(old.gain, m.gain);
    else out.push({ text: m.text, gain: m.gain, need: false });
  }
  out.sort((a, b) => b.gain - a.gain);
  const top = out[0]?.gain ?? 0;
  for (const l of out) l.need = l.gain >= top * 0.5;
  return out.slice(0, 8);
}
// Level tối đa khi tìm trade: level nhân vật (Client.txt) hoặc level trong build.
const swMaxLevel = computed(() => Math.max(guide.value?.character?.level ?? 0, pobBuild.value?.level ?? 0) || null);
async function tradeSlot(s: SlotWeights) {
  swTrading.value = s.slot;
  swError.value = null;
  try {
    const url = await invoke<string>("slot_trade", { slot: s, maxLevel: swMaxLevel.value });
    await openUrl(url);
  } catch (e) {
    swError.value = String(e);
  } finally {
    swTrading.value = null;
  }
}
async function copySlot(s: SlotWeights) {
  const lines = swLines(s).map((l) => `${l.need ? t.swNeed : t.swUseful}: ${l.text}`);
  await navigator.clipboard.writeText(`${pobSlotName(s.slot)}\n${lines.join("\n")}`);
  swCopied.value = s.slot;
  window.setTimeout(() => (swCopied.value = null), 1500);
}
// Thứ tự ưu tiên chỉ số tác giả guide ghi cho ô này (giai đoạn đang theo), để đối chiếu.
const BOOK_SLOT: Record<string, string> = { "Weapon 1": "Weapon1", "Weapon 2": "Offhand1", Helmet: "Helm1", "Body Armour": "BodyArmour1", Gloves: "Gloves1", Boots: "Boots1", Belt: "Belt1", Amulet: "Amulet1", "Ring 1": "Ring1", "Ring 2": "Ring2" };
const guideLines = (slot: string) => bookView.value?.items.find((i) => i.slot === BOOK_SLOT[slot])?.lines ?? [];
async function calcGen() {
  genStatsBusy.value = true;
  genStatsError.value = null;
  try {
    genStats.value = await invoke<PobStats>("buildgen_calc", { build: genResult.value });
  } catch (e) {
    genStatsError.value = String(e);
  } finally {
    genStatsBusy.value = false;
  }
}
watch(pobBuild, () => {
  score.value = null;
  scoreError.value = null;
  swSlots.value = null;
  swError.value = null;
});
// Tối ưu bằng PoB: thay cây passive + support, giữ class/ascendancy/kỹ năng chính.
type Goal = "balanced" | "offence" | "defence";
const genGoal = ref<Goal>("balanced");
const genOpt = ref<OptimizeResult | null>(null);
const genOptBusy = ref(false);
let keepStats = false;
async function optimizeGen() {
  if (!genResult.value) return;
  genOptBusy.value = true;
  genStatsError.value = null;
  try {
    const r = await invoke<OptimizeResult>("buildgen_optimize", { build: genResult.value, goal: genGoal.value });
    keepStats = true;
    genResult.value = r.build;
    genStats.value = r.after;
    genOpt.value = r;
    genSent.value = null;
  } catch (e) {
    genStatsError.value = String(e);
  } finally {
    genOptBusy.value = false;
  }
}
// Level gem chính PoB dùng khi tính (giống script Lua: level nhân vật / 5, tối đa 20).
const gemLevel = (lvl: number) => Math.min(20, Math.max(1, Math.floor(lvl / 5)));
// Mã PoB để mở build trong Path of Building trên máy.
const genCode = ref("");
const genCodeBusy = ref(false);
const genCodeCopied = ref(false);
const genCodeError = ref<string | null>(null);
async function copyPobCode() {
  if (!genResult.value) return;
  genCodeBusy.value = true;
  genCodeError.value = null;
  genCodeCopied.value = false;
  try {
    genCode.value = await invoke<string>("buildgen_pob_code", { build: genResult.value });
    try {
      await navigator.clipboard.writeText(genCode.value);
      genCodeCopied.value = true;
    } catch {
      genCodeCopied.value = false;
    }
  } catch (e) {
    genCodeError.value = String(e);
  } finally {
    genCodeBusy.value = false;
  }
}
watch(genResult, () => {
  genCode.value = "";
  genCodeError.value = null;
});
const pct = (a: number, b: number) => (a > 0 ? `${b >= a ? "+" : ""}${(((b - a) / a) * 100).toFixed(0)}%` : "");
watch(genResult, () => {
  if (keepStats) {
    keepStats = false;
    return;
  }
  genStats.value = null;
  genStatsError.value = null;
  genOpt.value = null;
});

async function clearPob() {
  await step("pob_clear", () => invoke("pob_clear"));
  pobBuild.value = null;
}
const unseenWhispers = ref(0);
function openTab(id: Tab) {
  tab.value = id;
  if (id === "trade") unseenWhispers.value = 0;
  if (id === "settings") samplePerf();
  if (id === "maps") nowLocal.value = localNow();
}
const rateGame = ref<Game>("poe2");
const rates = ref<RateBoard | null>(null);
const ratesLoading = ref(false);
const ratesError = ref<string | null>(null);
const conv = ref({ amount: 1, from: "", to: "" });

// Tỷ giá Currency Exchange của GGG (mỗi giờ một bản); league không có thì dùng poe.ninja qua backend.
async function loadRates() {
  ratesError.value = null;
  ratesLoading.value = true;
  try {
    loadIcons(rateGame.value);
    rates.value = await invoke<RateBoard | null>("currency_rates", { game: rateGame.value });
    const names = rates.value?.rows.map((r) => r.name) ?? [];
    if (!names.includes(conv.value.from)) conv.value.from = names[0] ?? "";
    if (!names.includes(conv.value.to)) conv.value.to = names.find((n) => n !== conv.value.from) ?? "";
  } catch (e) {
    ratesError.value = String(e);
  } finally {
    ratesLoading.value = false;
  }
}

function pickRateGame(g: Game) {
  rateGame.value = g;
  rates.value = null;
  loadRates();
  loadFilters();
  samplePerf();
  perfTimer = window.setInterval(samplePerf, 5000);
}

const lfGame = ref<Game>("poe2");
const lfFiles = ref<string[]>([]);
const lfDir = ref("");
const lf = ref({ source: "", min: 0.1, high: 1 });
const lfBusy = ref(false);
const lfResult = ref<string | null>(null);
const lfError = ref<string | null>(null);
type Stage = "leveling" | "early_maps" | "mid_maps" | "endgame";
const stages: Stage[] = ["leveling", "early_maps", "mid_maps", "endgame"];
const lfStage = ref<Stage | "">("mid_maps");
const lfLevel = ref<{ character: string; class: string; level: number; stage: Stage } | null>(null);

async function applyStage(st: Stage | "") {
  lfStage.value = st;
  if (!st) return;
  const p = await step("filter_preset", () => invoke<{ min: number; high: number }>("filter_preset", { game: lfGame.value, stage: st }));
  if (p) {
    lf.value.min = p.min;
    lf.value.high = p.high;
  }
}

async function loadLevelHint() {
  lfLevel.value = (await invoke<typeof lfLevel.value>("filter_level_hint", { game: lfGame.value }).catch(() => null)) ?? null;
}
const lfUnit = computed(() => (lfGame.value === "poe1" ? "chaos" : "divine"));

async function loadFilters(g: Game = lfGame.value) {
  lfGame.value = g;
  lfResult.value = null;
  lfError.value = null;
  if (lf.value.min === 0.1 || lf.value.min === 20) {
    lf.value.min = g === "poe1" ? 20 : 0.1;
    lf.value.high = g === "poe1" ? 150 : 1;
  }
  loadLevelHint();
  if (lfStage.value && settings.value.price_api_url.trim()) applyStage(lfStage.value);
  lfDir.value = (await step("filter_dir", () => invoke<string>("filter_dir", { game: g }))) ?? "";
  lfFiles.value = (await step("filter_list", () => invoke<string[]>("filter_list", { game: g }))) ?? [];
  if (!lfFiles.value.includes(lf.value.source)) lf.value.source = lfFiles.value[0] ?? "";
}

async function buildFilter() {
  lfBusy.value = true;
  lfError.value = null;
  lfResult.value = null;
  try {
    lfResult.value = await invoke<string>("filter_build", { game: lfGame.value, source: lf.value.source, min: lf.value.min, high: lf.value.high });
  } catch (e) {
    lfError.value = String(e);
  } finally {
    lfBusy.value = false;
  }
}

const converted = computed(() => {
  const rows = rates.value?.rows ?? [];
  const a = rows.find((r) => r.name === conv.value.from);
  const b = rows.find((r) => r.name === conv.value.to);
  if (!a || !b || !b.value) return null;
  return (conv.value.amount * a.value) / b.value;
});
const logExists = ref<Record<Game, boolean | null>>({ poe1: null, poe2: null });
const detectNote = ref<string | null>(null);
const copiedKey = ref("");

const logKey = (g: Game): "client_log_poe1" | "client_log_poe2" => (g === "poe1" ? "client_log_poe1" : "client_log_poe2");

async function checkLogPath(g: Game) {
  const path = settings.value[logKey(g)];
  logExists.value[g] = path.trim() ? ((await step("client_log_exists", () => invoke<boolean>("client_log_exists", { path }))) ?? null) : null;
}

async function detectLog(g: Game) {
  detectNote.value = null;
  const found = await step("client_log_detect", () => invoke<string | null>("client_log_detect", { game: g }));
  if (found) {
    settings.value[logKey(g)] = found;
    logExists.value[g] = true;
  } else {
    detectNote.value = t.clientLogDetectFailed;
  }
}

async function copyText(key: string, text: string) {
  try {
    await navigator.clipboard.writeText(text);
    copiedKey.value = key;
    setTimeout(() => (copiedKey.value = ""), 1200);
  } catch (e) {
    lastError.value = String(e);
  }
}

async function clearWhispers() {
  await step("clear_whispers", () => invoke("clear_whispers"));
  whispers.value = [];
}
const gameLabel = (g: Game) => (g === "poe2" ? "PoE2" : "PoE1");
const unlisten: UnlistenFn[] = [];

// Mỗi bước tải độc lập: một bước lỗi không làm hỏng các bước khác.
async function step<T>(label: string, fn: () => Promise<T>): Promise<T | undefined> {
  try {
    return await fn();
  } catch (e) {
    const msg = `${label}: ${String(e)}`;
    lastError.value = msg;
    invoke("log_ui", { level: "error", message: msg }).catch(() => {});
    return undefined;
  }
}

async function loadWatch() {
  watchLoading.value = true;
  watchList.value = (await step("watch_list", () => invoke<WatchView[]>("watch_list"))) ?? watchList.value;
  for (const g of new Set(watchList.value.map((w) => w.game))) loadIcons(g);
  watchLoading.value = false;
}

async function removeWatch(id: string) {
  await step("watch_remove", () => invoke("watch_remove", { id }));
  watchList.value = watchList.value.filter((w) => w.id !== id);
}

const fmtPrice = (n: number) => (n >= 100 ? n.toFixed(0) : n >= 1 ? n.toFixed(1) : n.toPrecision(2));

async function loadLeagues() {
  leagueError.value = null;
  leaguesLoading.value = true;
  await Promise.all(
    (["poe2", "poe1"] as Game[]).map(async (g) => {
      try {
        leagues.value[g] = await invoke<League[]>("list_leagues", { game: g });
      } catch (e) {
        leagueError.value = `${gameLabel(g)}: ${String(e)}`;
        invoke("log_ui", { level: "error", message: `list_leagues ${g}: ${String(e)}` }).catch(() => {});
      }
    }),
  );
  leaguesLoading.value = false;
}

onMounted(async () => {
  unlisten.push(await listen<{ game: Game | null }>("game-status", (e) => (game.value = e.payload.game)));
  unlisten.push(
    await listen<HistoryEntry>("history-add", (e) => {
      lastError.value = null;
      history.value = [e.payload, ...history.value].slice(0, 200);
    }),
  );
  unlisten.push(await listen<string>("price-check-error", (e) => (lastError.value = e.payload)));
  unlisten.push(await listen("watch-changed", () => loadWatch()));
  unlisten.push(await listen<{ done: number; total: number }>("buildgen-suggest-progress", (e) => (genSuggestProgress.value = e.payload)));
  unlisten.push(await listen<{ done: number; total: number }>("pob-engine-progress", (e) => (engProgress.value = e.payload)));
  unlisten.push(await listen("char-level", () => loadLevelHint()));
  unlisten.push(await listen<DataStatus>("datapack-status", (e) => (dataStatus.value = e.payload)));
  unlisten.push(await listen<FilterAutoBuilt>("filter-auto-built", (e) => (filterAuto.value = e.payload)));
  unlisten.push(await listen("pob-engine-updated", () => loadEngine()));
  // Không chờ: đọc phiên bản dữ liệu chạy nền, giao diện tải tiếp.
  invoke<DataStatus>("datapack_status")
    .then((d) => (dataStatus.value = d))
    .catch(() => {});
  unlisten.push(await listen<GuideState>("guide-state", (e) => (guide.value = e.payload)));
  unlisten.push(await listen<PobBuild>("pob-build-changed", (e) => (pobBuild.value = e.payload)));
  unlisten.push(
    await listen<MapsView>("maps-update", (e) => {
      if (e.payload.game === msGame.value) ms.value = e.payload;
    }),
  );
  loadMaps();
  guide.value = (await step("guide_get", () => invoke<GuideState>("guide_get"))) ?? null;
  loadSheetCount();
  unlisten.push(
    await listen<Whisper>("whisper", (e) => {
      whispers.value = [e.payload, ...whispers.value].slice(0, 100);
      if (tab.value !== "trade" && e.payload.incoming) unseenWhispers.value++;
    }),
  );
  const s = await step("get_settings", () => invoke<Settings>("get_settings"));
  if (s) settings.value = s;
  setLang(settings.value.language);
  pobBuild.value = (await step("pob_get", () => invoke<PobBuild | null>("pob_get"))) ?? null;
  whispers.value = (await step("get_whispers", () => invoke<Whisper[]>("get_whispers"))) ?? [];
  await Promise.all((["poe1", "poe2"] as Game[]).map(checkLogPath));
  history.value = (await step("get_history", () => invoke<HistoryEntry[]>("get_history"))) ?? [];
  logDir.value = (await step("log_dir", () => invoke<string>("log_dir"))) ?? "";
  appVersion.value = (await step("version", () => getVersion())) ?? "";
  // Bản app mới (updater đã ký): kiểm tra một lần lúc mở, người dùng vẫn tự bấm cài.
  if (settings.value.data_update) checkUpdate();
  invoke("log_ui", { level: "info", message: "giao diện chính đã tải xong phần đầu" }).catch(() => {});
  await loadLeagues();
  await loadWatch();
  loadRates();
  // Tỷ giá Currency Exchange của GGG (mỗi giờ một bản); league không có thì dùng poe.ninja qua backend.
  watchTimer = window.setInterval(loadWatch, 30 * 60 * 1000);
});
onUnmounted(() => {
  unlisten.forEach((u) => u());
  window.clearInterval(watchTimer);
  window.clearInterval(perfTimer);
  window.clearInterval(msTimer);
});

async function saveSettings() {
  await invoke("set_settings", { settings: settings.value });
  await Promise.all((["poe1", "poe2"] as Game[]).map(checkLogPath));
  setLang(settings.value.language);
  savedNote.value = true;
  setTimeout(() => (savedNote.value = false), 1500);
}

const fmtTime = (s: number) => new Date(s * 1000).toLocaleString();
</script>

<template>
  <div class="layout">
    <aside>
      <div class="brand">
        <svg viewBox="0 0 24 24" class="logo" aria-hidden="true"><path d="M12 2l8 5v10l-8 5-8-5V7z" /><path d="M12 7l4 2.5v5L12 17l-4-2.5v-5z" /></svg>
        <div>
          <strong>{{ t.appName }}</strong>
          <span>PoE 1 &amp; 2</span>
        </div>
      </div>
      <nav>
        <a v-for="x in mainTabs" :key="x.id" href="#" :class="{ active: tab === x.id }" @click.prevent="openTab(x.id)">
          <svg viewBox="0 0 24 24" class="nav-icon" aria-hidden="true"><path :d="x.icon" /></svg>
          <span>{{ x.label() }}</span>
          <span v-if="x.id === 'trade' && unseenWhispers" class="badge">{{ unseenWhispers }}</span>
        </a>
        <div class="nav-group">{{ t.navMore }}</div>
        <a v-for="x in moreTabs" :key="x.id" href="#" :class="['more', { active: tab === x.id }]" @click.prevent="openTab(x.id)">
          <svg viewBox="0 0 24 24" class="nav-icon" aria-hidden="true"><path :d="x.icon" /></svg>
          <span>{{ x.label() }}</span>
        </a>
      </nav>
      <div class="aside-foot">
        <span :class="['pill', game ? 'on' : 'off']"><span class="dot" />{{ game ? `${gameLabel(game)} · ${t.gameOn}` : t.gameOff }}</span>
        <span v-if="appVersion" class="quiet small">v{{ appVersion }}</span>
      </div>
    </aside>
    <main>
      <header class="page-head">
        <h1>{{ current.label() }}</h1>
        <p>{{ current.sub() }}</p>
      </header>
      <div v-if="updateInfo?.available || dataStatus?.pending.length" class="notice">
        <span v-if="updateInfo?.available">{{ t.updateAvailable(updateInfo.available) }}</span>
        <span v-else>{{ t.dataPending }}</span>
        <button v-if="updateInfo?.available" class="primary" :disabled="!!updateBusy" @click="installUpdate">
          {{ updateBusy === "install" ? t.updateInstalling : t.updateInstall }}
        </button>
      </div>
      <div class="grid">
      <section v-show="tab === 'overview'" class="card wide hero">
        <div class="hero-status">
          <span :class="['big-dot', game ? 'on' : 'off']" />
          <div>
            <h3>{{ t.status }}</h3>
            <p v-if="game">{{ t.gameRunning(gameLabel(game)) }}</p>
            <p v-else class="quiet">{{ t.gameNotFound }}</p>
            <p v-if="lastError" class="error small">{{ t.lastError }}: {{ lastError }}</p>
          </div>
        </div>
        <div class="hero-meta">
          <div><span class="label">{{ t.league }} PoE2</span><strong>{{ settings.league_poe2 || "–" }}</strong></div>
          <div><span class="label">{{ t.league }} PoE1</span><strong>{{ settings.league_poe1 || "–" }}</strong></div>
          <div v-if="dataVersion('poe2')"><span class="label">{{ t.dataVersionOf("PoE2") }}</span><strong>{{ dataVersion("poe2")!.version }}</strong></div>
          <div v-if="dataVersion('poe1')"><span class="label">{{ t.dataVersionOf("PoE1") }}</span><strong>{{ dataVersion("poe1")!.version }}</strong></div>
          <div><span class="label">{{ t.priceApi }}</span><strong>{{ settings.price_api_url.trim() ? "✓" : "–" }}</strong></div>
        </div>
      </section>
      <section v-show="tab === 'overview'" class="card wide">
        <div class="row">
          <h3>{{ t.bookTitle }}</h3>
          <span class="tools">
            <button v-if="guide" :class="{ primary: !guide.visible }" @click="showGuide(!guide.visible)">{{ guide.visible ? t.guideHide : t.guideShow }}</button>
            <button v-if="guide" @click="showTree">{{ t.treeTitle }}</button>
            <button :class="{ primary: !guide?.book }" @click="bookFolderInput?.click()">{{ t.bookPickFolder }}</button>
            <button @click="bookFilesInput?.click()">{{ t.bookPickFiles }}</button>
            <button v-if="guide?.book" @click="clearBook">{{ t.bookClear }}</button>
          </span>
        </div>
        <input ref="bookFolderInput" type="file" webkitdirectory multiple hidden @change="onBookFiles" />
        <input ref="bookFilesInput" type="file" accept=".build" multiple hidden @change="onBookFiles" />
        <p class="quiet small">{{ t.bookHint }}</p>
        <p v-if="bookMsg" class="small">{{ bookMsg }}</p>
        <template v-if="guide?.book && bookView">
          <div class="guide-sum">
            <div>
              <strong>{{ guide.book.title }}</strong>
              <div class="quiet small">
                {{ guide.book.ascendancy }}<template v-if="guide.book.author"> · {{ t.bookBy(guide.book.author) }}</template>
                · {{ guide.character ? `${guide.character.character} · ${t.guideLevel(guide.character.level)}` : t.guideNoLevel }}
                <template v-if="guide.area"> · {{ guide.area.name }}</template>
              </div>
              <div v-if="guide.book.link" class="quiet small">{{ guide.book.link }}</div>
            </div>
          </div>
          <div class="stage-chips">
            <button :class="{ primary: guide.pinned === null }" @click="pinStage(null)">{{ t.bookAuto }}</button>
            <button
              v-for="(s, i) in guide.book.stages"
              :key="i"
              :class="['chip', { current: i === bookStageIdx, pinned: guide.pinned === i }]"
              @click="pinStage(i)"
            >{{ s.title }}</button>
          </div>
          <p class="quiet small">{{ t.bookPinHint }}</p>
          <div class="book-grid">
            <div>
              <h4>{{ t.bookGems }}</h4>
              <p v-if="bookView.dropped.length" class="small error">{{ t.bookDropped }}: {{ bookView.dropped.join(", ") }}</p>
              <div v-for="k in bookView.skills" :key="k.id" class="book-skill">
                <div>
                  <img v-if="k.icon" :src="k.icon" class="gem-icon" alt="" />
                  <strong>{{ k.name }}</strong>
                  <span v-if="k.isNew" class="pill on small">{{ t.guideNew }}</span>
                </div>
                <div class="small sups">
                  <span v-for="g in k.supports" :key="g.id" :class="{ fresh: !k.isNew && k.newSupports.has(g.id) }">{{ g.name }}</span>
                </div>
              </div>
            </div>
            <div>
              <h4>{{ t.bookPassives(bookView.passives, bookView.passivesAdded) }}</h4>
              <p class="quiet small">{{ bookView.prev ? t.bookNewNodes : t.bookAllNodes }}</p>
              <div class="small">
                <span v-for="n in bookView.newNodes" :key="n.id" :class="['node-chip', n.kind]">{{ n.name }}</span>
              </div>
              <h4>{{ t.bookGear }}</h4>
              <div v-for="i in bookView.items" :key="i.slot" :class="['book-item', { changed: i.changed }]">
                <div>
                  <span class="quiet">{{ slotName(i.slot) }}:</span> <strong>{{ i.unique || i.base }}</strong>
                  <span v-if="i.changed" class="pill on small">{{ t.guideNew }}</span>
                  <span v-if="i.from" class="quiet small"> · {{ t.bookFrom(i.from) }}</span>
                </div>
                <div v-for="l in i.lines" :key="l" class="quiet small">{{ l }}</div>
              </div>
            </div>
          </div>
        </template>
        <p v-else-if="!bookMsg" class="quiet">{{ t.bookNone }}</p>
      </section>
      <section v-show="tab === 'overview'" class="card wide">
        <div class="row">
          <h3>{{ t.guideTitle }}</h3>
          <span class="tools">
            <button v-if="guide" :class="{ primary: !guide.visible }" @click="showGuide(!guide.visible)">{{ guide.visible ? t.guideHide : t.guideShow }}</button>
            <button v-if="guide" @click="showTree">{{ t.treeTitle }}</button>
            <button v-if="guide?.visited.length" @click="resetRoute">{{ t.routeReset }}</button>
            <button v-if="guide?.plan" @click="clearGuide">{{ t.guideClear }}</button>
            <button v-else-if="!guide?.book" @click="openTab('gen')">{{ t.tabGen }}</button>
          </span>
        </div>
        <p class="quiet small">{{ t.guideHint }}</p>
        <div v-if="guide?.plan" class="guide-sum">
          <img v-if="guide.plan.main_skill.icon" :src="guide.plan.main_skill.icon" class="gem-icon big" alt="" />
          <div>
            <strong>{{ guide.plan.ascendancy }} · {{ guide.plan.main_skill.name }}</strong>
            <div class="quiet small">
              {{ guide.character ? `${guide.character.character} · ${t.guideLevel(guide.character.level)}` : t.guideNoLevel }}
              <template v-if="guide.area"> · {{ guide.area.name }}</template>
            </div>
          </div>
        </div>
        <p v-else-if="!guide?.book" class="quiet">{{ t.guideNoPlan }}</p>
        <div class="route-sum">
          <div class="row">
            <strong>{{ t.routeAct(route.act.act, route.done, route.total) }}</strong>
            <span v-if="route.here" class="quiet small">{{ t.routeHere }}: {{ route.here.name }}</span>
          </div>
          <div class="zones">
            <span v-for="a in route.act.areas" :key="a.id" :class="['zone', route.marks.get(a.id)]" :title="`lv ${a.level}`">
              {{ a.name }}<small> {{ a.level }}</small>
            </span>
          </div>
          <p class="quiet small">{{ t.routeHint }}</p>
        </div>
        <h4 class="quest-title">{{ t.questTitle }}</h4>
        <QuestList :guide="guide" />
        <p v-if="!settings.client_log_enabled" class="small error">{{ t.guideNeedLog }}</p>
      </section>
      <section v-show="tab === 'overview'" class="card wide">
        <div class="row">
          <h3>{{ t.sheetsTitle }}</h3>
          <span class="tools">
            <span class="quiet small">{{ t.sheetsCount(sheetCount) }}</span>
            <button @click="openSheets">{{ t.sheetsOpen }}</button>
          </span>
        </div>
        <p class="quiet small">{{ t.sheetsHint }}</p>
        <div class="note-form">
          <input v-model="noteTitle" :placeholder="t.sheetsNoteTitle" />
          <textarea v-model="noteText" rows="4" :placeholder="t.sheetsNoteText" />
          <div class="row">
            <span class="quiet small">{{ noteMsg }}</span>
            <button class="primary" :disabled="!noteTitle.trim() || !noteText.trim()" @click="saveNote">{{ t.sheetsSave }}</button>
          </div>
        </div>
      </section>
      <section v-show="tab === 'overview'" class="card wide">
        <h3>{{ t.hotkeys }}</h3>
        <div class="keys">
          <div class="key"><kbd>Ctrl</kbd><kbd>D</kbd><span>{{ t.hkCheck }}</span></div>
          <div class="key"><kbd>Ctrl</kbd><kbd>Alt</kbd><kbd>D</kbd><span>{{ t.hkPinned }}</span></div>
          <div class="key"><kbd>Ctrl</kbd><kbd>Alt</kbd><kbd>G</kbd><span>{{ t.guideTitle }}</span></div>
          <div class="key"><kbd>Ctrl</kbd><kbd>Alt</kbd><kbd>H</kbd><span>{{ t.hubKey }}</span></div>
          <div class="key"><kbd>Ctrl</kbd><kbd>Alt</kbd><kbd>T</kbd><span>{{ t.treeTitle }}</span></div>
          <div v-if="settings.hideout_key" class="key"><kbd v-for="k in settings.hideout_key.split('+')" :key="k">{{ k }}</kbd><span>{{ t.hkHideout }}</span></div>
          <div v-if="settings.wiki_key" class="key"><kbd v-for="k in settings.wiki_key.split('+')" :key="k">{{ k }}</kbd><span>{{ t.hkWiki }}</span></div>
        </div>
      </section>
      <section v-show="tab === 'settings'" class="card wide">
        <h3>{{ t.secGeneral }}</h3>
        <div class="form-grid">
          <label>
            {{ t.league }} PoE2
            <select v-if="leagues.poe2.length" v-model="settings.league_poe2">
              <option v-for="l in leagues.poe2" :key="l.id" :value="l.id">{{ l.text }}</option>
            </select>
            <input v-else v-model="settings.league_poe2" type="text" />
          </label>
          <label>
            {{ t.league }} PoE1
            <select v-if="leagues.poe1.length" v-model="settings.league_poe1">
              <option v-for="l in leagues.poe1" :key="l.id" :value="l.id">{{ l.text }}</option>
            </select>
            <input v-else v-model="settings.league_poe1" type="text" />
          </label>
          <label class="span2">
            {{ t.priceApi }}
            <input v-model.trim="settings.price_api_url" type="url" placeholder="https://…" />
            <span class="hint">{{ t.priceApiHint }}</span>
          </label>
          <label>
            {{ t.language }}
            <select v-model="settings.language">
              <option value="vi">Tiếng Việt</option>
              <option value="en">English</option>
            </select>
          </label>
          <label>
            {{ t.zoomSetting }}
            <select v-model.number="settings.ui_zoom">
              <option :value="100">100%</option>
              <option :value="115">115%</option>
              <option :value="130">130%</option>
            </select>
            <span class="hint">{{ t.zoomHint }}</span>
          </label>
          <label>
            {{ t.priceKeySetting }}
            <input v-model.trim="settings.price_key" type="text" placeholder="Ctrl+D" />
          </label>
          <label>
            {{ t.pinnedKeySetting }}
            <input v-model.trim="settings.pinned_key" type="text" placeholder="Ctrl+Alt+D" />
          </label>
          <label>
            {{ t.hideoutKeySetting }}
            <input v-model.trim="settings.hideout_key" type="text" placeholder="F5" />
          </label>
          <label>
            {{ t.wikiKeySetting }}
            <input v-model.trim="settings.wiki_key" type="text" placeholder="Alt+W" />
          </label>
          <span class="hint span2">{{ t.keyHint }} {{ t.keyOffHint }}</span>
        </div>
        <label class="check"><input v-model="settings.show_dock" type="checkbox" /> {{ t.dockSetting }}</label>
        <div class="actions-row">
          <button class="small" @click="resetWindows">{{ winResetNote || t.winReset }}</button>
        </div>
        <label class="check"><input v-model="settings.mod_tiers" type="checkbox" /> {{ t.modTiersSetting }}</label>
        <label class="check"><input v-model="settings.item_fit_auto" type="checkbox" /> {{ t.fitAutoSetting }}</label>
        <label class="check"><input v-model="settings.pob_keep_warm" type="checkbox" /> {{ t.fitWarmSetting }}</label>
        <p v-if="leaguesLoading" class="quiet small">{{ t.leaguesLoading }}</p>
        <p v-else-if="leagueError" class="quiet small">
          {{ t.leagueLoadFailed }} ({{ leagueError }})
          <a href="#" @click.prevent="loadLeagues">{{ t.retry }}</a>
        </p>
        <div class="actions-row">
          <button class="primary" @click="saveSettings">{{ savedNote ? t.saved : t.save }}</button>
        </div>
      </section>
      <section v-show="tab === 'settings'" class="card">
        <div class="row">
          <h3>{{ t.update }}</h3>
          <span class="quiet small">{{ t.version(appVersion) }}</span>
        </div>
        <div class="row">
          <span v-if="updateInfo?.available">{{ t.updateAvailable(updateInfo.available) }}</span>
          <span v-else-if="updateInfo" class="quiet">{{ t.updateNone }}</span>
          <span v-else />
          <button v-if="updateInfo?.available" class="primary" :disabled="!!updateBusy" @click="installUpdate">
            {{ updateBusy === "install" ? t.updateInstalling : t.updateInstall }}
          </button>
          <button v-else :disabled="!!updateBusy" @click="checkUpdate">
            {{ updateBusy === "check" ? t.updateChecking : t.updateCheck }}
          </button>
        </div>
        <p v-if="updateError" class="error small">{{ updateError }}</p>
      </section>
      <section v-show="tab === 'settings'" class="card">
        <h3>{{ t.dataTitle }}</h3>
        <label class="check"><input v-model="settings.data_update" type="checkbox" @change="saveSettings" /> {{ t.dataAuto }}</label>
        <p class="quiet small">{{ t.dataHint }}</p>
        <p v-if="dataStatus?.pending.length" class="small up">{{ t.dataPending }}</p>
        <p v-else-if="dataStatus?.active.length" class="small">{{ t.dataActive(dataStatus.active.length) }}</p>
        <table v-if="dataStatus?.versions.length" class="versions small">
          <tr v-for="v in dataStatus.versions" :key="v.key">
            <td>{{ t.dataKey(v.key) }}</td>
            <td><strong>{{ v.version }}</strong></td>
            <td class="quiet">
              <span v-if="v.next" class="up">{{ t.dataNext(v.next) }}</span>
              <span v-else-if="v.key === 'pob' || v.key.startsWith('neversink')" />
              <span v-else>{{ v.downloaded ? t.dataDownloaded : t.dataBundled }}</span>
            </td>
          </tr>
        </table>
        <p v-if="dataChecked" class="quiet small">{{ t.dataChecked(dataChecked) }}</p>
        <p v-if="dataStatus?.error" class="error small">{{ dataStatus.error }}</p>
        <div class="actions-row">
          <button :disabled="dataBusy" @click="checkData">{{ dataBusy ? t.updateChecking : t.dataCheck }}</button>
        </div>
      </section>
      <section v-show="tab === 'trade'" class="card wide">
        <h3>{{ t.clientLog }}</h3>
        <label class="check">
          <input v-model="settings.client_log_enabled" type="checkbox" />
          {{ t.clientLogEnable }}
        </label>
        <p class="quiet small">{{ t.clientLogHint }}</p>
        <div v-if="settings.client_log_enabled" class="leagues">
          <label v-for="g in (['poe2', 'poe1'] as Game[])" :key="g">
            {{ t.clientLogPath(gameLabel(g)) }}
            <span class="pathrow">
              <input v-model.trim="settings[logKey(g)]" type="text" placeholder="…\logs\Client.txt" @change="checkLogPath(g)" />
              <button @click="detectLog(g)">{{ t.clientLogDetect }}</button>
            </span>
            <span v-if="logExists[g] === true" class="small up">✓ {{ t.clientLogFound }}</span>
            <span v-else-if="logExists[g] === false" class="small error">{{ t.clientLogNotFound }}</span>
          </label>
          <p v-if="detectNote" class="quiet small">{{ detectNote }}</p>
          <label class="check">
            <input v-model="settings.trade_notify" type="checkbox" />
            {{ t.tradeNotify }}
          </label>
          <button class="primary" @click="saveSettings">{{ savedNote ? t.saved : t.save }}</button>
        </div>
        <template v-if="settings.client_log_enabled || whispers.length">
          <div class="row">
            <h3>{{ t.whispers }}</h3>
            <button v-if="whispers.length" @click="clearWhispers">{{ t.whisperClear }}</button>
          </div>
          <p v-if="!whispers.length" class="quiet">{{ t.whispersEmpty }}</p>
          <ul>
            <li v-for="(w, i) in whispers" :key="i" class="whisper">
              <div>
                <span class="quiet small">{{ w.time.slice(11) }} · {{ gameLabel(w.game) }}</span>
                <strong> {{ w.player }}</strong>
                <span class="quiet"> {{ w.incoming ? (w.trade ? t.wantsToBuy : "") : t.youWrote }}</span>
                <template v-if="w.trade">
                  <span class="accent"> {{ w.trade.item }}</span>
                  <strong v-if="w.trade.price"> · {{ w.trade.price }}</strong>
                  <div v-if="w.trade.stash_tab !== null && w.trade.left !== null && w.trade.top !== null" class="quiet small">
                    {{ t.stashPos(w.trade.stash_tab, w.trade.left, w.trade.top) }}
                  </div>
                </template>
                <div v-else class="small">{{ w.message }}</div>
              </div>
              <span v-if="w.incoming" class="actions">
                <button @click="copyText(`r${i}`, `@${w.player} `)">{{ copiedKey === `r${i}` ? t.copied : t.copyReply }}</button>
                <button @click="copyText(`i${i}`, `/invite ${w.player}`)">{{ copiedKey === `i${i}` ? t.copied : t.copyInvite }}</button>
              </span>
            </li>
          </ul>
        </template>
      </section>
      <section v-show="tab === 'maps'" class="card wide">
        <div class="row">
          <h3>{{ t.msTitle }}</h3>
          <span class="tools">
            <span class="seg">
              <button v-for="r in (['today', 'week', 'all'] as const)" :key="r" :class="{ on: msRange === r }" @click="msRange = r">
                {{ r === "today" ? t.msToday : r === "week" ? t.msWeek : t.msAll }}
              </button>
            </span>
            <span class="seg">
              <button v-for="g in (['poe2', 'poe1'] as Game[])" :key="g" :class="{ on: msGame === g }" @click="loadMaps(g)">{{ gameLabel(g) }}</button>
            </span>
          </span>
        </div>
        <p class="quiet small">{{ t.msHint }}</p>
        <p v-if="!settings.client_log_enabled" class="small error">{{ t.msNeedLog }}</p>
        <div class="tiles">
          <div class="tile"><span class="label">{{ t.msCount }}</span><strong>{{ msStats.count }}</strong></div>
          <div class="tile"><span class="label">{{ t.msAvg }}</span><strong>{{ msStats.avg ? fmtDur(msStats.avg) : "–" }}</strong></div>
          <div class="tile"><span class="label">{{ t.msRate }}</span><strong>{{ msStats.rate ? msStats.rate.toFixed(1) : "–" }}</strong></div>
          <div class="tile"><span class="label">{{ t.msShare }}</span><strong>{{ msStats.share ? `${msStats.share.toFixed(0)}%` : "–" }}</strong></div>
        </div>
        <div v-if="ms?.active" class="ms-active">
          <span class="big-dot on" />
          <div>
            <span class="label">{{ t.msNow }}</span>
            <div><strong>{{ ms.active.name }}</strong> <span class="quiet">· lv {{ ms.active.level }}</span></div>
          </div>
          <strong class="ms-timer">{{ fmtDur(msActiveSecs) }}</strong>
        </div>
        <p v-if="!msRuns.length" class="quiet">{{ t.msEmpty }}</p>
        <ul v-else>
          <li v-for="r in msRuns.slice(0, 100)" :key="`${r.id}-${r.seed}-${r.started}`" class="ms-row">
            <span class="quiet">{{ msRange === "today" ? "" : dayOf(r.started).slice(5) + " " }}{{ fmtClock(r.started) }}</span>
            <span>{{ r.name }} <span class="quiet small">· lv {{ r.level }}</span></span>
            <span class="quiet small">{{ r.entries > 1 ? t.msPortals(r.entries) : "" }}</span>
            <strong :class="{ up: ms?.active?.seed === r.seed && ms?.active?.id === r.id }">{{ fmtDur(ms?.active?.seed === r.seed && ms?.active?.id === r.id ? msActiveSecs : r.in_map) }}</strong>
          </li>
        </ul>
        <div v-if="ms?.runs.length" class="actions-row">
          <button class="small" @click="clearMaps">{{ t.msClear }}</button>
        </div>
      </section>
      <section v-show="tab === 'maps'" class="card wide">
        <h3>{{ t.mapWarn }}</h3>
        <p class="quiet small">{{ t.mapWarnHint }}</p>
        <div class="two">
          <label v-for="g in (['poe2', 'poe1'] as Game[])" :key="g">
            {{ t.mapWarnFor(gameLabel(g)) }}
            <textarea rows="5" :value="dangerText(g)" @change="setDanger(g, ($event.target as HTMLTextAreaElement).value)" />
          </label>
        </div>
        <button class="primary" @click="saveSettings">{{ savedNote ? t.saved : t.save }}</button>
      </section>
      <section v-show="tab === 'prices'" class="card wide">
        <div class="row">
          <h3>{{ t.rates }}</h3>
          <span class="tools">
            <span class="seg">
              <button v-for="g in (['poe2', 'poe1'] as Game[])" :key="g" :class="{ on: rateGame === g }" @click="pickRateGame(g)">
                {{ gameLabel(g) }}
              </button>
            </span>
            <button :disabled="ratesLoading" @click="loadRates">{{ t.watchRefresh }}</button>
          </span>
        </div>
        <p class="quiet small">{{ t.ratesHint }}</p>
        <p v-if="ratesLoading && !rates" class="quiet">{{ t.ratesLoading }}</p>
        <p v-else-if="!rates && !ratesError" class="quiet">{{ t.ratesNone }}</p>
        <p v-if="ratesError" class="error small">{{ ratesError }}</p>
        <template v-if="rates && rates.rows.length">
          <div class="conv">
            <strong>{{ t.convert }}</strong>
            <input v-model.number="conv.amount" type="number" min="0" step="any" />
            <select v-model="conv.from">
              <option v-for="r in rates.rows" :key="r.name" :value="r.name">{{ r.name }}</option>
            </select>
            <span>=</span>
            <strong class="accent">{{ converted === null ? "–" : fmtPrice(converted) }}</strong>
            <select v-model="conv.to">
              <option v-for="r in rates.rows" :key="r.name" :value="r.name">{{ r.name }}</option>
            </select>
          </div>
          <ul>
            <li v-for="r in rates.rows" :key="r.name" class="rate-row">
              <span><img v-if="iconFor(rateGame, { name: r.name })" :src="iconFor(rateGame, { name: r.name })" class="item-icon-sm" alt="" />{{ r.name }}</span>
              <strong>{{ fmtPrice(r.value) }} {{ rates.primary }}</strong>
              <span class="quiet">{{ r.secondary_value !== null && rates.secondary ? `${fmtPrice(r.secondary_value)} ${rates.secondary}` : "" }}</span>
            </li>
          </ul>
          <p class="quiet small">{{ rates.league }} · {{ t.ratesFrom(rates.source, new Date(rates.updated_at)) }}</p>
        </template>
      </section>
      <RegexTool v-show="tab === 'maps'" :danger="{ poe2: settings.map_danger_poe2, poe1: settings.map_danger_poe1 }" />
      <section v-show="tab === 'prices'" class="card wide">
        <div class="row">
          <h3>{{ t.lf }}</h3>
          <span class="tools">
            <span class="seg">
              <button v-for="g in (['poe2', 'poe1'] as Game[])" :key="g" :class="{ on: lfGame === g }" @click="loadFilters(g)">
                {{ gameLabel(g) }}
              </button>
            </span>
            <button @click="loadFilters()">{{ t.watchRefresh }}</button>
          </span>
        </div>
        <p class="quiet small">{{ t.lfHint }}</p>
        <p v-if="!settings.price_api_url.trim()" class="quiet">{{ t.ratesNoBackend }}</p>
        <p v-else-if="!lfFiles.length" class="quiet small">{{ t.lfNone }} {{ lfDir }}</p>
        <template v-else>
        <p v-if="lfLevel" class="small">
          {{ t.lfHint2(lfLevel.character, lfLevel.level, t.lfStages[lfLevel.stage]) }}
          <button v-if="lfStage !== lfLevel.stage" class="small" @click="applyStage(lfLevel.stage)">{{ t.lfApply }}</button>
        </p>
        <p v-else-if="!settings.client_log_enabled" class="quiet small">{{ t.lfHintOff }}</p>
        <div class="nums">
          <label>
            {{ t.lfStage }}
            <select :value="lfStage" @change="applyStage(($event.target as HTMLSelectElement).value as Stage | '')">
              <option v-for="st in stages" :key="st" :value="st">{{ t.lfStages[st] }}</option>
              <option value="">{{ t.lfCustom }}</option>
            </select>
          </label>
          <label>
            {{ t.lfSource }}
            <select v-model="lf.source">
              <option v-for="f in lfFiles" :key="f" :value="f">{{ f }}</option>
            </select>
          </label>
          <label>{{ t.lfMin(lfUnit) }} <input v-model.number="lf.min" type="number" min="0" step="any" @input="lfStage = ''" /></label>
          <label>{{ t.lfHigh(lfUnit) }} <input v-model.number="lf.high" type="number" min="0" step="any" @input="lfStage = ''" /></label>
          <button class="primary" :disabled="lfBusy || !lf.source" @click="buildFilter">{{ lfBusy ? t.lfBuilding : t.lfBuild }}</button>
        </div>
        </template>
        <p v-if="lfResult" class="small up">✓ {{ t.lfDone(lfResult) }}</p>
        <p v-if="filterAuto && filterAuto.game === lfGame" class="small up">
          ✓ {{ t.lfAuto(filterAuto.path, filterAuto.version) }}
        </p>
        <p class="quiet small">{{ t.lfAutoHint }}</p>
        <p v-if="lfError" class="error small">{{ lfError }}</p>
      </section>
      <section v-show="tab === 'prices'" class="card wide">
        <div class="row">
          <h3>{{ t.watch }}</h3>
          <button :disabled="watchLoading" @click="loadWatch">{{ t.watchRefresh }}</button>
        </div>
        <p class="quiet small">{{ t.watchHint }}</p>
        <p v-if="!watchList.length" class="quiet">{{ t.watchEmpty }}</p>
        <ul>
          <li v-for="w in watchList" :key="w.id" class="watch-row">
            <span>
              <img v-if="iconFor(w.game, { name: w.name })" :src="iconFor(w.game, { name: w.name })" class="item-icon-sm" alt="" />
              <span :class="`rarity-${w.rarity}`">{{ w.name }}</span>
              <span class="quiet"> · {{ gameLabel(w.game) }}</span>
            </span>
            <span v-if="w.current">
              <strong>{{ fmtPrice(w.current.value) }} {{ w.current.primary }}</strong>
              <span v-if="w.change_pct !== null" :class="w.change_pct >= 0 ? 'up' : 'down'">
                {{ w.change_pct >= 0 ? "▲" : "▼" }} {{ Math.abs(w.change_pct).toFixed(1) }}%
              </span>
            </span>
            <span v-else class="quiet">{{ t.watchNoPrice }}</span>
            <button class="x" :title="t.watchRemove" @click="removeWatch(w.id)">✕</button>
          </li>
        </ul>
      </section>
      <section v-show="tab === 'build' && (!pobBuild || pobOpen)" class="card wide">
        <h3>{{ t.pob }}</h3>
        <p class="quiet small">{{ t.pobHint }}</p>
        <textarea v-model="pobInput" rows="3" class="mono full" placeholder="https://pobb.in/… / eNrtfQ…" />
        <div class="tabs">
          <button class="primary" :disabled="pobBusy || !pobInput.trim()" @click="importPob">{{ pobBusy ? t.pobImporting : t.pobImport }}</button>
        </div>
        <p v-if="pobError" class="error small">{{ pobError }}</p>
      </section>
      <template v-if="pobBuild">
        <CharacterView v-show="tab === 'build'" :build="pobBuild" :name="pobName" :icons="pobIcons" :eng-ready="engReady" :guide="guide">
          <template #actions>
            <button :aria-expanded="pobOpen" @click="pobOpen = !pobOpen">{{ t.chReimport }}</button>
            <button @click="clearPob">{{ t.pobClear }}</button>
          </template>
        </CharacterView>
        <section v-show="tab === 'build'" class="card wide score">
          <h3>{{ t.sc }}</h3>
          <p v-if="pobBuild.game !== 'poe2'" class="quiet">{{ t.scPoe2 }}</p>
          <template v-else>
            <p class="quiet small">{{ t.scHint }}</p>
            <div class="tabs">
              <button class="primary" :disabled="!engReady || scoreBusy" @click="runScore">{{ scoreBusy ? t.scRunning : t.scRun }}</button>
            </div>
            <p v-if="!engReady" class="quiet small">{{ t.engNeed }}</p>
            <p v-if="scoreError" class="error small">{{ scoreError }}</p>
            <p v-if="scoreStale" class="small warn">{{ t.scStale(scoreStale.built, scoreStale.now) }}</p>
            <template v-if="score">
              <div class="score-head">
                <span :class="['score-total', scoreClass(score.score.total)]">{{ Math.round(score.score.total) }}</span>
                <span>
                  <strong>{{ t.scTotal }}</strong>
                  <span v-if="score.previous" class="quiet small"> · {{ t.scPrev(Math.round(score.previous.total), score.score.total - score.previous.total) }}</span>
                </span>
              </div>
              <div v-for="c in score.score.categories" :key="c.key" class="score-row">
                <span class="small">{{ t.scCats[c.key] }}</span>
                <span class="score-bar"><span :class="scoreClass(c.score)" :style="{ width: `${c.score}%` }" /></span>
                <span class="small mono">{{ Math.round(c.score) }}</span>
              </div>
              <h4>{{ t.scTodo }}</h4>
              <p v-if="!scoreTodos.length" class="quiet small">{{ t.scNone }}</p>
              <ol v-else class="score-todo">
                <li v-for="(x, i) in scoreTodos" :key="i">
                  <span>{{ todoText(x) }}</span>
                  <span v-if="x.gain > 0" class="small up">{{ t.scGain(x.gain) }}</span>
                </li>
              </ol>
              <p class="quiet small">{{ t.scBench(score.score.bench.level, fmtN(score.score.bench.dps), fmtN(score.score.bench.ehp), score.score.bench.version) }}</p>
            </template>
          </template>
        </section>
        <section v-show="tab === 'build'" v-if="pobBuild.game === 'poe2'" class="card wide weights">
          <h3>{{ t.sw }}</h3>
          <p class="quiet small">{{ t.swHint }}</p>
          <div class="tabs">
            <label>{{ t.swGoal }}
              <select v-model="swGoal" @change="swSlots && runWeights(false)">
                <option v-for="g in ['balanced', 'offence', 'defence']" :key="g" :value="g">{{ t.swGoals[g] }}</option>
              </select>
            </label>
            <button class="primary" :disabled="!engReady || swBusy" @click="runWeights(false)">{{ swBusy ? t.swRunning : t.swRun }}</button>
            <button v-if="swSlots" :disabled="!engReady || swBusy" @click="runWeights(true)">{{ t.swRefresh }}</button>
          </div>
          <p v-if="!engReady" class="quiet small">{{ t.engNeed }}</p>
          <p v-if="swError" class="error small">{{ swError }}</p>
          <div v-if="swSlots" class="sw-grid">
            <div v-for="s in swSlots" :key="s.slot" class="sw-slot">
              <div class="sw-head">
                <strong>{{ pobSlotName(s.slot) }}</strong>
                <span class="quiet small">{{ s.item ?? `${t.swEmpty} · ${s.base}` }}</span>
              </div>
              <p v-if="!swLines(s).length" class="quiet small">{{ t.swNone }}</p>
              <ul v-else class="sw-lines">
                <li v-for="l in swLines(s)" :key="l.text">
                  <span :class="['chip', l.need ? 'need' : 'useful']">{{ l.need ? t.swNeed : t.swUseful }}</span>
                  <span class="small">{{ l.text }}</span>
                  <span class="sw-bar"><span :style="{ width: `${(100 * l.gain) / swLines(s)[0].gain}%` }" /></span>
                </li>
              </ul>
              <p v-if="guideLines(s.slot).length" class="quiet small">{{ t.swGuide }} {{ guideLines(s.slot).join(" · ") }}</p>
              <div class="tabs">
                <button :disabled="!swLines(s).length || swTrading === s.slot" @click="tradeSlot(s)">{{ swTrading === s.slot ? t.swTrading : t.swTrade }}</button>
                <button :disabled="!swLines(s).length" @click="copySlot(s)">{{ swCopied === s.slot ? t.swCopied : t.swCopy }}</button>
              </div>
            </div>
          </div>
          <p v-if="swSlots && swMaxLevel" class="quiet small">{{ t.swLevel(swMaxLevel) }}</p>
        </section>
        <section v-show="tab === 'build'" v-if="pobBuild.game === 'poe2'" class="card wide tweak">
          <h3>{{ t.tw }}</h3>
          <p class="quiet small">{{ t.twHint }}</p>
          <div class="tabs">
            <label>{{ t.swGoal }}
              <select v-model="twGoal">
                <option v-for="g in ['balanced', 'offence', 'defence']" :key="g" :value="g">{{ t.swGoals[g] }}</option>
              </select>
            </label>
            <button class="primary" :disabled="!engReady || twBusy" @click="runTweak">{{ twBusy && !tw ? t.twRunning : t.twRun }}</button>
            <button v-if="twCanUndo" :disabled="twBusy" @click="undoTweak">{{ t.twUndo }}</button>
          </div>
          <p v-if="!engReady" class="quiet small">{{ t.engNeed }}</p>
          <p v-if="twError" class="error small">{{ twError }}</p>
          <p v-if="twMsg" class="small up">✓ {{ twMsg }}</p>
          <template v-if="tw">
            <p v-if="!tw.steps.length" class="quiet small">{{ t.twNone }}</p>
            <template v-else>
              <ol class="tw-steps">
                <li v-for="(x, i) in tw.steps" :key="i">
                  <span :class="['chip', x.kind === 'support' ? 'useful' : 'need']">{{ x.kind === "support" ? "Support" : "Passive" }}</span>
                  <span class="small">{{ twStepText(x) }}</span>
                  <span class="small tw-d">
                    <span v-for="d in twDelta(twPrev(i), x.after)" :key="d.label" :class="d.good ? 'up' : 'down'">{{ d.label }} {{ d.text }}</span>
                  </span>
                </li>
              </ol>
              <p class="small">
                {{ t.twTotal }}
                <span v-for="d in twDelta(tw.before, tw.after)" :key="d.label" :class="['tw-total', d.good ? 'up' : 'down']">{{ d.label }} {{ d.text }}</span>
              </p>
              <p class="quiet small">{{ t.twRespec }}</p>
              <div class="tabs">
                <button class="primary" :disabled="twBusy" @click="applyTweak">{{ t.twApply }}</button>
                <button :disabled="twBusy" @click="copyTweak">{{ t.twCode }}</button>
              </div>
            </template>
          </template>
        </section>
        <section v-show="tab === 'build'" class="card wide">
          <h3>{{ t.bp }}</h3>
          <p v-if="pobBuild.game !== 'poe2'" class="quiet">{{ t.bpPoe1 }}</p>
          <p v-else-if="!pobBuild.specs?.length" class="quiet">{{ t.bpNoTree }}</p>
          <template v-else>
            <p class="quiet small">{{ t.bpHint }}</p>
            <label>{{ t.bpName }} <input v-model="bpName" /></label>
            <label v-if="pobBuild.specs.length > 1">{{ t.bpSpec }}
              <select v-model="bpSpec">
                <option v-for="(sp, i) in pobBuild.specs" :key="i" :value="String(i)">{{ sp.title ?? `#${i + 1}` }}</option>
                <option value="">{{ t.bpAll }}</option>
              </select>
            </label>
            <div class="tabs">
              <button class="primary" @click="exportPlanner">{{ t.bpExport }}</button>
            </div>
            <template v-if="bpResult">
              <p class="small up">✓ {{ t.bpDone(bpResult.files.length, bpResult.dir) }}</p>
              <ul class="small"><li v-for="f in bpResult.files" :key="f" class="mono">{{ f }}</li></ul>
              <p v-if="bpResult.missing_nodes || bpResult.missing_gems" class="small error">{{ t.bpMissing(bpResult.missing_nodes, bpResult.missing_gems) }}</p>
            </template>
            <p v-if="bpError" class="error small">{{ bpError }}</p>
          </template>
        </section>
      </template>
      <section v-show="tab === 'gen'" class="card wide">
        <h3>{{ t.gen }}</h3>
        <p class="quiet small">{{ t.genHint }}</p>
        <div class="tabs">
          <label>{{ t.stage }}
            <select v-model="genStage">
              <option value="">{{ t.stageCustom }}</option>
              <option value="leveling">{{ t.stageLeveling }}</option>
              <option value="early_maps">{{ t.stageEarly }}</option>
              <option value="endgame">{{ t.stageEnd }}</option>
            </select>
          </label>
          <label>{{ t.genClass }}
            <select v-model="genClass"><option v-for="c in genClasses" :key="c.name" :value="c.name">{{ c.name }}</option></select>
          </label>
          <label>{{ t.genAsc }}
            <select v-model="genAsc"><option v-for="a in genAscList" :key="a" :value="a">{{ a }}</option></select>
          </label>
          <label>{{ t.genLevel }} <input v-model.number="genLevel" type="number" min="2" max="100" style="width: 4.5em" /></label>
          <label>{{ t.genDefence }}
            <select v-model="genDefence">
              <option value="">{{ t.genAuto }}</option>
              <option v-for="(label, key) in t.genDefences" :key="key" :value="key">{{ label }}</option>
            </select>
          </label>
        </div>
        <template v-if="myClassCards.length">
          <h3>{{ t.labMine }}</h3>
          <ul class="lab-list">
            <li v-for="c in myClassCards" :key="`${c.skill.id}${c.ascendancy}${c.level}`" class="lab-card">
              <div class="lab-head">
                <img v-if="c.skill.icon" :src="c.skill.icon" class="gem-icon" alt="" />
                <strong>{{ c.skill.name }}</strong>
                <span class="quiet small">{{ c.ascendancy }} · {{ t.pobLevel(c.level) }}</span>
              </div>
              <div class="small">{{ t.labDelivery[c.style.delivery] ?? c.style.delivery }} · {{ t.labElement[c.style.element] ?? c.style.element }} · {{ weaponName(c.weapon, c.style.delivery) }}</div>
              <div class="small">{{ t.stDps }} <span class="accent">{{ fmtN(c.dps) }}</span> · {{ t.stEhp }} {{ fmtN(c.ehp) }}<template v-if="c.minions > 1"> · {{ t.labMinions(c.minions) }}</template></div>
              <div v-if="c.auras.length" class="quiet small">{{ t.labAuras }}: {{ c.auras.map((a) => a.name).join(", ") }}</div>
              <div v-if="c.combo.length" class="quiet small">{{ t.labCombo }}: {{ c.combo.map((x) => x.gem.name).join(", ") }}</div>
              <div v-if="c.shortage > 0" class="quiet small">{{ t.labShortage(Math.ceil(c.shortage)) }}</div>
              <div v-if="c.mana_uptime < 0.95" class="quiet small">{{ t.labMana(Math.round(c.mana_uptime * 100)) }}</div>
              <div v-if="c.doubtful" class="quiet small">{{ t.labDoubt }}</div>
              <div v-if="c.dps < 1" class="quiet small">{{ t.labNoDps }}</div>
              <div class="gear-actions">
                <button @click="openLab(c)">{{ t.labOpen }}</button>
                <button @click="saveMine(myCards.filter((x) => x !== c))">{{ t.labForget }}</button>
              </div>
            </li>
          </ul>
        </template>
        <template v-if="labCards.length">
          <h3>{{ t.labTitle(genClass, labCards.length) }}</h3>
          <p class="quiet small">{{ t.labHint }}</p>
          <ul class="lab-list">
            <li v-for="c in labCards" :key="c.index" class="lab-card">
              <div class="lab-head">
                <img v-if="c.skill.icon" :src="c.skill.icon" class="gem-icon" alt="" />
                <strong>{{ c.skill.name }}</strong>
                <span class="quiet small">{{ c.ascendancy }}</span>
              </div>
              <div class="small">{{ t.labDelivery[c.style.delivery] ?? c.style.delivery }} · {{ t.labElement[c.style.element] ?? c.style.element }} · {{ weaponName(c.weapon, c.style.delivery) }}</div>
              <div class="small">{{ t.stDps }} <span class="accent">{{ fmtN(c.dps) }}</span> · {{ t.stEhp }} {{ fmtN(c.ehp) }}<template v-if="c.minions > 1"> · {{ t.labMinions(c.minions) }}</template></div>
              <div v-if="c.auras.length" class="quiet small">{{ t.labAuras }}: {{ c.auras.map((a) => a.name).join(", ") }}</div>
              <div v-if="c.combo.length" class="quiet small">{{ t.labCombo }}: {{ c.combo.map((x) => x.gem.name).join(", ") }}</div>
              <div v-if="c.shortage > 0" class="quiet small">{{ t.labShortage(Math.ceil(c.shortage)) }}</div>
              <div v-if="c.mana_uptime < 0.95" class="quiet small">{{ t.labMana(Math.round(c.mana_uptime * 100)) }}</div>
              <div v-if="c.doubtful" class="quiet small">{{ t.labDoubt }}</div>
              <button @click="openLab(c)">{{ t.labOpen }}</button>
            </li>
          </ul>
          <h3>{{ t.labCustom }}</h3>
        </template>
        <p v-if="labError" class="error small">{{ labError }}</p>
        <label>{{ t.genSkill }}
          <input v-model="genQuery" :placeholder="t.genSearch" />
          <select v-model="genSkill" size="6" class="full">
            <option v-for="s in genSkillList" :key="s.id" :value="s.id">{{ s.fits_class ? "" : "· " }}{{ s.name }} · {{ t.genUnlock(s.unlock) }} · {{ s.tags.filter((x) => x !== "grants_active_skill").join(", ") }}</option>
          </select>
        </label>
        <p class="quiet small">{{ t.genSkillNote(genFitCount, genSkills.length - genFitCount) }}<template v-if="genStage"> {{ t.stageNote[genStage] }}</template></p>
        <div class="tabs">
          <button class="primary" :disabled="!engReady || fullBusy || !genClass || !genAsc || !genSkill" @click="buildFull">{{ fullBusy ? t.labFullBusy : t.labFull }}</button>
          <button :disabled="fullBusy || !genClass || !genAsc || !genSkill" @click="runGen">{{ t.genRun }}</button>
          <button v-if="genStage" :disabled="!engReady || genSuggestBusy || !genAsc" @click="suggestGen">{{ genSuggestBusy ? (genSuggestProgress ? t.suggestProgress(genSuggestProgress.done, genSuggestProgress.total) : t.optBusy) : t.suggestRun }}</button>
        </div>
        <p class="quiet small">{{ t.labFullHint }}</p>
        <p v-if="!engReady" class="quiet small">{{ t.engNeed }}</p>
        <p v-if="genError" class="error small">{{ genError }}</p>
        <template v-if="genSuggest.length">
          <h3>{{ t.suggestTitle }}</h3>
          <ol class="small">
            <li v-for="sg in genSuggest" :key="sg.skill.id">
              <img v-if="sg.skill.icon" :src="sg.skill.icon" class="gem-icon" alt="" /><strong>{{ sg.skill.name }}</strong> · {{ t.stDps }} {{ fmtN(sg.stats.dps) }} · {{ t.stEhp }} {{ fmtN(sg.stats.ehp) }}
              <button @click="useSuggestion(sg)">{{ t.suggestUse }}</button>
            </li>
          </ol>
          <p class="quiet small">{{ t.suggestNote }}</p>
        </template>
      </section>
      <template v-if="genResult">
        <section v-show="tab === 'gen'" class="card">
          <h3>{{ genResult.ascendancy }} · {{ genResult.main_skill.name }}</h3>
          <div class="tabs">
            <button :class="{ primary: !guideFollowing }" :disabled="guideFollowing" @click="followGen">{{ guideFollowing ? `✓ ${t.guideFollowing}` : t.guideFollow }}</button>
          </div>
          <p class="small">{{ t.genPoints(genResult.passives.length) }} · {{ t.genDefences[genResult.defence] }} · {{ t.pobLevel(genResult.level) }}</p>
          <p class="small quiet">{{ t.genKeywords }}: {{ genResult.keywords.join(", ") }}</p>
          <div class="tabs">
            <button :disabled="!engReady || genStatsBusy" @click="calcGen">{{ genStatsBusy ? t.engCalcing : t.engCalc }}</button>
          </div>
          <p v-if="!engReady" class="quiet small">{{ t.engNeed }}</p>
          <dl v-if="genStats" class="stats small">
            <dt>{{ t.stDps }}</dt><dd class="accent">{{ fmtN(genStats.dps) }}</dd>
            <dt>{{ t.stEhp }}</dt><dd>{{ fmtN(genStats.ehp) }}</dd>
            <dt>{{ t.stLife }} / {{ t.stEs }} / {{ t.stMana }}</dt><dd>{{ fmtN(genStats.life) }} / {{ fmtN(genStats.energy_shield) }} / {{ fmtN(genStats.mana) }}</dd>
            <dt>{{ t.stArmour }} / {{ t.stEvasion }}</dt><dd>{{ fmtN(genStats.armour) }} / {{ fmtN(genStats.evasion) }}</dd>
            <dt>{{ t.stRes }}</dt><dd>{{ genStats.fire }}% / {{ genStats.cold }}% / {{ genStats.lightning }}% / {{ genStats.chaos }}%</dd>
          </dl>
          <p v-if="genStats" class="quiet small">{{ genResult.weapon ? t.labGearNote : t.engGenNote }}</p>
          <div class="tabs">
            <label>{{ t.optGoal }}
              <select v-model="genGoal">
                <option value="balanced">{{ t.optBalanced }}</option>
                <option value="offence">{{ t.optOffence }}</option>
                <option value="defence">{{ t.optDefence }}</option>
              </select>
            </label>
            <button class="primary" :disabled="!engReady || genOptBusy || genStatsBusy" @click="optimizeGen">{{ genOptBusy ? t.optBusy : t.optRun }}</button>
          </div>
          <template v-if="genOpt">
            <p class="small up">✓ {{ t.optDone }}</p>
            <p class="small">{{ t.stDps }}: {{ fmtN(genOpt.before.dps) }} → <strong class="accent">{{ fmtN(genOpt.after.dps) }}</strong> ({{ pct(genOpt.before.dps, genOpt.after.dps) }}) · {{ t.stEhp }}: {{ fmtN(genOpt.before.ehp) }} → <strong>{{ fmtN(genOpt.after.ehp) }}</strong> ({{ pct(genOpt.before.ehp, genOpt.after.ehp) }})</p>
            <details class="small quiet"><summary>{{ t.optLog }}</summary><ul><li v-for="(l, i) in genOpt.log" :key="i">{{ l }}</li></ul></details>
          </template>
          <p v-if="genStatsError" class="error small">{{ genStatsError }}</p>
          <h3>{{ t.genAscNodes }}</h3>
          <ol class="small"><li v-for="(a, i) in genResult.ascendancy_nodes" :key="i">{{ a.name }} <span class="quiet">(~{{ t.pobLevel(a.level) }})</span></li></ol>
          <h3>{{ t.genSend }}</h3>
          <label>{{ t.bpName }} <input v-model="genName" /></label>
          <div class="tabs"><button class="primary" @click="sendGen">{{ t.genSend }}</button></div>
          <p v-if="genSent" class="small up">✓ {{ t.genSent(genSent) }}</p>
        </section>
        <section v-show="tab === 'gen'" class="card wide">
          <h3>{{ t.gdTitle }}</h3>
          <p class="quiet small">{{ t.gdHint }}</p>
          <div class="skill-group">
            <div class="skill-main">
              <img v-if="genResult.main_skill.icon" :src="genResult.main_skill.icon" class="gem-icon big" alt="" />
              <span class="gem active">{{ genResult.main_skill.name }}</span>
              <span class="quiet small"> · {{ t.gdMain }} · {{ t.gdGemLevel(gemLevel(genResult.level)) }}<template v-if="genResult.main_skill.unlock"> · {{ t.genUnlock(genResult.main_skill.unlock) }}</template></span>
            </div>
            <ol class="skill-supports">
              <li v-for="s in genResult.supports" :key="s.id">
                <img v-if="s.icon" :src="s.icon" class="gem-icon" alt="" />
                <span class="gem support">{{ s.name }}</span>
                <span v-if="s.unlock" class="quiet small"> · {{ t.genUnlock(s.unlock) }}</span>
                <div v-if="s.text" class="quiet small">{{ s.text }}</div>
              </li>
            </ol>
            <p v-if="!genResult.supports.length" class="quiet small">{{ t.gdNoSupport }}</p>
            <p v-if="genResult.weapon" class="small">{{ t.labWeapon }}: {{ weaponName(genResult.weapon, labOpened?.style.delivery) }}</p>
            <p v-if="genResult.auras?.length" class="small">{{ t.labAuras }}: {{ genResult.auras.map((a) => a.name).join(", ") }}</p>
            <template v-if="genResult.extras?.length">
              <h4>{{ t.labCombo }}</h4>
              <ul class="lab-extras">
                <li v-for="x in genResult.extras" :key="x.gem.id">
                  <strong>{{ x.gem.name }}</strong> <span class="pill off">{{ t.labRole[x.role] ?? x.role }}</span>
                  <div class="quiet small">{{ t.labRoleWhy[x.role] }}<template v-if="x.gives.length"> {{ t.labGives(x.gives.map(givesText).join(", ")) }}</template></div>
                  <div v-if="x.supports.length" class="small">{{ t.labExtraSupports }}: {{ x.supports.map((s) => s.name).join(", ") }}</div>
                </li>
              </ul>
            </template>
            <template v-if="genResult.gear?.length">
              <h4>{{ t.labGear }}</h4>
              <p class="quiet small">{{ t.labGearHint }}</p>
              <div class="gear-budget">
                <label>{{ t.gpBudget }} <input v-model.number="gearBudget" type="number" min="0" step="any" /></label>
                <select v-model="gearUnit" :aria-label="t.gpBudget">
                  <option value="primary">{{ gearRate?.primary ?? "divine" }}</option>
                  <option v-if="!gearRate || gearRate.secondary" value="secondary">{{ gearRate?.secondary ?? "exalted" }}</option>
                </select>
                <button v-if="gearStep" @click="gearStop = true">{{ t.gpStop }}</button>
                <button v-else class="primary" :disabled="!!gearBusy" @click="priceAllGear">{{ t.gpAll }}</button>
              </div>
              <p class="quiet small">{{ gearStep ? t.gpProgress(gearStep.n, gearStep.all) : t.gpHint }}</p>
              <div v-if="gearPlan" class="gear-plan">
                <strong>{{ t.gpPlan }}</strong>
                <ol v-if="gearPlan.buy.length">
                  <li v-for="s in gearPlan.buy" :key="s">{{ t.labSlot[s] ?? s }} <span class="accent">{{ gearMoney(gearPrices[s]?.price ?? 0) }}</span></li>
                </ol>
                <p class="small">{{ gearPlan.buy.length ? t.gpPlanSum(gearMoney(gearPlan.total), gearMoney(gearPlan.left)) : t.gpPlanNone }}</p>
                <p v-if="gearPlan.later.length" class="quiet small">{{ t.gpLater }}: {{ gearPlan.later.map((s) => `${t.labSlot[s] ?? s} (${gearMoney(gearPrices[s]?.price ?? 0)})`).join(", ") }}</p>
                <p v-if="gearUnpriced && !gearStep" class="quiet small">{{ t.gpUnpriced(gearUnpriced) }}</p>
              </div>
              <div class="lab-gear">
                <div v-for="g in genResult.gear" :key="g.slot" class="lab-item">
                  <div class="quiet small">{{ t.labSlot[g.slot] ?? g.slot }}</div>
                  <strong>{{ g.base }}</strong>
                  <div v-for="l in g.implicit" :key="l" class="quiet small">{{ l }}</div>
                  <ol class="small">
                    <li v-for="m in g.mods" :key="m">{{ m.replaceAll("\n", " · ") }}</li>
                  </ol>
                  <p v-if="gearWhy(g)" class="small">{{ t.gpNow }}: {{ gearWhy(g) }}</p>
                  <template v-if="gearPrices[g.slot]">
                    <p v-if="gearPrices[g.slot].price != null" class="small accent">{{ t.gpPrice(gearMoney(gearPrices[g.slot].price!), gearPrices[g.slot].total) }}</p>
                    <p v-else class="small">{{ gearPrices[g.slot].total ? t.gpNoRate : t.gpNone }}</p>
                    <p v-if="gearPrices[g.slot].loose && gearPrices[g.slot].total" class="quiet small">{{ t.gpLoose }}</p>
                  </template>
                  <p v-if="gearErrors[g.slot]" class="error small">{{ gearErrors[g.slot] }}</p>
                  <div class="gear-actions">
                    <label class="check"><input v-model="gearOwned" type="checkbox" :value="g.slot" @change="saveOwned" /> {{ t.gpOwned }}</label>
                    <button v-if="g.kind" :disabled="!!gearBusy" @click="priceGear(g)">{{ gearBusy === g.slot ? t.gpBusy : gearPrices[g.slot] ? t.gpAgain : t.gpOne }}</button>
                    <button v-if="gearPrices[g.slot]" @click="openUrl(gearPrices[g.slot].trade_url)">{{ t.gpOpen }}</button>
                  </div>
                </div>
              </div>
              <p v-if="labOpened?.uniques.length" class="small">{{ t.labUniques }}: {{ labOpened.uniques.map((u) => `${u.name} (${t.labSlot[u.slot] ?? u.slot})`).join(", ") }}. <span class="quiet">{{ t.labUniquesHint }}</span></p>
            </template>
          </div>
          <h3>{{ t.gdPob }}</h3>
          <p class="quiet small">{{ t.gdPobHint }}</p>
          <div class="tabs">
            <button :disabled="!engReady || genCodeBusy" @click="copyPobCode">{{ genCodeBusy ? t.engCalcing : t.gdPobCopy }}</button>
          </div>
          <p v-if="!engReady" class="quiet small">{{ t.engNeed }}</p>
          <template v-if="genCode">
            <p class="small up">✓ {{ genCodeCopied ? t.gdCopied : t.gdCopyManual }}</p>
            <textarea class="mono full small" rows="3" readonly :value="genCode" @focus="($event.target as HTMLTextAreaElement).select()" />
          </template>
          <p v-if="genCodeError" class="error small">{{ genCodeError }}</p>
        </section>
        <section v-show="tab === 'gen'" class="card">
          <h3>{{ t.genNotables }}</h3>
          <ul class="small">
            <li v-for="n in genNotables" :key="n.id">
              <span class="quiet">{{ t.pobLevel(n.level) }}</span> · <strong>{{ n.name }}</strong>
              <div class="quiet">{{ n.stats.join(" · ") }}</div>
            </li>
          </ul>
        </section>
      </template>
      <section v-show="tab === 'build' || tab === 'gen'" class="card">
        <h3>{{ t.eng }}</h3>
        <p class="quiet small">{{ t.engHint }}</p>
        <p v-if="engProgress">{{ t.engProgress(engProgress.done, engProgress.total) }}</p>
        <p v-else-if="engine?.installed">{{ t.engInstalled(engine.installed.version, engMb(engine.installed.bytes)) }}</p>
        <p v-else class="quiet">{{ t.engNone }}</p>
        <div class="tabs">
          <button class="primary" :disabled="!!engProgress" @click="installEngine">{{ engine?.installed ? t.engUpdate : t.engInstall }}</button>
          <button v-if="engine?.installed" :disabled="!!engProgress" @click="removeEngine">{{ t.engRemove }}</button>
        </div>
        <p v-if="engError" class="error small">{{ engError }}</p>
      </section>
      <section v-show="tab === 'settings'" class="card">
        <h3>{{ t.perf }}</h3>
        <p v-if="perfStats">{{ t.perfLine(perfStats.memory_mb.toFixed(0), fmtCpu(perfStats.cpu_pct), perfStats.processes) }}</p>
        <p v-if="perfStats" class="hint">{{ t.perfDetail(perfStats.windows, perfStats.pob_mb != null ? perfStats.pob_mb.toFixed(0) : null) }}</p>
        <p class="quiet small">{{ t.perfHint }}</p>
      </section>
      <section v-show="tab === 'overview'" class="card wide">
        <h3>{{ t.history }}</h3>
        <p v-if="!history.length" class="quiet">{{ t.emptyHistory }}</p>
        <ul>
          <li v-for="(h, i) in history" :key="i">
            <span :class="`rarity-${h.rarity}`">{{ h.name }}</span>
            <span class="quiet"> · {{ h.base_type }} · {{ gameLabel(h.game) }} · {{ fmtTime(h.at) }}</span>
          </li>
        </ul>
      </section>
      <footer class="quiet">
        <div>{{ t.disclaimer }}</div>
        <div v-if="logDir" class="small">{{ t.logAt }}: {{ logDir }}</div>
      </footer>
      </div>
    </main>
  </div>
</template>

<style scoped>
.layout { display: grid; grid-template-columns: 208px 1fr; height: 100vh; }
aside { background: var(--side); border-right: 1px solid var(--line); padding: 18px 12px; display: flex; flex-direction: column; gap: 18px; }
.brand { display: flex; align-items: center; gap: 10px; padding: 0 6px; }
.brand strong { display: block; color: var(--accent); font-size: 17px; letter-spacing: 0.3px; }
.brand span { display: block; color: var(--quiet); font-size: 11px; }
.logo { width: 30px; height: 30px; fill: none; stroke: var(--accent); stroke-width: 1.6; stroke-linejoin: round; }
nav { display: grid; gap: 2px; }
nav a { display: flex; align-items: center; gap: 10px; padding: 8px 10px; border-radius: var(--r); color: var(--quiet); text-decoration: none; cursor: pointer; position: relative; }
nav a:hover { background: #18202c; color: var(--ink); }
nav .nav-group { margin: 14px 10px 4px; font-size: 11px; letter-spacing: 0.06em; text-transform: uppercase; color: var(--quiet); opacity: 0.8; }
nav a.more { font-size: 13px; }
nav a.active { background: var(--accent-soft); color: var(--ink); }
nav a.active::before { content: ""; position: absolute; left: -12px; top: 8px; bottom: 8px; width: 3px; border-radius: 0 3px 3px 0; background: var(--accent); }
.nav-icon { width: 18px; height: 18px; fill: none; stroke: currentColor; stroke-width: 1.7; stroke-linecap: round; stroke-linejoin: round; flex: none; }
nav a.active .nav-icon { stroke: var(--accent); }
.badge { margin-left: auto; background: var(--bad); color: #fff; border-radius: 9px; padding: 0 7px; font-size: 11px; font-weight: 600; }
.aside-foot { margin-top: auto; display: grid; gap: 6px; padding: 0 6px; }
.pill { display: inline-flex; align-items: center; gap: 6px; font-size: 12px; padding: 4px 10px; border-radius: 999px; border: 1px solid var(--line); color: var(--quiet); }
.pill.on { color: var(--good); border-color: rgba(116, 194, 122, 0.35); }
.dot { width: 7px; height: 7px; border-radius: 50%; background: currentColor; display: inline-block; }
main { overflow-y: auto; padding: 22px 26px 16px; }
.page-head { margin-bottom: 18px; }
.page-head h1 { margin: 0; font-size: 22px; font-weight: 600; }
.page-head p { margin: 4px 0 0; color: var(--quiet); font-size: 13px; }
.grid { display: grid; grid-template-columns: 1fr 1fr; gap: 14px; align-content: start; }
.card { border: 1px solid var(--line); border-radius: var(--r-lg); padding: 16px 18px; background: var(--panel); min-width: 0; }
.card.wide, footer { grid-column: 1 / -1; }
.card > * + h3 { margin-top: 18px; padding-top: 14px; border-top: 1px solid var(--line); }
h3 { margin: 0 0 10px; font-size: 14px; font-weight: 600; }
.card p { margin: 6px 0; }
.card label { display: flex; flex-direction: column; gap: 5px; font-size: 12px; color: var(--quiet); }
.card label.check { flex-direction: row; align-items: center; gap: 8px; font-size: 14px; color: var(--ink); margin: 4px 0; }
.hint { font-size: 12px; color: var(--quiet); }
.form-grid { display: grid; grid-template-columns: 1fr 1fr; gap: 14px 16px; }
.span2 { grid-column: 1 / -1; }
.actions-row { display: flex; gap: 8px; margin-top: 14px; }
.hero { display: flex; justify-content: space-between; gap: 24px; align-items: center; flex-wrap: wrap; background: linear-gradient(120deg, #262f3d, var(--panel) 60%); }
.hero-status { display: flex; gap: 14px; align-items: flex-start; }
.hero-status h3 { margin-bottom: 2px; }
.hero-status p { margin: 0; }
.big-dot { width: 12px; height: 12px; border-radius: 50%; margin-top: 4px; flex: none; }
.big-dot.on { background: var(--good); box-shadow: 0 0 0 4px rgba(116, 194, 122, 0.15); }
.big-dot.off { background: #5a6882; box-shadow: 0 0 0 4px rgba(90, 104, 130, 0.2); }
.hero-meta { display: flex; gap: 24px; }
.hero-meta div { display: grid; gap: 2px; }
.versions { border-collapse: collapse; margin: 4px 0 8px; }
.versions td { padding: 3px 12px 3px 0; }
.label { font-size: 11px; color: var(--quiet); text-transform: uppercase; letter-spacing: 0.5px; }
.keys { display: flex; gap: 28px; flex-wrap: wrap; }
.key { display: flex; align-items: center; gap: 4px; }
.key span { margin-left: 8px; }
kbd { font-family: inherit; font-size: 12px; border: 1px solid var(--line-strong); border-bottom-width: 2px; border-radius: 6px; padding: 2px 8px; background: var(--panel-2); }
.error { color: var(--bad); }
ul { list-style: none; padding: 0; margin: 0; max-height: 340px; overflow-y: auto; }
li { padding: 8px 6px; border-bottom: 1px solid var(--line); }
li:last-child { border-bottom: none; }
ul > li:hover { background: rgba(255, 255, 255, 0.02); }
footer { font-size: 12px; text-align: center; color: var(--quiet); padding: 8px 0; }
.small { font-size: 12px; }
.row { display: flex; justify-content: space-between; align-items: center; gap: 12px; margin-bottom: 6px; }
.row h3 { margin: 0; }
.tools { display: flex; gap: 8px; align-items: center; }
.seg { display: inline-flex; border: 1px solid var(--line-strong); border-radius: var(--r); padding: 2px; background: #121822; }
.seg button { border: none; background: transparent; padding: 4px 12px; border-radius: 6px; color: var(--quiet); }
.seg button.on { background: var(--accent-soft); color: var(--accent); }
.watch-row { display: grid; grid-template-columns: 1fr auto 28px; gap: 12px; align-items: center; }
.up { color: var(--good); margin-left: 6px; }
.down { color: var(--bad); margin-left: 6px; }
.mid { color: var(--accent); }
.warn { color: var(--accent); }
.score-head { display: flex; align-items: center; gap: 12px; margin: 10px 0; }
.score-total { font-size: 34px; font-weight: 700; line-height: 1; margin-left: 0; }
.score-row { display: grid; grid-template-columns: 280px minmax(0, 1fr) 32px; max-width: 760px; align-items: center; gap: 10px; padding: 3px 0; }
.score-row .mono { text-align: right; }
.score-bar { display: block; height: 6px; border-radius: 3px; background: rgba(255, 255, 255, 0.08); overflow: hidden; }
.score-bar > span { display: block; height: 100%; margin: 0; }
.score-bar > .up { background: var(--good); }
.score-bar > .mid { background: var(--accent); }
.score-bar > .down { background: var(--bad); }
.score h4 { margin: 14px 0 6px; }
.score-todo { margin: 0 0 8px; padding-left: 20px; }
.score-todo li { padding: 3px 0; }
.score-todo li .up { white-space: nowrap; }
.sw-grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(330px, 1fr)); gap: 12px; margin-top: 10px; }
.sw-slot { border: 1px solid rgba(255, 255, 255, 0.08); border-radius: 8px; padding: 10px 12px; }
.sw-head { display: flex; justify-content: space-between; gap: 8px; align-items: baseline; margin-bottom: 6px; }
.sw-lines { list-style: none; margin: 0 0 6px; padding: 0; }
.sw-lines li { display: grid; grid-template-columns: 56px minmax(0, 1fr) 60px; align-items: center; gap: 8px; padding: 2px 0; }
.sw-bar { display: block; height: 4px; border-radius: 2px; background: rgba(255, 255, 255, 0.08); overflow: hidden; }
.sw-bar > span { display: block; height: 100%; background: var(--accent); }
.tw-steps { margin: 10px 0 6px; padding-left: 22px; }
.tw-steps li { display: grid; grid-template-columns: 64px minmax(0, 1fr) auto; align-items: center; gap: 8px; padding: 3px 0; }
.tw-d { display: flex; gap: 10px; white-space: nowrap; }
.tw-total { margin-left: 10px; font-weight: 600; }
.chip { font-size: 11px; text-align: center; border-radius: 4px; padding: 1px 4px; }
.chip.need { background: rgba(116, 194, 122, 0.18); color: var(--good); }
.chip.useful { background: rgba(255, 255, 255, 0.06); color: var(--muted, #b4c0d3); }
.x { border: none; background: transparent; padding: 0 4px; color: var(--quiet); }
.x:hover:not(:disabled) { color: var(--bad); background: transparent; }
.check { display: flex; gap: 8px; align-items: center; }
.pathrow { display: flex; gap: 6px; }
.pathrow input { flex: 1; }
.whisper { display: grid; grid-template-columns: 1fr auto; gap: 12px; align-items: center; }
.actions { display: flex; gap: 6px; }
.accent { color: var(--accent); }
.nums { display: flex; gap: 14px; flex-wrap: wrap; align-items: flex-end; margin: 8px 0; }
.nums input { width: 90px; }
.mono { font-family: "Cascadia Mono", Consolas, monospace; }
.full { width: 100%; }
.stats { display: grid; grid-template-columns: max-content 1fr; gap: 4px 16px; margin: 10px 0; padding: 10px 12px; background: #141a24; border-radius: var(--r); }
.stats dt { color: var(--quiet); }
.stats dd { margin: 0; font-variant-numeric: tabular-nums; }
.gem { display: inline-flex; align-items: center; margin: 2px 10px 2px 0; }
.gem-icon { width: 24px; height: 24px; object-fit: contain; vertical-align: -7px; margin-right: 6px; }
.gem-icon.big { width: 36px; height: 36px; vertical-align: -12px; }
.item-icon-sm { width: 22px; height: 22px; object-fit: contain; vertical-align: -6px; margin-right: 6px; }
.skill-group { border-left: 3px solid var(--accent); padding: 6px 0 6px 12px; margin: 8px 0; background: linear-gradient(90deg, rgba(212, 162, 78, 0.06), transparent 40%); border-radius: 0 var(--r) var(--r) 0; }
.skill-supports { margin: 6px 0 0; padding-left: 22px; max-height: none; }
.skill-supports li { margin: 2px 0; border-bottom: none; }
.gem.active { color: var(--accent); }
.gem.support { color: var(--support); }
.gem.off { text-decoration: line-through; opacity: 0.6; }
.tabs { display: flex; gap: 12px; flex-wrap: wrap; align-items: flex-end; margin: 8px 0; }
.conv { display: flex; gap: 8px; align-items: center; flex-wrap: wrap; margin: 10px 0; padding: 10px 12px; background: #141a24; border-radius: var(--r); }
.conv input { width: 90px; }
.rate-row { display: grid; grid-template-columns: 1fr 150px 150px; gap: 12px; align-items: center; font-variant-numeric: tabular-nums; }
.tiles { display: grid; grid-template-columns: repeat(4, 1fr); gap: 10px; margin: 10px 0; }
.tile { background: #141a24; border-radius: var(--r); padding: 10px 12px; display: grid; gap: 2px; }
.tile strong { font-size: 20px; font-variant-numeric: tabular-nums; }
.ms-active { display: flex; align-items: center; gap: 12px; padding: 10px 12px; margin-bottom: 8px; border: 1px solid rgba(116, 194, 122, 0.3); border-radius: var(--r); }
.ms-timer { margin-left: auto; font-size: 20px; font-variant-numeric: tabular-nums; color: var(--good); }
.ms-row { display: grid; grid-template-columns: 90px 1fr auto 70px; gap: 12px; align-items: center; font-variant-numeric: tabular-nums; }
.ms-row strong { text-align: right; }
.note-form { display: grid; gap: 6px; margin-top: 8px; }
.note-form textarea { width: 100%; resize: vertical; font-family: inherit; }
.route-sum { margin-top: 12px; }
.quest-title { margin: 14px 0 6px; }
.route-sum .zones { display: flex; flex-wrap: wrap; gap: 4px; margin: 8px 0 4px; }
.route-sum .zone { font-size: 12px; padding: 2px 8px; border-radius: 10px; border: 1px solid var(--line); color: var(--quiet); }
.route-sum .zone small { opacity: 0.7; }
.route-sum .zone.done { color: inherit; border-color: var(--line-strong); background: var(--accent-soft); }
.route-sum .zone.here { color: var(--accent); border-color: var(--accent); }
.stage-chips { display: flex; flex-wrap: wrap; gap: 6px; margin-top: 10px; }
.stage-chips .chip.current { border-color: var(--accent); color: var(--accent); }
.stage-chips .chip.pinned { background: rgba(200, 160, 80, 0.15); }
.book-grid { display: grid; grid-template-columns: 1fr 1fr; gap: 16px; margin-top: 8px; }
.book-grid h4 { margin: 10px 0 4px; font-size: 12px; text-transform: uppercase; letter-spacing: 0.5px; color: var(--quiet); }
.book-skill { padding: 3px 0; }
.book-skill .gem-icon { width: 20px; height: 20px; vertical-align: middle; margin-right: 6px; }
.book-skill .sups { margin-left: 26px; color: var(--support); }
.book-skill .sups span:not(:last-child)::after { content: " · "; color: var(--quiet); }
.book-skill .sups .fresh { color: var(--good); font-weight: 600; }
.node-chip { display: inline-block; margin: 0 4px 4px 0; padding: 1px 8px; border: 1px solid var(--line-strong); border-radius: 10px; }
.node-chip.keystone { border-color: var(--accent); color: var(--accent); }
.node-chip.ascendancy { border-color: #c9a2e6; color: #c9a2e6; }
.book-item { padding: 3px 0; }
.book-item.changed strong { color: var(--good); }
.guide-sum { display: flex; gap: 12px; align-items: center; padding: 10px 12px; background: #141a24; border-radius: var(--r); }
.two { display: grid; grid-template-columns: 1fr 1fr; gap: 14px; margin-bottom: 10px; }
textarea { resize: vertical; }
ol { padding-left: 20px; }
ol li { border-bottom: none; padding: 4px 0; }
details summary { cursor: pointer; }
@media (max-width: 900px) {
  .grid, .form-grid, .two { grid-template-columns: 1fr; }
}
</style>
