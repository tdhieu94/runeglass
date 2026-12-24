<script setup lang="ts">
// Cố vấn: xem build người chơi đang dùng, nói chỗ yếu, thứ nên đổi và món nên mua.
// Path of Building thử trên bản sao; build đã lưu chỉ đổi khi bấm áp dụng.
import { computed, ref, watch } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { lang, t } from "./i18n";
import GearList from "./GearList.vue";
import type { AdviceStats, AdviceStep, BuildAdvice, PobBuild, ScoreSuggestion } from "./types";

const props = defineProps<{ build: PobBuild; engReady: boolean; nowLevel: number | null }>();
const goal = ref("balanced");
// Hướng build người chơi chọn, nhớ cho lần sau.
const DAMAGE = ["auto", "Physical", "Fire", "Cold", "Lightning", "Chaos", "any"];
const STYLE = ["auto", "crit", "dot", "any"];
const CLEAR = { both: 0.3, clear: 0.7, boss: 0 };
const aim = ref<{ damage: string; style: string; fight: keyof typeof CLEAR }>({
  damage: "auto",
  style: "auto",
  fight: "both",
  ...JSON.parse(localStorage.getItem("advisor-aim") ?? "{}"),
});
watch(aim, (v) => localStorage.setItem("advisor-aim", JSON.stringify(v)), { deep: true });
const advice = ref<BuildAdvice | null>(null);
const busy = ref(false);
const error = ref<string | null>(null);
const msg = ref<string | null>(null);
const canUndo = ref(false);
const fmtN = (n: number) => Math.round(n).toLocaleString();
const slotName = (s: string) => t.scSlots[s] ?? s;

// Build khác được nhập: lời khuyên cũ không còn đúng.
// Riêng lần đổi do bấm áp dụng thì giữ lại, để còn xem phần trang bị.
const applied = ref(false);
let applying = false;
watch(() => props.build, () => {
  if (applying) applying = false;
  else advice.value = null;
});

async function run<T>(f: () => Promise<T>, done: string | null = null): Promise<T | undefined> {
  busy.value = true;
  error.value = null;
  msg.value = null;
  try {
    const r = await f();
    msg.value = done;
    return r;
  } catch (e) {
    error.value = String(e);
  } finally {
    busy.value = false;
  }
}
async function advise() {
  advice.value = null;
  applied.value = false;
  const r = await run(() => invoke<BuildAdvice>("build_advise", {
      goal: goal.value,
      aim: { damage: aim.value.damage, style: aim.value.style, clear: CLEAR[aim.value.fight] },
    }));
  if (r) {
    advice.value = r;
    canUndo.value = r.can_undo;
  }
}
const apply = async () => {
  applying = true;
  await run(() => invoke("build_tweak_apply"), t.adApplied);
  if (error.value) applying = false;
  else canUndo.value = applied.value = true;
};
const undo = async () => {
  await run(() => invoke("build_tweak_undo"), t.twUndone);
  if (!error.value) canUndo.value = false;
};
const copy = () => run(async () => navigator.clipboard.writeText(await invoke<string>("build_tweak_code")), t.twCodeCopied);

// Nhân vật trong Client.txt đã lên level cao hơn build đã nhập từ 5 trở lên: nhắc nhập lại.
const stale = computed(() => (props.nowLevel && props.nowLevel >= props.build.level + 5 ? { built: props.build.level, now: props.nowLevel } : null));

function findingText(x: ScoreSuggestion): string | null {
  switch (x.kind) {
    case "resist":
      return t.scResist(t.scEl[x.element], Math.round(x.value), Math.round(x.missing));
    case "chaos":
      return t.scChaos(Math.round(x.value), Math.round(x.target));
    case "weak_hit":
      return t.scWeakHit(t.scEl[x.damage] ?? x.damage, fmtN(x.value), fmtN(x.average));
    case "mana":
      return t.scMana(x.cost.toFixed(0), x.supply.toFixed(0));
    case "spirit":
      return t.scSpirit(Math.round(x.over));
    case "attribute":
      return t.scAttrLine(t.scAttr[x.attr], Math.round(x.have), Math.round(x.need));
    case "recovery":
      return t.scRecovery;
    case "empty_slot":
      return t.scEmpty(slotName(x.slot));
    default:
      return null;
  }
}
const findings = computed(() => {
  const a = advice.value;
  if (!a) return [];
  const out = a.findings.map(findingText).filter((x): x is string => !!x);
  if (a.unspent > 0) out.push(t.adUnspent(a.unspent));
  if (a.ascendancy_spent < a.ascendancy_expected) out.push(t.adAscendancy(a.ascendancy_spent, a.ascendancy_expected));
  if (a.gem_level < a.gem_level_max) out.push(t.adGemCap(a.skill, a.gem_level_max));
  return out;
});

const pct = (n: number) => `${Math.round(100 * n)}%`;
/** "Chaos 78%, Lightning 22%": các hệ chiếm từ 5% DPS. */
const shareText = (s: AdviceStats) =>
  Object.entries(s.shares)
    .filter(([, v]) => v >= 0.05)
    .sort((a, b) => b[1] - a[1])
    .map(([k, v]) => `${t.adTypes[k]} ${pct(v)}`)
    .join(", ");
// Hướng đang theo, và cảnh báo khi hướng người chơi chọn khác xa build hiện tại.
const direction = computed(() => {
  const a = advice.value;
  if (!a) return null;
  const { type, style } = a.direction;
  const kept = [type && t.adTypes[type], style && t.adStyles[style]].filter(Boolean).join(", ");
  const warn: string[] = [];
  if (type && (a.before.shares[type] ?? 0) < 0.4) warn.push(t.adOffType(t.adTypes[type], pct(a.before.shares[type] ?? 0)));
  if (style === "crit" && a.before.crit < 30) warn.push(t.adLowCrit(Math.round(a.before.crit)));
  if (style === "dot" && a.before.dot < 0.3) warn.push(t.adLowDot(pct(a.before.dot)));
  return { now: t.adSeen(shareText(a.before), Math.round(a.before.crit), pct(a.before.dot)), kept: kept ? t.adKept(kept) : t.adNoKept, warn };
});
// Hướng trong danh mục mà build đang theo, gom theo nhóm.
const archetypes = computed(() => {
  const list = (advice.value?.archetypes ?? []).filter((a) => a.info);
  return (["delivery", "mechanic", "defence", "stacking"] as const)
    .map((group) => ({ group, items: list.filter((a) => a.info!.group === group).map((a) => ({ ...a.info![lang.value], id: a.id, nodes: a.nodes, pob: a.info!.pob })) }))
    .filter((g) => g.items.length);
});
const clearText = (s: AdviceStats) => {
  const b = advice.value!.before.clear;
  const p = b > 0 ? Math.round((100 * (s.clear - b)) / b) : 0;
  return p === 0 ? "=" : `${p > 0 ? "+" : ""}${p}%`;
};

const GROUPS: { id: string; kinds: AdviceStep["kind"][] }[] = [
  { id: "gem", kinds: ["gem_level", "gem_quality", "support", "support_add"] },
  { id: "passive", kinds: ["passive"] },
  { id: "skill", kinds: ["aura", "skill"] },
];
const groups = computed(() => {
  const a = advice.value;
  if (!a) return [];
  const rows = a.steps.map((step, i) => ({ step, delta: delta(i ? a.steps[i - 1].after : a.before, step.after) }));
  return GROUPS.map((g) => ({ id: g.id, rows: rows.filter((r) => g.kinds.includes(r.step.kind)) })).filter((g) => g.rows.length);
});
/** Node trùng tên thì gộp: "Attack Damage ×2". */
function names(l: string[]): string {
  return [...new Set(l)].map((n) => {
    const k = l.filter((x) => x === n).length;
    return k > 1 ? `${n} ×${k}` : n;
  }).join(", ");
}
function stepText(x: AdviceStep): string {
  switch (x.kind) {
    case "gem_level":
      return t.adGemLevel(x.gem, x.from, x.to);
    case "gem_quality":
      return t.adGemQuality(x.gem, x.from, x.to);
    case "support":
      return t.adSupport(x.from, x.to);
    case "support_add":
      return t.adSupportAdd(x.to);
    case "passive":
      return x.remove.length ? t.adPassive(names(x.add), names(x.remove)) : t.adPassiveAdd(names(x.add));
    case "aura":
      return t.adAura(x.to, Math.round(x.spirit));
    case "skill":
      return t.adSkill(x.to, t.labRole[x.role] ?? x.role);
  }
}
function delta(a: AdviceStats, b: AdviceStats) {
  const out: { label: string; text: string; good: boolean }[] = [];
  for (const [label, x, y] of [["DPS", a.dps, b.dps], [t.adHit, a.hit, b.hit], [t.adMana, a.uptime, b.uptime], [t.adClear, a.clear, b.clear], [t.adCrit, a.crit, b.crit]] as [string, number, number][]) {
    const p = x > 0 ? (100 * (y - x)) / x : 0;
    if (Math.abs(p) >= 0.5) out.push({ label, text: `${p > 0 ? "+" : ""}${p.toFixed(0)}%`, good: p > 0 });
  }
  const lack = Math.round(a.attribute_lack - b.attribute_lack);
  if (lack) out.push({ label: t.adLack, text: `${lack > 0 ? "-" : "+"}${Math.abs(lack)}`, good: lack > 0 });
  return out;
}
// Vì sao một ô được giữ nguyên.
const kept = computed(() => {
  const a = advice.value;
  if (!a) return [];
  const change = new Set(a.gear.map((g) => g.slot));
  return a.slots
    .filter((s) => !change.has(s.slot) && s.item)
    .map((s) => ({ ...s, note: s.rarity === "UNIQUE" ? (s.gain > 0.1 ? t.adUniqueWeak : t.adUnique) : t.adFine }));
});
const summary = computed(() => {
  const a = advice.value;
  return a ? [{ label: t.adNow, s: a.before }, ...(a.steps.length ? [{ label: t.adAfterFree, s: a.after_free }] : []), ...(a.gear.length ? [{ label: t.adAfterGear, s: a.after }] : [])] : [];
});
</script>

<template>
  <section class="card wide advisor">
    <h3>{{ t.ad }}</h3>
    <p class="quiet small">{{ t.adHint }}</p>
    <div class="tabs">
      <label>{{ t.swGoal }}
        <select v-model="goal">
          <option v-for="g in ['balanced', 'offence', 'defence']" :key="g" :value="g">{{ t.swGoals[g] }}</option>
        </select>
      </label>
      <label>{{ t.adDamage }}
        <select v-model="aim.damage"><option v-for="d in DAMAGE" :key="d" :value="d">{{ t.adTypes[d] }}</option></select>
      </label>
      <label>{{ t.adStyle }}
        <select v-model="aim.style"><option v-for="d in STYLE" :key="d" :value="d">{{ t.adStyles[d] }}</option></select>
      </label>
      <label>{{ t.adFight }}
        <select v-model="aim.fight"><option v-for="d in Object.keys(CLEAR)" :key="d" :value="d">{{ t.adFights[d] }}</option></select>
      </label>
      <button class="primary" :disabled="!engReady || busy" @click="advise">{{ busy && !advice ? t.adRunning : t.adRun }}</button>
      <button v-if="canUndo" :disabled="busy" @click="undo">{{ t.twUndo }}</button>
    </div>
    <p v-if="!engReady" class="quiet small">{{ t.engNeed }}</p>
    <p v-if="error" class="error small">{{ error }}</p>
    <p v-if="msg" class="small up">✓ {{ msg }}</p>
    <p v-if="stale" class="small warn">{{ t.scStale(stale.built, stale.now) }}</p>
    <template v-if="advice">
      <p v-if="advice.impale" class="small warn">{{ t.adImpale }}</p>
      <template v-if="direction">
        <p class="small">{{ direction.now }} {{ direction.kept }}</p>
        <p v-for="w in direction.warn" :key="w" class="small warn">{{ w }}</p>
      </template>
      <details v-if="archetypes.length" open class="ad-arch small">
        <summary><strong>{{ t.adArch }}</strong> {{ archetypes.flatMap((g) => g.items.map((i) => i.name)).join(", ") }}</summary>
        <template v-for="g in archetypes" :key="g.group">
          <p class="quiet">{{ t.adArchGroups[g.group] }}</p>
          <ul class="ad-list">
            <li v-for="a in g.items" :key="a.id">
              <strong>{{ a.name }}</strong><span v-if="a.nodes" class="quiet"> ({{ t.adArchNodes(a.nodes) }})</span>: {{ t.adWant }} {{ a.want }}.
              <template v-if="a.avoid">{{ t.adAvoid }} {{ a.avoid }}. </template>
              <span v-if="a.pob" class="warn">{{ a.pob === "none" ? t.adPobNone : t.adPobPart }}</span>
            </li>
          </ul>
        </template>
      </details>
      <table class="ad-sum small">
        <thead><tr><th>{{ advice.skill }}</th><th>DPS</th><th>{{ t.adClearCol }}</th><th>{{ t.adCritCol }}</th><th>EHP</th><th>{{ t.stLife }}</th><th>{{ t.stEs }}</th><th>{{ t.stRes }}</th></tr></thead>
        <tbody>
          <tr v-for="r in summary" :key="r.label">
            <td>{{ r.label }}</td><td class="accent">{{ fmtN(r.s.dps) }}</td><td>{{ clearText(r.s) }}</td><td>{{ Math.round(r.s.crit) }}%</td><td>{{ fmtN(r.s.ehp) }}</td><td>{{ fmtN(r.s.life) }}</td><td>{{ fmtN(r.s.energy_shield) }}</td>
            <td>{{ r.s.fire }} / {{ r.s.cold }} / {{ r.s.lightning }} / {{ r.s.chaos }}</td>
          </tr>
        </tbody>
      </table>
      <p class="quiet small">{{ t.adClearHint }}</p>
      <h4>{{ t.adWeak }}</h4>
      <ul v-if="findings.length" class="ad-list small"><li v-for="f in findings" :key="f">{{ f }}</li></ul>
      <p v-else class="quiet small">{{ t.adNoWeak }}</p>
      <h4>{{ t.adChange }}</h4>
      <p v-if="!advice.steps.length" class="quiet small">{{ t.adNoChange }}</p>
      <template v-for="g in groups" :key="g.id">
        <p class="small"><strong>{{ t.adGroups[g.id] }}</strong></p>
        <ol class="ad-list small">
          <li v-for="(r, i) in g.rows" :key="i">
            {{ stepText(r.step) }}
            <span v-for="d in r.delta" :key="d.label" :class="['ad-d', d.good ? 'up' : 'down']">{{ d.label }} {{ d.text }}</span>
          </li>
        </ol>
      </template>
      <p v-if="advice.unmeasured.length" class="quiet small">{{ t.adUnmeasured(advice.unmeasured.join(", ")) }}</p>
      <div v-if="!applied" class="tabs">
        <button v-if="advice.steps.length" class="primary" :disabled="busy" @click="apply">{{ t.adApply }}</button>
        <button :disabled="busy" @click="copy">{{ t.adCode }}</button>
      </div>
      <p v-if="advice.steps.length" class="quiet small">{{ t.twRespec }}</p>
      <h4>{{ t.adGear }}</h4>
      <p v-if="!advice.gear.length" class="quiet small">{{ t.adNoGear }}</p>
      <template v-else>
        <p class="quiet small">{{ t.adGearHint }}</p>
        <GearList :gear="advice.gear" :level="advice.level" :store-key="null" />
      </template>
      <template v-if="kept.length">
        <p class="small"><strong>{{ t.adKeep }}</strong></p>
        <ul class="ad-list small"><li v-for="s in kept" :key="s.slot">{{ slotName(s.slot) }}: {{ s.item }}. <span class="quiet">{{ s.note }}</span></li></ul>
      </template>
    </template>
  </section>
</template>

<style scoped>
.tabs { display: flex; gap: 12px; flex-wrap: wrap; align-items: flex-end; margin: 8px 0; }
.up { color: var(--good); }
.down { color: var(--bad); }
.warn, .accent { color: var(--accent); }
.error { color: var(--bad); }
</style>
