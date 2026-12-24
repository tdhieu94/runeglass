<script setup lang="ts">
import Icon from "./Icon.vue";
// Cây passive trên game: vẽ cây theo guide, chỉ điểm kế tiếp cần cộng. Chỉ hiển thị.
import { computed, onMounted, onUnmounted, ref, shallowRef } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { dragBar } from "./drag";
import { currentStage } from "./guideBook";
import { setLang, t } from "./i18n";
import PassiveTree from "./PassiveTree.vue";
import type { GuideState, Settings, TreeMap, TreePlan, TreeStep } from "./types";
import { applyZoom } from "./zoom";

/** Số điểm kế tiếp được khoanh và liệt kê. */
const SHOW = 5;

const map = shallowRef<TreeMap | null>(null);
const st = shallowRef<GuideState | null>(null);
const plan = shallowRef<TreePlan | null>(null);
const failed = ref("");
const unlisten: (() => void)[] = [];

const stage = computed(() => {
  const i = currentStage(st.value);
  return i === null ? null : (st.value?.book?.stages[i]?.title ?? null);
});
const steps = computed(() => plan.value?.next.slice(0, SHOW) ?? []);
const ascStep = computed(() => plan.value?.next_asc[0] ?? null);
const marks = computed(() => {
  const p = plan.value;
  const out: Record<number, "next" | "add" | "drop"> = {};
  if (!p) return out;
  for (const n of [...p.next, ...p.next_asc]) out[n.h] = "add";
  if (p.exact) for (const n of p.drop) out[n.h] = "drop";
  // Chỉ khoanh điểm cộng được ngay (điểm đầu mỗi cây), các điểm sau tô nhạt hơn.
  for (const n of [p.next[0], p.next_asc[0]]) if (n) out[n.h] = "next";
  return out;
});
const focus = computed(() => steps.value.map((n) => n.h));
const statLine = (n: TreeStep) => n.stats.join(" · ");

async function update(s: GuideState | null) {
  st.value = s;
  try {
    plan.value = s ? await invoke<TreePlan | null>("guide_tree", { stage: currentStage(s) }) : null;
    failed.value = "";
  } catch (e) {
    failed.value = String(e);
  }
}

onMounted(async () => {
  invoke<Settings>("get_settings")
    .then((s) => {
      setLang(s.language);
      applyZoom(s);
    })
    .catch(() => {});
  unlisten.push(
    await listen<Settings>("settings-changed", (e) => {
      setLang(e.payload.language);
      applyZoom(e.payload);
    }),
    await listen<GuideState>("guide-state", (e) => update(e.payload)),
  );
  await update(await invoke<GuideState>("guide_get").catch(() => null));
  map.value = await invoke<TreeMap>("passive_tree").catch((e) => {
    failed.value = String(e);
    return null;
  });
});
onUnmounted(() => unlisten.forEach((u) => u()));
</script>

<template>
  <div class="panel">
    <header class="grab" :title="t.dragHint" @pointerdown="dragBar">
      <div>
        <strong>{{ t.treeTitle }}</strong>
        <span v-if="stage" class="stage">{{ stage }}</span>
      </div>
      <span v-if="plan" class="quiet count">{{ t.treeDone(plan.done, plan.total) }}</span>
      <button class="x" :title="t.hubClose" @click="invoke('tree_show', { show: false })"><Icon name="close" /></button>
    </header>
    <p v-if="failed" class="error small pad">{{ failed }}</p>
    <p v-if="!plan" class="quiet pad">{{ t.treeNoGuide }}</p>
    <template v-else>
      <div class="map">
        <PassiveTree v-if="map" :map="map" :nodes="plan.taken" :attributes="{}" :ascendancy="plan.ascendancy_id" :marks="marks" :focus="focus" />
      </div>
      <div class="list">
        <p v-if="!steps.length" class="good">{{ t.treeStageDone }}</p>
        <div v-for="(n, i) in steps" :key="n.h" :class="['step', { first: i === 0 }]">
          <span class="no">{{ i + 1 }}</span>
          <div>
            <strong>{{ n.name }}</strong><Icon v-if="/notable|keystone|jewel/.test(n.kind)" name="star" class="star" />
            <div v-if="i === 0 || n.kind !== 'small'" class="quiet stats" :title="statLine(n)">{{ statLine(n) }}</div>
          </div>
        </div>
        <p v-if="ascStep" class="asc">{{ t.guideNextAsc }}: {{ ascStep.name }}</p>
        <p v-if="plan.exact && plan.drop.length" class="drop">
          {{ t.treeDrop(plan.drop.length) }}: {{ plan.drop.slice(0, 3).map((n) => n.name).join(", ") }}<template v-if="plan.drop.length > 3">…</template>
        </p>
        <p v-if="plan.unknown" class="quiet">{{ t.treeUnknown(plan.unknown) }}</p>
      </div>
      <footer class="quiet">{{ plan.exact ? t.treeExact : t.treeGuess }}</footer>
    </template>
  </div>
</template>

<style scoped>
.panel {
  margin: 6px; height: calc(100vh / var(--zoom, 1) - 12px); display: flex; flex-direction: column; overflow: hidden;
  border: 1px solid var(--line-strong); border-radius: var(--r-lg); background: rgba(20, 20, 19, 0.96); box-shadow: 0 8px 24px rgba(0, 0, 0, 0.5); font-size: 13px;
}
header { display: flex; align-items: center; gap: 12px; padding: 8px 8px 8px 12px; }
header strong { font-weight: 500; }
.stage { margin-left: 8px; font-size: 12px; }
.count + .x { margin-left: 0; }
.count { margin-left: auto; font-size: 12px; font-variant-numeric: tabular-nums; }
.x { margin-left: auto; border: none; background: transparent; color: var(--quiet); padding: 4px; line-height: 16px; }
.x:hover { color: var(--bad); }
.pad { padding: 0 14px; }
.small { font-size: 12px; }
.map { flex: 1; min-height: 0; border-block: 1px solid var(--line); }
.map :deep(.tree) { min-height: 0; }
.list { padding: 8px 12px 4px; }
.list p { margin: 4px 0; font-size: 12px; }
.step { display: flex; gap: 8px; padding: 1px 0; opacity: 0.8; }
.step strong { font-weight: 500; }
.step.first { opacity: 1; }
.step.first strong { color: #8dff9a; font-weight: 500; }
.no { width: 16px; text-align: right; color: var(--quiet); font-variant-numeric: tabular-nums; }
.step > div { min-width: 0; flex: 1; }
.stats { font-size: 12px; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
.star { width: 13px; height: 13px; margin-left: 6px; color: var(--accent); }
.good { color: var(--good); }
.asc { color: #c9a2e6; }
.drop { color: var(--bad); }
footer { padding: 4px 12px 8px; font-size: 12px; }
</style>
