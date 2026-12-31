<script setup lang="ts">
// Giả định trong các số của build (`ASSUME` trong runeglass_pob.lua): thứ phụ thuộc cách chơi mà chưa đo được trong game.
import { computed } from "vue";
import { aloneText, bossText, flaskText, fuelText, sharePct, stateName, teamText } from "./buildAim";
import { t } from "./i18n";
import type { Assumes } from "./types";
const props = defineProps<{ assumes: Partial<Assumes> | null | undefined }>();
const pressed = computed(() => (props.assumes?.openers ?? []).filter((o) => o.every));
const skipped = computed(() => (props.assumes?.openers ?? []).filter((o) => !o.every && !o.alone));
const alone = computed(() => (props.assumes?.openers ?? []).filter((o) => o.alone));
const fmt = (n: number) => Math.round(n).toLocaleString();
</script>

<template>
  <template v-if="assumes?.minions"><p v-for="x in teamText(assumes.minions)" :key="x" class="small">{{ x }}</p></template>
  <p v-if="assumes?.mana" class="small">{{ flaskText("Mana", assumes.mana) }} {{ t.asMana(sharePct(assumes.mana.bare), sharePct(assumes.mana.uptime)) }}</p>
  <p v-if="assumes?.life" class="small">{{ t.asLife(fmt(assumes.life.cost), fmt(assumes.life.supply), flaskText("Life", assumes.life), sharePct(assumes.life.bare), sharePct(assumes.life.uptime)) }}</p>
  <p v-if="assumes?.mana_full" class="small">{{ t.asManaFull(fmt(assumes.mana_full.hit), fmt(assumes.mana_full.dry), assumes.mana_full.short, assumes.mana_full.later) }}</p>
  <p v-if="assumes?.boss" class="small">{{ bossText(assumes.boss) }}</p>
  <p v-if="assumes?.penalty" class="small">{{ t.asPenalty(assumes.penalty.level, assumes.penalty.value, assumes.penalty.next_level, assumes.penalty.next) }}<template v-if="typeof assumes.penalty.unsure === 'number'"> {{ t.asPenaltyUnsure(assumes.penalty.unsure) }}</template></p>
  <p v-if="assumes?.flames" class="small">{{ t.asFlames(assumes.flames.skill, assumes.flames.count, fmt(assumes.flames.dps), fmt(assumes.flames.without)) }}<template v-if="assumes.flames.kept"> {{ t.asFlamesKept(assumes.flames.kept.toFixed(1)) }}</template></p>
  <p v-if="assumes?.darkness" class="small">{{ t.asDarkness(Math.round(assumes.darkness.full), Math.round(assumes.darkness.sure), t.asDarknessBy[assumes.darkness.by] ?? "", fmt(assumes.darkness.hit), fmt(assumes.darkness.sure_hit)) }}<template v-if="fmt(assumes.darkness.dps) !== fmt(assumes.darkness.sure_dps)"> {{ t.asDarknessBoss(fmt(assumes.darkness.dps), fmt(assumes.darkness.sure_dps)) }}</template></p>
  <p v-if="assumes?.stealth" class="small">{{ t.asStealth(assumes.stealth.skill) }}</p>
  <p v-if="assumes?.empowered" class="small">{{ assumes.empowered.share > 0 ? t.asEmpowered(assumes.empowered.names.join(", "), Math.max(1, sharePct(assumes.empowered.share))) : t.asEmpoweredNone(assumes.empowered.names.join(", ")) }}</p>
  <p v-if="assumes?.crit_ramp" class="small">{{ t.asCritRamp(assumes.crit_ramp.support, assumes.crit_ramp.seconds?.toFixed(1) ?? null, Math.round(assumes.crit_ramp.inc), Math.round(assumes.crit_ramp.most), Math.round(assumes.crit_ramp.less)) }}</p>
  <p v-if="assumes?.shades" class="small">{{ assumes.shades.blocked ? t.asShadesBlocked(assumes.shades.blocked) : t.asShades(assumes.shades.counted, assumes.shades.limit) }}</p>
  <p v-if="assumes?.states?.length" class="small">{{ t.asStates(assumes.states.map((s) => `${stateName(s.var)} ${Math.max(1, sharePct(s.share))}%`).join(", ")) }}</p>
  <p v-if="pressed.length" class="small">{{ t.asOpeners(pressed.map((o) => t.asOpener(o.skill, o.every!.toFixed(1), sharePct(o.busy ?? 0))).join(", ")) }}</p>
  <p v-if="skipped.length" class="small">{{ t.asOpenersOff(skipped.map((o) => o.skill).join(", ")) }}</p>
  <p v-for="o in alone" :key="o.skill" class="small">{{ o.skill }}: {{ t.asPaceAlone[o.alone!] ?? o.alone }}</p>
  <template v-if="assumes?.fuel"><p v-for="x in fuelText(assumes.fuel, !!assumes.alone && !assumes.alone.counted)" :key="x" class="small">{{ x }}</p></template>
  <p v-if="assumes?.alone" class="small">{{ aloneText(assumes.alone) }}</p>
  <p v-if="assumes?.killed" class="small">{{ t.asKilled }}</p>
  <p v-if="assumes?.fed" class="small">{{ t.asFed(assumes.fed.names.join(", "), assumes.fed.eaten, Math.round(assumes.fed.uses), assumes.fed.fight, sharePct(assumes.fed.share), assumes.fed.needed) }}</p>
  <p v-if="assumes?.usage" class="small">{{ t.asUsage(assumes.usage.names.join(", "), assumes.usage.counted) }}</p>
  <p v-if="assumes?.category?.length" class="small">{{ t.asCategory(assumes.category.join(", ")) }}</p>
</template>

<style scoped>
p { margin: 4px 0; color: var(--accent); }
</style>
