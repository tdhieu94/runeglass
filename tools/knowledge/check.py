#!/usr/bin/env python3
"""Giữ cho kiến thức game trong app có nguồn và theo kịp bản game. Quy tắc: mục "Kiến thức game" trong CLAUDE.md.

Cách chạy (ở thư mục gốc của repo):
  python3 -I tools/knowledge/check.py                 mọi bước kiểm trên bản đang có
  python3 -I tools/knowledge/check.py --pr <commit>   thêm các bước chỉ có nghĩa khi so với một commit: số mới, dữ liệu bị mất.
                                                      Có biến PR_BODY thì kiểm luôn dòng "Đã tra:" trong mô tả PR.
  python3 -I tools/knowledge/check.py --stale         danh sách việc cần soát, viết bằng Markdown cho nội dung PR; không báo lỗi
"""

import fnmatch
import importlib.util
import json
import math
import os
import re
import subprocess
import sys
from pathlib import Path

CODEX = "crates/buildgen/data/codex/"
SOURCES = "tools/knowledge/sources.json"
DOC = "docs/GAME_CODEX.md"
DATA = ["crates/*/data/*.json", "crates/*/data/codex/*.json", "apps/desktop/src/data/*.json", "docs/game/*.md", "docs/POE2_MECHANICS.md"]
LEVELS = {"game", "pob", "community", "inferred", "app"}
# Câu không được mất trong CLAUDE.md. Đổi quy tắc thì đổi cả ở đây, để không ai bỏ nó mà không ai biết.
RULES = [
    "## Kiến thức game: tra trước, không đoán",
    "Đọc `docs/GAME_CODEX.md` trước",
    "Không dùng trí nhớ",
    "Đã tra:",
    "chưa có dữ liệu",
    "tools/knowledge/sources.json",
    "tools/knowledge/check.py",
    "Bản game mới",
]
# File mà sửa là đụng tới luật hoặc số của game.
GAME_FILES = [
    "crates/pobengine/lua/*.lua",
    "crates/pobengine/src/*.rs",
    "crates/buildgen/*",
    "crates/buildmind/*",
    "crates/buildscore/*",
    "crates/trade/data/*",
    "crates/trade/src/loot.rs",
    "crates/trade/src/worth.rs",
    "docs/game/*",
    "docs/POE2_MECHANICS.md",
]
CONSTANT = re.compile(r"\b[A-Z][A-Z0-9_]{2,}\b[^=\n]*=\s*\{?\s*(?:\w+\s*=\s*)?-?\d")
MARK = re.compile(r"nguồn:\s*\S|giả định:\s*([\w.]+)|mức app chọn:\s*\S", re.I)


def load(root: Path, path: str):
    return json.loads((root / path).read_text(encoding="utf-8"))


def items(d) -> list:
    if isinstance(d, dict):
        d = d.get("items", d.get("lines", d))
    return d


def patch(version: str) -> str:
    """Phần đầu của bản game: 1.0.1.2.2 thành 1.0.1. Bản sửa nhỏ hơn không bắt soát lại."""
    return ".".join(version.split(".")[:3])


def game(root: Path) -> str:
    return patch(load(root, "crates/parser/data/poe2.json")["gameVersion"])


def data_files(root: Path) -> set:
    return {p.relative_to(root).as_posix() for g in DATA for p in root.glob(g)}


def registry(root: Path) -> list:
    """Mỗi file dữ liệu có một dòng trong sổ nguồn, và ngược lại."""
    bad, src, have = [], load(root, SOURCES)["files"], data_files(root)
    for f in sorted(have - set(src)):
        bad.append(f"{f}: chưa ghi nguồn trong {SOURCES}")
    for f, s in src.items():
        if f not in have and not s.get("pending"):
            bad.append(f"{f}: có trong {SOURCES} nhưng không còn file")
        if s.get("level") not in LEVELS or not s.get("source") or not s.get("update"):
            bad.append(f"{f}: thiếu level, source hoặc update trong {SOURCES}")
        if s.get("by_hand") and "checked" not in s:
            bad.append(f"{f}: file làm tay phải ghi `checked` là bản game đã soát, hoặc null nếu chưa từng soát")
    return bad


def reviewed(root: Path) -> list:
    """File làm tay đã được soát với bản game đang có trong app chưa."""
    now = game(root)
    out = []
    for f, s in load(root, SOURCES)["files"].items():
        if s.get("by_hand") and s.get("checked") and s["checked"] != now and (root / f).exists():
            out.append(f"{f}: soát lần cuối ở bản {s['checked']}, game đang là {now}. Đối chiếu với từ điển rồi sửa `checked` trong {SOURCES}")
    return out


def assumptions(root: Path) -> list:
    """Số giả định trong code vẫn đúng như trong sổ: đổi số là phải đổi cả lý do."""
    bad, seen = [], set()
    for a in load(root, SOURCES)["assumptions"]:
        if a["id"] in seen:
            bad.append(f"giả định {a['id']}: id trùng")
        seen.add(a["id"])
        if not a.get("why"):
            bad.append(f"giả định {a['id']}: thiếu lý do")
        f = root / a["file"]
        if not f.exists() or a["find"] not in f.read_text(encoding="utf-8"):
            bad.append(f"giả định {a['id']}: không thấy `{a['find']}` trong {a['file']}. Đổi số thì sửa `find` và `why` trong {SOURCES}")
    return bad


def rules(root: Path) -> list:
    text = (root / "CLAUDE.md").read_text(encoding="utf-8")
    return [f"CLAUDE.md: mất quy tắc bắt buộc \"{r}\"" for r in RULES if r not in text]


def documented(root: Path) -> list:
    text = (root / DOC).read_text(encoding="utf-8")
    names = [p.name for p in (root / CODEX).glob("*.json")] + [p.name for p in (root / "docs/game").glob("*.md")]
    return [f"{DOC}: chưa nói {n} có gì" for n in sorted(names) if n not in text]


SAFE = {"min": min, "max": max, "floor": math.floor, "ceil": math.ceil, "round": round, "sqrt": math.sqrt, "abs": abs}
EXPRESSION = re.compile(r"^[\w\s.+\-*/(),<>=!%]+$")


def formulas(root: Path) -> list:
    """Tính lại ví dụ của từng công thức."""
    bad = []
    for f in load(root, CODEX + "formulas.json")["formulas"]:
        for p in f["parts"]:
            e, name = p.get("expression"), f"formulas.json: {f['id']}.{p['id']}"
            if not e:
                continue
            words = set(re.findall(r"[A-Za-z_]\w*", re.sub(r"\d+(?:\.\d+)?(?:[eE][+-]?\d+)?", "", e)))
            if not EXPRESSION.match(e) or words - set(SAFE) - set(p["inputs"]) - {"if", "else", "and", "or"}:
                bad.append(f"{name}: biểu thức có chữ lạ")
                continue
            got = eval(e, {"__builtins__": {}}, {**SAFE, **p["example"]["inputs"]})
            if not math.isclose(got, p["example"]["result"], rel_tol=1e-3, abs_tol=0.01):
                bad.append(f"{name}: ví dụ ghi {p['example']['result']}, tính ra {got}")
    return bad


def links(root: Path) -> list:
    """Các mục trỏ sang nhau trong từ điển phải có thật."""
    c = lambda n: items(load(root, f"{CODEX}{n}.json"))
    bad = []
    bases = {b.get("id") for b in c("bases")} | {b["name"] for b in c("bases")}
    # PoB thiếu vài base đích, nên chỉ báo khi thiếu nhiều.
    lost = [r["name"] for r in c("runeforge") if r["id"] not in bases and r["name"] not in bases]
    if len(lost) > 0.01 * len(c("runeforge")):
        bad.append(f"runeforge.json: {len(lost)} base đích không có trong bases.json, ví dụ {lost[0]}")
    areas = {a["id"] for a in c("areas")}
    bad += [f"areas.json: {a['id']} nối tới {t} không có" for a in c("areas") for t in a.get("to", []) if t not in areas]
    known = {x["name"] for x in c("currencies")} | {x["name"] for x in c("essences") if x.get("name")}
    known |= {i["name"] for i in load(root, CODEX + "names_vi.json")["items"]}
    for x in load(root, CODEX + "crafting.json")["currencies"]:
        # `group`: tên của cả nhóm như "Greater Essence", "Rib", không phải tên một món.
        if not x.get("group"):
            bad += [f"crafting.json: {n} không có trong từ điển" for n in x["currency"].split(" + ") if n not in known]
    return bad


def tool(name: str):
    """Nạp một file cạnh file này; chạy với -I thì `import` thường không thấy nó."""
    spec = importlib.util.spec_from_file_location(name, Path(__file__).resolve().parent / f"{name}.py")
    m = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(m)
    return m


def connections(root: Path) -> list:
    """links.json khớp với từ điển đang có, trỏ tới mục có thật ở cả hai đầu, và không lệch với gợi ý support của game."""
    t, codex = tool("links"), tool("look").Codex(root)
    f = root / t.OUT
    bad = []
    if f.read_bytes().replace(b"\r\n", b"\n") != t.write(t.build(root)).encode():
        bad.append("links.json: cũ hơn từ điển. Chạy python3 -I tools/knowledge/links.py")
    links, tags = load(root, t.OUT)["links"], {x for a in items(load(root, CODEX + "affixes.json")) for x in a["on"]}
    types = {b["type"] for b in items(load(root, CODEX + "bases.json"))}
    real = {*codex.rows, *codex.line_refs, *(f"tags:{x}" for x in tags), *(f"types:{x}" for x in types)}
    lost = sorted({r for x in links for r in x["from"] + x["to"]} - real)
    bad += [f"links.json: {r} không có trong từ điển" for r in lost[:20]]
    fit = {(a, b) for x in links if x["kind"] == "fits" for a in x["from"] for b in x["to"]}
    named = {}
    for r, n in codex.names.items():
        if r.startswith(("skills:", "supports:")):
            named.setdefault((r.split(":")[0], n), []).append(r)
    # Bảng "Skill hay dùng" trong GEM.md: cột cuối là support game gợi ý.
    text = (root / "docs/game/GEM.md").read_text(encoding="utf-8").replace("’", "'")
    table = re.findall(r"^\| ([^|]+?) \|[^|]*\|[^|]*\|[^|]*\| ([^|]+?) \|$", text.split("## Skill hay dùng")[-1].split("\n## ")[0], re.M)
    if len(table) < 10:
        bad.append("GEM.md: không đọc được bảng \"Skill hay dùng\"")
    for skill, supports in table:
        if skill == "Skill" or set(skill) <= set("- "):
            continue
        for s in supports.split(", "):
            if not any((a, b) in fit for a in named.get(("supports", s), []) for b in named.get(("skills", skill), [])):
                bad.append(f"links.json: {s} không gắn được vào {skill}, nhưng GEM.md ghi game gợi ý cặp này")
    return bad


def corrections(root: Path) -> list:
    """Ghi chú "chữ trong game đã cũ" còn khớp với chữ gốc. GGG sửa chữ rồi thì bỏ ghi chú."""
    bad = []
    for c in items(load(root, CODEX + "corrections.json")):
        x = next((x for x in items(load(root, f"{CODEX}{c['file']}.json")) if x.get("id") == c["id"]), None)
        if not x or c["old"] not in json.dumps(x, ensure_ascii=False):
            bad.append(f"corrections.json: {c['file']} {c['id']} không còn câu \"{c['old']}\". GGG đã sửa thì bỏ mục này")
        if c.get("level") not in LEVELS or not c.get("source") or not c.get("now_vi") or not c.get("checked"):
            bad.append(f"corrections.json: {c['id']} thiếu now_vi, level, source hoặc checked")
    return bad


# Danh sách skill viết trong CO_CHE_CLASS.md và loại skill tương ứng trong skills.json.
# Bảng Charge ghi danh sách ở cột "Skill tiêu"; chỉ Frenzy có một loại skill khớp đúng cả danh sách.
CHARGE_SPENDERS = {"Frenzy": "SkillConsumesFrenzyChargesOnUse"}
SKILL_LISTS = {"Tiêu Infusion": "ConsumesInfusion", "Tạo Infusion": "GeneratesInfusion", "Skill vào Stealth": "GrantsStealth"}


def skill_lists(root: Path) -> list:
    """Danh sách trong CO_CHE_CLASS.md đủ và không thừa so với skills.json; loại Infusion khớp với chữ trên gem."""
    bad, text = [], (root / "docs/game/CO_CHE_CLASS.md").read_text(encoding="utf-8").replace("’", "'")
    skills = items(load(root, CODEX + "skills.json"))
    lists = [(t, k, rf"^- \*\*{t}:\*\* (.+)\.$") for t, k in SKILL_LISTS.items()]
    lists += [(f"Tiêu {t} Charge", k, rf"^\| {t} \| [^|]+ \| ([^|]+) \|$") for t, k in CHARGE_SPENDERS.items()]
    for title, kind, line in lists:
        m = re.search(line, text, re.M)
        if not m:
            bad.append(f"CO_CHE_CLASS.md: không thấy danh sách \"{title}\"")
            continue
        told = {n: set(filter(None, (e or "").split(", "))) for n, e in re.findall(r"([^,(]+?)(?: \(([^)]*)\))?(?:, |$)", m[1])}
        real = {s["name"]: s for s in skills if kind in s["types"]}
        bad += [f"CO_CHE_CLASS.md: danh sách \"{title}\" thiếu {n}" for n in sorted(set(real) - set(told))]
        bad += [f"CO_CHE_CLASS.md: danh sách \"{title}\" có {n}, skills.json không ghi loại {kind}" for n in sorted(set(told) - set(real))]
        for n in sorted(set(told) & set(real)) if kind == "ConsumesInfusion" else []:
            says = set(re.findall(r"(\w+) Infusion(?! Remnant)", real[n]["text"])) & {"Fire", "Cold", "Lightning", "Verisium"}
            says |= {h.split("_")[-2].capitalize() for h in real[n].get("hidden", []) if re.fullmatch(r"active_skill_consumes_a_\w+_infusion", h)}
            if says != told[n]:
                bad.append(f"CO_CHE_CLASS.md: {n} ghi tiêu {', '.join(sorted(told[n]))}, skills.json ghi {', '.join(sorted(says))}")
    return bad


def git(root: Path, *args: str) -> str:
    return subprocess.run(["git", *args], cwd=root, capture_output=True, text=True, encoding="utf-8", check=True).stdout


def old(root: Path, base: str, path: str):
    r = subprocess.run(["git", "show", f"{base}:{path}"], cwd=root, capture_output=True)
    return json.loads(r.stdout) if r.returncode == 0 else None


def kept(root: Path, base: str) -> list:
    """Dữ liệu không tự nhiên mất: file biến mất, hoặc bớt hơn 5% số mục."""
    bad, src = [], load(root, SOURCES)
    for path in git(root, "ls-tree", "-r", "--name-only", base, "--", CODEX).split():
        reason = src.get("dropped", {}).get(path)
        if reason:
            continue
        if not (root / path).exists():
            bad.append(f"{path}: file bị bỏ. Cố ý thì ghi lý do vào `dropped` trong {SOURCES}")
            continue
        a, b = items(old(root, base, path)), items(load(root, path))
        if len(b) < 0.95 * len(a):
            bad.append(f"{path}: còn {len(b)} mục, trước có {len(a)}. Cố ý thì ghi lý do vào `dropped` trong {SOURCES}")
    return bad


def new_numbers(root: Path, base: str) -> list:
    """Hằng số mới trong code luật game phải nói số đó ở đâu ra: `nguồn: …`, `giả định: <id trong sổ>` hoặc `mức app chọn: …`."""
    bad, ids = [], {a["id"] for a in load(root, SOURCES)["assumptions"]}
    diff = git(root, "diff", "--unified=0", base, "--", "crates/pobengine/lua/*.lua", "crates/pobengine/src/*.rs", "crates/buildgen/src/*.rs", "crates/buildmind/src/*.rs", "crates/buildscore/src/*.rs")
    path, n, text = None, 0, []
    for line in diff.split("\n"):
        if line.startswith("+++ "):
            path = line[6:] if line.startswith("+++ b/") else None
            text = (root / path).read_text(encoding="utf-8").split("\n") if path and (root / path).exists() else []
        elif line.startswith("@@"):
            n = int(re.search(r"\+(\d+)", line)[1]) - 1
        elif line.startswith("+") and path:
            n += 1
            code = re.split(r"--|//", line[1:], maxsplit=1)[0]
            if not CONSTANT.search(code):
                continue
            # Ghi chú nằm cùng dòng hoặc trong bốn dòng ngay trên.
            m = MARK.search("\n".join(text[max(0, n - 5) : n]))
            if not m:
                bad.append(f"{path}:{n}: số mới chưa ghi từ đâu ra (`nguồn:`, `giả định: <id>` hoặc `mức app chọn:`): {line[1:].strip()[:80]}")
            elif m[1] and m[1].rstrip(".") not in ids:
                bad.append(f"{path}:{n}: giả định `{m[1]}` chưa có trong {SOURCES}")
    return bad


def looked_up(root: Path, base: str, body: str) -> list:
    """PR đụng tới luật game phải ghi đã tra file nào."""
    touched = [f for f in git(root, "diff", "--name-only", base).split("\n") if any(fnmatch.fnmatch(f, g) for g in GAME_FILES)]
    if not touched:
        return []
    m = re.search(r"^[\s>*_-]*Đã tra:[*_ \t]*(\S.*)$", re.sub(r"<!--.*?-->", "", body, flags=re.S), re.M)
    if not m:
        return [f"mô tả PR: thiếu dòng \"Đã tra: <file trong từ điển hoặc docs/game>\" (PR sửa {touched[0]}…)"]
    said = m[1]
    if re.match(r"không liên quan\W+\w+(\W+\w+){2,}", said, re.I):
        return []
    known = {p.name for g in (CODEX + "*.json", "docs/game/*.md", "docs/*.md") for p in root.glob(g)}
    names = re.findall(r"[\w.-]+\.(?:json|md)", said)
    if not names:
        return ["mô tả PR: dòng \"Đã tra:\" phải nêu tên file, hoặc \"không liên quan: <lý do>\""]
    return [f"mô tả PR: \"Đã tra:\" nhắc {n}, không có file đó" for n in names if n not in known]


def stale(root: Path) -> str:
    """Việc cần người soát sau bản vá."""
    now, src = game(root), load(root, SOURCES)
    out = [f"\n### Cần soát với bản {now}"]
    late = [f"- `{f}`: soát lần cuối ở bản {s['checked']}" for f, s in src["files"].items() if s.get("by_hand") and s.get("checked") and s["checked"] != now]
    never = [f"`{f}`" for f, s in src["files"].items() if s.get("by_hand") and "checked" in s and not s["checked"] and (root / f).exists()]
    out += late or ["- File làm tay: đã soát hết."]
    if late:
        out.append(f"- Gộp PR này xong thì CI của `main` báo đỏ cho tới khi soát các file trên và sửa `checked` trong `{SOURCES}`.")
    if never:
        out.append(f"- Chưa từng soát: {', '.join(never)}")
    c = lambda n: load(root, f"{CODEX}{n}.json")
    lines, notes = {x["line"] for x in c("lines")}, c("purposes")["lines"]
    vi, names = c("meanings_vi")["lines"], c("names_vi")
    cur, kw = {x["name"] for x in items(c("currencies"))}, {x["id"] for x in c("keywords")}
    out.append(f"- Dòng chưa có câu tiếng Việt: {len(lines - set(vi) - set(notes))} trên {len(lines)} (vẫn có `gain`, `lose`)")
    for title, gap in (("Từ khoá", kw - set(names["keywords"])), ("Currency", cur - set(names["currencies"]))):
        if gap:
            out.append(f"- {title} chưa có tiếng Việt ({len(gap)}): {', '.join(sorted(gap)[:15])}")
    old_lines = set(vi) - lines
    if old_lines:
        out.append(f"- Câu tiếng Việt trong `meanings_vi.json` không còn dòng nào dùng: {len(old_lines)}")
    out.append(f"- Số giả định cần xem lại nếu bản vá đụng tới: {', '.join(a['id'] for a in src['assumptions'])}")
    return "\n".join(out)


def always(root: Path) -> list:
    return [b for step in (registry, reviewed, assumptions, rules, documented, formulas, links, connections, corrections, skill_lists) for b in step(root)]


def main() -> int:
    root, args = Path.cwd(), sys.argv[1:]
    if args[:1] == ["--stale"]:
        print(stale(root))
        return 0
    bad = always(root)
    if args[:1] == ["--pr"]:
        base = args[1]
        bad += kept(root, base) + new_numbers(root, base)
        if "PR_BODY" in os.environ:
            bad += looked_up(root, base, os.environ["PR_BODY"])
    for b in bad:
        print(f"::error::{b}" if os.environ.get("GITHUB_ACTIONS") else f"- {b}")
    print(f"Kiến thức game: {len(bad)} lỗi" if bad else f"Kiến thức game: đạt, bản {game(root)}")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
