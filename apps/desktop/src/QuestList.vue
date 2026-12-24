<script setup lang="ts">
// Danh sách quest theo act, bấm để đánh dấu. Dùng ở overlay trung tâm và tab Tổng quan.
import { computed, ref } from "vue";
import Icon from "./Icon.vue";
import { invoke } from "@tauri-apps/api/core";
import { lang, t } from "./i18n";
import { QUEST_ACTS, questView, type QuestRow } from "./quests";
import type { GuideState } from "./types";

const props = defineProps<{ guide: GuideState | null }>();
const view = computed(() => questView(props.guide));
/** Act người dùng chọn xem; null = act đang chơi. */
const picked = ref<number | null>(null);
const act = computed(() => picked.value ?? view.value.act);
const rows = computed(() => view.value.rows.filter((r) => r.q.act === act.value));
const leftIn = (a: number) => view.value.left.filter((r) => r.q.act === a).length;
const error = ref("");

async function toggle(r: QuestRow) {
  error.value = "";
  try {
    await invoke("guide_quest_set", { id: r.q.id, done: r.state !== "done" });
  } catch (e) {
    error.value = String(e);
  }
}
</script>

<template>
  <div class="quests">
    <div class="head">
      <div class="acts">
        <button v-for="a in QUEST_ACTS" :key="a" :class="{ on: a === act }" @click="picked = a === view.act ? null : a">
          Act {{ a }}<span v-if="leftIn(a)" class="dot" :title="t.questLeft">{{ leftIn(a) }}</span>
        </button>
      </div>
      <span class="quiet small">{{ t.questBonus(view.bonusDone, view.bonusTotal) }}</span>
    </div>
    <div class="list">
    <button
      v-for="r in rows"
      :key="r.q.id"
      :class="['quest', r.state, r.q.kind, { here: r.here }]"
      role="checkbox"
      :aria-checked="r.state === 'done'"
      @click="toggle(r)"
    >
      <span class="box"><Icon v-if="r.state === 'done'" name="check" />{{ r.state === "likely" ? "?" : r.state === "left" ? "!" : "" }}</span>
      <span class="body">
        <span class="name">{{ r.q.name }}<span v-if="r.here" class="tag">{{ t.questHere }}</span></span>
        <span class="task">{{ r.q.task[lang] }}</span>
        <span v-if="r.q.reward" class="reward">{{ r.q.reward[lang] }}</span>
      </span>
    </button>
    </div>
    <p v-if="error" class="error small">{{ error }}</p>
    <p class="quiet small">{{ t.questHint }}</p>
  </div>
</template>

<style scoped>
.head { display: flex; flex-wrap: wrap; justify-content: space-between; align-items: center; gap: 8px; margin-bottom: 8px; }
.acts { display: flex; flex-wrap: wrap; gap: 2px; margin-left: -10px; }
.acts button { font-size: 13px; padding: 3px 10px; border: none; background: transparent; color: var(--quiet); }
.acts button:hover { color: var(--ink); background: var(--panel); }
.acts button.on { background: var(--panel-2); color: var(--ink); }
.dot { margin-left: 6px; font-size: 12px; font-weight: 500; color: var(--bad); }
.list { columns: 2 340px; column-gap: 32px; }
.quest { break-inside: avoid; display: flex; gap: 12px; width: 100%; text-align: left; padding: 8px 0; font-size: 13px; line-height: 18px; background: none; border: none; border-bottom: 1px solid var(--line); border-radius: 0; }
.quest:hover:not(:disabled) { background: none; }
.quest:hover .box { border-color: var(--ink); }
.box { flex: none; display: grid; place-items: center; width: 18px; height: 18px; border: 1px solid var(--line-strong); border-radius: var(--r-sm); font-size: 12px; font-weight: 500; }
.done .box { border-color: transparent; color: var(--good); }
.likely .box { border-color: var(--accent); color: var(--accent); }
.left .box { border-color: var(--bad); color: var(--bad); }
.body { display: grid; min-width: 0; font-size: 12px; }
.name { font-size: 13px; font-weight: 500; }
.task { color: var(--quiet); }
.reward { color: var(--support); }
.bonus .reward { color: var(--good); }
.done .body { opacity: 0.5; }
.tag { margin-left: 8px; font-size: 12px; font-weight: 400; color: var(--accent); }
.small { font-size: 12px; }
.error { color: var(--bad); }
</style>
