#!/usr/bin/env python3
"""Chép vào từ điển những phần Path of Building không có: currency và Omen, dòng Waystone, dòng Tablet, dòng của quái,
các dòng ra từ nguồn riêng (relic, nâng corrupt, Vaal Unique, Expedition…), danh sách khu và tên Unique mà PoB chưa có.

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


# Dòng ra từ nguồn riêng mà affixes.json không có: (domain, cách sinh ra) -> nguồn.
OTHER = {
    ("sanctum_relic", "prefix"): "relic", ("sanctum_relic", "suffix"): "relic",
    ("strongbox", "prefix"): "strongbox", ("strongbox", "suffix"): "strongbox",
    ("area", "expedition_logbook"): "logbook",
    ("expedition_relic", "prefix"): "remnant", ("expedition_relic", "suffix"): "remnant",
    ("ultimatum_key", "prefix"): "ultimatum", ("ultimatum_key", "suffix"): "ultimatum",
}
# Nhóm chỉ nhận ra bằng đầu của id: dòng corrupt đã nâng, dòng của Vaal Unique, dòng của Unique có dòng thay đổi theo từng viên,
# dòng của Gloves Unique khi thành Fists of Stone.
OTHER_ID = {"CorruptionUpgrade": "corrupt_upgrade", "UniqueMutatedVaal": "vaal_unique", "PassageUnique": "unique_pool", "HandWraps": "hand_wraps"}


def other_mods(all_mods: dict, known: set) -> list[dict]:
    """`known`: id đã có ở affixes.json. Prefix, suffix của đồ mà PoB sót thì ghi ở đây với nguồn "affix"."""
    out = []
    for id, m in sorted(all_mods.items()):
        source = next((v for k, v in OTHER_ID.items() if id.startswith(k)), None)
        on = spawns(m)
        if not source and m["domain"] == "tablet" and "Unique" in id:
            source = "unique_tablet"
        if not source and m["domain"] == "sanctum_relic" and m["generation_type"] == "unique":
            source = "unique_relic"
        if not source and on:
            source = OTHER.get((m["domain"], m["generation_type"]))
            if not source and m["domain"] == "item" and m["generation_type"] in ("prefix", "suffix") and id not in known:
                source = "affix"
        # Dòng corrupt đã nâng mà không loại đồ nào ra được là phần còn sót của PoE1.
        if not source or not m["text"] or (source == "corrupt_upgrade" and not on):
            continue
        row = {"id": id, "source": source, "text": text(m["text"]), "level": m["required_level"]}
        if m["generation_type"] in ("prefix", "suffix"):
            row["kind"] = m["generation_type"]
        if on and on != ["default"]:
            row["on"] = on
        out.append(row)
    return out


# Khu thử nghiệm và màn hình đăng nhập của GGG.
NOT_AREAS = re.compile("^(BlackTest|CharacterSelect|Design|G_login|GallowsLogin|NULL|Programming)")


def areas(world: dict) -> list[dict]:
    out = []
    for id, a in sorted(world.items()):
        if NOT_AREAS.match(id) or not a["name"] or "DNT" in a["name"] or "UNUSED" in a["name"].upper():
            continue
        row = {"id": id, "name": a["name"], "act": a["act"], "level": a["area_level"]}
        if a["is_town"]:
            row["town"] = True
        if a["has_waypoint"]:
            row["waypoint"] = True
        if a["connections"]:
            row["to"] = a["connections"]
        if a["bosses"]:
            row["bosses"] = [b.split("/")[-1] for b in a["bosses"]]
        out.append(row)
    known = {a["id"] for a in out}
    for a in out:
        if "to" in a:
            a["to"] = [t for t in a["to"] if t in known]
    return out


def unlisted_uniques(uniques, known: set) -> list[dict]:
    """Unique có tên trong game mà uniques.json (từ PoB) không có: app chỉ biết tên, chưa biết dòng."""
    rows = {u["name"]: {"id": u["id"], "name": u["name"], "class": u["item_class"]} for u in uniques if u["name"] not in known and "DNT" not in u["name"]}
    return sorted(rows.values(), key=lambda u: u["name"])


def write(path: Path, version: str, items: list) -> None:
    rows = ",\n".join(json.dumps(i, ensure_ascii=False) for i in items)
    path.write_text(f'{{"gameVersion": "{version}", "items": [\n{rows}\n]}}\n', encoding="utf-8")
    print(f"{path.name}: {len(items)} mục, game {version}")


def main() -> None:
    src, out = Path(sys.argv[1]), Path(sys.argv[2])
    version = (src / "version.txt").read_text().strip()
    load = lambda name: json.loads((src / "data" / name).read_text(encoding="utf-8"))
    all_mods = load("mods.json")
    maps, tablets, monsters = mods(all_mods)
    write(out / "currencies.json", version, currencies(load("base_items.json")))
    write(out / "map_mods.json", version, maps)
    write(out / "tablet_mods.json", version, tablets)
    write(out / "monster_mods.json", version, monsters)
    listed = lambda name, key: {x[key] for x in json.loads((out / name).read_text(encoding="utf-8"))}
    write(out / "other_mods.json", version, other_mods(all_mods, listed("affixes.json", "id")))
    write(out / "areas.json", version, areas(load("world_areas.json")))
    write(out / "unlisted_uniques.json", version, unlisted_uniques(load("uniques.json").values(), listed("uniques.json", "name")))


if __name__ == "__main__":
    main()
