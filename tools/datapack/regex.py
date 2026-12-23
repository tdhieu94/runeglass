#!/usr/bin/env python3
"""Tạo danh sách mod tablet và relic PoE2 kèm đoạn chữ ngắn nhất để tìm trong stash.

Đầu vào: data/mods.json và data/base_items.json của https://github.com/repoe-fork/poe2.
Mỗi mục: chữ hiển thị của mod (số thay bằng #) và "find", đoạn chữ chỉ có trong mod đó, không
có trong mod khác hay tên base cùng loại.

Cách chạy: python3 -I tools/datapack/regex.py <thư mục repoe-fork/poe2> <out.json>
"""

import json
import re
import sys
from pathlib import Path

KINDS = {"tablet": "tablet", "relic": "sanctum_relic"}
MIN_LEN = 4
# Chữ game in trên mọi món, ngoài mod: ô tìm kiếm cũng khớp với phần này.
COMMON = ["rarity: normal", "rarity: magic", "rarity: rare", "rarity: unique", "item level: #", "corrupted",
          "unidentified", "limited to: #", "item class: tablet", "item class: relics", "mirrored", "# uses remaining",
          "place this item on the relic altar at the start of the trial of the sekhemas",
          "can be used in a personal map device to add modifiers to a map"]


def plain(text: str) -> str:
    text = re.sub(r"\[(?:[^\]|]*\|)?([^\]|]*)\]", r"\1", text)
    text = re.sub(r"[+-]?\(-?[\d.]+-+[\d.]+\)|[+-]?\d+(?:\.\d+)?", "#", text)
    return re.sub(r"[ \t]+", " ", text).strip()


def same_key(text: str) -> str:
    """Gộp "an additional Shrine" với "# additional Shrines"."""
    text = re.sub(r"\ban?\b", "#", text.lower())
    return re.sub(r"s\b", "", text)


def shortest(texts: list[str], others: list[str]) -> str | None:
    first = min(texts, key=len).lower()
    parts = [p for line in first.split("\n") for p in re.split(r"[^a-z' ]+", line)]
    best = None
    for part in parts:
        for i in range(len(part)):
            for j in range(i + MIN_LEN, len(part) + 1):
                s = part[i:j]
                if best and len(s) > len(best[1]):
                    break
                if s != s.strip() or any(s not in t.lower() for t in texts) or any(s in o for o in others):
                    continue
                # Ưu tiên ngắn, rồi tới đoạn bắt đầu ở đầu từ cho dễ đọc.
                rank = (len(s), 0 if i == 0 or part[i - 1] == " " else 1, i)
                if best is None or rank < best[0]:
                    best = (rank, s)
                break
    return best[1] if best else None


def main() -> None:
    root, out = Path(sys.argv[1]), sys.argv[2]
    mods = json.loads((root / "data" / "mods.json").read_text(encoding="utf-8"))
    items = json.loads((root / "data" / "base_items.json").read_text(encoding="utf-8"))
    pack: dict = {"version": (root / "version.txt").read_text(encoding="utf-8").strip()}
    for kind, domain in KINDS.items():
        groups: dict[str, set[str]] = {}
        fixed = {v["name"].lower() for v in items.values() if v.get("domain") == domain and v.get("name")}
        fixed.update(COMMON)
        uniques: set[str] = set()
        for v in items.values():
            if v.get("domain") == domain:
                props = v.get("properties") or {}
                fixed.update(plain(props[k]).lower() for k in ("description", "directions") if props.get(k))
        for v in mods.values():
            if v.get("domain") != domain or not v.get("text"):
                continue
            text = plain(v["text"])
            rollable = v["generation_type"] in ("prefix", "suffix") and any(w["weight"] for w in v["spawn_weights"])
            if rollable:
                groups.setdefault(same_key(text), set()).add(text)
            elif v["generation_type"] != "unique":
                continue
            else:
                uniques.add(text.lower())
        # Mod của đồ unique trùng nội dung thì không cần phân biệt.
        uniques = {u for u in uniques if same_key(u) not in groups}
        rows, skipped = [], []
        for key, texts in groups.items():
            others = [t.lower() for k, g in groups.items() if k != key for t in g]
            label = min(texts, key=lambda t: (len(t), t))
            others += sorted(fixed)
            # Khó tránh cả mod chỉ có trên đồ unique thì chấp nhận khớp chúng.
            find = shortest(sorted(texts), others + sorted(uniques)) or shortest(sorted(texts), others)
            row = {"text": label, "find": find}
            if not find:
                # "Monsters take…" nằm trọn trong "Rare Monsters take…": đành khớp cả hai.
                near = [o for o in others if label.lower() not in o]
                row = {"text": label, "find": shortest(sorted(texts), near), "loose": True}
            if row["find"]:
                rows.append(row)
            else:
                skipped.append(label)
        if len(rows) < 20:
            sys.exit(f"dữ liệu mod {kind} bất thường: {len(rows)} mục")
        pack[kind] = sorted(rows, key=lambda r: re.sub(r"^[^A-Za-z]+", "", r["text"]))
        print(f"{kind}: {len(rows)} mod, bỏ {skipped}")
    head = json.dumps({"version": pack["version"]})[:-1]
    body = "".join(
        f',\n"{k}":[\n' + ",\n".join(json.dumps(r, ensure_ascii=False) for r in pack[k]) + "\n]" for k in KINDS
    )
    Path(out).write_text(head + body + "\n}\n", encoding="utf-8")


if __name__ == "__main__":
    main()
