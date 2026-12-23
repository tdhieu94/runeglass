#!/usr/bin/env python3
"""Tạo bảng tên item cho API Currency Exchange của GGG, từ bản xuất RePoE.

API trả về id dạng "Metadata/Items/Currency/CurrencyModValues"; bảng này đổi sang tên hiển thị.

Đầu ra: nhóm -> {id bỏ tiền tố "Metadata/Items/": tên}. Nhóm "Currency" là các orb thường dùng,
hiện ở bảng tỷ giá; nhóm khác chỉ dùng khi xem giá từng món.

Cách chạy: python3 -I tools/datapack/exchange.py <thư mục RePoE> <out.json>
"""

import json
import sys
from pathlib import Path

PREFIX = "Metadata/Items/"
GROUPS = {
    "StackableCurrency": "Other", "DelveSocketableCurrency": "Fossil", "DelveStackableSocketableCurrency": "Fossil",
    "SoulCore": "Rune", "Omen": "Omen", "MapFragment": "Fragment", "Breachstone": "Fragment",
    "AtlasCurrency": "Fragment", "PinnacleKeyStackable": "Fragment", "UltimatumKey": "Fragment",
    "VaultKey": "Fragment", "MiscMapItem": "Fragment", "Expedition2Logbooks": "Fragment",
    "ExpeditionLogbook": "Fragment", "IncubatorStackable": "Incubator", "Incubator": "Incubator",
    "UncutSkillGemStackable": "Gem", "UncutReservationGemStackable": "Gem", "UncutSupportGemStackable": "Gem",
    "Support Skill Gem": "Gem", "DivinationCard": "DivinationCard", "Map": "Map", "MapKey": "Map",
}
PLAIN_TAGS = {"currency", "default", "currency_shard", "quality_currency", "lesser_currency"}


def is_orb(key: str, tags: list[str]) -> bool:
    return key.startswith(PREFIX + "Currency/Currency") and all(t in PLAIN_TAGS or t.endswith("_tier_currency") for t in tags)


def main() -> None:
    root, out = Path(sys.argv[1]), sys.argv[2]
    items = json.loads((root / "data" / "base_items.json").read_text(encoding="utf-8"))
    groups: dict[str, dict[str, str]] = {}
    for key, v in items.items():
        name = (v.get("name") or "").strip()
        group = GROUPS.get(v.get("item_class", ""))
        if not group or not key.startswith(PREFIX) or not name or name.startswith("["):
            continue
        if group == "Other" and is_orb(key, v.get("tags", [])):
            group = "Currency"
        groups.setdefault(group, {})[key[len(PREFIX):]] = name
    total = sum(map(len, groups.values()))
    if total < 500 or "Currency/CurrencyModValues" not in groups.get("Currency", {}):
        sys.exit(f"dữ liệu item bất thường: {total} mục")
    pack = {
        "version": (root / "version.txt").read_text(encoding="utf-8").strip(),
        "groups": {g: dict(sorted(d.items())) for g, d in sorted(groups.items())},
    }
    with open(out, "w", encoding="utf-8", newline="\n") as f:
        json.dump(pack, f, ensure_ascii=False, separators=(",", ":"))
        f.write("\n")
    print(f"{total} item -> {out}")


if __name__ == "__main__":
    main()
