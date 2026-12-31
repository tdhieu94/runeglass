<script setup lang="ts">
// Vì sao khuyên và tin tới đâu (`Reason` trong crates/pobengine/src/reason.rs). Ngắn ở ngoài, dài nằm sau chỗ bấm mở.
import { computed } from "vue";
import { heldText, oneLine, whyFlips, whyLine, whyNames } from "./buildAim";
import { t } from "./i18n";
import type { Reason, Tested } from "./types";
// `held`: nói gì về giả định đã thử mà không đổi kết quả. Chỉ support mới được chọn lại ở từng mức ("right"); thứ khác chỉ biết là vẫn có lợi.
const props = withDefaults(defineProps<{ reason: Reason | null | undefined; tested?: Tested[]; held?: "right" | "gain" | "same" }>(), { tested: () => [], held: "gain" });
const names = computed(() => (props.reason ? whyNames(props.reason) : ""));
const still = computed(() => (props.reason?.basis === "measured" ? heldText(props.reason, props.tested) : ""));
const more = computed(() => !!props.reason && !!(props.reason.lines.length || props.reason.missing.length || props.reason.lost.length || still.value));
</script>

<template>
  <div v-if="reason" class="why small">
    <div><span :class="reason.trust">{{ t.whyTrust[reason.trust] }}</span><span v-if="names" class="quiet">: {{ names }}</span></div>
    <div v-if="reason.basis !== 'measured'" class="quiet">{{ t.whyBasis[reason.basis] }}</div>
    <div v-for="f in whyFlips(reason)" :key="f">{{ f }}</div>
    <div v-if="reason.rests.includes('mana_dry')">{{ t.whyManaDry }}</div>
    <div v-if="reason.ticked.length">{{ t.whyTicked(reason.ticked.map((s) => t.whyStates[s] ?? s).join(", ")) }}</div>
    <div v-if="reason.drawbacks.length" class="unsure">{{ t.whyDrawbacks(oneLine(reason.drawbacks)) }}</div>
    <details v-if="more">
      <summary>{{ t.whyMore }}</summary>
      <template v-if="reason.lines.length">
        <p>{{ t.whyLines(reason.lines.some((l) => l.on)) }}</p>
        <ul><li v-for="(l, i) in reason.lines" :key="i">{{ l.text.replaceAll("\n", " · ") }}<span v-if="whyLine(l)" class="quiet"> ({{ whyLine(l) }})</span></li></ul>
      </template>
      <p v-if="reason.missing.length">{{ t.whyMissing(oneLine(reason.missing)) }}</p>
      <p v-if="reason.lost.length">{{ t.whyLost(oneLine(reason.lost)) }}</p>
      <p v-if="still" class="quiet">{{ t.whyHeld[held](still) }}</p>
    </details>
  </div>
</template>

<style scoped>
.why { margin-top: 4px; }
.measured { color: var(--good); }
.assumed { color: var(--accent); }
.unsure { color: var(--bad); }
summary { cursor: pointer; color: var(--quiet); }
p { margin: 4px 0; }
ul { margin: 0; padding-left: 16px; }
</style>
