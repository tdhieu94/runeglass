"""Tạo bảng tra cây passive PoE2 cho file Build Planner (.build).

Đầu vào: data.json của https://github.com/grindinggear/poe2-skilltree-export (GGG công bố).
Đầu ra: JSON nhỏ gọn gồm
  - nodes: hash của node (PoB lưu dạng số) -> id trong bảng PassiveSkills (game dùng trong .build)
  - ascendancies: tên ascendancy -> id nội bộ (ví dụ "Oracle" -> "Druid1")

Ngoài ra (tham số thứ tư, tuỳ chọn) xuất đồ thị cây cho trình tạo build (crates/buildgen):
  node (id, tên, loại, ascendancy, chỉ số đã bỏ markup, vị trí), cạnh, tâm cung nối, điểm xuất phát của class và ascendancy.

Cách chạy: python3 -I tools/datapack/tree.py <data.json> <out.json> <nhãn phiên bản> [graph.json]
"""

import json
import re
import sys

MARKUP = re.compile(r"\[([^\]|]*)\|([^\]]*)\]")
STYLE = re.compile(r"<\w+>\{([^{}]*)\}")


def clean(text: str) -> str:
    """"[Hit|Hits] against you" -> "Hits against you"; "<underline>{X}" -> "X"."""
    text = STYLE.sub(r"\1", text)
    return MARKUP.sub(r"\2", text).replace("[", "").replace("]", "")


def kind(node: dict) -> str:
    if node.get("isAscendancyStart"):
        return "asc_start"
    if "classStartIndex" in node:
        return "class_start"
    if node.get("isKeystone"):
        return "keystone"
    if node.get("isNotable"):
        return "notable"
    if node.get("isJewelSocket"):
        return "jewel"
    if node.get("isMultipleChoice") or node.get("isGenericAttribute"):
        return "attribute"
    return "small"


def swaps(data: dict, pairs, nodes: dict) -> list:
    """Node đổi tác dụng theo class/ascendancy: cùng vị trí trên cây, khác id, tên và chỉ số."""
    out = []
    # Không có cặp nào thì bản xuất ghi [] thay cho {}.
    for base, over in sorted((pairs or {}).items(), key=lambda kv: int(kv[0])):
        o = data.get("skillOverrides", {}).get(str(over))
        if int(base) not in nodes or not o:
            continue
        entry = {"h": int(base), "id": o["id"], "name": o.get("name", ""), "stats": [clean(s) for s in o.get("stats", [])]}
        if o.get("isNotable") and o.get("icon", "").startswith("Art/"):
            entry["icon"] = o["icon"].rsplit(".", 1)[0]
        out.append(entry)
    return out


def graph(data: dict, version: str) -> dict:
    nodes = {}
    for key, node in data["nodes"].items():
        if not key.isdigit() or not node.get("id"):
            continue
        # Lựa chọn con của node thuộc tính và node chỉ riêng một ascendancy mở được (Oracle) không cấp được như node thường.
        if node.get("isMultipleChoiceOption") or node.get("isBlighted") or "ascendancy" in (node.get("unlockConstraint") or {}):
            continue
        # Thưởng quest (Spirit, kháng...) nhận thẳng khi làm quest, không nằm trên cây và không tốn điểm.
        if node.get("isFree") and not node.get("out") and not node.get("in"):
            continue
        nodes[int(key)] = node
    edges = set()
    for h, node in nodes.items():
        for o in node.get("out", []):
            o = int(o)
            # Cây ascendancy tách riêng khỏi cây chính.
            if o in nodes and nodes[o].get("ascendancyId") == node.get("ascendancyId"):
                edges.add((min(h, o), max(h, o)))
    # Đường nối cong: tâm cung tròn. Lấy từ "connections"; node cùng nhóm, cùng quỹ đạo thì tâm là tâm nhóm.
    arcs = {h: [] for h in nodes}
    for h, node in nodes.items():
        given = {int(c["to"]): c for c in node.get("connections", [])}
        for o in map(int, node.get("out", [])):
            if (min(h, o), max(h, o)) not in edges:
                continue
            other, c = nodes[o], given.get(o)
            if c and c.get("orbit") and "orbitX" in c:
                arcs[h].append([o, round(c["orbitX"]), round(c["orbitY"])])
            elif node.get("group") == other.get("group") and node.get("orbit") == other.get("orbit") and node.get("orbit"):
                g = data["groups"][str(node["group"])]
                arcs[h].append([o, round(g["x"]), round(g["y"])])
    adj = {h: [] for h in nodes}
    for a, b in sorted(edges):
        adj[a].append(b)
        adj[b].append(a)
    out_nodes = []
    for h in sorted(nodes):
        node = nodes[h]
        entry = {"h": h, "id": node["id"], "name": node.get("name", ""), "kind": kind(node)}
        if node.get("ascendancyId"):
            entry["asc"] = node["ascendancyId"]
        stats = [clean(s) for s in node.get("stats", [])]
        if stats:
            entry["stats"] = stats
        entry["adj"] = adj[h]
        # Phải cộng các node này trước thì node mới mở.
        if needs := (node.get("unlockConstraint") or {}).get("nodes"):
            entry["needs"] = [int(n) for n in needs]
        # Vị trí để vẽ bản đồ cây; ảnh chỉ cần cho node hiện trong danh sách nổi bật.
        # Mastery chỉ là hình trang trí, không có vị trí để khỏi vẽ đè lên node thật.
        if "x" in node and not node.get("isMastery"):
            entry["p"] = [round(node["x"]), round(node["y"])]
        if arcs[h]:
            entry["arc"] = arcs[h]
        if entry["kind"] in ("notable", "keystone") and node.get("icon", "").startswith("Art/"):
            entry["icon"] = node["icon"].rsplit(".", 1)[0]
        out_nodes.append(entry)
    classes = []
    for i, cls in enumerate(data["classes"]):
        starts = [h for h, n in nodes.items() if i in n.get("classStartIndex", [])]
        ascs = []
        for asc in cls.get("ascendancies", []):
            if not asc.get("name"):
                continue
            astart = [h for h, n in nodes.items() if n.get("ascendancyId") == asc["id"] and n.get("isAscendancyStart")]
            if astart:
                entry = {"id": asc["id"], "name": asc["name"], "start": astart[0], "image": (asc.get("image") or "").rsplit(".", 1)[0]}
                if swap := swaps(data, asc.get("overridePairs"), nodes):
                    entry["swap"] = swap
                ascs.append(entry)
        if starts and ascs:
            entry = {
                "name": cls["name"],
                "start": starts[0],
                "attributes": [cls.get("base_str", 0), cls.get("base_dex", 0), cls.get("base_int", 0)],
                "ascendancies": ascs,
            }
            if swap := swaps(data, cls.get("overridePairs"), nodes):
                entry["swap"] = swap
            classes.append(entry)
    return {"version": version, "classes": classes, "nodes": out_nodes}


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

    if len(sys.argv) > 4:
        g = graph(data, version)
        if len(g["classes"]) < 6:
            sys.exit(f"đồ thị cây bất thường: {len(g['classes'])} class")
        with open(sys.argv[4], "w", encoding="utf-8", newline="\n") as f:
            json.dump(g, f, ensure_ascii=False, separators=(",", ":"))
            f.write("\n")
        print(f"đồ thị: {len(g['nodes'])} node, {len(g['classes'])} class -> {sys.argv[4]}")


if __name__ == "__main__":
    main()
