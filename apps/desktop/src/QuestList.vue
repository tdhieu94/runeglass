<script setup lang="ts">
// Danh sách quest theo act, bấm để đánh dấu. Dùng ở overlay trung tâm và tab Tổng quan.
import { computed, ref } from "vue";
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
    <button
      v-for="r in rows"
      :key="r.q.id"
      :class="['quest', r.state, r.q.kind, { here: r.here }]"
      role="checkbox"
      :aria-checked="r.state === 'done'"
      @click="toggle(r)"
    >
      <span class="box">{{ r.state === "done" ? "✓" : r.state === "likely" ? "?" : r.state === "left" ? "!" : "" }}</span>
      <span class="body">
        <span class="name">{{ r.q.name }}<span v-if="r.here" class="tag">{{ t.questHere }}</span></span>
        <span class="task">{{ r.q.task[lang] }}</span>
        <span v-if="r.q.reward" class="reward">{{ r.q.reward[lang] }}</span>
      </span>
    </button>
    <p v-if="error" class="error small">{{ error }}</p>
    <p class="quiet small">{{ t.questHint }}</p>
  </div>
</template>

<style scoped>
.head { display: flex; flex-wrap: wrap; justify-content: space-between; align-items: center; gap: 6px; margin-bottom: 8px; }
.acts { display: flex; flex-wrap: wrap; gap: 4px; }
.acts button { font-size: 12px; padding: 2px 8px; }
.acts button.on { border-color: var(--accent); color: var(--accent); }
.dot { margin-left: 5px; font-size: 10px; padding: 0 5px; border-radius: 8px; background: var(--bad); color: #1a0f0b; }
.quest {
  display: flex; gap: 8px; width: 100%; text-align: left; padding: 5px 6px; font-size: 12.5px; line-height: 1.35;
  background: none; border: 1px solid transparent; border-bottom-color: var(--line); border-radius: 4px;
}
.quest:hover:not(:disabled) { background: var(--accent-soft); }
.quest.here { border-color: var(--accent); }
.box {
  flex: none; width: 17px; height: 17px; margin-top: 1px; border: 1px solid var(--line-strong); border-radius: 4px;
  font-size: 12px; line-height: 15px; text-align: center;
}
.done .box { border-color: var(--good); color: var(--good); }
.likely .box { border-color: var(--accent); color: var(--accent); }
.left .box { border-color: var(--bad); color: var(--bad); }
.body { display: grid; min-width: 0; }
.name { font-weight: 600; }
.task { color: var(--quiet); }
.reward { color: var(--support); }
.bonus .reward { color: var(--good); }
.done .body { opacity: 0.5; }
.tag { margin-left: 6px; font-size: 10px; font-weight: 400; padding: 0 6px; border: 1px solid var(--accent); border-radius: 8px; color: var(--accent); }
.small { font-size: 11px; }
.error { color: var(--bad); }
</style>
