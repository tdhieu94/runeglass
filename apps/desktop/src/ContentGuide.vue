<script setup lang="ts">
// Trang Kiếm tiền (PoE2): từng content chơi thế nào, vốn bao nhiêu, bán được gì. Dùng ở cửa sổ chính và,
// với `compact`, ở overlay trung tâm (danh sách rồi mới tới chi tiết).
import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { openUrl } from "@tauri-apps/plugin-opener";
import { computed, onMounted, onUnmounted, ref } from "vue";
import Icon from "./Icon.vue";
import { iconFor, loadIcons } from "./icons";
import { lang, t } from "./i18n";
import { fmtDiv } from "./money";
import NodePath from "./NodePath.vue";
import type { ContentItem, ContentLink, ContentSetup, ContentView, LocalText } from "./types";

const props = defineProps<{ compact?: boolean }>();
const REFRESH_MS = 10 * 60 * 1000;
const view = ref<ContentView | null>(null);
const error = ref("");
/** "start", "atlas", "bosses", "selling" hoặc id content; null = danh sách (chỉ ở overlay). */
const sel = ref<string | null>(props.compact ? null : "start");
/** Phần đang xem của một content; giữ nguyên khi sang content khác. */
const part = ref<"play" | "setup">("play");
const box = ref<HTMLElement | null>(null);

const tr = (x: LocalText) => x[lang.value];
const guide = computed(() => view.value?.guide ?? null);
const content = computed(() => guide.value?.contents.find((c) => c.id === sel.value) ?? null);
const pages = computed(() => [
  { id: "start", label: t.cgStart },
  { id: "atlas", label: t.cgAtlas },
  { id: "bosses", label: t.cgBosses },
  { id: "selling", label: t.cgSelling },
]);
const title = computed(() => (content.value ? tr(content.value.name) : pages.value.find((p) => p.id === sel.value)?.label));
const nameOf = (id: string) => tr(guide.value!.contents.find((c) => c.id === id)!.name);
const day = (iso: string) => iso.split("-").reverse().join("/");

/** Giá đang có, không có thì giá ghi lại trong tài liệu. */
const priceOf = (i: ContentItem) => view.value?.prices[i.name]?.value ?? i.seen ?? null;
const money = (div: number) => fmtDiv(div, view.value?.rates);
function noteOf(i: ContentItem): string {
  const live = view.value?.prices[i.name];
  if (live) return live.thin ? t.cgThin : "";
  return i.seen !== undefined ? t.cgSeen(day(guide.value!.checked)) : "";
}
/** Tổng tiền cho một lượt; null khi thiếu giá của một món. */
function total(items: ContentItem[]): number | null {
  let sum = 0;
  for (const i of items.filter((x) => !x.optional)) {
    const p = priceOf(i);
    if (p === null) return null;
    sum += (p * (i.qty ?? 1)) / (i.uses ?? 1);
  }
  return sum;
}
/** Món bán đại diện ở danh sách: món đầu tiên không phải giải hiếm. */
function headline(items: ContentItem[]) {
  const i = items.find((x) => !x.rare && priceOf(x) !== null);
  return i ? `${i.name} · ${money(priceOf(i)!)}` : "";
}
/** Phần chuẩn bị gom theo loại: Atlas, Master, Tablet, Waystone, nhân vật. */
const setup = computed(() => {
  const groups: { kind: ContentSetup["kind"]; rows: ContentSetup[] }[] = [];
  for (const s of content.value?.setup ?? []) {
    const last = groups[groups.length - 1];
    if (last?.kind === s.kind) last.rows.push(s);
    else groups.push({ kind: s.kind, rows: [s] });
  }
  return groups;
});
const names = (l: ContentLink[]) => l.map((x) => x.name).join(", ");
const basisOf = (s: ContentSetup) => (s.basis === "guide" ? `${t.cgBasis.guide} ${names(s.sources)}` : t.cgBasis[s.basis]);
const needed = computed(() => content.value?.cost.filter((i) => !i.optional) ?? []);
const hourly = computed(() =>
  [...(guide.value?.contents ?? []), ...(guide.value?.bosses ?? [])].flatMap((c) => c.hourly).sort((a, b) => b.div - a.div),
);

function pick(id: string | null) {
  sel.value = id;
  box.value?.scrollIntoView({ block: "start" });
}
async function load() {
  loadIcons("poe2");
  try {
    view.value = await invoke<ContentView>("content_view");
    error.value = "";
  } catch (e) {
    error.value = String(e);
  }
}
const loadIfVisible = () => document.visibilityState === "visible" && load();
let timer: number | undefined;
const unlisten: UnlistenFn[] = [];
onMounted(async () => {
  load();
  timer = window.setInterval(loadIfVisible, REFRESH_MS);
  document.addEventListener("visibilitychange", loadIfVisible);
  // Đổi league thì giá khác.
  unlisten.push(await listen("settings-changed", load));
});
onUnmounted(() => {
  window.clearInterval(timer);
  document.removeEventListener("visibilitychange", loadIfVisible);
  unlisten.forEach((u) => u());
});
</script>

<template>
  <div ref="box" :class="['guide', { compact }]">
    <p v-if="error" class="error small">{{ error }}</p>
    <template v-if="view && guide">
      <nav v-if="!compact || sel === null" class="list" :aria-label="t.cg">
        <button v-for="p in pages" :key="p.id" :class="{ on: sel === p.id }" :aria-current="sel === p.id ? 'true' : undefined" @click="pick(p.id)">{{ p.label }}</button>
        <span class="quiet small head">{{ t.cgOrder }}</span>
        <button v-for="c in guide.contents" :key="c.id" :class="{ on: sel === c.id }" :aria-current="sel === c.id ? 'true' : undefined" @click="pick(c.id)">
          <span class="top"><span>{{ tr(c.name) }}</span><span :class="['lvl', c.level]">{{ t.cgLevels[c.level] }}</span></span>
          <span v-if="headline(c.sells)" class="quiet small">{{ headline(c.sells) }}</span>
        </button>
      </nav>

      <article v-if="sel !== null">
        <button v-if="compact" class="small back" @click="pick(null)">← {{ t.cgBack }}</button>
        <h3>{{ title }}<span v-if="content" :class="['lvl', content.level]">{{ t.cgLevels[content.level] }}</span></h3>

        <div v-if="content" class="parts" role="group" :aria-label="title">
          <button :class="{ on: part === 'play' }" :aria-pressed="part === 'play'" @click="part = 'play'">{{ t.cgPlay }}</button>
          <button :class="{ on: part === 'setup' }" :aria-pressed="part === 'setup'" @click="part = 'setup'">{{ t.cgSetup }}</button>
        </div>

        <template v-if="content && part === 'setup'">
          <template v-for="g in setup" :key="g.kind">
            <h4>{{ t.cgKinds[g.kind] }}</h4>
            <div v-for="(s, i) in g.rows" :key="i" class="setup">
              <p>{{ tr(s.text) }}</p>
              <NodePath v-if="s.nodes.length" :path="s.nodes" :nodes="guide.atlas.nodes" />
              <p v-if="basisOf(s)" :class="['small', s.basis === 'guess' ? 'accent' : 'quiet']">
                {{ basisOf(s) }}
                <template v-if="!compact"><button v-for="l in s.sources" :key="l.url" class="link" :title="l.name" :aria-label="l.name" @click="openUrl(l.url)"><Icon name="external" /></button></template>
              </p>
            </div>
          </template>
          <button class="small" @click="pick('atlas')">{{ t.cgAtlas }} <Icon name="next" /></button>
        </template>

        <template v-else-if="content">
          <h4>{{ t.cgEnter }}</h4>
          <p>{{ tr(content.start) }}</p>
          <h4>{{ t.cgPlay }}</h4>
          <ol><li v-for="(s, i) in content.steps" :key="i">{{ tr(s) }}</li></ol>
          <h4>{{ t.cgCost }}</h4>
          <p v-if="!needed.length">{{ content.costNote ? tr(content.costNote) : t.cgCostNone }}</p>
          <p v-else>
            <strong class="accent">{{ total(needed) === null ? t.cgNoPrice : t.cgPerRun(money(total(needed)!)) }}</strong>
            <span v-if="total(needed) !== null" class="quiet small note">{{ t.cgCostNote }}</span>
          </p>
          <div v-for="i in content.cost" :key="i.name" class="item">
            <span><img v-if="iconFor('poe2', { name: i.name })" :src="iconFor('poe2', { name: i.name })" alt="" />{{ i.name }}
              <span class="quiet small">{{ [i.optional ? t.cgOptional : "", i.uses ? t.cgUses(i.uses) : "", noteOf(i)].filter(Boolean).join(" · ") }}</span></span>
            <strong>{{ priceOf(i) === null ? "–" : money(priceOf(i)!) }}</strong>
          </div>
          <h4>{{ t.cgSells }}</h4>
          <p v-if="!content.sells.length">{{ t.cgSellsNone }}</p>
          <div v-for="i in content.sells" :key="i.name" class="item">
            <span><img v-if="iconFor('poe2', { name: i.name })" :src="iconFor('poe2', { name: i.name })" alt="" />{{ i.name }}
              <span class="quiet small">{{ [i.rare ? t.cgRare : "", noteOf(i)].filter(Boolean).join(" · ") }}</span></span>
            <strong>{{ priceOf(i) === null ? "–" : money(priceOf(i)!) }}</strong>
          </div>
          <template v-if="content.tip"><h4>{{ t.cgTip }}</h4><p>{{ tr(content.tip) }}</p></template>
          <template v-if="content.risk"><h4>{{ t.cgRisk }}</h4><p>{{ tr(content.risk) }}</p></template>
          <template v-if="content.hourly.length">
            <h4>{{ t.cgHourly }}</h4>
            <div v-for="h in content.hourly" :key="h.way.en" class="item"><span>{{ tr(h.way) }} <span class="quiet small">{{ t.cgHourlyCost(h.cost) }}</span></span><strong>{{ t.cgPerHour(h.div) }}</strong></div>
            <p class="quiet small">{{ t.cgHourlyNote(guide.hourlyFrom.name, day(guide.hourlyFrom.date)) }}</p>
          </template>
          <button v-if="content.url && !compact" class="small" @click="openUrl(content.url)">{{ t.cgMore }} <Icon name="external" /></button>
        </template>

        <template v-else-if="sel === 'start'">
          <ol class="route">
            <li v-for="s in guide.route" :key="s.title.en">
              <strong>{{ tr(s.title) }}</strong>
              <p>{{ tr(s.text) }}</p>
              <span class="chips"><button v-for="id in s.contents" :key="id" class="small" @click="pick(id)">{{ nameOf(id) }}</button></span>
            </li>
          </ol>
          <h4>{{ t.cgBasics }}</h4>
          <ul class="plain"><li v-for="b in guide.basics" :key="b.en">{{ tr(b) }}</li></ul>
          <h4>{{ t.cgHourly }}</h4>
          <p class="quiet small">{{ t.cgHourlyNote(guide.hourlyFrom.name, day(guide.hourlyFrom.date)) }}</p>
          <div v-for="h in hourly" :key="h.way.en" class="item"><span>{{ tr(h.way) }} <span class="quiet small">{{ t.cgHourlyCost(h.cost) }}</span></span><strong :class="{ down: h.div < 0 }">{{ t.cgPerHour(h.div) }}</strong></div>
        </template>

        <template v-else-if="sel === 'atlas'">
          <h4>{{ t.cgKinds.atlas }}</h4>
          <ul class="plain"><li v-for="b in guide.atlas.tree" :key="b.en">{{ tr(b) }}</li></ul>
          <h4>{{ t.cgPath }}</h4>
          <p class="quiet small">{{ t.cgPathNote }}</p>
          <NodePath :path="guide.atlas.path" :nodes="guide.atlas.nodes" />
          <h4>{{ t.cgLeagues }}</h4>
          <div v-for="l in guide.atlas.leagues" :key="l.name.en" class="item"><span>{{ tr(l.name) }}</span><span class="quiet">{{ tr(l.where) }}</span></div>
          <h4>{{ t.cgKinds.master }}</h4>
          <ul class="plain"><li v-for="b in guide.atlas.masterRules" :key="b.en">{{ tr(b) }}</li></ul>
          <section v-for="m in guide.atlas.masters" :key="m.name" class="boss">
            <strong>{{ m.name }}</strong>
            <p><span class="quiet">{{ t.cgGood }}</span> {{ tr(m.good) }}</p>
            <p><span class="quiet">{{ t.cgUnlock }}</span> {{ tr(m.unlock) }}</p>
            <p><span class="quiet">{{ t.cgQuests }}</span> {{ tr(m.steps) }}</p>
            <ul class="plain"><li v-for="o in m.options" :key="o.name"><strong>{{ o.name }}</strong>: {{ tr(o.effect) }}</li></ul>
          </section>
          <h4>{{ t.cgKinds.tablet }}</h4>
          <ul class="plain"><li v-for="b in guide.atlas.tabletRules" :key="b.en">{{ tr(b) }}</li></ul>
          <h4>{{ t.cgLines }}</h4>
          <div v-for="l in guide.atlas.tabletLines" :key="l.line" class="item"><span>{{ l.line }}</span><span class="quiet">{{ tr(l.want) }}</span></div>
          <h4>{{ t.cgUniqueTablets }}</h4>
          <div v-for="u in guide.atlas.uniqueTablets" :key="u.name" class="item">
            <span>{{ u.name }} <span class="quiet small">{{ tr(u.effect) }}</span></span>
            <strong v-if="view.prices[u.name]">{{ money(view.prices[u.name].value) }}</strong>
          </div>
          <h4>{{ t.cgKinds.waystone }}</h4>
          <ul class="plain"><li v-for="b in guide.atlas.waystone" :key="b.en">{{ tr(b) }}</li></ul>
          <p class="quiet small">{{ t.cgSources }} {{ names(guide.atlas.sources) }}</p>
        </template>

        <template v-else-if="sel === 'bosses'">
          <p>{{ t.cgBossIntro }}</p>
          <section v-for="b in guide.bosses" :key="b.name" class="boss">
            <div class="item">
              <strong>{{ b.name }}</strong>
              <strong>{{ b.keys.length ? (total(b.keys) === null ? "–" : money(total(b.keys)!)) : t.cgNoKey }}</strong>
            </div>
            <p v-if="b.keys.length" class="small">{{ t.cgKeys(b.keys.map((k) => (k.qty ? `${k.qty} × ${k.name}` : k.name)).join(", ")) }}</p>
            <p class="small quiet">{{ tr(b.from) }}</p>
            <p v-for="d in b.drops" :key="d.name" class="small">{{ t.cgDrops(d.name) }} <span class="accent">{{ priceOf(d) === null ? "–" : money(priceOf(d)!) }}</span> <span class="quiet">{{ [d.rare ? t.cgRare : "", noteOf(d)].filter(Boolean).join(" · ") }}</span></p>
            <p v-for="h in b.hourly" :key="h.way.en" class="small">{{ t.cgSelf }} <span :class="{ down: h.div < 0 }">{{ t.cgPerHour(h.div) }}</span></p>
          </section>
          <p class="quiet small">{{ t.cgHourlyNote(guide.hourlyFrom.name, day(guide.hourlyFrom.date)) }}</p>
        </template>

        <template v-else>
          <ul class="plain"><li v-for="b in guide.selling" :key="b.en">{{ tr(b) }}</li></ul>
          <h4>{{ t.cgMiss }}</h4>
          <div v-for="i in guide.easyToMiss" :key="i.name" class="item">
            <span><img v-if="iconFor('poe2', { name: i.name })" :src="iconFor('poe2', { name: i.name })" alt="" />{{ i.name }} <span class="quiet small">{{ [i.rare ? t.cgRare : "", noteOf(i)].filter(Boolean).join(" · ") }}</span></span>
            <strong>{{ priceOf(i) === null ? "–" : money(priceOf(i)!) }}</strong>
          </div>
        </template>
      </article>

      <footer class="quiet small">
        <p>{{ view.updated_at ? `${view.league}. ${t.ratesFrom(view.source, new Date(view.updated_at))}` : t.ratesNone }}</p>
        <p>{{ t.cgCaveat(guide.version, day(guide.checked)) }}</p>
      </footer>
    </template>
  </div>
</template>

<style scoped>
.guide { display: grid; grid-template-columns: 280px minmax(0, 1fr); gap: 0 32px; align-items: start; scroll-margin-top: 112px; }
.guide.compact { display: block; }
.list { display: grid; gap: 2px; position: sticky; top: 92px; max-height: calc(100vh / var(--zoom, 1) - 108px); overflow-y: auto; }
.compact .list { position: static; max-height: none; }
.note { margin-left: 8px; }
.list button { display: grid; width: 100%; padding: 6px 8px; border: none; background: transparent; text-align: left; }
.list button:hover:not(:disabled) { background: var(--panel-2); }
.list button.on { background: var(--hover); }
.compact .list button { border-bottom: 1px solid var(--line); border-radius: 0; padding: 6px 0; }
.head { padding: 12px 8px 4px; }
.compact .head { padding: 12px 0 4px; }
.top { display: flex; justify-content: space-between; gap: 8px; }
.lvl { flex: none; font-size: 12px; font-weight: 400; color: var(--accent); }
.lvl.easy { color: var(--good); }
.lvl.hard { color: var(--bad); }
h3 { margin: 0 0 8px; font-size: 16px; line-height: 24px; font-weight: 500; }
h3 .lvl { margin-left: 12px; }
h4 { margin: 16px 0 4px; font-size: 13px; line-height: 20px; font-weight: 500; color: var(--soft); }
p { margin: 4px 0; max-width: 76ch; }
ol, ul.plain { display: grid; gap: 6px; margin: 4px 0; padding-left: 20px; max-width: 76ch; }
ul.plain { list-style: disc; }
.route { gap: 12px; }
.chips { display: flex; flex-wrap: wrap; gap: 4px; }
.item { display: flex; justify-content: space-between; gap: 12px; max-width: 640px; padding: 4px 0; border-bottom: 1px solid var(--line); }
.item > strong { flex: none; font-weight: 500; font-variant-numeric: tabular-nums; }
.item img { width: 20px; height: 20px; margin-right: 6px; vertical-align: -5px; object-fit: contain; }
.boss { margin: 0 0 12px; }
ul + .boss { margin-top: 12px; }
.back { margin-bottom: 8px; }
.parts { display: inline-flex; margin: 4px 0; padding: 2px; border-radius: var(--r); background: var(--panel); }
.parts button { border: none; background: transparent; padding: 3px 12px; border-radius: var(--r-sm); color: var(--quiet); }
.parts button.on { background: var(--hover); color: var(--ink); }
.setup { margin-bottom: 12px; }
.link { padding: 2px 4px; border: none; background: transparent; color: var(--quiet); line-height: 16px; }
.link:hover:not(:disabled) { background: transparent; color: var(--ink); }
strong { font-weight: 500; }
.accent { color: var(--accent); }
.down, .error { color: var(--bad); }
.small { font-size: 12px; line-height: 18px; }
footer { grid-column: 1 / -1; margin-top: 16px; padding-top: 8px; border-top: 1px solid var(--line); }
@media (max-width: 760px) {
  .guide { grid-template-columns: minmax(0, 1fr); gap: 16px; }
  .list { position: static; max-height: 240px; }
}
</style>
