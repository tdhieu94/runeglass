<script setup lang="ts">
// Bộ icon nét chung (Lucide, giấy phép ISC): một cỡ, một độ dày nét, màu theo chữ xung quanh.
const PATHS = {
  close: "M18 6 6 18M6 6l12 12",
  check: "M20 6 9 17l-5-5",
  warn: "m21.73 18-8-14a2 2 0 0 0-3.48 0l-8 14A2 2 0 0 0 4 21h16a2 2 0 0 0 1.73-3M12 9v4M12 17h.01",
  up: "m18 15-6-6-6 6",
  down: "m6 9 6 6 6-6",
  external: "M15 3h6v6M10 14 21 3M18 13v6a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h6",
  next: "M5 12h14M12 5l7 7-7 7",
  waypoint: "M12 22V8M5 12H2a10 10 0 0 0 20 0h-3M12 8a3 3 0 1 0 0-6 3 3 0 0 0 0 6",
  boss: "m12.5 17-.5-1-.5 1zM15 22a1 1 0 0 0 1-1v-1a2 2 0 0 0 1.56-3.25 8 8 0 1 0-11.12 0A2 2 0 0 0 8 20v1a1 1 0 0 0 1 1zM15 12h.01M9 12h.01",
} as const;
defineProps<{ name: keyof typeof PATHS; label?: string }>();
</script>

<template>
  <svg class="icon" viewBox="0 0 24 24" :role="label ? 'img' : undefined" :aria-label="label" :aria-hidden="label ? undefined : true"><title v-if="label">{{ label }}</title><path :d="PATHS[name]" /></svg>
</template>

<style scoped>
.icon { width: 16px; height: 16px; flex: none; vertical-align: -3px; fill: none; stroke: currentColor; stroke-width: 1.75; stroke-linecap: round; stroke-linejoin: round; }
</style>
