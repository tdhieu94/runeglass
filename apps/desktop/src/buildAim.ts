// Hướng build và cách nói về thay đổi chỉ số, dùng chung cho cố vấn (tab Build) và "Hợp build?" (Ctrl+D).
// Hướng lưu trong cài đặt (`build_aim`); cách chấm theo hướng nằm ở crates/pobengine/src/advise.rs.
import { items as bosses } from "../../../crates/buildgen/data/codex/bosses.json";
import { purposes } from "../../../crates/buildgen/data/codex/purposes.json";
import { lang, t } from "./i18n";
import type { AdviceStats, BossResist, BuildAim, BuildDirection, FlaskPick, FlaskRule, Heal, SkillCycle } from "./types";

/** Tên công dụng của một dòng chỉ số hay support, lấy từ từ điển game. */
export const purposeNames = (ids: string[]) => ids.map((id) => purposes.find((p) => p.id === id)?.[lang.value] ?? id).join(", ");

export const GOALS: BuildAim["goal"][] = ["balanced", "offence", "defence"];
export const DAMAGE = ["auto", "Physical", "Fire", "Cold", "Lightning", "Chaos", "any"];
export const STYLE = ["auto", "crit", "dot", "any"];
export const FIGHTS: BuildAim["fight"][] = ["both", "clear", "boss"];
export const DEFAULT_AIM: BuildAim = { goal: "balanced", damage: "auto", style: "auto", fight: "both", boss: "" };
/** Boss có trong từ điển, "" là chưa chọn. */
export const BOSSES = ["", ...[...bosses].sort((a, b) => a.name.localeCompare(b.name)).map((b) => b.id)];
export const bossNames = (): Record<string, string> => ({ "": t.adBossNone, ...Object.fromEntries(bosses.map((b) => [b.id, b.name])) });

/** Đang tính theo kháng nào, và DPS nếu theo mức mặc định của Path of Building khi hai số khác nhau. */
export function bossText(b: BossResist): string {
  const n = (x: number) => Math.round(x).toLocaleString();
  const element = (e: string) => t.adTypes[e[0].toUpperCase() + e.slice(1)];
  const c = b.chosen;
  const res = c?.resist;
  return [
    !c ? t.asBoss(b.resist, bosses.length) : !res ? t.asBossUnknown(c.name, b.resist)
      : t.asBossChosen(c.name, (["fire", "cold", "lightning", "chaos"] as const).map((e) => `${element(e)} ${res[e]}%`).join(", ")),
    !c && b.standard && t.asBossStandard,
    c?.typed.length && t.asBossTyped(c.typed.map(element).join(", ")),
    n(b.dps) !== n(b.pob) && t.asBossDps(n(b.dps), b.pob_resist, n(b.pob)),
  ].filter(Boolean).join(" ");
}

/** Tên ô đồ của PoB cho người đọc. Ổ jewel ("Jewel 1234") gọi theo notable gần nhất. */
export const gearSlot = (slot: string, place: string | null = null) => (slot.startsWith("Jewel ") ? t.jewelSlot(place) : t.scSlots[slot] ?? slot);

const healText = (h: Heal) => t.flHeal(Math.round(h.first), Math.round(h.total), Math.round(h.uses));
/** Vì sao flask hoặc charm được chấm như vậy. */
export function flaskWhy(r: FlaskRule): string {
  if (r.why !== "flask") return t.flWhy[r.why](Math.round(r.value ?? 0));
  return [r.new && healText(r.new), r.now && `${t.flNow}: ${healText(r.now)}`].filter(Boolean).join(" ");
}
/** Lý do theo ô, cho `notes` của GearList. */
export const flaskNotes = (l: FlaskPick[]) => Object.fromEntries(l.map((p) => [p.slot, flaskWhy(p)]));

/** Liquid emotion cần để anoint, gộp các loại trùng; `extra` ghi thêm sau tên (giá). */
export const emotionText = (list: string[], extra: (e: string) => string = () => "") => [...new Set(list)].map((e) => {
  const n = list.filter((x) => x === e).length;
  return (n > 1 ? `${n}x ` : "") + e + extra(e);
}).join(", ");

export interface Delta {
  label: string;
  text: string;
  good: boolean;
}

/** Hướng đang giữ, ví dụ "Chaos, Chí mạng"; rỗng khi build chưa rõ hướng. */
export const keptText = (d: BuildDirection) => [d.type && t.adTypes[d.type], d.style && t.adStyles[d.style]].filter(Boolean).join(", ");

/** Hướng đầy đủ kèm mục tiêu, để ghi cạnh kết quả. */
export const aimText = (a: BuildAim, d: BuildDirection) =>
  [keptText(d) || t.adTypes.any, t.adGoals[a.goal], `${t.adFight}: ${t.adFights[a.fight]}`, a.boss && bossNames()[a.boss]].filter(Boolean).join(" · ");

/** Cả vòng khác với phần Path of Building tính: nhiều phần, hoặc một phần trúng nhiều nhát. */
export const cycleJoined = (c: SkillCycle) => c.parts.length > 1 || c.parts.some((p) => (p.hits ?? 1) > 1);

/** Vòng đánh có gì đáng nói: nhiều phần, cần skill khác, hoặc chưa chắc. */
export const cycleShown = (c: SkillCycle) => !!(c.unsure || c.chosen || c.uses || c.needs.length || cycleJoined(c));

/** Từng phần của vòng đánh thành chữ. */
export const cycleParts = (c: SkillCycle) =>
  c.parts.map((p) => {
    const share = Math.round((100 * p.dps) / c.dps);
    const how = p.hits === undefined ? t.cyLasting : p.delay ? t.cyDelay(p.delay) : p.hits > 1 ? t.cyHits(p.hits) : "";
    return `${p.label}: ${share}%${how && `, ${how}`}`;
  });

/** Phần thời gian (0 đến 1) thành phần trăm, chưa đủ thì không bao giờ ghi 100%. */
export const sharePct = (x: number) => (x >= 1 ? 100 : Math.min(99, Math.round(100 * x)));

/** Thay đổi đáng kể từ `a` sang `b`. */
export function statDelta(a: AdviceStats, b: AdviceStats): Delta[] {
  const out: Delta[] = [];
  for (const [label, x, y] of [["DPS", a.dps, b.dps], [t.adAmbush, a.ambush, b.ambush], [t.adHit, a.hit, b.hit], [t.adManaBare, a.uptime_bare, b.uptime_bare], [t.adMana, a.uptime, b.uptime], [t.adClear, a.clear, b.clear], [t.adArea, a.area, b.area], [t.adTargets, a.targets, b.targets], [t.adCrit, a.crit, b.crit]] as [string, number, number][]) {
    const p = x > 0 ? (100 * (y - x)) / x : 0;
    if (Math.abs(p) >= 0.5) out.push({ label, text: `${p > 0 ? "+" : ""}${p.toFixed(0)}%`, good: p > 0 });
  }
  const lack = Math.round(a.attribute_lack - b.attribute_lack);
  if (lack) out.push({ label: t.adLack, text: `${lack > 0 ? "-" : "+"}${Math.abs(lack)}`, good: lack > 0 });
  return out;
}

/** Như `statDelta`, thêm máu, ES và kháng: thứ người chơi cần thấy khi so một món đồ. */
export function itemDelta(a: AdviceStats, b: AdviceStats): Delta[] {
  const out = statDelta(a, b);
  for (const [label, x, y, unit] of [[t.stLife, a.life, b.life, ""], [t.stEs, a.energy_shield, b.energy_shield, ""], [t.cmpFire, a.fire, b.fire, "%"], [t.cmpCold, a.cold, b.cold, "%"], [t.cmpLightning, a.lightning, b.lightning, "%"], [t.cmpChaos, a.chaos, b.chaos, "%"]] as [string, number, number, string][]) {
    const d = Math.round(y - x);
    if (d) out.push({ label, text: `${d > 0 ? "+" : ""}${d}${unit}`, good: d > 0 });
  }
  return out;
}
