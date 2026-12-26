<script setup lang="ts">
// Loot filter riêng của Runeglass (PoE2): chọn độ gắt cho từng giai đoạn rồi tạo file.
import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { computed, onMounted, onUnmounted, ref } from "vue";
import Hint from "./Hint.vue";
import Icon from "./Icon.vue";
import { t } from "./i18n";
import type { FilterStage, LootBuilt, LootView, Strictness } from "./types";

const props = defineProps<{ current: FilterStage | null }>();
const choices: Strictness[] = ["relaxed", "normal", "strict"];
const view = ref<LootView | null>(null);
const levels = ref<Strictness[]>(["normal", "normal", "normal", "normal"]);
const busy = ref(false);
const built = ref<LootBuilt | null>(null);
const auto = ref(false);
const error = ref<string | null>(null);
const time = computed(() => (built.value?.updated_at ? new Date(built.value.updated_at).toLocaleString() : ""));
let unlisten: UnlistenFn | null = null;

function done(b: LootBuilt, byApp: boolean) {
  built.value = b;
  auto.value = byApp;
  error.value = null;
}

async function build() {
  busy.value = true;
  error.value = null;
  try {
    done(await invoke<LootBuilt>("loot_build", { levels: levels.value }), false);
  } catch (e) {
    error.value = String(e);
  } finally {
    busy.value = false;
  }
}

onMounted(async () => {
  unlisten = await listen<LootBuilt>("loot-built", (e) => done(e.payload, true));
  try {
    view.value = await invoke<LootView>("loot_view");
    if (view.value.levels) levels.value = view.value.levels;
  } catch (e) {
    error.value = String(e);
  }
});
onUnmounted(() => unlisten?.());
</script>

<template>
  <section>
    <h3>{{ t.loot }}<Hint :text="t.lootHint" /></h3>
    <p class="quiet small">{{ t.lootIntro }}</p>
    <div v-if="view" class="stages">
      <div v-for="(s, i) in view.stages" :key="s.stage" class="stage">
        <span>
          <strong>{{ t.lfStages[s.stage] }}</strong>
          <span v-if="props.current === s.stage" class="here">{{ t.lootHere }}</span>
          <span class="quiet small">{{ t.lootAreas(s.from, s.to) }}</span>
        </span>
        <span class="seg" role="group" :aria-label="t.lfStages[s.stage]">
          <button v-for="c in choices" :key="c" :class="{ on: levels[i] === c }" :aria-pressed="levels[i] === c" @click="levels[i] = c">{{ t.lootLevels[c] }}</button>
        </span>
        <span class="quiet small what">{{ t.lootWhat[s.stage][levels[i]] }}</span>
      </div>
    </div>
    <div v-if="view" class="legend">
      <span class="quiet small">{{ t.lootLegend }}</span>
      <span v-for="l in view.legend" :key="l.from" class="chip" :style="{ color: l.text, background: l.back, borderColor: l.border }">{{ t.lootFrom(l.from) }}</span>
    </div>
    <button class="primary" :disabled="busy || !view" @click="build">{{ busy ? t.lfBuilding : built || view?.levels ? t.lootRebuild : t.lootBuild }}</button>
    <template v-if="built">
      <p class="small up"><Icon name="check" /> {{ auto ? t.lootAuto(built.path) : t.lootDone(built.path) }}</p>
      <p class="quiet small">{{ built.league ? t.lootPrices(built.league, time, built.version) : t.lootNoPrices(built.version) }}</p>
    </template>
    <p v-if="error" class="error small">{{ error }}</p>
  </section>
</template>

<style scoped>
.stages { margin: 12px 0; }
.stage { display: grid; grid-template-columns: 200px auto 1fr; gap: 4px 16px; align-items: center; padding: 8px 0; border-bottom: 1px solid var(--line); }
.stage strong { margin-right: 8px; }
.here { margin-right: 8px; padding: 1px 6px; border-radius: var(--r-sm); background: var(--hover); font-size: 12px; }
.stage > span:first-child > .small { display: block; }
.legend { display: flex; flex-wrap: wrap; align-items: center; gap: 6px; margin: 12px 0; }
.chip { padding: 2px 8px; border: 1px solid; font-size: 12px; }
@media (max-width: 900px) {
  .stage { grid-template-columns: 1fr auto; }
  .what { grid-column: 1 / -1; }
}
</style>
