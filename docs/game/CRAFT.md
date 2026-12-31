# Craft: luật và quy trình

Bản game 1.0.1. Số trong trang này phải khớp từ điển (`crates/buildgen/data/codex/`); khác nhau thì từ điển đúng. Lúc soát sau bản vá, sửa `checked` của trang trong `tools/knowledge/sources.json`.

Trang này nói dùng currency theo thứ tự nào, lúc nào thì dừng. Luật lấy từ chữ trong tệp game 1.0.1, còn các quy trình là ghép từ luật đó và hai guide 1.0, chưa thử trong game.

```mermaid
flowchart LR
  A[Chọn base đủ item level] --> B[Magic: một dòng quý] --> C[Rare: Regal hoặc Essence] --> D[Fracture: cần 4 dòng thường]
  D --> E[Sửa, thêm dòng: Chaos, Exalted, Omen] --> F[Desecrate vào ô trống] --> G[Divine, quality] --> H[Socket, rune] --> I[Vaal hoặc Sanctify: có thể mất đồ]
```

Điều kiện, số dòng thêm và bớt của từng currency: `crafting.json`. Chữ gốc: `currencies.json`.

## Luật cứng

App nên chặn mọi gợi ý trái với các luật này. Mục Craft tiếp của app hiện chặn theo **Số dòng** và **Crafted** (`CRAFT` trong `runeglass_pob.lua`); app chưa gợi ý craft bằng các cách còn lại.

- **Số dòng:** Magic tối đa 1 prefix và 1 suffix. Rare tối đa 3 và 3. Riêng **jewel Rare** tối đa 4 dòng: 2 và 2 (`affixLimit` trong `Item.lua` của PoB, mức `pob`). Dòng "+1 Prefix Modifier allowed" (Liquid Contempt trên jewel, base như Dusk Ring, rune Serle's Triumph) cộng trừ vào mức này.
- **Crafted:** mỗi món chỉ có một dòng Crafted, tức dòng định sẵn từ Essence, Alloy, hoặc liquid emotion dùng lên jewel (loại Ancient cho Time-Lost Jewel). Chữ trên liquid emotion và Essence of the Breach ghi thẳng "Crafted"; Essence khác và Alloy chỉ ghi "guaranteed modifier", hiểu là Crafted theo từ khóa `Crafted`. Rune Astrid’s Creativity cho thêm một dòng nữa.
- **Vừa Crafted vừa Fractured:** dòng từ Potent Liquid Contempt, Ancient Potent Liquid Contempt (jewel) và Essence of the Breach (Amulet, Ring). Dòng này chiếm chỗ Crafted duy nhất và khóa vĩnh viễn, nên sau đó món cũng không dùng được Fracturing Orb và Forgemark.
- **Desecrated:** mỗi món một lần. Nếu đã đủ dòng thì mất ngẫu nhiên một dòng. Muốn làm lại phải xóa dòng cũ bằng Orb of Annulment kèm Omen of Light.
- **Fractured:** cần ít nhất 4 dòng khóa được, và món chưa có dòng Fractured nào (Fracturing Orb không dùng được trên món đã Fractured). Dòng Desecrated không tính. Dòng đã khóa không xóa, không đổi được nữa.
- **Forgemark:** không đánh dấu được món đã có dòng Fractured. Vì thế phải đánh dấu hết các dòng xấu rồi mới Reforge một lần. Upgrading Forgemark (Sanguar Resin, Thread, Oil) nhiều khả năng theo cùng luật vì cũng là Forgemark, nhưng chữ trên ba món này không nói: mức suy luận.
- **Bloodmark:** mỗi món một dấu, chỉ thay suffix.
- **Corrupted và Sanctified:** gần như hết craft. Chỉ currency của đền Vaal còn dùng được trên đồ Corrupted.

## Chọn cấp currency

Bản Greater và Perfect loại bỏ các dòng cấp thấp, nên dòng ra tốt hơn. Ba guide 1.0 ghi cùng số này.

**Điều kiện** (từ khóa `BetterCurrencyMinimumLevel`): currency có Minimum Modifier Level không dùng được trên món có item level thấp hơn mức đó. Ví dụ Perfect Exalted Orb cần món item level từ 50. Ngoại lệ về dòng ra: nếu mức này làm một loại dòng bị loại hết, không còn tier nào, thì loại dòng đó vẫn ra được dù level thấp hơn.

| Currency | Thường | Greater | Perfect |
| --- | --- | --- | --- |
| Transmutation, Augmentation | không giới hạn | dòng từ level 44 | dòng từ level 70 |
| Regal, Exalted, Chaos | không giới hạn | dòng từ level 35 | dòng từ level 50 |
| Forgemark | không giới hạn | dòng từ level 35 | dòng từ level 50 |

- **Item level của base quyết định trần.** Dòng cần item level bằng hoặc hơn level của nó. Món định giữ tới cuối thì chọn base từ 75 tới 82: đếm trong `affixes.json`, item level 75 ra được tier cao nhất của khoảng một nửa số nhóm dòng, 82 thì ra được hết. Món mặc tạm lúc mới vào map thì từ 65 là đủ (quy trình 2).
- **Xương Gnawed** chỉ dùng cho đồ item level tới 64. **Xương Ancient** ra dòng từ level 40.

### Vật liệu Forgemark

| Món | Thường | Greater | Perfect | Nâng tier (item level tới 35) | Bloodmark |
| --- | --- | --- | --- | --- | --- |
| Weapon, Quiver | Crimson Iron | Sanguine Iron | Sovereign Iron | Sanguar Resin | Bloodvial of Komaki (Weapon; Quiver chưa rõ) |
| Armour, Belt | Scarlet Hide | Incurable Hide | Undying Hide | Sanguar Thread | Bloodvial of Eldra (Armour; Belt chưa rõ) |
| Amulet, Ring | Vermilion Gold | Auric Gold | Eternal Gold | Sanguar Oil | Bloodvial of Rithva; Bloodvial of Sevira (Amulet; Belt và Ring chưa rõ) |
| Jewel (chỉ jewel Rare) | Raw Bloodstone |  |  |  |  |

## Quy trình 1: đồ mặc lúc lên level

1. Nhặt base trắng hoặc xanh có loại phòng thủ đúng build.
2. Dùng Transmutation rồi Augmentation. Không có dòng cần thì bỏ, lấy base khác.
3. Dùng Regal, rồi Exalted nếu dư. Có Lesser Essence đúng dòng thì dùng thay Regal.
4. Đồ item level tới 35: dùng Sanguar Resin, Thread hoặc Oil để nâng một dòng tốt lên một tier.
5. Gắn rune bù kháng còn thiếu.

**Dừng khi** món đủ dùng cho 10 level kế tiếp. Đừng dùng Fracture, Desecrate cấp cao hay Vaal ở chặng này.

## Quy trình 2: vũ khí hoặc giáp vào endgame

1. Chọn base item level từ 65 nếu chỉ mặc tạm lúc mới vào map. Định giữ tới cuối thì chọn từ 75 tới 82, xem mục Chọn cấp currency.
2. Dùng Transmutation và Augmentation tới khi có một dòng tier cao.
3. Dùng Essence hoặc Greater Essence để lên Rare với dòng định sẵn. Lúc này món có 2 tới 3 dòng.
4. Dùng Exalted kèm Omen of Sinistral hoặc Dextral Exaltation để thêm đúng bên còn trống.
5. Desecrate vào ô trống cuối, kèm Omen of Sinistral hoặc Dextral Necromancy. Mở dòng ở Well of Souls rồi chọn.
6. Thêm quality, socket, rune.

**Vì sao Desecrate sau cùng:** nếu món đã đủ dòng thì mất ngẫu nhiên một dòng, còn nếu còn ô trống thì không mất gì.

## Quy trình 3: giữ một dòng quý bằng Fracture

Dùng khi món có một dòng tier 1 rất khó ra lại.

1. Đưa món lên đúng 4 dòng thường. Đừng Desecrate trước, vì dòng Desecrated không tính vào 4.
2. Dùng Fracturing Orb. Với 4 dòng, cơ hội khóa đúng dòng là 1 trên 4.
3. Khóa trúng: dùng Annulment và Chaos để dọn các dòng còn lại, rồi thêm dòng mới.
4. Khóa trượt: bán hoặc làm món khác, vì dòng khóa sai nằm đó vĩnh viễn.
5. Xong phần dòng thường thì mới Desecrate.

**Lưu ý:** món đã Fracture không dùng được Forgemark nữa. Phải chọn một trong hai đường.

## Quy trình 4: thay dòng xấu bằng Forgemark

Dùng khi món Rare đã có 3 hoặc 4 dòng tốt và còn 1 tới 3 dòng xấu.

1. Đánh dấu **tất cả** dòng xấu bằng Forgemark cấp cao nhất bạn có.
2. Muốn một suffix Bloodforged thì dùng Bloodvial cho một dòng trong số đó.
3. Reforge tại Reforging Bench. Mỗi dấu thành một dòng Fractured ngẫu nhiên.
4. Các dòng mới không đổi được nữa. Dòng cũ không đánh dấu vẫn sửa được.

Đường này hơn Chaos ở chỗ bạn chọn đúng dòng nào mất. Cái giá là không làm lại được.

## Quy trình 5: bước cuối

Chỉ dùng cho món đã xong và bạn chấp nhận mất.

| Cách | Được gì | Mất gì | Hợp với |
| --- | --- | --- | --- |
| Vaal Orb | có thể thêm dòng corrupt hoặc socket vượt trần | có thể đổi mất dòng tốt, hoặc không có gì | món có bản dự phòng |
| Vaal Orb và Omen of Corruption | chắc chắn có thay đổi | thay đổi đó vẫn có thể xấu | khi cần socket hoặc dòng corrupt |
| Omen of Sanctification và Divine Orb | mỗi dòng nhân với 0,78 tới 1,22 | số có thể giảm, hết craft | món có dòng cộng level skill |
| Architect’s Orb | tác động thêm một lần lên đồ đã corrupt | có thể phá hủy món đồ | món giá trị thấp hơn phần thưởng |

**Dùng Divine trước Sanctify**, vì Sanctify nhân trên số đang có. Nếu hệ số trải đều trong khoảng 0,78 tới 1,22 thì trung bình là 1, và mỗi dòng có 50% cơ hội tăng. Đó là giả định, GGG không ghi cách chia.

## Cơ hội tính được

GGG không cho biết trọng số của từng dòng. Các phép trong bảng này không cần trọng số, chỉ giả định mỗi dòng trên món có cơ hội bị chọn bằng nhau. App không có số nào về cơ hội ra một dòng cụ thể, nên không được hiện số đó.

| Việc | Cơ hội |
| --- | --- |
| Fracture trúng dòng cần, món có n dòng khóa được | 1 trên n, n ít nhất là 4 |
| Annulment xóa đúng dòng xấu, món có n dòng | 1 trên n |
| Annulment kèm Omen một bên, bên đó có k dòng | 1 trên k |
| Chaos không đụng dòng quý, món có n dòng, không có dòng khóa | n trừ 1, chia n |
| Annulment kèm Omen of Light | chắc chắn xóa dòng Desecrated |

Ví dụ: món có 3 prefix và 3 suffix, trong đó 1 suffix xấu. Annulment thường trúng 1 trên 6, thêm Omen of Dextral Annulment thì 1 trên 3.

**Kết quả Vaal Orb:** [Conquest Capped](https://conquestcapped.com/guides/path-of-exile-2/corruption/) ghi khoảng một phần tư cho mỗi kết quả trên đồ Magic và Rare: không đổi, đổi 1 tới 3 dòng, thêm dòng corrupt, thêm socket hoặc quality. Số này do người chơi thử, không phải của GGG.

## Khi nào dừng

App nên so chi phí craft tiếp với giá mua món tương đương.

1. Tính tổng giá currency của bước kế tiếp theo giá Currency Exchange hiện tại.
2. Chia cho cơ hội trúng để ra chi phí trung bình. Ví dụ bước giá 10 Exalted, trúng 1 trên 4, thì trung bình tốn 40 Exalted.
3. Nếu cao hơn giá mua món tương đương thì khuyên mua.
4. Trước bước có thể làm mất dòng quý, luôn hiện cảnh báo và cơ hội mất.

## Chưa biết

- **Bloodvial dùng lên loại đồ nào:** phần tác dụng và phần cách dùng của cùng một món ghi khác nhau trong `currencies.json`. App chỉ nên chắc với loại đồ mà cả hai phần cùng ghi.

| Món | Phần tác dụng | Phần cách dùng | Cả hai cùng ghi |
| --- | --- | --- | --- |
| Bloodvial of Komaki | Weapon | weapon, quiver | Weapon |
| Bloodvial of Eldra | Armour | armour, belt | Armour |
| Bloodvial of Sevira | Amulet, Belt | amulet, ring | Amulet |

- **Vaal Orb trên món Sanctified:** từ khóa `Sanctified` chỉ nói "most methods" không dùng được, không kể tên Vaal Orb. PoB không cho corrupt món Sanctified (`corruptible` trong `Item.lua`), nhưng đó là cách PoB làm, chưa ai thử trong game.

Nguồn chung cho quy trình là cộng đồng, nên app nhắc tới quy trình thì ghi "theo guide cộng đồng".
