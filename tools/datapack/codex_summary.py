"""Tóm tắt từ điển game đã đổi gì so với một commit, viết bằng Markdown cho nội dung PR.

Cách chạy: python3 -I tools/datapack/codex_summary.py [commit gốc, mặc định HEAD]
"""

import json
import re
import subprocess
import sys

DIR = "crates/buildgen/data/codex/"
LISTS = [
    ("Skill", "skills"),
    ("Số theo level của skill", "skill_levels"),
    ("Support", "supports"),
    ("Node cây passive", "passives"),
    ("Loại đồ", "bases"),
    ("Affix", "affixes"),
    ("Unique", "uniques"),
    ("Rune", "runes"),
    ("Essence", "essences"),
    ("Liquid emotion", "emotions"),
    ("Affinity, charm", "bonuses"),
    ("Đệ, spectre", "minions"),
    ("Skill của đệ", "minion_skills"),
    ("Runeforge", "runeforge"),
    ("Passive của Timeless Jewel", "timeless"),
    ("Từ khoá", "keywords"),
]
KEY = ("id", "name", "pool", "base", "on", "kind", "class", "from", "level", "mod", "bonded")
SHOWN = 20
BODY_LIMIT = 60000


def index(items: list) -> dict:
    # `also` là chữ trong skill_levels.json (tên skill đi kèm), là danh sách trong skills.json.
    return {json.dumps([i.get(k) for k in KEY] + ([i["also"]] if isinstance(i.get("also"), str) else [])): i for i in items}


def bullets(title: str, lines: list) -> None:
    if not lines:
        return
    print(f"\n### {title} ({len(lines)})")
    for line in lines[:SHOWN]:
        print(f"- {line}")
    if len(lines) > SHOWN:
        print(f"- … và {len(lines) - SHOWN} mục khác")


def names(items: list) -> str:
    unique = sorted({str(i.get("name") or i.get("id")) for i in items})
    more = f" và {len(unique) - SHOWN} mục khác" if len(unique) > SHOWN else ""
    return ", ".join(unique[:SHOWN]) + more


def main() -> None:
    base = sys.argv[1] if len(sys.argv) > 1 else "HEAD"

    def old(name: str, default):
        r = subprocess.run(["git", "show", f"{base}:{DIR}{name}.json"], capture_output=True)
        return json.loads(r.stdout) if r.returncode == 0 else default

    def new(name: str):
        with open(f"{DIR}{name}.json", encoding="utf-8") as f:
            return json.load(f)

    before = old("version", {}).get("version", "?")
    print(f"Từ điển game dựng lại từ Path of Building PoE2: {before} → {new('version')['version']}.")
    print("Gộp PR này thì app đã cài tự tải nghĩa support mới ở lần mở kế tiếp, không cần bản phát hành.")

    lines = {i["line"]: i for i in new("lines")}
    was = {i["line"]: i for i in old("lines", [])}
    notes = new("purposes")["lines"]
    unread = [f"`{k}`" for k, v in lines.items() if v.get("unread")]
    mute = [i["name"] for i in new("supports") if not i.get("gain") and not i.get("lose")]
    if unread or mute:
        print("\n**Cần người giải thích:** thêm vào `lines` hoặc `supports` trong `purposes.json`. App coi là chưa biết, không đoán.")
    bullets("Dòng chưa có nghĩa", unread)
    bullets("Support chưa có nghĩa", mute)
    # Lời giải thích viết tay có thể nhắc số liệu cụ thể mà dòng chữ không có: đổi ở nơi khác thì phải đọc lại.
    bullets("Lời giải thích viết tay không còn dòng nào dùng", [f"`{k}`" for k in notes if k not in lines])
    bullets("Dòng chỉ số mới", [f"`{k}`" for k in lines if k not in was])
    bullets("Dòng chỉ số không còn", [f"`{k}`" for k in was if k not in lines])

    print("\n### Theo từng loại")
    for title, name in LISTS:
        a, b = index(old(name, [])), index(new(name))
        groups = (
            ("thêm", [b[k] for k in b if k not in a]),
            ("bỏ", [a[k] for k in a if k not in b]),
            ("đổi", [b[k] for k in b if k in a and a[k] != b[k]]),
        )
        text = "; ".join(f"{label} {len(items)}: {names(items)}" for label, items in groups if items)
        print(f"- **{title}**: {text or 'không đổi'}")


if __name__ == "__main__":
    import contextlib
    import io

    out = io.StringIO()
    with contextlib.redirect_stdout(out):
        main()
    # Nội dung PR có giới hạn độ dài; "@tên" trong dữ liệu không được thành lời nhắc người dùng GitHub.
    print(re.sub(r"@(?=\w)", "@\u200b", out.getvalue())[:BODY_LIMIT])
