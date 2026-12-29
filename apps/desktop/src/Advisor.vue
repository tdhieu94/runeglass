<script setup lang="ts">
// Cố vấn: xem build người chơi đang dùng, nói chỗ yếu, thứ nên đổi và món nên mua.
// Path of Building thử trên bản sao; build đã lưu chỉ đổi khi bấm áp dụng.
import { computed, ref, watch } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { lang, t } from "./i18n";
import FollowPick from "./FollowPick.vue";
import GearList from "./GearList.vue";
import { cleanLine } from "./guideItem";
import Hint from "./Hint.vue";
import AssumeNote from "./AssumeNote.vue";
import CycleNote from "./CycleNote.vue";
import Icon from "./Icon.vue";
import ResultDelta from "./ResultDelta.vue";
import WhyNote from "./WhyNote.vue";
import { fmtPrice } from "./money";
import { currentStage } from "./guideBook";
import { BOSSES, DAMAGE, FIGHTS, GOALS, STYLE, bossNames, emotionText, flaskNotes, flaskText, flaskWhy, gearSlot, hitText, itemDelta, keptText, packsText, purposeNames, resultRows, sameStats, sharePct, statDelta } from "./buildAim";
import type { AdviceRunes, AdviceStats, AdviceStep, BuildAdvice, BuildAim, BuildAxis, Finding, FlaskPick, GearWants, GuideState, PobBuild, Trade } from "./types";

const props = defineProps<{ build: PobBuild; engReady: boolean; guide: GuideState | null; save: () => Promise<void> }>();
// Hướng build nằm trong cài đặt: "Hợp build?" khi Ctrl+D cũng đọc từ đó.
const aim = defineModel<BuildAim>("aim", { required: true });
const FIELDS: { key: keyof BuildAim; values: string[]; label: () => string; names: () => Record<string, string> }[] = [
  { key: "goal", values: GOALS, label: () => t.adGoal, names: () => t.adGoals },
  { key: "damage", values: DAMAGE, label: () => t.adDamage, names: () => t.adTypes },
  { key: "style", values: STYLE, label: () => t.adStyle, names: () => t.adStyles },
  { key: "fight", values: FIGHTS, label: () => t.adFight, names: () => t.adFights },
  { key: "boss", values: BOSSES, label: () => t.adBoss, names: bossNames },
];
const advice = ref<BuildAdvice | null>(null);
// Lời khuyên chia bốn phần: đổi ngay không tốn tiền, đồ cần tìm, đánh đổi để tự chọn, và vì sao.
const part = ref<"free" | "gear" | "trade" | "why">("free");
const busy = ref(false);
const error = ref<string | null>(null);
const msg = ref<string | null>(null);
const canUndo = ref(false);
const fmtN = (n: number) => Math.round(n).toLocaleString();

// Build khác được nhập: lời khuyên cũ không còn đúng.
// Riêng lần đổi do bấm áp dụng thì giữ lại, để còn xem phần trang bị.
const applied = ref(false);
let applying = false;
watch(() => props.build, () => {
  if (applying) applying = false;
  else advice.value = null;
  loadWants();
});
// Đồ đang tìm từ lần xem trước: còn lại sau khi mở lại app hoặc đã mặc bớt vài món.
const wants = ref<GearWants | null>(null);
async function loadWants() {
  wants.value = await invoke<GearWants | null>("build_wants").catch(() => null);
}
loadWants();
// Đổi "Build đang theo" cũng vậy.
watch(() => [props.guide?.follow, props.guide?.saved_book, props.guide?.saved_plan].join("|"), () => {
  advice.value = null;
  loadWants();
});
// Đổi hướng thì lời khuyên cũ không còn đúng.
// Phần tính đọc hướng từ cài đặt đã lưu, nên phải lưu xong mới xem tiếp.
let saving = Promise.resolve();
async function changeAim(key: keyof BuildAim, value: string) {
  aim.value = { ...aim.value, [key]: value };
  advice.value = null;
  saving = props.save();
  await saving;
  await loadWants();
}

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
  const r = await run(async () => {
    await saving;
    return invoke<BuildAdvice>("build_advise", { stage: currentStage(props.guide) });
  });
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
const stale = computed(() => {
  const now = props.guide?.character?.level;
  return now && now >= props.build.level + 5 ? { built: props.build.level, now } : null;
});

function findingText(x: Finding): string {
  switch (x.kind) {
    case "resist":
      return t.scResist(t.scEl[x.element], Math.round(x.value), Math.round(x.missing));
    case "mana":
      return `${t.scMana(x.cost.toFixed(0), x.supply.toFixed(0), sharePct(x.bare), sharePct(x.uptime))} ${flaskText("Mana", x)}`;
    case "life":
      return `${t.scLife(x.cost.toFixed(0), x.supply.toFixed(0), sharePct(x.bare), sharePct(x.uptime))} ${flaskText("Life", x)}`;
    case "spirit":
      return t.scSpirit(Math.round(x.over));
    case "attribute":
      return t.scAttrLine(t.scAttr[x.attr], Math.round(x.have), Math.round(x.need));
    case "recovery":
      return t.scRecovery;
    case "empty_slot":
      return t.scEmpty(gearSlot(x.slot));
  }
}
const findings = computed(() => {
  const a = advice.value;
  if (!a) return [];
  const out = a.findings.map(findingText);
  if (a.unspent > 0) out.push(t.adUnspent(a.unspent));
  if (a.ascendancy_spent < a.ascendancy_expected) out.push(t.adAscendancy(a.ascendancy_spent, a.ascendancy_expected));
  const g = a.gem_next;
  if (g) out.push(t.adGemCap(a.skill, a.gem_level_max, gainPct(g.dps_gain), Math.round(g.cost_from), Math.round(g.cost_to), Math.round(g.lack)));
  return out;
});

/** Hai số chưa có mốc nào có nguồn để gọi là yếu hay đủ: chỉ nêu, không xếp vào chỗ yếu. */
const numbers = computed(() => {
  const s = advice.value?.before;
  if (!s) return [];
  return [t.scLowHit(hitText(s.result)), t.scChaos(s.result.hits.Chaos === null ? t.rsImmune : `${Math.round(s.chaos)}%`)];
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
  const kept = keptText(a.direction);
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
/** Đòn lớn nhất chịu được của năm hệ, cùng thứ tự với đầu cột `rsHits`. */
const hitsText = (s: AdviceStats) => ["Physical", "Fire", "Cold", "Lightning", "Chaos"].map((e) => {
  const v = s.result.hits[e];
  return v === null ? t.rsImmune : fmtN(v ?? 0);
}).join(" / ");

const GROUPS: { id: string; kinds: AdviceStep["kind"][] }[] = [
  { id: "gem", kinds: ["gem_level", "gem_quality", "support", "support_add"] },
  { id: "passive", kinds: ["passive"] },
  { id: "skill", kinds: ["aura", "skill"] },
];
const rowsOf = (steps: AdviceStep[], from: AdviceStats) => steps.map((step, i) => {
  const was = i ? steps[i - 1].after : from;
  return { step, a: was.result, b: step.after.result, delta: statDelta(was, step.after), same: sameStats(was, step.after) };
});
const groups = computed(() => {
  const a = advice.value;
  if (!a) return [];
  const rows = rowsOf(a.steps, a.before);
  // Đi theo đích thì giữ đúng thứ tự nên làm, không chia nhóm.
  if (a.toward) return rows.length ? [{ id: "toward", rows }] : [];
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
      return t.adSupportAdd(x.to, x.socket);
    case "passive":
      return x.remove.length ? t.adPassive(names(x.add), names(x.remove)) : t.adPassiveAdd(names(x.add));
    case "aura":
      return t.adAura(x.to, Math.round(x.spirit));
    case "skill":
      return t.adSkill(x.to, t.labRole[x.role] ?? x.role);
  }
}
const offRows = computed(() => (advice.value?.off_from ? rowsOf(advice.value.off_dest, advice.value.off_from) : []));
// Sau các bước trên, build còn cách đích những gì.
const left = computed(() => {
  const x = advice.value?.toward;
  if (!x) return [];
  const out: string[] = [];
  if (!x.same_skill) out.push(t.twdSkill(advice.value!.skill));
  if (x.later.length) out.push(t.twdLater(x.later.map((l) => `${l.name} (${t.twdWhy[l.why](l.with ?? "")})`).join(", ")));
  if (x.nodes_left) out.push(t.twdNodes(x.nodes_left));
  if (x.skills.length) out.push(t.twdMissing(x.skills.join(", ")));
  if (x.ascendancy.length) out.push(t.twdAsc(x.ascendancy.join(", ")));
  return out;
});
// Đồ đích dùng: unique thì nêu riêng, ô còn lại ghi kèm dòng đích cần vào thẻ đồ nên tìm.
const pouch = (slot: string) => slot === "Flask" || slot === "Charm";
const goalUniques = computed(() => (advice.value?.toward?.items ?? []).filter((i) => i.unique && !pouch(i.slot)).map((i) => ({
  slot: i.slot,
  name: i.unique!,
  worn: !!advice.value!.slots.find((s) => s.slot === i.slot)?.item?.toLowerCase().startsWith(i.unique!.toLowerCase()),
})));
const goalNotes = computed(() => Object.fromEntries(
  (advice.value?.toward?.items ?? []).filter((i) => !i.unique && !pouch(i.slot)).map((i) => [i.slot, `${t.gcTitle(advice.value!.dest_name!)}: ${[i.base, ...i.lines.map(cleanLine)].filter(Boolean).join("; ")}`]),
));

// Rune nên gắn: ô nào đổi, giá, và rune khác để chọn theo giá.
function namedPrice(name: string) {
  const p = advice.value?.prices[name];
  if (!p) return "";
  return p.value < 1 && p.secondary_value !== null ? ` (${fmtPrice(p.secondary_value)} ${p.secondary})` : ` (${fmtPrice(p.value)} ${p.primary})`;
}
const gainPct = (v: number) => `${v > 0 ? "+" : ""}${Math.round(100 * v)}%`;
const runeView = (list: AdviceRunes[]) => list.map((r) => ({
  ...r,
  picks: r.runes.flatMap((to, i) => {
    const from = r.now[i];
    if (to === from) return [];
    const name = to + namedPrice(to);
    return [from === "None" ? name : t.adRuneSwap(from, name)];
  }),
  other: r.others.map((o) => o.name + namedPrice(o.name)).join(", "),
}));
const runeRows = computed(() => runeView(advice.value?.runes ?? []));
const runeNow = computed(() => runeView(advice.value?.runes_now ?? []));
// Notable gắn lên dây chuyền. Một công thức có thể cần hai phần cùng một emotion.
const instil = computed(() => {
  const i = advice.value?.instil;
  return (i?.picks ?? []).map((p) => ({
    ...p,
    need: emotionText(p.emotions, namedPrice),
    a: i!.base.result,
    b: p.after.result,
    delta: itemDelta(i!.base, p.after),
  }));
});
const notices = computed(() => (advice.value?.notices ?? []).map((n) => n.kind === "idle" ? t.adIdle(n.name, n.need, Math.round(n.spirit)) : t.adRage(n.from === "item" ? `${gearSlot(n.slot, n.place)}: ${n.name}` : (t.adRageFrom[n.from] ?? ((name: string) => name))(n.name, n.slot), n.line)));

const uniqueNotes = computed(() => Object.fromEntries(
  (advice.value?.uniques ?? []).map((u) => [u.slot, [u.variants && t.adUniqueVariants, u.unmeasured.length && t.adUniqueUnknown(u.unmeasured.join("; "))].filter(Boolean).join(" ")]),
));
// Flask và charm: chấm theo quy tắc, nên lý do ghi ngay trên thẻ.
const flaskKept = computed(() => (advice.value?.flasks?.kept ?? []).map((k) => ({ ...k, note: flaskWhy({ why: k.why, value: null, now: null, new: null }) })));
const goalPouch = computed(() => (advice.value?.toward?.items ?? []).filter((i) => pouch(i.slot)).map((i) => i.unique ?? i.base).filter(Boolean).join(", "));

// Đánh đổi: gom theo mặt được lợi. Unique đã nêu ở phần trang bị thì không nhắc lại.
const AXES: BuildAxis[] = ["dps", "clear", "hit"];
function tradeText(x: Trade): string {
  if (x.kind === "support") return t.trSupport(x.from!, x.name);
  if (x.kind === "pair") return `${gearSlot(x.slot!, x.place)}: ${x.name} + ${t.trNode(t.trKinds.keystone, x.with!, x.points, names(x.remove))}`;
  if (x.kind === "unique" || x.kind === "rare") return `${gearSlot(x.slot!, x.place)}: ${x.name}${x.from ? ` (${t.trReplaces(x.from)})` : ""}`;
  if (x.kind === "anoint") return t.trAnoint(x.name);
  return t.trNode(t.trKinds[x.kind], x.name, x.points, names(x.remove));
}
const trades = computed(() => {
  const a = advice.value;
  if (!a?.trades) return [];
  const { picks, base, close_base } = a.trades;
  const listed = new Set(a.uniques.map((u) => u.name));
  return AXES.map((axis) => ({
    axis,
    rows: picks.filter((x) => x.axis === axis && !listed.has(x.name)).map((x) => ({
      a: (x.before ?? (x.kind === "support" ? close_base ?? base : base)).result,
      b: x.after.result,
      // Hai ô nhẫn có thể cùng loại nhẫn: thiếu ô thì trùng khoá.
      key: `${x.kind}|${x.slot ?? ""}|${x.name}|${x.with ?? ""}`,
      // Món đồ đo sau khi đã theo các lời khuyên khác, nên ghi thêm số của build đang mang.
      now: x.slot ? t.trNow(resultRows(a.before.result, a.before.result).map((r) => `${r.label} ${r.to}`).join(", ")) : "",
      text: tradeText(x),
      reason: x.reason,
      lines: [...x.lines, ...x.with_lines].join("; "),
      swap: [x.gets.length && t.trGets(purposeNames(x.gets)), x.gives.length && t.trGives(purposeNames(x.gives))].filter(Boolean).join(" "),
      note: [x.variants && t.adUniqueVariants, x.unmeasured.length && t.adUniqueUnknown(x.unmeasured.join("; ")), ...x.broken.map((b) => t.fitBroken[b])].filter(Boolean).join(" "),
      how: x.kind === "support" && close_base ? t.trClose : "",
      delta: x.kind === "support" ? statDelta(close_base ?? base, x.after) : itemDelta(x.before ?? base, x.after),
    })),
  })).filter((g) => g.rows.length);
});
const skillFixes = computed(() => (advice.value?.trades?.skills ?? []).map((s) => ({
  ...s,
  text: `${s.skill}: ${t.trSupport(s.from, s.to)}`,
  a: s.before.result,
  b: s.after.result,
  how: t.trOwn(s.skill),
  delta: statDelta(s.before, s.after),
})));
const keyRows = computed(() => (advice.value?.trades?.keys ?? []).map((k) => ({
  ...k,
  label: k.slot ? gearSlot(k.slot, k.place) : t.trKinds[k.kind],
  text: t.trLoss(t.trAxisShort[k.axis]),
})));

// Vì sao một ô được giữ nguyên.
const kept = computed(() => {
  const a = advice.value;
  if (!a) return [];
  const change = new Set(a.gear.map((g) => g.slot));
  const mixed = new Set(a.trades?.picks.filter((x) => x.kind === "rare").map((x) => x.slot));
  return a.slots
    .filter((s) => !change.has(s.slot) && s.item)
    .map((s) => ({ ...s, note: s.rarity === "UNIQUE" ? (s.better ? t.adUniqueWeak : t.adUnique) : mixed.has(s.slot) ? t.adFineTrade : t.adFine }));
});
const summary = computed(() => {
  const a = advice.value;
  return a ? [{ label: t.adNow, s: a.before }, ...(a.steps.length ? [{ label: t.adAfterFree, s: a.after_free }] : []), ...(a.gear.length || a.runes.length ? [{ label: t.adAfterGear, s: a.after }] : [])] : [];
});
</script>

<template>
  <section class="advisor">
    <FollowPick v-if="guide" :guide="guide" />
    <div class="tabs aim">
      <label v-for="f in FIELDS" :key="f.key">{{ f.label() }}
        <select :value="aim[f.key]" @change="changeAim(f.key, ($event.target as HTMLSelectElement).value)">
          <option v-for="v in f.values" :key="v" :value="v">{{ f.names()[v] }}</option>
        </select>
      </label>
      <button class="primary" :disabled="!engReady || busy" @click="advise">{{ busy && !advice ? t.adRunning : t.adRun }}</button>
      <button v-if="canUndo" :disabled="busy" @click="undo">{{ t.twUndo }}</button>
      <Hint :text="`${t.adHint} ${t.adShared}`" />
    </div>
    <p v-if="error" class="error small">{{ error }}</p>
    <p v-if="msg" class="small up"><Icon name="check" /> {{ msg }}</p>
    <p v-if="stale" class="small warn">{{ t.scStale(stale.built, stale.now) }}</p>
    <template v-if="advice">
      <p v-if="advice.cut.length" class="small warn">{{ t.adCut(advice.cut.map((c) => t.adCutStage[c]).join(", ")) }}</p>
      <table class="ad-sum small">
        <thead><tr><th>{{ advice.skill }}<Hint :text="t.rsHint" /></th><th>{{ advice.before.result.each_minion ? t.rsBossEach : t.rsBoss }}</th><th>{{ t.rsHit }}</th><th>{{ t.rsPacks }}</th><th>{{ t.rsEvade }}</th><th>{{ t.rsBlock }}</th><th>EHP</th></tr></thead>
        <tbody>
          <tr v-for="r in summary" :key="r.label">
            <td>{{ r.label }}</td>
            <td><span class="accent">{{ fmtN(r.s.result.boss) }}</span><div v-if="fmtN(r.s.result.boss_bare) !== fmtN(r.s.result.boss)" class="quiet">{{ t.rsBare(fmtN(r.s.result.boss_bare)) }}</div></td>
            <td class="accent">{{ hitText(r.s.result) }}</td><td class="accent">{{ packsText(r.s.result) }}</td>
            <td>{{ Math.round(r.s.result.evade) }}%</td><td>{{ Math.round(r.s.result.block) }}%</td><td>{{ fmtN(r.s.result.ehp) }}</td>
          </tr>
        </tbody>
      </table>
      <table class="ad-sum small">
        <thead><tr><th>Path of Building</th><th>DPS</th><th v-if="advice.before.cycle">{{ t.stCycle }}</th><th>{{ t.adCritCol }}</th><th>{{ t.stLife }}</th><th>{{ t.stEs }}</th><th>{{ t.stRes }}</th><th>{{ t.rsHits }}</th></tr></thead>
        <tbody>
          <tr v-for="r in summary" :key="r.label">
            <td>{{ r.label }}</td><td>{{ fmtN(r.s.dps) }}</td><td v-if="advice.before.cycle">{{ fmtN(r.s.cycle) }}</td><td>{{ Math.round(r.s.crit) }}%</td><td>{{ fmtN(r.s.life) }}</td><td>{{ fmtN(r.s.energy_shield) }}</td>
            <td>{{ r.s.fire }} / {{ r.s.cold }} / {{ r.s.lightning }} / {{ r.s.chaos }}</td><td>{{ hitsText(r.s) }}</td>
          </tr>
        </tbody>
      </table>
      <CycleNote :cycle="advice.cycle" :ambush="advice.ambush" />
      <AssumeNote :assumes="advice.assumes" />
      <details v-if="advice.uncounted.length" class="small">
        <summary>{{ t.adUncounted(advice.uncounted.length) }}<Hint :text="t.adUncountedHint" /></summary>
        <ul class="ad-list small"><li v-for="u in advice.uncounted" :key="u.kind + u.name + u.off">{{ u.name }}: <span class="quiet">{{ u.lines.join("; ") }}</span><template v-if="u.off"> {{ t.adSwitchedOff }}</template></li></ul>
      </details>
      <div class="views" role="tablist">
        <button role="tab" :aria-selected="part === 'free'" :class="{ on: part === 'free' }" @click="part = 'free'">{{ t.adChange }}</button>
        <button role="tab" :aria-selected="part === 'gear'" :class="{ on: part === 'gear' }" @click="part = 'gear'">{{ t.adGear }}</button>
        <button v-if="advice.trades" role="tab" :aria-selected="part === 'trade'" :class="{ on: part === 'trade' }" @click="part = 'trade'">{{ t.trTab }}</button>
        <button role="tab" :aria-selected="part === 'why'" :class="{ on: part === 'why' }" @click="part = 'why'">{{ t.adWeak }}</button>
      </div>
      <div v-show="part === 'free'">
      <p v-if="advice.toward && advice.steps.length" class="small">{{ t.twdTitle(advice.dest_name!) }}<Hint :text="t.twdHint" /></p>
      <ul v-if="notices.length" class="ad-list"><li v-for="n in notices" :key="n" class="warn">{{ n }}</li></ul>
      <template v-if="runeNow.length">
        <h4>{{ t.adRunesNow }}</h4>
        <ol class="steps">
          <li v-for="r in runeNow" :key="r.slot">
            <div>
              <div>{{ gearSlot(r.slot) }}: {{ r.picks.join(", ") }}</div>
              <div class="quiet small">{{ t.adRuneLines }}: {{ r.lines.join("; ") }}</div>
              <div v-if="r.other" class="quiet small">{{ t.adRuneOther }}: {{ r.other }}</div>
              <WhyNote :reason="r.reason" :tested="advice.tested" />
            </div>
            <ResultDelta :a="r.results.before" :b="r.results.after" />
          </li>
        </ol>
      </template>
      <p v-if="!advice.steps.length && !advice.toward && !advice.cut.length" class="quiet small">{{ t.adNoChange }}</p>
      <p v-else-if="!advice.steps.length && advice.toward?.same_skill && !advice.toward.nodes_left" class="quiet small">{{ t.twdDone }}</p>
      <template v-for="g in groups" :key="g.id">
        <h4 v-if="!advice.toward">{{ t.adGroups[g.id] }}</h4>
        <ol class="steps">
          <li v-for="(r, i) in g.rows" :key="i">
            <div>
              <div>{{ stepText(r.step) }}</div>
              <WhyNote :reason="r.step.reason" :tested="advice.tested" :held="r.step.kind === 'support' ? 'right' : 'gain'" />
            </div>
            <span v-if="advice.toward && r.same" class="quiet small">{{ t.twdNoDelta }}</span>
            <ResultDelta v-else :a="r.a" :b="r.b" :chips="r.delta" />
          </li>
        </ol>
      </template>
      <details v-if="advice.spare" class="small">
        <summary>{{ t.adSpare(Math.round(advice.spare.free), advice.spare.options.length) }}<Hint :text="t.adSpareHint" /></summary>
        <ul class="ad-list small"><li v-for="s in advice.spare.options" :key="s.name">{{ s.name }} ({{ Math.round(s.spirit) }}): <span class="quiet">{{ s.text }}</span></li></ul>
      </details>
      <template v-if="left.length">
        <h4>{{ t.twdLeft }}</h4>
        <ul class="ad-list small"><li v-for="l in left" :key="l">{{ l }}</li></ul>
      </template>
      <p v-if="advice.unmeasured.length" class="quiet small">{{ t.adUnmeasured(advice.unmeasured.join(", ")) }}</p>
      <p v-if="advice.kept_nodes.length" class="quiet small">{{ t.adKeptNodes(advice.kept_nodes.join(", ")) }}</p>
      <div v-if="!applied" class="tabs">
        <button v-if="advice.steps.length" class="primary" :disabled="busy" @click="apply">{{ t.adApply }}</button>
        <button :disabled="busy" @click="copy">{{ t.adCode }}</button>
      </div>
      <p v-if="advice.steps.length" class="quiet small">{{ t.twRespec }}</p>
      <template v-if="offRows.length">
        <h4>{{ t.twdOff }}<Hint :text="t.twdOffHint" /></h4>
        <ol class="steps">
          <li v-for="(r, i) in offRows" :key="i">
            <div>
              <div>{{ stepText(r.step) }}</div>
              <WhyNote :reason="r.step.reason" :tested="advice.tested" :held="r.step.kind === 'support' ? 'right' : 'gain'" />
            </div>
            <ResultDelta :a="r.a" :b="r.b" :chips="r.delta" />
          </li>
        </ol>
      </template>
      </div>
      <div v-show="part === 'gear'">
        <template v-if="goalUniques.length">
          <h4>{{ t.twdUniques }}</h4>
          <ul class="ad-list small"><li v-for="u in goalUniques" :key="u.slot">{{ gearSlot(u.slot) }}: <span class="rarity-unique">{{ u.name }}</span> <span :class="u.worn ? 'up' : 'quiet'">{{ u.worn ? t.twdWorn : t.twdNotWorn }}</span></li></ul>
        </template>
        <p v-if="advice.gear.length" class="quiet small">{{ t.adGearHint }}</p>
      <p v-if="!advice.gear.length" class="quiet small">{{ t.adNoGear }}</p>
      <template v-else>
        <GearList :gear="advice.gear" :level="advice.level" :store-key="null" :notes="goalNotes" :tested="advice.tested" />
      </template>
      <template v-if="advice.uniques.length">
        <h4>{{ t.labUniques }}<Hint :text="t.adUniquesHint" /></h4>
        <GearList :gear="advice.uniques" :level="advice.level" :store-key="null" :notes="uniqueNotes" :tested="advice.tested" simple />
      </template>
      <template v-if="instil.length">
        <h4>{{ t.adInstil }}<Hint :text="t.adInstilHint" /></h4>
        <p class="quiet small">{{ t.adInstilOn(advice.instil!.item, advice.instil!.replaces) }}</p>
        <ol class="steps">
          <li v-for="p in instil" :key="p.name">
            <div>
              <div>{{ p.name }}: {{ p.lines.join("; ") }}</div>
              <div class="quiet small">{{ t.adInstilNeed }}: {{ p.need }}</div>
              <div v-if="p.unmeasured.length" class="quiet small">{{ t.adUniqueUnknown(p.unmeasured.join("; ")) }}</div>
              <WhyNote :reason="p.reason" :tested="advice.tested" />
            </div>
            <ResultDelta :a="p.a" :b="p.b" :chips="p.delta" />
          </li>
        </ol>
      </template>
      <template v-if="runeRows.length">
        <h4>{{ t.adRunes }}<Hint :text="t.adRunesHint" /></h4>
        <ol class="steps">
          <li v-for="r in runeRows" :key="r.slot">
            <div>
              <div><span class="quiet small">{{ gearSlot(r.slot) }}: {{ t.adRuneFor(r.item, r.new_item) }}</span></div>
              <div v-for="(p, i) in r.picks" :key="i">{{ p }}</div>
              <div class="small">{{ t.adRuneLines }}: {{ r.lines.join("; ") }}</div>
              <div v-if="r.add_sockets" class="quiet small">{{ r.new_item ? t.adRuneNew(r.runes.length) : t.adRuneAdd(r.add_sockets) }}</div>
              <div v-if="r.other" class="quiet small">{{ t.adRuneOther }}: {{ r.other }}</div>
              <WhyNote :reason="r.reason" :tested="advice.tested" />
            </div>
            <ResultDelta :a="r.results.before" :b="r.results.after" />
          </li>
        </ol>
      </template>
      <p v-if="advice.runes_kept.length" class="quiet small">{{ t.adRunesKept(advice.runes_kept.join(", ")) }}</p>
      <template v-if="advice.flasks">
        <h4>{{ t.flTitle }}<Hint :text="t.flHint" /></h4>
        <p v-if="goalPouch" class="small">{{ t.gcTitle(advice.dest_name!) }}: {{ goalPouch }}</p>
        <GearList v-if="advice.flasks.picks.length" :gear="advice.flasks.picks" :level="advice.level" :store-key="null" :notes="flaskNotes(advice.flasks.picks)" simple />
        <p v-else class="quiet small">{{ t.flFine }}</p>
        <p v-if="!advice.flasks.charm_slots" class="quiet small">{{ t.flNoCharm }}</p>
        <ul v-if="flaskKept.length" class="ad-list small"><li v-for="k in flaskKept" :key="k.slot">{{ gearSlot(k.slot) }}: {{ k.item }}. <span class="quiet">{{ k.note }}</span></li></ul>
      </template>
      <template v-if="kept.length">
        <h4>{{ t.adKeep }}</h4>
        <ul class="ad-list small"><li v-for="s in kept" :key="s.slot">{{ gearSlot(s.slot, s.place) }}: {{ s.item }}. <span class="quiet">{{ s.note }}</span></li></ul>
      </template>
      </div>
      <div v-show="part === 'trade'">
        <template v-if="keyRows.length">
          <h4>{{ t.trKeys }}<Hint :text="t.trKeysHint" /></h4>
          <ol class="steps">
            <li v-for="k in keyRows" :key="k.kind + k.name + k.slot">
              <div class="small">{{ k.label }}: <strong>{{ k.name }}</strong>. <span class="quiet">{{ k.text }}</span></div>
              <ResultDelta :a="advice.trades!.base.result" :b="k.without" />
            </li>
          </ol>
        </template>
        <p class="small">{{ t.trIntro }}<Hint :text="t.trHint" /></p>
        <p v-if="!trades.length" class="quiet small">{{ t.trNone }}</p>
        <template v-for="g in trades" :key="g.axis">
          <h4>{{ t.trAxis[g.axis] }}</h4>
          <ol class="steps">
            <li v-for="r in g.rows" :key="r.key">
              <div>
                <div>{{ r.text }}</div>
                <div v-if="r.swap" class="small">{{ r.swap }}</div>
                <div class="quiet small">{{ r.lines }}</div>
                <div v-if="r.note" class="small warn">{{ r.note }}</div>
                <div v-if="r.now" class="quiet small">{{ r.now }}</div>
                <WhyNote :reason="r.reason" :tested="advice.tested" />
              </div>
              <ResultDelta :a="r.a" :b="r.b" :chips="r.delta" :how="r.how" />
            </li>
          </ol>
        </template>
        <template v-if="skillFixes.length">
          <h4>{{ t.trSkills }}<Hint :text="t.trSkillsHint" /></h4>
          <ol class="steps">
            <li v-for="s in skillFixes" :key="s.skill">
              <div>
                <div>{{ s.text }}</div>
                <div class="quiet small">{{ s.lines.join("; ") }}</div>
                <WhyNote :reason="s.reason" :tested="advice.tested" />
              </div>
              <ResultDelta :a="s.a" :b="s.b" :chips="s.delta" :how="s.how" />
            </li>
          </ol>
        </template>
      </div>
      <div v-show="part === 'why'">
      <ul v-if="findings.length" class="ad-list"><li v-for="f in findings" :key="f">{{ f }}</li></ul>
      <p v-else class="quiet small">{{ t.adNoWeak }}</p>
      <p class="quiet small">{{ t.adNumbers }}<Hint :text="t.adNumbersHint" /></p>
      <ul class="ad-list small"><li v-for="n in numbers" :key="n">{{ n }}</li></ul>
      <p v-if="advice.impale" class="small warn">{{ t.adImpale }}</p>
      <template v-if="direction">
        <p class="small">{{ direction.now }} {{ direction.kept }}</p>
        <p v-for="w in direction.warn" :key="w" class="small warn">{{ w }}</p>
      </template>
      <template v-if="archetypes.length">
        <h4>{{ t.adArch }}</h4>
        <template v-for="g in archetypes" :key="g.group">
          <p class="quiet">{{ t.adArchGroups[g.group] }}</p>
          <ul class="ad-list small">
            <li v-for="a in g.items" :key="a.id">
              <strong>{{ a.name }}</strong><span v-if="a.nodes" class="quiet"> ({{ t.adArchNodes(a.nodes) }})</span>: {{ t.adWant }} {{ a.want }}.
              <template v-if="a.avoid">{{ t.adAvoid }} {{ a.avoid }}. </template>
              <span v-if="a.pob" class="warn">{{ a.pob === "none" ? t.adPobNone : t.adPobPart }}</span>
            </li>
          </ul>
        </template>
      </template>
      </div>
    </template>
    <template v-else-if="wants && !busy">
      <h3>{{ t.adWants }}<Hint :text="t.adWantsHint" /></h3>
      <GearList v-if="wants.gear.length" :gear="wants.gear" :level="wants.level" :store-key="null" />
      <template v-if="wants.flasks.length">
        <h4>{{ t.flTitle }}</h4>
        <GearList :gear="wants.flasks" :level="wants.level" :store-key="null" :notes="flaskNotes(wants.flasks)" simple />
      </template>
    </template>
  </section>
</template>

<style scoped>
.advisor { max-width: 1000px; }
.aim { margin-top: 0; padding-bottom: 16px; border-bottom: 1px solid var(--line); }
.ad-sum { width: 100%; border-collapse: collapse; margin: 16px 0; font-size: 13px; font-variant-numeric: tabular-nums; }
.ad-sum th, .ad-sum td { padding: 6px 0 6px 12px; text-align: right; font-weight: 400; border-bottom: 1px solid var(--line); }
.ad-sum th { font-size: 12px; color: var(--quiet); }
.ad-sum th:first-child, .ad-sum td:first-child { padding-left: 0; text-align: left; }
.ad-sum tbody tr:last-child td { font-weight: 500; }
.ad-list, .steps { list-style: none; margin: 4px 0 8px; padding: 0; }
.ad-list li { padding: 4px 0; }
.ad-list strong, .steps strong { font-weight: 500; }
.steps li { display: grid; grid-template-columns: minmax(0, 1fr) auto; gap: 4px 24px; padding: 8px 0; border-bottom: 1px solid var(--line); }
</style>
