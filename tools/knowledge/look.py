#!/usr/bin/env python3
"""Tra từ điển game theo tên hoặc mã. Dùng trước khi viết về luật game (mục "Kiến thức game" trong CLAUDE.md).

Cách chạy (ở thư mục gốc của repo):
  python3 -I tools/knowledge/look.py "Spell Echo"            chữ gốc, ghi chú, mối nối, công thức, mức tin, file và mã
  python3 -I tools/knowledge/look.py Stealth --sau 2         đi tiếp hai bước theo mối nối
  python3 -I tools/knowledge/look.py "Blade of Night" --level 17   số của skill ở level đó
  python3 -I tools/knowledge/look.py "15% increased Evasion Rating"   một dòng chỉ số: nằm trên affix, Unique, rune, node nào
  thêm --het để in hết danh sách dài, --json để máy đọc
Không thấy thì in "chưa có dữ liệu", gợi ý tên gần giống và trả về mã lỗi 1.
"""

import argparse
import difflib
import importlib.util
import json
import sys
from collections import defaultdict
from pathlib import Path

spec = importlib.util.spec_from_file_location("links", Path(__file__).resolve().parent / "links.py")
links = importlib.util.module_from_spec(spec)
spec.loader.exec_module(links)
SOURCES = "tools/knowledge/sources.json"
# File nào không phải danh sách mục tra được theo tên.
SKIP = {"links", "lines", "meanings_vi", "names_vi", "purposes", "version", "skill_levels", "corrections"}
SHOWN = 12


def last(level: list) -> str:
    """Mức tin của cả chuỗi là mức thấp nhất trong chuỗi."""
    return max(level, key=links.LEVELS.index)


class Codex:
    def __init__(self, root: Path):
        self.root, self.rows, self.names = root, defaultdict(list), {}
        read = lambda p: json.loads((root / p).read_text(encoding="utf-8"))
        self.sources = read(SOURCES)["files"]
        for f in sorted((root / links.CODEX).glob("*.json")):
            if f.stem in SKIP:
                continue
            d = json.loads(f.read_text(encoding="utf-8"))
            rows = d if isinstance(d, list) else d.get("items") or d.get("currencies") or d.get("formulas") or []
            for x in rows:
                ref = f"{f.stem}:{links.key(f.stem, x)}"
                self.rows[ref].append(x)
                self.names.setdefault(ref, x.get("name") or x.get("currency") or str(x.get("id")))
        self.line_refs = {f"lines:{x['line']}": x for x in links.load(root, "lines")}
        self.fixes = defaultdict(list)
        for x in read(links.CODEX + "corrections.json")["items"]:
            self.fixes[f"{x['file']}:{x['id']}"].append(x)
        self.levels = defaultdict(list)
        for x in links.load(root, "skill_levels"):
            self.levels[f"skills:{x['id']}"].append(x)
        data = read(links.OUT)
        self.kinds, self.out = data["kinds"], defaultdict(list)
        for x in data["links"]:
            level = x.get("level", self.kinds[x["kind"]]["level"])
            why = x.get("via") or x.get("by")
            for a in x["from"]:
                self.out[a].append((x["kind"], "vi", level, why, x["to"]))
            for b in x["to"]:
                self.out[b].append((x["kind"], "back_vi", level, why, x["from"]))

    def name(self, ref: str) -> str:
        return self.names.get(ref) or ref.split(":", 1)[1]

    def find(self, text: str) -> list:
        """Mã đủ, mã rút gọn (phần cuối của đường dẫn), rồi tới tên. Không phân biệt hoa thường và kiểu dấu nháy."""
        plain = lambda s: s.replace("’", "'").casefold().strip()
        want = plain(text)
        every = [*self.rows, *(r for r in self.out if r.startswith(("tags:", "types:")))]
        for same in (
            lambda r: plain(r) == want or plain(r.split(":", 1)[1]) == want,
            lambda r: plain(r.rsplit("/", 1)[-1]) == want,
        ):
            by_id = [r for r in every if same(r)]
            by_name = [r for r in self.names if plain(self.names[r]) == want]
            if by_id or by_name:
                # Skill của đệ và quái hay trùng tên với gem của người chơi: xếp sau.
                return sorted(dict.fromkeys(by_id + by_name), key=lambda r: r.startswith("minion"))
        return [r for r in self.line_refs if plain(r[6:]) == want or plain(r[6:]) == plain(links.normal(text))]

    def near(self, text: str) -> list:
        names = {n.casefold(): n for n in self.names.values()}
        want = text.casefold()
        # Gõ một đoạn của dòng chỉ số: gợi ý các dòng có đoạn đó, tra tiếp dòng nào thì chép nguyên dòng ấy.
        lines = [r[6:] for r in self.line_refs if links.normal(want) in r[6:].casefold()][:6]
        return list(dict.fromkeys([names[n] for n in difflib.get_close_matches(want, names, 6, 0.6)] + sorted(v for k, v in names.items() if want in k)[:6]))[:8] + lines

    def file(self, ref: str) -> str:
        name = ref.split(":", 1)[0]
        return "affixes.json" if name == "tags" else "bases.json" if name == "types" else f"{name}.json"

    def steps(self, ref: str, depth: int) -> list:
        """Các mục tới được trong `depth` bước, mỗi mục một đường ngắn nhất và mức tin cao nhất trong các đường đó."""
        seen, now, out = {ref: "game"}, {ref: ("game", [])}, []
        for step in range(1, depth + 1):
            then = {}
            for a, (level, path) in now.items():
                for kind, way, lv, why, to in self.out.get(a, []):
                    chain = last([level, lv])
                    for b in to:
                        if b in seen or (b in then and links.LEVELS.index(then[b][0]) <= links.LEVELS.index(chain)):
                            continue
                        then[b] = (chain, [*path, {"kind": kind, "way": way, "why": why, "to": b}])
            seen.update({b: v[0] for b, v in then.items()})
            out += [{"step": step, "ref": b, "name": self.name(b), "level": v[0], "path": v[1]} for b, v in then.items()]
            now = then
        return out

    def entry(self, ref: str, depth: int, level: int = None) -> dict:
        file = links.CODEX + self.file(ref)
        out = {
            "ref": ref, "name": self.name(ref), "file": file, "level": self.sources.get(file, {}).get("level"),
            "rows": self.rows.get(ref) or ([self.line_refs[ref]] if ref in self.line_refs else []),
            "corrections": self.fixes.get(ref, []),
            "formulas": [f for k, _, _, _, to in self.out.get(ref, []) if k == "formula" for r in to for f in self.rows.get(r, []) if r.startswith("formulas:")],
            "links": self.steps(ref, depth),
        }
        if level:
            out["at_level"] = {"level": level, "rows": [at(x, level) for x in self.levels.get(ref, [])]}
        return out


def at(x: dict, level: int) -> dict:
    """Số của một skill ở một level, chỉ gồm thứ đổi theo level."""
    pick = lambda v: v[level - 1] if len(v) >= level else None
    out = {k: pick(x[k]) for k in ("attack_damage", "crit", "cooldown") if k in x}
    if "also" in x:
        out["also"] = x["also"]
    if "cost" in x:
        out["cost"] = {k: pick(v) for k, v in x["cost"].items()}
    if "attack_parts" in x:
        out["attack_parts"] = [{"name": p["name"], "damage": pick(p["damage"])} for p in x["attack_parts"]]
    for l in x.get("lines", []):
        numbers = pick(l["values"])
        if numbers is not None:
            text = l["line"]
            for n in numbers:
                text = text.replace("#", str(n), 1)
            out.setdefault("lines", []).append(text)
    return out


# Trường in thành chữ riêng ở trên, không in lại.
TOLD = {"id", "name", "text", "lines", "line", "also", "from"}


def show(e: dict, codex: Codex, everything: bool) -> None:
    print(f"\n=== {e['name']}  [{e['ref']}]")
    print(f"File: {e['file']} | mức tin: {e['level'] or 'chưa ghi'}")
    for x in e["rows"]:
        for part in [x, *x.get("also", [])]:
            if part is not x:
                print(f"\n  Đi kèm: {part.get('name')}")
            for t in [part.get("text"), part.get("use"), *part.get("lines", [])]:
                if t:
                    print("  " + t.replace("\n", "\n  "))
            rest = {k: v for k, v in part.items() if k not in TOLD | {"use"}}
            if rest:
                print("  " + json.dumps(rest, ensure_ascii=False))
        if x.get("attack_damage_from"):
            also = x["attack_damage_from"] == "also"
            print("  % sát thương: " + ("ở skill đi kèm bên trên." if also else "Path of Building không ghi số nào cho skill này."))
    for c in e["corrections"]:
        print(f"  !! Chữ trong game đã cũ: \"{c['old']}\"\n     Đúng: {c['now_vi']} (mức {c['level']}; nguồn: {c['source']}; soát ở bản {c['checked']})")
    if "at_level" in e:
        rows = e["at_level"]["rows"]
        print(f"\nỞ level {e['at_level']['level']}:" + ("" if rows else " không có gì đổi theo level, hoặc chưa có dữ liệu"))
        for r in rows:
            print("  " + json.dumps(r, ensure_ascii=False))
    for f in e["formulas"]:
        for p in f["parts"]:
            print(f"\nCông thức {f['id']}.{p['id']}: {p.get('expression')}\n  {p['result_vi']}")
    groups = defaultdict(list)
    for x in e["links"]:
        end = x["path"][-1]
        groups[x["step"], end["kind"], end["way"], x["level"], end["why"]].append(x)
    for (step, kind, way, level, why), xs in sorted(groups.items(), key=lambda g: (g[0][0], links.LEVELS.index(g[0][3]), g[0][1], g[0][2], str(g[0][4]))):
        note = f" ({why})" if why else ""
        print(f"\nBước {step}, {codex.kinds[kind][way]}{note} [mức {level}], {len(xs)} mục:")
        for x in xs if everything else xs[:SHOWN]:
            via = " ← " + " ← ".join(codex.name(p["to"]) for p in reversed(x["path"][:-1])) if step > 1 else ""
            print(f"  {x['name']}  [{x['ref']}]{via}")
        if len(xs) > SHOWN and not everything:
            print(f"  … và {len(xs) - SHOWN} mục khác (thêm --het)")


def main() -> int:
    p = argparse.ArgumentParser(description="Tra từ điển game theo tên hoặc mã")
    p.add_argument("query")
    p.add_argument("--sau", type=int, default=1, choices=range(0, 4), help="đi mấy bước theo mối nối, mặc định 1")
    p.add_argument("--level", type=int, choices=range(1, 41), metavar="1-40", help="số của skill ở level này")
    p.add_argument("--het", action="store_true", help="in hết danh sách dài")
    p.add_argument("--json", action="store_true", help="in JSON cho máy đọc")
    a = p.parse_args()
    for s in (sys.stdout, sys.stderr):
        s.reconfigure(encoding="utf-8")
    codex = Codex(Path.cwd())
    found = [codex.entry(r, a.sau, a.level) for r in codex.find(a.query)]
    near = [] if found else codex.near(a.query)
    if a.json:
        print(json.dumps({"query": a.query, "found": found, "near": near}, ensure_ascii=False, indent=1))
    elif not found:
        print(f"\"{a.query}\": chưa có dữ liệu.")
        if near:
            print("Tên gần giống: " + ", ".join(near))
    else:
        for e in found:
            show(e, codex, a.het)
    return 0 if found else 1


if __name__ == "__main__":
    sys.exit(main())
