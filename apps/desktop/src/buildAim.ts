// Hướng build và cách nói về thay đổi chỉ số, dùng chung cho cố vấn (tab Build) và "Hợp build?" (Ctrl+D).
// Hướng lưu trong cài đặt (`build_aim`); cách chấm theo hướng nằm ở crates/pobengine/src/advise.rs.
import { items as bosses } from "../../../crates/buildgen/data/codex/bosses.json";
import { purposes } from "../../../crates/buildgen/data/codex/purposes.json";
import { FIGHT, lang, t } from "./i18n";
import type { AdviceStats, Alone, BossResist, BuildAim, BuildDirection, FlaskPick, FlaskRule, Fuel, Heal, Outcome, Pace, Paid, Reason, SkillCycle, Team, Tested, Upkeep } from "./types";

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
    b.typed.length && t.asBossTyped(b.typed.map(element).join(", ")),
    n(b.dps) !== n(b.pob) && t.asBossDps(n(b.dps), b.pob_resist, n(b.pob)),
  ].filter(Boolean).join(" ");
}

/** Tên ô đồ của PoB cho người đọc. Ổ jewel ("Jewel 1234") gọi theo notable gần nhất. */
export const gearSlot = (slot: string, place: string | null = null) => (slot.startsWith("Jewel ") ? t.jewelSlot(place) : t.scSlots[slot] ?? slot);

const healText = (h: Heal) => [t.flHeal(Math.round(h.first), Math.round(h.total), Math.round(h.uses)), h.map != null && t.flMap(Math.round(h.map))].filter(Boolean).join(" ");
/** Mana hoặc Life mỗi giây từ flask đang đeo ra từ đâu: mỗi lần hồi bao nhiêu, uống mấy lần, trong trận dài bao lâu. */
export const flaskText = (kind: "Mana" | "Life", x: Upkeep) =>
  (x.flask > 0 ? t.fkUse(kind, whole(x.each), `${+x.uses.toFixed(1)}`, x.fight, whole(x.flask)) : t.fkNone(kind));
/** Vì sao flask hoặc charm được chấm như vậy. */
export function flaskWhy(r: FlaskRule): string {
  if (r.why !== "flask") return [t.flWhy[r.why](Math.round(r.value ?? 0)), r.times && t.flTimes(Math.round(r.times.uses), Math.round(r.times.map))].filter(Boolean).join(" ");
  return [r.new && healText(r.new), r.now && `${t.flNow}: ${healText(r.now)}`].filter(Boolean).join(" ");
}
/** Trạng thái trong PoB thành chữ: "conditionEnemyShocked" -> "Shocked". */
export const stateName = (v: string) => t.stateNames[v] ?? v.replace(/^condition(Enemy)?/, "").replace(/([a-z])([A-Z])/g, "$1 $2");

/** Nhãn của build trong kho và ở tab Tạo build: phải uống flask Mana mới đủ, hay uống đều vẫn thiếu gì. */
export function upkeepNotes(c: { mana?: Paid | null; life_cost?: Paid | null }): { label: string; text: string }[] {
  const out: { label: string; text: string }[] = [];
  for (const [kind, p] of [["Mana", c.mana], ["Life", c.life_cost]] as const) {
    if (p && p.drink < 1) out.push({ label: t.labShort(kind), text: t.labShortNote(kind, sharePct(p.drink), sharePct(p.bare)) });
    else if (p) out.push({ label: t.labDrink(kind), text: t.labDrinkNote(kind, sharePct(p.bare)) });
  }
  return out;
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

const whole = (n: number) => Math.round(n).toLocaleString();
/** "Chaos 2,087"; `null` là miễn nhiễm mọi hệ. */
export const hitText = (o: Outcome) => (o.hit === null ? t.rsImmune : `${o.lowest.map((e) => t.adTypes[e]).join(", ")} ${whole(o.hit)}`);
export const packsText = (o: Outcome) => o.packs.toLocaleString(undefined, { maximumFractionDigits: 1, minimumFractionDigits: 1 });

export interface ResultRow {
  label: string;
  from: string;
  to: string;
  /** Rỗng khi số không đổi. */
  change: string;
  good: boolean;
}
const resultRow = (label: string, x: number | null, y: number | null, from: string, to: string): ResultRow => {
  const p = x !== null && y !== null && x > 0 ? (100 * (y - x)) / x : 0;
  // Đổi dưới 0,5% thì vẫn hiện hai số, nhưng không gọi là tăng hay giảm.
  return { label, from, to, change: Math.abs(p) >= 0.5 ? `${p > 0 ? "+" : ""}${p.toFixed(0)}%` : "", good: p > 0 };
};
const dryHit = (o: Outcome) => o.hit_dry ?? o.hit;
const dryText = (o: Outcome) => (dryHit(o) === null ? t.rsImmune : whole(dryHit(o)!));
/** Số đệ: đệ tạm thời thì là số trung bình nên có khi lẻ. */
const some = (n: number) => n.toFixed(1).replace(/\.0$/, "");
/** Ba kết quả trước và sau một thay đổi, luôn đủ ba dòng; thêm số đệ khi nó đổi. */
export const resultRows = (a: Outcome, b: Outcome): ResultRow[] => [
  resultRow(t.rsBoss, a.boss, b.boss, whole(a.boss), whole(b.boss)),
  resultRow(t.rsHit, a.hit, b.hit, hitText(a), hitText(b)),
  // Số trên là khi Mana còn đầy. Đánh liên tục thiếu Mana thì thêm số khi Mana đã cạn.
  ...(typeof a.hit_dry === "number" || typeof b.hit_dry === "number" ? [resultRow(t.rsHitDry, dryHit(a), dryHit(b), dryText(a), dryText(b))] : []),
  resultRow(t.rsPacks, a.packs, b.packs, packsText(a), packsText(b)),
  ...(typeof a.minions === "number" && typeof b.minions === "number" && a.minions !== b.minions ? [resultRow(t.rsMinions, a.minions, b.minions, some(a.minions), some(b.minions))] : []),
];
/** Đòn chịu được của từng hệ, khi nó đổi khác hẳn hệ thấp nhất: dòng trên không nói thay được. Luật nhận thay đổi xét cả năm hệ. */
const otherHits = (a: Outcome, b: Outcome): ResultRow[] => {
  const change = (x: number | null, y: number | null) => (x === null || y === null ? (x === y ? 0 : y === null ? 100 : -100) : (100 * (y - x)) / x);
  const low = change(a.hit, b.hit);
  const text = (x: number | null) => (x === null ? t.rsImmune : whole(x));
  return Object.keys(b.hits)
    .filter((e) => Math.abs(change(a.hits[e], b.hits[e])) >= 1 && Math.abs(change(a.hits[e], b.hits[e]) - low) >= 1)
    .map((e) => resultRow(t.rsHitOf(t.adTypes[e]), a.hits[e], b.hits[e], text(a.hits[e]), text(b.hits[e])));
};
/** Đòn từng hệ, né, chặn và EHP: chỉ nêu số nào đổi. */
export const resultAside = (a: Outcome, b: Outcome): ResultRow[] => [
  ...otherHits(a, b),
  resultRow(t.rsEvade, a.evade, b.evade, `${Math.round(a.evade)}%`, `${Math.round(b.evade)}%`),
  resultRow(t.rsBlock, a.block, b.block, `${Math.round(a.block)}%`, `${Math.round(b.block)}%`),
  resultRow("EHP", a.ehp, b.ehp, whole(a.ehp), whole(b.ehp)),
].filter((r) => r.from !== r.to);

/** Thay đổi đáng kể từ `a` sang `b`, ngoài ba kết quả (`resultRows`) và phần để riêng (`resultAside`). */
export function statDelta(a: AdviceStats, b: AdviceStats): Delta[] {
  const out: Delta[] = [];
  for (const [label, x, y] of [[t.adAmbush, a.ambush, b.ambush], [t.adManaBare, a.uptime_bare, b.uptime_bare], [t.adMana, a.uptime, b.uptime], [t.adArea, a.area, b.area], [t.adTargets, a.targets, b.targets], [t.adCrit, a.crit, b.crit]] as [string, number, number][]) {
    const p = x > 0 ? (100 * (y - x)) / x : 0;
    if (Math.abs(p) >= 0.5) out.push({ label, text: `${p > 0 ? "+" : ""}${p.toFixed(0)}%`, good: p > 0 });
  }
  // Skill tốn Life: nêu Life mất mỗi giây, và phần thời gian trả nổi khi uống flask Life đều.
  const [cost, paid] = [a.life_use?.cost ?? 0, b.life_use?.cost ?? 0];
  if (Math.round(cost) !== Math.round(paid)) out.push({ label: t.adLifeCost, text: `${whole(cost)} → ${whole(paid)}`, good: paid < cost });
  const [pays, will] = [sharePct(a.life_use?.uptime ?? 1), sharePct(b.life_use?.uptime ?? 1)];
  if (pays !== will) out.push({ label: t.adLife, text: `${pays}% → ${will}%`, good: will > pays });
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

/** Hai bộ chỉ số không khác gì đáng nói. */
export const sameStats = (a: AdviceStats, b: AdviceStats) =>
  !itemDelta(a, b).length && !resultAside(a.result, b.result).length && resultRows(a.result, b.result).every((r) => r.from === r.to);

// Lý do và mức tin của câu khuyên, hiện bằng `WhyNote.vue`. Tên giả định theo id trong tools/knowledge/sources.json.
/** Dòng game có thể xuống hàng giữa chừng. */
export const oneLine = (l: string[]) => l.join("; ").replaceAll("\n", ", ");
const whyName = (id: string) => t.whyNames[id] ?? id;
const whyValue = (id: string, v: number) => (id === "darkness_full" ? t.whyDarkness[v ? 1 : 0] : id.endsWith("_flask") ? t.whyDrink[v ? 1 : 0] : `${v}${t.whyUnit[id] ?? ""}`);
/** Các giả định câu khuyên dựa vào, mỗi cái một lần. */
export const whyNames = (r: Reason) => [...new Set([...r.flips.map((f) => f.id), ...r.rests, ...(r.ticked.length ? ["ticked"] : [])])].map(whyName).join(", ");
/** Số nào làm câu khuyên đổi. */
export const whyFlips = (r: Reason) => r.flips.map((f) => {
  // Chỉ hỏng ở một đầu: nói thẳng câu này dành cho trận dài hay trận ngắn.
  if (f.id === "fight_length" && !f.other && r.flips.filter((x) => x.id === f.id).length === 1) return t.whyFight(f.value < FIGHT, f.value);
  const at = f.id.endsWith("_flask") ? `${whyValue(f.id, f.value)} ${whyName(f.id)}` : [whyName(f.id), f.id !== "darkness_full" && t.whyIs, whyValue(f.id, f.value)].filter(Boolean).join(" ");
  return f.other ? t.whyOther(at, f.other, oneLine(f.limits)) : t.whyFlip(at);
});
/** Phần này làm mặt nào tăng, hoặc giữ điều kiện nào. */
export const whyLine = (l: Reason["lines"][number]) =>
  [l.on && `${t.trAxisShort[l.on]} +${Math.max(1, Math.round(100 * Math.expm1(l.gain)))}%`, l.need && t.whyNeed[l.need]].filter(Boolean).join(", ");
/** Các giả định đã thử mà câu khuyên vẫn đúng ở cả hai đầu. */
export const heldText = (r: Reason, tested: Tested[]) => tested.filter((x) => !r.flips.some((f) => f.id === x.id))
  .map((x) => `${whyName(x.id)} ${t.whyRange(whyValue(x.id, x.low), whyValue(x.id, x.high))}`).join(", ");

/** Nên bấm skill phụ này thế nào, theo số đo của `PACE`. */
export function paceText(p: Pace): string {
  const boss = p.alone ? t.asPaceAlone[p.alone] ?? t.asPaceOff : p.every ? t.asPace(p.every.toFixed(1), sharePct(p.busy ?? 0)) : t.asPaceOff;
  return [boss, p.map && t.asPaceMap(p.map.toFixed(1))].filter(Boolean).join(" ");
}

/** Charge, Infusion mà skill chính tiêu: mỗi loại một câu, rồi câu chung. `alone`: skill chính không đánh được boss đứng một mình. */
export function fuelText(f: Fuel, alone = false): string[] {
  const name = (k: string) => t.fuelNames[k] ?? k;
  const out: string[] = [];
  for (const k of f.kinds) {
    if (f.counted) {
      out.push(k.ticked ? t.asFuelTicked(name(k.kind)) : f.required ? t.asFuelRequiredUnticked(name(k.kind)) : t.asFuelUnticked(name(k.kind)));
      continue;
    }
    const made = (k.sources ?? []).map((s) => s.skill).join(", ");
    // Có cũng không thêm DPS lên boss: câu ở dưới nói lý do, Charge tạo được thì để cho Barrage.
    if (f.none) {
      if (f.barrage && made) out.push(t.asFuelForBarrage(name(k.kind), made));
      continue;
    }
    const from = (k.sources ?? []).map((s) => t.asFuelSource(s.skill, s.every.toFixed(1), s.gain.toFixed(1).replace(/\.0$/, ""), sharePct(s.busy ?? 0), !!s.timed));
    const line = [
      k.share > 0 && from.length ? t.asFuel(name(k.kind), from.join(", "), Math.max(1, sharePct(k.share))) : f.required ? t.asFuelRequired(name(k.kind)) : t.asFuelNone(name(k.kind)),
      (k.hunt ?? 0) >= 0.01 && t.asFuelHunt(sharePct(k.hunt!)),
      k.blocked?.length && t.asFuelBlocked(k.blocked.map((b) => `${b.skill} (${t.fuelBlocked[b.why] ?? b.why})`).join(", ")),
    ];
    out.push(line.filter(Boolean).join(" "));
  }
  if (f.none && t.asFuelUseless[f.none]) out.push(t.asFuelUseless[f.none]);
  const s = f.storm;
  if (f.counted) {
    out.push(...(f.once ?? []).map((k) => t.asFuelOnce[k] ?? k));
    if (s?.attacks) out.push(t.asStormAttacks);
    else if (s) out.push(t.asStormNeeds((s.base ?? 0).toFixed(1), (s.grow ?? 0).toFixed(1)) + (s.dry ? ` ${t.asStormDry(s.dry.toFixed(1))}` : ""));
    return out;
  }
  if (f.barrage) out.push(t.asFuelBarrage(f.barrage.toFixed(1)));
  if (f.mark) out.push(t.asFuelMark(f.mark.toFixed(1)));
  for (const m of f.marks ?? []) {
    const on = m.every && m.gap ? t.asFuelBuff(m.skill, m.state, m.every.toFixed(1), m.gap.toFixed(1), Math.max(1, sharePct(m.share))) : (m.never ? t.asFuelBuffNever : t.asFuelBuffOff)(m.skill, m.state);
    out.push([on, !m.never && (m.hunt ?? 0) >= 0.01 && t.asFuelBuffHunt(sharePct(m.hunt!)), !m.never && t.asFuelBuffNote].filter(Boolean).join(" "));
  }
  if (s) {
    const on = s.never ? t.asStormNever : alone ? t.asStormAlone : s.every ? t.asStorm(s.every.toFixed(1), (s.hold ?? 0).toFixed(1), Math.max(1, sharePct(s.share ?? 0)), (s.drain ?? 0).toFixed(1)) : t.asStormOff;
    out.push([on, !s.never && (s.hunt ?? 0) >= 0.01 && t.asStormHunt(sharePct(s.hunt!)), !s.never && t.asStormNote].filter(Boolean).join(" "));
  }
  if (typeof f.without === "number" && f.without >= 1 && f.kinds.some((k) => k.sources?.length)) out.push(t.asFuelWithout(Math.round(f.without).toLocaleString()));
  const infusion = f.kinds.some((k) => !k.kind.match(/Frenzy|Power/) && k.sources?.length);
  if (f.barrage || f.mark || f.kinds.some((k) => k.share > 0 || (k.hunt ?? 0) > 0)) out.push(infusion ? t.asFuelNoteRemnant : t.asFuelNote);
  return out;
}

/** Đang tính mấy đệ, vì sao, chúng có mặt bao lâu, và thứ chưa tính. */
export function teamText(m: Team): string[] {
  const n = some(m.count);
  const count = m.how === "spirit" ? t.asTeamSpirit(n, whole(m.spirit ?? 0), whole(m.cost ?? 0))
    : m.how === "pack" ? t.asTeamPack(n)
    : m.how === "typed" ? t.asTeamTyped(n)
    : m.how === "one" ? t.asTeamOne
    : m.how === "swarm" ? t.asTeamSwarm(n, some(1 / (m.rate || 1)))
    : m.how === "fire" ? (m.count > 0 ? t.asTeamFire(n, m.source ?? "", (m.rate ?? 0).toFixed(1), some(m.lasts ?? 0), whole(m.limit ?? 0), m.burst && m.rate ? t.asTeamBurst(whole(m.burst), some(m.burst / m.rate)) : "") : t.asTeamFireNone)
    : t.asTeamUnknown;
  if (m.count <= 0) return [count];
  return [
    count,
    m.lives && m.revive ? t.asTeamAlive(whole(m.full), whole(m.dps), sharePct(m.up), m.lives, some(m.revive)) : m.undying ? t.asTeamUndying : "",
    t.asTeamEach(whole(m.each), m.life ? whole(m.life) : "", m.hit ? whole(m.hit) : ""),
    m.commanded ? t.asTeamCommanded(m.skill) : "",
    m.commands?.length ? t.asTeamCommands(m.commands.join(", ")) : "",
  ].filter(Boolean);
}

export const aloneText = (a: Alone) => (a.counted ? t.asAloneCounted : t.asAloneZero)(a.skill, t.asAlone[a.why] ?? a.why);
