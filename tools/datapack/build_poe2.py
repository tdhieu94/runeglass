#!/usr/bin/env python3
"""Tạo gói dữ liệu tĩnh PoE2 cho Runeglass từ bản xuất của RePoE (repoe-fork/poe2).

Chạy ở CI hoặc trên máy dev, KHÔNG chạy trên máy người chơi:
    python3 tools/datapack/build_poe2.py <thư mục repoe-fork/poe2> <file đầu ra>

Hiện gói chỉ chứa danh sách base type của những item có thể là magic/rare
(trang bị, flask/charm, jewel, waystone, tablet, relic). Parser dùng nó để tách
base type khỏi tên item magic, ví dụ "Glowing Iron Ring of the Whale" -> "Iron Ring".
"""

import json
import sys
from pathlib import Path

# Domain của RePoE ứng với item có affix ngẫu nhiên.
DOMAINS = {"item", "flask", "misc", "tablet", "sanctum_relic", "area"}
RELEASE_STATES = {"released", "unique_only"}


def build(src: Path) -> dict:
    items = json.loads((src / "data" / "base_items.json").read_text(encoding="utf-8"))
    version = (src / "version.txt").read_text(encoding="utf-8").strip()
    bases: dict[str, str] = {}
    for entry in items.values():
        name = (entry.get("name") or "").strip()
        if not name or name.startswith("["):
            continue
        if entry.get("domain") not in DOMAINS or entry.get("release_state") not in RELEASE_STATES:
            continue
        bases.setdefault(name, entry.get("item_class", ""))
    return {
        "game": "poe2",
        "gameVersion": version,
        "source": "https://github.com/repoe-fork/poe2",
        "baseTypes": [{"name": n, "itemClass": c} for n, c in sorted(bases.items())],
    }


def main() -> None:
    if len(sys.argv) != 3:
        sys.exit(__doc__)
    pack = build(Path(sys.argv[1]))
    out = Path(sys.argv[2])
    out.parent.mkdir(parents=True, exist_ok=True)
    # Mỗi base một dòng để diff giữa các patch dễ đọc.
    head = {k: v for k, v in pack.items() if k != "baseTypes"}
    lines = [json.dumps(b, ensure_ascii=False) for b in pack["baseTypes"]]
    body = json.dumps(head, ensure_ascii=False)[:-1] + ',"baseTypes":[\n' + ",\n".join(lines) + "\n]}\n"
    out.write_text(body, encoding="utf-8")
    print(f"{out}: {len(pack['baseTypes'])} base types, game version {pack['gameVersion']}")


if __name__ == "__main__":
    main()
