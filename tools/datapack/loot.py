#!/usr/bin/env python3
"""Tạo dữ liệu cho loot filter riêng của Runeglass (PoE2) từ bản xuất RePoE.

Đầu ra: base trang bị theo lớp đồ, mỗi base gồm [tên, level bắt đầu rơi, dòng phòng thủ], để bộ sinh
filter (crates/trade/src/loot.rs) biết base nào đã lỗi thời ở khu đang chơi. Thiếu một base thì filter
vẫn hiện món đó, nên dữ liệu cũ không làm mất đồ.

Cách chạy: python3 -I tools/datapack/loot.py <thư mục RePoE> <out.json>
"""

import json
import sys
from pathlib import Path

# Lớp đồ đang rơi trong game: id của RePoE. Tên dùng trong filter lấy từ item_classes.json.
GEAR = [
    "Amulet", "Belt", "Body Armour", "Boots", "Bow", "Buckler", "CrestShield", "Crossbow", "Dagger", "Focus",
    "Gloves", "Helmet", "One Hand Mace", "One Hand Sword", "Quiver", "Ring", "Sceptre", "Spear", "Staff",
    "Talisman", "Targe", "TowerShield", "TrapTool", "Two Hand Mace", "Two Hand Sword", "Wand", "Warstaff",
]
# Có trong file game nhưng chưa rơi; có trong game rồi thì chuyển lên GEAR.
NOT_YET = ["Claw", "Flail", "One Hand Axe", "Two Hand Axe"]
ARMOUR = {"Body Armour", "Boots", "Buckler", "CrestShield", "Focus", "Gloves", "Helmet", "Targe", "TowerShield"}
FLASKS = ["LifeFlask", "ManaFlask"]
# Đồ không có giá trên Currency Exchange nhưng luôn đáng nhặt.
SPECIAL = ["Relic", "ItemisedSanctum", "ExpeditionLogbook", "Expedition2Logbooks", "UltimatumKey"]
# Currency người mới dùng ngay khi chạy act, dù giá bán thấp.
LEVELING = [
    "Orb of Transmutation", "Orb of Augmentation", "Orb of Alchemy", "Regal Orb", "Exalted Orb", "Chaos Orb",
    "Artificer's Orb", "Armourer's Scrap", "Blacksmith's Whetstone", "Arcanist's Etcher", "Glassblower's Bauble",
    "Lesser Jeweller's Orb", "Greater Jeweller's Orb", "Orb of Chance", "Vaal Orb",
]
# Chỉ dùng khi chưa có bảng giá (league SSF, mất mạng).
PRECIOUS = [
    "Mirror of Kalandra", "Hinekora's Lock", "Divine Orb", "Orb of Annulment", "Chaos Orb", "Perfect Exalted Orb",
    "Perfect Jeweller's Orb", "Perfect Orb of Augmentation", "Greater Exalted Orb", "Exalted Orb", "Omen of Light",
    "Omen of Sinistral Annulment", "Omen of Dextral Annulment", "Orb of Chance", "Vaal Orb",
]


def line(tags: list[str]) -> str:
    """"str_dex" từ tag "str_dex_armour": các base cùng dòng thay nhau khi lên level."""
    for t in tags:
        parts = t.removesuffix("_armour").split("_")
        if t.endswith("_armour") and all(p in ("str", "dex", "int") for p in parts):
            return "_".join(parts)
    return ""


def main() -> None:
    root, out = Path(sys.argv[1]), sys.argv[2]
    read = lambda n: json.loads((root / "data" / n).read_text(encoding="utf-8"))
    items = [v for v in read("base_items.json").values() if v.get("release_state") == "released" and v.get("name")]
    classes = {k: v["name"] for k, v in read("item_classes.json").items()}
    listed = Path(__file__).with_name("loot_removed.txt").read_text(encoding="utf-8").splitlines()
    removed = {n for n in listed if n and not n.startswith("#")}

    def bases(cls: str) -> list[list]:
        found = {}
        for v in items:
            name, tags = v["name"].strip(), v.get("tags", [])
            if v["item_class"] != cls or name in removed or name.startswith("[") or '"' in name:
                continue
            # Đồ rèn bằng rune không rơi từ quái; đồ demigod và base không có chỉ số phòng thủ chỉ dành cho unique.
            if "runeforged" in tags or "demigods" in tags or (cls in ARMOUR and not line(tags)):
                continue
            p = v["properties"]
            if cls in ARMOUR and not any(p.get(k) for k in ("armour", "evasion", "energy_shield")):
                continue
            found.setdefault(name, [name, v["drop_level"], line(tags) if cls in ARMOUR else ""])
        return sorted(found.values(), key=lambda b: (b[1], b[0]))

    names = {v["name"].strip() for v in items}
    missing = [n for n in LEVELING + PRECIOUS if n not in names]
    pack = {
        "version": (root / "version.txt").read_text(encoding="utf-8").strip(),
        "gear": {classes[c]: bases(c) for c in GEAR},
        "flasks": {classes[c]: bases(c) for c in FLASKS},
        "special": sorted({b[0] for c in SPECIAL for b in bases(c)}),
        "leveling": LEVELING,
        "precious": PRECIOUS,
    }
    empty = [c for part in ("gear", "flasks") for c, b in pack[part].items() if len(b) < 5]
    if missing or empty or len(pack["special"]) < 5:
        sys.exit(f"dữ liệu loot bất thường, cần xem lại: thiếu tên {missing}, lớp đồ trống {empty}")
    known = {*GEAR, *NOT_YET}
    weapons = {v["item_class"] for v in items if {"weapon", "armour"} & set(v.get("tags", []))}
    if new := sorted(weapons - known - {"FishingRod", "Unarmed", "HiddenItem"}):
        print(f"::warning::Lớp đồ mới, thêm vào GEAR hoặc NOT_YET trong tools/datapack/loot.py: {new}")
    # Mỗi lớp đồ một dòng để diff giữa các patch dễ đọc.
    row = lambda d: "{\n" + ",\n".join(f"{json.dumps(k)}:{json.dumps(v, ensure_ascii=False, separators=(',', ':'))}" for k, v in d.items()) + "\n}"
    body = ",\n".join(f"{json.dumps(k)}:{row(v) if isinstance(v, dict) else json.dumps(v, ensure_ascii=False)}" for k, v in pack.items())
    Path(out).write_text("{" + body + "}\n", encoding="utf-8", newline="\n")
    print(f"{sum(map(len, pack['gear'].values()))} base trang bị -> {out}")


if __name__ == "__main__":
    main()
