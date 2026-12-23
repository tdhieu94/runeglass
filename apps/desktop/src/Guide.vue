<script setup lang="ts">
import { applyZoom } from "./zoom";
// Khung hướng dẫn leveling: chỉ hiển thị, chuột đi xuyên qua (đặt ở backend) trừ khi đang ở chế độ di chuyển.
import { computed, onMounted, onUnmounted, ref, watch } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { dragBar } from "./drag";
import { lang, setLang, t } from "./i18n";
import { actClock, areaGap, fmtClock, guideView, localNow, xpRate } from "./guidePlan";
import { routeView } from "./actRoute";
import { questView } from "./quests";
import { currentStage, slotName, stageView } from "./guideBook";
import type { GuideClock, GuideState, Settings, TreePlan } from "./types";

const st = ref<GuideState | null>(null);
const moving = computed(() => st.value?.moving ?? false);
const level = computed(() => st.value?.character?.level ?? 1);
const view = computed(() => (st.value?.plan ? guideView(st.value.plan, level.value) : null));
const gap = computed(() => areaGap(st.value?.area ?? null, level.value));
const route = computed(() => routeView(st.value?.visited ?? [], st.value?.area?.id ?? null));
const quests = computed(() => questView(st.value));
/** Quest cốt truyện tiếp theo, hiện khi khu vực đang đứng không có quest nào. */
const questNext = computed(() =>
  quests.value.here.length ? null : quests.value.rows.find((r) => r.q.act === quests.value.act && r.q.kind === "main" && r.state !== "done") ?? null,
);
/** Chỉ nhắc quest còn sót của act đang chơi; các act trước xem ở overlay trung tâm. */
const questLeft = computed(() => quests.value.left.filter((r) => r.q.act === quests.value.act));
const book = computed(() => st.value?.book ?? null);
const stageIdx = computed(() => currentStage(st.value) ?? -1);
const sv = computed(() => (book.value ? stageView(book.value, stageIdx.value) : null));
/** Đồ cần đổi ở giai đoạn này (tối đa 3), giai đoạn đầu thì là vũ khí. */
const gearNow = computed(() => {
  const v = sv.value;
  if (!v) return [];
  const list = v.prev ? v.items.filter((i) => i.changed) : v.items.filter((i) => /^(Weapon|Offhand)/.test(i.slot));
  return list.slice(0, v.skills.length > 9 ? 2 : 3);
});
/** Level nhân vật thấp hơn khu vực bao nhiêu (chỉ khi đáng lo). */
const under = (areaLevel: number) => (areaLevel - level.value >= 3 ? areaLevel - level.value : 0);

/** Phần XP còn nhận được, chỉ hiện khi bị phạt đáng kể. */
const xp = computed(() => {
  const r = xpRate(st.value?.area ?? null, level.value);
  return r !== null && r < 0.97 ? Math.max(1, Math.round(r * 100)) : null;
});

const clock = ref<GuideClock | null>(null);
const now = ref(localNow());
const run = computed(() => actClock(clock.value, now.value));

const tree = ref<TreePlan | null>(null);
/** Điểm kế tiếp và notable/keystone đang hướng tới. */
const nextPoint = computed(() => {
  const list = tree.value?.next ?? [];
  if (!list.length) return null;
  const goal = list.findIndex((n) => /notable|keystone|jewel/.test(n.kind));
  return { name: list[0].name, goal: goal > 0 ? list[goal].name : null, points: goal + 1 };
});
watch(st, async (s) => {
  clock.value = s?.clock ?? null;
  tree.value = s ? await invoke<TreePlan | null>("guide_tree", { stage: currentStage(s) }).catch(() => null) : null;
});

let timer: number | undefined;
onUnmounted(() => window.clearInterval(timer));
onMounted(async () => {
  timer = window.setInterval(() => {
    if (document.visibilityState === "visible") now.value = localNow();
  }, 1000);
  await listen<GuideClock>("guide-clock", (e) => (clock.value = e.payload));
  invoke<Settings>("get_settings")
    .then((s) => {
      setLang(s.language);
      applyZoom(s);
    })
    .catch(() => {});
  await listen<Settings>("settings-changed", (e) => {
    setLang(e.payload.language);
    applyZoom(e.payload);
  });
  await listen<GuideState>("guide-state", (e) => (st.value = e.payload));
  st.value = await invoke<GuideState>("guide_get").catch(() => null);
});
</script>

<template>
  <div :class="['panel', { moving, grab: moving }]" @pointerdown="moving && dragBar($event)">
    <div v-if="moving" class="mover">
      <span>{{ t.guideMoving }}</span>
      <button class="primary small" @click="invoke('guide_move', { on: false })">{{ t.guideMoveDone }}</button>
    </div>
    <header>
      <div>
        <div class="kicker">{{ t.guideTitle }}</div>
        <div class="who">
          <strong>{{ t.guideLevel(level) }}</strong>
          <span v-if="st?.character" class="quiet"> · {{ st.character.character }}</span>
        </div>
      </div>
      <div v-if="book && sv" class="plan quiet">
        {{ book.ascendancy }}<br /><span class="stage">{{ sv.stage.title }}</span>
        <span v-if="st?.pinned !== null && st?.pinned !== undefined"> · {{ t.bookPinned }}</span>
      </div>
      <div v-else-if="st?.plan" class="plan quiet">
        {{ st.plan.ascendancy }}<br />{{ st.plan.main_skill.name }}
      </div>
    </header>

    <div v-if="st?.area" class="area">
      <span class="name">{{ st.area.name }}</span>
      <span v-if="st.area.safe" class="tag">{{ t.guideTown }}</span>
      <span v-else-if="st.area.level" class="tag">{{ t.guideAreaLv(st.area.level) }}</span>
      <div v-if="gap !== null && gap >= 4" class="warn">{{ t.guideAreaHigh(gap) }}</div>
      <div v-else-if="gap !== null && gap <= -6" class="soft">{{ t.guideAreaLow(-gap) }}</div>
      <div v-if="xp !== null" :class="xp < 70 ? 'warn' : 'soft'" :title="t.xpHint">{{ t.xpRate(xp) }}</div>
    </div>

    <section class="route">
      <h4 class="split">
        <span>{{ t.routeAct(route.act.act, route.done, route.total) }}</span>
        <span v-if="run" class="clock" :title="t.clockHint">{{ run.act === route.act.act ? fmtClock(run.secs) : t.clockAct(run.act, fmtClock(run.secs)) }} · {{ t.clockTotal(fmtClock(run.total)) }}</span>
      </h4>
      <div class="bar"><span :style="{ width: `${route.total ? (100 * route.done) / route.total : 0}%` }" /></div>
      <div v-for="a in route.next.slice(0, book ? 1 : 3)" :key="a.id" class="zone">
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

    <section class="quests">
      <h4>{{ t.questTitle }} · {{ t.questBonus(quests.bonusDone, quests.bonusTotal) }}</h4>
      <div v-for="r in quests.here.slice(0, 4)" :key="r.q.id" :class="['quest', r.q.kind]">
        <div>{{ r.q.task[lang] }}</div>
        <div v-if="r.q.reward" class="reward">{{ r.q.reward[lang] }}<span v-if="r.state === 'likely'" class="quiet"> · {{ t.questMaybe }}</span></div>
      </div>
      <div v-if="questNext" class="quest main"><span class="quiet">{{ t.questNext }}: </span>{{ questNext.q.task[lang] }}</div>
      <p v-if="questLeft.length" class="left small">
        {{ t.questLeftShort }}: {{ questLeft.slice(0, 3).map((r) => r.q.name).join(", ") }}<template v-if="questLeft.length > 3"> +{{ questLeft.length - 3 }}</template>
      </p>
    </section>

    <template v-if="book && sv">
      <p v-if="sv.dropped.length" class="drop small">{{ t.bookDropped }}: {{ sv.dropped.join(", ") }}</p>
      <section>
        <h4>{{ t.bookGems }}</h4>
        <div v-for="k in sv.skills" :key="k.id" class="skill">
          <div class="gem main">
            <img v-if="k.icon" :src="k.icon" alt="" />
            <span>{{ k.name }}</span>
            <span v-if="k.isNew" class="tag new">{{ t.guideNew }}</span>
          </div>
          <div v-if="k.supports.length" class="sups">
            <span v-for="g in k.supports" :key="g.id" :class="{ fresh: !k.isNew && k.newSupports.has(g.id) }">{{ g.name }}</span>
          </div>
        </div>
      </section>
      <section>
        <h4>{{ t.bookPassives(sv.passives, sv.passivesAdded) }}</h4>
        <div v-if="nextPoint" class="node next">
          <span>➤ {{ t.treeNextLine(nextPoint.name) }}<span v-if="nextPoint.goal" class="quiet"> · {{ t.treeGoal(nextPoint.goal, nextPoint.points) }}</span></span>
        </div>
        <div v-if="tree?.exact && tree.drop.length" class="drop small">{{ t.treeDrop(tree.drop.length) }}</div>
        <div v-for="n in sv.newNodes.slice(0, nextPoint ? 3 : 4)" :key="n.id" :class="['node', n.kind === 'ascendancy' ? 'asc' : 'due']">
          <span>★ {{ n.name }}</span>
        </div>
        <div v-if="sv.newNodes.length > (nextPoint ? 3 : 4)" class="quiet small">+{{ sv.newNodes.length - (nextPoint ? 3 : 4) }}</div>
      </section>
      <section v-if="gearNow.length">
        <h4>{{ sv.prev ? t.bookGearNew : t.bookGear }}</h4>
        <div v-for="i in gearNow" :key="i.slot" class="item">
          <div>
            <span class="quiet">{{ slotName(i.slot) }}:</span> <span class="base">{{ i.unique || i.base }}</span>
            <span v-if="i.from && i.from > level" class="lv">{{ t.bookFrom(i.from) }}</span>
          </div>
          <div v-for="l in i.lines.slice(0, 2)" :key="l" class="stat">{{ l }}</div>
        </div>
      </section>
      <p v-if="sv.next" class="quiet small next">{{ t.bookNext(sv.next.title) }}</p>
    </template>
    <p v-else-if="!st?.plan" class="quiet small">{{ t.bookNone }}</p>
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
        <div v-if="nextPoint" class="node next"><span>➤ {{ t.treeNextLine(nextPoint.name) }}</span></div>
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
  border-radius: var(--r-lg); background: rgba(20, 26, 36, 0.88); max-height: 848px; overflow: hidden;
  box-shadow: 0 10px 30px rgba(0, 0, 0, 0.5); font-size: 13px;
}
.panel.moving { border-color: var(--accent); box-shadow: var(--ring); }
.mover { display: flex; justify-content: space-between; align-items: center; gap: 8px; margin-bottom: 8px; padding: 6px 8px; background: var(--accent-soft); border-radius: var(--r); }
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
.quest { padding: 2px 0 2px 8px; margin: 2px 0; border-left: 2px solid var(--line-strong); font-size: 12.5px; line-height: 1.35; }
.quest.bonus { border-left-color: var(--good); }
.quest .reward { font-size: 11.5px; color: var(--good); }
.left { margin: 4px 0 0; color: var(--bad); }
.node { display: flex; gap: 6px; padding: 1px 0; }
.node.next { color: #8dff9a; }
.split { display: flex; justify-content: space-between; gap: 8px; }
.clock { white-space: nowrap; text-transform: none; letter-spacing: 0; font-variant-numeric: tabular-nums; }
.node.due { color: var(--accent); }
.node.asc { color: #c9a2e6; }
.small { font-size: 12px; }
.stage { color: var(--accent); }
.drop { color: var(--bad); margin: 8px 0 0; }
.skill { padding: 0 0 1px; font-size: 12.5px; }
.skill .gem { padding: 0; }
.skill .gem img { width: 18px; height: 18px; }
.sups { margin-left: 24px; font-size: 11px; line-height: 1.3; color: var(--support); }
.sups span:not(:last-child)::after { content: " · "; color: var(--quiet); }
.sups .fresh { color: var(--good); font-weight: 600; }
.item { padding: 2px 0; font-size: 12px; }
.item .base { color: var(--text, #e3e9f3); font-weight: 600; }
.item .lv { margin-left: 6px; }
.stat { margin-left: 10px; color: var(--quiet); font-size: 11.5px; }
.next { margin: 8px 0 0; }
footer { margin-top: 10px; font-size: 11px; text-align: right; }
.quiet { color: var(--quiet); }
</style>
