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
