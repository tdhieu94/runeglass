"""Tóm tắt dữ liệu game đã đổi so với một commit, viết bằng Markdown cho nội dung PR.

Cách chạy: python3 -I tools/datapack/summary.py [commit gốc, mặc định HEAD]
"""

import json
import subprocess
import sys

# (tên hiển thị, file, khoá của danh sách, khoá nhận diện từng mục)
LISTS = [
    ("Base đồ PoE2", "crates/parser/data/poe2.json", "baseTypes", "name"),
    ("Base đồ PoE1", "crates/parser/data/poe1.json", "baseTypes", "name"),
    ("Gem PoE2", "crates/buildgen/data/poe2_gems.json", "gems", "id"),
    ("Node cây passive PoE2", "crates/buildgen/data/poe2_graph.json", "nodes", "h"),
    ("Currency, Omen PoE2", "crates/buildgen/data/codex/currencies.json", "items", "id"),
    ("Dòng Waystone PoE2", "crates/buildgen/data/codex/map_mods.json", "items", "id"),
    ("Dòng Tablet PoE2", "crates/buildgen/data/codex/tablet_mods.json", "items", "id"),
    ("Dòng của quái PoE2", "crates/buildgen/data/codex/monster_mods.json", "items", "id"),
    ("Dòng từ nguồn riêng PoE2", "crates/buildgen/data/codex/other_mods.json", "items", "id"),
    ("Khu PoE2", "crates/buildgen/data/codex/areas.json", "items", "id"),
    ("Unique chưa có dòng", "crates/buildgen/data/codex/unlisted_uniques.json", "items", "id"),
]
SHOWN = 15


def names(items: list) -> str:
    unique = sorted({i.get("name") or str(i.get("id")) for i in items})
    more = f" và {len(unique) - SHOWN} mục khác" if len(unique) > SHOWN else ""
    return ", ".join(unique[:SHOWN]) + more


def compare(old: list, new: list, key: str) -> tuple:
    a, b = {i[key]: i for i in old}, {i[key]: i for i in new}
    added = [b[k] for k in b if k not in a]
    removed = [a[k] for k in a if k not in b]
    changed = [b[k] for k in b if k in a and a[k] != b[k]]
    return added, removed, changed


def missing_names() -> list:
    """Món trang Kiếm tiền nhắc tới mà bảng Currency Exchange mới không còn: đã đổi tên hoặc bị bỏ."""
    with open("crates/trade/data/poe2_exchange.json", encoding="utf-8") as f:
        known = {name for group in json.load(f)["groups"].values() for name in group.values()}
    with open("crates/trade/data/poe2_content.json", encoding="utf-8") as f:
        guide = json.load(f)
    lists = [guide["easyToMiss"]] + [c[k] for c in guide["contents"] for k in ("cost", "sells")]
    lists += [b[k] for b in guide["bosses"] for k in ("keys", "drops")]
    return sorted({i["name"] for items in lists for i in items if "seen" not in i and i["name"] not in known})


def main() -> None:
    base = sys.argv[1] if len(sys.argv) > 1 else "HEAD"
    for title, path, field, key in LISTS:
        old = json.loads(subprocess.check_output(["git", "show", f"{base}:{path}"]))
        with open(path, encoding="utf-8") as f:
            new = json.load(f)
        v = [d.get("gameVersion") or d.get("version") for d in (old, new)]
        print(f"### {title}: {v[0]}" + (f" → {v[1]}" if v[0] != v[1] else " (không đổi)"))
        for label, items in zip(("Thêm", "Bỏ", "Đổi chỉ số"), compare(old[field], new[field], key)):
            if items:
                print(f"- {label} {len(items)}: {names(items)}")
        print()
    if lost := missing_names():
        print("### Phải sửa trang Kiếm tiền\n")
        print(f"`crates/trade/data/poe2_content.json` còn nhắc món không có trong dữ liệu mới: {', '.join(lost)}")


if __name__ == "__main__":
    main()
