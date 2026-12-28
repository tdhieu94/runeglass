<script setup lang="ts">
// Vì sao khuyên và tin tới đâu (`Reason` trong crates/pobengine/src/reason.rs). Ngắn ở ngoài, dài nằm sau chỗ bấm mở.
import { computed } from "vue";
import { heldText, whyFlips, whyLine, whyNames } from "./buildAim";
import { t } from "./i18n";
import type { Reason, Tested } from "./types";
const props = defineProps<{ reason: Reason | null | undefined; tested?: Tested[] }>();
const names = computed(() => (props.reason ? whyNames(props.reason) : ""));
const held = computed(() => (props.reason?.basis === "measured" ? heldText(props.reason, props.tested ?? []) : ""));
const more = computed(() => !!props.reason && !!(props.reason.lines.length || props.reason.missing.length || props.reason.lost.length || held.value));
</script>

<template>
  <div v-if="reason" class="why small">
    <div><span :class="reason.trust">{{ t.whyTrust[reason.trust] }}</span><span v-if="names" class="quiet">: {{ names }}</span></div>
    <div v-if="reason.basis !== 'measured'" class="quiet">{{ t.whyBasis[reason.basis] }}</div>
    <div v-for="f in whyFlips(reason)" :key="f">{{ f }}</div>
    <details v-if="more">
      <summary>{{ t.whyMore }}</summary>
      <template v-if="reason.lines.length">
        <p>{{ t.whyLines(reason.lines.some((l) => l.on)) }}</p>
        <ul><li v-for="(l, i) in reason.lines" :key="i">{{ l.text.replaceAll("\n", " · ") }}<span v-if="whyLine(l)" class="quiet"> ({{ whyLine(l) }})</span></li></ul>
      </template>
      <p v-if="reason.missing.length">{{ t.whyMissing(reason.missing.join("; ")) }}</p>
      <p v-if="reason.lost.length">{{ t.whyLost(reason.lost.join("; ")) }}</p>
      <p v-if="held" class="quiet">{{ t.whyHeld(held) }}</p>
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
