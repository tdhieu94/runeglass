// Thưởng quest vĩnh viễn của nhân vật: chỉ số đã nhận lấy từ mã PoB, tiến độ quest lấy từ
// quest tracking (Client.txt và đánh dấu tay).
import data from "./data/poe2_quest_rewards.json";
import { actOf, canonicalArea, ROUTE } from "./actRoute";
import { questView, type Quest } from "./quests";
import type { GuideState } from "./types";

export interface RewardNode {
  name: string;
  stats: string[];
  options?: { id: number; name: string; stats: string[] }[];
}

export const REWARDS = (data as { nodes: Record<string, RewardNode> }).nodes;

/**
 * have = có trong mã PoB; stale = tracking báo xong nhưng mã chưa có; missing = chưa nhận;
 * later = chưa chơi tới; done / check = quest không có trong mã PoB, theo tracking. Log không ghi
 * chắc chắn nên các quest này không bao giờ báo là thiếu.
 */
export type RewardState = "have" | "stale" | "missing" | "later" | "done" | "check";

export interface RewardRow {
  key: string;
  quest: Quest | null;
  place: string;
  node: RewardNode | null;
  picked: { name: string; stats: string[] } | null;
  state: RewardState;
}

export interface RewardView {
  /** act = 0: thưởng endgame. */
  acts: { act: number; rows: RewardRow[] }[];
  missing: number;
  /** Quest mã PoB xác nhận đã xong mà tracking chưa đánh dấu. */
  sync: string[];
}

const areaName = (id: string) => ROUTE.flatMap((a) => a.areas).find((a) => a.id === id)?.name ?? "";

export function rewardView(nodes: number[], variants: Record<string, number>, ascPoints: number, guide: GuideState | null): RewardView {
  const has = new Set(nodes);
  const tracked = !!guide?.visited.length;
  const reached = Math.max(0, ...(guide?.visited ?? []).map((v) => actOf(canonicalArea(v)) ?? 0));
  const row = (key: string, id: number, quest: Quest | null, place: string, questDone: boolean): RewardRow => {
    const node = REWARDS[id];
    const have = has.has(id);
    const option = node.options?.find((o) => o.id === variants[id]) ?? null;
    const later = tracked && !!quest && quest.act > reached;
    return {
      key, quest, place, node,
      picked: have ? (node.options ? option : node) : null,
      state: have ? "have" : questDone ? "stale" : later ? "later" : "missing",
    };
  };

  // Hai Trial đầu cho 2 điểm Ascendancy mỗi lần: điểm đã cộng trong mã PoB là bằng chứng đã qua.
  const trials: Record<string, boolean> = { "a2-ascend": ascPoints >= 1, "a3-chaos": ascPoints >= 3 };
  const rows: RewardRow[] = [];
  const sync: string[] = [];
  for (const { q, state } of questView(guide).rows) {
    if (q.kind !== "bonus") continue;
    const place = areaName(q.areas[0]);
    if (q.node && REWARDS[q.node]) {
      const r = row(q.id, q.node, q, place, tracked && state === "done");
      if (tracked && r.state === "have" && state !== "done") sync.push(q.id);
      rows.push(r);
    } else if (tracked) {
      const later = q.act > reached || (q.act === reached && state === "todo");
      const s = state === "done" || trials[q.id] ? "done" : later ? "later" : "check";
      if (s === "done" && state !== "done") sync.push(q.id);
      rows.push({ key: q.id, quest: q, place, node: null, picked: null, state: s });
    }
  }
  const missing = rows.filter((r) => r.state === "missing").length;

  // Node thưởng không thuộc quest cốt truyện (Expedition Logbook ở endgame): không tính là thiếu.
  const story = new Set(rows.map((r) => String(r.quest?.node)));
  const endgame = Object.keys(REWARDS)
    .filter((id) => !story.has(id))
    .map((id) => row(id, Number(id), null, "Expedition Logbook", false))
    .map((r): RewardRow => (r.state === "have" ? r : { ...r, state: "later" }));

  const acts = [...new Set(rows.map((r) => r.quest!.act))].map((act) => ({ act, rows: rows.filter((r) => r.quest!.act === act) }));
  return { acts: [...acts, { act: 0, rows: endgame }], missing, sync };
}
