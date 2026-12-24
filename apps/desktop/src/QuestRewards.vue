<script setup lang="ts">
// Thưởng quest theo act cạnh cây passive: đã nhận gì, chọn gì, còn thiếu gì.
import { computed, ref } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { lang, t } from "./i18n";
import { rewardView, type RewardRow } from "./questRewards";
import type { GuideState } from "./types";

const props = defineProps<{ nodes: number[]; variants: Record<string, number>; ascPoints: number; guide: GuideState | null }>();

const all = ref(false);
const error = ref("");
const busy = ref(false);
const view = computed(() => rewardView(props.nodes, props.variants, props.ascPoints, props.guide));
// "Cần chú ý": có lựa chọn, còn thiếu, hoặc mã PoB và tracking lệch nhau.
const notable = (r: RewardRow) => ["missing", "stale", "check"].includes(r.state) || (!!r.node?.options && !!r.quest);
const acts = computed(() =>
  view.value.acts.map((a) => ({ ...a, rows: all.value ? a.rows : a.rows.filter(notable) })).filter((a) => a.rows.length),
);
const tag = (r: RewardRow) =>
  ({ have: "", done: t.chQDone, missing: t.chQMiss, later: t.chQLater, stale: t.chQStale, check: t.chQCheck })[r.state];

async function sync() {
  busy.value = true;
  error.value = "";
  try {
    for (const id of view.value.sync) await invoke("guide_quest_set", { id, done: true });
  } catch (e) {
    error.value = String(e);
  } finally {
    busy.value = false;
  }
}
</script>

<template>
  <details class="rewards" open>
    <summary>
      {{ t.chQuest }}
      <span :class="['count', { bad: view.missing }]">{{ view.missing ? t.chQMissing(view.missing) : t.chQFull }}</span>
    </summary>
    <div class="seg" role="group" :aria-label="t.chQuest">
      <button :class="{ on: !all }" :aria-pressed="!all" @click="all = false">{{ t.chQPick }}</button>
      <button :class="{ on: all }" :aria-pressed="all" @click="all = true">{{ t.chQAll }}</button>
    </div>
    <div v-for="a in acts" :key="a.act" class="act">
      <strong>{{ a.act ? `Act ${a.act}` : t.chQEndgame }}</strong>
      <div v-for="r in a.rows" :key="r.key" :class="['row', r.state]">
        <span class="place">{{ [r.place, r.node?.name ?? r.quest?.name].filter(Boolean).join(" - ") }}</span>
        <template v-if="r.picked">
          <span v-if="r.picked.name !== r.node?.name">{{ r.picked.name }}</span>
          <span v-for="s in r.picked.stats" :key="s" class="stat">{{ s }}</span>
        </template>
        <template v-else>
          <span class="line">
            <span v-if="tag(r)" class="tag" :title="r.state === 'stale' ? t.chQStaleTip : undefined">{{ tag(r) }}</span>
            <span v-if="r.state === 'have'" class="quiet">{{ t.chQNoChoice }}</span>
            <span v-else-if="!r.node">{{ r.quest?.reward?.[lang] }}</span>
            <span v-else-if="!r.node.options">{{ r.node.stats.join(", ") }}</span>
          </span>
          <details v-if="r.node?.options" class="choices">
            <summary>{{ t.chQChoices(r.node.options.length) }}</summary>
            <p v-for="o in r.node.options" :key="o.id"><b>{{ o.name }}</b><span v-for="s in o.stats" :key="s">{{ s }}</span></p>
          </details>
          <span v-if="r.quest && (r.state === 'missing' || r.state === 'check')" class="how">{{ r.quest.task[lang] }}</span>
        </template>
      </div>
    </div>
    <button v-if="view.sync.length" class="small sync" :disabled="busy" @click="sync">{{ t.chQSync(view.sync.length) }}</button>
    <p v-if="error" class="error small">{{ error }}</p>
    <p class="quiet small">{{ t.chQSource }} {{ guide?.visited.length ? t.chQTracked : t.chQNoTrack }}</p>
  </details>
</template>

<style scoped>
.rewards > summary { margin: 16px 0 8px; font-size: 13px; font-weight: 500; color: var(--soft); cursor: pointer; }
.count { margin-left: 8px; font-size: 12px; font-weight: 400; color: var(--good); }
.count.bad { color: var(--bad); }
.act { padding: 8px 0; border-bottom: 1px solid var(--line); }
.row { display: grid; gap: 1px; margin-top: 8px; padding-left: 10px; border-left: 2px solid var(--line-strong); font-size: 13px; line-height: 1.4; }
.row.missing { border-left-color: var(--bad); }
.row.stale, .row.check { border-left-color: var(--accent); }
.row.later { opacity: 0.6; }
.place { font-size: 12px; color: var(--quiet); }
.stat { color: var(--support); }
.tag { margin: 0 6px 0 0; font-size: 12px; color: var(--quiet); }
.missing .tag { color: var(--bad); }
.stale .tag, .check .tag { color: var(--accent); }
.done .tag { color: var(--good); }
.how { font-size: 12px; color: var(--quiet); }
.choices summary { font-size: 12px; cursor: pointer; }
.choices p { margin: 3px 0; display: grid; font-size: 12px; color: var(--support); }
.choices b { font-weight: 500; color: var(--ink); }
.sync { width: 100%; white-space: normal; }
</style>
