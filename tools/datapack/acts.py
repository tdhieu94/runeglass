"""Tạo lộ trình cốt truyện PoE2 (act, khu vực, level, waypoint, boss) cho khung leveling.

Đầu vào: data/world_areas.json của https://github.com/repoe-fork/poe2 (dữ liệu game của GGG).
Đầu ra: mỗi act gồm thị trấn và các khu vực, xếp theo level khu vực (gần đúng thứ tự đi).
Biến thể cùng khu vực (G2_3a, G4_8b…) gộp về một id gốc; bỏ khu vực [DNT] chưa dùng.

Cách chạy: python3 -I tools/datapack/acts.py <thư mục repoe-fork/poe2> <out.json>
"""

import json
import re
import sys
from pathlib import Path

CAMPAIGN = re.compile(r"^G(\d+)_")


def canonical(area_id: str) -> str:
    """G2_3a -> G2_3, G4_11_1b -> G4_11_1. Khớp với hàm canonicalArea ở app."""
    return re.sub(r"(\d)[a-z]$", r"\1", area_id)


def sort_key(area: dict) -> tuple:
    nums = [int(n) for n in re.findall(r"\d+", area["id"])]
    return (area["level"], nums)


def main() -> None:
    root, out = Path(sys.argv[1]), sys.argv[2]
    with open(root / "data" / "world_areas.json", encoding="utf-8") as f:
        areas = json.load(f)
    version = (root / "version.txt").read_text(encoding="utf-8").strip() if (root / "version.txt").exists() else ""

    acts: dict[int, dict] = {}
    seen: set[str] = set()
    for k, v in areas.items():
        m = CAMPAIGN.match(k)
        name = v.get("name") or ""
        if not m or "WorldMap" in k or name.startswith("["):
            continue
        act = int(m.group(1))
        if act != v.get("act"):
            continue
        cid = canonical(k)
        bucket = acts.setdefault(act, {"act": act, "town": None, "areas": []})
        if v.get("is_town"):
            bucket["town"] = {"id": cid, "name": name}
            continue
        if cid in seen:
            # Biến thể: gộp waypoint/boss vào khu vực gốc.
            for a in bucket["areas"]:
                if a["id"] == cid:
                    a["wp"] = a["wp"] or bool(v.get("has_waypoint"))
                    a["boss"] = a["boss"] or bool(v.get("bosses"))
            continue
        seen.add(cid)
        bucket["areas"].append({
            "id": cid,
            "name": name,
            "level": v["area_level"],
            "wp": bool(v.get("has_waypoint")),
            "boss": bool(v.get("bosses")),
        })
    out_acts = []
    for act in sorted(acts):
        b = acts[act]
        b["areas"].sort(key=sort_key)
        out_acts.append(b)
    total = sum(len(a["areas"]) for a in out_acts)
    if len(out_acts) < 3 or total < 40:
        sys.exit(f"lộ trình bất thường: {len(out_acts)} act, {total} khu vực")
    with open(out, "w", encoding="utf-8", newline="\n") as f:
        json.dump({"version": version, "acts": out_acts}, f, ensure_ascii=False, indent=1)
        f.write("\n")
    print(f"{len(out_acts)} act, {total} khu vực -> {out}")


if __name__ == "__main__":
    main()
