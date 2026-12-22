"""Tạo bảng ảnh item PoE2 (base và unique) cho trang nhân vật, từ bản xuất RePoE.

Đầu vào: data/base_items.json và data/uniques.json của https://github.com/repoe-fork/poe2.
Đầu ra: tên base / tên unique -> đường dẫn ảnh trong game, bỏ tiền tố "Art/2DItems/" và đuôi .dds.
Chỉ chứa đường dẫn; app ghép với máy chủ ảnh của poe2db lúc chạy.

Cách chạy: python3 -I tools/datapack/item_art.py <thư mục repoe-fork/poe2> <out.json>
"""

import json
import sys
from pathlib import Path

PREFIX = "Art/2DItems/"
CLASSES = {
    "Body Armour", "Helmet", "Gloves", "Boots", "Shield", "TowerShield", "Buckler", "Targe", "CrestShield", "Focus",
    "One Hand Mace", "Two Hand Mace", "Warstaff", "Crossbow", "Two Hand Sword", "Spear", "Bow", "Talisman",
    "One Hand Sword", "Dagger", "TrapTool", "One Hand Axe", "Two Hand Axe", "Flail", "Wand", "Staff", "Sceptre",
    "Claw", "Quiver", "Ring", "Amulet", "Belt", "Jewel", "UtilityFlask", "ManaFlask", "LifeFlask", "IncursionArm", "IncursionLeg",
}


def art(entry: dict) -> str:
    dds = (entry.get("visual_identity") or {}).get("dds_file") or ""
    return dds[len(PREFIX):].rsplit(".", 1)[0] if dds.startswith(PREFIX) else ""


def main() -> None:
    root, out = Path(sys.argv[1]), sys.argv[2]
    data = {n: json.loads((root / "data" / f"{n}.json").read_text(encoding="utf-8")) for n in ("base_items", "uniques")}

    bases: dict[str, str] = {}
    # Base đã phát hành ghi sau cùng, nên thắng khi trùng tên với bản cũ hoặc bản thử nghiệm.
    entries = sorted(data["base_items"].items(), key=lambda kv: (kv[1].get("release_state") == "released", kv[0]))
    for _, v in entries:
        if v.get("item_class") in CLASSES and v.get("name") and art(v):
            bases[v["name"]] = art(v)
    uniques: dict[str, str] = {}
    for v in data["uniques"].values():
        if v.get("name") and art(v) and (not v.get("is_alternate_art") or v["name"] not in uniques):
            uniques[v["name"]] = art(v)

    if len(bases) < 500 or len(uniques) < 200:
        sys.exit(f"dữ liệu ảnh item bất thường: {len(bases)} base, {len(uniques)} unique")
    pack = {
        "version": (root / "version.txt").read_text(encoding="utf-8").strip(),
        "bases": dict(sorted(bases.items())),
        "uniques": dict(sorted(uniques.items())),
    }
    with open(out, "w", encoding="utf-8", newline="\n") as f:
        json.dump(pack, f, ensure_ascii=False, separators=(",", ":"))
        f.write("\n")
    print(f"{len(bases)} base, {len(uniques)} unique -> {out}")


if __name__ == "__main__":
    main()
