"""Tạo docs/BUILD_ARCHETYPES.md từ danh mục hướng build.

Cách chạy: python3 -I tools/archetypes_doc.py
"""

import json
import os

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
GROUPS = [("delivery", "Cách đánh"), ("mechanic", "Cơ chế sát thương"), ("defence", "Phòng thủ"), ("stacking", "Dồn chỉ số")]
POB = {None: "có", "part": "một phần", "none": "chưa"}


def main() -> None:
    with open(f"{ROOT}/crates/buildgen/data/poe2_archetypes.json", encoding="utf-8") as f:
        items = json.load(f)["archetypes"]
    out = [
        "# Danh mục hướng build PoE2",
        "",
        "File này được tạo từ `crates/buildgen/data/poe2_archetypes.json` bằng `tools/archetypes_doc.py`, đừng sửa tay.",
        "Cố vấn dùng danh mục để nhận ra hướng của build, giữ các node đúng hướng và nói nên ưu tiên gì.",
        "Một build thường thuộc nhiều hướng cùng lúc, ví dụ cung + độc + chí mạng + né.",
    ]
    for group, title in GROUPS:
        out += ["", f"## {title}", "", "| Hướng | Ưu tiên | Tránh | Skill tiêu biểu | PoB tính |", "|---|---|---|---|---|"]
        for a in items:
            if a["group"] == group:
                vi = a["vi"]
                out.append(f"| {vi['name']} | {vi['want']} | {vi.get('avoid', '')} | {', '.join(a['skills'])} | {POB[a.get('pob')]} |")
    with open(f"{ROOT}/docs/BUILD_ARCHETYPES.md", "w", encoding="utf-8", newline="\n") as f:
        f.write("\n".join(out) + "\n")


if __name__ == "__main__":
    main()
