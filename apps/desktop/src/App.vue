<script setup lang="ts">
import { onMounted, onUnmounted, ref } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { t } from "./i18n";
import type { Game, PriceCheckEvent, Settings } from "./types";

const game = ref<Game | null>(null);
const history = ref<PriceCheckEvent[]>([]);
const lastError = ref<string | null>(null);
const settings = ref<Settings>({ league_poe1: "Standard", league_poe2: "Standard" });
const gameLabel = (g: Game) => (g === "poe2" ? "PoE2" : "PoE1");
const unlisten: UnlistenFn[] = [];

onMounted(async () => {
  settings.value = await invoke<Settings>("get_settings");
  unlisten.push(await listen<{ game: Game | null }>("game-status", (e) => (game.value = e.payload.game)));
  unlisten.push(
    await listen<PriceCheckEvent>("history-add", (e) => {
      lastError.value = null;
      history.value = [e.payload, ...history.value].slice(0, 50);
    }),
  );
  unlisten.push(await listen<string>("price-check-error", (e) => (lastError.value = e.payload)));
});
onUnmounted(() => unlisten.forEach((u) => u()));

async function saveSettings() {
  await invoke("set_settings", { settings: settings.value });
}
</script>

<template>
  <div class="layout">
    <aside>
      <strong class="brand">{{ t.appName }}</strong>
      <nav><a class="active">{{ t.overview }}</a></nav>
    </aside>
    <main>
      <section class="card">
        <h3>{{ t.status }}</h3>
        <p v-if="game"><span class="dot" /> {{ t.gameRunning(gameLabel(game)) }}</p>
        <p v-else class="quiet">{{ t.gameNotFound }}</p>
        <p v-if="lastError" class="error">{{ t.lastError }}: {{ lastError }}</p>
        <div class="leagues">
          <label>{{ t.league }} PoE2 <input v-model="settings.league_poe2" type="text" /></label>
          <label>{{ t.league }} PoE1 <input v-model="settings.league_poe1" type="text" /></label>
          <button class="primary" @click="saveSettings">{{ t.save }}</button>
        </div>
      </section>
      <section class="card">
        <h3>{{ t.hotkeys }}</h3>
        <p><kbd>Ctrl+D</kbd> {{ t.hkCheck }}</p>
        <p><kbd>Ctrl+Alt+D</kbd> {{ t.hkPinned }}</p>
      </section>
      <section class="card wide">
        <h3>{{ t.history }}</h3>
        <p v-if="!history.length" class="quiet">{{ t.emptyHistory }}</p>
        <ul>
          <li v-for="(h, i) in history" :key="i">
            <span :class="`rarity-${h.item.rarity}`">{{ h.item.name }}</span>
            <span class="quiet"> · {{ h.item.base_type }} · {{ gameLabel(h.item.game) }}</span>
          </li>
        </ul>
      </section>
      <footer class="quiet">{{ t.disclaimer }}</footer>
    </main>
  </div>
</template>

<style scoped>
.layout { display: grid; grid-template-columns: 180px 1fr; min-height: 100vh; }
aside { border-right: 1px solid var(--line); padding: 16px; }
.brand { color: var(--accent); font-size: 18px; display: block; margin-bottom: 16px; }
nav a { display: block; padding: 6px 10px; border-radius: 6px; }
nav a.active { background: rgba(201, 150, 72, 0.15); }
main { padding: 16px; display: grid; grid-template-columns: 1fr 1fr; gap: 16px; align-content: start; }
.card { border: 1px solid var(--line); border-radius: 8px; padding: 12px 16px; background: var(--panel); }
.card.wide, footer { grid-column: 1 / -1; }
h3 { margin: 0 0 8px; font-size: 15px; }
.dot { display: inline-block; width: 8px; height: 8px; border-radius: 50%; background: var(--good); }
.error { color: var(--bad); }
.leagues { display: grid; gap: 6px; margin-top: 8px; }
kbd { border: 1px solid var(--line); border-radius: 4px; padding: 1px 6px; margin-right: 8px; }
ul { list-style: none; padding: 0; margin: 0; }
li { padding: 4px 0; border-bottom: 1px solid var(--line); }
footer { font-size: 12px; text-align: center; }
</style>
