<script setup lang="ts">
import { applyZoom } from "./zoom";
// Overlay trung tâm: không lấy focus của game; nút chỉ copy vào clipboard hoặc đổi cửa sổ Runeglass.
import { computed, onMounted, onUnmounted, ref } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { dragBar } from "./drag";
import { setLang, t } from "./i18n";
import { iconFor, loadIcons } from "./icons";
import { guideView } from "./guidePlan";
import { actOf } from "./actRoute";
import QuestList from "./QuestList.vue";
import type { Game, GuideState, MapsView, RateBoard, Settings, Sheet, Whisper } from "./types";

type HubTab = "quest" | "rates" | "maps" | "trade" | "build" | "sheets";
const tab = ref<HubTab>("rates");
const game = ref<Game>("poe2");
const settings = ref<Settings | null>(null);
const rates = ref<RateBoard | null>(null);
const ratesError = ref("");
const ratesLoaded = ref(false);
const conv = ref({ amount: 1, from: "", to: "" });
const maps = ref<MapsView | null>(null);
const whispers = ref<Whisper[]>([]);
const guide = ref<GuideState | null>(null);
const note = ref("");
// Cheat sheet của người chơi (ảnh / ghi chú chữ trong thư mục cheatsheets).
const sheets = ref<Sheet[]>([]);
const sheetIdx = ref(0);
const sheet = computed(() => sheets.value[Math.min(sheetIdx.value, sheets.value.length - 1)] ?? null);
const sheetLines = computed(() => (sheet.value?.kind === "text" ? sheet.value.data.split(/\r?\n/) : []));
async function loadSheets() {
  sheets.value = await invoke<Sheet[]>("sheets_list").catch(() => []);
}
const now = ref(localNow());
let timer: number | undefined;
const unlisten: (() => void)[] = [];

function localNow() {
  return Math.floor(Date.now() / 1000) - new Date().getTimezoneOffset() * 60;
}
const dayOf = (secs: number) => new Date(secs * 1000).toISOString().slice(0, 10);
const fmtDur = (s: number) => {
  s = Math.max(0, Math.round(s));
  const m = Math.floor(s / 60), x = s % 60;
  return `${m}:${String(x).padStart(2, "0")}`;
};
const fmtPrice = (n: number) => (n >= 100 ? n.toFixed(0) : n >= 1 ? n.toFixed(1) : n.toPrecision(2));
const gameLabel = (g: Game) => (g === "poe2" ? "PoE2" : "PoE1");

async function loadRates() {
  ratesError.value = "";
  try {
    loadIcons(game.value);
    rates.value = await invoke<RateBoard | null>("currency_rates", { game: game.value });
    const names = rates.value?.rows.map((r) => r.name) ?? [];
    if (!names.includes(conv.value.from)) conv.value.from = names[0] ?? "";
    if (!names.includes(conv.value.to)) conv.value.to = names.find((n) => n !== conv.value.from) ?? "";
  } catch (e) {
    ratesError.value = String(e);
  } finally {
    ratesLoaded.value = true;
  }
}
const converted = computed(() => {
  const rows = rates.value?.rows ?? [];
  const a = rows.find((r) => r.name === conv.value.from);
  const b = rows.find((r) => r.name === conv.value.to);
  return a && b && b.value ? (conv.value.amount * a.value) / b.value : null;
});

async function loadMaps() {
  maps.value = await invoke<MapsView>("maps_get", { game: game.value }).catch(() => null);
}
const today = computed(() => {
  const d = dayOf(now.value);
  const runs = (maps.value?.runs ?? []).filter((r) => dayOf(r.started) === d);
  const done = runs.filter((r) => r.in_map > 0);
  return { count: runs.length, avg: done.length ? done.reduce((s, r) => s + r.in_map, 0) / done.length : 0 };
});
const activeSecs = computed(() => {
  const a = maps.value?.active;
  const since = maps.value?.active_since;
  return a && since != null ? a.in_map + Math.max(0, now.value - since) : 0;
});

const danger = computed(() => (game.value === "poe1" ? settings.value?.map_danger_poe1 : settings.value?.map_danger_poe2) ?? []);
async function copy(text: string, msg = "") {
  try {
    await invoke("copy_text", { text });
    note.value = msg || `✓ ${text}`;
  } catch (e) {
    note.value = String(e);
  }
  setTimeout(() => (note.value = ""), 2500);
}
async function copyDangerRegex() {
  const rx = await invoke<string>("build_stash_regex", {
    spec: { avoid: danger.value, want: [], min_quantity: null, min_rarity: null, min_pack_size: null },
  }).catch(() => "");
  if (rx) copy(rx, t.hubCopied);
}

const trades = computed(() => whispers.value.filter((w) => w.incoming && w.trade).slice(0, 12));
const view = computed(() => (guide.value?.plan ? guideView(guide.value.plan, guide.value.character?.level ?? 1) : null));

function close() {
  invoke("hub_show", { show: false });
}
function refresh() {
  loadRates();
  loadMaps();
  if (tab.value === "sheets") loadSheets();
}

onMounted(async () => {
  settings.value = await invoke<Settings>("get_settings").catch(() => null);
  setLang(settings.value?.language);
  applyZoom(settings.value);
  unlisten.push(
    await listen<Settings>("settings-changed", (e) => {
      settings.value = e.payload;
      setLang(e.payload.language);
      applyZoom(e.payload);
    }),
    await listen<{ game: Game | null }>("game-status", (e) => {
      if (e.payload.game && e.payload.game !== game.value) {
        game.value = e.payload.game;
        rates.value = null;
        refresh();
      }
    }),
    await listen("hub-shown", refresh),
    await listen("sheets-changed", loadSheets),
    await listen<MapsView>("maps-update", (e) => {
      if (e.payload.game === game.value) maps.value = e.payload;
    }),
    await listen<Whisper>("whisper", (e) => (whispers.value = [e.payload, ...whispers.value].slice(0, 100))),
    await listen<GuideState>("guide-state", (e) => (guide.value = e.payload)),
  );
  whispers.value = await invoke<Whisper[]>("get_whispers").catch(() => []);
  guide.value = await invoke<GuideState>("guide_get").catch(() => null);
  // Đang chạy act thì mở sẵn tab Quest.
  if (actOf(guide.value?.area?.id ?? "") !== null) tab.value = "quest";
  // Cửa sổ hub được tạo khi mở nên có thể đã lỡ sự kiện game-status: hỏi game hiện tại.
  const g = await invoke<Game | null>("game_status").catch(() => null);
  if (g) game.value = g;
  refresh();
  timer = window.setInterval(() => {
    if (document.visibilityState === "visible") now.value = localNow();
  }, 1000);
});
onUnmounted(() => {
  unlisten.forEach((u) => u());
  window.clearInterval(timer);
});
</script>

<template>
  <div class="panel">
    <header class="grab" :title="t.dragHint" @pointerdown="dragBar">
      <div class="brand">
        <strong>{{ t.hubTitle }}</strong>
        <span class="game">{{ gameLabel(game) }}</span>
      </div>
      <button class="x" :title="t.hubClose" @click="close">✕</button>
    </header>
    <nav>
      <button v-for="x in (['quest', 'rates', 'maps', 'trade', 'build', 'sheets'] as HubTab[])" :key="x" :class="{ on: tab === x }" @click="tab = x; x === 'sheets' && loadSheets()">
        {{ x === "quest" ? t.hubQuest : x === "rates" ? t.hubRates : x === "maps" ? t.hubMaps : x === "trade" ? t.hubTrade : x === "build" ? t.hubBuild : t.hubSheets }}
        <span v-if="x === 'trade' && trades.length" class="count">{{ trades.length }}</span>
      </button>
    </nav>

    <div class="body">
      <QuestList v-if="tab === 'quest'" :guide="guide" />

      <template v-else-if="tab === 'rates'">
        <p v-if="ratesLoaded && !rates && !ratesError" class="quiet">{{ t.ratesNone }}</p>
        <p v-if="ratesError" class="error small">{{ ratesError }}</p>
        <template v-if="rates?.rows.length">
          <div class="conv">
            <input v-model.number="conv.amount" type="number" min="0" step="any" />
            <select v-model="conv.from"><option v-for="r in rates.rows" :key="r.name" :value="r.name">{{ r.name }}</option></select>
            <strong class="accent">= {{ converted === null ? "–" : fmtPrice(converted) }}</strong>
            <select v-model="conv.to"><option v-for="r in rates.rows" :key="r.name" :value="r.name">{{ r.name }}</option></select>
          </div>
          <div v-for="r in rates.rows.slice(0, 20)" :key="r.name" class="rate">
            <span><img v-if="iconFor(game, { name: r.name })" :src="iconFor(game, { name: r.name })" alt="" />{{ r.name }}</span>
            <strong>{{ fmtPrice(r.value) }} <span class="quiet small">{{ rates.primary }}</span></strong>
          </div>
          <p class="quiet small">{{ t.ratesFrom(rates.source, new Date(rates.updated_at)) }}</p>
        </template>
      </template>

      <template v-else-if="tab === 'maps'">
        <div v-if="maps?.active" class="active">
          <div>
            <div class="label">{{ maps.active.name }} · lv {{ maps.active.level }}</div>
            <strong class="timer">{{ fmtDur(activeSecs) }}</strong>
          </div>
        </div>
        <div class="tiles">
          <div><span class="label">{{ t.hubToday }}</span><strong>{{ today.count }}</strong></div>
          <div><span class="label">{{ t.msAvg }}</span><strong>{{ today.avg ? fmtDur(today.avg) : "–" }}</strong></div>
        </div>
        <button class="primary wide" :disabled="!danger.length" @click="copyDangerRegex">{{ t.hubRegexDanger }}</button>
        <p v-if="!danger.length" class="quiet small">{{ t.hubRegexNone }}</p>
        <div v-for="r in (maps?.runs ?? []).slice(0, 6)" :key="`${r.id}-${r.seed}-${r.started}`" class="run">
          <span>{{ r.name }}</span><span class="quiet">{{ fmtDur(maps?.active && r.seed === maps.active.seed && r.id === maps.active.id ? activeSecs : r.in_map) }}</span>
        </div>
      </template>

      <template v-else-if="tab === 'trade'">
        <p v-if="!trades.length" class="quiet">{{ t.hubNoWhisper }}</p>
        <div v-for="(w, i) in trades" :key="i" class="whisper">
          <div>
            <strong>{{ w.player }}</strong> <span class="quiet small">{{ w.time.slice(11, 16) }}</span>
            <div class="accent">{{ w.trade?.item }} <span v-if="w.trade?.price" class="quiet">· {{ w.trade.price }}</span></div>
            <div v-if="w.trade?.stash_tab != null && w.trade?.left != null" class="quiet small">{{ t.stashPos(w.trade.stash_tab, w.trade.left, w.trade.top ?? 0) }}</div>
          </div>
          <div class="btns">
            <button class="small" @click="copy(`/invite ${w.player}`)">{{ t.hubInvite }}</button>
            <button class="small" @click="copy(`@${w.player} `)">{{ t.hubReply }}</button>
          </div>
        </div>
      </template>

      <template v-else-if="tab === 'sheets'">
        <p v-if="!sheets.length" class="quiet small">{{ t.sheetsEmpty }}</p>
        <template v-else>
          <div class="chips">
            <button v-for="(x, i) in sheets" :key="x.file" :class="{ on: sheet?.file === x.file }" @click="sheetIdx = i">{{ x.name }}</button>
          </div>
          <img v-if="sheet?.kind === 'image'" :src="sheet.data" class="sheet-img" alt="" />
          <div v-else-if="sheet" class="sheet-text">
            <template v-for="(l, i) in sheetLines" :key="i">
              <button v-if="l.trim()" class="line" :title="t.sheetsCopyLine" @click="copy(l.trim())">{{ l }}</button>
              <div v-else class="gap" />
            </template>
          </div>
        </template>
      </template>

      <template v-else>
        <p v-if="!guide?.plan" class="quiet small">{{ t.guideNoPlan }}</p>
        <template v-else-if="view">
          <div class="label">{{ guide.plan.ascendancy }} · {{ t.guideLevel(guide.character?.level ?? 1) }}</div>
          <div v-for="g in view.ready" :key="g.id" :class="['gem', g.main ? 'main' : 'sup']">
            <img v-if="g.icon" :src="g.icon" alt="" />{{ g.name }}
          </div>
          <div v-for="g in view.upcoming" :key="g.id" class="gem later">
            <img v-if="g.icon" :src="g.icon" alt="" />{{ g.name }} <span class="quiet small">· {{ t.guideAt(g.at) }}</span>
          </div>
          <button class="wide" @click="invoke('guide_show', { show: !guide.visible })">{{ t.hubGuideToggle }}</button>
        </template>
      </template>
    </div>
    <footer class="quiet">{{ note || (tab === 'quest' ? t.questFoot : t.hubHint) }}</footer>
  </div>
</template>

<style scoped>
.panel {
  margin: 6px; height: calc(100vh / var(--zoom, 1) - 12px); display: flex; flex-direction: column;
  border: 1px solid var(--line-strong); border-top: 3px solid var(--accent); border-radius: var(--r-lg);
  background: rgba(22, 28, 38, 0.97); box-shadow: 0 10px 30px rgba(0, 0, 0, 0.55); font-size: 13px;
}
header { display: flex; justify-content: space-between; align-items: center; padding: 10px 14px 6px; }
.brand { display: flex; gap: 8px; align-items: baseline; }
.brand strong { color: var(--accent); font-size: 15px; }
.game { font-size: 11px; color: var(--quiet); border: 1px solid var(--line-strong); border-radius: 8px; padding: 0 6px; }
.x { border: none; background: transparent; color: var(--quiet); padding: 0 4px; }
.x:hover { color: var(--bad); }
nav { display: flex; gap: 2px; padding: 0 10px; border-bottom: 1px solid var(--line); }
nav button { border: none; background: transparent; border-radius: 0; color: var(--quiet); padding: 6px 8px; border-bottom: 2px solid transparent; }
nav button.on { color: var(--ink); border-bottom-color: var(--accent); }
nav button:hover:not(:disabled) { background: transparent; color: var(--ink); }
.count { font-size: 10px; background: var(--bad); color: #fff; border-radius: 8px; padding: 0 5px; margin-left: 4px; }
.body { flex: 1; overflow-y: auto; padding: 10px 14px; }
.conv { display: grid; grid-template-columns: 70px 1fr; gap: 6px; align-items: center; margin-bottom: 8px; padding: 8px; background: #161c26; border-radius: var(--r); }
.conv strong { text-align: right; padding-right: 4px; }
.conv input, .conv select { font-size: 12px; padding: 4px 6px; min-width: 0; }
.rate { display: flex; justify-content: space-between; padding: 4px 0; border-bottom: 1px solid var(--line); font-variant-numeric: tabular-nums; }
.rate img { width: 18px; height: 18px; vertical-align: -4px; margin-right: 6px; }
.active { display: flex; padding: 8px 10px; border: 1px solid rgba(116, 194, 122, 0.35); border-radius: var(--r); margin-bottom: 8px; }
.timer { font-size: 22px; color: var(--good); font-variant-numeric: tabular-nums; }
.tiles { display: grid; grid-template-columns: 1fr 1fr; gap: 8px; margin-bottom: 8px; }
.tiles div { background: #161c26; border-radius: var(--r); padding: 6px 10px; display: grid; }
.tiles strong { font-size: 18px; }
.label { font-size: 11px; color: var(--quiet); text-transform: uppercase; letter-spacing: 0.4px; }
.wide { width: 100%; margin: 6px 0; }
.run { display: flex; justify-content: space-between; padding: 3px 0; border-bottom: 1px solid var(--line); }
.whisper { display: grid; gap: 6px; padding: 8px 0; border-bottom: 1px solid var(--line); }
.btns { display: flex; gap: 6px; }
.gem { display: flex; align-items: center; gap: 6px; padding: 2px 0; }
.gem img { width: 22px; height: 22px; object-fit: contain; }
.gem.main { color: var(--accent); }
.gem.sup { color: var(--support); }
.gem.later { opacity: 0.7; }
.accent { color: var(--accent); }
.quiet { color: var(--quiet); }
.small { font-size: 11px; }
.error { color: var(--bad); }
.chips { display: flex; flex-wrap: wrap; gap: 4px; margin-bottom: 8px; }
.chips button { font-size: 11px; padding: 2px 8px; }
.chips button.on { border-color: var(--accent); color: var(--accent); }
.sheet-img { width: 100%; border-radius: var(--r); }
.sheet-text .line { display: block; width: 100%; text-align: left; background: none; border: 0; padding: 2px 4px; font-size: 12px; white-space: pre-wrap; border-radius: 4px; }
.sheet-text .line:hover { background: var(--accent-soft); }
.sheet-text .gap { height: 6px; }
footer { padding: 6px 14px 10px; font-size: 11px; border-top: 1px solid var(--line); }
</style>
