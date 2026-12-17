<script setup lang="ts">
// Khung hướng dẫn leveling: chỉ hiển thị, chuột đi xuyên qua (đặt ở backend).
import { computed, onMounted, ref } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { setLang, t } from "./i18n";
import { areaGap, guideView } from "./guidePlan";
import { routeView } from "./actRoute";
import type { GuideState, Settings } from "./types";

const st = ref<GuideState | null>(null);
const level = computed(() => st.value?.character?.level ?? 1);
const view = computed(() => (st.value?.plan ? guideView(st.value.plan, level.value) : null));
const gap = computed(() => areaGap(st.value?.area ?? null, level.value));
const route = computed(() => routeView(st.value?.visited ?? [], st.value?.area?.id ?? null));
/** Level nhân vật thấp hơn khu vực bao nhiêu (chỉ khi đáng lo). */
const under = (areaLevel: number) => (areaLevel - level.value >= 3 ? areaLevel - level.value : 0);

onMounted(async () => {
  invoke<Settings>("get_settings")
    .then((s) => setLang(s.language))
    .catch(() => {});
  await listen<Settings>("settings-changed", (e) => setLang(e.payload.language));
  await listen<GuideState>("guide-state", (e) => (st.value = e.payload));
  st.value = await invoke<GuideState>("guide_get").catch(() => null);
});
</script>

<template>
  <div class="panel">
    <header>
      <div>
        <div class="kicker">{{ t.guideTitle }}</div>
        <div class="who">
          <strong>{{ t.guideLevel(level) }}</strong>
          <span v-if="st?.character" class="quiet"> · {{ st.character.character }}</span>
        </div>
      </div>
      <div v-if="st?.plan" class="plan quiet">
        {{ st.plan.ascendancy }}<br />{{ st.plan.main_skill.name }}
      </div>
    </header>

    <div v-if="st?.area" class="area">
      <span class="name">{{ st.area.name }}</span>
      <span v-if="st.area.safe" class="tag">{{ t.guideTown }}</span>
      <span v-else-if="st.area.level" class="tag">{{ t.guideAreaLv(st.area.level) }}</span>
      <div v-if="gap !== null && gap >= 4" class="warn">{{ t.guideAreaHigh(gap) }}</div>
      <div v-else-if="gap !== null && gap <= -6" class="soft">{{ t.guideAreaLow(-gap) }}</div>
    </div>

    <section class="route">
      <h4>{{ t.routeAct(route.act.act, route.done, route.total) }}</h4>
      <div class="bar"><span :style="{ width: `${route.total ? (100 * route.done) / route.total : 0}%` }" /></div>
      <div v-for="a in route.next" :key="a.id" class="zone">
        <span>{{ a.name }}</span>
        <span v-if="a.wp" class="ico" :title="t.routeWp">⛩</span>
        <span v-if="a.boss" class="ico boss" :title="t.routeBoss">☠</span>
        <span :class="['lv', { warn: under(a.level) }]">
          {{ t.guideAt(a.level) }}<template v-if="under(a.level)"> · {{ t.routeUnder(under(a.level)) }}</template>
        </span>
      </div>
      <p v-if="!route.next.length" class="quiet small">
        {{ route.nextAct ? t.routeActDone(route.nextAct.act) : t.routeAllDone }}
      </p>
    </section>

    <p v-if="!st?.plan" class="quiet small">{{ t.guideNoPlan }}</p>
    <template v-else-if="view">
      <section>
        <h4>{{ t.guideReady }}</h4>
        <div v-for="g in view.ready" :key="g.id" :class="['gem', g.main ? 'main' : 'sup']">
          <img v-if="g.icon" :src="g.icon" alt="" />
          <span>{{ g.name }}</span>
          <span v-if="g.main" class="tag">{{ t.guideMain }}</span>
          <span v-if="view.fresh.has(g.id)" class="tag new">{{ t.guideNew }}</span>
        </div>
      </section>
      <section v-if="view.upcoming.length">
        <h4>{{ t.guideUpcoming }}</h4>
        <div v-for="g in view.upcoming" :key="g.id" class="gem later">
          <img v-if="g.icon" :src="g.icon" alt="" />
          <span>{{ g.name }}</span>
          <span class="lv">{{ t.guideAt(g.at) }}</span>
        </div>
      </section>
      <p v-else class="quiet small">{{ t.guideDone }}</p>
      <section>
        <h4>{{ t.guidePassives(view.passivesDone, view.passivesTotal) }}</h4>
        <div class="bar"><span :style="{ width: `${view.passivesTotal ? (100 * view.passivesDone) / view.passivesTotal : 0}%` }" /></div>
        <div v-for="n in view.dueNotables" :key="n.id" class="node due">
          <span>★ {{ n.name }}</span><span class="lv">{{ t.guideAt(n.level) }}</span>
        </div>
        <div v-for="n in view.nextNotables" :key="n.id" class="node">
          <span>{{ n.name }}</span><span class="lv">{{ t.guideAt(n.level) }}</span>
        </div>
        <div v-if="view.nextAsc" class="node asc">
          <span>{{ t.guideNextAsc }}: {{ view.nextAsc.name }}</span><span class="lv">{{ t.guideAt(view.nextAsc.level) }}</span>
        </div>
      </section>
    </template>
    <footer class="quiet">{{ t.guideToggleKey }}</footer>
  </div>
</template>

<style scoped>
.panel {
  margin: 6px; padding: 12px 14px; border: 1px solid var(--line-strong); border-top: 3px solid var(--accent);
  border-radius: var(--r-lg); background: rgba(16, 14, 12, 0.88); max-height: 548px; overflow: hidden;
  box-shadow: 0 10px 30px rgba(0, 0, 0, 0.5); font-size: 13px;
}
header { display: flex; justify-content: space-between; gap: 8px; }
.kicker { font-size: 11px; text-transform: uppercase; letter-spacing: 0.6px; color: var(--accent); }
.who strong { font-size: 18px; }
.plan { text-align: right; font-size: 12px; }
.area { margin-top: 8px; padding: 6px 8px; background: rgba(255, 255, 255, 0.04); border-radius: var(--r); }
.area .name { font-weight: 600; margin-right: 6px; }
.warn { color: var(--bad); font-size: 12px; margin-top: 2px; }
.soft { color: var(--quiet); font-size: 12px; margin-top: 2px; }
section { margin-top: 10px; }
h4 { margin: 0 0 4px; font-size: 11px; font-weight: 600; text-transform: uppercase; letter-spacing: 0.5px; color: var(--quiet); }
.gem { display: flex; align-items: center; gap: 6px; padding: 2px 0; }
.gem img { width: 22px; height: 22px; object-fit: contain; }
.gem.main span:first-of-type { color: var(--accent); }
.gem.sup span:first-of-type { color: var(--support); }
.gem.later { opacity: 0.75; }
.tag { font-size: 10px; padding: 0 6px; border-radius: 8px; border: 1px solid var(--line-strong); color: var(--quiet); }
.tag.new { border-color: var(--good); color: var(--good); }
.lv { margin-left: auto; font-size: 11px; color: var(--quiet); }
.bar { height: 4px; background: var(--line); border-radius: 2px; margin: 2px 0 6px; overflow: hidden; }
.bar span { display: block; height: 100%; background: var(--accent); }
.zone { display: flex; align-items: center; gap: 6px; padding: 1px 0; }
.ico { font-size: 11px; color: var(--quiet); }
.ico.boss { color: var(--bad); }
.lv.warn { color: var(--bad); }
.node { display: flex; gap: 6px; padding: 1px 0; }
.node.due { color: var(--accent); }
.node.asc { color: #c9a2e6; }
.small { font-size: 12px; }
footer { margin-top: 10px; font-size: 11px; text-align: right; }
.quiet { color: var(--quiet); }
</style>
