# Từ điển game: cơ sở dữ liệu mọi yếu tố PoE2 mà app biết

Hieu yêu cầu ngày 24/12/2026: thay vì suy đoán, app và Claude phải tra trong một danh sách đủ mọi yếu tố của game.
Dữ liệu nằm ở `crates/buildgen/data/codex/`, chép nguyên văn từ Path of Building PoE2 (bản ghi ở `version.json`, hiện 0.28.0), mỗi mục một
dòng nên tìm bằng `grep` được. **Muốn biết một skill, support, node, món đồ làm gì thì tra ở đây trước, không dựa vào trí nhớ.**

| File | Có gì | Số mục |
| --- | --- | --- |
| `classes.json` | Class, chỉ số gốc, ascendancy | 10 |
| `skills.json` | Skill gem: mô tả, tag, loại, vũ khí, chi phí, mọi dòng ở level 20 | 587 |
| `supports.json` | Support: mô tả, mọi dòng, gắn được vào loại nào | 658 |
| `passives.json` | Cây passive: node nhỏ, notable, keystone, ascendancy, bản riêng theo class, công thức anoint | 5164 |
| `bases.json` | Loại đồ, vũ khí, jewel, flask, charm: implicit, chỉ số gốc, yêu cầu | 1618 |
| `affixes.json` | Prefix, suffix của đồ, jewel, flask, charm; dòng corrupt, desecrated, bloodmarked: bậc, ra ở đâu | 4173 |
| `uniques.json` | Unique, kể cả jewel unique | 507 |
| `runes.json` | Rune, soul core, idol: tác dụng theo từng loại đồ | 702 |
| `essences.json`, `emotions.json` | Essence và liquid emotion cho dòng gì trên loại đồ nào | 769, 96 |
| `bonuses.json` | Affinity, thưởng thêm của charm | 122 |
| `minions.json` | Đệ và spectre: máu, sát thương, kháng, Spirit | 1251 |
| `lines.json` | Mỗi dòng chỉ số khác nhau trong mọi file trên và nghĩa của nó | 6038 |
| `purposes.json` | Danh sách công dụng, luật đọc dòng, phần ghi tay cho support và cho từng dòng | |

## Nghĩa của một dòng

- `gain`, `lose`: công dụng được thêm và mất đi. `when`: điều kiện để dòng có tác dụng.
- `vi`: lời giải thích viết tay cho 229 dòng mà luật không đọc được. Chủ dự án soạn ngày 24/12/2026, sau đó đối chiếu với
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
- Dòng được đọc bằng luật theo chữ, nên có dòng đọc sai: soát ngẫu nhiên 60 dòng thì khoảng 5 dòng thừa hoặc lệch một công dụng. Riêng support: 657 support đều phải có nghĩa (có test), nhóm
  nào luật đọc sai thì ghi tay ở mục `supports` của `purposes.json`.

Cố vấn dùng `gain` và `lose` của support (`ROLE` trong `runeglass_pob.lua`): chỉ tự thay một support bằng support làm cùng việc.
Khác việc thì đưa vào mục "Đánh đổi" kèm phần được và mất.

## Chưa có

- Boss, quái thường và mod map: file tương ứng trong PoB 0.28.0 còn là dữ liệu PoE1.
- Omen, currency và tỉ lệ ra affix: PoB không có.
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
thì không máy nào báo, nên sau bản vá lớn cần đọc lại các dòng có số trong mục `lines`.

Dựng tay, sau khi sửa `purposes.json`:

```
cargo run --release -p runeglass-pobengine --example install -- <thư mục engine>
cargo run --release -p runeglass-pobengine --example codex -- <thư mục engine> crates/buildgen/data/codex
python3 -I tools/datapack/codex_summary.py
cargo test -p runeglass-buildgen codex
```
