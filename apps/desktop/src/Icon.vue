<script lang="ts">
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
  help: "M12 22a10 10 0 1 0 0-20 10 10 0 0 0 0 20M9.1 9a3 3 0 0 1 5.8 1c0 2-3 3-3 3M12 17h.01",
  star: "m12 3 2.7 5.6 6.1.9-4.4 4.3 1 6.1-5.4-2.9-5.4 2.9 1-6.1L3.2 9.500l6.1-.9z",
  home: "M4 13h6V4H4zM14 20h6v-9h-6zM4 20h6v-3H4zM14 4v3h6V4z",
  build: "M12 3l8 4.5v9L12 21l-8-4.5v-9zM12 12l8-4.5M12 12v9M12 12L4 7.5",
  gen: "M12 3v4M12 17v4M3 12h4M17 12h4M6 6l2.5 2.500M15.5 15.5L18 18M6 18l2.5-2.500M15.5 8.500L18 6",
  prices: "M4 19V9M10 19V5M16 19v-7M22 19H2",
  coin: "M12 22a10 10 0 1 0 0-20 10 10 0 0 0 0 20M12 7l4 5-4 5-4-5z",
  trade: "M4 5h16v11H9l-5 4z",
  map: "M3 6l6-2 6 2 6-2v14l-6 2-6-2-6 2zM9 4v14M15 6v14",
  settings: "M12 9a3 3 0 1 0 0 6 3 3 0 0 0 0-6zM12 2v3M12 19v3M2 12h3M19 12h3M4.9 4.900l2.1 2.100M17 17l2.1 2.100M4.9 19.100L7 17M17 7l2.1-2.1",
  quest: "M9 6h11M9 12h11M9 18h11M4 6h.01M4 12h.01M4 18h.01",
  sheet: "M14 3H6v18h12V7zM14 3v4h4M9 12h6M9 16h6",
} as const;
export type IconName = keyof typeof PATHS;
</script>

<script setup lang="ts">
defineProps<{ name: IconName; label?: string }>();
</script>

<template>
  <svg class="icon" viewBox="0 0 24 24" :role="label ? 'img' : undefined" :aria-label="label" :aria-hidden="label ? undefined : true"><title v-if="label">{{ label }}</title><path :d="PATHS[name]" /></svg>
</template>

<style scoped>
.icon { width: 16px; height: 16px; flex: none; vertical-align: -3px; fill: none; stroke: currentColor; stroke-width: 1.75; stroke-linecap: round; stroke-linejoin: round; }
</style>
