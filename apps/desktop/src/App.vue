<script setup lang="ts">
import { iconFor, loadIcons } from "./icons";
import { computed, onMounted, onUnmounted, ref, watch } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { openUrl } from "@tauri-apps/plugin-opener";
import { getVersion } from "@tauri-apps/api/app";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { lang, setLang, t } from "./i18n";
import { currentStage, slotName, stageView } from "./guideBook";
import { routeView } from "./actRoute";
import Icon, { type IconName } from "./Icon.vue";
import LootFilter from "./LootFilter.vue";
import ContentGuide from "./ContentGuide.vue";
import Hint from "./Hint.vue";
import AssumeNote from "./AssumeNote.vue";
import CycleNote from "./CycleNote.vue";
import { fmtPrice } from "./money";
import RegexTool from "./RegexTool.vue";
import QuestList from "./QuestList.vue";
import CharacterView from "./CharacterView.vue";
import FollowPick from "./FollowPick.vue";
import Advisor from "./Advisor.vue";
import { DEFAULT_AIM, emotionText, flaskNotes, gearSlot, paceText, stateName, upkeepNotes } from "./buildAim";
import GearList from "./GearList.vue";
import type { EngineStatus, FilterStage, Game, GenBuild, GenClass, GenSkill, HistoryEntry, League, PerfStats, PlannerResult, PobBuild, PobStats, LabCard, LabPlay, RateBoard, Settings, UpdateInfo, WatchView, Whisper, GuideState, MapsView, MapRun, DataStatus, FilterAutoBuilt } from "./types";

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
  build_aim: { ...DEFAULT_AIM },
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
// Mỗi tab chia thành vài màn hình nhỏ, mỗi màn hình một việc, để không phải cuộn dài.
const tabs: { id: Tab; label: () => string; icon: IconName }[] = [
  { id: "overview", label: () => t.overview, icon: "home" },
  { id: "build", label: () => t.tabBuild, icon: "build" },
  { id: "gen", label: () => t.tabGen, icon: "gen" },
  { id: "prices", label: () => t.tabPrices, icon: "prices" },
  { id: "trade", label: () => t.tabTrade, icon: "trade" },
  { id: "maps", label: () => t.tabMaps, icon: "map" },
  { id: "settings", label: () => t.tabSettings, icon: "settings" },
];
const current = computed(() => tabs.find((x) => x.id === tab.value)!);
const view = ref({ overview: "now", build: "gear", gen: "list", prices: "rates", trade: "", maps: "session", settings: "general" });
const views = computed<{ id: string; label: string }[]>(() => {
  switch (tab.value) {
    case "overview":
      return [{ id: "now", label: t.vNow }, { id: "book", label: t.bookTitle }, { id: "sheets", label: t.sheetsTitle }];
    case "build":
      if (!pobBuild.value) return [];
      return [
        { id: "gear", label: t.vGear },
        { id: "tree", label: t.chTree },
        { id: "skills", label: t.pobSkills },
        ...(pobBuild.value.game === "poe2" ? [{ id: "advisor", label: t.ad }] : []),
        { id: "export", label: t.vExport },
      ];
    case "prices":
      return [{ id: "rates", label: t.vRates }, { id: "filter", label: t.vLoot }];
    case "maps":
      return [{ id: "session", label: t.msTitle }, { id: "content", label: t.cg }, { id: "warn", label: t.mapWarn }, { id: "regex", label: t.regex }];
    case "settings":
      return [{ id: "general", label: t.secGeneral }, { id: "keys", label: t.hotkeys }, { id: "log", label: t.vLog }, { id: "pob", label: "Path of Building" }, { id: "data", label: t.vData }];
    default:
      return [];
  }
});
const at = (id: Tab, v: string) => tab.value === id && view.value[id] === v;
function go(id: Tab, v: string) {
  view.value[id] = v;
  openTab(id);
}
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
const bookStageIdx = computed(() => currentStage(guide.value) ?? -1);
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
// Giai đoạn: "" = tự chọn level; còn lại đặt level, lọc kỹ năng và support.
type GenStage = "" | "leveling" | "early_maps" | "endgame";
const genStage = ref<GenStage>("");
const STAGE_LEVEL: Record<Exclude<GenStage, "">, number> = { leveling: 55, early_maps: 75, endgame: 92 };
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
  await loadGenSkills();
});
watch(genStage, async (st) => {
  if (st) {
    genLevel.value = STAGE_LEVEL[st];
  }
  await loadGenSkills();
});
const genFitCount = computed(() => genSkills.value.filter((s) => s.fits_class).length);

// Phòng thử build: các build khác kiểu nhau đã được dựng và đo sẵn cho từng class.
const labCards = ref<LabCard[]>([]);
const labError = ref<string | null>(null);
const labSource = ref<"" | "plan" | "found">("");
const labDirection = ref("");
/** Lối chơi: lọc danh sách có sẵn và là mục tiêu khi tự dựng. */
const labPlay = ref<LabPlay>("boss");
const playOf = (c: LabCard): LabPlay => c.play ?? "boss";
const labOfPlay = computed(() => labCards.value.filter((c) => playOf(c) === labPlay.value));
const labDirections = computed(() => {
  const seen = new Map(labOfPlay.value.flatMap((c) => c.directions ?? []).map((d) => [d.id, d[lang.value]]));
  return [...seen].map(([id, name]) => ({ id, name })).sort((a, b) => a.name.localeCompare(b.name));
});
const labShown = computed(() =>
  labOfPlay.value.filter(
    (c) =>
      (!labSource.value || (labSource.value === "plan") === !!c.plan) &&
      (!labDirection.value || c.directions?.some((d) => d.id === labDirection.value)),
  ),
);
// Class hoặc lối chơi khác có thể không có hướng đang lọc.
watch(labDirections, (list) => {
  if (!list.some((d) => d.id === labDirection.value)) labDirection.value = "";
});
// Danh mục chỉ có build đánh boss: ô lọc nguồn ẩn thì không được còn lọc.
watch(labPlay, () => (labSource.value = ""));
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
// Cột trái của tab Tạo build: build có sẵn hay tự chọn skill; cột phải: phần đang xem của build đã mở.
const genPick = ref<"ready" | "custom">("ready");
const genPart = ref<"skills" | "gear" | "passives" | "send">("skills");
const genParts = computed(() => [
  { id: "skills" as const, label: t.gdTitle },
  ...(genResult.value?.gear?.length ? [{ id: "gear" as const, label: t.labGear }] : []),
  { id: "passives" as const, label: t.chTree },
  { id: "send" as const, label: t.vExport },
]);
watch(genParts, (l) => {
  if (!l.some((x) => x.id === genPart.value)) genPart.value = "skills";
});
/** Đồ và jewel cần tìm: cùng một danh sách để thứ tự mua tính cả jewel. */
const genGear = computed(() => [...(genResult.value?.gear ?? []), ...(genResult.value?.kit?.jewels ?? [])]);
/** Khoá nhớ món đã có của build đang xem. */
const gearKey = computed(() => (labOpened.value ? `${labOpened.value.plan?.id ?? labOpened.value.ascendancy}:${labOpened.value.skill.id}:${labOpened.value.level}${playOf(labOpened.value) === "boss" ? "" : `:${playOf(labOpened.value)}`}` : null));
async function openLab(card: LabCard) {
  labError.value = null;
  genSent.value = null;
  try {
    genResult.value = card.mine
      ? await invoke<GenBuild>("buildlab_open_saved", { entry: card })
      : await invoke<GenBuild>("buildlab_open", { index: card.index });
    genName.value = `${card.ascendancy} ${card.plan?.[lang.value] ?? card.skill.name}`;
    labOpened.value = card;
  } catch (e) {
    labError.value = String(e);
  }
}
// Build đầy đủ dựng từ skill người chơi chọn; lưu trên máy để lần sau khỏi dựng lại.
const MINE_KEY = "lab-mine";
const MINE_MAX = 30;
const myCards = ref<LabCard[]>(JSON.parse(localStorage.getItem(MINE_KEY) ?? "[]"));
const myClassCards = computed(() => myCards.value.filter((c) => c.class === genClass.value && playOf(c) === labPlay.value));
const sameMine = (a: LabCard, b: LabCard) => a.skill.id === b.skill.id && a.ascendancy === b.ascendancy && a.level === b.level && playOf(a) === playOf(b);
function saveMine(list: LabCard[]) {
  myCards.value = list.slice(0, MINE_MAX);
  localStorage.setItem(MINE_KEY, JSON.stringify(myCards.value));
}
const fullBusy = ref(false);
async function buildFull() {
  genError.value = null;
  fullBusy.value = true;
  try {
    const card: LabCard = { ...(await invoke<LabCard>("buildlab_build", { req: genRequest(), play: labPlay.value })), mine: true };
    saveMine([card, ...myCards.value.filter((c) => !sameMine(c, card))]);
    await openLab(card);
  } catch (e) {
    genError.value = String(e);
  } finally {
    fullBusy.value = false;
  }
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
async function calcGen() {
  const build = genResult.value;
  genStatsBusy.value = true;
  genStatsError.value = null;
  try {
    const r = await invoke<PobStats>("buildgen_calc", { build });
    if (genResult.value === build) genStats.value = r;
  } catch (e) {
    if (genResult.value === build) genStatsError.value = String(e);
  } finally {
    if (genResult.value === build) genStatsBusy.value = false;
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
// Có PoB thì tính chỉ số ngay khi mở build, khỏi bấm thêm.
watch([genResult, engReady], () => {
  genStats.value = null;
  genStatsError.value = null;
  if (genResult.value && engReady.value) calcGen();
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
type Stage = FilterStage;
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
  // Bản trước nhớ hướng build riêng trong cố vấn: chuyển vào cài đặt một lần.
  const oldAim = localStorage.getItem("advisor-aim");
  if (s && oldAim) {
    settings.value.build_aim = { ...settings.value.build_aim, ...JSON.parse(oldAim) };
    localStorage.removeItem("advisor-aim");
    await step("set_settings", () => invoke("set_settings", { settings: settings.value }));
  }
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
        <strong>{{ t.appName }}</strong>
      </div>
      <nav>
        <a v-for="x in tabs" :key="x.id" href="#" :class="[x.id, { active: tab === x.id }]" :aria-current="tab === x.id ? 'page' : undefined" @click.prevent="openTab(x.id)">
          <Icon :name="x.icon" />
          <span>{{ x.label() }}</span>
          <span v-if="x.id === 'trade' && unseenWhispers" class="badge">{{ unseenWhispers }}</span>
        </a>
      </nav>
      <div class="aside-foot">
        <span :class="['live', { on: game }]" :title="game ? undefined : t.gameNotFound"><span :class="['dot', { on: game }]" />{{ game ? `${gameLabel(game)} · ${t.gameOn}` : t.gameOff }}</span>
        <span v-if="game" class="quiet">{{ (game === "poe1" ? settings.league_poe1 : settings.league_poe2) || "–" }}</span>
        <span v-if="appVersion" class="quiet">v{{ appVersion }}</span>
      </div>
    </aside>
    <main>
      <header class="page-head">
        <h1>{{ current.label() }}</h1>
        <div v-if="views.length" class="views" role="tablist">
          <button v-for="v in views" :key="v.id" role="tab" :aria-selected="view[tab] === v.id" :class="{ on: view[tab] === v.id }" @click="view[tab] = v.id">{{ v.label }}</button>
        </div>
      </header>
      <div v-if="updateInfo?.available || dataStatus?.pending.length" class="notice">
        <span v-if="updateInfo?.available">{{ t.updateAvailable(updateInfo.available) }}</span>
        <span v-else>{{ t.dataPending }}</span>
        <button v-if="updateInfo?.available" class="primary" :disabled="!!updateBusy" @click="installUpdate">
          {{ updateBusy === "install" ? t.updateInstalling : t.updateInstall }}
        </button>
      </div>
      <p v-if="lastError && tab === 'overview'" class="error small">{{ t.lastError }}: {{ lastError }}</p>
      <div v-if="!engReady && (tab === 'build' || tab === 'gen')" class="notice">
        <span>{{ engProgress ? t.engProgress(engProgress.done, engProgress.total) : t.engNeed }}</span>
        <button v-if="!engProgress" @click="go('settings', 'pob')">{{ t.openSettings }}</button>
      </div>
      <div v-show="at('overview', 'now')" class="split">
        <section class="main-col">
        <div class="row">
          <h3>{{ t.guideTitle }}<Hint :text="t.guideHint" /></h3>
          <span class="tools">
            <button v-if="guide" :class="{ primary: !guide.visible }" @click="showGuide(!guide.visible)">{{ guide.visible ? t.guideHide : t.guideShow }}</button>
            <button v-if="guide" @click="showTree">{{ t.treeTitle }}</button>
            <button v-if="guide?.visited.length" @click="resetRoute">{{ t.routeReset }}</button>
          </span>
        </div>
        <FollowPick v-if="guide" :guide="guide" />
        <div v-if="guide && guide.follow !== 'none'" class="guide-sum">
          <img v-if="guide.plan?.main_skill.icon" :src="guide.plan.main_skill.icon" class="gem-icon big" alt="" />
          <div>
            <strong v-if="guide.plan">{{ guide.plan.ascendancy }} · {{ guide.plan.main_skill.name }}</strong>
            <strong v-else-if="bookView">{{ bookView.stage.title }}</strong>
            <div class="quiet small">
              {{ guide.character ? `${guide.character.character} · ${t.guideLevel(guide.character.level)}` : t.guideNoLevel }}
              <template v-if="guide.area"> · {{ guide.area.name }}</template>
            </div>
          </div>
        </div>
        <p v-else class="quiet">{{ t.guideNoPlan }}</p>
        <div class="route-sum">
          <div class="row">
            <h4>{{ t.routeAct(route.act.act, route.done, route.total) }}<Hint :text="t.routeHint" /></h4>
            <span v-if="route.here" class="quiet small">{{ t.routeHere }}: {{ route.here.name }}</span>
          </div>
          <div class="zones">
            <span v-for="a in route.act.areas" :key="a.id" :class="['zone', route.marks.get(a.id)]" :title="`lv ${a.level}`">
              {{ a.name }}<small> {{ a.level }}</small>
            </span>
          </div>
        </div>
        <h4 class="quest-title">{{ t.questTitle }}</h4>
        <QuestList :guide="guide" />
        <p v-if="!settings.client_log_enabled" class="small error">{{ t.guideNeedLog }} <a href="#" @click.prevent="go('settings', 'log')">{{ t.openSettings }}</a></p>
        </section>
        <aside class="side">
          <template v-if="settings.client_log_enabled">
            <div class="row"><h3>{{ t.whispers }}</h3><a href="#" class="small" @click.prevent="openTab('trade')">{{ t.seeAll }}</a></div>
            <p v-if="!whispers.length" class="quiet small">{{ t.whispersEmpty }}</p>
            <ul>
              <li v-for="(w, i) in whispers.slice(0, 3)" :key="i" class="side-row">
                <span>{{ w.trade?.item ?? w.message }}<span class="quiet small block">{{ w.player }}</span></span>
                <span v-if="w.trade?.price" class="accent">{{ w.trade.price }}</span>
              </li>
            </ul>
          </template>
          <div class="row"><h3>{{ t.watch }}</h3><a href="#" class="small" @click.prevent="go('prices', 'rates')">{{ t.seeAll }}</a></div>
          <p v-if="!watchList.length" class="quiet small">{{ t.watchEmpty }}</p>
          <ul>
            <li v-for="w in watchList.slice(0, 5)" :key="w.id" class="side-row">
              <span :class="`rarity-${w.rarity}`">{{ w.name }}</span>
              <span v-if="w.current" class="num">{{ fmtPrice(w.current.value) }} <span class="quiet">{{ w.current.primary }}</span></span>
              <span v-else class="quiet small">{{ t.watchNoPrice }}</span>
            </li>
          </ul>
          <h3>{{ t.history }}</h3>
          <p v-if="!history.length" class="quiet small">{{ t.emptyHistory }}</p>
          <ul>
            <li v-for="(h, i) in history.slice(0, 8)" :key="i" class="side-row">
              <span :class="`rarity-${h.rarity}`">{{ h.name }}</span>
              <span class="quiet small">{{ fmtTime(h.at) }}</span>
            </li>
          </ul>
        </aside>
      </div>
      <div v-show="at('overview', 'book')" class="solo">
        <section>
        <div class="row">
          <h3>{{ t.bookTitle }}<Hint :text="t.bookHint" /></h3>
          <span class="tools">
            <button :class="{ primary: !guide?.saved_book }" @click="bookFolderInput?.click()">{{ t.bookPickFolder }}</button>
            <button @click="bookFilesInput?.click()">{{ t.bookPickFiles }}</button>
            <button v-if="guide && guide.saved_book !== null" @click="clearBook">{{ t.bookClear }}</button>
          </span>
        </div>
        <input ref="bookFolderInput" type="file" webkitdirectory multiple hidden @change="onBookFiles" />
        <input ref="bookFilesInput" type="file" accept=".build" multiple hidden @change="onBookFiles" />
        <p v-if="bookMsg" class="small">{{ bookMsg }}</p>
        <FollowPick v-if="guide && guide.saved_book !== null" :guide="guide" />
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
              :class="[{ current: i === bookStageIdx, pinned: guide.pinned === i }]"
              @click="pinStage(i)"
            >{{ s.title }}</button>
            <Hint :text="t.bookPinHint" />
          </div>
          <div class="book-grid">
            <div>
              <h4>{{ t.bookGems }}</h4>
              <p v-if="bookView.dropped.length" class="small error">{{ t.bookDropped }}: {{ bookView.dropped.join(", ") }}</p>
              <div v-for="k in bookView.skills" :key="k.id" class="book-skill">
                <div>
                  <img v-if="k.icon" :src="k.icon" class="gem-icon" alt="" />
                  <strong>{{ k.name }}</strong>
                  <span v-if="k.isNew" class="new">{{ t.guideNew }}</span>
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
                <span class="quiet small">{{ slotName(i.slot) }}</span>
                <div>
                  <strong :class="{ 'rarity-unique': i.unique }">{{ i.unique || i.base }}</strong>
                  <span v-if="i.changed" class="new">{{ t.guideNew }}</span>
                  <span v-if="i.from" class="quiet small"> · {{ t.bookFrom(i.from) }}</span>
                </div>
                <div v-if="i.lines.length" class="book-lines quiet small"><span v-for="l in i.lines" :key="l">{{ l.replace(/^\d+\.\s*/, "") }}</span></div>
              </div>
            </div>
          </div>
        </template>
        <p v-else-if="!bookMsg" class="quiet">{{ guide && guide.saved_book !== null ? t.bookNotFollowed : t.bookNone }}</p>
        </section>
      </div>
      <div v-show="at('overview', 'sheets')" class="solo">
        <section>
        <div class="row">
          <h3>{{ t.sheetsTitle }}<Hint :text="t.sheetsHint" /></h3>
          <span class="tools">
            <span class="quiet small">{{ t.sheetsCount(sheetCount) }}</span>
            <button @click="openSheets">{{ t.sheetsOpen }}</button>
          </span>
        </div>
        <div class="note-form">
          <input v-model="noteTitle" :placeholder="t.sheetsNoteTitle" />
          <textarea v-model="noteText" rows="4" :placeholder="t.sheetsNoteText" />
          <div class="row">
            <span class="quiet small">{{ noteMsg }}</span>
            <button class="primary" :disabled="!noteTitle.trim() || !noteText.trim()" @click="saveNote">{{ t.sheetsSave }}</button>
          </div>
        </div>
        </section>
      </div>
      <div v-show="tab === 'trade'" class="solo">
        <section>
          <div class="row">
            <h3>{{ t.whispers }}</h3>
            <button v-if="whispers.length" @click="clearWhispers">{{ t.whisperClear }}</button>
          </div>
          <p v-if="!settings.client_log_enabled" class="empty"><span>{{ t.logOff }}</span><button class="primary" @click="go('settings', 'log')">{{ t.openSettings }}</button></p>
          <p v-else-if="!whispers.length" class="empty">{{ t.whispersEmpty }}</p>
          <ul>
            <li v-for="(w, i) in whispers" :key="i" class="whisper">
              <span class="quiet small num">{{ w.time.slice(11, 16) }}<br />{{ gameLabel(w.game) }}</span>
              <div>
                <div v-if="w.trade" class="deal"><strong>{{ w.trade.item }}</strong><strong v-if="w.trade.price" class="accent">{{ w.trade.price }}</strong></div>
                <div v-else>{{ w.message }}</div>
                <div class="quiet small deal">
                  <span>{{ w.player }} {{ w.incoming ? (w.trade ? t.wantsToBuy : "") : t.youWrote }}</span>
                  <span v-if="w.trade && w.trade.stash_tab !== null && w.trade.left !== null && w.trade.top !== null">{{ t.stashPos(w.trade.stash_tab, w.trade.left, w.trade.top) }}</span>
                </div>
              </div>
              <span v-if="w.incoming" class="actions">
                <button @click="copyText(`r${i}`, `@${w.player} `)">{{ copiedKey === `r${i}` ? t.copied : t.copyReply }}</button>
                <button @click="copyText(`i${i}`, `/invite ${w.player}`)">{{ copiedKey === `i${i}` ? t.copied : t.copyInvite }}</button>
              </span>
            </li>
          </ul>
        </section>
      </div>
      <div v-show="at('maps', 'session')" class="solo">
        <section>
        <div class="row">
          <h3>{{ t.msTitle }}<Hint :text="t.msHint" /></h3>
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
        <p v-if="!settings.client_log_enabled" class="small error">{{ t.msNeedLog }} <a href="#" @click.prevent="go('settings', 'log')">{{ t.openSettings }}</a></p>
        <div class="tiles">
          <div class="tile"><span class="label">{{ t.msCount }}</span><strong>{{ msStats.count }}</strong></div>
          <div class="tile"><span class="label">{{ t.msAvg }}</span><strong>{{ msStats.avg ? fmtDur(msStats.avg) : "–" }}</strong></div>
          <div class="tile"><span class="label">{{ t.msRate }}</span><strong>{{ msStats.rate ? msStats.rate.toFixed(1) : "–" }}</strong></div>
          <div class="tile"><span class="label">{{ t.msShare }}</span><strong>{{ msStats.share ? `${msStats.share.toFixed(0)}%` : "–" }}</strong></div>
        </div>
        <div v-if="ms?.active" class="ms-active">
          <span class="dot on" />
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
      </div>
      <ContentGuide v-if="at('maps', 'content')" />
      <div v-show="at('maps', 'warn')" class="solo">
        <section>
        <h3>{{ t.mapWarn }}<Hint :text="t.mapWarnHint" /></h3>
        <div class="two">
          <label v-for="g in (['poe2', 'poe1'] as Game[])" :key="g">
            {{ t.mapWarnFor(gameLabel(g)) }}
            <textarea rows="5" :value="dangerText(g)" @change="setDanger(g, ($event.target as HTMLTextAreaElement).value)" />
          </label>
        </div>
        <button class="primary" @click="saveSettings">{{ savedNote ? t.saved : t.save }}</button>
        </section>
      </div>
      <RegexTool v-show="at('maps', 'regex')" :danger="{ poe2: settings.map_danger_poe2, poe1: settings.map_danger_poe1 }" />
      <div v-show="at('prices', 'rates')" class="split">
        <section class="main-col">
        <div class="row">
          <h3>{{ t.rates }}<Hint :text="t.ratesHint" /></h3>
          <span class="tools">
            <span class="seg">
              <button v-for="g in (['poe2', 'poe1'] as Game[])" :key="g" :class="{ on: rateGame === g }" @click="pickRateGame(g)">
                {{ gameLabel(g) }}
              </button>
            </span>
            <button :disabled="ratesLoading" @click="loadRates">{{ t.watchRefresh }}</button>
          </span>
        </div>
        <p v-if="ratesLoading && !rates" class="quiet">{{ t.ratesLoading }}</p>
        <p v-else-if="!rates && !ratesError" class="quiet">{{ t.ratesNone }}</p>
        <p v-if="ratesError" class="error small">{{ ratesError }}</p>
        <template v-if="rates && rates.rows.length">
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
        <aside class="side">
          <h3>{{ t.convert }}</h3>
          <div v-if="rates?.rows.length" class="conv">
            <input v-model.number="conv.amount" type="number" min="0" step="any" />
            <select v-model="conv.from">
              <option v-for="r in rates.rows" :key="r.name" :value="r.name">{{ r.name }}</option>
            </select>
            <strong class="accent">= {{ converted === null ? "–" : fmtPrice(converted) }}</strong>
            <select v-model="conv.to">
              <option v-for="r in rates.rows" :key="r.name" :value="r.name">{{ r.name }}</option>
            </select>
          </div>
        <div class="row">
          <h3>{{ t.watch }}<Hint :text="t.watchHint" /></h3>
          <button :disabled="watchLoading" @click="loadWatch">{{ t.watchRefresh }}</button>
        </div>
        <p v-if="!watchList.length" class="quiet">{{ t.watchEmpty }}</p>
        <ul>
          <li v-for="w in watchList" :key="w.id" class="watch-row">
            <span>
              <img v-if="iconFor(w.game, { name: w.name })" :src="iconFor(w.game, { name: w.name })" class="item-icon-sm" alt="" />
              <span :class="`rarity-${w.rarity}`">{{ w.name }}</span>
              <span class="quiet"> · {{ gameLabel(w.game) }}</span>
            </span>
            <strong v-if="w.current">{{ fmtPrice(w.current.value) }} {{ w.current.primary }}</strong>
            <span v-else class="quiet">{{ t.watchNoPrice }}</span>
            <span v-if="w.current && w.change_pct !== null" :class="w.change_pct >= 0 ? 'up' : 'down'">
              <Icon :name="w.change_pct >= 0 ? 'up' : 'down'" />{{ Math.abs(w.change_pct).toFixed(1) }}%
            </span>
            <span v-else />
            <button class="x" :title="t.watchRemove" @click="removeWatch(w.id)"><Icon name="close" /></button>
          </li>
        </ul>
        </aside>
      </div>
      <div v-show="at('prices', 'filter')" class="solo">
        <LootFilter :current="lfGame === 'poe2' ? (lfLevel?.stage ?? null) : null" />
        <section>
        <div class="row">
          <h3>{{ t.lf }}<Hint :text="t.lfHint" /></h3>
          <span class="tools">
            <span class="seg">
              <button v-for="g in (['poe2', 'poe1'] as Game[])" :key="g" :class="{ on: lfGame === g }" @click="loadFilters(g)">
                {{ gameLabel(g) }}
              </button>
            </span>
            <button @click="loadFilters()">{{ t.watchRefresh }}</button>
          </span>
        </div>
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
        <p v-if="lfResult" class="small up"><Icon name="check" /> {{ t.lfDone(lfResult) }}</p>
        <p v-if="filterAuto && filterAuto.game === lfGame" class="small up">
          <Icon name="check" /> {{ t.lfAuto(filterAuto.path, filterAuto.version) }}
        </p>
        <p class="quiet small">{{ t.lfAutoHint }}</p>
        <p v-if="lfError" class="error small">{{ lfError }}</p>
        </section>
      </div>
      <div v-show="tab === 'build' && (!pobBuild || pobOpen)" class="solo">
        <section class="import">
        <h3>{{ t.pob }}<Hint :text="t.pobHint" /></h3>
        <textarea v-model="pobInput" rows="3" class="mono full" placeholder="https://pobb.in/… / eNrtfQ…" />
        <div class="tabs">
          <button class="primary" :disabled="pobBusy || !pobInput.trim()" @click="importPob">{{ pobBusy ? t.pobImporting : t.pobImport }}</button>
        </div>
        <p v-if="pobError" class="error small">{{ pobError }}</p>
        </section>
      </div>
      <template v-if="pobBuild">
        <CharacterView v-show="tab === 'build'" :build="pobBuild" :name="pobName" :icons="pobIcons" :eng-ready="engReady" :guide="guide" :part="view.build" :boss="settings.build_aim.boss">
          <template #actions>
            <button :aria-expanded="pobOpen" @click="pobOpen = !pobOpen">{{ t.chReimport }}</button>
            <button @click="clearPob">{{ t.pobClear }}</button>
          </template>
        </CharacterView>
        <Advisor v-if="pobBuild.game === 'poe2'" v-show="at('build', 'advisor')" v-model:aim="settings.build_aim" :save="saveSettings" :build="pobBuild" :eng-ready="engReady" :guide="guide" />
      <div v-show="at('build', 'export')" class="solo">
        <section>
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
              <p class="small up"><Icon name="check" /> {{ t.bpDone(bpResult.files.length, bpResult.dir) }}</p>
              <ul class="small"><li v-for="f in bpResult.files" :key="f" class="mono">{{ f }}</li></ul>
              <p v-if="bpResult.missing_nodes || bpResult.missing_gems" class="small error">{{ t.bpMissing(bpResult.missing_nodes, bpResult.missing_gems) }}</p>
            </template>
            <p v-if="bpError" class="error small">{{ bpError }}</p>
          </template>
        </section>
      </div>
      </template>
      <div v-show="tab === 'gen'" class="gen-tab">
        <div class="tabs gen-form">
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
        <div class="gen-left">
          <span class="seg">
            <button :class="{ on: genPick === 'ready' }" @click="genPick = 'ready'">{{ t.genReady }}</button>
            <button :class="{ on: genPick === 'custom' }" @click="genPick = 'custom'">{{ t.labCustom }}</button>
          </span>
          <label class="lab-play">{{ t.labPlay }}
            <select v-model="labPlay"><option v-for="(name, id) in t.labPlays" :key="id" :value="id">{{ name }}</option></select>
          </label>
          <p class="quiet small">{{ t.labPlayWhy[labPlay] }}<Hint :text="t.labPlayHint" /></p>
          <div v-show="genPick === 'ready'">
            <div class="tabs">
              <label v-if="labOfPlay.some((c) => c.plan)">{{ t.labSource }}
                <select v-model="labSource">
                  <option value="">{{ t.labAll }}</option>
                  <option value="plan">{{ t.labSourcePlan }}</option>
                  <option value="found">{{ t.labSourceFound }}</option>
                </select>
              </label>
              <label>{{ t.labDirection }}
                <select v-model="labDirection">
                  <option value="">{{ t.labAll }}</option>
                  <option v-for="d in labDirections" :key="d.id" :value="d.id">{{ d.name }}</option>
                </select>
              </label>
            </div>
            <div class="gen-cols quiet small"><span>{{ t.labCount(labShown.length, labOfPlay.length) }}<Hint :text="t.labHint" /></span><span>DPS<br />{{ t.rsHit }}</span></div>
            <p v-if="labError" class="error small">{{ labError }}</p>
            <p v-if="labOfPlay.length && !labShown.length" class="quiet small">{{ t.labNone }}</p>
            <template v-if="myClassCards.length">
              <h4>{{ t.labMine }}</h4>
              <div v-for="c in myClassCards" :key="`${c.skill.id}${c.ascendancy}${c.level}`" class="gen-mine">
              <button :class="['gen-item', { on: labOpened === c }]" :aria-pressed="labOpened === c" @click="openLab(c)">
                <img v-if="c.skill.icon" :src="c.skill.icon" alt="" /><span v-else />
                <span class="gen-name">{{ c.skill.name }}<span class="quiet small">{{ c.ascendancy }} · {{ t.pobLevel(c.level) }}</span><span v-for="x in upkeepNotes(c)" :key="x.label" class="warn small">{{ x.label }}</span></span>
                <span class="gen-nums"><span class="accent">{{ c.dps < 1 ? "–" : fmtN(c.dps) }}</span><span class="quiet small">{{ c.hit ? fmtN(c.hit) : "–" }}</span></span>
              </button>
              <button class="x" :title="t.labForget" :aria-label="t.labForget" @click="saveMine(myCards.filter((x) => x !== c))"><Icon name="close" /></button>
              </div>
            </template>
            <h4 v-if="labOfPlay.length">{{ t.labTitle(genClass, labOfPlay.length) }}</h4>
            <template v-for="c in labShown" :key="c.index">
              <button :class="['gen-item', { on: labOpened === c }]" :aria-pressed="labOpened === c" @click="openLab(c)">
                <img v-if="c.skill.icon" :src="c.skill.icon" alt="" /><span v-else />
                <span class="gen-name">{{ c.plan?.[lang] ?? c.skill.name }}<span class="quiet small">{{ c.ascendancy }}<template v-if="c.plan"> · {{ t.labDifficulty[c.plan.difficulty] }}</template><template v-if="playOf(c) === 'clear' && c.packs"> · {{ t.labPacks(Math.round(c.packs)) }}</template></span><span v-for="x in upkeepNotes(c)" :key="x.label" class="warn small">{{ x.label }}</span></span>
                <span class="gen-nums"><span class="accent">{{ c.dps < 1 ? "–" : fmtN(c.dps) }}</span><span class="quiet small">{{ c.hit ? fmtN(c.hit) : "–" }}</span></span>
              </button>
            </template>
          </div>
          <div v-show="genPick === 'custom'">
        <label>{{ t.genSkill }}
          <input v-model="genQuery" :placeholder="t.genSearch" />
          <select v-model="genSkill" size="14" class="full">
            <option v-for="s in genSkillList" :key="s.id" :value="s.id">{{ s.fits_class ? "" : "· " }}{{ s.name }} · {{ t.genUnlock(s.unlock) }} · {{ s.tags.filter((x) => x !== "grants_active_skill").join(", ") }}</option>
          </select>
        </label>
        <p class="quiet small">{{ t.genSkillNote(genFitCount, genSkills.length - genFitCount) }}<template v-if="genStage"> {{ t.stageNote[genStage] }}</template></p>
        <div class="tabs">
          <button class="primary" :disabled="fullBusy || !genClass || !genAsc || !genSkill" @click="engReady ? buildFull() : runGen()">{{ fullBusy ? t.labFullBusy : t.labFull }}</button>
        </div>
        <p class="quiet small">{{ engReady ? t.labFullHint : t.labFullNoPob }}</p>
        <p v-if="genError" class="error small">{{ genError }}</p>
          </div>
        </div>
        <div class="gen-right">
          <p v-if="!genResult" class="empty">{{ t.genEmpty }}</p>
          <template v-else>
            <div class="row gen-title">
              <img v-if="genResult.main_skill.icon" :src="genResult.main_skill.icon" class="gem-icon big" alt="" />
              <div>
                <h2>{{ labOpened?.plan?.[lang] ?? genResult.main_skill.name }}</h2>
                <span class="quiet small">{{ genResult.ascendancy }} · {{ t.pobLevel(genResult.level) }}<template v-if="labOpened"> · {{ t.labDelivery[labOpened.style.delivery] ?? labOpened.style.delivery }} · {{ t.labElement[labOpened.style.element] ?? labOpened.style.element }} · {{ t.labPlays[playOf(labOpened)] }}</template></span>
              </div>
              <button :class="{ primary: !guideFollowing }" :disabled="guideFollowing" @click="followGen"><Icon v-if="guideFollowing" name="check" /> {{ guideFollowing ? t.guideFollowing : t.guideFollow }}</button>
            </div>
            <p v-if="genStatsBusy" class="quiet small">{{ t.engCalcing }}</p>
            <template v-if="genStats">
              <div class="tiles">
                <div class="tile"><span class="label">{{ genStats.cycle?.dps ? t.stCycle : t.stDps }}</span><strong class="accent">{{ fmtN(genStats.dps) }}</strong></div>
                <div v-if="genStats.hit" class="tile"><span class="label">{{ t.rsHit }}</span><strong>{{ fmtN(genStats.hit) }}</strong></div>
                <div class="tile"><span class="label">{{ t.stEhp }}</span><strong>{{ fmtN(genStats.ehp) }}</strong></div>
                <div v-if="genStats.packs && labOpened && playOf(labOpened) === 'clear'" class="tile"><span class="label">{{ t.adClearCol }}<Hint :text="t.labPacksHint" /></span><strong>{{ t.labPacks(Math.round(genStats.packs)) }}</strong></div>
                <div class="tile"><span class="label">{{ t.stLife }} / {{ t.stEs }} / {{ t.stMana }}</span><strong>{{ fmtN(genStats.life) }} / {{ fmtN(genStats.energy_shield) }} / {{ fmtN(genStats.mana) }}</strong></div>
                <div class="tile"><span class="label">{{ t.stArmour }} / {{ t.stEvasion }}</span><strong>{{ fmtN(genStats.armour) }} / {{ fmtN(genStats.evasion) }}</strong></div>
                <div class="tile"><span class="label">{{ t.stRes }}<Hint :text="genResult.weapon ? (labOpened && playOf(labOpened) === 'cheap' ? t.labGearNoteCheap : t.labGearNote) : t.engGenNote" /></span><strong>{{ genStats.fire }} / {{ genStats.cold }} / {{ genStats.lightning }} / {{ genStats.chaos }}</strong></div>
              </div>
            </template>
            <CycleNote :cycle="genStats?.cycle" :ambush="genStats?.ambush" />
            <AssumeNote :assumes="genStats?.assumes ?? (labOpened && { fuel: labOpened.fuel, alone: labOpened.alone, minions: labOpened.team })" />
            <p v-if="genStatsError" class="error small">{{ genStatsError }}</p>
            <ul v-if="labOpened" class="notes small">
              <li v-if="labOpened.plan?.note">{{ labOpened.plan.note[lang] }}</li>
              <li v-if="labOpened.minions > 1 && !labOpened.team">{{ t.labMinions(labOpened.minions) }}</li>
              <li v-if="labOpened.shortage > 0">{{ t.labShortage(Math.ceil(labOpened.shortage)) }}</li>
              <li v-for="x in upkeepNotes(labOpened)" :key="x.label"><strong>{{ x.label }}.</strong> {{ x.text }}</li>
              <li v-if="labOpened.doubtful">{{ t.labDoubt }}</li>
              <li v-if="labOpened.dps < 1 && !labOpened.alone && !labOpened.fuel?.required && labOpened.team?.count !== 0">{{ t.labNoDps }}</li>
            </ul>
            <div class="views" role="tablist">
              <button v-for="x in genParts" :key="x.id" role="tab" :aria-selected="genPart === x.id" :class="{ on: genPart === x.id }" @click="genPart = x.id">{{ x.label }}</button>
            </div>
            <div v-show="genPart === 'skills'">
              <p class="small quiet">{{ t.genKeywords }}: {{ genResult.keywords.join(", ") }}<Hint :text="t.gdHint" /></p>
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
                  <div class="quiet small">{{ x.pace ? paceText(x.pace) : t.labRoleWhy[x.role] }}<template v-if="x.gives.includes('Stealth')"> {{ t.labStealth }}</template><template v-else-if="x.gives.includes('RagingSpirits')"> {{ t.labSparks }}</template><template v-else-if="x.gives.length"> {{ t.labGives(x.gives.map(stateName).join(", ")) }}</template></div>
                  <div v-if="x.supports.length" class="small">{{ t.labExtraSupports }}: {{ x.supports.map((s) => s.name).join(", ") }}</div>
                </li>
              </ul>
            </template>
          </div>
            </div>
            <div v-if="genResult.gear?.length" v-show="genPart === 'gear'">
              <p class="quiet small">{{ labOpened && playOf(labOpened) === 'cheap' ? t.labGearHintCheap : t.labGearHint }}</p>
              <GearList :gear="genGear" :level="genResult.level" :store-key="gearKey" />
              <p v-if="labOpened?.uniques.length" class="small">{{ t.labUniques }}: {{ labOpened.uniques.map((u) => `${u.name} (${gearSlot(u.slot)})`).join(", ") }}. <span class="quiet">{{ t.labUniquesHint }}</span></p>
              <template v-if="genResult.kit">
                <template v-if="genResult.kit.runes.length">
                  <h4>{{ t.adRunes }}<Hint :text="t.labRunesHint" /></h4>
                  <ul class="lab-extras">
                    <li v-for="r in genResult.kit.runes" :key="r.slot">
                      <span class="quiet small">{{ gearSlot(r.slot) }}</span>
                      <div>{{ r.runes.join(", ") }}</div>
                      <div class="small">{{ t.adRuneLines }}: {{ r.lines.join("; ") }}</div>
                      <div v-if="r.others.length" class="quiet small">{{ t.adRuneOther }}: {{ r.others.join(", ") }}</div>
                    </li>
                  </ul>
                </template>
                <template v-if="genResult.kit.anoints.length">
                  <h4>{{ t.adInstil }}<Hint :text="t.labInstilHint" /></h4>
                  <ul class="lab-extras">
                    <li v-for="p in genResult.kit.anoints" :key="p.name">
                      <div>{{ p.name }}: {{ p.lines.join("; ") }}</div>
                      <div class="quiet small">{{ t.adInstilNeed }}: {{ emotionText(p.emotions) }}</div>
                      <div v-if="p.unmeasured.length" class="quiet small">{{ t.adUniqueUnknown(p.unmeasured.join("; ")) }}</div>
                    </li>
                  </ul>
                </template>
                <template v-if="genResult.kit.flasks.length">
                  <h4>{{ t.flTitle }}<Hint :text="t.flHint" /></h4>
                  <GearList :gear="genResult.kit.flasks" :level="genResult.level" :store-key="null" :notes="flaskNotes(genResult.kit.flasks)" simple />
                </template>
              </template>
            </div>
            <div v-show="genPart === 'passives'" class="halves">
              <div>
          <h3>{{ t.genAscNodes }}</h3>
          <ol class="small"><li v-for="(a, i) in genResult.ascendancy_nodes" :key="i">{{ a.name }} <span class="quiet">(~{{ t.pobLevel(a.level) }})</span></li></ol>
              </div>
              <div>
          <h3>{{ t.genNotables }}</h3>
          <ul class="small">
            <li v-for="n in genNotables" :key="n.id">
              <span class="quiet">{{ t.pobLevel(n.level) }}</span> · <strong>{{ n.name }}</strong>
              <div class="quiet">{{ n.stats.join(" · ") }}</div>
            </li>
          </ul>
                <p class="small quiet">{{ t.genPoints(genResult.passives.length) }} · {{ t.genDefences[genResult.defence] }}</p>
              </div>
            </div>
            <div v-show="genPart === 'send'">
          <h3>{{ t.genSend }}</h3>
          <label>{{ t.bpName }} <input v-model="genName" /></label>
          <div class="tabs"><button class="primary" @click="sendGen">{{ t.genSend }}</button></div>
          <p v-if="genSent" class="small up"><Icon name="check" /> {{ t.genSent(genSent) }}</p>
          <h3>{{ t.gdPob }}</h3>
          <p class="quiet small">{{ t.gdPobHint }}</p>
          <div class="tabs">
            <button :disabled="!engReady || genCodeBusy" @click="copyPobCode">{{ genCodeBusy ? t.engCalcing : t.gdPobCopy }}</button>
          </div>
          <p v-if="!engReady" class="quiet small">{{ t.engNeed }}</p>
          <template v-if="genCode">
            <p class="small up"><Icon name="check" /> {{ genCodeCopied ? t.gdCopied : t.gdCopyManual }}</p>
            <textarea class="mono full small" rows="3" readonly :value="genCode" @focus="($event.target as HTMLTextAreaElement).select()" />
          </template>
          <p v-if="genCodeError" class="error small">{{ genCodeError }}</p>
            </div>
          </template>
        </div>
      </div>
      <div v-show="at('settings', 'general')" class="solo">
        <section>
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
        </section>
      </div>
      <div v-show="at('settings', 'keys')" class="solo">
        <section>
        <h3>{{ t.hotkeys }}<Hint :text="`${t.keyHint} ${t.keyOffHint}`" /></h3>
        <div class="keys">
          <label class="key"><span>{{ t.hkCheck }}</span><input v-model.trim="settings.price_key" type="text" placeholder="Ctrl+D" /></label>
          <label class="key"><span>{{ t.hkHideout }}</span><input v-model.trim="settings.hideout_key" type="text" placeholder="F5" /></label>
          <label class="key"><span>{{ t.hkWiki }}</span><input v-model.trim="settings.wiki_key" type="text" placeholder="Alt+W" /></label>
          <div v-for="[k, label] in [['G', t.guideTitle], ['H', t.hubKey], ['T', t.treeTitle]]" :key="k" class="key"><span>{{ label }}</span><span class="caps"><kbd>Ctrl</kbd><kbd>Alt</kbd><kbd>{{ k }}</kbd></span></div>
        </div>
        </section>
      </div>
      <div v-show="at('settings', 'log')" class="solo">
        <section>
        <h3>{{ t.clientLog }}<Hint :text="t.clientLogHint" /></h3>
        <label class="check">
          <input v-model="settings.client_log_enabled" type="checkbox" />
          {{ t.clientLogEnable }}
        </label>
        <div v-if="settings.client_log_enabled" class="leagues">
          <label v-for="g in (['poe2', 'poe1'] as Game[])" :key="g">
            {{ t.clientLogPath(gameLabel(g)) }}
            <span class="pathrow">
              <input v-model.trim="settings[logKey(g)]" type="text" placeholder="…\logs\Client.txt" @change="checkLogPath(g)" />
              <button @click="detectLog(g)">{{ t.clientLogDetect }}</button>
            </span>
            <span v-if="logExists[g] === true" class="small up"><Icon name="check" /> {{ t.clientLogFound }}</span>
            <span v-else-if="logExists[g] === false" class="small error">{{ t.clientLogNotFound }}</span>
          </label>
          <p v-if="detectNote" class="quiet small">{{ detectNote }}</p>
          <label class="check">
            <input v-model="settings.trade_notify" type="checkbox" />
            {{ t.tradeNotify }}
          </label>
        </div>
        </section>
      </div>
      <div v-show="tab === 'settings' && ['general', 'keys', 'log'].includes(view.settings)" class="savebar">
        <button class="primary" @click="saveSettings">{{ savedNote ? t.saved : t.save }}</button>
      </div>
      <div v-show="at('settings', 'pob')" class="solo">
        <section>
        <h3>{{ t.eng }}<Hint :text="t.engHint" /></h3>
        <p v-if="engProgress">{{ t.engProgress(engProgress.done, engProgress.total) }}</p>
        <p v-else-if="engine?.installed">{{ t.engInstalled(engine.installed.version, engMb(engine.installed.bytes)) }}</p>
        <p v-else class="quiet">{{ t.engNone }}</p>
        <div class="tabs">
          <button class="primary" :disabled="!!engProgress" @click="installEngine">{{ engine?.installed ? t.engUpdate : t.engInstall }}</button>
          <button v-if="engine?.installed" :disabled="!!engProgress" @click="removeEngine">{{ t.engRemove }}</button>
        </div>
        <p v-if="engError" class="error small">{{ engError }}</p>
        </section>
      </div>
      <div v-show="at('settings', 'data')" class="halves">
        <section>
        <h3>{{ t.dataTitle }}<Hint :text="t.dataHint" /></h3>
        <label class="check"><input v-model="settings.data_update" type="checkbox" @change="saveSettings" /> {{ t.dataAuto }}</label>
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
        <div>
        <section>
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
        <section>
        <h3>{{ t.perf }}<Hint :text="t.perfHint" /></h3>
        <p v-if="perfStats">{{ t.perfLine(perfStats.memory_mb.toFixed(0), fmtCpu(perfStats.cpu_pct), perfStats.processes) }}</p>
        <p v-if="perfStats" class="hint">{{ t.perfDetail(perfStats.windows, perfStats.pob_mb != null ? perfStats.pob_mb.toFixed(0) : null) }}</p>
        </section>
          <p v-if="logDir" class="quiet small">{{ t.logAt }}: {{ logDir }}</p>
        </div>
      </div>
      <footer>{{ t.disclaimer }}</footer>
    </main>
  </div>
</template>

<style scoped>
.layout { display: grid; grid-template-columns: 184px minmax(0, 1fr); height: 100vh; }
.layout > aside { background: var(--side); padding: 16px 8px 12px; display: flex; flex-direction: column; gap: 16px; }
.brand { display: flex; align-items: center; gap: 10px; padding: 0 8px; }
.brand strong { font-family: var(--item-font); font-size: 22px; line-height: 28px; font-weight: 500; }
.logo { flex: none; width: 26px; height: 26px; fill: none; stroke: var(--accent); stroke-width: 1.5; stroke-linejoin: round; }
nav { flex: 1; display: flex; flex-direction: column; gap: 2px; }
nav a { display: flex; align-items: center; gap: 10px; height: 34px; padding: 0 8px; border-radius: var(--r); color: var(--soft); white-space: nowrap; text-decoration: none; transition: background-color 0.14s var(--ease), color 0.14s var(--ease); }
nav a:hover { background: var(--panel); color: var(--ink); }
nav a:focus-visible { outline: none; box-shadow: var(--ring); }
nav a.active { background: var(--panel-2); color: var(--ink); }
nav a.settings { margin-top: auto; }
nav .icon { width: 18px; height: 18px; color: var(--quiet); }
nav a.active .icon { color: var(--accent); }
.badge { margin-left: auto; font-size: 12px; font-weight: 500; color: var(--accent); font-variant-numeric: tabular-nums; }
.aside-foot { display: grid; gap: 2px; padding: 12px 8px 0; border-top: 1px solid var(--line); font-size: 12px; line-height: 18px; }
.live { display: inline-flex; align-items: center; gap: 8px; color: var(--quiet); }
.live.on { color: var(--ink); }
.dot { width: 7px; height: 7px; border-radius: 50%; background: #55534c; flex: none; }
.dot.on { background: var(--good); }
main { overflow-y: auto; padding: 16px 32px; display: flex; flex-direction: column; }
/* Tiêu đề và dải màn hình con luôn thấy khi cuộn. */
.page-head { position: sticky; top: -16px; z-index: 10; margin: -16px -32px 20px; padding: 16px 32px 0; background: var(--bg); }
.page-head h1 { margin: 0 0 4px; font-size: 22px; line-height: 28px; font-weight: 500; }

/* Ba kiểu bố cục: một cột, hai cột bằng nhau, và việc chính kèm cột phụ. */
.solo { max-width: 1000px; }
.solo > section + section { margin-top: 32px; }
.halves { display: grid; grid-template-columns: minmax(0, 1fr) minmax(0, 1fr); gap: 0 40px; align-items: start; }
.halves section + section { margin-top: 28px; padding-top: 20px; border-top: 1px solid var(--line); }
.split { display: grid; grid-template-columns: minmax(0, 1fr) 300px; gap: 0 40px; align-items: start; }
.side { padding-left: 24px; border-left: 1px solid var(--line); min-width: 0; }
.side > .row:not(:first-child), .side > h3:not(:first-child) { margin-top: 28px; }
.side-row { display: flex; justify-content: space-between; align-items: baseline; gap: 12px; padding: 6px 0; font-size: 13px; }
.side-row > :first-child { min-width: 0; overflow-wrap: anywhere; }
.side-row > :last-child { flex: none; }
.side .conv { display: grid; grid-template-columns: 88px minmax(0, 1fr); }
.side .conv strong { text-align: right; }
.side .watch-row { grid-template-columns: minmax(0, 1fr) auto; gap: 0 8px; font-size: 13px; }
.side .watch-row .x { grid-row: 1; grid-column: 2; }
.block { display: block; }
.num { font-variant-numeric: tabular-nums; }
.savebar { position: sticky; bottom: -16px; max-width: 1000px; margin-top: 24px; padding: 12px 0; background: var(--bg); border-top: 1px solid var(--line); }
.hint { font-size: 12px; line-height: 16px; color: var(--quiet); }
.form-grid { display: grid; grid-template-columns: 1fr 1fr; gap: 16px; }
.span2 { grid-column: 1 / -1; }
.actions-row { display: flex; gap: 8px; margin-top: 16px; }
.versions { border-collapse: collapse; margin: 4px 0 8px; }
.versions td { padding: 4px 16px 4px 0; }
.label { font-size: 12px; line-height: 16px; color: var(--quiet); }
.keys { max-width: 640px; }
.key { display: grid; grid-template-columns: minmax(0, 1fr) 160px; align-items: center; gap: 16px; min-height: 44px; padding: 6px 0; border-bottom: 1px solid var(--line); font-size: 13px; color: var(--ink); }
.caps { display: flex; gap: 4px; }
kbd { font-family: inherit; font-size: 12px; line-height: 16px; border: 1px solid var(--line-strong); border-bottom-width: 2px; border-radius: var(--r-sm); padding: 1px 6px; background: var(--panel); }
ul { list-style: none; padding: 0; margin: 0; }
li { padding: 8px 0; border-bottom: 1px solid var(--line); }
li:last-child { border-bottom: none; }
.row { display: flex; flex-wrap: wrap; justify-content: space-between; align-items: center; gap: 8px 12px; margin-bottom: 4px; }
.row h3 { margin: 0; }
.tools { display: flex; flex-wrap: wrap; gap: 8px; align-items: center; }
.watch-row { display: grid; grid-template-columns: minmax(0, 1fr) 140px 80px 32px; gap: 12px; align-items: center; font-variant-numeric: tabular-nums; }
.watch-row > :nth-child(n + 2) { text-align: right; }
.watch-row .rarity-unique, .watch-row .rarity-rare, .watch-row .rarity-magic { font-weight: 500; }
.x { border: none; background: transparent; padding: 4px; line-height: 16px; color: var(--quiet); justify-self: end; }
.x:hover:not(:disabled) { color: var(--bad); background: transparent; }
.pathrow { display: flex; gap: 8px; }
.pathrow input { flex: 1; }
.whisper { display: grid; grid-template-columns: 48px minmax(0, 1fr) auto; gap: 12px; align-items: center; }
.deal { display: flex; flex-wrap: wrap; gap: 0 16px; }
.deal strong { font-weight: 500; }
.actions { display: flex; gap: 8px; }
.nums { display: flex; gap: 12px; flex-wrap: wrap; align-items: flex-end; margin: 12px 0; }
.nums input { width: 96px; }
.mono { font-family: "Cascadia Mono", Consolas, monospace; }
.full { width: 100%; }
.gem { display: inline-flex; align-items: center; }
.gem-icon { width: 24px; height: 24px; object-fit: contain; vertical-align: -7px; margin-right: 8px; }
.gem-icon.big { width: 40px; height: 40px; vertical-align: -14px; }
.item-icon-sm { width: 24px; height: 24px; object-fit: contain; vertical-align: -7px; margin-right: 8px; }
.skill-group { margin: 12px 0; }
.skill-supports { margin: 8px 0 0; padding-left: 24px; max-height: none; }
.skill-supports li { margin: 4px 0; border-bottom: none; }
.gem.active { font-size: 16px; font-weight: 500; }
.gem.support { color: var(--support); }
.conv { display: flex; gap: 8px; align-items: center; flex-wrap: wrap; margin: 12px 0; }
.conv input { width: 88px; }
.conv .accent { font-size: 20px; font-weight: 500; font-variant-numeric: tabular-nums; }
.rate-row { display: grid; grid-template-columns: minmax(0, 1fr) 150px 130px; gap: 12px; align-items: center; font-variant-numeric: tabular-nums; }
.rate-row > :nth-child(n + 2) { text-align: right; }
.rate-row strong, .watch-row strong { font-weight: 500; }
.tiles { display: flex; flex-wrap: wrap; gap: 16px 48px; margin: 16px 0 20px; }
.tile { display: grid; gap: 4px; }
.tile strong { font-size: 26px; line-height: 32px; font-weight: 500; font-variant-numeric: tabular-nums; }
.ms-active { display: flex; align-items: center; gap: 12px; padding: 12px 16px; margin-bottom: 8px; border-radius: var(--r); background: var(--panel); }
.ms-timer { margin-left: auto; font-size: 26px; line-height: 32px; font-weight: 500; font-variant-numeric: tabular-nums; color: var(--good); }
.ms-row { display: grid; grid-template-columns: 90px 1fr auto 70px; gap: 12px; align-items: center; font-variant-numeric: tabular-nums; }
.ms-row strong { text-align: right; font-weight: 500; }
.note-form { display: grid; gap: 8px; margin-top: 12px; }
.note-form textarea { width: 100%; resize: vertical; font-family: inherit; }
.route-sum { margin-top: 16px; }
/* Khu vực của act: đã qua thì sáng, chưa tới thì mờ, đang đứng thì màu đồng. */
.route-sum .zones { display: flex; flex-wrap: wrap; gap: 4px 16px; margin: 8px 0; }
.route-sum .zone { color: var(--quiet); }
.route-sum .zone small { margin-left: 4px; font-size: 11px; opacity: 0.7; font-variant-numeric: tabular-nums; }
.route-sum .zone.done { color: var(--ink); }
.route-sum .zone.here { color: var(--accent); font-weight: 500; }
.stage-chips { display: flex; flex-wrap: wrap; gap: 4px; margin-top: 12px; }
.stage-chips button { font-size: 12px; padding: 3px 10px; background: transparent; border-color: var(--line); color: var(--soft); }
.stage-chips button.primary { background: var(--panel-2); color: var(--ink); }
.stage-chips .current { color: var(--accent); }
.stage-chips .pinned { background: var(--accent-soft); }
.book-grid { display: grid; grid-template-columns: minmax(0, 5fr) minmax(0, 7fr); gap: 0 40px; margin-top: 8px; }
.book-skill { position: relative; min-height: 44px; padding: 4px 0 4px 40px; }
.book-skill strong { font-weight: 500; }
.book-skill .gem-icon { position: absolute; left: 0; top: 6px; width: 30px; height: 30px; margin: 0; }
.book-skill .sups { color: var(--quiet); }
.book-skill .sups span:not(:last-child)::after { content: ", "; color: var(--quiet); }
.book-skill .sups .fresh { color: var(--good); font-weight: 500; }
.new { margin-left: 8px; font-size: 12px; color: var(--good); }
.node-chip { display: inline-block; margin: 0 12px 4px 0; color: var(--soft); }
.node-chip.keystone { color: var(--accent); }
.node-chip.ascendancy { color: #c9a2e6; }
.book-item { display: grid; grid-template-columns: 88px minmax(0, 1fr); gap: 0 12px; padding: 6px 0; border-bottom: 1px solid var(--line); }
.book-item strong { font-weight: 500; }
.book-lines { grid-column: 2; }
.book-lines span:not(:last-child)::after { content: " · "; }
.guide-sum { display: flex; gap: 12px; align-items: center; padding: 8px 0; }
.guide-sum strong { font-size: 16px; line-height: 24px; font-weight: 500; }
.leagues { display: grid; gap: 12px; justify-items: start; margin-top: 12px; }
.leagues > label:not(.check) { width: 100%; }
footer { margin-top: auto; padding-top: 32px; font-size: 12px; color: var(--quiet); }
.two { display: grid; grid-template-columns: 1fr 1fr; gap: 16px; margin-bottom: 12px; }
textarea { resize: vertical; }
ol { padding-left: 20px; }
ol li { border-bottom: none; padding: 4px 0; }
/* Tạo build: danh sách bên trái, build đang xem bên phải. */
.gen-tab { display: grid; grid-template-columns: 340px minmax(0, 1fr); gap: 0 32px; align-items: start; }
.gen-form { grid-column: 1 / -1; margin: 0 0 20px !important; }
.lab-play { display: block; margin-top: 12px; }
.gen-left .tabs label { flex: 1; min-width: 0; }
.gen-left select { width: 100%; min-width: 0; }
.gen-cols { display: flex; justify-content: space-between; align-items: end; text-align: right; }
.gen-mine { display: flex; align-items: center; }
.gen-item { display: grid; grid-template-columns: 32px minmax(0, 1fr) auto; align-items: center; gap: 10px; width: 100%; padding: 8px; text-align: left; border: none; border-radius: var(--r); background: transparent; }
.gen-item.on { background: var(--panel-2); }
.gen-item img { width: 32px; height: 32px; object-fit: contain; }
.gen-name, .gen-nums { display: grid; }
.gen-nums { text-align: right; font-variant-numeric: tabular-nums; }
.gen-right { position: sticky; top: 72px; padding-left: 24px; border-left: 1px solid var(--line); min-height: 320px; }
.gen-title { flex-wrap: nowrap; }
.gen-title > div { flex: 1; min-width: 0; }
.gen-right .tiles { gap: 12px 32px; margin: 12px 0; }
.gen-right .tile strong { font-size: 16px; line-height: 24px; }
.gen-right .views { margin: 16px 0; }
.notes { color: var(--quiet); }
.notes li { padding: 2px 0; border: none; }
@media (max-width: 1100px) {
  main { padding: 16px 20px; }
  .page-head { margin: -16px -20px 16px; padding: 16px 20px 0; }
  .split { grid-template-columns: minmax(0, 1fr) 240px; gap: 0 24px; }
  .side { padding-left: 16px; }
  .gen-tab { grid-template-columns: 260px minmax(0, 1fr); gap: 0 20px; }
  .gen-right { padding-left: 16px; }
}
@media (max-width: 900px) {
  .layout { grid-template-columns: 164px minmax(0, 1fr); }
  .gen-tab { grid-template-columns: 210px minmax(0, 1fr); }
  .gen-title { flex-wrap: wrap; }
  .gen-title > div { flex-basis: 180px; }
  .gen-left .tabs label { flex-basis: 100%; }
  .split, .halves, .form-grid, .two, .book-grid { grid-template-columns: minmax(0, 1fr); }
  .side { margin-top: 24px; padding: 20px 0 0; border-left: none; border-top: 1px solid var(--line); }
}
</style>
