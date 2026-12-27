#!/usr/bin/env python3
"""Thử check.py bằng cách làm hỏng từng thứ trên một bản sao. Cách chạy: python3 -I tools/knowledge/test_check.py"""

import importlib.util
import json
import shutil
import subprocess
import tempfile
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
REPO = HERE.parent.parent
spec = importlib.util.spec_from_file_location("check", HERE / "check.py")
check = importlib.util.module_from_spec(spec)
spec.loader.exec_module(check)
LUA = "crates/pobengine/lua/runeglass_pob.lua"


class Check(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.tmp = tempfile.TemporaryDirectory()
        cls.root = Path(cls.tmp.name)
        src = json.loads((REPO / check.SOURCES).read_text(encoding="utf-8"))
        files = check.data_files(REPO) | {a["file"] for a in src["assumptions"]} | {"CLAUDE.md", check.DOC, check.SOURCES}
        for f in files:
            (cls.root / f).parent.mkdir(parents=True, exist_ok=True)
            shutil.copy(REPO / f, cls.root / f)
        cls.git("init", "-q")
        cls.git("add", "-A")
        cls.git("-c", "user.name=t", "-c", "user.email=t@t", "commit", "-qm", "base")

    @classmethod
    def git(cls, *args):
        subprocess.run(["git", *args], cwd=cls.root, check=True)

    @classmethod
    def tearDownClass(cls):
        cls.tmp.cleanup()

    def tearDown(self):
        self.git("reset", "-q", "--hard")
        self.git("clean", "-qfd")

    def edit(self, path, a, b):
        f = self.root / path
        s = f.read_text(encoding="utf-8")
        self.assertIn(a, s)
        f.write_text(s.replace(a, b, 1), encoding="utf-8")

    def fails(self, step, word, *args):
        bad = step(self.root, *args)
        self.assertTrue(any(word in b for b in bad), bad)

    def test_file_without_source(self):
        (self.root / check.CODEX / "new.json").write_text("[]")
        self.fails(check.registry, "chưa ghi nguồn")
        self.fails(check.documented, "new.json")

    def test_new_game_version(self):
        now = check.game(self.root)
        self.edit("crates/parser/data/poe2.json", f'"gameVersion": "{now}', '"gameVersion": "9.9.9')
        self.fails(check.reviewed, "formulas.json")
        self.assertIn("báo đỏ", check.stale(self.root))

    def test_assumption_changed(self):
        self.edit(LUA, "BOSS_RESIST = 11,", "BOSS_RESIST = 12,")
        self.fails(check.assumptions, "boss_resist")

    def test_rule_removed(self):
        self.edit("CLAUDE.md", check.RULES[0], "## Khác")
        self.fails(check.rules, "Kiến thức game")

    def test_formula_changed(self):
        self.edit(check.CODEX + "formulas.json", "16 + 12*level", "16 + 13*level")
        self.fails(check.formulas, "life_mana.life")

    def test_formula_cannot_run_code(self):
        self.edit(check.CODEX + "formulas.json", "(16 + 12*level", "(__import__(1) + 12*level")
        self.fails(check.formulas, "chữ lạ")

    def test_broken_link(self):
        self.edit(check.CODEX + "crafting.json", '"currency": "Regal Orb"', '"currency": "Regall Orb"')
        self.fails(check.links, "Regall Orb")

    def test_data_lost(self):
        f = self.root / check.CODEX / "uniques.json"
        rows = json.loads(f.read_text(encoding="utf-8"))
        f.write_text(json.dumps(rows[: len(rows) // 2]), encoding="utf-8")
        (self.root / check.CODEX / "timeless.json").unlink()
        self.fails(check.kept, "uniques.json: còn", "HEAD")
        self.fails(check.kept, "timeless.json: file bị bỏ", "HEAD")

    def test_new_number(self):
        for note, word in (
            ("", "chưa ghi từ đâu ra"),
            ("-- giả định: khong_co\n", "chưa có trong"),
            ("-- nguồn: keywords.json (Stealth)\n", None),
            ("-- giả định: shades\n", None),
            ("-- mức app chọn: vừa đủ để lọc rác\n", None),
        ):
            with self.subTest(note):
                f = self.root / LUA
                f.write_text(f.read_text(encoding="utf-8") + f"\nlocal x = 1\nlocal y = 2\nlocal z = 3\nlocal t = 4\n{note}local STEALTH_TIME = 7\n", encoding="utf-8")
                if word:
                    self.fails(check.new_numbers, word, "HEAD")
                else:
                    self.assertEqual(check.new_numbers(self.root, "HEAD"), [])
                self.git("reset", "-q", "--hard")

    def test_pr_body(self):
        self.assertEqual(check.looked_up(self.root, "HEAD", ""), [])
        self.edit(LUA, "SHADES = 3,", "SHADES = 4,")
        self.fails(check.looked_up, "thiếu dòng", "HEAD", "Đã tra: <!-- keywords.json -->")
        self.fails(check.looked_up, "không có file đó", "HEAD", "Đã tra: khong_co.json")
        self.fails(check.looked_up, "phải nêu tên file", "HEAD", "Đã tra: rồi")
        self.assertEqual(check.looked_up(self.root, "HEAD", "Sửa\n\n**Đã tra:** `keywords.json` (Shade), CONG_THUC.md\n"), [])
        self.assertEqual(check.looked_up(self.root, "HEAD", "Đã tra: không liên quan: chỉ đổi tên hàm"), [])


if __name__ == "__main__":
    unittest.main()
