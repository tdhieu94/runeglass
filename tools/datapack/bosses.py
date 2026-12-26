#!/usr/bin/env python3
"""Chép kháng, giáp, máu và sát thương gốc của các boss endgame PoE2 từ poe2db vào từ điển.

Path of Building coi mọi boss đỉnh có 50% kháng nguyên tố và Bosses.lua của nó còn là boss PoE1; bản xuất RePoE
không có quái. Số trên poe2db là chỉ số gốc của quái (đã cộng phần của độ hiếm Unique), chưa gồm dòng Waystone hay
phần game cộng riêng cho từng trận. Chạy tay sau mỗi bản vá lớn, workflow không gọi tới.

Cách chạy: python3 -I tools/datapack/bosses.py <bản game> crates/buildgen/data/codex/bosses.json
"""

import html
import json
import re
import sys
import time
import urllib.parse
import urllib.request

# (tên trang trên poe2db, id quái trong trận endgame, gặp ở đâu)
BOSSES = [
    ("The Arbiter of Ash", "DemonClawBoss", "Ba Crisis Fragment từ ba Citadel"),
    ("The Arbiter of Divinity", "ArbiterofDivinity_", "Origin Core"),
    ("Sevira, Sovereign of Silas", "VampireQueenConquerorsBoss", "Ba Signet từ ba Warlord"),
    ("Xesht, We That Are One", "ItThatReturned", "Breach"),
    ("The Raven Trickster", "TangmazuBoss", "Delirium"),
    ("Vessel of Kulemak", "KulemakBoss", "Abyss"),
    ("The Bodach", "RitualWendigoBoss", "Ritual"),
    ("The King in the Mists", "VoodooKingBoss2MAP", "Ritual"),
    ("The Aberration", "CyclopsSpiderBoss", "Expedition"),
    ("Olroth, Origin of the Fall", "Olroth", "Expedition"),
    ("The Trialmaster", "TheTrialmaster_", "Trial of Chaos"),
    ("Zarokh, the Temporal", "SilentSpiresApparition", "Trial of the Sekhemas"),
    ("Atziri, the Red Queen", "AtziriBossPhaseOne", "Đền Atziri"),
    ("Jamanra, the Abomination", "PerennialKingMap", "Copper Citadel"),
    ("Count Geonor", "BaronBossHumanFormMap", "Iron Citadel"),
    ("Doryani, Royal Thaumaturge", "DoryaniPastMap", "Stone Citadel"),
    ("Eldra, Warlord of Rathmire", "CountessDreamBossConquerors", "Conquerors of Wraeclast"),
    ("Laukoto, Warlord of Morukoa", "TavakaiDreamBossConquerors", "Conquerors of Wraeclast"),
    ("Rithva, Warlord of Lazarin", "AsalaDreamBossConquerors", "Conquerors of Wraeclast"),
]


def plain(s: str) -> str:
    return re.sub(r"\s+", " ", html.unescape(re.sub(r"<[^>]+>", "", s))).strip()


def number(s: str | None) -> int | None:
    return int(re.sub(r"[^\d-]", "", s)) if s else None


def versions(page: str) -> dict:
    """Mỗi bản của boss trên trang: {id quái: chỉ số}."""
    out = {}
    for part in page.split('<span data-tabname="')[1:]:
        head = part[: part.find('data-category="')]
        if 'data-category="MonsterVarieties"' not in part[:400] or "<small>" not in head:
            continue

        def field(name: str) -> str | None:
            m = re.search(rf'</i>{name}</div><div>(.*?)</div>', part, re.S)
            return plain(m[1]) if m else None

        res = [int(x) for x in re.findall(r"-?\d+", field("Resistance") or "")]
        area = re.search(r"<th>Area<td>(.*?)<tr>", part, re.S)
        if len(res) != 4:
            continue
        out[plain(head.split("<small>")[1].split("</small>")[0])] = {
            "area": plain(area[1]) if area else "",
            "resist": dict(zip(("fire", "cold", "lightning", "chaos"), res)),
            "armour": number(field("Armour")) or 0,
            "evasion": number(field("Evasion")) or 0,
            "energy_shield": number(field("Energy Shield From Life")) or 0,
            "life": number(field("Life")),
            "damage": number(field("Damage")),
        }
    return out


def main() -> None:
    version, path = sys.argv[1], sys.argv[2]
    rows = []
    for name, id, where in BOSSES:
        url = "https://poe2db.tw/us/" + urllib.parse.quote(name.replace(" ", "_"))
        req = urllib.request.Request(url, headers={"User-Agent": "Mozilla/5.0"})
        found = versions(urllib.request.urlopen(req, timeout=60).read().decode())
        time.sleep(0.5)
        if id not in found:
            print(f"{name}: chọn id trong {json.dumps(found)}")
            continue
        rows.append({"name": name, "id": id, "where": where, **found[id], "source": url})
    body = ",\n".join(json.dumps(r, ensure_ascii=False) for r in rows)
    with open(path, "w", encoding="utf-8") as f:
        f.write(f'{{"gameVersion": "{version}", "items": [\n{body}\n]}}\n')
    print(f"{len(rows)} / {len(BOSSES)} boss")


if __name__ == "__main__":
    main()
