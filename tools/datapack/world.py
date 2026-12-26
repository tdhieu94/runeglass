#!/usr/bin/env python3
"""Chép vào từ điển những phần Path of Building không có: currency và Omen, dòng Waystone, dòng Tablet, dòng của quái.

Nguồn là bản xuất RePoE (file game của GGG), giữ nguyên văn tiếng Anh. Trọng số trong file game chỉ là ra được
hay không, nên không ghi như tỉ lệ. Cách đọc từng file: docs/GAME_CODEX.md.

Cách chạy: python3 -I tools/datapack/world.py <thư mục RePoE> crates/buildgen/data/codex
"""

import json
import re
import sys
from pathlib import Path

# File game của PoE2 còn nguyên currency PoE1 và RePoE ghi chúng là "released", nên phải loại bằng id.
# Soát ngày 26/12/2026 với danh sách món có giá trên poe.ninja của ba league. Món mới của bản vá luôn được giữ.
POE1 = re.compile(
    "^(BestiaryNet|CurrencyDelve|CurrencyHellscape|CurrencyHarbinger|CurrencyEldritch|CurrencyHeist|HeistCoin"
    "|CurrencySeal|CurrencyAddAtlasMod|CurrencyBreachUpgrade|AtlasScoutingReport|Scarab"
    "|AddModToRare|ApplyInfluence|MicrotransactionTencent|CurrencyBreachFragment|CurrencyLegionFragment\\w*Uber"
    "|CurrencyItemise|CurrencyStrongbox|CurrencyConvertStrongbox|CurrencyImprint|CurrencyRerollSocket"
    "|CurrencyRerollSkillQuality|CurrencyRerollSupportQuality|CurrencyConflictOrb|CurrencyUpgradeInfluence"
    "|CurrencyExtractOil|CurrencyEnkindling|CurrencyInstilling|CurrencyRitualStone|CurrencyRespecShapers"
    "|CurrencyUpgradeToRareAndSetSockets|CurrencyRerollMapType|CurrencyUpgradeMapTier|CurrencyAddGemExperience"
    "|CurrencyFragmentPantheon|VaalAtlasKey|CurrencyMapQuality"
    "|Currency(RerollMagic|ConvertToNormal|RerollImplicit|RerollDefences|RerollUnique|PassiveRefund|AtlasPassiveRefund)$)"
)
CLASSES = {"StackableCurrency": "currency", "Omen": "omen", "MapFragment": "fragment"}
TIERS = {"map_key_low": "low", "map_key_medium": "medium", "map_key_high": "high", "map_key_highest": "highest"}


def text(s: str) -> str:
    """Bỏ dấu liên kết từ khoá: "[Critical|Critical Hit]" thành "Critical Hit"."""
    s = re.sub(r"\[(?:[^\]|]*\|)?([^\]|]*)\]", r"\1", s or "")
    return "\n".join(line.strip() for line in s.strip().split("\n"))


def spawns(mod: dict) -> list[str]:
    return [w["tag"] for w in mod["spawn_weights"] if w["weight"] > 0]


def currencies(bases: dict) -> list[dict]:
    out = {}
    for key, b in bases.items():
        id, p = key.split("/")[-1], b.get("properties") or {}
        kind, name = CLASSES.get(b["item_class"]), b["name"]
        # Essence đã có ở essences.json, kèm dòng mà nó cho.
        if not kind or not p.get("description") or "Essence" in id or "DNT" in name or POE1.search(id):
            continue
        out.setdefault(name, {"id": id, "name": name, "kind": kind, "text": text(p["description"]), "use": text(p.get("directions"))})
    return sorted(out.values(), key=lambda c: (c["kind"], c["name"]))


def mods(all_mods: dict) -> tuple[list, list, list]:
    maps, tablets, monsters = [], [], []
    for id, m in sorted(all_mods.items()):
        on = spawns(m)
        if m["generation_type"] not in ("prefix", "suffix") or not on:
            continue
        row = {"id": id, "kind": m["generation_type"], "text": text(m["text"])}
        if m["domain"] == "area" or (m["domain"] == "desecrated" and "map" in on):
            row["on"] = "desecrated" if m["domain"] == "desecrated" else TIERS.get(on[0], "any")
            maps.append(row)
        elif m["domain"] == "tablet":
            row["on"] = [t.removeprefix("tower_augment_") for t in on]
            tablets.append(row)
        elif m["domain"] == "monster":
            # Phần lớn dòng của quái không có chữ, chỉ có tên và số của chỉ số gốc.
            row["level"] = m["required_level"]
            row["rare_only"] = any(w["tag"] == "magic" and not w["weight"] for w in m["spawn_weights"])
            row["stats"] = {s["id"]: s["max"] for s in m["stats"]}
            monsters.append(row)
    return maps, tablets, monsters


def write(path: Path, version: str, items: list) -> None:
    rows = ",\n".join(json.dumps(i, ensure_ascii=False) for i in items)
    path.write_text(f'{{"gameVersion": "{version}", "items": [\n{rows}\n]}}\n', encoding="utf-8")
    print(f"{path.name}: {len(items)} mục, game {version}")


def main() -> None:
    src, out = Path(sys.argv[1]), Path(sys.argv[2])
    version = (src / "version.txt").read_text().strip()
    load = lambda name: json.loads((src / "data" / name).read_text(encoding="utf-8"))
    maps, tablets, monsters = mods(load("mods.json"))
    write(out / "currencies.json", version, currencies(load("base_items.json")))
    write(out / "map_mods.json", version, maps)
    write(out / "tablet_mods.json", version, tablets)
    write(out / "monster_mods.json", version, monsters)


if __name__ == "__main__":
    main()
