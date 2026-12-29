<script setup lang="ts">
// Sát thương cả vòng đánh của skill chính (`CYCLE` trong runeglass_pob.lua): gồm những phần nào, phần nào cần điều kiện;
// và đòn Ambush mở đầu (`AMBUSH`) khi build có skill vào Stealth.
import Hint from "./Hint.vue";
import { t } from "./i18n";
import { cycleJoined, cycleParts, cycleShown } from "./buildAim";
import type { AmbushHit, SkillCycle } from "./types";
defineProps<{ cycle: SkillCycle | null | undefined; ambush?: AmbushHit | null }>();
const fmt = (n: number) => Math.round(n).toLocaleString();
</script>

<template>
  <div v-if="cycle && cycleShown(cycle)" class="cycle small">
    <p v-if="cycle.unsure">{{ t.cyUnsure }}</p>
    <p v-else-if="cycle.chosen">{{ t.cyChosen(cycle.chosen) }}</p>
    <template v-else>
      <p>{{ cycleJoined(cycle) ? t.cyTotal(fmt(cycle.dps), cycle.part, fmt(cycle.part_dps)) : t.cySingle(cycle.part) }}<Hint :text="t.cyHint" /></p>
      <ul v-if="cycleJoined(cycle)"><li v-for="p in cycleParts(cycle)" :key="p">{{ p }}</li></ul>
      <p v-if="cycle.uses" class="warn">{{ t.cyUses[cycle.uses] }}</p>
      <ul v-if="cycle.needs.length" class="quiet"><li v-for="n in cycle.needs" :key="n.label">{{ t.cyNeeds(n.label, t.cyWhy[n.why] ?? n.why, fmt(n.dps)) }}</li></ul>
    </template>
  </div>
  <p v-if="ambush" class="small">{{ t.adAmbushInfo(ambush.skill, fmt(ambush.hit), fmt(ambush.normal), (ambush.every || ambush.cooldown).toFixed(1), ambush.resets) }}<template v-if="ambush.dps > 1.005 * (cycle?.dps || 0)"> {{ t.adAmbushBoss(fmt(ambush.dps)) }}</template><Hint :text="t.adAmbushHint(Math.round(ambush.darkness), ambush.full, ambush.cooldown.toFixed(1), ambush.shades)" /></p>
  <p v-if="ambush?.eclipse" class="small">{{ t.adEclipse(ambush.eclipse.skill, ambush.eclipse.seconds.toFixed(1), fmt(ambush.eclipse.hit), fmt(ambush.eclipse.dps)) }}<template v-if="ambush.eclipse.again"> {{ t.adEclipseAgain(fmt(ambush.eclipse.again)) }}</template><Hint :text="t.adEclipseHint(ambush.eclipse.glory)" /></p>
</template>

<style scoped>
.cycle { margin: 8px 0; }
p { margin: 4px 0; }
ul { margin: 4px 0; padding-left: 16px; }
li { padding: 2px 0; border: none; list-style: disc; }
</style>
