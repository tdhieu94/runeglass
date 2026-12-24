// Chọn giai đoạn của build guide theo act đang chơi, và so với giai đoạn trước để biết cần đổi gì.
import { routeView } from "./actRoute";
import { t } from "./i18n";
import type { Clash, GuideBook, GuideBookItem, GuideBookNode, GuideBookSkill, GuideBookStage, GuideState } from "./types";

/** Khu vực endgame (map, hideout sau cốt truyện...): không thuộc act nào của cốt truyện. */
export function isEndgameArea(areaId: string | null, level: number): boolean {
  if (!areaId) return false;
  if (/^(Map|G_Endgame|Endgame)/i.test(areaId)) return true;
  return !/^G\d+_/.test(areaId) && level >= 65;
}

/**
 * Giai đoạn nên theo: ghim > endgame (giai đoạn endgame đầu tiên) > giai đoạn có act đang chơi >
 * giai đoạn act gần nhất trước đó > giai đoạn đầu. Guide chia theo level ("22-32") thì chọn
 * giai đoạn cuối cùng nhân vật đã đủ level.
 */
export function pickStage(book: GuideBook, act: number, level: number, endgame: boolean, pinned: number | null): number {
  const n = book.stages.length;
  if (!n) return -1;
  if (pinned !== null && pinned >= 0 && pinned < n) return pinned;
  if (endgame) {
    const e = book.stages.findIndex((s) => s.endgame || (!s.acts.length && !s.levels));
    if (e >= 0) return e;
  }
  let byLevel = -1;
  book.stages.forEach((s, i) => {
    if (s.levels && s.levels[0] <= level) byLevel = i;
  });
  if (byLevel >= 0) return byLevel;
  const exact = book.stages.findIndex((s) => s.acts.includes(act));
  if (exact >= 0) return exact;
  let best = -1;
  book.stages.forEach((s, i) => {
    if (s.acts.length && Math.min(...s.acts) <= act) best = i;
  });
  return best >= 0 ? best : 0;
}

/** Giai đoạn đang theo tính từ trạng thái leveling; null khi không theo guide nào. */
export function currentStage(st: GuideState | null): number | null {
  if (!st?.book) return null;
  const areaId = st.area?.id ?? null;
  const act = routeView(st.visited, areaId).act.act;
  const level = st.character?.level ?? 1;
  const i = pickStage(st.book, act, level, isEndgameArea(areaId, level), st.pinned);
  return i < 0 ? null : i;
}

/** Đồ của build đang theo ở giai đoạn này; null khi không theo gì hoặc build đó khác class. */
export function goalGear(st: GuideState | null): { title: string; items: GuideBookItem[] } | null {
  if (!st || st.clash?.kind === "class") return null;
  const i = currentStage(st);
  if (st.book && i !== null) return { title: st.book.stages[i].title, items: st.book.stages[i].items };
  return st.plan ? { title: st.plan.main_skill.name, items: st.plan_items } : null;
}

export const clashText = (c: Clash) => (c.kind === "class" ? t.clashClass(c.goal, c.yours) : t.clashAsc(c.goal, c.yours));

export interface SkillView extends GuideBookSkill {
  isNew: boolean;
  newSupports: Set<string>;
}

export interface ItemView extends GuideBookItem {
  changed: boolean;
}

export interface StageView {
  index: number;
  stage: GuideBookStage;
  prev: GuideBookStage | null;
  next: GuideBookStage | null;
  skills: SkillView[];
  /** Skill của giai đoạn trước không còn dùng. */
  dropped: string[];
  passives: number;
  passivesAdded: number;
  /** Notable/keystone/ascendancy mới so với giai đoạn trước. */
  newNodes: GuideBookNode[];
  items: ItemView[];
}

const itemKey = (i: GuideBookItem) => `${i.unique ?? ""}|${i.base}|${i.lines.join("|")}`;

export function stageView(book: GuideBook, index: number): StageView | null {
  const stage = book.stages[index];
  if (!stage) return null;
  const prev = index > 0 ? book.stages[index - 1] : null;
  const prevSkills = new Map((prev?.skills ?? []).map((s) => [s.id, s]));
  const skills = stage.skills.map((s) => {
    const old = prevSkills.get(s.id);
    const oldSup = new Set((old?.supports ?? []).map((g) => g.id));
    return {
      ...s,
      isNew: !!prev && !old,
      newSupports: new Set(prev ? s.supports.filter((g) => !oldSup.has(g.id)).map((g) => g.id) : []),
    };
  });
  const ids = new Set(stage.skills.map((s) => s.id));
  const dropped = (prev?.skills ?? []).filter((s) => !ids.has(s.id)).map((s) => s.name);
  const prevNodes = new Set(prev?.passive_ids ?? []);
  const newNodes = prev ? stage.key_nodes.filter((n) => !prevNodes.has(n.id)) : stage.key_nodes;
  const prevItems = new Map((prev?.items ?? []).map((i) => [i.slot, itemKey(i)]));
  const items = stage.items.map((i) => ({ ...i, changed: !!prev && prevItems.get(i.slot) !== itemKey(i) }));
  return {
    index,
    stage,
    prev,
    next: book.stages[index + 1] ?? null,
    skills,
    dropped,
    passives: stage.passive_ids.length,
    passivesAdded: prev ? Math.max(0, stage.passive_ids.length - prev.passive_ids.length) : 0,
    newNodes,
    items,
  };
}

/** Tên ô trang bị dễ đọc. */
export function slotName(slot: string): string {
  return t.bookSlots[slot] ?? slot;
}
