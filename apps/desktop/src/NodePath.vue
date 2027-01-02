<script setup lang="ts">
// Các node cây Atlas theo thứ tự nên lấy, kèm tác dụng, lựa chọn nên lấy và điều kiện mở.
import { computed } from "vue";
import { lang, t } from "./i18n";
import type { AtlasNodeRef, ContentAtlas } from "./types";

const props = defineProps<{ path: AtlasNodeRef[]; nodes: ContentAtlas["nodes"] }>();
const rows = computed(() =>
  props.path.map((n, i) => {
    // Node nhỏ lặp lại nhiều lần trên đường đi: chỉ giải thích ở lần đầu.
    const first = props.path.findIndex((x) => x.name === n.name) === i;
    const node = props.nodes[n.name];
    return { name: n.name, pick: n.pick?.[lang.value], effect: first ? node?.effect[lang.value] : "", needs: first ? node?.needs?.[lang.value] : "" };
  }),
);
</script>

<template>
  <ol>
    <li v-for="(r, i) in rows" :key="i">
      <strong>{{ r.name }}</strong><span v-if="r.pick" class="pick">{{ t.cgPick(r.pick) }}</span>
      <div v-if="r.effect" class="effect">{{ r.effect }}</div>
      <div v-if="r.needs" class="needs">{{ t.cgNeeds(r.needs) }}</div>
    </li>
  </ol>
</template>

<style scoped>
ol { display: grid; gap: 6px; margin: 4px 0 8px; padding-left: 24px; max-width: 76ch; }
strong { font-weight: 500; }
.pick { margin-left: 8px; color: var(--accent); font-size: 12px; }
.effect { color: var(--soft); font-size: 13px; }
.needs { color: var(--quiet); font-size: 12px; }
</style>
