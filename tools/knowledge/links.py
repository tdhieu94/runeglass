#!/usr/bin/env python3
"""Dựng bảng mối nối của từ điển (crates/buildgen/data/codex/links.json) từ chính các file trong từ điển.

Cách chạy (ở thư mục gốc của repo): python3 -I tools/knowledge/links.py
Chạy lại sau khi từ điển đổi; workflow Codex và Data pack tự chạy. check.py báo lỗi nếu file cũ hơn từ điển. Tra bằng look.py.

Mỗi mục viết là `<file>:<mã>`. Mã là `id`; file không có `id` riêng cho từng món thì là tên (xem `key`). Hai mục trùng tên không bị gộp,
trừ base cùng tên (cùng một món, khác bản). `tags:` là loại đồ như affix ghi, `types:` là loại đồ như base ghi.
"""

import json
import re
import sys
from collections import Counter, defaultdict
from pathlib import Path

CODEX = "crates/buildgen/data/codex/"
OUT = CODEX + "links.json"
# Từ chắc nhất tới ít chắc nhất. Mối nối nhiều bước lấy mức thấp nhất trong chuỗi.
LEVELS = ["game", "pob", "community", "inferred", "app"]
KINDS = {
    "see": ("từ khoá nhắc từ khoá khác", "từ khoá được nhắc trong", "game"),
    "mentions": ("nhắc từ khoá (dò theo chữ)", "được nhắc trong (dò theo chữ)", "game"),
    "fits": ("gắn được vào skill", "gắn được support", "game"),
    "same_category": ("cùng Category, không gắn chung một skill với", "cùng Category, không gắn chung một skill với", "pob"),
    "locks": ("thêm loại làm skill không gắn được support", "không gắn được khi skill có support", "game"),
    "weapon": ("cần cầm", "là vũ khí của skill", "game"),
    "grants": ("cho skill", "có từ", "game"),
    "has_line": ("có dòng", "nằm trên", "game"),
    "rolls_on": ("ra trên đồ có tag", "có affix", "game"),
    "tag_of": ("là tag của loại đồ", "có tag", "inferred"),
    "base": ("dùng base", "là base của Unique", "game"),
    "craft": ("theo luật craft", "là luật của", "game"),
    "formula": ("có công thức", "là công thức của", "inferred"),
}
# Từ khoá nào ứng với công thức nào trong formulas.json: ghi tay, vì hai bên không có mã chung.
FORMULAS = {
    "resist": ["Resistances", "Penetration"],
    "armour": ["Armour"],
    "evasion": ["Evasion", "Accuracy"],
    "block": ["Block"],
    "deflect": ["Deflect"],
    "es": ["EnergyShield"],
    "ward": ["Ward"],
    "crit": ["Critical"],
    "bleed": ["Bleeding"],
    "poison": ["Poison"],
    "ignite": ["Ignite", "Flammability"],
    "stun": ["HeavyStun", "StunThreshold", "Freeze", "Electrocute", "Pinned"],
}


def load(root: Path, name: str) -> list:
    d = json.loads((root / f"{CODEX}{name}.json").read_text(encoding="utf-8"))
    return d.get("items", d) if isinstance(d, dict) else d


def matches(expression: list, types: set) -> bool:
    """`require` và `exclude` viết kiểu hậu tố. Còn lại nhiều giá trị thì chỉ cần một cái đúng, như `doesTypeExpressionMatch` của PoB."""
    stack = []
    for t in expression:
        if t == "NOT":
            stack[-1] = not stack[-1]
        elif t in ("AND", "OR"):
            b = stack.pop()
            stack[-1] = (stack[-1] and b) if t == "AND" else (stack[-1] or b)
        else:
            stack.append(t in types)
    return any(stack)


def fits(support: dict, skill: dict) -> bool:
    """Support gắn được khi một phần của gem (chính nó hoặc skill đi kèm) khớp, như `canGrantedEffectSupportActiveSkill` của PoB."""
    minion = set() if support.get("ignore_minion_types") else set(skill.get("minion_types", []))
    # Vài support ghi không hỗ trợ skill có hồi chiêu mà `exclude` không có loại đó: theo chữ, như `can_support` của app. Xem corrections.json.
    no_cooldown = re.search(r"Cannot Support[^.]*?Cooldown", support.get("text", ""))
    for part in [skill, *skill.get("also", [])]:
        own = set(part["types"])
        if part.get("unsupportable") or no_cooldown and "Cooldown" in own or matches(support.get("exclude", []), own):
            continue
        if not support.get("require") or matches(support["require"], own | minion):
            return True
    return False


WORD = re.compile(r"[^\W\d_]+(?:['’-][^\W\d_]+)*")


def words(text: str) -> list:
    """Các từ, bỏ sở hữu cách và số nhiều, giữ chữ hoa. Kèm: có phải từ đầu của câu không."""
    out = []
    for m in WORD.finditer(text):
        w = re.sub(r"['’]s$", "", m[0])
        if len(w) > 3 and w.endswith("s") and not w.endswith("ss"):
            w = w[:-1]
        out.append((w, not text[: m.start()].strip() or text[: m.start()].rstrip()[-1] in ".:;!?•\n" or text[m.start() - 1] == "\n"))
    return out


class Finder:
    """Tìm tên từ khoá trong chữ của game. Game viết hoa từ khoá, nên phân biệt hoa thường; tên dài được ưu tiên."""

    def __init__(self, keywords: list):
        self.names, self.cache = defaultdict(list), {}
        ids = defaultdict(list)
        for k in keywords:
            ids[tuple(w for w, _ in words(k["name"]))].append((k["name"], k["id"]))
        for name, i in ids.items():
            if name:
                # Tên chỉ khác nhau ở số nhiều (Stun và dòng quái "Stuns"): lấy tên số ít.
                short = min((n for n, _ in i), key=len)
                self.names[name[0]].append((name, [k for n, k in i if n == short]))
        for v in self.names.values():
            v.sort(key=lambda n: -len(n[0]))

    def find(self, text: str) -> dict:
        """Mã từ khoá → có chắc không. Không chắc: tên trùng của nhiều từ khoá, hoặc một từ đứng đầu câu (có thể là động từ)."""
        if text not in self.cache:
            found, ws, i = {}, words(text), 0
            while i < len(ws):
                for name, ids in self.names.get(ws[i][0], ()):
                    if tuple(w for w, _ in ws[i : i + len(name)]) == name:
                        sure = len(ids) == 1 and not (len(name) == 1 and ws[i][1])
                        for k in ids:
                            found[k] = found.get(k, False) or sure
                        i += len(name) - 1
                        break
                i += 1
            self.cache[text] = found
        return self.cache[text]


def texts(x: dict) -> list:
    """Mọi chữ game hiện của một mục, kể cả skill đi kèm và dòng của biến thể khác."""
    out = [x["text"]] if x.get("text") else []
    out += x.get("lines", [])
    out += [o["line"] for o in x.get("other", [])]
    for a in x.get("also", []):
        out += texts(a)
    return out


def normal(line: str) -> str:
    """Dòng bỏ hết con số, như `normal` trong codex.rs."""
    line = re.sub(r"\((-?[\d.]+)-(-?[\d.]+)\)", r"\1", re.sub(r"\{[^}]*\}", "", line))
    return " ".join(re.sub(r"\d+(\.\d+)?", "#", line).split())


def key(name: str, x: dict) -> str:
    """Mã của một mục trong file `name`."""
    if name == "affixes":
        return f"{x['pool']}/{x['id']}"
    if name == "passives":
        return f"{x['id']}/{x['class']}" if x.get("class") else str(x["id"])
    if name == "uniques":
        # Ba viên Grand Spectrum trùng tên, khác base.
        return f"{x['name']} ({x['base']})" if x["name"] == "Grand Spectrum" else x["name"]
    if name == "lines":
        return x["line"]
    if name == "crafting":
        return x["currency"]
    if name == "bases":
        return x["name"]
    return str(x.get("id") or x["name"])


def build(root: Path) -> dict:
    c = {n: load(root, n) for n in ("keywords", "skills", "supports", "passives", "uniques", "bases", "affixes", "lines", "currencies", "essences", "emotions", "runes")}
    crafting = json.loads((root / f"{CODEX}crafting.json").read_text(encoding="utf-8"))["currencies"]
    formulas = {f["id"] for f in json.loads((root / f"{CODEX}formulas.json").read_text(encoding="utf-8"))["formulas"]}
    links, missing = [], defaultdict(Counter)

    def add(kind, a, b, **more):
        a, b = sorted(set(a)), sorted(set(b))
        if a and b:
            links.append({"kind": kind, **more, "from": a, "to": b})

    def node(name, x):
        return f"{name}:{key(name, x)}"

    def grouped(kind, pairs, **more):
        """Mục có cùng đích thì viết chung một dòng cho gọn."""
        by = defaultdict(list)
        for a, to in pairs:
            by[tuple(sorted(set(to)))].append(a)
        for to, a in sorted(by.items(), key=lambda i: sorted(i[1])):
            add(kind, a, to, **more)

    known = {k["id"] for k in c["keywords"]}
    see = []
    for k in c["keywords"]:
        to = k.get("see", [])
        see.append((node("keywords", k), [f"keywords:{t}" for t in to if t in known]))
        missing["see"].update(t for t in to if t not in known)
    grouped("see", see)

    finder = Finder(c["keywords"])
    certain, unsure = defaultdict(set), defaultdict(set)
    for name in ("lines", "skills", "supports", "passives", "uniques"):
        for x in c[name]:
            for t in [x["line"]] if name == "lines" else texts(x):
                for k, ok in finder.find(t).items():
                    (certain if ok else unsure)[f"keywords:{k}"].add(node(name, x))
    for k in sorted(set(certain) | set(unsure)):
        add("mentions", certain[k], [k])
        add("mentions", unsure[k] - certain[k], [k], level="inferred")

    fit = {node("supports", p): {node("skills", s) for s in c["skills"] if fits(p, s)} for p in c["supports"]}
    grouped("fits", fit.items())
    # Vài cặp game tự gợi ý dù luật loại ra: theo gợi ý của game.
    skills, extra = {s["id"] for s in c["skills"]}, defaultdict(list)
    gems = json.loads((root / "crates/buildgen/data/poe2_gems.json").read_text(encoding="utf-8"))["gems"]
    for g in gems:
        for r in g.get("recommended", []):
            if g["id"] in skills and f"supports:{r}" in fit and f"skills:{g['id']}" not in fit[f"supports:{r}"]:
                extra[f"supports:{r}"].append(f"skills:{g['id']}")
    grouped("fits", extra.items(), by="gợi ý của game, dù loại skill không khớp")

    same, called = defaultdict(list), {}
    for p in sorted(c["supports"], key=lambda p: p["id"]):
        for f, shown in zip(p.get("family", []), p.get("category", "").split(", ")):
            same[f].append(node("supports", p))
            called[f] = shown
    for f, all in sorted(same.items()):
        for i, p in enumerate(all):
            add("same_category", [p], all[i + 1 :], via=called[f])

    for p in c["supports"]:
        for t in p.get("adds", []):
            add("locks", [node("supports", p)], [node("supports", q) for q in c["supports"] if q is not p and matches(q.get("exclude", []), {t})], via=t)

    types = {b["type"] for b in c["bases"]}
    grouped("weapon", [(node("skills", s), [f"types:{w}" for w in s.get("weapons", []) if w in types]) for s in c["skills"]])
    missing["weapon"].update(w for s in c["skills"] for w in s.get("weapons", []) if w not in types)

    named = defaultdict(list)
    for s in c["skills"]:
        named[s["name"]].append(node("skills", s))
    grants = defaultdict(set)
    for name in ("bases", "uniques", "passives", "affixes"):
        for x in c[name]:
            for t in texts(x):
                m = re.search(r"Grants Skill: (?:Level \S+ )?(.+)", t)
                # "Skeletal Warrior Minion" trên đồ là skill Skeletal Warrior: bỏ chữ Minion mới khớp thì ghi là suy luận.
                near = m and m[1].removesuffix(" Minion")
                if m and near in named:
                    grants[near, near == m[1] and len(named[near]) == 1].add(node(name, x))
                elif m:
                    missing["grants"][m[1]] += 1
    for skill, sure in sorted(grants):
        # Dòng chỉ ghi tên. Nhiều skill trùng tên thì nối tới tất cả và ghi là chưa chắc.
        add("grants", grants[skill, sure], named[skill], **({} if sure else {"level": "inferred"}))

    known_lines, has, other = {x["line"] for x in c["lines"]}, defaultdict(set), defaultdict(set)
    for name in ("affixes", "uniques", "runes", "passives", "essences", "emotions", "bases"):
        for x in c[name]:
            for t in x.get("lines", []):
                has[normal(t)].add(node(name, x))
            for o in x.get("other", []):
                other[normal(o["line"])].add(node(name, x))
    missing["has_line"].update(t for t in {*has, *other} if t not in known_lines)
    for t in sorted({*has, *other} & known_lines):
        add("has_line", has[t], [f"lines:{t}"])
        add("has_line", other[t] - has[t], [f"lines:{t}"], via="chỉ ở biến thể khác")

    tags = {t for a in c["affixes"] for t in a["on"]}
    grouped("rolls_on", [(node("affixes", a), [f"tags:{t}" for t in a["on"]]) for a in c["affixes"]])
    grouped("tag_of", [(f"tags:{t}", [f"types:{b}" for b in types if b.lower().replace(" ", "_") == t]) for t in tags])

    grouped("base", [(node("uniques", u), [f"bases:{u['base']}"]) for u in c["uniques"]])

    names = {x["name"]: f"currencies:{x['id']}" for x in c["currencies"]}
    essences = {x["name"] for x in c["essences"]}

    def level(rule):
        return "inferred" if rule.get("inferred") or rule.get("unclear") else "community" if rule.get("min_mod_level") else None

    rules = {r["currency"] for r in crafting}
    for r in crafting:
        n, lv = r["currency"], level(r)
        if n in essences:
            a = [f"essences:{n}"]
        elif not r.get("group"):
            a = [names[p] for p in n.split(" + ") if p in names]
        elif n == "Corrupted Essence":
            # Essence không có bản Greater là essence corrupt; file game không ghi thẳng điều này.
            a, lv = [f"essences:{e}" for e in essences if e.startswith("Essence") and f"Greater {e}" not in essences and e not in rules], "inferred"
        elif n.endswith("Liquid Emotion"):
            # "Ancient Liquid Emotion" là loại cho Time-Lost Jewel. Món có luật riêng thì không tính vào nhóm.
            a = [i for name, i in names.items() if "DistilledEmotion" in i and ("TimeLost" in i) == n.startswith("Ancient") and name not in rules]
        elif n.endswith("Essence"):
            a = [f"essences:{e}" for e in essences if e.startswith(n + " of ") and (n != "Essence" or f"Greater {e}" in essences)]
        else:
            a = [i for name, i in names.items() if n in name.split()]
        if not a:
            missing["craft"][n] += 1
        add("craft", a, [f"crafting:{n}"], **({"level": lv} if lv else {}))

    for f, ks in sorted(FORMULAS.items()):
        add("formula", [f"keywords:{k}" for k in ks], [f"formulas:{f}"])
        missing["formula"].update([k for k in ks if k not in known] + [f] * (f not in formulas))

    return {
        "kinds": {k: {"vi": a, "back_vi": b, "level": lv} for k, (a, b, lv) in KINDS.items()},
        "missing": {k: dict(sorted(v.items())) for k, v in sorted(missing.items()) if v},
        "links": links,
    }


def write(data: dict) -> str:
    """Mỗi mối nối một dòng, để so được giữa hai bản."""
    row = lambda x: json.dumps(x, ensure_ascii=False)
    head = ",\n".join(f" {row(k)}: {row(data[k])}" for k in ("kinds", "missing"))
    return "{\n" + head + ',\n "links": [\n' + ",\n".join(f"  {row(x)}" for x in data["links"]) + "\n ]\n}\n"


def main() -> None:
    data = build(Path.cwd())
    Path(OUT).write_bytes(write(data).encode())
    count = Counter()
    for x in data["links"]:
        count[x["kind"]] += len(x["from"]) * len(x["to"])
    print("Mối nối: " + ", ".join(f"{k} {n}" for k, n in count.items()))
    for k, v in data["missing"].items():
        print(f"- {k}: {len(v)} tên không có trong từ điển, ví dụ {', '.join(list(v)[:5])}")


if __name__ == "__main__":
    sys.exit(main())
