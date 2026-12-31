<script setup lang="ts">
// Ba kết quả của build trước và sau một thay đổi: DPS lên boss, đòn lớn nhất chịu được, số bầy mỗi phút; né, chặn, EHP để riêng bên dưới.
// Số lấy từ `RESULT` trong runeglass_pob.lua. `chips` là các thay đổi khác đáng nói (đủ mana, vùng ảnh hưởng, kháng...).
import { resultAside, resultRows, type Delta } from "./buildAim";
import type { Outcome } from "./types";
// `how`: cách đo khác thường (đứng sát boss, chỉ tính một skill phụ), nói ngay trên các số.
defineProps<{ a: Outcome; b: Outcome; chips?: Delta[]; how?: string }>();
</script>

<template>
  <div class="result">
    <div v-if="how" class="how">{{ how }}</div>
    <div v-for="r in resultRows(a, b)" :key="r.label" class="row">
      <span class="quiet">{{ r.label }}</span>
      <span>{{ r.from === r.to ? r.to : `${r.from} → ${r.to}` }}</span>
      <span :class="r.good ? 'up' : 'down'">{{ r.change }}</span>
    </div>
    <div v-if="resultAside(a, b).length || chips?.length" class="aside">
      <span v-for="r in resultAside(a, b)" :key="r.label" class="quiet">{{ r.label }} {{ r.from }} → {{ r.to }}</span>
      <span v-for="d in chips" :key="d.label" :class="d.good ? 'up' : 'down'">{{ d.label }} {{ d.text }}</span>
    </div>
  </div>
</template>

<style scoped>
.result { width: 340px; max-width: 100%; font-size: 12px; font-variant-numeric: tabular-nums; }
.row { display: grid; grid-template-columns: 104px minmax(0, 1fr) 44px; gap: 0 8px; }
.row > :last-child { text-align: right; }
.aside { display: flex; flex-wrap: wrap; gap: 0 12px; margin-top: 2px; }
.how { color: var(--accent); }
.up { color: var(--good); }
.down { color: var(--bad); }
</style>
