"""Tạo bảng gem PoE2 cho trình tạo build (crates/buildgen) từ bản xuất RePoE.

Đầu vào: data/skill_gems.json của https://github.com/repoe-fork/poe2.
Đầu ra: gem đã phát hành, gồm id (BaseItemTypes), tên, loại, tag, thuộc tính chính
bậc gem (crafting_level) và danh sách support GGG gợi ý (recommended_supports, chỉ giữ support đã phát hành).

Cách chạy: python3 -I tools/datapack/gems.py <thư mục repoe-fork/poe2> <out.json>
"""

import json
import re
import sys
from pathlib import Path


def plain(text: str) -> str:
    """Bỏ đánh dấu liên kết của GGG: [Khoá|Chữ hiện] -> Chữ hiện, [Chữ] -> Chữ."""
    return re.sub(r"\[(?:[^\]|]*\|)?([^\]]*)\]", r"\1", text).strip()


def main() -> None:
    root, out = Path(sys.argv[1]), sys.argv[2]
    with open(root / "data" / "skill_gems.json", encoding="utf-8") as f:
        gems = json.load(f)
    version = (root / "version.txt").read_text(encoding="utf-8").strip() if (root / "version.txt").exists() else ""

    released = {
        k: v for k, v in gems.items()
        if (v.get("base_item") or {}).get("release_state") == "released"
        and v.get("gem_type") in ("active", "support")
    }
    out_gems = []
    for k in sorted(released):
        v = released[k]
        w = v.get("requirement_weights") or {}
        attrs = [w.get("strength", 0), w.get("dexterity", 0), w.get("intelligence", 0)]
        entry = {
            "id": k,
            "name": v["base_item"]["display_name"],
            "support": v["gem_type"] == "support",
            "tags": v.get("tags") or [],
            "attributes": attrs,
        }
        # Bậc gem: với gem kỹ năng là level gem khi cắt từ Uncut Skill Gem,
        # với support là bậc Uncut Support Gem. 0 = không lấy từ gem chưa cắt (nguồn đặc biệt).
        tier = v.get("crafting_level") or 0
        if tier:
            entry["tier"] = tier
        # Đường dẫn ảnh trong game (bỏ thư mục 4k và đuôi .dds), app ghép với máy chủ ảnh của poe2db.
        dds = v.get("icon_dds_file") or ""
        if dds.startswith("Art/"):
            entry["icon"] = dds.replace("/4k/", "/").rsplit(".", 1)[0]
        if v.get("support_text"):
            entry["text"] = plain(v["support_text"])
        rec = [s for s in v.get("recommended_supports") or [] if s in released]
        if rec:
            entry["recommended"] = rec
        if v.get("is_lineage"):
            entry["lineage"] = True
        out_gems.append(entry)
    if len(out_gems) < 500:
        sys.exit(f"bảng gem bất thường: {len(out_gems)} gem")
    with open(out, "w", encoding="utf-8", newline="\n") as f:
        json.dump({"version": version, "gems": out_gems}, f, ensure_ascii=False, separators=(",", ":"))
        f.write("\n")
    print(f"{len(out_gems)} gem -> {out}")


if __name__ == "__main__":
    main()
