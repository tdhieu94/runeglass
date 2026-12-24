<script setup lang="ts">
import { applyZoom } from "./zoom";
import { iconFor, loadIcons } from "./icons";
import { computed, onMounted, ref, watch } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { openUrl } from "@tauri-apps/plugin-opener";
import { dragBar } from "./drag";
import { setLang, t } from "./i18n";
import { checkItem } from "./guideItem";
import { isEndgameArea, pickStage, slotName } from "./guideBook";
import { routeView } from "./actRoute";
import type { Game, GuideState, FitSlot, ItemFit, ModLine, ParsedItem, PobStats, PriceCheckEvent, PriceRef, SearchResult, Settings, StatFilter } from "./types";

const item = ref<ParsedItem | null>(null);
const filters = ref<StatFilter[]>([]);
const pinned = ref(false);
const result = ref<SearchResult | null>(null);
const loading = ref(false);
// Hợp build? PoB tính build khi thay món vào từng ô (tự chạy khi Ctrl+D nếu bật trong Cài đặt).
const fitData = ref<ItemFit | null>(null);
const fitBusy = ref(false);
const fitError = ref<string | null>(null);
const hasBuild = ref(false);
const settings = ref<Settings | null>(null);
const equipMsg = ref<string | null>(null);
let fitId = 0;
const error = ref<string | null>(null);
const ninja = ref<PriceRef | null>(null);
// Ảnh item: từ kết quả trade, nếu chưa có thì tra theo tên (currency, rune…).
const headIcon = computed(() => {
  const it = item.value;
  if (!it) return "";
  return result.value?.icon || iconFor(it.game, { name: it.name }) || iconFor(it.game, { name: it.base_type });
});
watch(item, (it) => {
  if (it) loadIcons(it.game);
});
const watched = ref(false);
const isMap = ref(false);
const danger = ref<number[]>([]);
let checkId = 0;

// Tier và khoảng roll (bản mô tả nâng cao). PoE2: tier càng cao càng tốt; PoE1: T1 là tốt nhất.
const hasAffix = computed(() => !!item.value?.mods.some((m) => m.affix || m.ranges?.length));
const affixCount = computed(() => {
  const mods = item.value?.mods ?? [];
  const count = (k: string) => new Set(mods.filter((m) => m.affix?.kind === k).map((m) => m.affix?.name || m.text)).size;
  return { prefix: count("prefix"), suffix: count("suffix") };
});
const maxAffix = computed(() => (item.value?.rarity === "magic" ? 1 : item.value?.rarity === "rare" ? 3 : 0));
/** Roll trong khoảng: 0..1 (trung bình các giá trị), null nếu không có khoảng. */
function rollOf(m: ModLine): number | null {
  if (!m.ranges?.length) return null;
  let sum = 0;
  m.ranges.forEach(([lo, hi], i) => {
    const v = m.values[i] ?? lo;
    // Khoảng âm (-10--5): giá trị càng gần hi càng "lớn".
    sum += hi === lo ? 1 : Math.min(1, Math.max(0, (v - lo) / (hi - lo)));
  });
  return sum / m.ranges.length;
}
function badge(m: ModLine): string {
  const a = m.affix;
  if (!a) return "";
  const k = a.kind === "prefix" ? "P" : a.kind === "suffix" ? "S" : a.kind === "implicit" ? "I" : a.kind === "unique" ? "U" : "";
  return a.tier ? `${k} T${a.tier}` : k;
}

const fmt = (n: number) => (n >= 100 ? n.toFixed(0) : n >= 1 ? n.toFixed(1) : n.toPrecision(2));

const meta = computed(() => {
  if (!item.value) return "";
  const parts = [item.value.rarity, item.value.base_type];
  if (item.value.item_level) parts.push(`ilvl ${item.value.item_level}`);
  if (item.value.influences?.length) parts.push(item.value.influences.join(", "));
  if (item.value.corrupted) parts.push("corrupted");
  return parts.join(" · ");
});

onMounted(async () => {
  invoke<Settings>("get_settings")
    .then((s) => {
      settings.value = s;
      setLang(s.language);
      applyZoom(s);
    })
    .catch(() => {});
  await listen<Settings>("settings-changed", (e) => {
    settings.value = e.payload;
    setLang(e.payload.language);
    applyZoom(e.payload);
  });
  // Bảng stat của trang trade tải xong sau khi panel đã hiện: thay bằng bộ lọc theo từng dòng.
  await listen<{ game: Game; name: string; base_type: string; filters: StatFilter[] }>("price-filters", (e) => {
    const it = item.value;
    if (!it || it.game !== e.payload.game || it.name !== e.payload.name || it.base_type !== e.payload.base_type) return;
    if (result.value) return;
    filters.value = e.payload.filters;
  });
  await listen<PriceCheckEvent>("price-check", (e) => {
    item.value = e.payload.item;
    filters.value = e.payload.filters;
    pinned.value = e.payload.pinned;
    isMap.value = e.payload.is_map;
    danger.value = e.payload.danger;
    result.value = null;
    needPick.value = null;
    error.value = null;
    fitData.value = null;
    fitError.value = null;
    equipMsg.value = null;
    fitId++;
    ninja.value = null;
    checkFit(e.payload.item, e.payload.is_map);
    invoke<GuideState>("guide_get")
      .then((g) => (guideSt.value = g))
      .catch(() => (guideSt.value = null));
    watched.value = false;
    loadNinja(e.payload.item);
    invoke<string[]>("watch_ids")
      .then((ids) => (watched.value = ids.includes(watchId(e.payload.item))))
      .catch(() => {});
  });
});

// Kiểm đồ theo build guide đang theo (file .build): giai đoạn chọn giống khung leveling.
const guideSt = ref<GuideState | null>(null);
const guideStage = computed(() => {
  const g = guideSt.value;
  const b = g?.book;
  if (!b) return null;
  const lv = g.character?.level ?? 1;
  const act = routeView(g.visited ?? [], g.area?.id ?? null).act.act;
  return b.stages[pickStage(b, act, lv, isEndgameArea(g.area?.id ?? null, lv), g.pinned ?? null)] ?? null;
});
const guideChecks = computed(() => (item.value && guideStage.value && fitApplies(item.value, isMap.value) ? checkItem(guideStage.value, item.value) : []));
const guideBest = computed(() => guideChecks.value[0] ?? null);
const guideGood = computed(() => {
  const c = guideBest.value;
  return !!c && (c.uniqueMatch || c.topHit || c.hits * 2 >= Math.max(1, c.lines.length));
});

// Giá tham khảo từ backend Runeglass (không gọi tới GGG); lỗi thì bỏ qua im lặng.
async function loadNinja(it: ParsedItem) {
  const id = ++checkId;
  try {
    const p = await invoke<PriceRef | null>("get_ninja_price", { item: it });
    if (id === checkId) ninja.value = p;
  } catch {
    /* backend chưa cấu hình hoặc lỗi mạng: overlay vẫn dùng được */
  }
}

// Phải khớp watch_id() bên Rust.
const watchId = (it: ParsedItem) =>
  `${it.game === "poe1" ? "Poe1" : "Poe2"}|${it.name}|${it.base_type}`.toLowerCase();

async function addWatch() {
  if (!item.value) return;
  try {
    await invoke("watch_add", { item: item.value });
    watched.value = true;
  } catch (e) {
    error.value = String(e);
  }
}

// Chỉ đồ mặc được: bỏ qua currency, gem, map, đồ PoE1.
const fitApplies = (it: ParsedItem, map: boolean) =>
  it.game === "poe2" && !map && ["normal", "magic", "rare", "unique"].includes(it.rarity) && !/Gem|Waystone|Tablet|Currency|Rune|Soul Core|Talisman|Relic|Quest/i.test(it.item_class);
async function checkFit(it: ParsedItem, map: boolean) {
  if (!fitApplies(it, map)) return;
  hasBuild.value = !!(await invoke("pob_get").catch(() => null));
  if (hasBuild.value && (settings.value?.item_fit_auto ?? true)) runFit();
}
async function runFit() {
  const id = ++fitId;
  fitBusy.value = true;
  fitError.value = null;
  try {
    const r = await invoke<ItemFit>("item_fit");
    if (id === fitId) fitData.value = r;
  } catch (e) {
    if (id === fitId) fitError.value = String(e);
  } finally {
    if (id === fitId) fitBusy.value = false;
  }
}
const slotLabel = (s: string) => t.scSlots[s] ?? s;
const bestSlot = computed<FitSlot | null>(() => {
  const f = fitData.value;
  return f && f.best !== null ? f.slots[f.best] ?? null : null;
});
const otherSlots = computed(() => (fitData.value?.slots ?? []).filter((s) => s !== bestSlot.value));
// Id stat của trade -> số băm (explicit/implicit/fractured… cùng một stat).
const hashOf = (id: string) => id.replace(/^[a-z]+\./, "");
interface ModTag {
  text: string;
  tag: "need" | "useful" | "extra";
}
// Nhãn từng dòng mod theo dòng cần tìm của ô lợi nhất. Dòng không khớp stat trade nào thì không gắn nhãn.
const modTags = computed<ModTag[]>(() => {
  const w = bestSlot.value?.weights;
  if (!w || !item.value) return [];
  const gains = new Map<string, number>();
  for (const m of w.mods) if (m.gain > 0) gains.set(hashOf(m.id), Math.max(gains.get(hashOf(m.id)) ?? 0, m.gain));
  const top = Math.max(0, ...gains.values());
  const out: ModTag[] = [];
  for (const m of item.value.mods) {
    const f = filters.value.find((x) => x.label === m.text && !x.id.startsWith("pseudo."));
    if (!f) continue;
    const g = gains.get(hashOf(f.id));
    out.push({ text: m.text, tag: g === undefined ? "extra" : g >= top * 0.5 ? "need" : "useful" });
  }
  return out;
});
// Dòng "Cần" của ô mà món này không có (tối đa 3).
const missing = computed(() => {
  const w = bestSlot.value?.weights;
  if (!w) return [];
  const have = new Set(filters.value.filter((f) => !f.id.startsWith("pseudo.")).map((f) => hashOf(f.id)));
  const top = Math.max(0, ...w.mods.map((m) => m.gain));
  const seen = new Set<string>();
  const out: string[] = [];
  for (const m of [...w.mods].sort((a, b) => b.gain - a.gain)) {
    if (m.gain < top * 0.5 || have.has(hashOf(m.id)) || seen.has(m.text)) continue;
    seen.add(m.text);
    out.push(m.text);
    if (out.length >= 3) break;
  }
  return out;
});
function warnText(w: FitSlot["fit"]["warnings"][number]): string {
  if (w.kind === "resist") return t.fitResist(t.scEl[w.element] ?? w.element, Math.round(w.from), Math.round(w.to));
  if (w.kind === "attribute") return t.fitAttr(t.scAttr[w.attr] ?? w.attr, Math.round(w.have), Math.round(w.need));
  return t.fitSpirit(Math.round(w.over));
}
async function equip(slot: string) {
  equipMsg.value = null;
  try {
    await invoke("equip_item", { slot });
    equipMsg.value = t.fitEquipped;
    runFit();
  } catch (e) {
    fitError.value = String(e);
  }
}

interface Delta {
  label: string;
  text: string;
  good: boolean;
}
/** Thay đổi đáng kể giữa chỉ số hiện tại và khi mặc món mới. */
function deltas(base: PobStats, next: PobStats): Delta[] {
  const out: Delta[] = [];
  const pct = (label: string, a: number, b: number) => {
    if (a <= 0 && b <= 0) return;
    const d = a > 0 ? ((b - a) / a) * 100 : 100;
    if (Math.abs(d) >= 0.5) out.push({ label, text: `${d > 0 ? "+" : ""}${d.toFixed(1)}%`, good: d > 0 });
  };
  const abs = (label: string, a: number, b: number, unit = "") => {
    const d = Math.round(b - a);
    if (d !== 0) out.push({ label, text: `${d > 0 ? "+" : ""}${d}${unit}`, good: d > 0 });
  };
  pct("DPS", base.dps, next.dps);
  pct("EHP", base.ehp, next.ehp);
  abs(t.cmpLife, base.life, next.life);
  abs("ES", base.energy_shield, next.energy_shield);
  abs("Armour", base.armour, next.armour);
  abs("Evasion", base.evasion, next.evasion);
  abs(t.cmpFire, base.fire, next.fire, "%");
  abs(t.cmpCold, base.cold, next.cold, "%");
  abs(t.cmpLightning, base.lightning, next.lightning, "%");
  abs(t.cmpChaos, base.chaos, next.chaos, "%");
  return out;
}

// Đồ rare: món cần khớp khoảng 2/3 số dòng đang bật, vì khớp hết thì gần như không có món nào.
const needPick = ref<number | null>(null);
const enabledCount = computed(() => filters.value.filter((f) => f.enabled).length);
const need = computed(() => {
  const n = enabledCount.value;
  const auto = item.value?.rarity === "rare" ? n - Math.floor(n / 3) : n;
  return Math.min(needPick.value ?? auto, n);
});
// Tìm giá chỉ chạy khi người dùng bấm nút: không có request nền tự động.
// Bộ lọc của lần tìm gần nhất: đổi bộ lọc sau khi tìm thì nút chuyển thành "Tìm lại".
const searchedKey = ref("");
const filtersKey = computed(() => JSON.stringify([filters.value, need.value]));
const stale = computed(() => !!result.value && searchedKey.value !== filtersKey.value);
// Số giây đang chờ theo giới hạn của trade API (đọc trạng thái trong app, không gọi mạng).
const waitSecs = ref(0);
async function search() {
  if (!item.value) return;
  loading.value = true;
  error.value = null;
  const key = filtersKey.value;
  const poll = window.setInterval(async () => {
    waitSecs.value = await invoke<number>("trade_wait").catch(() => 0);
  }, 500);
  try {
    result.value = await invoke<SearchResult>("search_prices", { item: item.value, filters: filters.value, need: need.value });
    searchedKey.value = key;
  } catch (e) {
    error.value = String(e);
  } finally {
    window.clearInterval(poll);
    waitSecs.value = 0;
    loading.value = false;
  }
}
/** Một lần bấm: chưa tìm hoặc bộ lọc đã đổi thì tìm rồi mở luôn trang trade đã lọc sẵn. */
async function openTrade() {
  if (!result.value || stale.value) await search();
  if (result.value && !stale.value) await openUrl(result.value.trade_url);
}

// Bố cục kiểu bảng kiểm giá: mỗi bộ lọc gắn với dòng mod để hiện tier, roll và loại dòng.
const league = computed(() => (item.value && settings.value ? (item.value.game === "poe1" ? settings.value.league_poe1 : settings.value.league_poe2) : ""));
const KIND_TAGS: Record<string, string> = { explicit: "explicit", implicit: "implicit", pseudo: "pseudo", rune: "rune", enchant: "enchant", fractured: "fractured", crafted: "crafted", desecrated: "desecrated", sanctum: "sanctum" };
const kindOf = (id: string) => KIND_TAGS[id.split(".")[0]] ?? "";
const rows = computed(() =>
  filters.value.map((f) => ({ f, mod: item.value?.mods.find((m) => m.text === f.label) ?? null, kind: kindOf(f.id) })),
);
const otherMods = computed(() => {
  const used = new Set(filters.value.map((f) => f.label));
  return (item.value?.mods ?? []).filter((m) => !used.has(m.text));
});
const ago = (iso: string | null) => (iso ? t.ovAgo(Date.now() - new Date(iso).getTime()) : "");

function close() {
  invoke("hide_overlay");
}

// Đóng khi chuột rời bảng / rời chỗ bấm phím do app (Rust) theo dõi, như EE2.
// Bảng đang có focus (chuột đã vào bảng) thì Esc cũng đóng.
window.addEventListener("keydown", (e) => {
  if (e.key === "Escape") close();
});
</script>

<template>
  <div v-if="item" class="panel">
    <div class="bar grab" :title="t.dragHint" @pointerdown="dragBar">
      <span>{{ league }}</span>
      <button class="x" :title="t.close" @click="close">✕</button>
    </div>
    <div class="body">
      <div class="title">
        <img v-if="headIcon" :src="headIcon" class="item-icon" alt="" />
        <div>
          <div :class="['name', `rarity-${item.rarity}`]">{{ item.name }}</div>
          <div v-if="item.base_type && item.base_type !== item.name" class="quiet small">{{ item.base_type }}</div>
        </div>
      </div>

      <div class="chips">
        <span class="box grow">{{ t.ovCategory }}: <b>{{ item.item_class || item.rarity }}</b></span>
        <span class="box dim">{{ item.corrupted ? t.ovCorrupted : t.ovNotCorrupted }}</span>
      </div>
      <div class="chips">
        <span v-if="item.item_level" class="box">{{ t.ovIlvl }}: <b>{{ item.item_level }}</b></span>
        <span v-if="item.quality" class="box">{{ t.ovQuality }}: <b>{{ item.quality }}%</b></span>
        <span v-if="item.gem_level" class="box">Lv <b>{{ item.gem_level }}</b></span>
        <span v-if="item.stack_size" class="box">{{ item.stack_size[0] }}/{{ item.stack_size[1] }}</span>
        <span v-if="filters.length" class="box outline">{{ t.ovStats(enabledCount, filters.length) }}</span>
        <span v-if="maxAffix && hasAffix" class="box dim">{{ t.affixSlots(affixCount.prefix, affixCount.suffix, maxAffix) }}</span>
      </div>

      <div v-if="ninja" class="ninja">
        <span class="label">{{ ninja.source === "ggg" ? t.ovGgg : t.ovNinja }}</span>
        <strong>{{ fmt(ninja.value) }} {{ ninja.primary }}</strong>
        <span v-if="ninja.secondary_value !== null" class="quiet small">≈ {{ fmt(ninja.secondary_value) }} {{ ninja.secondary }}</span>
        <span v-if="ninja.confidence < 10" class="quiet small" :title="t.lowConfidence">?</span>
        <button class="mini" :disabled="watched" @click="addWatch">{{ watched ? t.watching : t.watchAdd }}</button>
      </div>

      <div v-if="isMap" class="mapmods">
        <div :class="danger.length ? 'error' : 'ok'">
          <strong>{{ danger.length ? t.mapDanger(danger.length) : t.mapSafe }}</strong>
        </div>
        <div v-for="(m, i) in item.mods" :key="i" :class="['mrow', danger.includes(i) ? 'bad' : '']">
          {{ danger.includes(i) ? "⚠ " : "" }}{{ m.text }}
        </div>
      </div>

      <div v-if="rows.length" class="filters">
        <label v-for="r in rows" :key="r.f.id" :class="['frow', { off: !r.f.enabled }]">
          <input v-model="r.f.enabled" type="checkbox" />
          <span class="ftext">
            <span>{{ r.f.label }}</span>
            <span class="tags">
              <span v-if="r.kind" :class="['tag', r.kind]">{{ r.kind }}</span>
              <span v-if="r.mod && badge(r.mod)" :class="['tag', 'tier', r.mod.affix?.kind]" :title="r.mod.affix?.name">{{ badge(r.mod) }}</span>
              <span v-if="r.mod && rollOf(r.mod) !== null" class="roll" :title="r.mod.ranges?.map((x) => `${x[0]}–${x[1]}`).join(', ')">
                <span :style="{ width: `${Math.round(100 * (rollOf(r.mod) ?? 0))}%` }" />
              </span>
            </span>
          </span>
          <input v-model.number="r.f.min" type="number" class="min" :placeholder="String(r.f.value)" />
        </label>
      </div>
      <div v-if="otherMods.length && !isMap" class="others">
        <div class="quiet small caps">{{ t.ovOtherMods }}</div>
        <div v-for="(m, i) in otherMods" :key="i" class="mrow">
          <span v-if="badge(m)" :class="['tag', 'tier', m.affix?.kind]">{{ badge(m) }}</span>
          {{ m.text }}
        </div>
      </div>
      <div v-if="hasAffix && !isMap" class="quiet small hint">{{ item.game === "poe2" ? t.tierHintPoe2 : t.tierHintPoe1 }}</div>

      <label v-if="enabledCount > 1" class="small need">
        {{ t.ovNeed }}
        <select :value="need" @change="needPick = Number(($event.target as HTMLSelectElement).value)">
          <option v-for="n in enabledCount" :key="n" :value="n">{{ n }}</option>
        </select>
        {{ t.ovNeedOf(enabledCount) }}
      </label>
      <div class="toolbar">
        <button class="primary" :class="{ stale }" :disabled="loading" @click="search">{{ loading ? (waitSecs > 0 ? t.ovWaiting(waitSecs) : t.searching) : stale ? t.ovSearchAgain : t.search }}</button>
        <span v-if="result" class="quiet small caps">{{ t.ovMatched(result.total) }} · {{ t.ovOnline }}</span>
        <button class="mini right" :disabled="loading" :title="t.gpOpenHint" @click="openTrade">Trade ↗</button>
      </div>
      <p v-if="error" class="error small">{{ error }}</p>
      <template v-if="result">
        <p v-if="!result.listings.length" class="quiet small">{{ t.noResults }}</p>
        <table v-else class="listings">
          <thead>
            <tr><th>{{ t.ovPrice }}</th><th>iLvl</th><th>{{ t.ovListed }}</th></tr>
          </thead>
          <tbody>
            <tr v-for="(l, i) in result.listings" :key="i">
              <td>
                <img v-if="iconFor(item.game, { id: l.currency })" :src="iconFor(item.game, { id: l.currency })" class="cur-icon" :alt="l.currency" />{{ l.amount }} {{ l.currency }}
              </td>
              <td>{{ l.item_level ?? "" }}</td>
              <td><span v-if="l.online" class="dot" :title="t.ovOnline" />{{ ago(l.indexed) }}</td>
            </tr>
          </tbody>
        </table>
      </template>

    <section v-if="guideStage && fitApplies(item, isMap)" class="gcheck">
      <div class="quiet small">{{ t.gcTitle(guideStage.title) }}</div>
      <p v-if="!guideBest" class="quiet small">{{ t.gcNoSlot }}</p>
      <template v-else>
        <div class="fit-head">
          <span :class="['verdict', guideGood ? 'upgrade' : 'worse']">{{ guideGood ? t.gcGood : t.gcWeak }}</span>
          <span class="small">{{ slotName(guideBest.slot) }} · {{ t.gcHits(guideBest.hits, guideBest.lines.length) }}</span>
        </div>
        <div v-if="guideBest.guide.unique" class="small" :class="guideBest.uniqueMatch ? 'up' : 'quiet'">
          {{ guideBest.uniqueMatch ? "✓" : "" }} {{ t.gcUnique(guideBest.guide.unique) }}
        </div>
        <div v-else-if="guideBest.guide.base" class="small" :class="guideBest.baseMatch ? 'up' : 'quiet'">
          {{ guideBest.baseMatch ? `✓ ${t.gcBaseOk}` : t.gcBase(guideBest.guide.base) }}
        </div>
        <ol class="gc-lines">
          <li v-for="(l, i) in guideBest.lines" :key="i" :class="l.mod ? 'hit' : 'miss'">
            <span class="gc-mark">{{ l.mod ? "✓" : "✗" }}</span>
            <span>{{ l.line }}<span v-if="l.mod" class="quiet"> · {{ l.mod }}</span></span>
          </li>
        </ol>
        <div v-for="c in guideChecks.slice(1)" :key="c.slot" class="quiet small">{{ slotName(c.slot) }} · {{ t.gcHits(c.hits, c.lines.length) }}</div>
      </template>
    </section>
      <section v-if="fitApplies(item, isMap) && (hasBuild || !guideStage)" class="fit">
      <div class="quiet small">{{ t.fit }}</div>
      <p v-if="!hasBuild" class="quiet small">{{ t.fitNoBuild }}</p>
      <button v-else-if="!fitData && !fitBusy" @click="runFit">{{ t.fitRun }}</button>
      <p v-if="fitBusy" class="quiet small">{{ t.fitRunning }}</p>
      <p v-if="fitError" class="error small">{{ fitError }}</p>
      <template v-if="fitData">
        <p v-if="!fitData.slots.length" class="quiet small">{{ t.cmpNoSlot }}</p>
        <template v-if="bestSlot">
          <div class="fit-head">
            <span :class="['verdict', bestSlot.fit.verdict]">{{ t.fitVerdict[bestSlot.fit.verdict] }}</span>
            <span class="small">{{ t.fitFor(slotLabel(bestSlot.slot)) }} · {{ t.fitPoints(bestSlot.fit.delta) }}</span>
          </div>
          <div class="small quiet">{{ bestSlot.equipped ? t.cmpReplacing(bestSlot.equipped) : t.cmpEmpty }}</div>
          <div class="deltas">
            <span v-for="d in deltas(fitData.base, bestSlot.stats)" :key="d.label" :class="d.good ? 'up' : 'down'">{{ d.label }} {{ d.text }}</span>
            <span v-if="!deltas(fitData.base, bestSlot.stats).length" class="quiet small">{{ t.cmpSame }}</span>
          </div>
          <p v-for="(w, i) in bestSlot.fit.warnings" :key="i" class="small down warn-line">⚠ {{ warnText(w) }}</p>
          <div v-if="modTags.length" class="fit-mods">
            <div v-for="m in modTags" :key="m.text" class="fit-mod">
              <span :class="['chip', m.tag]">{{ m.tag === "need" ? t.fitNeed : m.tag === "useful" ? t.fitUseful : t.fitExtra }}</span>
              <span class="small">{{ m.text }}</span>
            </div>
          </div>
          <p v-if="missing.length" class="small">{{ t.fitMissing }} <span class="quiet">{{ missing.join(" · ") }}</span></p>
          <p v-if="maxAffix && hasAffix && (affixCount.prefix < maxAffix || affixCount.suffix < maxAffix)" class="small quiet">
            {{ t.fitOpen(maxAffix - affixCount.prefix, maxAffix - affixCount.suffix) }}
          </p>
          <button @click="equip(bestSlot.slot)">{{ t.fitEquip(slotLabel(bestSlot.slot)) }}</button>
        </template>
        <div v-for="s in otherSlots" :key="s.slot" class="cmp-slot small">
          <span :class="['verdict', 'mini', s.fit.verdict]">{{ t.fitVerdict[s.fit.verdict] }}</span>
          {{ t.fitFor(slotLabel(s.slot)) }} · {{ t.fitPoints(s.fit.delta) }}
          <a href="#" @click.prevent="equip(s.slot)">{{ t.fitEquip(slotLabel(s.slot)) }}</a>
        </div>
        <p v-if="equipMsg" class="small up">{{ equipMsg }}</p>
      </template>
    </section>

    </div>
  </div>
</template>

<style scoped>
/* Bảng kiểm giá cao bằng cửa sổ game, tông xám xanh để tách khỏi nền game. */
.panel {
  --bg: #1d2430; --card: #262f3d; --line: #344055; --line-strong: #46536b; --text: #dfe6f1; --quiet: #8e9bb0;
  --accent: #d4a24e; --accent-ink: #1a1206; --accent-soft: rgba(212, 162, 78, 0.14);
  height: calc(100vh / var(--zoom, 1)); display: flex; flex-direction: column; background: var(--bg); color: var(--text);
  border-left: 1px solid #0d1117; border-right: 1px solid #0d1117; font-size: 13px;
}
.bar { position: relative; text-align: center; padding: 6px 30px; font-variant: small-caps; letter-spacing: 0.04em; color: var(--quiet); background: #171d27; border-bottom: 1px solid #0d1117; }
.bar .x { position: absolute; right: 6px; top: 3px; }
.body { flex: 1; overflow-y: auto; padding: 10px 14px 16px; }
.caps { font-variant: small-caps; letter-spacing: 0.03em; }
.title { display: flex; align-items: center; gap: 10px; margin-bottom: 8px; }
.name { font-size: 16px; font-weight: 700; }
.small { font-size: 12px; }
.x { border: none; background: transparent; padding: 0 4px; color: var(--quiet); }
.x:hover { color: var(--bad); background: transparent; }
.chips { display: flex; flex-wrap: wrap; gap: 6px; margin-bottom: 6px; }
.box { background: var(--card); border-radius: 3px; padding: 3px 9px; font-variant: small-caps; letter-spacing: 0.03em; }
.box b { font-weight: 700; }
.box.grow { flex: 1; }
.box.dim { color: var(--quiet); }
.box.outline { background: transparent; border: 1px solid var(--line-strong); }
.ninja { display: flex; align-items: baseline; gap: 8px; margin: 8px 0 4px; padding: 6px 9px; background: var(--card); border-radius: 3px; }
.ninja .label { color: var(--quiet); font-variant: small-caps; }
.ninja strong { color: var(--accent); font-size: 15px; }
.ninja .mini { margin-left: auto; }
.mini { font-size: 12px; padding: 2px 9px; }
.right { margin-left: auto; }
.filters { margin-top: 10px; }
.frow { display: grid; grid-template-columns: 18px minmax(0, 1fr) 62px; gap: 9px; align-items: center; padding: 7px 0; border-bottom: 1px solid var(--line); cursor: pointer; }
.frow.off .ftext > span:first-child { color: var(--quiet); }
.ftext { display: flex; flex-direction: column; gap: 3px; font-weight: 600; font-variant: small-caps; letter-spacing: 0.02em; }
.tags { display: flex; align-items: center; gap: 5px; font-weight: 400; }
.toolbar button.stale { box-shadow: 0 0 0 2px rgba(212, 162, 78, 0.45); }
.tag { font-size: 10px; line-height: 14px; padding: 0 5px; border-radius: 3px; background: #313b4c; color: var(--quiet); text-transform: uppercase; letter-spacing: 0.04em; font-variant: normal; }
.tag.pseudo { background: #3a3550; color: #b9addf; }
.tag.rune { background: #23498a; color: #cfe0ff; }
.tag.implicit { background: #2f4a44; color: #a7d8c9; }
.tag.fractured, .tag.desecrated { background: #4a3a26; color: #e8c98f; }
.tag.tier { background: transparent; border: 1px solid #c9a227; color: #f0cf5a; }
.tag.tier.suffix { border-color: #a98bd6; color: #cdb6f2; }
.tag.tier.implicit, .tag.tier.unique { border-color: var(--line-strong); color: var(--quiet); }
.min { width: 62px; padding: 4px 6px; text-align: center; background: #151b24; }
.others { margin-top: 10px; }
.mrow { padding: 3px 0; font-size: 12px; }
.hint { margin-top: 4px; }
.roll { width: 40px; height: 4px; background: var(--line); border-radius: 2px; overflow: hidden; }
.roll span { display: block; height: 100%; background: var(--accent); }
label.need { display: flex; align-items: center; gap: 6px; margin-top: 10px; }
.toolbar { display: flex; align-items: center; gap: 10px; margin: 12px 0 6px; }
.listings { width: 100%; border-collapse: collapse; font-size: 12.5px; }
.listings th { text-align: left; font-variant: small-caps; color: var(--quiet); font-weight: 600; padding: 3px 6px; border-bottom: 1px solid var(--line-strong); }
.listings td { padding: 3px 6px; }
.listings tbody tr:nth-child(odd) { background: rgba(255, 255, 255, 0.035); }
.dot { display: inline-block; width: 6px; height: 6px; border-radius: 50%; background: #e8913a; margin-right: 6px; vertical-align: 1px; }
.error { color: var(--bad); }
.item-icon { width: 40px; height: 40px; object-fit: contain; flex: none; }
.cur-icon { width: 18px; height: 18px; vertical-align: -4px; margin-right: 4px; }
.gcheck, .fit { margin-top: 12px; padding: 9px 11px; background: var(--card); border-radius: 4px; }
.gc-lines { list-style: none; margin: 6px 0 4px; padding: 0; font-size: 12px; }
.gc-lines li { display: grid; grid-template-columns: 16px minmax(0, 1fr); gap: 4px; padding: 1px 0; }
.gc-lines li.hit .gc-mark { color: var(--good); }
.gc-lines li.miss { color: var(--quiet); }
.fit button { width: 100%; margin-top: 6px; }
.fit-head { display: flex; align-items: center; gap: 8px; margin: 4px 0 2px; }
.verdict { font-weight: 700; padding: 1px 8px; border-radius: 4px; font-size: 13px; }
.verdict.mini { font-size: 11px; padding: 0 5px; font-weight: 600; }
.verdict.upgrade { background: rgba(116, 194, 122, 0.2); color: var(--good); }
.verdict.same { background: rgba(212, 162, 78, 0.18); color: var(--accent); }
.verdict.worse { background: rgba(229, 128, 106, 0.2); color: var(--bad); }
.warn-line { margin: 2px 0; }
.fit-mods { margin: 6px 0 4px; }
.fit-mod { display: grid; grid-template-columns: 52px minmax(0, 1fr); gap: 6px; align-items: center; padding: 1px 0; }
.chip { font-size: 10.5px; text-align: center; border-radius: 4px; padding: 0 4px; }
.chip.need { background: rgba(116, 194, 122, 0.18); color: var(--good); }
.chip.useful { background: rgba(212, 162, 78, 0.14); color: var(--accent); }
.chip.extra { background: rgba(255, 255, 255, 0.06); color: #9a8f80; }
.cmp-slot { padding: 4px 0; border-top: 1px solid var(--line); }
.deltas { display: flex; flex-wrap: wrap; gap: 4px 10px; font-size: 12px; }
.deltas .up { color: var(--good); }
.deltas .down { color: var(--bad); }
.mapmods .bad { color: var(--bad); font-weight: 600; }
.ok { color: var(--good); }
.watch { margin-top: 6px; font-size: 12px; padding: 2px 8px; }
</style>
