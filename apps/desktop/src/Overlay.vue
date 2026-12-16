<script setup lang="ts">
import { iconFor, loadIcons } from "./icons";
import { computed, onMounted, ref, watch } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { openUrl } from "@tauri-apps/plugin-opener";
import { setLang, t } from "./i18n";
import type { ParsedItem, PriceCheckEvent, PriceRef, SearchResult, Settings, StatFilter } from "./types";

const item = ref<ParsedItem | null>(null);
const filters = ref<StatFilter[]>([]);
const pinned = ref(false);
const result = ref<SearchResult | null>(null);
const loading = ref(false);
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
    .then((s) => setLang(s.language))
    .catch(() => {});
  await listen<Settings>("settings-changed", (e) => setLang(e.payload.language));
  await listen<PriceCheckEvent>("price-check", (e) => {
    item.value = e.payload.item;
    filters.value = e.payload.filters;
    pinned.value = e.payload.pinned;
    isMap.value = e.payload.is_map;
    danger.value = e.payload.danger;
    result.value = null;
    error.value = null;
    ninja.value = null;
    watched.value = false;
    loadNinja(e.payload.item);
    invoke<string[]>("watch_ids")
      .then((ids) => (watched.value = ids.includes(watchId(e.payload.item))))
      .catch(() => {});
  });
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
.mapmods .bad { color: var(--bad); font-weight: 600; }
.ok { color: var(--good); }
.watch { margin-top: 6px; font-size: 12px; padding: 2px 8px; }
</style>
