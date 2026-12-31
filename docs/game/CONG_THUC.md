# Công thức tính sát thương và phòng thủ

Bản game 1.0.1. Số trong trang này phải khớp từ điển (`crates/buildgen/data/codex/`); khác nhau thì từ điển đúng. Lúc soát sau bản vá, sửa `checked` của trang trong `tools/knowledge/sources.json`.

Công thức lấy từ cách tính của Path of Building PoE2 0.28.1. Đây là kết quả cộng đồng đo và suy ra, không phải tài liệu GGG công bố. Hằng số, bảng quái 100 level và các ví dụ có đáp án để kiểm code nằm trong `codex/formulas.json`.

Tệp đó có 14 nhóm công thức ở mục `formulas`, mỗi công thức có `id`, biểu thức chạy được, ý nghĩa từng đầu vào và một ví dụ. `tools/knowledge/check.py` tính lại mọi ví dụ.

App không tính theo trang này: app dùng thẳng Path of Building. Trang này để hiểu và để kiểm một con số lạ.

## Quy tắc cộng và nhân

- **increased, reduced:** cộng tất cả lại với nhau, rồi nhân một lần.
- **more, less:** mỗi dòng nhân riêng.
- **added:** cộng vào số gốc trước khi nhân.

```latex
\text{Kết quả} = (\text{gốc} + \text{added}) \times \left(1 + \sum \text{increased}\right) \times \prod (1 + \text{more})
```

## Thứ tự tính một Hit

1. Lấy sát thương gốc: vũ khí nhân % của skill (Attack), hoặc số của gem (Spell). Cộng added, nhân với hệ số added của skill.
2. Đổi loại do skill (ví dụ 40% Physical thành Cold). Tổng quá 100% thì chia lại theo tỉ lệ.
3. Đổi loại do nguồn khác: đồ, passive, support.
4. “Gain as extra”: tính trên số sau bước 3, cộng thêm mà không trừ loại cũ.
5. Nhân increased và more. Chỉ tính các dòng hợp với loại **cuối cùng**.
6. Nhân Critical nếu có.
7. Trừ Armour, kháng và các hiệu ứng nhận sát thương của địch.

Bước 5 là chỗ dễ sai nhất: Physical đã đổi hẳn thành Fire thì dòng “tăng Physical” không còn tác dụng.

## Critical

```latex
\text{Crit} = (\text{gốc} + \text{added}) \times (1 + \sum inc) \times \prod more
```

Sát thương thêm của Critical gốc là 100%, tức Hit Critical bằng 2 lần Hit thường. Quái là 30%. Dòng “increased Critical Damage Bonus” nhân trên số 100% này.

## DPS

```latex
\text{DPS} = \left[ Hit \times (1 - Crit) + HitCrit \times Crit \right] \times \text{Tỉ lệ trúng} \times \text{Số lần mỗi giây}
```

```latex
\text{Số lần mỗi giây} = \frac{1}{\dfrac{\text{thời gian gốc}}{(1 + inc) \times more} + \text{thời gian cộng thêm}}
```

Phần (1 + inc) × more của tốc độ được làm tròn hai chữ số. Server xử lý mỗi 0,033 giây, nên tốc độ rất cao có giới hạn thật.

## Tỉ lệ trúng và né

Bạn đánh quái:

```latex
\text{Trúng} = \frac{1.25 \times Acc}{Acc + 0.3 \times Eva}
```

Quái đánh bạn:

```latex
\text{Trúng} = 1 - \frac{0.95 \times Eva}{Eva + 4 \times Acc}
```

Cả hai không thấp hơn 5%, và tỉ lệ trúng của bạn không quá 100% (trừ Amazon có Critical Strike). Accuracy giảm dần theo khoảng cách, từ 2 mét tới 9 mét, thấp nhất còn 10%.

## Armour

```latex
\text{Giảm} = \frac{Armour}{Armour + 10 \times \text{sát thương Hit}}
```

Trần 90% cho người chơi, 75% cho quái. Hit càng lớn thì Armour càng yếu.

| Armour | Hit 500 | Hit 1.000 | Hit 3.000 |
| --- | --- | --- | --- |
| 5.000 | 50,0% | 33,3% | 14,3% |
| 10.000 | 66,7% | 50,0% | 25,0% |
| 30.000 | 85,7% | 75,0% | 50,0% |

Armour âm thì đảo dấu: địch nhận thêm sát thương theo cùng công thức, tối đa 100%.

## Evasion và Deflect trước quái level 82

| Điểm | Né nếu là Evasion | Deflect nếu là Deflection |
| --- | --- | --- |
| 2.000 | 18% | 15% |
| 5.000 | 35% | 33% |
| 10.000 | 51% | 54% |
| 20.000 | 67% | 80% |

Hai cột là hai chỉ số khác nhau, không phải cùng một điểm. Deflect chặn 40% sát thương của Hit, tối đa 95% cơ hội.

```latex
\text{Deflect} = 100 - \left( \frac{Acc}{Acc + 0.12 \times Deflection} \times 150 - 50 \right)
```

## Block

Block = (gốc của khiên + added) × (1 + tổng increased) × more, làm tròn, không quá trần. Trần mặc định 50%, nâng tối đa 90%.

## Kháng

- Trần mặc định 75%, tối đa 90%. Chaos không bị phạt.
- Fire, Cold và Lightning bị phạt theo level của khu:

| Level khu từ | 1 | 16 | 33 | 45 | 54 | 60 | 65 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Phạt | 0 | −10 | −20 | −30 | −40 | −50 | −60 |
| Chặng | Act 1 | Act 2 | Act 3 | Act 4 | Act 5 | Act 6 | endgame |

- Bảy mức phạt lấy từ PoB (`resistancePenalty` trong `ConfigOptions.lua`, mức `pob`). Mốc level lấy từ trang [Resistances](https://conquestcapped.com/guides/path-of-exile-2/resistances/) của Conquest Capped, cập nhật 13/12/2026 (mức `community`), chưa thử trong game.
- **Chưa rõ:** Act 3 có khu level 45 và 46 (The Black Chambers, Atziri's Temple), Act 5 có khu level 60 (Noble Terraces, Square of the Saviour…). Tính theo level và tính theo Act cho hai mức phạt khác nhau ở các khu này. Mở bảng nhân vật trong game mới biết bên nào đúng.
- **Mức app đang dùng:** đúng bảng trên (`ASSUME.PENALTY` trong `runeglass_pob.lua`, có test giữ khớp `formulas.json`). File build không ghi đang ở khu nào, nên app coi khu cùng level với nhân vật và nói đó là giả định. Ở ba level chưa rõ (45, 46, 60) app tính theo level và ghi mức nếu tính theo Act. Người chơi chọn mức khác trong PoB thì theo mức đó.
- Penetration không kéo kháng của địch xuống dưới 0. Exposure và Curse thì có thể.

## Sát thương bạn nhận

```latex
\text{Nhận} = \left[ Hit \times (1 - \text{giảm từ Armour}) \times (1 - \text{kháng}) + \text{cộng phẳng} \right] \times (1 + \sum \text{taken}) \times \prod \text{more taken}
```

Phần đổi loại (ví dụ “20% Physical taken as Fire”) tính trước, rồi mỗi loại đi qua lớp giảm riêng.

## Life, Mana, ES

| Chỉ số | Gốc | Mỗi level | Theo thuộc tính |
| --- | --- | --- | --- |
| Life | 16 | 12 | 2 mỗi Strength |
| Mana | 30 | 4 | 2 mỗi Intelligence |
| Accuracy | 0 (level 1) | 6 | 6 mỗi Dexterity |
| Evasion | 7 | 0 | 0 |

App hiện nay: Mana hồi được mỗi giây lấy từ PoB (tự hồi, leech, nhận khi đánh trúng), so với Mana tốn mỗi giây. App luôn nêu hai mức: không uống flask, và uống đều flask đang đeo trong trận 120 giây (`MANA` và `DRINK` trong `runeglass_pob.lua`). Skill tốn Life (Blood Magic, Lifetap) thì tính y như vậy với Life tự hồi và leech, và flask Life đang đeo (`LIFE`).

Mana hoặc Life mỗi giây từ flask = lượng hồi mỗi lần x số lần uống / độ dài trận. Số lần uống = số nhỏ hơn giữa phần nguyên của (charge tối đa + charge tự sinh trong trận) / charge mỗi lần, và độ dài trận / thời gian hồi. Ví dụ: 517,7 mỗi lần, 75 charge, 10 charge mỗi lần, trận 120 giây: 7 lần, 30,2 mỗi giây.

Mana hồi 4% mỗi giây. ES bắt đầu hồi sau 4 giây, mỗi giây 12,5%. Runic Ward hồi 5% mỗi giây.

ES chịu sát thương thay cho Life. Hai luật riêng (từ khóa `EnergyShield`, `Bleeding`, `Poison`):

- **Chaos** trừ ES gấp đôi: 1.000 sát thương Chaos lấy mất 2.000 ES.
- **Bleed và Poison** đi qua ES, trừ thẳng vào Life. Vậy Poison tuy là Chaos nhưng không trừ ES.

## Ailment

| Ailment | Từ Hit | Mỗi giây | Thời gian |
| --- | --- | --- | --- |
| Bleed | Physical | 30% của Hit | 8 giây, trên người chơi 5 giây |
| Poison | Physical, Chaos | 20% của Hit | 4 giây |
| Ignite | Fire | 20% của Hit | 5 giây |

- Tính trên sát thương **trước** khi địch giảm trừ, nhưng DPS của ailment vẫn đi qua kháng của địch.
- **Bleed** gây thêm 100% sát thương khi mục tiêu đang di chuyển **hoặc** Bleed đó bị Aggravated (từ khóa `Bleeding`, `Aggravate`), tức 60% của Hit mỗi giây. Aggravated nghĩa là luôn coi như mục tiêu đang di chuyển, nên có cả hai cũng chỉ thêm 100% một lần. Đã Aggravated thì giữ tới khi Bleed đó hết giờ. Mỗi Bleed tính riêng: Bleed gây sau đó không tự bị Aggravated.
- **Shock:** tăng 20% sát thương nhận, 8 giây (người chơi 4 giây). Cơ hội = 25% × Hit / ngưỡng ailment, tính sau giảm trừ.
- **Ignite:** 20% × Hit / ngưỡng ailment, tính trước giảm trừ, chỉ là phần của **một Hit**. Cơ hội thật cộng dồn qua Flammability (từ khóa `Flammability` trong `keywords.json`):
  - Mỗi Hit Fire đặt một lớp Flammability, bằng 1% cho mỗi 5% ngưỡng ailment mà Hit đó gây ra. Dòng tăng cơ hội gây ailment làm lớp này lớn hơn.
  - Các lớp cộng dồn tới 100%, mỗi lớp có thời gian riêng, mặc định 8 giây, trên người chơi 4 giây (`BaseFlammabilityDurationPlayer` trong `Data/Misc.lua` của PoB, mức `pob`).
  - Lớp của Hit hiện tại được đặt **trước** khi xét Hit đó có Ignite hay không. Vậy cơ hội của một Hit là tổng mọi lớp còn trên mục tiêu, kể cả lớp của chính nó.
  - Ví dụ: Hit 20.000 Fire lên ngưỡng 71.303 (quái level 82) cho 5,61%. Đánh Hit thứ tư khi ba lớp trước còn hiệu lực thì cơ hội là 4 × 5,61% = 22,44%.
  - Thứ gây Ignite mà không đánh trúng (như Ignited Ground) không quay số: chỉ Ignite khi tổng Flammability tới 50%.
- **Freeze:** tích thanh, đầy thì đóng băng 4 giây (người chơi 2 giây). Sau mỗi lần dính, trong 14 giây thanh cần thêm 500% (Electrocute: 15 giây, 500%), nhiều lần thì cộng dồn. Nguồn: `FreezeThresholdModifier`, `FreezeModifierDuration`, `ElectrocuteThresholdModifier`, `ElectrocuteModifierDuration` trong `Data/Misc.lua` của Path of Building 0.28.1 (chép từ GameConstants.dat); cách cộng dồn theo `calcFreezeRate` của Path of Building, chưa đo trong game.
- DPS theo thời gian bị chặn ở 35.791.394.

## Stun và các thanh tích

Heavy Stun, Freeze, Electrocute, Pin tích theo Hit chia cho ngưỡng Poise của quái. Hệ số lần lượt 0,58; 2,1; 1,7; 4,2. Physical và Melee mỗi thứ nhân thêm 1,5 cho Heavy Stun, nên Melee Physical được 2,25.

Ngưỡng ailment của bạn mặc định bằng nửa Life. Ngưỡng Stun mặc định bằng Life, và cao hơn 50% sau mỗi lần bị Stun trong 4 giây gần nhất.

## Quái theo level

| Level | Life | Damage | Accuracy | Evasion | Armour | Ngưỡng ailment | Ngưỡng Poise |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 20 | 249 | 37 | 140 | 160 | 89 | 275 | 542 |
| 40 | 1.253 | 90 | 391 | 347 | 418 | 1.568 | 2.352 |
| 60 | 4.834 | 181 | 914 | 591 | 1.500 | 6.959 | 8.386 |
| 65 | 6.555 | 212 | 1.114 | 663 | 2.023 | 9.649 | 26.703 |
| 70 | 11.148 | 248 | 1.351 | 738 | 2.712 | 18.272 | 53.405 |
| 75 | 18.609 | 288 | 1.632 | 819 | 3.617 | 34.602 | 106.973 |
| 79 | 24.852 | 324 | 1.893 | 887 | 4.540 | 43.685 | 140.949 |
| 82 | 32.956 | 354 | 2.114 | 941 | 5.375 | 71.303 | 236.905 |

Đây là số gốc của quái thường. Từng con nhân thêm hệ số riêng, rồi nhân theo độ hiếm. Mỗi người chơi thêm vào nhóm cho quái +50% Life và ES.

## Ví dụ tính đủ từ đầu tới cuối

Vũ khí 100 đến 150 Physical, skill 200%, thêm 30% dạng Fire. Có 120% increased Attack damage, 50% increased Fire damage, một support 25% more. Critical 10%, thưởng Critical 150%. Đánh 1,5 lần mỗi giây, Accuracy 3.000. Địch level 82, kháng Fire 40%, bạn xuyên 15%.

| Bước | Physical | Fire |
| --- | --- | --- |
| Gốc 125 × 200% | 250 | 0 |
| Thêm 30% dạng Fire | 250 | 75 |
| Nhân increased | × 2,2 = 550 | × 2,7 = 202,5 |
| Nhân more 1,25 | 687,5 | 253,1 |
| Địch giảm trừ | Armour 43,9%, còn 385,8 | Kháng 25%, còn 189,8 |
| Hit Critical × 2,5 sau giảm trừ | 1.309,3 | 474,6 |

Hit thường 575,7; Hit Critical 1.783,9; trung bình 696,5. Tỉ lệ trúng 100%. **DPS = 696,5 × 1,5 = 1.044,8.**

Hit Critical bị Armour giảm ít hơn (23,8% thay vì 43,9%), nên phải tính Armour riêng cho hai trường hợp.

## Điểm app hay tính sai

- Lấy trung bình Hit rồi mới trừ Armour.
- Cộng more như increased.
- Dùng dòng tăng của loại sát thương cũ sau khi đã đổi loại.
- Coi Penetration kéo kháng xuống âm.
- Quên mức phạt kháng theo khu.
- Coi cơ hội Ignite của một Hit là toàn bộ, quên các lớp Flammability trước đó.
- Dùng Bleed 8 giây cho cả sát thương lên người chơi.
- Nhân đôi Bleed hai lần khi mục tiêu vừa di chuyển vừa bị Aggravated.
- Cho ES đỡ Bleed và Poison, hoặc quên Chaos trừ ES gấp đôi.

## Chưa biết

- **Mức tối thiểu của Light Stun:** từ khóa `Stun` ghi cơ hội dưới 15% coi như 0%, còn từ khóa `StunThreshold` (ngưỡng Stun của người chơi) ghi dưới 10%. Hai chữ đều của game, chưa rõ trong trận tính theo số nào. PoB đang dùng 15 cho cả hai phía (`LightStunMinimumChance`, `LightStunMinimumChancePlayer` trong `Data/Misc.lua`); đó là cách PoB làm, không phải bằng chứng.

## Chưa có nguồn chắc

Path of Building đặt giả định cho boss: boss thường 30% kháng nguyên tố; pinnacle và uber 50% kháng; uber nhận ít hơn 70% sát thương. GGG không công bố các số này.

App không dùng 30% và 50% đó. Mức app đang dùng:

| Trường hợp | Fire, Cold, Lightning | Chaos | Nguồn |
| --- | --- | --- | --- |
| Người chơi tự nhập trong Path of Building | theo số nhập | theo số nhập | người chơi |
| Đã chọn boss trong Cố vấn | số của boss đó | số của boss đó | `bosses.json` (poe2db, mức `community`) |
| Chưa chọn: boss thường, pinnacle, uber | 11% | 0% | trung bình 19 boss trong `bosses.json`; giả định `boss_resist` |
| Boss đã chọn nhưng chưa đủ số | 11%, app nói là chưa có số | 0% | như trên |

Boss thường chưa có số riêng nên dùng chung mức 11%. Phần uber nhận ít hơn 70% sát thương vẫn theo Path of Building. Chưa kiểm mức nào trong game. Chi tiết: [POE2_MECHANICS.md](../POE2_MECHANICS.md), mục "Kháng của boss".
