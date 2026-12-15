import { describe, expect, it } from "vitest";
import { buildTable, fromExchange, fromStash, type ExchangeOverview, type StashOverview } from "../src/normalize";
import { memoTable, parseRequest } from "../src/index";
import exchange from "./fixtures/exchange_currency.json";
import uniques from "./fixtures/unique_accessories.json";

describe("normalize (dữ liệu thật đã cắt gọn từ poe.ninja)", () => {
  it("currency lấy tên từ items và giá theo divine", () => {
    const e = fromExchange(exchange as ExchangeOverview, "Currency");
    const alch = e.find((x) => x.name === "Orb of Alchemy");
    expect(alch?.value).toBeGreaterThan(0);
    expect(alch?.category).toBe("Currency");
  });

  it("unique giữ name, baseType và số listing", () => {
    const u = fromStash(uniques as StashOverview, "UniqueAccessories");
    const k = u.find((x) => x.name === "Kalandra's Touch");
    expect(k?.baseType).toBe("Ring");
    expect(k?.value).toBeGreaterThan(0);
  });

  it("bảng gộp mang primary và tỷ giá", () => {
    const t = buildTable("Standard", (exchange as ExchangeOverview).core, [[], []], new Date(0));
    expect(t.primary).toBe("divine");
    expect(t.rates.exalted).toBeGreaterThan(1);
    expect(t.updatedAt).toBe("1970-01-01T00:00:00.000Z");
  });
});

describe("parseRequest", () => {
  it("chấp nhận league hợp lệ", () => {
    expect(parseRequest(new URL("https://x/v1/poe2/prices?league=Conquerors%20of%20Wraeclast"))).toEqual({
      league: "Conquerors of Wraeclast",
    });
  });
  it("từ chối đường dẫn và league lạ", () => {
    expect(parseRequest(new URL("https://x/v1/poe1/prices?league=Standard"))).toMatchObject({ status: 404 });
    expect(parseRequest(new URL("https://x/v1/poe2/prices?league=%3Cscript%3E"))).toMatchObject({ status: 400 });
  });
});

describe("memoTable", () => {
  it("dùng lại bảng trong thời hạn và gộp request đồng thời", async () => {
    let calls = 0;
    const build = async () => {
      calls++;
      return { league: "Memo" } as never;
    };
    await Promise.all([memoTable("Memo", build, 0), memoTable("Memo", build, 1)]);
    expect(calls).toBe(1);
    await memoTable("Memo", build, 31 * 60 * 1000);
    expect(calls).toBe(2);
  });

  it("không giữ lại lỗi", async () => {
    let calls = 0;
    const fail = async () => {
      calls++;
      throw new Error("down");
    };
    await expect(memoTable("Fail", fail, 0)).rejects.toThrow();
    await Promise.resolve();
    await expect(memoTable("Fail", fail, 1)).rejects.toThrow();
    expect(calls).toBe(2);
  });
});
