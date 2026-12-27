#!/usr/bin/env python3
"""Thử check.py bằng cách làm hỏng từng thứ trên một bản sao. Cách chạy: python3 -I tools/knowledge/test_check.py"""

import importlib.util
import json
import shutil
import subprocess
import sys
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

    def test_links_out_of_date(self):
        self.edit(check.CODEX + "crafting.json", '"currency": "Regal Orb"', '"currency": "Chaos Orb"')
        self.fails(check.connections, "cũ hơn từ điển")

    def test_link_to_nothing(self):
        f = self.root / check.CODEX / "links.json"
        d = json.loads(f.read_text(encoding="utf-8"))
        d["links"][0]["to"].append("keywords:KhongCo")
        d["links"][1]["from"].append("skills:KhongCo")
        f.write_text(json.dumps(d), encoding="utf-8")
        self.fails(check.connections, "keywords:KhongCo không có")
        self.fails(check.connections, "skills:KhongCo không có")

    def test_support_pairs_match_the_game(self):
        self.edit("docs/game/GEM.md", "| 104 | Controlled Destruction,", "| 104 | Rapid Attacks I,")
        self.fails(check.connections, "Rapid Attacks I không gắn được vào Fireball")

    def test_old_text_fixed_by_the_game(self):
        old = json.loads((self.root / check.CODEX / "corrections.json").read_text(encoding="utf-8"))["items"][0]["old"]
        self.edit(check.CODEX + "keywords.json", old, "GGG đã sửa câu này")
        self.fails(check.corrections, "GGG đã sửa")

    def test_skill_lists(self):
        doc = "docs/game/CO_CHE_CLASS.md"
        self.edit(doc, "- **Skill vào Stealth:** ", "- **Skill vào Stealth:** Fireball, ")
        self.fails(check.skill_lists, "có Fireball")
        self.git("reset", "-q", "--hard")
        self.edit(doc, "Spark (Cold)", "Spark (Fire)")
        self.fails(check.skill_lists, "Spark ghi tiêu Fire")
        self.git("reset", "-q", "--hard")
        self.edit(doc, "Spark (Cold), ", "")
        self.fails(check.skill_lists, "thiếu Spark")
        self.git("reset", "-q", "--hard")
        self.edit(doc, "Orb of Storms (Lightning), ", "")
        self.fails(check.skill_lists, '"Tạo Infusion" thiếu Orb of Storms')
        self.git("reset", "-q", "--hard")
        self.edit(doc, "Sand Scour, ", "")
        self.fails(check.skill_lists, '"Tiêu Frenzy Charge" thiếu Sand Scour')
        self.git("reset", "-q", "--hard")
        self.edit(doc, "| Barrage, Spiral Volley", "| Fireball, Barrage, Spiral Volley")
        self.fails(check.skill_lists, '"Tiêu Frenzy Charge" có Fireball')

    def look(self, *args):
        r = subprocess.run([sys.executable, "-I", str(HERE / "look.py"), *args, "--json"], cwd=self.root, capture_output=True, encoding="utf-8")
        return r.returncode, json.loads(r.stdout)

    def test_look_by_name(self):
        code, d = self.look("fireball")
        self.assertEqual((code, d["found"][0]["name"], d["found"][0]["level"]), (0, "Fireball", "game"))
        self.assertTrue(d["found"][0]["file"].endswith("skills.json"))
        self.assertIn("Controlled Destruction", [x["name"] for x in d["found"][0]["links"]])

    def test_look_by_id(self):
        id = next(x["id"] for x in check.items(check.load(self.root, check.CODEX + "skills.json")) if x["name"] == "Fireball")
        code, d = self.look(id, "--sau", "0")
        self.assertEqual((code, [x["name"] for x in d["found"]], d["found"][0]["links"]), (0, ["Fireball"], []))

    def test_look_finds_nothing(self):
        code, d = self.look("Firebal")
        self.assertEqual((code, d["found"]), (1, []))
        self.assertIn("Fireball", d["near"])
        r = subprocess.run([sys.executable, "-I", str(HERE / "look.py"), "Không Có Thật"], cwd=self.root, capture_output=True, encoding="utf-8")
        self.assertEqual(r.returncode, 1)
        self.assertIn("chưa có dữ liệu", r.stdout)

    def test_look_shows_correction(self):
        c = json.loads((self.root / check.CODEX / "corrections.json").read_text(encoding="utf-8"))["items"][0]
        _, d = self.look(c["id"], "--sau", "0")
        self.assertIn(c, [x for e in d["found"] for x in e["corrections"]])

    def test_look_by_line(self):
        code, d = self.look("15% increased Evasion Rating")
        found = {x["ref"].split(":")[0] for x in d["found"][0]["links"]}
        self.assertEqual(code, 0)
        self.assertLessEqual({"affixes", "uniques", "passives", "runes", "keywords"}, found)
        code, d = self.look("increased Evasion Rat")
        self.assertEqual(code, 1)
        self.assertIn("#% increased Evasion Rating", d["near"])

    def test_supports_of_one_category(self):
        def same(name):
            links = check.tool("look").Codex(self.root)
            ref = next(r for r in links.find(name) if r.startswith("supports:"))
            return {x["name"] for x in links.steps(ref, 1) if x["path"][0]["kind"] == "same_category"}

        self.assertIn("Brutality II", same("Brutality I"))
        self.assertIn("Brutality I", same("Brutality II"))
        # Expanse thuộc hai nhóm, tên không giống ai trong nhóm.
        self.assertIn("Magnified Area I", same("Expanse"))
        self.assertNotIn("Expanse", same("Brutality I"))

    def test_look_at_level(self):
        _, d = self.look("Blade of Night", "--level", "17", "--sau", "0")
        self.assertEqual(d["found"][0]["at_level"]["rows"][0]["attack_damage"], 1.48)

    def test_chain_is_as_sure_as_its_weakest_link(self):
        look = check.tool("look")
        order = look.links.LEVELS
        found = look.Codex(self.root)
        ref = found.find("Stealth")[0]
        first = {x["ref"]: x["level"] for x in found.steps(ref, 1)}
        second = [x for x in found.steps(ref, 2) if x["step"] == 2]
        self.assertTrue(second)
        for x in second:
            self.assertGreaterEqual(order.index(x["level"]), order.index(first[x["path"][0]["to"]]))
        self.assertEqual(look.last(["game", "inferred", "pob"]), "inferred")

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
