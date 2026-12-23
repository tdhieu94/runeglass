<script setup lang="ts">
// Icon bám cạnh cửa sổ game: bấm để mở menu nhanh. Chỉ điều khiển cửa sổ của Runeglass.
import { onMounted, ref } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { dragWindow } from "./drag";
import { setLang, t } from "./i18n";
import type { Settings } from "./types";

const open = ref(false);
// Giữ và kéo icon thì dời icon, không mở menu.
let press = Promise.resolve(false);
function down(e: PointerEvent) {
  press = dragWindow(e);
}
async function toggle() {
  const dragged = await press;
  press = Promise.resolve(false);
  if (dragged) return;
  open.value = !open.value;
  await invoke("dock_expand", { expand: open.value });
}
async function act(action: "hub" | "guide" | "tree" | "move-guide" | "main") {
  await invoke("dock_action", { action });
  open.value = false;
  await invoke("dock_expand", { expand: false });
}
onMounted(async () => {
  invoke<Settings>("get_settings")
    .then((s) => setLang(s.language))
    .catch(() => {});
  await listen<Settings>("settings-changed", (e) => setLang(e.payload.language));
});
</script>

<template>
  <div :class="['dock', { open }]">
    <button class="logo" :title="t.dockLogo" @pointerdown="down" @click="toggle">
      <svg viewBox="0 0 24 24"><path d="M12 2l8 5v10l-8 5-8-5V7z" /><path d="M12 7l4 2.5v5L12 17l-4-2.5v-5z" /></svg>
    </button>
    <template v-if="open">
      <button :title="t.dockHub" @click="act('hub')">
        <svg viewBox="0 0 24 24"><path d="M4 13h6V4H4zM14 20h6v-9h-6zM4 20h6v-3H4zM14 4v3h6V4z" /></svg>
      </button>
      <button :title="t.guideTitle" @click="act('guide')">
        <svg viewBox="0 0 24 24"><path d="M4 5a2 2 0 0 1 2-2h13v16H6a2 2 0 0 0-2 2zM4 21V5M8 7h7M8 11h5" /></svg>
      </button>
      <button :title="t.treeTitle" @click="act('tree')">
        <svg viewBox="0 0 24 24"><path d="M12 21v-7M12 14l-6-4M12 14l6-4M12 14V6" /><circle cx="12" cy="4" r="2" /><circle cx="5" cy="9" r="2" /><circle cx="19" cy="9" r="2" /></svg>
      </button>
      <button :title="t.dockMoveGuide" @click="act('move-guide')">
        <svg viewBox="0 0 24 24"><path d="M12 3v18M3 12h18M9 6l3-3 3 3M9 18l3 3 3-3M6 9l-3 3 3 3M18 9l3 3-3 3" /></svg>
      </button>
      <button :title="t.dockMain" @click="act('main')">
        <svg viewBox="0 0 24 24"><path d="M3 5h18v14H3zM3 9h18" /></svg>
      </button>
    </template>
  </div>
</template>

<style scoped>
.dock {
  margin: 2px; width: 40px; display: grid; gap: 4px; padding: 3px;
  background: rgba(22, 28, 38, 0.82); border: 1px solid var(--line-strong); border-radius: 10px;
}
.dock.open { border-color: var(--accent); }
button { width: 32px; height: 32px; padding: 0; display: grid; place-items: center; border: none; background: transparent; border-radius: 8px; }
button:hover:not(:disabled) { background: var(--accent-soft); }
svg { width: 20px; height: 20px; fill: none; stroke: var(--ink); stroke-width: 1.7; stroke-linecap: round; stroke-linejoin: round; }
.logo svg { stroke: var(--accent); }
</style>
