<script setup lang="ts">
import { iconFor, loadIcons } from "./icons";
import { computed, onMounted, ref, watch } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { openUrl } from "@tauri-apps/plugin-opener";
import { setLang, t } from "./i18n";
import { checkItem } from "./guideItem";
import { isEndgameArea, pickStage, slotName } from "./guideBook";
import { routeView } from "./actRoute";
import type { GuideState, FitSlot, ItemFit, ModLine, ParsedItem, PobStats, PriceCheckEvent, PriceRef, SearchResult, Settings, StatFilter } from "./types";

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
    })
    .catch(() => {});
  await listen<Settings>("settings-changed", (e) => {
    settings.value = e.payload;
    setLang(e.payload.language);
  });
  await listen<PriceCheckEvent>("price-check", (e) => {
    item.value = e.payload.item;
    filters.value = e.payload.filters;
    pinned.value = e.payload.pinned;
    isMap.value = e.payload.is_map;
    danger.value = e.payload.danger;
    result.value = null;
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
  return b.stages[pickStage(b, act, isEndgameArea(g.area?.id ?? null, lv), g.pinned ?? null)] ?? null;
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

// Tìm giá chỉ chạy khi người dùng bấm nút: không có request nền tự động.
async function search() {
  if (!item.value) return;
  loading.value = true;
  error.value = null;
  try {
    result.value = await invoke<SearchResult>("search_prices", { item: item.value, filters: filters.value });
  } catch (e) {
    error.value = String(e);
  } finally {
    loading.value = false;
  }
}

function close() {
  invoke("hide_overlay");
}

function onLeave() {
  if (!pinned.value) close();
}
</script>

<template>
  <div v-if="item" class="panel" @mouseleave="onLeave">
    <header>
      <img v-if="headIcon" :src="headIcon" class="item-icon" alt="" />
      <div>
        <div :class="['name', `rarity-${item.rarity}`]">{{ item.name }}</div>
        <div class="quiet small">{{ meta }}</div>
      </div>
      <button class="x" :title="t.close" @click="close">✕</button>
    </header>

    <section v-if="ninja" class="ninja">
      <div class="quiet small">{{ t.ninjaPrice }} · {{ t.ninjaSource }}</div>
      <div class="price">
        <strong>{{ fmt(ninja.value) }} {{ ninja.primary }}</strong>
        <span v-if="ninja.secondary_value !== null" class="quiet">≈ {{ fmt(ninja.secondary_value) }} {{ ninja.secondary }}</span>
      </div>
      <div v-if="ninja.confidence < 10" class="quiet small">{{ t.lowConfidence }}</div>
      <button class="watch" :disabled="watched" @click="addWatch">{{ watched ? t.watching : t.watchAdd }}</button>
    </section>

    <section v-if="isMap" class="mapmods">
      <div :class="danger.length ? 'error' : 'ok'">
        <strong>{{ danger.length ? t.mapDanger(danger.length) : t.mapSafe }}</strong>
      </div>
      <div v-for="(m, i) in item.mods" :key="i" :class="['small', danger.includes(i) ? 'bad' : '']">
        {{ danger.includes(i) ? "⚠ " : "" }}{{ m.text }}
      </div>
    </section>

    <section v-if="hasAffix && !isMap" class="tiers">
      <div class="row quiet small">
        <span>{{ t.modTiers }}</span>
        <span v-if="maxAffix">{{ t.affixSlots(affixCount.prefix, affixCount.suffix, maxAffix) }}</span>
      </div>
      <div v-for="(m, i) in item.mods" :key="i" class="tier-line">
        <span :class="['badge', m.affix?.kind]" :title="m.affix?.name">{{ badge(m) }}</span>
        <span class="txt">{{ m.text }}</span>
        <span v-if="rollOf(m) !== null" class="roll" :title="m.ranges?.map((r) => `${r[0]}–${r[1]}`).join(', ')">
          <span :style="{ width: `${Math.round(100 * (rollOf(m) ?? 0))}%` }" />
        </span>
      </div>
      <div class="quiet small">{{ item.game === "poe2" ? t.tierHintPoe2 : t.tierHintPoe1 }}</div>
    </section>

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

    <section v-if="filters.length">
      <div class="quiet small">{{ t.filters }}</div>
      <label v-for="f in filters" :key="f.id" class="filter">
        <input v-model="f.enabled" type="checkbox" />
        <span>{{ f.label }}</span>
        <input v-model.number="f.min" type="number" class="min" />
      </label>
    </section>
    <section v-else-if="item.mods.length && !isMap">
      <div v-for="(m, i) in item.mods" :key="i" class="small">{{ m.text }}</div>
    </section>

    <div class="actions">
      <button class="primary" :disabled="loading" @click="search">{{ loading ? t.searching : t.search }}</button>
      <button v-if="result" @click="openUrl(result.trade_url)">{{ t.openTrade }}</button>
    </div>

    <p v-if="error" class="error small">{{ error }}</p>
    <section v-if="result">
      <strong>{{ t.results(result.total) }}</strong>
      <p v-if="!result.listings.length" class="quiet">{{ t.noResults }}</p>
      <div v-for="(l, i) in result.listings" :key="i" class="listing">
        <strong><img v-if="iconFor(item.game, { id: l.currency })" :src="iconFor(item.game, { id: l.currency })" class="cur-icon" :alt="l.currency" />{{ l.amount }} {{ l.currency }}</strong>
        <span class="quiet small">{{ l.indexed ? new Date(l.indexed).toLocaleString() : "" }}</span>
      </div>
    </section>
  </div>
</template>

<style scoped>
.panel {
  margin: 6px; padding: 14px 16px; border: 1px solid var(--line-strong); border-top: 3px solid var(--accent); border-radius: var(--r-lg);
  background: rgba(20, 17, 14, 0.97); max-height: 520px; overflow-y: auto;
  box-shadow: 0 10px 30px rgba(0, 0, 0, 0.55);
}
header { display: flex; justify-content: space-between; gap: 8px; margin-bottom: 8px; }
.name { font-size: 16px; font-weight: 600; }
.small { font-size: 12px; }
.x { border: none; background: transparent; padding: 0 4px; color: var(--quiet); }
.x:hover { color: var(--bad); }
section { border-top: 1px solid var(--line); padding-top: 10px; margin-top: 10px; }
.filter { display: grid; grid-template-columns: 18px 1fr 64px; gap: 8px; align-items: center; padding: 3px 0; }
.min { width: 56px; }
.actions { display: flex; gap: 8px; margin-top: 10px; }
.listing { display: flex; justify-content: space-between; padding: 3px 0; }
.error { color: var(--bad); }
.price { display: flex; gap: 10px; align-items: baseline; font-size: 15px; }
.ninja strong { color: var(--accent); }
.item-icon { width: 40px; height: 40px; object-fit: contain; margin-right: 8px; flex: none; }
.cur-icon { width: 18px; height: 18px; vertical-align: -4px; margin-right: 4px; }
.tiers .row { display: flex; justify-content: space-between; }
.tier-line { display: flex; align-items: center; gap: 6px; font-size: 12px; padding: 1px 0; }
.tier-line .txt { flex: 1; }
.badge { min-width: 38px; font-size: 10px; text-align: center; padding: 0 4px; border-radius: 6px; border: 1px solid var(--line-strong); color: var(--quiet); }
.badge.prefix { border-color: #6fa8dc; color: #9cc4ea; }
.badge.suffix { border-color: #c9a2e6; color: #d8bdf0; }
.roll { width: 44px; height: 4px; background: var(--line); border-radius: 2px; overflow: hidden; }
.roll span { display: block; height: 100%; background: var(--accent); }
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
