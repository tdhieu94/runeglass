// Món vừa Ctrl+D có những dòng nào build đang theo cần ở ô đó (guide hoặc build app dựng).
// Chỉ đánh dấu dòng; món có đáng mặc hay không là do "Hợp build?" đo bằng PoB.
import type { GuideBookItem, ParsedItem } from "./types";

/** Ô trong file .build mà một loại đồ PoE2 mặc được. */
export function guideSlots(itemClass: string): string[] {
  const c = itemClass.toLowerCase();
  if (c.startsWith("ring")) return ["Ring1", "Ring2"];
  if (c.startsWith("amulet")) return ["Amulet1"];
  if (c.startsWith("belt")) return ["Belt1"];
  if (c.startsWith("helmet")) return ["Helm1"];
  if (c.startsWith("body armour")) return ["BodyArmour1"];
  if (c.startsWith("glove")) return ["Gloves1"];
  if (c.startsWith("boot")) return ["Boots1"];
  if (/shield|buckler|foci|focus|quiver/.test(c)) return ["Offhand1"];
  // Vũ khí một tay có thể cầm ở tay phụ.
  if (/one hand|wand|dagger|claw|sceptre|spear|flail/.test(c)) return ["Weapon1", "Offhand1"];
  if (/two hand|bow|stave|staff|quarterstaff|crossbow|talisman|mace|sword|axe/.test(c)) return ["Weapon1"];
  return [];
}

// Từ viết tắt hay gặp trong guide -> chữ trong dòng mod của game.
const ALIASES: [RegExp, string][] = [
  [/\bele\b/g, "elemental"],
  [/\b(res|resist|resists|resistances)\b/g, "resistance"],
  [/\bms\b/g, "movement speed"],
  [/\bmove speed\b/g, "movement speed"],
  [/\bes\b/g, "energy shield"],
  [/\b(hp|health)\b/g, "life"],
  [/\bcrit\b/g, "critical"],
  [/\b(as|atk speed)\b/g, "attack speed"],
  [/\bcs\b/g, "cast speed"],
  [/\bphys\b/g, "physical"],
  [/\bint\b/g, "intelligence"],
  [/\bdex\b/g, "dexterity"],
  [/\bstr\b/g, "strength"],
  [/\b(gems?|levels?)\b/g, "level"],
];

const STOP = new Set([
  "to", "of", "all", "the", "and", "a", "an", "increased", "more", "added", "adds", "maximum", "max", "flat",
  "gain", "with", "on", "for", "per", "skills", "skill", "level", "your", "is", "if", "possible", "good", "nice",
  "high", "roll", "rolls", "any", "stat", "stats", "mod", "mods", "plus", "global",
]);

function norm(s: string): string {
  let x = s.toLowerCase();
  x = x.replace(/^\s*\d+\s*[.)-]\s*/, ""); // "1. " ở đầu dòng ưu tiên
  x = x.replace(/\([^)]*\)/g, " "); // ghi chú trong ngoặc
  for (const [re, to] of ALIASES) x = x.replace(re, to);
  x = x.replace(/resistances/g, "resistance");
  return x.replace(/[^a-z ]+/g, " ").replace(/\s+/g, " ").trim();
}

const words = (s: string) => norm(s).split(" ").filter((w) => w && !STOP.has(w));

const ELEMENTS = ["fire", "cold", "lightning"];
const ATTRS = ["strength", "dexterity", "intelligence"];

/** Một ý (đã tách) trong dòng guide có khớp dòng mod không. */
function partMatches(part: string, mod: string): boolean {
  const g = words(part);
  if (!g.length) return false;
  const m = norm(mod);
  const has = (w: string) => m.includes(w);
  const gs = g.join(" ");
  // Kháng nguyên tố chung: khớp kháng lửa/lạnh/sét hoặc kháng mọi nguyên tố.
  if (gs === "elemental resistance") return has("resistance") && (has("elemental") || ELEMENTS.some(has));
  if (gs === "resistance") return has("resistance");
  if (gs === "attributes" || gs === "attribute") return has("attributes") || ATTRS.some(has);
  // "Life" trơn trong guide là máu tối đa, không phải hồi máu hay hút máu.
  if (gs === "life" || gs === "mana") return new RegExp(`maximum ${gs}\\b`).test(m) || m === gs;
  return g.every((w) => has(w));
}

/** Dòng ưu tiên của guide có khớp dòng mod không ("Life / Mana" khớp khi có một trong hai). */
export function lineMatches(line: string, mod: string): boolean {
  return line
    .replace(/^\s*\d+\s*[.)-]\s*/, "")
    .split(/\s*(?:\/|,|&|\bor\b|\+(?=\s*[a-zA-Z]{3}))\s*/)
    .some((p) => partMatches(p, mod));
}

export interface GuideLineCheck {
  line: string;
  /** Dòng mod khớp (nếu có). */
  mod: string | null;
}

export interface GuideItemCheck {
  slot: string;
  guide: GuideBookItem;
  /** Món này đúng unique guide dùng. */
  uniqueMatch: boolean;
  /** Đúng loại đồ guide ghi (dòng đầu ghi chú). */
  baseMatch: boolean;
  lines: GuideLineCheck[];
  hits: number;
  /** Có dòng ưu tiên số 1 không. */
  topHit: boolean;
}

/** Bỏ số thứ tự ở đầu dòng ưu tiên để hiển thị. */
export const cleanLine = (l: string) => l.replace(/^\s*\d+\s*[.)-]\s*/, "").trim();

/** So món đồ với từng ô guide (của giai đoạn đang theo) mà nó mặc được; ô hợp nhất đứng đầu. */
export function checkItem(stage: { items: GuideBookItem[] }, item: ParsedItem): GuideItemCheck[] {
  const mods = item.mods.filter((m) => m.kind !== "enchant").map((m) => m.text);
  const out: GuideItemCheck[] = [];
  for (const slot of guideSlots(item.item_class)) {
    const g = stage.items.find((i) => i.slot === slot);
    if (!g) continue;
    const used = new Set<string>();
    const lines = g.lines.map((line) => {
      const mod = mods.find((m) => !used.has(m) && lineMatches(line, m)) ?? null;
      if (mod) used.add(mod);
      return { line: cleanLine(line), mod };
    });
    const eq = (a: string | null, b: string) => !!a && a.trim().toLowerCase() === b.trim().toLowerCase();
    out.push({
      slot,
      guide: g,
      uniqueMatch: !!g.unique && (eq(g.unique, item.name) || eq(g.unique, `${item.name} ${item.base_type}`)),
      baseMatch: eq(g.base, item.base_type) || eq(g.unique ?? null, item.base_type),
      lines,
      hits: lines.filter((l) => l.mod).length,
      topHit: !!lines[0]?.mod,
    });
  }
  return out.sort((a, b) => Number(b.uniqueMatch) - Number(a.uniqueMatch) || Number(b.topHit) - Number(a.topHit) || b.hits - a.hits);
}
