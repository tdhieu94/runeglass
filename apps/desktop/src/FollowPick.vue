<script setup lang="ts">
// Chọn "Build đang theo": guide đã nhập, build app dựng, hoặc không theo gì. Bộ chọn duy nhất, dùng ở mọi chỗ cần.
import { invoke } from "@tauri-apps/api/core";
import Hint from "./Hint.vue";
import Icon from "./Icon.vue";
import { clashText } from "./guideBook";
import { t } from "./i18n";
import type { Follow, GuideState } from "./types";

defineProps<{ guide: GuideState }>();
const pick = (e: Event) => invoke("guide_follow", { follow: (e.target as HTMLSelectElement).value as Follow });
</script>

<template>
  <div class="follow">
    <label>{{ t.follow }}
      <select :value="guide.follow" @change="pick">
        <option value="none">{{ t.followNone }}</option>
        <option v-if="guide.saved_book !== null" value="book">{{ t.followBook }}: {{ guide.saved_book }}</option>
        <option v-if="guide.saved_plan !== null" value="plan">{{ t.followPlan }}: {{ guide.saved_plan }}</option>
      </select>
    </label>
    <Hint :text="t.followHint" />
    <p v-if="guide.clash" class="small warn"><Icon name="warn" /> {{ clashText(guide.clash) }}</p>
  </div>
</template>

<style scoped>
.follow { display: flex; flex-wrap: wrap; align-items: end; gap: 4px 8px; margin-bottom: 12px; }
.follow label { display: grid; justify-items: start; min-width: 0; }
.follow select { max-width: 420px; text-overflow: ellipsis; }
.follow p { flex-basis: 100%; margin: 0; }
</style>
