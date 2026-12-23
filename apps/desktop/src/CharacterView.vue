<script setup lang="ts">
// Trang nhân vật: đồ đang mặc, chỉ số, cây passive và kỹ năng của build đã import.
import { computed, onMounted, ref, watch } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { t } from "./i18n";
import PassiveTree from "./PassiveTree.vue";
import QuestRewards from "./QuestRewards.vue";
import { REWARDS } from "./questRewards";
import type { CharacterCalc, CharacterData, CharItem, GuideState, PobBuild, PobSkillGroup, TreeMap } from "./types";

const props = defineProps<{ build: PobBuild; name: string | null; icons: Record<string, string>; engReady: boolean; guide: GuideState | null }>();

const data = ref<CharacterData | null>(null);
const map = ref<TreeMap | null>(null);
const calc = ref<CharacterCalc | null>(null);
const error = ref<string | null>(null);
const calcError = ref<string | null>(null);
const calcBusy = ref(false);
const copied = ref<"" | "code" | "item">("");
const weaponSet = ref<1 | 2>(1);
const picked = ref<string | null>(null);
const hovered = ref<string | null>(null);
// Ảnh lỗi (mất mạng, máy chủ không có ảnh): hiện tên món thay cho ảnh.
const broken = ref<Record<string, true>>({});

async function load() {
  calc.value = null;
  calcError.value = null;
  picked.value = null;
  hovered.value = null;
  weaponSet.value = 1;
  try {
    data.value = await invoke<CharacterData>("character_view");
    error.value = null;
  } catch (e) {
    data.value = null;
    error.value = String(e);
  }
}
watch(() => props.build, load);
onMounted(async () => {
  await load();
  if (props.build.game === "poe2") map.value = await invoke<TreeMap>("passive_tree").catch(() => null);
});
watch(() => props.build.game, async (g) => {
  if (g === "poe2" && !map.value) map.value = await invoke<TreeMap>("passive_tree").catch(() => null);
});

async function runCalc() {
  const build = props.build;
  calcBusy.value = true;
  calcError.value = null;
  try {
    const r = await invoke<CharacterCalc>("character_calc");
    // Build đổi trong lúc tính thì kết quả này không còn đúng.
    if (build === props.build) calc.value = r;
  } catch (e) {
    if (build === props.build) calcError.value = String(e);
  } finally {
    calcBusy.value = false;
  }
}
async function copy(what: "code" | "item", text: () => Promise<string> | string) {
  try {
    await navigator.clipboard.writeText(await text());
    copied.value = what;
    setTimeout(() => (copied.value = ""), 1500);
  } catch (e) {
    error.value = String(e);
  }
}

// ---- Trang bị: lưới 8 cột như túi đồ trong game. area = hàng / cột / hàng cuối / cột cuối. ----
const slots = computed(() => {
  const swap = weaponSet.value === 2 ? " Swap" : "";
  const list = [
    { slot: `Weapon 1${swap}`, area: "1/1/5/3", big: true },
    { slot: `Weapon 2${swap}`, area: "1/7/5/9", big: true },
    { slot: "Helmet", area: "1/4/3/6", big: true },
    { slot: "Body Armour", area: "3/4/6/6", big: true },
    { slot: "Belt", area: "6/4/7/6", big: true },
    { slot: "Gloves", area: "5/2/7/4", big: true },
    { slot: "Boots", area: "5/6/7/8", big: true },
    { slot: "Ring 1", area: "4/3/5/4", big: false },
    { slot: "Amulet", area: "3/6/4/7", big: false },
    { slot: "Ring 2", area: "4/6/5/7", big: false },
  ];
  // Ô nhẫn thứ ba chỉ có ở vài build.
  if (bySlot.value["Ring 3"]) list.push({ slot: "Ring 3", area: "3/3/4/4", big: false });
  return list;
});
const bySlot = computed(() => Object.fromEntries((data.value?.items ?? []).map((i) => [i.slot, i])));
// Bình máu bên trái, bùa ở giữa, bình mana bên phải như trong game; PoE1 thì năm bình liền nhau.
const pouch = computed(() => {
  const all = (data.value?.items ?? []).filter((i) => /^(Flask|Charm) \d/.test(i.slot));
  const flasks = all.filter((i) => i.slot.startsWith("Flask"));
  const charms = all.filter((i) => i.slot.startsWith("Charm"));
  return [...flasks.slice(0, 1), ...charms, ...flasks.slice(1)];
});
const jewels = computed(() => (data.value?.items ?? []).filter((i) => i.slot.startsWith("Jewel ")));
const hasSwap = computed(() => !!(bySlot.value["Weapon 1 Swap"] || bySlot.value["Weapon 2 Swap"]));
const shown = computed<CharItem | null>(() => bySlot.value[hovered.value ?? picked.value ?? ""] ?? null);
const slotLabel = (s: string) => {
  const base = s.replace(" Swap", "");
  const name = t.scSlots[base] ?? t.chSlot(base);
  return s.endsWith(" Swap") ? `${name} II` : name;
};
const itemText = (i: CharItem) => {
  const same = i.name === i.base_type;
  return [
    `Rarity: ${i.rarity.toUpperCase()}`, i.name, ...(same ? [] : [i.base_type]),
    ...i.props.map(([k, v]) => `${k}: ${v}`),
    ...(i.item_level ? [`Item Level: ${i.item_level}`] : []),
    ...(i.quality ? [`Quality: ${i.quality}`] : []),
    ...(i.sockets ? [`Sockets: ${i.sockets}`] : []),
    ...i.runes.map((r) => `Rune: ${r}`),
    ...(i.level_req ? [`LevelReq: ${i.level_req}`] : []),
    `Implicits: ${i.enchants.length + i.implicits.length}`,
    ...i.enchants.map((l) => `{enchant}${l}`), ...i.implicits, ...i.explicits,
    ...(i.corrupted ? ["Corrupted"] : []),
  ].join("\n");
};
const pick = (s: string) => (picked.value = picked.value === s ? null : s);

// ---- Chỉ số: PoB tính lại (nếu đã bấm) đè lên số lưu sẵn trong mã PoB. ----
const stats = computed<Record<string, number>>(() => ({ ...data.value?.stats, ...calc.value?.stats }));
const has = (k: string) => stats.value[k] !== undefined;
const short = (n: number) => (Math.abs(n) >= 1e6 ? `${(n / 1e6).toFixed(1)}m` : Math.abs(n) >= 1000 ? `${(n / 1000).toFixed(1)}k` : String(Math.round(n)));
interface Row { label: string; parts: { text: string; cls?: string }[] }
const sections = computed(() => {
  const s = stats.value;
  const one = (label: string, key: string, f: (n: number) => string = short): Row[] => (has(key) ? [{ label, parts: [{ text: f(s[key]) }] }] : []);
  const many = (label: string, keys: [string, string][], f: (n: number) => string = short): Row[] =>
    keys.some(([k]) => has(k)) ? [{ label, parts: keys.map(([k, cls]) => ({ text: has(k) ? f(s[k]) : "–", cls })) }] : [];
  const pct = (n: number) => `${Math.round(n)}%`;
  const whole = (n: number) => Math.round(n).toLocaleString();
  const per = (n: number) => `${n < 10 ? n.toFixed(1) : Math.round(n)}/s`;
  const some = (label: string, key: string, f: (n: number) => string) => (s[key] ? one(label, key, f) : []);
  return [
    { title: t.chCharacter, rows: [
      ...many(t.chAttributes, [["Str", "str"], ["Dex", "dex"], ["Int", "int"]], whole),
      ...one(t.chSpeed, "EffectiveMovementSpeedMod", (n) => pct(n * 100)),
      ...many(t.chCharges, [["EnduranceChargesMax", "str"], ["FrenzyChargesMax", "dex"], ["PowerChargesMax", "int"]], whole),
    ] },
    { title: t.chDefence, rows: [
      ...one(t.stLife, "Life", whole),
      ...some(t.chEs, "EnergyShield", whole),
      ...some("Runic Ward", "Ward", whole),
      ...one(t.stMana, "Mana", whole),
      ...(s.Spirit ? [{ label: "Spirit", parts: [{ text: whole(s.Spirit) }, ...(has("SpiritUnreserved") ? [{ text: t.chFree(Math.round(s.SpiritUnreserved)), cls: "quiet" }] : [])] }] : []),
      ...some(t.stArmour, "Armour", whole),
      ...some(t.chReduction, "PhysicalDamageReduction", pct),
      ...some(t.stEvasion, "Evasion", whole),
      ...some(t.chEvade, "EvadeChance", pct),
      ...some(t.chDeflect, "DeflectChance", pct),
      ...some(t.chBlock, "EffectiveBlockChance", pct),
      ...many(t.chResist, [["FireResist", "fire"], ["ColdResist", "cold"], ["LightningResist", "lightning"], ["ChaosResist", "chaos"]], pct),
      ...one(t.stEhp, "TotalEHP"),
      ...many(t.chMaxHit, [["PhysicalMaximumHitTaken", "physical"], ["FireMaximumHitTaken", "fire"], ["ColdMaximumHitTaken", "cold"], ["LightningMaximumHitTaken", "lightning"], ["ChaosMaximumHitTaken", "chaos"]]),
    ] },
    { title: t.chRecovery, rows: [
      ...some(t.chLifeRegen, "LifeRegenRecovery", per),
      ...some(t.chManaRegen, "ManaRegenRecovery", per),
      ...some(t.chEsRecharge, "EnergyShieldRecharge", per),
    ] },
  ].filter((x) => x.rows.length);
});

// Kỹ năng có DPS: PoB trên máy cho mọi kỹ năng; mã PoB chỉ lưu sẵn kỹ năng chính.
const iconOf = (name: string | null) => {
  const gem = props.build.skills.flatMap((g) => g.gems).find((g) => g.name === name);
  return (gem?.game_id && props.icons[gem.game_id]) || "";
};
const damage = computed(() => {
  if (calc.value) return [...calc.value.skills].sort((a, b) => b.dps - a.dps).map((s) => ({ ...s, icon: iconOf(s.name) }));
  const s = data.value?.stats ?? {};
  const dps = s.CombinedDPS || s.TotalDPS || 0;
  if (!dps || !props.build.main_skill) return [];
  return [{ group: 0, name: props.build.main_skill, dps, speed: s.Speed ?? 0, crit: s.CritChance ?? 0, crit_multi: (s.CritMultiplier ?? 0) * 100, hit: s.HitChance ?? 0, icon: iconOf(props.build.main_skill) }];
});

// ---- Cây passive ----
const nodeInfo = computed(() => {
  const info = new Map((map.value?.nodes ?? []).map((n) => [n.h, n]));
  // Node có tên và chỉ số riêng theo class của build.
  for (const s of map.value?.swaps ?? []) {
    const n = info.get(s.h);
    if (n && (s.of === props.build.class_name || s.of === ascId.value?.id)) info.set(s.h, { ...n, name: s.name, stats: s.stats });
  }
  return info;
});
const ascId = computed(() => map.value?.ascendancies.find((a) => a.name === props.build.ascendancy) ?? null);
const taken = computed(() => (data.value?.nodes ?? []).flatMap((h) => nodeInfo.value.get(h) ?? []).filter((n) => n.kind !== "class_start" && n.kind !== "asc_start"));
const ascNodes = computed(() => taken.value.filter((n) => n.asc));
const mainNodes = computed(() => taken.value.filter((n) => !n.asc));
const outside = computed(() => (map.value ? (data.value?.nodes ?? []).filter((h) => !nodeInfo.value.has(h) && !REWARDS[h]).length : 0));
const highlights = computed(() => [
  { id: "asc", title: t.chAscKey, nodes: [...ascNodes.value.filter((n) => n.kind === "notable"), ...mainNodes.value.filter((n) => n.kind === "keystone")], tag: true },
  { id: "notable", title: t.chNotables, nodes: mainNodes.value.filter((n) => n.kind === "notable"), tag: false },
]);
// Tên trong tiêu đề chỉ có khi nhân vật đang chơi đúng class của build: khi đó mới dùng tiến độ quest của nhân vật.
const tracked = computed(() => (props.name ? props.guide : null));

// ---- Kỹ năng ----
const groups = computed(() => {
  const real = (g: PobSkillGroup) => g.gems.some((x) => x.name && !x.support && !x.game_id?.includes("PlayerDefault"));
  const main = (g: PobSkillGroup) => g.gems.some((x) => x.name === props.build.main_skill && !x.support);
  return props.build.skills
    .filter(real)
    .map((g) => ({ g, actives: g.gems.filter((x) => !x.support), supports: g.gems.filter((x) => x.support), main: main(g) }))
    // Kỹ năng chính lên đầu, rồi nhóm nhiều support trước.
    .sort((a, b) => Number(b.main) - Number(a.main) || b.supports.length - a.supports.length);
});
const updated = computed(() => (data.value?.updated ? new Date(data.value.updated * 1000).toLocaleString() : null));
</script>

<template>
  <div class="char">
    <header class="panel head">
      <img v-if="ascId?.image && !broken[ascId.image]" :src="ascId.image" class="portrait" alt="" @error="broken[ascId.image] = true" />
      <div class="who">
        <h2>{{ name ?? build.ascendancy ?? build.class_name }}</h2>
        <p>{{ t.pobLevel(build.level) }} · {{ name ? (build.ascendancy ?? build.class_name) : build.class_name }}</p>
      </div>
      <div class="meta">
        <div v-if="updated"><span class="label">{{ t.chUpdated }}</span><span>{{ updated }}</span></div>
        <div class="btns">
          <button @click="copy('code', () => invoke<string>('character_code'))">{{ copied === "code" ? t.chCopied : t.chCopyCode }}</button>
          <slot name="actions" />
        </div>
      </div>
    </header>
    <p v-if="error" class="error small">{{ error }}</p>

    <template v-if="data">
      <div class="left">
      <section class="panel gear">
        <h3>{{ t.pobGear }}
          <span v-if="hasSwap" class="seg" role="group" :aria-label="t.chWeaponSet">
            <button v-for="n in [1, 2] as const" :key="n" :class="{ on: weaponSet === n }" :aria-pressed="weaponSet === n" @click="weaponSet = n">{{ t.chWeaponSet }} {{ n === 1 ? "I" : "II" }}</button>
          </span>
        </h3>
        <div class="gear-body">
          <div class="doll">
            <div class="cells">
              <template v-for="s in slots" :key="s.slot">
                <button
                  v-if="bySlot[s.slot]"
                  :class="['cell', `r-${bySlot[s.slot].rarity}`, { on: picked === s.slot }]"
                  :style="{ gridArea: s.area }"
                  :aria-label="`${slotLabel(s.slot)}: ${bySlot[s.slot].name}`"
                  @click="pick(s.slot)"
                  @mouseenter="hovered = s.slot"
                  @mouseleave="hovered = null"
                >
                  <img v-if="bySlot[s.slot].icon && !broken[bySlot[s.slot].icon]" :src="bySlot[s.slot].icon" alt="" @error="broken[bySlot[s.slot].icon] = true" />
                  <span v-else :class="['cell-name', `rarity-${bySlot[s.slot].rarity}`]">{{ s.big ? bySlot[s.slot].name : slotLabel(s.slot) }}</span>
                </button>
                <div v-else class="cell empty" :style="{ gridArea: s.area }"><span v-if="s.big">{{ slotLabel(s.slot) }}</span></div>
              </template>
            </div>
            <div v-if="pouch.length" class="pouch">
              <button
                v-for="i in pouch"
                :key="i.slot"
                :class="['cell', i.slot.startsWith('Flask') ? 'flask' : 'charm', `r-${i.rarity}`, { on: picked === i.slot }]"
                :aria-label="`${slotLabel(i.slot)}: ${i.name}`"
                @click="pick(i.slot)"
                @mouseenter="hovered = i.slot"
                @mouseleave="hovered = null"
              >
                <img v-if="i.icon && !broken[i.icon]" :src="i.icon" alt="" @error="broken[i.icon] = true" />
                <span v-else class="cell-name">{{ slotLabel(i.slot) }}</span>
              </button>
            </div>
            <template v-if="jewels.length">
              <h4>{{ t.chJewels }}</h4>
              <div class="jewels">
                <button v-for="i in jewels" :key="i.slot" :class="['jewel', { on: picked === i.slot }]" @click="pick(i.slot)" @mouseenter="hovered = i.slot" @mouseleave="hovered = null">
                  <span :class="['cell', `r-${i.rarity}`]"><img v-if="i.icon && !broken[i.icon]" :src="i.icon" alt="" @error="broken[i.icon] = true" /></span>
                  <span :class="`rarity-${i.rarity}`">{{ i.name }}</span>
                </button>
              </div>
            </template>
          </div>
          <div class="item">
            <template v-if="shown">
              <span class="label">{{ slotLabel(shown.slot) }}</span>
              <strong :class="`rarity-${shown.rarity}`">{{ shown.name }}</strong>
              <span v-if="shown.base_type !== shown.name" :class="`rarity-${shown.rarity}`">{{ shown.base_type }}</span>
              <div class="lines props">
                <span v-if="shown.quality">{{ t.chQuality }} <b>+{{ shown.quality }}%</b></span>
                <span v-for="[k, v] in shown.props" :key="k">{{ k }} <b>{{ v }}</b></span>
                <span v-if="shown.item_level">Item level <b>{{ shown.item_level }}</b></span>
                <span v-if="shown.level_req">{{ t.chNeedLevel }} <b>{{ shown.level_req }}</b></span>
                <span v-if="shown.runes.length">Rune <b>{{ shown.runes.join(", ") }}</b></span>
              </div>
              <div v-if="shown.enchants.length" class="lines enchant"><span v-for="(l, n) in shown.enchants" :key="n">{{ l }}</span></div>
              <div v-if="shown.implicits.length" class="lines"><span v-for="(l, n) in shown.implicits" :key="n">{{ l }}</span></div>
              <div v-if="shown.explicits.length" class="lines"><span v-for="(l, n) in shown.explicits" :key="n">{{ l }}</span></div>
              <span v-if="shown.corrupted" class="error">Corrupted</span>
              <button v-if="picked === shown.slot" class="small" @click="copy('item', () => itemText(shown!))">{{ copied === "item" ? t.chCopied : t.chCopyItem }}</button>
            </template>
            <p v-else class="quiet small">{{ t.chItemHint }}</p>
          </div>
        </div>
      </section>

      <section v-if="damage.length || build.game === 'poe2'" class="panel">
        <h3>{{ t.chDamage }}</h3>
        <div class="pad damage">
        <div v-for="s in damage" :key="`${s.group}-${s.name}`" class="dmg">
          <img v-if="s.icon" :src="s.icon" alt="" />
          <div>
            <span>{{ s.name }}</span>
            <span class="small good">{{ s.speed.toFixed(1) }}/s · {{ Math.round(s.crit) }}% / {{ Math.round(s.crit_multi) }}% crit · {{ Math.round(s.hit) }}% hit</span>
          </div>
          <strong>{{ short(s.dps) }}</strong>
        </div>
        <template v-if="build.game === 'poe2'">
          <button class="small calc" :disabled="!engReady || calcBusy" @click="runCalc">{{ calcBusy ? t.engCalcing : t.chCalc }}</button>
          <p v-if="!engReady" class="quiet small">{{ t.engNeed }}</p>
          <p v-if="calcError" class="error small">{{ calcError }}</p>
        </template>
        </div>
      </section>
      </div>

      <section class="panel stats">
        <h3>{{ t.chStats }}</h3>
        <div class="pad">
          <p v-if="!sections.length" class="quiet small">{{ t.chNoStats }}</p>
          <template v-for="sec in sections" :key="sec.title">
            <h4>{{ sec.title }}</h4>
            <dl>
              <div v-for="r in sec.rows" :key="r.label">
                <dt>{{ r.label }}</dt>
                <dd><template v-for="(p, n) in r.parts" :key="n"><i v-if="n">/</i><span :class="p.cls">{{ p.text }}</span></template></dd>
              </div>
            </dl>
          </template>
        </div>
      </section>

      <section v-if="build.game === 'poe2' && map && data.nodes.length" class="panel passives">
        <h3>{{ t.chTree }} <span class="count">{{ t.chPoints(mainNodes.length, ascNodes.length) }}</span></h3>
        <div class="passives-body">
          <PassiveTree :map="map" :nodes="data.nodes" :attributes="data.attributes" :ascendancy="ascId?.id ?? null" />
          <div class="list">
            <template v-for="h in highlights" :key="h.id">
              <details v-if="h.nodes.length" open>
                <summary>{{ h.title }}</summary>
                <div v-for="n in h.nodes" :key="n.h" class="node">
                  <img v-if="n.icon && !broken[n.icon]" :src="n.icon" alt="" @error="broken[n.icon] = true" />
                  <div>
                    <strong>{{ n.name }}</strong><span v-if="h.tag" class="tag">{{ n.asc ? "Ascendancy" : "Keystone" }}</span>
                    <p v-for="(s, i) in n.stats" :key="i">{{ s }}</p>
                  </div>
                </div>
              </details>
              <QuestRewards v-if="h.id === 'asc'" :nodes="data.nodes" :variants="data.variants" :asc-points="ascNodes.length" :guide="tracked" />
            </template>
            <template v-if="outside">
              <h4>{{ t.chOther }}</h4>
              <div v-for="n in calc?.nodes ?? []" :key="n.id" class="node">
                <div><strong>{{ n.name }}</strong><p v-for="(s, i) in n.stats" :key="i">{{ s }}</p></div>
              </div>
              <p v-if="!calc" class="quiet small">{{ t.chOtherHint(outside) }}</p>
            </template>
          </div>
        </div>
      </section>

      <section class="panel skills">
        <h3>{{ t.pobSkills }}</h3>
        <div class="groups">
          <div v-for="(x, i) in groups" :key="i" :class="['group', { main: x.main, off: !x.g.enabled }]">
            <div v-for="gem in x.actives" :key="gem.name" class="gem active">
              <img v-if="gem.game_id && icons[gem.game_id]" :src="icons[gem.game_id]" alt="" />
              <strong>{{ gem.name }}</strong><span v-if="x.main" class="tag">{{ t.pobMain }}</span>
              <span class="lv">{{ gem.level }}<template v-if="gem.quality"> · +{{ gem.quality }}%</template></span>
            </div>
            <div v-for="gem in x.supports" :key="gem.name" :class="['gem', { off: !gem.enabled }]">
              <img v-if="gem.game_id && icons[gem.game_id]" :src="icons[gem.game_id]" alt="" />
              <span>{{ gem.name }}</span>
            </div>
          </div>
        </div>
      </section>
    </template>
  </div>
</template>

<style scoped>
.char { grid-column: 1 / -1; display: grid; grid-template-columns: minmax(0, 1fr) 310px; gap: 14px; align-items: stretch; }
.left { display: flex; flex-direction: column; gap: 14px; min-width: 0; }
.left > .panel:last-child { flex: 1; }
.panel { border: 1px solid var(--line); border-radius: var(--r-lg); background: var(--panel); min-width: 0; overflow: hidden; }
.head, .passives, .skills, .char > .error { grid-column: 1 / -1; }
.panel > h3 { margin: 0; padding: 10px 18px; min-height: 45px; font-size: 14px; font-weight: 600; background: var(--panel-2); border-bottom: 1px solid var(--line); display: flex; align-items: center; justify-content: space-between; gap: 10px; }
h4 { margin: 16px 0 6px; font-size: 11px; font-weight: 600; letter-spacing: 0.06em; text-transform: uppercase; color: var(--quiet); }
.label { font-size: 11px; letter-spacing: 0.06em; text-transform: uppercase; color: var(--quiet); }
.small { font-size: 12px; }
.error { color: var(--bad); margin: 0; }
.good { color: var(--good); }
.tag { margin-left: 8px; padding: 1px 7px; border-radius: 4px; background: rgba(255, 255, 255, 0.07); color: var(--quiet); font-size: 11px; font-weight: 400; white-space: nowrap; }

.head { display: flex; flex-wrap: wrap; align-items: center; gap: 12px 18px; padding: 16px 18px; }
.portrait { width: 76px; height: 76px; object-fit: cover; object-position: 50% 25%; border: 1px solid var(--line-strong); border-radius: var(--r); background: #0a0e14; }
.who { flex: 1 1 220px; min-width: 0; }
.who h2 { margin: 0; font-size: 28px; line-height: 1.15; font-weight: 700; overflow-wrap: anywhere; }
.who p { margin: 4px 0 0; font-size: 15px; }
.meta { margin-left: auto; display: grid; gap: 8px; justify-items: end; }
.meta > div:first-child:not(.btns) { display: flex; gap: 8px; align-items: baseline; font-size: 12px; }
.btns { display: flex; gap: 8px; flex-wrap: wrap; justify-content: flex-end; }

.seg { display: inline-flex; border: 1px solid var(--line-strong); border-radius: var(--r); padding: 2px; background: #121822; }
.seg button { border: none; background: transparent; padding: 2px 10px; border-radius: 6px; font-size: 12px; font-weight: 400; color: var(--quiet); }
.seg button.on { background: var(--accent-soft); color: var(--accent); }
.gear-body { display: grid; grid-template-columns: auto minmax(0, 1fr); gap: 20px; padding: 18px; }
.doll { --u: 38px; --gap: 5px; width: calc(8 * var(--u) + 7 * var(--gap)); }
.cells { display: grid; grid-template-columns: repeat(8, var(--u)); grid-auto-rows: var(--u); gap: var(--gap); }
.cell { display: grid; place-items: center; min-width: 0; min-height: 0; padding: 3px; overflow: hidden; border: 1px solid var(--line); border-radius: 4px; background: #161d28; }
.cell img { width: 100%; height: 100%; min-height: 0; object-fit: contain; }
.cell.empty { color: var(--quiet); opacity: 0.6; font-size: 11px; text-align: center; border-style: dashed; }
.cell-name { font-size: 11px; line-height: 1.25; overflow-wrap: anywhere; }
.r-magic { background: #1c2140; border-color: #454b8c; }
.r-rare { background: #2b2c1e; border-color: #77743f; }
.r-unique { background: #2d2019; border-color: #87502a; }
button.cell:hover:not(:disabled) { border-color: var(--ink); background-color: #2d3747; }
button.cell.on, .jewel.on .cell { border-color: var(--accent); box-shadow: 0 0 0 1px var(--accent); }
.pouch { display: flex; justify-content: center; align-items: center; gap: var(--gap); margin-top: 12px; }
.pouch .flask { width: var(--u); height: calc(2 * var(--u) + var(--gap)); }
.pouch .charm { width: var(--u); height: var(--u); }
.jewels { display: flex; flex-wrap: wrap; gap: 6px 12px; }
.jewel { display: flex; align-items: center; gap: 8px; padding: 0; border: none; background: transparent; font-size: 12px; }
.jewel:hover:not(:disabled) { background: transparent; text-decoration: underline; }
.jewel .cell { width: 34px; height: 34px; }
.item { display: flex; flex-direction: column; align-items: flex-start; min-width: 0; font-size: 12.5px; line-height: 1.4; }
.item > strong { font-size: 15px; margin-top: 2px; }
.lines { display: grid; gap: 2px; width: 100%; margin-top: 8px; padding-top: 8px; border-top: 1px solid var(--line); color: #a9b9ee; }
.lines.props { color: var(--quiet); }
.lines b { color: var(--ink); font-weight: 600; }
.lines.enchant { color: #8fd0e0; }
.item .error { margin-top: 8px; }
.item button { margin-top: 12px; }

.pad { padding: 2px 18px 16px; }
.damage { padding-top: 8px; }
dl { margin: 0; }
dl > div { display: flex; justify-content: space-between; gap: 12px; padding: 2px 0; }
dt { color: var(--ink); white-space: nowrap; }
dd { margin: 0; text-align: right; font-variant-numeric: tabular-nums; white-space: nowrap; }
dd i { margin: 0 2px; font-style: normal; color: var(--quiet); }
.str, .fire { color: #ee7b66; }
.dex { color: #74c27a; }
.int, .cold { color: #78a9f0; }
.lightning { color: #ecd45a; }
.chaos { color: #d987d0; }
.physical { color: #c3cbd8; }
.dmg { display: grid; grid-template-columns: 34px minmax(0, 1fr) auto; align-items: center; gap: 10px; padding: 6px 0; }
.dmg img { width: 34px; height: 34px; object-fit: contain; }
.dmg > div { display: grid; grid-column: 2; min-width: 0; }
.dmg strong { font-variant-numeric: tabular-nums; }
.calc { margin-top: 10px; }

.count { font-size: 12px; font-weight: 400; color: var(--quiet); }
.passives-body { display: grid; grid-template-columns: minmax(0, 1fr) 310px; height: 560px; }
.list { overflow-y: auto; padding: 0 16px 14px; border-left: 1px solid var(--line); }
.list summary { margin: 14px 0 6px; font-size: 11px; font-weight: 600; letter-spacing: 0.06em; text-transform: uppercase; color: var(--quiet); cursor: pointer; }
.node { display: flex; gap: 10px; padding: 8px 10px; margin-bottom: 6px; border-radius: 6px; background: var(--panel-2); }
.node img { width: 38px; height: 38px; border-radius: 4px; flex: none; }
.node p { margin: 2px 0 0; font-size: 12px; color: #a9b9ee; }

.groups { columns: 3 230px; column-gap: 12px; padding: 14px 18px 4px; }
.group { break-inside: avoid; margin-bottom: 12px; padding: 8px 12px; border: 1px solid transparent; border-radius: 6px; background: var(--panel-2); }
.group.main { border-color: var(--accent); }
.gem { display: flex; align-items: center; gap: 8px; padding: 3px 0; font-size: 13px; }
.gem img { width: 26px; height: 26px; object-fit: contain; }
.gem.active img { width: 30px; height: 30px; }
.gem .tag { margin-left: 0; color: var(--accent); }
.lv { margin-left: auto; color: var(--quiet); font-variant-numeric: tabular-nums; }
.off { opacity: 0.5; }
@media (max-width: 1080px) {
  .char { grid-template-columns: minmax(0, 1fr); }
  .passives-body { grid-template-columns: minmax(0, 1fr); height: auto; }
  .passives-body > .tree { height: 480px; }
  .list { border-left: none; border-top: 1px solid var(--line); }
}
</style>
