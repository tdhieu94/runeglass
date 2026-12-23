// Tính việc cần làm theo level từ build đang theo (dùng chung cho khung leveling và cửa sổ chính).
import type { GemPick, GenAlloc, GenBuild, GuideArea, GuideClock } from "./types";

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

/**
 * Phần XP còn nhận được (0..1) khi level nhân vật lệch level khu vực. Đây là công thức cộng
 * đồng đo cho PoE1; PoE2 chưa có số chính thức nên chỉ hiện dạng ước tính.
 */
export function xpRate(area: GuideArea | null, level: number): number | null {
  const gap = areaGap(area, level);
  if (gap === null) return null;
  const over = Math.max(0, Math.abs(gap) - (3 + Math.floor(level / 16)));
  return Math.max(0.01, ((level + 5) / (level + 5 + over ** 2.5)) ** 1.5);
}

/** Khoảng lặng dài nhất vẫn tính là đang chơi, khớp GAP trong actclock.rs. */
const CLOCK_GAP = 15 * 60;

/** Giờ máy tính theo giây, cùng kiểu với giờ ghi trong Client.txt. */
export const localNow = () => Math.floor(Date.now() / 1000) - new Date().getTimezoneOffset() * 60;

/** Giây đã chơi act hiện tại và cả cốt truyện; null khi chưa có dữ liệu. */
export function actClock(c: GuideClock | null, now: number): { act: number; secs: number; total: number } | null {
  const secs = c?.times.secs ?? [];
  if (!c || !secs.length) return null;
  const extra = c.times.done || c.last === null ? 0 : Math.min(CLOCK_GAP, Math.max(0, now - c.last));
  return { act: secs.length, secs: secs[secs.length - 1] + extra, total: secs.reduce((a, b) => a + b, 0) + extra };
}

export function fmtClock(s: number): string {
  const two = (n: number) => String(n).padStart(2, "0");
  const [h, m] = [Math.floor(s / 3600), Math.floor(s / 60) % 60];
  return h ? `${h}:${two(m)}:${two(s % 60)}` : `${m}:${two(s % 60)}`;
}
