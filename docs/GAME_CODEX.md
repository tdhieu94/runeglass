# Từ điển game: cơ sở dữ liệu mọi yếu tố PoE2 mà app biết

Hieu yêu cầu ngày 24/12/2026: thay vì suy đoán, app và Claude phải tra trong một danh sách đủ mọi yếu tố của game.
Dữ liệu nằm ở `crates/buildgen/data/codex/`, chép nguyên văn từ Path of Building PoE2 (bản ghi ở `version.json`, hiện 0.28.1, bản game 1.0.1), mỗi mục một
dòng nên tìm bằng `grep` được. **Muốn biết một skill, support, node, món đồ làm gì thì tra ở đây trước, không dựa vào trí nhớ.**
Quy tắc bắt buộc: mục "Kiến thức game" trong [CLAUDE.md](../CLAUDE.md). Nguồn và mức tin của từng file: `tools/knowledge/sources.json`.

## Tra nhanh một tên

```
python3 -I tools/knowledge/look.py "Spell Echo"
python3 -I tools/knowledge/look.py Stealth --sau 2
python3 -I tools/knowledge/look.py "Blade of Night" --level 17
```

Lệnh nhận tên, mã hoặc nguyên một dòng chỉ số (số bao nhiêu cũng được), in chữ gốc, ghi chú sửa chữ cũ, công thức, mức tin, file chứa nó và mọi mục nối với nó. `--sau 2` đi tiếp một
bước nữa; mức tin của cả chuỗi là mức thấp nhất trong chuỗi. `--het` in hết danh sách dài, `--json` để máy đọc. Không thấy thì lệnh in
"chưa có dữ liệu" kèm tên gần giống: khi đó không đoán, đi tìm nguồn.

## Hỏi gì thì mở file nào

| Câu hỏi | Mở |
| --- | --- |
| Skill, support làm gì, ghép với nhau được không | `skills.json`, `supports.json`; luật ghép: [game/GEM.md](game/GEM.md) |
| Một mục nối với những mục nào | `look.py` ở trên, dữ liệu ở `links.json` |
| Số của skill ở level khác 20 | `skill_levels.json` |
| Chữ trong game có còn đúng không | `corrections.json` |
| Một từ trong game nghĩa là gì (Stealth, Glory, Ambush…) | `keywords.json`, tiếng Việt ở `names_vi.json` |
| Cơ chế riêng của một class, ascendancy | [game/CO_CHE_CLASS.md](game/CO_CHE_CLASS.md), chữ gốc ở `passives.json` |
| Sát thương, giáp, né, ailment tính thế nào | [game/CONG_THUC.md](game/CONG_THUC.md), `formulas.json` |
| App tính một skill thế nào, chỗ nào khác PoB | [POE2_MECHANICS.md](POE2_MECHANICS.md) |
| Hai support có đi chung một skill được không | `family` trong `supports.json`, kiểu nối `same_category` |
| Dòng này có trên đồ nào, level bao nhiêu | `look.py "<dòng>"`, hoặc `affixes.json`; relic, Vaal Unique, corrupt nâng cấp: `other_mods.json` |
| Dòng này làm gì | `lines.json` (công dụng), `meanings_vi.json` và mục `lines` của `purposes.json` (câu tiếng Việt) |
| Unique có những dòng gì, bản cũ và biến thể ra sao | `uniques.json` (`other` là dòng của biến thể khác), `unlisted_uniques.json` |
| Đồ gốc, đồ runeforge ra gì | `bases.json`, `runeforge.json` |
| Currency dùng thế nào, craft theo thứ tự nào | `currencies.json`, `crafting.json`, [game/CRAFT.md](game/CRAFT.md) |
| Đệ và spectre | `minions.json`, `minion_skills.json` |
| Waystone, Tablet, dòng của quái, boss | `map_mods.json`, `tablet_mods.json`, `monster_mods.json`, `bosses.json` |
| Content endgame: cách chơi, Atlas skill, Atlas Master, setup | `crates/trade/data/poe2_content.json`, cách sửa: `docs/CONTENT_GUIDE.md` |
| Khu nào nối khu nào, có boss gì | `areas.json` |

## Từng file có gì

| File | Có gì | Số mục |
| --- | --- | --- |
| `classes.json` | Class, chỉ số gốc, ascendancy | 10 |
| `skills.json` | Skill gem: mô tả, tag, loại, vũ khí, chi phí, mọi dòng ở level 20. `from_item` là skill chỉ có khi mặc món đồ, `internal` là phần game tự kích hoạt. `attack_damage` và các trường khác: xem "Số của skill" bên dưới | 597 |
| `skill_levels.json` | Số của skill từ level 1 đến 40: % sát thương đòn đánh, crit, hồi chiêu, chi phí và số trong từng dòng. Chỉ ghi thứ đổi theo level | 632 |
| `supports.json` | Support: mô tả, mọi dòng, gắn được vào loại nào. `family` và `category`: nhóm của support, cùng nhóm thì không gắn chung một skill. `ignore_minion_types`: không xét loại skill của đệ | 658 |
| `passives.json` | Cây passive: node nhỏ, notable, keystone, ascendancy, bản riêng theo class, công thức anoint | 5164 |
| `bases.json` | Loại đồ, vũ khí, jewel, flask, charm: implicit, chỉ số gốc, yêu cầu. `hidden` là base chỉ có trên Unique hoặc không rơi thường, phân biệt bằng `id` | 1937 |
| `affixes.json` | Prefix, suffix của đồ, jewel, flask, charm; dòng corrupt, desecrated, bloodmarked: bậc, ra ở đâu | 4173 |
| `uniques.json` | Unique, kể cả jewel unique. `lines` là bản PoB đang chọn; `other` là dòng của biến thể, base hoặc phiên bản khác, ghi rõ thuộc cái nào | 507 |
| `runes.json` | Rune, soul core, idol: tác dụng theo từng loại đồ. `bonded` là dòng Bonded, chỉ có hiệu lực khi nhân vật dùng được Bonded | 1255 |
| `essences.json`, `emotions.json` | Essence và liquid emotion cho dòng gì trên loại đồ nào | 769, 96 |
| `bonuses.json` | Affinity, thưởng thêm của charm | 122 |
| `minions.json` | Đệ và spectre: máu, sát thương, kháng, Spirit | 1251 |
| `keywords.json` | Từ khoá: nguyên văn chữ GGG hiện khi trỏ vào một từ trong game (Stealth, Glory, Darkness, Corrupted Blood…). `see` là các từ khoá được nhắc tới | 908 |
| `currencies.json` | Currency, Omen, fragment: làm gì, dùng thế nào. Không gồm essence (đã có file riêng) và currency PoE1 còn sót trong file game | 221 |
| `map_mods.json` | Dòng của Waystone. `on` là bậc Waystone (`low` đến `highest`, `any`), hoặc `desecrated` | 125 |
| `tablet_mods.json` | Dòng của Tablet, `on` là loại Tablet | 86 |
| `monster_mods.json` | Dòng của quái Magic và Rare: chỉ số gốc và con số. `rare_only` là chỉ quái Rare có. Dòng không có số nào là skill riêng, chỉ biết qua `id` | 76 |
| `bosses.json` | Boss endgame: kháng, giáp, né, máu và sát thương gốc (% so với quái cùng level), gặp ở đâu | 19 |
| `lines.json` | Mỗi dòng chỉ số khác nhau trong mọi file trên và nghĩa của nó | 6890 |
| `runeforge.json` | Base nào runeforge thành base nào, `id` trỏ tới base ẩn trong `bases.json` | 838 |
| `timeless.json` | Passive mà Timeless Jewel đặt vào cây: Heroic Tragedy, Undying Hate | 77 |
| `minion_skills.json` | Skill của đệ thường. Không ghi dòng "Deals …" vì sát thương nhân theo level của đệ | 309 |
| `other_mods.json` | Dòng từ nguồn riêng, `source` là: `relic`, `unique_relic`, `unique_tablet`, `strongbox`, `logbook`, `remnant`, `ultimatum`, `corrupt_upgrade`, `vaal_unique`, `unique_pool` (Unique có dòng thay đổi theo từng viên), `hand_wraps` (Gloves Unique thành Fists of Stone), `affix` (PoB sót) | 1411 |
| `areas.json` | Khu: act, level, nối tới đâu, boss | 540 |
| `unlisted_uniques.json` | Unique có tên trong game mà chưa có dòng nào ở `uniques.json`. Gặp chúng thì app nói "chưa có dữ liệu" | 7 |
| `formulas.json` | Công thức, hằng số, quái theo level, ví dụ có đáp án. Từ mã PoB, cộng đồng đo | 14 công thức |
| `crafting.json` | Điều kiện, số dòng thêm và bớt của từng currency. `group` là tên của cả nhóm; `min_mod_level` là số của cộng đồng, điều kiện đi kèm ở `minimum_modifier_level`. `unclear`: trường chưa biết chắc | 54 |
| `meanings_vi.json` | Câu tiếng Việt cho từng dòng trong `lines.json` | 5745 |
| `names_vi.json` | Tiếng Việt của currency, từ khoá; công dụng của vật phẩm khác (chìa boss, Uncut Gem, mảnh ghép) | |
| `links.json` | Mục nào nối với mục nào, dựng từ các file trên. `kinds` nói nghĩa và mức tin của từng kiểu nối, `missing` là tên chưa tìm thấy mục tương ứng | 13 kiểu |
| `corrections.json` | Chữ trong file game đã cũ, hoặc mâu thuẫn với chỗ khác trong file game: câu gốc, app hiểu thế nào, nguồn. Không sửa file gốc, vì lần dựng sau sẽ mất | 4 |
| `purposes.json` | Danh sách công dụng, luật đọc dòng, phần ghi tay cho support và cho từng dòng | |

## Số của skill

- `attack_damage`: hệ số sát thương đòn đánh ở level 20, của phần chính (1.25 là 125%). `attack_parts` là số của từng phần khi skill có nhiều phần (Earthquake:
  cú đập và dư chấn); phần không có trong danh sách thì dùng `attack_damage`. PoB không ghi số thì game hiểu là 100%.
- `attack_damage_from`: skill loại Attack mà không có số. `also` là số nằm ở skill đi kèm trong `also` (đạn nỏ, bẫy). `none` là nguồn không ghi số.
- `crit`: % crit gốc của phần chính. `types` trong `also`: loại của skill đi kèm. `minion_types`: loại skill mà đệ của nó dùng.
  `unsupportable`: không gắn support được.
- Support gắn được vào skill nào: kiểu nối `fits` trong `links.json`, tính bằng đúng luật ghép ở [game/GEM.md](game/GEM.md).

## Nghĩa của một dòng

- `gain`, `lose`: công dụng được thêm và mất đi. `when`: điều kiện để dòng có tác dụng.
- `vi`: lời giải thích viết tay cho 246 dòng mà luật không đọc được. Chủ dự án soạn ngày 24/12/2026, sau đó đối chiếu với
  dữ liệu PoB và chữ giải nghĩa từ khoá trên poe2db; chỗ nào khác game thì theo game. Nguồn là mục `lines` trong `purposes.json`.
- `unsure: true`: lời giải thích chưa có gì trong game xác nhận (7 dòng: câu cá, máu me, Divine Flight).
- `unread: true`: chưa ai giải thích. App coi là chưa biết, không đoán. Hiện không còn dòng nào; PR tự động liệt kê khi bản mới có thêm.
- Node cho chọn một trong nhiều nhánh có `options` là tên các nhánh; tác dụng của mỗi nhánh là các dòng ngay sau tên nó.
- PoB cắt câu dài thành nhiều dòng. `CODEX.parts` trong `runeglass_pob.lua` nối lại trước khi đọc.
- PoB 0.28.0 tính ngược hai dòng Iron Grip và Iron Will (Grip là sát thương đòn đánh bắn đạn, Will là phép). Hiện chỉ unique
  Irongrasp có và nó mang cả hai, nên số không sai.
- `unmeasured`: dòng PoB không tính được, nên số đo của PoB không phản ánh nó.
- Skill gem có thêm: `also` là skill đi kèm gem mà không có gem riêng (vụ nổ, Shade đâm lưng, bẫy); `hidden` là tên gốc của
  các chỉ số ẩn, game không viết ra chữ và PoB cũng không tính. Tên nói về hoạt ảnh, nhắm mục tiêu, hiển thị đã được bỏ
  (`CODEX.LOOKS`). `hidden` là chỗ tìm cơ chế còn thiếu, chưa phải kết luận: phải tra thêm trước khi tính.
- Cố vấn báo cho người chơi các dòng `unmeasured` của mọi skill đang bật và của node Ascendancy đang cộng (`CODEX.uncounted`), sau khi bỏ
  dòng app đã tự tính (`counts` trong `cycles.lua`) và dòng không đổi sát thương hay sống sót (`codex::matters`).
- Dòng được đọc bằng luật theo chữ, nên có dòng đọc sai: soát ngẫu nhiên 60 dòng thì khoảng 5 dòng thừa hoặc lệch một công dụng. Riêng support: 658 support đều phải có nghĩa (có test), nhóm
  nào luật đọc sai thì ghi tay ở mục `supports` của `purposes.json`.

Cố vấn dùng `gain` và `lose` của support (`ROLE` trong `runeglass_pob.lua`): chỉ tự thay một support bằng support làm cùng việc.
Khác việc thì đưa vào mục "Đánh đổi" kèm phần được và mất.

## Chưa có

- Đòn đánh của từng boss (`Data/BossSkills.lua` của Path of Building PoE2 0.28.1 vẫn toàn đòn của boss PoE1, đừng dùng), kháng Chaos bao nhiêu là đủ ở từng level, và phần kháng hay giảm sát thương mà game cộng riêng cho một trận (nếu có). `bosses.json` chỉ là chỉ số gốc. App lấy kháng ở đó khi người chơi chọn boss trong Cố vấn; boss không có trong file thì chưa có số.
- Tỉ lệ ra affix và tỉ lệ rơi đồ: GGG không công bố. Trọng số trong file game chỉ là ra được hay không, nên các file trên không ghi.
- Level tối thiểu của dòng khi dùng currency Greater và Perfect: file game mô tả chúng giống bản thường. `crafting.json` ghi số mà ba guide cộng đồng cùng nêu. Riêng Forgemark có số trong `keywords.json` (35 và 50).
- Dữ liệu chỉ thấy ở trang cộng đồng chưa cho phép dùng lại, nên không đưa vào repo công khai này: tỉ lệ ra affix (Craft of Exile), kháng và đòn của boss campaign và boss map (poe2db), dòng nào thuộc Vaal Unique nào, Alloy nào cho dòng nào, dòng của các Unique trong `unlisted_uniques.json`. Muốn dùng thì xin phép trang đó trước. `bosses.json` cũng từ poe2db (CC BY-NC-SA 3.0): phải ghi nguồn và không dùng cho mục đích thương mại.

## Các file nối với nhau thế nào

| Từ | Trường | Tới |
| --- | --- | --- |
| Mọi file có `lines` | chữ của dòng, đổi số thành `#` | `lines.json`, `meanings_vi.json`, `purposes.json` |
| `supports.json` | `require`, `exclude` | `types` trong `skills.json` |
| `affixes.json`, `other_mods.json` | `on` | loại đồ và tag của base |
| `essences.json`, `emotions.json` | `mod` | `id` trong `affixes.json` hoặc dòng riêng của essence |
| `uniques.json` | `base` | `name` trong `bases.json` |
| `runeforge.json` | `from`, `id` | `name`, `id` trong `bases.json` |
| `minions.json` | `skills` | `id` trong `minion_skills.json` (spectre thì chỉ có tên) |
| `keywords.json` | `see` | `id` của từ khoá khác |
| `crafting.json` | `currency` | `name` trong `currencies.json` |
| `areas.json` | `to` | `id` của khu khác |
- Impale, Ambush, Darkness, Shade: có chữ mô tả nhưng PoB không tính số. App tính thêm Ambush, Darkness và Shade lặp lại đòn, xem [POE2_MECHANICS.md](POE2_MECHANICS.md).

## Cập nhật theo game

GGG đổi game, Path of Building cập nhật theo (thường sau bản vá vài giờ đến vài ngày), rồi từ điển theo Path of Building:

1. Workflow `Codex` (`.github/workflows/codex.yml`) xem bản PoB mới 6 giờ một lần, so với `version.json`.
2. Có bản mới thì dựng lại toàn bộ và mở một PR trên nhánh `codex/auto`. Nội dung PR (`tools/datapack/codex_summary.py`) liệt kê
   dòng mới, dòng không còn, mục thêm, bỏ, đổi, và **dòng nào chưa có nghĩa**.
3. Dòng chưa có nghĩa thì thêm vào `lines` hoặc `supports` trong `purposes.json` ngay trên nhánh đó rồi dựng lại. Workflow không ghi
   đè nhánh đã có đúng bản PoB. Chưa thêm cũng gộp được: app coi là chưa biết, không đoán.
4. Gộp PR thì app đã cài tự tải `supports.json` (nghĩa của support, phần Cố vấn dùng) ở lần mở kế tiếp. Tên công dụng và luật đọc
   nằm trong app, đổi chúng thì cần bản phát hành.

Lời giải thích viết tay có chỗ nhắc con số của từ khoá (ví dụ Soul Eater 1%, tối đa 50) mà dòng gốc không ghi. GGG đổi con số đó
thì PR liệt kê ở phần "Từ khoá": đọc lại các dòng nhắc tới từ khoá đó trong mục `lines`, và luật trong [POE2_MECHANICS.md](POE2_MECHANICS.md).

Bảy file không đến từ PoB (`currencies`, `map_mods`, `tablet_mods`, `monster_mods`, `other_mods`, `areas`, `unlisted_uniques`) lấy từ file game qua RePoE bằng
`tools/datapack/world.py`, do workflow `Data pack` chạy 6 giờ một lần; bản game ghi ở `gameVersion` trong từng file. `bosses.json` lấy từ
poe2db bằng `tools/datapack/bosses.py`, **chạy tay sau mỗi bản vá lớn**.

Dựng từ điển còn kiểm mọi `SkillType` mà mã Lua của app nhắc tới có thật trong PoB. Lua không báo lỗi khi gọi tên không tồn tại, nên trước
đây luật "skill cần điều kiện thì Shade không lặp lại" đã không chạy mà không ai biết.

Hai workflow đó chạy luôn `tools/knowledge/links.py`, nên `links.json` theo kịp dữ liệu. Sửa tay `crafting.json` hay `formulas.json` thì tự chạy
lệnh này; quên thì `check.py` báo đỏ. Hai PR cùng đổi từ điển thì `links.json` và
`skills.json` dễ xung đột: gộp `main` vào nhánh rồi dựng lại, không sửa tay từng dòng. GGG sửa câu nằm trong `corrections.json` thì `check.py` cũng báo để bỏ ghi chú.

Dựng tay, sau khi sửa `purposes.json`:

```
cargo run --release -p runeglass-pobengine --example install -- <thư mục engine>
cargo run --release -p runeglass-pobengine --example codex -- <thư mục engine> crates/buildgen/data/codex
python3 -I tools/knowledge/links.py
python3 -I tools/datapack/codex_summary.py
cargo test -p runeglass-buildgen codex
```

File làm tay (`formulas`, `crafting`, `meanings_vi`, `names_vi`, `purposes`, `bosses`, `corrections`, [POE2_MECHANICS.md](POE2_MECHANICS.md), các trang trong `docs/game/`) không tự đổi theo game. `sources.json` ghi
bản game mà mỗi file được soát lần cuối. App lên bản mới thì `check.py` báo đỏ cho tới khi có người soát lại. Danh sách cần soát:
`python3 -I tools/knowledge/check.py --stale`, cũng có sẵn trong nội dung PR của `Codex` và `Data pack`.
