// Lộ trình cốt truyện PoE2: act, khu vực, level khu vực, waypoint, boss.
// Dữ liệu sinh từ world_areas.json của GGG (tools/datapack/acts.py), cập nhật theo patch.
import acts from "./data/poe2_acts.json";

export interface RouteArea {
  id: string;
  name: string;
  level: number;
  wp: boolean;
  boss: boolean;
}

export interface RouteAct {
  act: number;
  town: { id: string; name: string } | null;
  areas: RouteArea[];
}

export let ROUTE: RouteAct[] = (acts as { acts: RouteAct[] }).acts;

/** Dùng lộ trình tải về lúc chạy (mới hơn bản nhúng) nếu app có. Gọi trước khi dựng giao diện. */
export function setRoute(data: unknown) {
  const list = (data as { acts?: RouteAct[] } | null)?.acts;
  if (Array.isArray(list) && list.length && list.every((a) => typeof a.act === "number" && Array.isArray(a.areas))) {
    ROUTE = list;
  }
}

/** G2_3a -> G2_3: biến thể của cùng khu vực (khớp canonical() trong acts.py). */
export function canonicalArea(id: string): string {
  return id.replace(/(\d)[a-z]$/, "$1");
}

export function actOf(id: string): number | null {
  const m = /^G(\d+)_/.exec(id);
  return m ? Number(m[1]) : null;
}

export type AreaMark = "done" | "here" | "todo";

export interface RouteView {
  act: RouteAct;
  done: number;
  total: number;
  /** Khu vực chưa vào, theo thứ tự level, tối đa 3. */
  next: RouteArea[];
  /** Khu vực đang đứng (nếu là khu vực cốt truyện). */
  here: RouteArea | null;
  marks: Map<string, AreaMark>;
  /** Act kế tiếp khi act này đã vào hết khu vực. */
  nextAct: RouteAct | null;
}

/**
 * Tính tiến độ act hiện tại từ danh sách khu vực đã vào và khu vực đang đứng.
 * Act hiện tại = act của khu vực đang đứng; ở hideout/ngoài cốt truyện thì lấy act
 * cao nhất đã vào.
 */
export function routeView(visited: string[], areaId: string | null): RouteView {
  const seen = new Set(visited.map(canonicalArea));
  const hereId = areaId ? canonicalArea(areaId) : null;
  let actNo = hereId ? actOf(hereId) : null;
  if (actNo === null || !ROUTE.some((a) => a.act === actNo)) {
    actNo = Math.max(1, ...[...seen].map((id) => actOf(id) ?? 0));
  }
  const act = ROUTE.find((a) => a.act === actNo) ?? ROUTE[0];
  const marks = new Map<string, AreaMark>();
  for (const a of act.areas) marks.set(a.id, a.id === hereId ? "here" : seen.has(a.id) ? "done" : "todo");
  const done = act.areas.filter((a) => marks.get(a.id) !== "todo").length;
  const next = act.areas.filter((a) => marks.get(a.id) === "todo").slice(0, 3);
  const idx = ROUTE.indexOf(act);
  return {
    act,
    done,
    total: act.areas.length,
    next,
    here: act.areas.find((a) => a.id === hereId) ?? null,
    marks,
    nextAct: next.length === 0 ? ROUTE[idx + 1] ?? null : null,
  };
}
