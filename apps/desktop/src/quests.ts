// Danh sách quest cốt truyện PoE2 và cách tính quest nào xong, còn sót, đang ở đây.
// Dữ liệu viết tay (data/poe2_quests.json), đối chiếu với poe2db cho game 1.0.
import data from "./data/poe2_quests.json";
import { canonicalArea, routeView } from "./actRoute";
import type { GuideState, QuestMark } from "./types";

type Text = { vi: string; en: string };

export interface Quest {
  id: string;
  act: number;
  /** main = cốt truyện chính, bonus = thưởng vĩnh viễn, side = quest phụ khác. */
  kind: "main" | "bonus" | "side";
  areas: string[];
  name: string;
  task: Text;
  reward?: Text;
  /** Node thưởng trong cây passive của PoB (bảng poe2_quest_rewards.json). */
  node?: number;
  /** Đã vào một trong các khu vực này thì chắc chắn đã xong ("G2_*" = cả act 2). */
  doneBy?: string[];
}

export const QUESTS = (data as { quests: Quest[] }).quests;
export const QUEST_ACTS = [...new Set(QUESTS.map((q) => q.act))];

/** likely = log chỉ cho biết đã gặp boss; left = đã rời khu vực mà chưa thấy xong. */
export type QuestState = "done" | "likely" | "left" | "todo";

export interface QuestRow {
  q: Quest;
  state: QuestState;
  here: boolean;
}

export interface QuestView {
  /** Act đang chơi. */
  act: number;
  rows: QuestRow[];
  /** Quest chưa xong ở khu vực đang đứng. */
  here: QuestRow[];
  /** Thưởng vĩnh viễn / quest phụ đã đi qua mà chưa xác nhận xong. */
  left: QuestRow[];
  bonusDone: number;
  bonusTotal: number;
}

export function questView(g: Pick<GuideState, "visited" | "area" | "quests"> | null): QuestView {
  const visited = (g?.visited ?? []).map(canonicalArea);
  const seen = new Set(visited);
  const areaId = g?.area?.id ? canonicalArea(g.area.id) : null;
  const marks: Record<string, QuestMark> = g?.quests ?? {};
  const reached = (p: string) => (p.endsWith("*") ? visited.some((v) => v.startsWith(p.slice(0, -1))) : seen.has(p));
  const act = routeView(g?.visited ?? [], areaId).act.act;
  const rows = QUESTS.map((q): QuestRow => {
    const m = marks[q.id];
    const here = !!areaId && q.areas.includes(areaId);
    let state: QuestState = "todo";
    if (m === "auto" || m === "done") state = "done";
    else if (m !== "undone" && q.doneBy?.some(reached)) state = "done";
    else if (m === "likely") state = "likely";
    else if (q.kind !== "main" && !here && q.areas.some((a) => seen.has(a))) state = "left";
    return { q, state, here };
  });
  const bonus = rows.filter((r) => r.q.kind === "bonus");
  return {
    act,
    rows,
    here: rows.filter((r) => r.here && r.state !== "done"),
    left: rows.filter((r) => !r.here && (r.state === "left" || r.state === "likely")),
    bonusDone: bonus.filter((r) => r.state === "done").length,
    bonusTotal: bonus.length,
  };
}
