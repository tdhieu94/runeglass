import { afterEach, describe, expect, it, vi } from "vitest";
import { BUNDLE_TYPES, buildBundle, memoBundle, parseBundleRequest } from "../src/index";

const env = { CONTACT: "https://example.test" };

afterEach(() => vi.unstubAllGlobals());

describe("bundle", () => {
  it("phân tích đường dẫn", () => {
    expect(parseBundleRequest(new URL("https://x/v1/poe1/bundle?league=Standard"))).toEqual({ game: "poe1", league: "Standard" });
    expect(parseBundleRequest(new URL("https://x/v1/poe2/bundle?league=Conquerors%20of%20Wraeclast"))?.league).toBe(
      "Conquerors of Wraeclast",
    );
    expect(parseBundleRequest(new URL("https://x/v1/poe3/bundle?league=Standard"))).toBeNull();
    expect(parseBundleRequest(new URL("https://x/v1/poe1/bundle?league=%3Cx%3E"))).toBeNull();
  });

  it("ghép phản hồi thành JSON hợp lệ, bỏ phản hồi lỗi", async () => {
    vi.stubGlobal(
      "fetch",
      vi.fn(async (url: string) => {
        if (url.includes("type=Currency")) return new Response('{"core":{"primary":"chaos"},"lines":[],"items":[]}');
        if (url.includes("type=UniqueWeapon")) return new Response('{"lines":[{"name":"Starforge"}]}');
        if (url.includes("type=Fragment")) return new Response("<html>oops</html>");
        return new Response("not found", { status: 404 });
      }),
    );
    const body = await buildBundle(env, "poe1", "Standard");
    const parsed = JSON.parse(body);
    expect(parsed.game).toBe("poe1");
    expect(parsed.league).toBe("Standard");
    expect(Object.keys(parsed.exchange)).toEqual(["Currency"]);
    expect(parsed.stash.UniqueWeapon.lines[0].name).toBe("Starforge");
    expect(fetch).toHaveBeenCalledTimes(BUNDLE_TYPES.poe1.exchange.length + BUNDLE_TYPES.poe1.stash.length);
  });

  it("báo lỗi khi poe.ninja không trả gì", async () => {
    vi.stubGlobal("fetch", vi.fn(async () => new Response("down", { status: 503 })));
    await expect(buildBundle(env, "poe2", "Standard")).rejects.toThrow();
  });

  it("cache bundle theo khoá", async () => {
    let n = 0;
    const build = async () => `{"n":${++n}}`;
    expect(await memoBundle("k", build, 0)).toBe('{"n":1}');
    expect(await memoBundle("k", build, 1)).toBe('{"n":1}');
    expect(await memoBundle("k", build, 31 * 60 * 1000)).toBe('{"n":2}');
  });
});
