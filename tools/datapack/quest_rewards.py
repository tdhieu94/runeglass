"""Tạo bảng thưởng quest PoE2 (node cấp thẳng, không nằm trên bản đồ cây) cho trang nhân vật.

Bản xuất cây của GGG không có các node này; cây passive đi kèm Path of Building (MIT) thì có.
Đầu vào: src/TreeData/<phiên bản>/tree.json của PathOfBuilding-PoE2.
Cách chạy: python3 -I tools/datapack/quest_rewards.py <tree.json> <nhãn phiên bản> apps/desktop/src/data/poe2_quest_rewards.json

Quest nào cho node nào ghi ở trường "node" của poe2_quests.json.
"""

import json
import re
import sys

MARKUP = re.compile(r"\[([^\]|]*)\|([^\]]*)\]")


def clean(text: str) -> str:
    return MARKUP.sub(r"\2", text).replace("[", "").replace("]", "")


def main() -> None:
    src, version, out = sys.argv[1:4]
    with open(src, encoding="utf-8") as f:
        nodes = json.load(f)["nodes"]
    rewards = {}
    for key, n in sorted(nodes.items(), key=lambda kv: int(kv[0]) if kv[0].isdigit() else 0):
        if not n.get("isQuestReward"):
            continue
        entry = {"name": n["name"], "stats": [clean(s) for s in n.get("stats", [])]}
        if n.get("options"):
            entry["options"] = [
                {"id": o["effectId"], "name": o["name"], "stats": [clean(s) for s in o["stats"]]} for o in n["options"]
            ]
        rewards[key] = entry
    if len(rewards) < 10:
        sys.exit(f"dữ liệu thưởng quest bất thường: {len(rewards)} node")
    with open(out, "w", encoding="utf-8") as f:
        json.dump({"version": version, "nodes": rewards}, f, ensure_ascii=False, indent=1)
        f.write("\n")


if __name__ == "__main__":
    main()
