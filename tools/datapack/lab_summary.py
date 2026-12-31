"""Tóm tắt kho build (poe2_lab.json) đã đổi gì (DPS và đòn lớn nhất chịu được) so với một commit, viết bằng Markdown cho nội dung PR.

Không in gì khi không có build nào đổi đáng kể: khi đó không cần mở PR.

Cách chạy: python3 -I tools/datapack/lab_summary.py [commit gốc, mặc định HEAD]
"""

import json
import re
import statistics
import subprocess
import sys

DATA = "crates/buildgen/data/"
PLAYS = {"boss": "Đánh boss", "clear": "Dọn quái", "tank": "Trâu", "cheap": "Đồ rẻ"}
# Đo lại lệch dưới mức này là sai số, không phải build đổi.
NOISE = 0.01
SHOWN = 40
BODY_LIMIT = 60000


def index(catalog: dict) -> dict:
    """Mỗi build tự tìm là một skill của một class trong một lối chơi; build của danh mục nhận ra bằng mã."""
    out = {}
    for e in catalog["builds"] + catalog.get("plays", []):
        plan = (e.get("plan") or {}).get("id")
        out[("plan", plan) if plan else (e.get("play", "boss"), e["class"], e["gems"][0])] = e
    return out


def totals(e: dict) -> tuple:
    k = e.get("kit") or e
    return k["dps"], k.get("hit", 0)


def changed(a: dict, b: dict) -> bool:
    return any(abs(y / max(x, 1) - 1) > NOISE for x, y in zip(totals(a), totals(b)))


def percent(a: float, b: float) -> str:
    return f"{(b / max(a, 1) - 1) * 100:+.0f}%"


def main() -> None:
    base = sys.argv[1] if len(sys.argv) > 1 else "HEAD"
    show = subprocess.run(["git", "show", f"{base}:{DATA}poe2_lab.json"], capture_output=True, check=True)
    before = index(json.loads(show.stdout))
    with open(f"{DATA}poe2_lab.json", encoding="utf-8") as f:
        after = index(json.load(f))
    with open(f"{DATA}poe2_gems.json", encoding="utf-8") as f:
        text = json.load(f)
    gems = {g["id"]: g["name"] for g in (text["gems"] if isinstance(text, dict) else text)}

    def name(e: dict) -> str:
        skill = e["gems"][0]
        return f"{e['class']} ({e['ascendancy']}), {gems.get(skill, skill)}"

    def group(key: tuple) -> str:
        return "Danh mục build soạn sẵn" if key[0] == "plan" else PLAYS[key[0]]

    better = [k for k in after if k in before and changed(before[k], after[k])]
    fresh = [k for k in after if k not in before]
    gone = [k for k in before if k not in after]
    if not (better or fresh or gone):
        return

    print("Kho build tự dựng lại theo lịch: mỗi skill giữ một trong bản đang có và bản vừa dựng, theo ba kết quả và luật của Cố vấn.")
    print("Gộp PR này thì app đã cài tự tải danh sách mới ở lần mở kế tiếp, và lượt dựng sau học từ danh sách đó.")
    print("\nSố đo là của Path of Building, chưa thử trong game. Đã chạy kiểm thử với dữ liệu mới.")
    print(f"\n- **{len(better)}** build đổi, **{len(fresh)}** build mới, **{len(gone)}** build bị thay chỗ, trên tổng {len(after)} build.")
    if better:
        dps, hit = (
            statistics.median(totals(after[k])[i] / max(totals(before[k])[i], 1) for k in better) for i in (0, 1)
        )
        print(f"- Trong các build đổi, mức giữa: DPS {percent(1, dps)}, đòn lớn nhất {percent(1, hit)}.")

    for title in ["Danh mục build soạn sẵn", *PLAYS.values()]:
        lines = []
        for k in better:
            if group(k) == title:
                (d0, h0), (d1, h1) = totals(before[k]), totals(after[k])
                lines.append(f"{name(after[k])}: DPS {d0:,.0f} → {d1:,.0f} ({percent(d0, d1)}), đòn lớn nhất {h0:,.0f} → {h1:,.0f} ({percent(h0, h1)})")
        for k in fresh:
            if group(k) == title:
                d, h = totals(after[k])
                lines.append(f"**Mới:** {name(after[k])}: DPS {d:,.0f}, đòn lớn nhất {h:,.0f}")
        lines += [f"**Bỏ:** {name(before[k])}" for k in gone if group(k) == title]
        if lines:
            print(f"\n### {title} ({len(lines)})")
            for line in lines[:SHOWN]:
                print(f"- {line}")
            if len(lines) > SHOWN:
                print(f"- … và {len(lines) - SHOWN} build khác")


if __name__ == "__main__":
    import contextlib
    import io

    out = io.StringIO()
    with contextlib.redirect_stdout(out):
        main()
    # Nội dung PR có giới hạn độ dài; "@tên" trong dữ liệu không được thành lời nhắc người dùng GitHub.
    print(re.sub(r"@(?=\w)", "@\u200b", out.getvalue())[:BODY_LIMIT], end="")
