<script setup lang="ts">
// Lời giải thích dài: nằm sau dấu ? cạnh tiêu đề, bấm mới hiện, để màn hình chỉ còn thứ cần nhìn.
import { ref } from "vue";
import Icon from "./Icon.vue";
import { t } from "./i18n";
defineProps<{ text: string }>();
const open = ref(false);
</script>

<template>
  <span class="hint-box">
    <button :aria-label="t.explain" :title="t.explain" :aria-expanded="open" @click.prevent="open = !open" @blur="open = false" @keydown.esc="open = false"><Icon name="help" /></button>
    <span v-if="open" class="pop" role="note">{{ text }}</span>
  </span>
</template>

<style scoped>
.hint-box { position: relative; display: inline-flex; margin: -4px 0 -4px 4px; vertical-align: middle; }
button { padding: 4px; border: none; background: transparent; color: var(--quiet); line-height: 16px; }
button:hover:not(:disabled), button[aria-expanded="true"] { background: transparent; color: var(--ink); }
.pop { position: absolute; z-index: 20; top: 100%; left: 0; width: 340px; max-width: 60vw; padding: 12px; border: 1px solid var(--line-strong); border-radius: var(--r); background: var(--panel-2); color: var(--soft); font-size: 13px; line-height: 20px; font-weight: 400; text-align: left; white-space: normal; box-shadow: 0 8px 24px rgba(0, 0, 0, 0.45); }
</style>
