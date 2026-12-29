<script setup lang="ts">
import { fmtPrice } from "./money";
import AssumeNote from "./AssumeNote.vue";
import Hint from "./Hint.vue";
import Icon from "./Icon.vue";
import { applyZoom } from "./zoom";
import { iconFor, loadIcons } from "./icons";
import { computed, onMounted, ref, watch } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { openUrl } from "@tauri-apps/plugin-opener";
import { dragBar } from "./drag";
import { setLang, t } from "./i18n";
import { checkItem } from "./guideItem";
import { clashText, goalGear, slotName } from "./guideBook";
import { aimText, flaskWhy, gearSlot, itemDelta, sameStats } from "./buildAim";
import ResultDelta from "./ResultDelta.vue";
import WhyNote from "./WhyNote.vue";
import type { Game, GuideState, FitSlot, ItemFit, ModLine, ParsedItem, PriceCheckEvent, PriceRef, SearchResult, Settings, StatFilter, Worth } from "./types";

const item = ref<ParsedItem | null>(null);
const filters = ref<StatFilter[]>([]);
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
// Hai phần của bảng: giá và hợp build. Ô ở đầu bảng ghi luôn kết quả của từng phần.
const pane = ref<"price" | "fit">("price");
const error = ref<string | null>(null);
// Lần Ctrl+D gần nhất không đọc được món, bảng đang là món trước.
const notRead = ref(false);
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
const worth = ref<Worth | null>(null);
let checkId = 0;

// Tier và khoảng roll (bản mô tả nâng cao). T1 là tốt nhất ở cả hai game.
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
    const moved = JSON.stringify(settings.value?.build_aim) !== JSON.stringify(e.payload.build_aim);
    settings.value = e.payload;
    // Đổi hướng ở tab Build khi panel đang mở: chấm lại theo hướng mới.
    if (moved && fitData.value) runFit();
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
  await listen<GuideState>("guide-state", (e) => (guideSt.value = e.payload));
  await listen("price-check-error", () => (notRead.value = true));
  await listen<PriceCheckEvent>("price-check", (e) => {
    notRead.value = false;
    item.value = e.payload.item;
    filters.value = e.payload.filters;
    isMap.value = e.payload.is_map;
    danger.value = e.payload.danger;
    worth.value = e.payload.worth;
    result.value = null;
    pane.value = "price";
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

// Dòng mà build đang theo cần ở ô này. Kết luận nên mặc hay không chỉ lấy từ số đo của PoB.
const guideSt = ref<GuideState | null>(null);
const goal = computed(() => goalGear(guideSt.value));
const goalChecks = computed(() => (item.value && goal.value && fitApplies(item.value, isMap.value) ? checkItem(goal.value, item.value) : []));
const goalBest = computed(() => goalChecks.value[0] ?? null);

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
const bestSlot = computed<FitSlot | null>(() => {
  const f = fitData.value;
  return f && f.best !== null ? f.slots[f.best] ?? null : null;
});
const showFit = computed(() => !!item.value && fitApplies(item.value, isMap.value));
/** Giá trên trang trade là giá thật; chưa tìm thì mới dùng giá tham khảo. */
const priceText = computed(() => {
  if (sale.value) return sale.value.text;
  return ninja.value ? `${fmtPrice(ninja.value.value)} ${ninja.value.primary}` : "";
});
/** Kết quả vừa tìm trên trade, nói bằng lời. Có giá thật thì nó thay kết luận theo dòng. */
const sale = computed(() => {
  const r = result.value;
  if (!r) return null;
  const l = r.listings[0];
  if (!l) return { text: t.saNone, cls: "check", notes: [t.saNoneWhy] };
  const e = r.estimate;
  const middle = e && (e.value < 1 && e.secondary && e.rate ? `${fmtPrice(e.value * e.rate)} ${e.secondary}` : `${fmtPrice(e.value)} ${e.primary}`);
  const cheapest = `${l.amount} ${l.currency}`;
  return {
    text: r.dropped.length ? t.saFloor(cheapest) : t.saFrom(cheapest),
    cls: "price",
    notes: [
      r.dropped.length ? t.saDropped(r.dropped.join(", ")) : t.saExact(r.total),
      r.listings.length > 1 && middle ? t.saMiddle(middle) : "",
      r.total < 3 ? t.saFew : "",
      item.value?.rarity === "unique" && searchedLines.value === 0 ? t.saUnique : "",
    ].filter(Boolean),
  };
});
const fitTile = computed(() => {
  if (fitBusy.value) return { text: t.fitRunning, cls: "quiet" };
  if (bestSlot.value) return { text: t.fitVerdict[bestSlot.value.verdict], cls: bestSlot.value.verdict };
  if (!hasBuild.value && goalBest.value) return { text: t.gcHits(goalBest.value.hits, goalBest.value.lines.length), cls: "quiet" };
  return { text: t.seeAll, cls: "quiet" };
});
// Dòng ngon, dòng rác: chuyện bán được hay không. Món hợp build thì giữ để mặc dù khó bán.
const wear = computed(() => worth.value?.verdict === "junk" && bestSlot.value?.verdict === "upgrade");
const worthNotes = computed(() => {
  const w = worth.value;
  if (!w) return [];
  return [
    w.missing && t.woMissing[w.missing],
    w.mixed && t.woMixed,
    w.verdict !== "junk" && item.value?.corrupted && t.woCorrupted,
    w.low_level && t.woLowLevel,
  ].filter((x): x is string => !!x);
});
function markOf(m: ModLine | null) {
  const mark = m && worth.value?.marks[item.value?.mods.indexOf(m) ?? -1];
  if (!mark) return null;
  return { kind: mark.kind, text: mark.kind === "low" ? t.woLow(mark.keep, m.values.length > 1) : t.woMark[mark.kind] };
}
function openFit() {
  pane.value = "fit";
  if (hasBuild.value && !fitData.value && !fitBusy.value) runFit();
}
// Craft tiếp: chỉ nói khi có gì để làm.
// Điều kiện cứng bị phạm; kháng, thuộc tính và Spirit đã có cảnh báo riêng kèm số.
const lost = computed(() => (bestSlot.value?.broken ?? []).filter((b) => b !== "resist" && b !== "attribute" && b !== "spirit"));
const craft = computed(() => {
  const c = fitData.value?.craft;
  return c && (!c.known || c.prefix + c.suffix || c.essences.length) ? c : null;
});
const otherSlots = computed(() => (fitData.value?.slots ?? []).filter((s) => s !== bestSlot.value));
// Nhãn từng dòng theo ô lợi nhất: thiếu dòng đó thì kết quả mất nhiều nhất mất bao nhiêu (PoB đo), hoặc hỏng một điều kiện cứng.
const modTags = computed(() => {
  const lines = bestSlot.value ? (fitData.value?.lines ?? []) : [];
  const top = Math.max(0, ...lines.map((l) => l.gain));
  return lines.map((l) => ({ text: l.text, tag: !l.must && l.gain < 0.003 ? "extra" : l.must || l.gain >= top * 0.5 ? "need" : "useful" }));
});
function warnText(w: FitSlot["warnings"][number]): string {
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

const enabledCount = computed(() => filters.value.filter((f) => f.enabled).length);
// Tìm giá chỉ chạy khi người dùng bấm nút: không có request nền tự động.
// Bộ lọc của lần tìm gần nhất: đổi bộ lọc sau khi tìm thì nút chuyển thành "Tìm lại".
const searchedKey = ref("");
const searchedLines = ref(0);
const filtersKey = computed(() => JSON.stringify(filters.value));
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
    // Xoá trắng ô tối thiểu thì v-model.number trả về chuỗi rỗng.
    const list = filters.value.map((f) => ({ ...f, min: typeof f.min === "number" ? f.min : null }));
    result.value = await invoke<SearchResult>("search_prices", { item: item.value, filters: list });
    searchedKey.value = key;
    searchedLines.value = enabledCount.value;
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
const KIND_TAGS: Record<string, string> = { explicit: "explicit", implicit: "implicit", pseudo: "pseudo", rune: "rune", augment: "rune", enchant: "enchant", fractured: "fractured", crafted: "crafted", desecrated: "desecrated", sanctum: "sanctum" };
const kindOf = (id: string) => KIND_TAGS[id.split(".")[0]] ?? "";
const rows = computed(() =>
  filters.value.map((f) => ({ f, mod: item.value?.mods[f.lines[0] ?? -1] ?? null, kind: item.value?.mods[f.lines[0] ?? -1]?.kind ?? kindOf(f.id) })),
);
const otherMods = computed(() => {
  const used = new Set(filters.value.flatMap((f) => f.lines));
  return (item.value?.mods ?? []).filter((_, i) => !used.has(i));
});
const ago = (iso: string | null) => (iso ? t.ovAgo(Date.now() - new Date(iso).getTime()) : "");

function close() {
  invoke("hide_overlay");
}

// Bảng không tự đóng: chỉ đóng bằng ✕, Esc, hoặc Ctrl+D khi chuột ở trong bảng (app Rust lo).
// Bảng đang có focus (chuột đã vào bảng) thì Esc cũng đóng.
window.addEventListener("keydown", (e) => {
  if (e.key === "Escape") close();
});
</script>

<template>
  <div v-if="item" class="panel">
    <div class="bar grab" :title="t.dragHint" @pointerdown="dragBar">
      <span>{{ league }}</span>
      <button class="x" :title="t.close" @click="close"><Icon name="close" /></button>
    </div>
    <div class="body">
      <p v-if="notRead" class="error small" role="status">{{ t.ovStale }}</p>
      <div :class="['plate', `q-${item.rarity}`]">
        <img v-if="headIcon" :src="headIcon" class="item-icon" alt="" />
        <div class="item-name">{{ item.name }}</div>
        <div v-if="item.base_type && item.base_type !== item.name" class="item-base">{{ item.base_type }}</div>
      </div>

      <div class="facts">
        <span>{{ item.item_class || item.rarity }}</span>
        <span v-if="item.item_level">{{ t.ovIlvl }} <b>{{ item.item_level }}</b></span>
        <span v-if="item.quality">{{ t.ovQuality }} <b>{{ item.quality }}%</b></span>
        <span v-if="item.gem_level">Lv <b>{{ item.gem_level }}</b></span>
        <span v-if="item.stack_size"><b>{{ item.stack_size[0] }}/{{ item.stack_size[1] }}</b></span>
        <span v-if="maxAffix && hasAffix">{{ t.affixSlots(affixCount.prefix, affixCount.suffix, maxAffix) }}</span>
        <span :class="{ error: item.corrupted }">{{ item.corrupted ? t.ovCorrupted : t.ovNotCorrupted }}</span>
      </div>

      <div v-if="sale" class="worth">
        <strong :class="sale.cls">{{ sale.text }}</strong>
        <p v-for="n in sale.notes" :key="n" class="small">{{ n }}</p>
        <p v-if="bestSlot?.verdict === 'upgrade'" class="small up">{{ t.woWearWhy }}</p>
      </div>
      <div v-else-if="worth" class="worth">
        <strong :class="wear ? 'keep' : worth.verdict">{{ wear ? t.woWear : t.woVerdict[worth.verdict] }}</strong><Hint :text="t.woHint" />
        <p class="small">{{ t.woGood(worth.good) }} {{ wear ? `${t.woHard} ${t.woWearWhy}` : t.woNext[worth.verdict] }}</p>
        <p v-for="n in worthNotes" :key="n" class="small quiet">{{ n }}</p>
      </div>

      <div v-if="showFit" class="tiles" role="tablist">
        <button role="tab" :aria-selected="pane === 'price'" :class="{ on: pane === 'price' }" @click="pane = 'price'">
          <span>{{ t.ovTilePrice }}</span><strong :class="{ accent: priceText }">{{ priceText || t.ovUnpriced }}</strong>
        </button>
        <button role="tab" :aria-selected="pane === 'fit'" :class="{ on: pane === 'fit' }" @click="openFit">
          <span>{{ t.fit }}</span><strong :class="fitTile.cls">{{ fitTile.text }}</strong>
        </button>
      </div>

      <div v-show="pane === 'price' || !showFit">
      <div v-if="ninja" class="ninja">
        <span class="label">{{ ninja.source === "ggg" ? t.ovGgg : t.ovNinja }}</span>
        <strong v-if="!showFit">{{ fmtPrice(ninja.value) }} {{ ninja.primary }}</strong>
        <span v-if="ninja.secondary_value !== null" class="quiet small">≈ {{ fmtPrice(ninja.secondary_value) }} {{ ninja.secondary }}</span>
        <span v-if="ninja.confidence < 10" class="quiet small" :title="t.lowConfidence">?</span>
        <button class="mini" :disabled="watched" @click="addWatch">{{ watched ? t.watching : t.watchAdd }}</button>
      </div>

      <div v-if="isMap" class="mapmods">
        <div :class="danger.length ? 'error' : 'ok'">
          <strong>{{ danger.length ? t.mapDanger(danger.length) : t.mapSafe }}</strong>
        </div>
        <div v-for="(m, i) in item.mods" :key="i" :class="['mrow', danger.includes(i) ? 'bad' : '']">
          <Icon v-if="danger.includes(i)" name="warn" /> {{ m.text }}
        </div>
      </div>

      <div v-if="rows.length" class="filters">
        <div class="fhead"><span>{{ t.ovStats(enabledCount, filters.length) }}</span></div>
        <label v-for="r in rows" :key="r.f.id" :class="['frow', { off: !r.f.enabled }]">
          <input v-model="r.f.enabled" type="checkbox" />
          <span class="ftext">
            <span>{{ r.f.label }}</span>
            <span class="tags">
              <span v-if="markOf(r.mod)" :class="['mark', markOf(r.mod)?.kind]">{{ markOf(r.mod)?.text }}</span>
              <span v-if="r.kind" :class="['tag', r.kind]">{{ r.kind }}</span>
              <span v-if="r.mod && badge(r.mod)" :class="['tag', 'tier', r.mod.affix?.kind]" :title="r.mod.affix?.name">{{ badge(r.mod) }}</span>
              <span v-if="r.mod && rollOf(r.mod) !== null" class="roll" :title="r.mod.ranges?.map((x) => `${x[0]}–${x[1]}`).join(', ')">
                <span :style="{ width: `${Math.round(100 * (rollOf(r.mod) ?? 0))}%` }" />
              </span>
            </span>
          </span>
          <input v-if="!r.mod || r.mod.values.length" v-model.number="r.f.min" type="number" class="min" :placeholder="String(r.f.value)" />
        </label>
      </div>
      <div v-if="otherMods.length && !isMap" class="others">
        <div class="quiet small caps">{{ t.ovOtherMods }}</div>
        <div v-for="(m, i) in otherMods" :key="i" class="mrow">
          <span v-if="markOf(m)" :class="['mark', markOf(m)?.kind]">{{ markOf(m)?.text }}</span>
          <span v-if="badge(m)" :class="['tag', 'tier', m.affix?.kind]">{{ badge(m) }}</span>
          {{ m.text }}
        </div>
      </div>
      <div v-if="hasAffix && !isMap" class="quiet small hint">{{ t.tierHint }}</div>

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
              <td>{{ ago(l.indexed) }}</td>
            </tr>
          </tbody>
        </table>
      </template>
      </div>

      <div v-if="showFit" v-show="pane === 'fit'">
      <section class="fit">
      <p v-if="!hasBuild" class="quiet small">{{ t.fitNoBuild }}</p>
      <button v-else-if="!fitData && !fitBusy" @click="runFit">{{ t.fitRun }}</button>
      <p v-if="fitBusy" class="quiet small">{{ t.fitRunning }}</p>
      <p v-if="fitError" class="error small">{{ fitError }}</p>
      <template v-if="fitData">
        <p v-if="bestSlot?.rule" class="quiet small">{{ t.flRule }}</p>
        <p v-else class="quiet small">{{ t.fitAim }} {{ aimText(fitData.aim, fitData.direction) }}</p>
        <p v-if="!fitData.slots.length" class="quiet small">{{ t.cmpNoSlot }}</p>
        <template v-if="bestSlot">
          <div class="fit-head">
            <span :class="['verdict', bestSlot.verdict]">{{ t.fitVerdict[bestSlot.verdict] }}</span>
            <span class="small">{{ t.fitFor(gearSlot(bestSlot.slot, bestSlot.place)) }}</span>
          </div>
          <div class="small quiet">{{ bestSlot.equipped ? t.cmpReplacing(bestSlot.equipped) : t.cmpEmpty }}</div>
          <p v-if="bestSlot.rule" class="small">{{ flaskWhy(bestSlot.rule) }}</p>
          <template v-else>
            <ResultDelta class="fit-result" :a="fitData.base.result" :b="bestSlot.after.result" :chips="itemDelta(fitData.base, bestSlot.after)" />
            <p v-if="sameStats(fitData.base, bestSlot.after)" class="quiet small">{{ t.cmpSame }}</p>
          </template>
          <p v-if="fitData.instilled.length" class="small quiet">{{ t.fitInstilled(fitData.instilled.join(", ")) }}</p>
          <AssumeNote v-if="!bestSlot.rule" :assumes="fitData.assumes" />
          <WhyNote :reason="fitData.reason" :tested="fitData.tested" held="same" />
          <p v-if="bestSlot.verdict === 'trade'" class="small">{{ t.fitTradeWhy }}</p>
          <p v-for="b in lost" :key="b" class="small down warn-line"><Icon name="warn" /> {{ t.fitBroken[b] }}</p>
          <p v-for="(w, i) in bestSlot.warnings" :key="i" class="small down warn-line"><Icon name="warn" /> {{ warnText(w) }}</p>
          <div v-if="modTags.length" class="fit-mods">
            <div v-for="m in modTags" :key="m.text" class="fit-mod">
              <span :class="['chip', m.tag]">{{ m.tag === "need" ? t.fitNeed : m.tag === "useful" ? t.fitUseful : t.fitExtra }}</span>
              <span class="small">{{ m.text }}</span>
            </div>
          </div>
          <template v-if="bestSlot.want">
            <p class="small" :class="{ up: bestSlot.want.wanted }">{{ bestSlot.want.wanted ? t.fitWanted : t.fitWant }} ({{ bestSlot.want.hits }}/{{ bestSlot.want.lines.length }})</p>
            <ol v-if="!goalBest" class="gc-lines">
              <li v-for="(l, i) in bestSlot.want.lines" :key="i" :class="l.ok ? 'hit' : 'miss'"><span class="gc-mark"><Icon :name="l.ok ? 'check' : 'close'" /></span><span>{{ l.text }}</span></li>
            </ol>
          </template>
          <p v-else-if="!bestSlot.rule" class="small quiet">{{ fitData.advised ? t.fitSlotFine : t.fitNoAdvice }}</p>
          <div v-if="craft" class="fit-mods">
            <p class="small">{{ t.crTitle }}<Hint :text="t.crHint" /></p>
            <p v-if="!craft.known" class="small quiet">{{ t.crUnknown }}</p>
            <template v-else>
              <p class="small quiet">{{ craft.prefix + craft.suffix ? t.crOpen(craft.prefix, craft.suffix, craft.magic) : t.crFull }} <template v-if="craft.lines.length">{{ t.crBest }}</template></p>
              <div v-for="l in craft.lines" :key="l.text" class="fit-mod"><span class="chip useful">{{ l.kind }}</span><span class="small">{{ l.text }}</span></div>
              <p v-if="craft.lines.length" class="small quiet">{{ craft.magic ? t.crMagic : t.crRare }}</p>
              <p v-else-if="craft.prefix + craft.suffix" class="small quiet">{{ t.crNothing }}</p>
              <p v-if="craft.crafted" class="small quiet">{{ t.crCrafted }}</p>
              <p v-for="e in craft.essences" :key="e.name" class="small">{{ e.worst === null ? t.crEssence(e.name, e.text) : t.crPerfect(e.name, e.text, e.worst < 0) }}</p>
            </template>
          </div>
          <button @click="equip(bestSlot.slot)">{{ t.fitEquip(gearSlot(bestSlot.slot, bestSlot.place)) }}</button>
        </template>
        <div v-for="s in otherSlots" :key="s.slot" class="cmp-slot small">
          <span :class="['verdict', 'mini', s.verdict]">{{ t.fitVerdict[s.verdict] }}</span>
          {{ t.fitFor(gearSlot(s.slot, s.place)) }}
          <a href="#" @click.prevent="equip(s.slot)">{{ t.fitEquip(gearSlot(s.slot, s.place)) }}</a>
        </div>
        <p v-if="equipMsg" class="small up">{{ equipMsg }}</p>
      </template>
    </section>
      <p v-if="guideSt?.clash" class="small warn-line down"><Icon name="warn" /> {{ clashText(guideSt.clash) }}</p>
      <section v-if="goal" class="gcheck">
        <div class="quiet small">{{ t.gcTitle(goal.title) }}<template v-if="goalBest"> · {{ slotName(goalBest.slot) }} · {{ t.gcHits(goalBest.hits, goalBest.lines.length) }}</template></div>
        <p v-if="!goalBest" class="quiet small">{{ t.gcNoSlot }}</p>
        <template v-else>
          <div v-if="goalBest.guide.unique" class="small" :class="goalBest.uniqueMatch ? 'up' : 'quiet'">
            <Icon v-if="goalBest.uniqueMatch" name="check" /> {{ t.gcUnique(goalBest.guide.unique) }}
          </div>
          <div v-else-if="goalBest.guide.base" class="small" :class="goalBest.baseMatch ? 'up' : 'quiet'">
            <Icon v-if="goalBest.baseMatch" name="check" /> {{ goalBest.baseMatch ? t.gcBaseOk : t.gcBase(goalBest.guide.base) }}
          </div>
          <p v-if="goalBest.uniqueMatch && bestSlot && bestSlot.verdict !== 'upgrade'" class="quiet small">{{ t.gcUniqueLow }}</p>
          <ol class="gc-lines">
            <li v-for="(l, i) in goalBest.lines" :key="i" :class="l.mod ? 'hit' : 'miss'">
              <span class="gc-mark"><Icon :name="l.mod ? 'check' : 'close'" /></span>
              <span>{{ l.line }}<span v-if="l.mod && l.mod !== l.line" class="quiet"> · {{ l.mod }}</span></span>
            </li>
          </ol>
        </template>
      </section>
      </div>
    </div>
    <div v-show="pane === 'price' || !showFit" class="dockbar">
      <div class="toolbar">
        <button class="primary" :class="{ stale }" :disabled="loading" @click="search">{{ loading ? (waitSecs > 0 ? t.ovWaiting(waitSecs) : t.searching) : stale ? t.ovSearchAgain : t.search }}</button>
        <span v-if="result" class="quiet small caps">{{ t.ovMatched(result.total) }} · {{ t.ovInstant }}</span>
        <button class="mini right" :disabled="loading" :title="t.gpOpenHint" @click="openTrade">Trade <Icon name="external" /></button>
      </div>
    </div>
  </div>
</template>

<style scoped>
/* Bảng kiểm giá cao bằng cửa sổ game. Thứ tự đọc: tên món, giá, các dòng lọc, danh sách bán. */
.panel { height: calc(100vh / var(--zoom, 1)); display: flex; flex-direction: column; background: var(--panel); color: var(--ink); border: solid #0a0a09; border-width: 0 1px; font-size: 13px; }
.bar { position: relative; text-align: center; padding: 6px 32px; font-size: 12px; color: var(--quiet); background: var(--side); }
.bar .x { position: absolute; right: 4px; top: 2px; }
.x { border: none; background: transparent; padding: 4px 8px; color: var(--quiet); }
.x:hover:not(:disabled) { color: var(--bad); background: transparent; }
.body { flex: 1; overflow-y: auto; padding: 0 16px 16px; }
.small { font-size: 12px; line-height: 16px; }
.caps { color: var(--quiet); }
.error { color: var(--bad); }

.plate { position: relative; margin: 0 -16px; padding: 8px 64px; min-height: 60px; display: grid; align-content: center; }
.item-icon { position: absolute; left: 12px; top: 50%; width: 44px; height: 44px; margin-top: -22px; object-fit: contain; }
.facts { display: flex; flex-wrap: wrap; justify-content: center; gap: 0 12px; padding: 8px 0; font-size: 12px; color: var(--quiet); }
.facts b { font-weight: 500; color: var(--soft); font-variant-numeric: tabular-nums; }

.worth { padding: 4px 0 12px; }
.worth strong { font-size: 16px; line-height: 24px; font-weight: 500; }
.worth p { margin: 0; }
.worth .keep, .mark.good { color: var(--good); }
.worth .check, .worth .price, .mark.low { color: var(--accent); }
.worth .junk, .mark.junk { color: var(--bad); }
.mark { font-size: 11px; font-weight: 600; }

.ninja { display: flex; align-items: baseline; gap: 8px; padding: 8px 0; }
.ninja .label { color: var(--quiet); font-size: 12px; }
.ninja strong { color: var(--accent); font-size: 16px; line-height: 24px; font-weight: 500; font-variant-numeric: tabular-nums; }
.ninja .mini { margin-left: auto; align-self: center; }
.mini { font-size: 12px; padding: 1px 8px; }
.right { margin-left: auto; }

.fhead { padding: 8px 0 4px; font-size: 12px; color: var(--quiet); border-top: 1px solid var(--line); }
.frow { display: grid; grid-template-columns: 16px minmax(0, 1fr) 60px; gap: 12px; align-items: center; min-height: 44px; padding: 4px 0; cursor: pointer; }
.frow + .frow { border-top: 1px solid var(--line); }
.frow.off .ftext > span:first-child { color: var(--quiet); }
.frow.off .roll span { background: var(--quiet); }
.ftext { display: flex; flex-direction: column; font-weight: 500; line-height: 18px; }
.tags { display: flex; align-items: center; gap: 8px; font-size: 11px; line-height: 16px; font-weight: 400; color: var(--quiet); }
/* Loại dòng ghi bằng chữ; chỉ rune, enchant, fractured có màu vì đổi cách định giá. */
.tag.rune, .tag.enchant { color: var(--support); }
.tag.fractured, .tag.desecrated { color: var(--unique); }
.tag.tier { font-size: 11px; font-weight: 500; color: var(--soft); font-variant-numeric: tabular-nums; }
.min { width: 60px; padding: 3px 4px; text-align: right; font-variant-numeric: tabular-nums; }
.roll { width: 40px; height: 3px; background: var(--line-strong); border-radius: 2px; overflow: hidden; }
.roll span { display: block; height: 100%; background: var(--soft); }
.others { margin-top: 12px; }
.mrow { padding: 2px 0; font-size: 12px; }
.hint { margin-top: 8px; }

.toolbar { display: flex; align-items: center; gap: 12px; margin: 4px 0; }
.toolbar button.stale { box-shadow: var(--ring); }
.listings { width: 100%; border-collapse: collapse; font-variant-numeric: tabular-nums; }
.listings th { text-align: left; font-size: 12px; color: var(--quiet); font-weight: 400; padding: 4px 0; border-bottom: 1px solid var(--line-strong); }
.listings td { padding: 3px 0; border-bottom: 1px solid var(--line); }
.listings th:not(:first-child), .listings td:not(:first-child) { text-align: right; color: var(--quiet); }
.cur-icon { width: 18px; height: 18px; vertical-align: -4px; margin-right: 6px; }

.tiles { display: grid; grid-template-columns: 1fr 1fr; margin: 0 -16px; border-block: 1px solid var(--line); }
.tiles button { display: grid; gap: 2px; padding: 8px 16px; text-align: left; border: none; border-radius: 0; border-bottom: 2px solid transparent; background: var(--bg); }
.tiles button + button { border-left: 1px solid var(--line); }
.tiles button.on { background: transparent; border-bottom-color: var(--accent); }
.tiles span { font-size: 12px; line-height: 16px; color: var(--quiet); }
.tiles strong { font-size: 18px; line-height: 24px; font-weight: 500; color: var(--soft); font-variant-numeric: tabular-nums; }
.tiles .accent { color: var(--accent); }
.tiles .upgrade { color: var(--good); }
.tiles .worse { color: var(--bad); }
.tiles .quiet { font-size: 13px; color: var(--quiet); }
.dockbar { padding: 8px 16px; background: var(--side); border-top: 1px solid var(--line-strong); }
.gcheck, .fit { padding: 12px 0; }
.fit + .gcheck { border-top: 1px solid var(--line); }
.gc-lines { list-style: none; margin: 8px 0 4px; padding: 0; font-size: 12px; }
.gc-lines li { display: grid; grid-template-columns: 16px minmax(0, 1fr); gap: 4px; padding: 2px 0; line-height: 16px; }
.gc-lines li.hit .gc-mark { color: var(--good); }
.gc-lines li.miss { color: var(--quiet); }
.fit button { width: 100%; margin-top: 8px; }
.fit-head { display: flex; align-items: baseline; gap: 8px; margin: 4px 0; }
.verdict { font-weight: 500; font-size: 16px; line-height: 24px; }
.verdict.mini { font-size: 12px; line-height: 16px; padding: 0; }
.verdict.upgrade { color: var(--good); }
.verdict.trade { color: var(--accent); }
.verdict.same { color: var(--soft); }
.verdict.worse { color: var(--bad); }
.warn-line { margin: 4px 0; }
.fit-mods { margin: 8px 0 4px; }
.fit-mod { display: grid; grid-template-columns: 52px minmax(0, 1fr); gap: 8px; align-items: baseline; padding: 2px 0; }
.chip { font-size: 12px; color: var(--quiet); }
.chip.need { color: var(--good); }
.chip.useful { color: var(--soft); }
.cmp-slot { padding: 4px 0; border-top: 1px solid var(--line); }
.up { color: var(--good); }
.down { color: var(--bad); }
.fit-result { margin: 8px 0; }
.mapmods { padding-top: 8px; }
.mapmods .bad { color: var(--bad); font-weight: 500; }
.ok { color: var(--good); }
</style>
