// Backend nhẹ của Runeglass (Cloudflare Worker).
// poe.ninja yêu cầu ứng dụng desktop đi qua backend riêng thay vì gọi thẳng từ máy người dùng:
// https://poe.ninja/docs/api. Worker này gọi poe.ninja tuần tự, cache kết quả,
// và trả về một bảng giá gộp cho mỗi league.

import { buildTable, fromExchange, fromStash, type ExchangeOverview, type PriceEntry, type StashOverview } from "./normalize";

export interface Env {
  CONTACT: string;
}

const NINJA = "https://poe.ninja/poe2/api/economy";
// PoE2 trên poe.ninja làm mới khoảng mỗi giờ.
const TABLE_TTL_SECONDS = 30 * 60;

export const BUNDLE_TYPES: Record<"poe1" | "poe2", { exchange: string[]; stash: string[] }> = {
  poe1: {
    exchange: [
      "Currency", "Fragment", "DivinationCard", "Oil", "Scarab", "Fossil", "Resonator", "Essence",
      "Artifact", "DeliriumOrb", "Omen", "Tattoo", "AllflameEmber", "Runegraft", "Incubator",
      "KalguuranRune",
    ],
    stash: [
      "UniqueWeapon", "UniqueArmour", "UniqueAccessory", "UniqueFlask", "UniqueJewel", "UniqueMap",
      "UniqueRelic", "UniqueTincture", "Invitation", "Vial",
    ],
  },
  poe2: { exchange: [], stash: [] },
};

export const EXCHANGE_TYPES = [
  "Currency", "Fragments", "Abyss", "UncutGems", "LineageSupportGems", "Essences", "SoulCores",
  "Idols", "Runes", "Ritual", "Expedition", "Delirium", "Breach", "Verisium", "Forgemarks",
];
export const STASH_TYPES = [
  "UniqueWeapons", "UniqueArmours", "UniqueAccessories", "UniqueFlasks", "UniqueCharms",
  "UniqueJewels", "UniqueSanctumRelics", "UniqueTablets", "PrecursorTablets",
];

// Cache trong bộ nhớ của isolate. Cache API không có tác dụng trên tên miền *.workers.dev,
// nên lớp này giữ cho poe.ninja không bị gọi lại mỗi request; cũng gộp các request đồng thời.
type Table = Awaited<ReturnType<typeof buildPriceTable>>;
const memory = new Map<string, { expires: number; table: Promise<Table> }>();

export function memoTable(league: string, build: () => Promise<Table>, now = Date.now()): Promise<Table> {
  const hit = memory.get(league);
  if (hit && hit.expires > now) return hit.table;
  const table = build();
  memory.set(league, { expires: now + TABLE_TTL_SECONDS * 1000, table });
  table.catch(() => memory.delete(league));
  return table;
}

BUNDLE_TYPES.poe2 = { exchange: EXCHANGE_TYPES, stash: STASH_TYPES };

// Bundle: ghép nguyên văn các phản hồi poe.ninja thành một JSON, KHÔNG parse.
// Gói Workers miễn phí chỉ cho ~10 ms CPU mỗi request; parse vài MB JSON của PoE1 sẽ vượt,
// nên việc chuẩn hoá được làm trong app (Rust), Worker chỉ gộp và cache.
const bundles = new Map<string, { expires: number; body: Promise<string> }>();

export function memoBundle(key: string, build: () => Promise<string>, now = Date.now()): Promise<string> {
  const hit = bundles.get(key);
  if (hit && hit.expires > now) return hit.body;
  const body = build();
  bundles.set(key, { expires: now + TABLE_TTL_SECONDS * 1000, body });
  body.catch(() => bundles.delete(key));
  return body;
}

async function ninjaText(env: Env, url: string): Promise<string | null> {
  try {
    const resp = await fetch(url, {
      headers: { "User-Agent": `runeglass-api/0.1 (+${env.CONTACT})`, Accept: "application/json" },
      cf: { cacheTtl: 600, cacheEverything: true },
    });
    if (!resp.ok) return null;
    const text = await resp.text();
    // Chỉ nhận JSON object để không ghép nhầm trang lỗi HTML vào bundle.
    return text.startsWith("{") ? text : null;
  } catch {
    return null;
  }
}

export async function buildBundle(env: Env, game: "poe1" | "poe2", league: string): Promise<string> {
  const base = `https://poe.ninja/${game}/api/economy`;
  const q = `league=${encodeURIComponent(league)}`;
  const part = async (kind: "exchange" | "stash", types: string[]) => {
    const out: string[] = [];
    for (const type of types) {
      const path = kind === "exchange" ? `/exchange/current/overview` : `/stash/current/item/overview`;
      const text = await ninjaText(env, `${base}${path}?${q}&type=${type}`);
      if (text) out.push(`${JSON.stringify(type)}:${text}`);
    }
    return out;
  };
  const exchange = await part("exchange", BUNDLE_TYPES[game].exchange);
  const stash = await part("stash", BUNDLE_TYPES[game].stash);
  if (!exchange.length && !stash.length) throw new Error("poe.ninja unavailable");
  const head = JSON.stringify({ game, league, fetchedAt: new Date().toISOString() }).slice(0, -1);
  return `${head},"exchange":{${exchange.join(",")}},"stash":{${stash.join(",")}}}`;
}

export function parseBundleRequest(url: URL): { game: "poe1" | "poe2"; league: string } | null {
  const m = /^\/v1\/(poe1|poe2)\/bundle$/.exec(url.pathname);
  if (!m) return null;
  const league = url.searchParams.get("league") ?? "";
  if (!LEAGUE_RE.test(league)) return null;
  return { game: m[1] as "poe1" | "poe2", league };
}

const LEAGUE_RE = /^[\p{L}\p{N} '\-]{1,64}$/u;

export function parseRequest(url: URL): { league: string } | { error: string; status: number } {
  if (url.pathname !== "/v1/poe2/prices") return { error: "not found", status: 404 };
  const league = url.searchParams.get("league") ?? "";
  if (!LEAGUE_RE.test(league)) return { error: "invalid league", status: 400 };
  return { league };
}

async function ninja<T>(env: Env, path: string): Promise<T> {
  const resp = await fetch(`${NINJA}${path}`, {
    headers: { "User-Agent": `runeglass-api/0.1 (+${env.CONTACT})`, Accept: "application/json" },
    cf: { cacheTtl: 600, cacheEverything: true },
  });
  if (!resp.ok) throw new Error(`poe.ninja ${resp.status} for ${path}`);
  return (await resp.json()) as T;
}

async function buildPriceTable(env: Env, league: string) {
  const q = `league=${encodeURIComponent(league)}`;
  const parts: PriceEntry[][] = [];
  let core: ExchangeOverview["core"] | undefined;
  // Tuần tự, không song song, để nhẹ nhàng với poe.ninja.
  for (const type of EXCHANGE_TYPES) {
    try {
      const o = await ninja<ExchangeOverview>(env, `/exchange/current/overview?${q}&type=${type}`);
      core ??= o.core;
      parts.push(fromExchange(o, type));
    } catch {
      // Một loại lỗi không làm hỏng cả bảng.
    }
  }
  for (const type of STASH_TYPES) {
    try {
      const o = await ninja<StashOverview>(env, `/stash/current/item/overview?${q}&type=${type}`);
      core ??= o.core;
      parts.push(fromStash(o, type));
    } catch {
      // bỏ qua
    }
  }
  if (!core) throw new Error("poe.ninja unavailable");
  return buildTable(league, core, parts, new Date());
}

export default {
  async fetch(request: Request, env: Env, ctx: ExecutionContext): Promise<Response> {
    const url = new URL(request.url);
    if (url.pathname === "/health") return new Response("ok");
    if (request.method !== "GET") return new Response("method not allowed", { status: 405 });
    if (/^\/v1\/poe[12]\/bundle$/.test(url.pathname)) {
      const b = parseBundleRequest(url);
      if (!b) return Response.json({ error: "invalid league" }, { status: 400 });
      try {
        const body = await memoBundle(`${b.game}:${b.league}`, () => buildBundle(env, b.game, b.league));
        return new Response(body, {
          headers: {
            "Content-Type": "application/json; charset=utf-8",
            "Cache-Control": `public, max-age=${TABLE_TTL_SECONDS}`,
          },
        });
      } catch (e) {
        return Response.json({ error: String(e) }, { status: 502 });
      }
    }
    const parsed = parseRequest(url);
    if ("error" in parsed) return Response.json({ error: parsed.error }, { status: parsed.status });

    const cacheKey = new Request(`https://cache.runeglass/v1/poe2/prices?league=${encodeURIComponent(parsed.league)}`);
    // Cache mặc định của Cloudflare (kiểu dữ liệu chung chưa khai báo thuộc tính này).
    const cache = (caches as unknown as { default: Cache }).default;
    const hit = await cache.match(cacheKey);
    if (hit) return hit;

    try {
      const table = await memoTable(parsed.league, () => buildPriceTable(env, parsed.league));
      const resp = Response.json(table, {
        headers: { "Cache-Control": `public, max-age=${TABLE_TTL_SECONDS}` },
      });
      ctx.waitUntil(cache.put(cacheKey, resp.clone()));
      return resp;
    } catch (e) {
      return Response.json({ error: String(e) }, { status: 502 });
    }
  },
};
