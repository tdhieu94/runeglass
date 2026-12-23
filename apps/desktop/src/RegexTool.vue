<script setup lang="ts">
// Tạo chuỗi tìm kiếm cho ô Search của stash và vendor. Người chơi tự copy rồi dán vào game.
import { computed, ref } from "vue";
import { invoke } from "@tauri-apps/api/core";
import presets from "./data/poe2_regex.json";
import { t } from "./i18n";
import { VENDOR, type RegexPreset } from "./regexVendor";
import type { Game } from "./types";

const props = defineProps<{ danger: Record<Game, string[]> }>();

type Kind = "map" | "tablet" | "relic" | "vendor2" | "vendor1";
const KINDS: Kind[] = ["map", "tablet", "relic", "vendor2", "vendor1"];
const kind = ref<Kind>("map");
const map = ref({ avoid: "", want: "", min_quantity: null as number | null, min_rarity: null as number | null, min_pack_size: null as number | null });
/** Các mục đã chọn của từng loại, theo cụm tìm. */
const picked = ref<Record<string, string[]>>({ tablet: [], relic: [], vendor2: [], vendor1: [] });
const all = ref(false);
const query = ref("");
const text = ref("");
const copied = ref(false);
const failed = ref("");

const LISTS: Record<Exclude<Kind, "map">, RegexPreset[]> = {
  tablet: (presets as { tablet: RegexPreset[] }).tablet,
  relic: (presets as { relic: RegexPreset[] }).relic,
  vendor2: VENDOR.poe2,
  vendor1: VENDOR.poe1,
};
const list = computed(() => {
  if (kind.value === "map") return [];
  const q = query.value.trim().toLowerCase();
  const on = picked.value[kind.value];
  // Mục đã chọn luôn hiện, để không quên khi đang lọc.
  return LISTS[kind.value].filter((p) => !q || on.includes(p.find) || p.text.toLowerCase().includes(q));
});

const lines = (s: string) => s.split("\n").map((l) => l.trim()).filter(Boolean);
const num = (n: number | null | "") => (typeof n === "number" && n > 0 ? Math.floor(n) : null);

async function build() {
  const m = map.value;
  const spec =
    kind.value === "map"
      ? { avoid: lines(m.avoid), want: lines(m.want), min_quantity: num(m.min_quantity), min_rarity: num(m.min_rarity), min_pack_size: num(m.min_pack_size) }
      : { want_raw: picked.value[kind.value], all: all.value };
  try {
    text.value = await invoke<string>("build_stash_regex", { spec });
    failed.value = "";
  } catch (e) {
    failed.value = String(e);
  }
}
function pickKind(k: Kind) {
  kind.value = k;
  query.value = "";
  build();
}
function toggle(p: RegexPreset) {
  const on = picked.value[kind.value];
  picked.value[kind.value] = on.includes(p.find) ? on.filter((x) => x !== p.find) : [...on, p.find];
  build();
}
function clear() {
  picked.value[kind.value] = [];
  build();
}
function fromDanger(g: Game) {
  map.value.avoid = props.danger[g].join("\n");
  build();
}
async function copy() {
  try {
    await navigator.clipboard.writeText(text.value);
    copied.value = true;
    setTimeout(() => (copied.value = false), 1200);
  } catch (e) {
    failed.value = String(e);
  }
}
/** Ô tìm kiếm PoE1 chỉ nhận 50 ký tự; tab map dùng chung cho cả hai game nên vẫn nhắc. */
const tooLong = computed(() => text.value.length > 50 && (kind.value === "map" || kind.value === "vendor1"));
</script>

<template>
  <section class="card wide">
    <div class="row">
      <h3>{{ t.regex }}</h3>
      <span class="seg">
        <button v-for="k in KINDS" :key="k" :class="{ on: kind === k }" @click="pickKind(k)">{{ t.regexKind[k] }}</button>
      </span>
    </div>
    <p class="quiet small">{{ t.regexHint }}</p>
    <template v-if="kind === 'map'">
      <div class="two">
        <label>
          {{ t.regexAvoid }}
          <textarea v-model="map.avoid" rows="4" @input="build" />
          <span class="tabs">
            <button v-for="g in (['poe2', 'poe1'] as Game[])" :key="g" class="small" @click="fromDanger(g)">{{ t.regexFromDanger(g === "poe2" ? "PoE2" : "PoE1") }}</button>
          </span>
        </label>
        <label>
          {{ t.regexWant }}
          <textarea v-model="map.want" rows="4" @input="build" />
        </label>
      </div>
      <div class="nums">
        <label>{{ t.regexMinQty }} <input v-model.number="map.min_quantity" type="number" min="0" @input="build" /></label>
        <label>{{ t.regexMinRarity }} <input v-model.number="map.min_rarity" type="number" min="0" @input="build" /></label>
        <label>{{ t.regexMinPack }} <input v-model.number="map.min_pack_size" type="number" min="0" @input="build" /></label>
      </div>
    </template>
    <template v-else>
      <div class="bar">
        <input v-model="query" type="text" :placeholder="t.regexFilter" :aria-label="t.regexFilter" />
        <label class="check"><input v-model="all" type="checkbox" @change="build" /> {{ t.regexAll }}</label>
        <button class="small" :disabled="!picked[kind].length" @click="clear">{{ t.regexClear(picked[kind].length) }}</button>
      </div>
      <div class="mods">
        <label v-for="p in list" :key="p.find" :class="{ on: picked[kind].includes(p.find) }">
          <input type="checkbox" :checked="picked[kind].includes(p.find)" @change="toggle(p)" />
          <span>{{ p.text }}<span v-if="p.loose" class="quiet" :title="t.regexLoose"> *</span></span>
        </label>
        <p v-if="!list.length" class="quiet small">{{ t.regexNoMatch }}</p>
      </div>
    </template>
    <p v-if="failed" class="error small">{{ failed }}</p>
    <p v-if="!text" class="quiet">{{ kind === "map" ? t.regexEmpty : t.regexPick }}</p>
    <template v-else>
      <div class="pathrow">
        <input :value="text" readonly class="mono" />
        <button class="primary" @click="copy">{{ copied ? t.copied : t.copy }}</button>
      </div>
      <p :class="['small', tooLong ? 'error' : 'quiet']">
        {{ t.regexLen(text.length) }}<template v-if="tooLong"> · {{ t.regexTooLong }}</template>
      </p>
    </template>
  </section>
</template>

<style scoped>
.row { display: flex; justify-content: space-between; align-items: center; gap: 10px; flex-wrap: wrap; }
.seg { display: inline-flex; flex-wrap: wrap; border: 1px solid var(--line-strong); border-radius: var(--r); padding: 2px; background: #121822; }
.seg button { border: none; background: transparent; padding: 4px 12px; border-radius: 6px; color: var(--quiet); }
.seg button.on { background: var(--accent-soft); color: var(--accent); }
.two { display: grid; grid-template-columns: 1fr 1fr; gap: 14px; margin-bottom: 10px; }
.tabs { display: flex; gap: 12px; flex-wrap: wrap; margin: 8px 0; }
.nums { display: flex; gap: 14px; flex-wrap: wrap; align-items: flex-end; margin: 8px 0; }
.nums input { width: 90px; }
.bar { display: flex; gap: 14px; align-items: center; flex-wrap: wrap; margin-bottom: 8px; }
.bar input[type="text"] { flex: 1; min-width: 180px; }
.check { display: flex; align-items: center; gap: 6px; }
.mods { display: grid; grid-template-columns: 1fr 1fr; gap: 0 14px; max-height: 300px; overflow-y: auto; margin-bottom: 10px; border-block: 1px solid var(--line); padding: 6px 0; }
.mods label { display: flex; gap: 8px; align-items: flex-start; padding: 3px 4px; font-size: 13px; color: var(--ink); cursor: pointer; }
.mods label.on { color: var(--accent); }
.mods input { width: auto; margin-top: 3px; }
.pathrow { display: flex; gap: 6px; }
.pathrow input { flex: 1; }
.mono { font-family: "Cascadia Mono", Consolas, monospace; }
@media (max-width: 860px) { .two, .mods { grid-template-columns: 1fr; } }
</style>
