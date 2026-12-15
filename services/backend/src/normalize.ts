// Gộp các phản hồi poe.ninja (PoE2) thành một bảng giá gọn cho app desktop.
// Giá trị luôn tính theo "primary" của league (hiện tại là Divine Orb).

export interface NinjaCore {
  primary: string;
  secondary: string;
  rates: Record<string, number>;
  items?: { id: string; name: string }[];
}

export interface ExchangeOverview {
  core: NinjaCore;
  lines: { id: string; primaryValue: number; volumePrimaryValue?: number }[];
  items: { id: string; name: string; category?: string }[];
}

export interface StashOverview {
  core: NinjaCore;
  lines: {
    name: string;
    baseType?: string;
    variant?: string | null;
    category?: string;
    primaryValue: number;
    listingCount?: number;
    corrupted?: boolean;
  }[];
}

export interface PriceEntry {
  name: string;
  baseType?: string;
  variant?: string;
  category: string;
  /** Giá theo đơn vị primary (Divine Orb). */
  value: number;
  /** Số listing (unique) hoặc khối lượng giao dịch (currency), để app cảnh báo giá thiếu tin cậy. */
  confidence: number;
}

export interface PriceTable {
  game: "poe2";
  league: string;
  primary: string;
  /** Số đơn vị mỗi loại currency đổi được 1 primary, ví dụ exalted: 150. */
  rates: Record<string, number>;
  updatedAt: string;
  entries: PriceEntry[];
}

export function fromExchange(o: ExchangeOverview, category: string): PriceEntry[] {
  const names = new Map(o.items.map((i) => [i.id, i.name]));
  const out: PriceEntry[] = [];
  for (const l of o.lines) {
    const name = names.get(l.id);
    if (!name || !(l.primaryValue > 0)) continue;
    out.push({ name, category, value: l.primaryValue, confidence: l.volumePrimaryValue ?? 0 });
  }
  return out;
}

export function fromStash(o: StashOverview, category: string): PriceEntry[] {
  return o.lines
    .filter((l) => l.primaryValue > 0 && !l.corrupted)
    .map((l) => ({
      name: l.name,
      baseType: l.baseType,
      variant: l.variant ?? undefined,
      category: l.category ?? category,
      value: l.primaryValue,
      confidence: l.listingCount ?? 0,
    }));
}

export function buildTable(league: string, core: NinjaCore, parts: PriceEntry[][], now: Date): PriceTable {
  return {
    game: "poe2",
    league,
    primary: core.primary,
    rates: core.rates,
    updatedAt: now.toISOString(),
    entries: parts.flat(),
  };
}
