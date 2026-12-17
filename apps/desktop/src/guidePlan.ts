// Tính việc cần làm theo level từ build đang theo (dùng chung cho khung leveling và cửa sổ chính).
import type { GemPick, GenAlloc, GenBuild, GuideArea } from "./types";

export interface GuideGem extends GemPick {
  main: boolean;
  at: number;
}

export interface GuideView {
  ready: GuideGem[];
  upcoming: GuideGem[];
  /** Gem vừa mở trong 2 level gần nhất. */
  fresh: Set<string>;
  passivesDone: number;
  passivesTotal: number;
  nextNotables: GenAlloc[];
  dueNotables: GenAlloc[];
  nextAsc: GenAlloc | null;
  ascDone: number;
}

export function guideView(plan: GenBuild, level: number): GuideView {
  const gems: GuideGem[] = [
    { ...plan.main_skill, main: true, at: Math.max(1, plan.main_skill.unlock || 1) },
    ...plan.supports.map((s) => ({ ...s, main: false, at: Math.max(1, s.unlock || 1) })),
  ];
  const ready = gems.filter((g) => g.at <= level).sort((a, b) => Number(b.main) - Number(a.main) || b.at - a.at);
  const upcoming = gems.filter((g) => g.at > level).sort((a, b) => a.at - b.at).slice(0, 3);
  const fresh = new Set(ready.filter((g) => g.at > level - 2).map((g) => g.id));
  const byLevel = [...plan.passives].sort((a, b) => a.level - b.level);
  const notables = byLevel.filter((p) => p.notable);
  const asc = [...plan.ascendancy_nodes].sort((a, b) => a.level - b.level);
  return {
    ready,
    upcoming,
    fresh,
    passivesDone: byLevel.filter((p) => p.level <= level).length,
    passivesTotal: byLevel.length,
    nextNotables: notables.filter((p) => p.level > level).slice(0, 2),
    dueNotables: notables.filter((p) => p.level <= level && p.level > level - 3),
    nextAsc: asc.find((a) => a.level > level) ?? null,
    ascDone: asc.filter((a) => a.level <= level).length,
  };
}

/** Chênh lệch level khu vực so với nhân vật: dương = khu vực cao hơn. */
export function areaGap(area: GuideArea | null, level: number): number | null {
  if (!area || area.safe || !area.level) return null;
  return area.level - level;
}
