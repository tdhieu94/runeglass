<script setup lang="ts">
import Hint from "./Hint.vue";
// Danh sách món rare cần tìm: dòng cần có, món đó giúp gì, giá trên trade và thứ tự nên mua.
// Dùng ở build đề xuất (tab Tạo build) và cố vấn (tab Build).
// `simple`: chỉ các thẻ, không xếp thứ tự mua; dùng cho unique (đổi món trên) và flask, charm (mức tăng khác thang).
import { computed, ref, watch } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { openUrl } from "@tauri-apps/plugin-opener";
import { gearSlot } from "./buildAim";
import { t } from "./i18n";
import ResultDelta from "./ResultDelta.vue";
import WhyNote from "./WhyNote.vue";
import type { GearPiece, GearPlan, GearPrice, GearTrade, Tested } from "./types";

const props = defineProps<{ gear: GearPiece[]; level: number; storeKey: string | null; notes?: Record<string, string>; tested?: Tested[]; simple?: boolean }>();
const slotOf = (s: string) => gearSlot(s, props.gear.find((g) => g.slot === s)?.place);
const fmtN = (n: number) => Math.round(n).toLocaleString();

// Giá và thứ tự nên mua. Chỉ gọi trang trade khi người dùng bấm.
const gearPrices = ref<Record<string, GearPrice>>({});
const gearErrors = ref<Record<string, string>>({});
const gearOwned = ref<string[]>([]);
const gearBusy = ref<string | null>(null);
const gearStep = ref<{ n: number; all: number } | null>(null);
const gearStop = ref(false);
const gearBudget = ref(1);
const gearUnit = ref<"primary" | "secondary">("primary");
const gearPlan = ref<GearPlan | null>(null);
const labGear = computed(() => props.gear);
const ownedKey = computed(() => (props.storeKey ? `lab-owned:${props.storeKey}` : null));
watch(() => props.gear, () => {
  gearPrices.value = {};
  gearErrors.value = {};
  gearTrades.value = {};
  gearStop.value = true;
});
watch(ownedKey, (k) => (gearOwned.value = k ? JSON.parse(localStorage.getItem(k) ?? "[]") : []), { immediate: true });
function saveOwned() {
  if (ownedKey.value) localStorage.setItem(ownedKey.value, JSON.stringify(gearOwned.value));
}
const gearRate = computed(() => Object.values(gearPrices.value)[0] ?? null);
function gearMoney(v: number) {
  const r = gearRate.value;
  if (r?.secondary && r.rate && v < 1) return `${fmtN(Math.round(v * r.rate))} ${r.secondary}`;
  return `${Number(v.toFixed(v < 10 ? 1 : 0))} ${r?.primary ?? "divine"}`;
}
const gainText = (v: number) => `${v < 0 ? "" : "+"}${(v * 100).toFixed(0)}%`;
function gearWhy(g: GearPiece) {
  const out: string[] = [];
  // Cố vấn gửi đủ ba kết quả trước và sau, hiện bằng `ResultDelta`.
  if (!g.results && Math.abs(g.dps_gain) >= 0.01) out.push(t.gpDps(gainText(g.dps_gain)));
  if (!g.results && Math.abs(g.hit_gain) >= 0.01) out.push(t.gpHit(gainText(g.hit_gain)));
  // Phần điểm không đến từ DPS và chịu đòn là phần bù chỗ thiếu.
  if (g.gain - 0.6 * Math.log(1 + Math.max(0, g.dps_gain)) - 0.4 * Math.log(1 + Math.max(0, g.hit_gain)) > 0.15) out.push(t.gpNeeds);
  return out.join(", ");
}
async function priceGear(g: GearPiece) {
  const list = props.gear;
  if (gearBusy.value) return;
  gearBusy.value = g.slot;
  delete gearErrors.value[g.slot];
  try {
    const p = await invoke<GearPrice>("gear_price", { want: g, level: props.level });
    if (props.gear === list) gearPrices.value[g.slot] = p;
  } catch (e) {
    if (props.gear === list) gearErrors.value[g.slot] = String(e);
  } finally {
    gearBusy.value = null;
  }
}
// Mở trang trade với đúng từng dòng của thẻ. Bấm lại thì dùng link cũ, không tìm thêm.
const gearTrades = ref<Record<string, GearTrade>>({});
async function openGear(g: GearPiece) {
  const list = props.gear;
  if (gearBusy.value) return;
  gearBusy.value = g.slot;
  delete gearErrors.value[g.slot];
  try {
    const r = gearTrades.value[g.slot] ?? (await invoke<GearTrade>("gear_trade", { want: g, level: props.level }));
    if (props.gear !== list) return;
    gearTrades.value[g.slot] = r;
    await openUrl(r.url);
  } catch (e) {
    if (props.gear === list) gearErrors.value[g.slot] = String(e);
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
</script>

<template>
  <div v-if="!simple" class="tabs">
    <label>{{ t.gpBudget }} <input v-model.number="gearBudget" type="number" min="0" step="any" class="budget" /></label>
    <select v-model="gearUnit" :aria-label="t.gpBudget">
      <option value="primary">{{ gearRate?.primary ?? "divine" }}</option>
      <option v-if="!gearRate || gearRate.secondary" value="secondary">{{ gearRate?.secondary ?? "exalted" }}</option>
    </select>
    <button v-if="gearStep" @click="gearStop = true">{{ t.gpStop }}</button>
    <button v-else class="primary" :disabled="!!gearBusy" @click="priceAllGear">{{ t.gpAll }}</button>
    <Hint :text="t.gpHint" />
  </div>
  <p v-if="gearStep" class="quiet small">{{ t.gpProgress(gearStep.n, gearStep.all) }}</p>
  <div v-if="gearPlan && !simple" class="gear-plan">
    <strong>{{ t.gpPlan }}</strong>
    <ol v-if="gearPlan.buy.length">
      <li v-for="s in gearPlan.buy" :key="s">{{ slotOf(s) }} <span class="accent">{{ gearMoney(gearPrices[s]?.price ?? 0) }}</span></li>
    </ol>
    <p class="small">{{ gearPlan.buy.length ? t.gpPlanSum(gearMoney(gearPlan.total), gearMoney(gearPlan.left)) : t.gpPlanNone }}</p>
    <p v-if="gearPlan.later.length" class="quiet small">{{ t.gpLater }}: {{ gearPlan.later.map((s) => `${slotOf(s)} (${gearMoney(gearPrices[s]?.price ?? 0)})`).join(", ") }}</p>
    <p v-if="gearUnpriced && !gearStep" class="quiet small">{{ t.gpUnpriced(gearUnpriced) }}</p>
  </div>
  <div v-for="g in gear" :key="g.slot" :class="['gear-row', { owned: gearOwned.includes(g.slot) }]">
    <div>
      <span class="quiet small">{{ gearSlot(g.slot, g.place) }}</span>
      <div v-if="g.name" class="base rarity-unique">{{ g.name }}</div>
      <div :class="g.name ? 'quiet small' : 'base'">{{ g.base }}</div>
      <div v-if="g.replaces" class="quiet small">{{ t.adReplaces(g.replaces) }}</div>
      <label v-if="!simple" class="check small"><input v-model="gearOwned" type="checkbox" :value="g.slot" @change="saveOwned" /> {{ t.gpOwned }}</label>
    </div>
    <div class="small">
      <div v-for="l in g.implicit" :key="l" class="quiet">{{ l }}</div>
      <div v-for="m in g.mods" :key="m">{{ m.replaceAll("\n", " · ") }}</div>
      <p v-if="notes?.[g.slot]" class="quiet">{{ notes[g.slot] }}</p>
      <p v-if="(!simple || g.name) && gearWhy(g)" class="quiet">{{ t.gpNow }}: {{ gearWhy(g) }}</p>
      <ResultDelta v-if="g.results" :a="g.results.before" :b="g.results.after" />
      <WhyNote :reason="g.reason" :tested="tested" />
      <p v-if="gearTrades[g.slot]?.lines" class="quiet">{{ t.gpOpened(gearTrades[g.slot].need, gearTrades[g.slot].lines, gearTrades[g.slot].total) }}</p>
      <p v-if="gearErrors[g.slot]" class="error">{{ gearErrors[g.slot] }}</p>
    </div>
    <div class="buy">
      <template v-if="gearPrices[g.slot]">
        <span v-if="gearPrices[g.slot].price != null" class="accent">{{ t.gpPrice(gearMoney(gearPrices[g.slot].price!), gearPrices[g.slot].total) }}</span>
        <span v-else class="small">{{ gearPrices[g.slot].total ? t.gpNoRate : t.gpNone }}</span>
        <span v-if="gearPrices[g.slot].loose && gearPrices[g.slot].total" class="quiet small">{{ t.gpLoose }}</span>
      </template>
      <span v-if="g.kind" class="acts">
        <button :disabled="!!gearBusy" @click="priceGear(g)">{{ gearBusy === g.slot ? t.gpBusy : gearPrices[g.slot] ? t.gpAgain : t.gpOne }}</button>
        <button :disabled="!!gearBusy" :title="t.gpOpenHint" @click="openGear(g)">{{ t.gpOpen }}</button>
      </span>
    </div>
  </div>
</template>

<style scoped>
.budget { width: 88px; }
.gear-plan { margin: 12px 0; padding: 12px 16px; border-radius: var(--r); background: var(--panel); }
.gear-plan strong { font-weight: 500; }
.gear-plan ol { margin: 8px 0; padding-left: 20px; }
.gear-row { display: grid; grid-template-columns: 200px minmax(0, 1fr) 190px; gap: 8px 24px; padding: 14px 0; border-top: 1px solid var(--line); }
.gear-row.owned > div:not(:first-child), .gear-row.owned .base { opacity: 0.5; }
.gear-row p { margin: 4px 0 0; }
.base { font-family: var(--item-font); font-size: 18px; line-height: 22px; font-weight: 500; color: var(--rare); }
.base.rarity-unique { color: var(--unique); }
.buy { display: grid; gap: 4px; align-content: start; justify-items: end; text-align: right; font-size: 13px; }
.acts { display: flex; flex-wrap: wrap; justify-content: flex-end; gap: 8px; }
@media (max-width: 1100px) {
  .gear-row { grid-template-columns: 150px minmax(0, 1fr); }
  .buy { grid-column: 2; justify-items: start; text-align: left; }
}
</style>
