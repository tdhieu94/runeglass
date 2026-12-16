"""Tạo bảng tra cây passive PoE2 cho file Build Planner (.build).

Đầu vào: data.json của https://github.com/grindinggear/poe2-skilltree-export (GGG công bố).
Đầu ra: JSON nhỏ gọn gồm
  - nodes: hash của node (PoB lưu dạng số) -> id trong bảng PassiveSkills (game dùng trong .build)
  - ascendancies: tên ascendancy -> id nội bộ (ví dụ "Oracle" -> "Druid1")

Cách chạy: python3 -I tools/datapack/tree.py <data.json> <out.json> <nhãn phiên bản>
"""

import json
import sys


def main() -> None:
    src, out, version = sys.argv[1], sys.argv[2], sys.argv[3]
    with open(src, encoding="utf-8") as f:
        data = json.load(f)

    nodes = {}
    for key, node in data["nodes"].items():
        sid = node.get("id")
        if not key.isdigit() or not isinstance(sid, str) or not sid:
            continue
        nodes[key] = sid

    ascendancies = {}
    for cls in data["classes"]:
        for asc in cls.get("ascendancies", []):
            if asc.get("id") and asc.get("name"):
                ascendancies[asc["name"]] = asc["id"]

    if len(nodes) < 1000 or not ascendancies:
        sys.exit(f"dữ liệu cây passive bất thường: {len(nodes)} node, {len(ascendancies)} ascendancy")

    pack = {
        "source": "grindinggear/poe2-skilltree-export",
        "version": version,
        "ascendancies": dict(sorted(ascendancies.items())),
        "nodes": dict(sorted(nodes.items(), key=lambda kv: int(kv[0]))),
    }
    with open(out, "w", encoding="utf-8", newline="\n") as f:
        json.dump(pack, f, ensure_ascii=False, separators=(",", ":"))
        f.write("\n")
    print(f"{len(nodes)} node, {len(ascendancies)} ascendancy -> {out}")


if __name__ == "__main__":
    main()
