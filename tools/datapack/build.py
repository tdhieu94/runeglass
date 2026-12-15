#!/usr/bin/env python3
"""Tạo gói dữ liệu tĩnh cho Runeglass từ bản xuất của RePoE.

Chạy ở CI hoặc trên máy dev, KHÔNG chạy trên máy người chơi:
    python3 tools/datapack/build.py poe2 <thư mục repoe-fork/poe2> <file đầu ra>
    python3 tools/datapack/build.py poe1 <thư mục repoe-fork/repoe-fork.github.io> <file đầu ra>

Gói chứa danh sách base type của những item có thể là magic/rare
(trang bị, flask/charm, jewel, waystone, tablet, relic). Parser dùng nó để tách
base type khỏi tên item magic, ví dụ "Glowing Iron Ring of the Whale" -> "Iron Ring".
"""

import json
import sys
from pathlib import Path

# Domain của RePoE ứng với item có affix ngẫu nhiên.
DOMAINS = {
    "poe2": {"item", "flask", "misc", "tablet", "sanctum_relic", "area"},
    "poe1": {
        "item", "flask", "area", "jewel", "abyss_jewel", "affliction_jewel", "tincture",
        "sanctum_relic", "brequel_graft", "affliction_charm", "map_relic", "deepwater_chart",
    },
}
SOURCES = {
    "poe2": "https://github.com/repoe-fork/poe2",
    "poe1": "https://github.com/repoe-fork/repoe-fork.github.io",
}
RELEASE_STATES = {"released", "unique_only"}


def build(game: str, src: Path) -> dict:
    items = json.loads((src / "data" / "base_items.json").read_text(encoding="utf-8"))
    version = (src / "version.txt").read_text(encoding="utf-8").strip()
    bases: dict[str, str] = {}
    for entry in items.values():
        name = (entry.get("name") or "").strip()
        if not name or name.startswith("["):
            continue
        if entry.get("domain") not in DOMAINS[game] or entry.get("release_state") not in RELEASE_STATES:
            continue
        bases.setdefault(name, entry.get("item_class", ""))
    return {
        "game": game,
        "gameVersion": version,
        "source": SOURCES[game],
        "baseTypes": [{"name": n, "itemClass": c} for n, c in sorted(bases.items())],
    }


def main() -> None:
    if len(sys.argv) != 4 or sys.argv[1] not in DOMAINS:
        sys.exit(__doc__)
    pack = build(sys.argv[1], Path(sys.argv[2]))
    out = Path(sys.argv[3])
    out.parent.mkdir(parents=True, exist_ok=True)
    # Mỗi base một dòng để diff giữa các patch dễ đọc.
    head = {k: v for k, v in pack.items() if k != "baseTypes"}
    lines = [json.dumps(b, ensure_ascii=False) for b in pack["baseTypes"]]
    body = json.dumps(head, ensure_ascii=False)[:-1] + ',"baseTypes":[\n' + ",\n".join(lines) + "\n]}\n"
    out.write_text(body, encoding="utf-8")
    print(f"{out}: {len(pack['baseTypes'])} base types, game version {pack['gameVersion']}")


if __name__ == "__main__":
    main()
