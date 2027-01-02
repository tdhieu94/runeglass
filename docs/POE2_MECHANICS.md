# Cơ chế PoE2 mà Cố vấn build dựa vào

Luật từ khoá, số đếm về đồ, passive, skill và các chỗ nói PoB thiếu gì: soát lại ngày 27/12/2026 trên Path of Building PoE2 0.28.1 (bản game 1.0.1). Riêng bảng trong mục Đo mức hợp nhau đo ngày 23/12/2026 trên bản cũ 0.27.0, chưa đo lại. Phép đo khác ghi ngày ngay cạnh số. Cây passive theo bản xuất "1.0.0 preview" của GGG.
File này ghi những gì app cần biết để tính build như **một khối**. Số liệu lấy từ mã nguồn và dữ liệu của PoB; đó là cách
cộng đồng tái dựng cơ chế game, không phải công thức GGG công bố.

## 12 nhóm kiến thức và phần app đã có

Danh sách do người dùng đặt ra ngày 23/12/2026. "Có" nghĩa là Cố vấn đọc được dưới dạng dữ liệu, không phải chỉ có bài viết.

| # | Nhóm | Trạng thái | Nguồn trong code | Còn thiếu |
| --- | --- | --- | --- | --- |
| 1 | Class | Có | `poe2_graph.json`: 10 class, chỉ số gốc, điểm xuất phát, node riêng | Điểm mạnh/yếu phải rút ra từ kết quả đo |
| 2 | Ascendancy | Có | `poe2_graph.json`, `Engine::knowledge` | Tác dụng đặc biệt mà PoB chưa tính |
| 3 | Attributes | Có | PoB | Bộ dựng build, Cố vấn và "Hợp build?" đều trừ điểm khi thiếu STR/DEX/INT, mức trừ do app đặt (xem Giới hạn của danh mục build) |
| 4 | Skill gem | Có | `Engine::knowledge`: mọi kỹ năng, loại, mod | |
| 5 | Support gem | Có | `Engine::knowledge`: mọi support, luật gắn | |
| 6 | Passive tree | Có | `poe2_graph.json`, `Engine::knowledge` | |
| 7 | Sát thương | Một phần | PoB, `CYCLE` và `AMBUSH` trong `runeglass_pob.lua`; `buildmind::impale` chỉ chạy bằng công cụ dòng lệnh | Impale chưa vào điểm của app. Ambush, Darkness và một Shade lặp lại đòn đã tính; phần còn thiếu của chúng ở cuối mục Đòn Ambush. Cố vấn và "Hợp build?" dùng điều kiện đặt sẵn trong PoB, chỉ bộ dựng build tự bật điều kiện build tạo được (Cố vấn chỉ bật cái mà skill mở đường nó đề nghị thêm tạo ra) |
| 8 | Phòng thủ | Một phần | PoB: EHP, kháng, hồi phục | Bộ dựng build trừ điểm khi kháng Fire, Cold, Lightning dưới 75%, mức trừ do app đặt (xem Giới hạn của danh mục build). Cố vấn và "Hợp build?" xét thẳng đòn chịu được của từng hệ và không khuyên thứ làm tụt kháng; chưa xét từng loại đòn của boss |
| 9 | Đồ và affix | Có | `Engine::items`: 1618 loại đồ, 3201 affix, 507 unique | |
| 10 | Currency, craft | Một phần | Giá; dòng đáng thêm và essence cho món Ctrl+D; tác dụng của mọi currency và Omen (`currencies.json`) | Chưa gợi ý craft bằng Omen, desecration, Forgemark; tỉ lệ ra affix GGG không công bố |
| 11 | Spirit, Mana | Một phần | Giá Spirit của gem, Mana và Life (nếu skill tốn Life) đủ bao lâu khi không uống flask và khi uống đều | Đường tăng Spirit từ đồ; Life từ Remnant và Recoup |
| 12 | Quái, boss, endgame | Một phần | Mod map nguy hiểm, theo dõi map; `map_mods.json`, `monster_mods.json`, `bosses.json` | `bosses.json` cho phép tính kháng của boss; các file còn lại mới là dữ liệu tra cứu. Đòn riêng của từng boss chưa có |

## Attributes

- 1 STR = +2 Life; 1 DEX = +6 Accuracy; 1 INT = +2 Mana (`CalcPerform.lua`).
- Evasion và Energy Shield không tăng trực tiếp theo DEX và INT. Hai chỉ số này chỉ là yêu cầu để mặc đồ loại đó.

## Đồ và affix

- Rare tối đa 3 prefix và 3 suffix, jewel 2 và 2, Magic 1 và 1. Mỗi món chỉ có một affix của mỗi nhóm (`group`).
- Item level quyết định bậc cao nhất ra được. `Items::best_affixes` trả lời "loại đồ này ở item level này ra được gì tốt nhất".
- Trọng số trong dữ liệu chỉ là 1/0 (ra được hay không), không suy ra được tỉ lệ khi craft.
- 227 affix và 271 unique có ít nhất một dòng PoB không hiểu (đếm bằng `Engine::items`, gồm affix của đồ, jewel, flask và charm; từ điển có thêm các nhóm Desecrated, Corruption, Prospero's Coin và Bloodmarked nên số lớn hơn). `unknown` ghi lại các dòng đó để Cố vấn không coi chúng là vô dụng.

## Cây passive

- Cả game dùng **một cây chung**, class khác nhau ở điểm xuất phát. Hiện có 6 điểm: Witch và Sorceress, Ranger và Huntress,
  Duelist và Mercenary, Shadow và Monk, Warrior, Druid.
- Quanh điểm xuất phát, **221 node có bản riêng theo class**: Witch 23, Duelist 30, Shadow 35, Warrior 32, Huntress 18,
  Mercenary 30, Monk 35, Druid 18. Ranger và Sorceress dùng bản gốc. Trong đó 86 node khác hẳn chỉ số (Witch 23, Huntress 18, Druid 17,
  Duelist 16, Shadow 12), số còn lại chỉ khác id.
- Mỗi ascendancy có cây riêng, 8 điểm. Oracle còn mở thêm các node trên cây chính mà class khác không cộng được.
- Tối đa 99 điểm từ level và 24 điểm từ quest theo bảng của PoB. Điểm weapon set cho phép hai bộ vũ khí dùng hai nhánh khác nhau.
- 680 trên 4.793 mục passive (tính cả bản riêng theo class) có ít nhất một dòng **chỉ chạy khi có điều kiện** (mod mang tag `Condition` hoặc `ActorCondition` trong PoB): đang biến hình, có companion ở gần, đang dùng khiên, kẻ địch bị Shock…

## Skill và support

- Số kỹ năng và support hiện có: bảng "Từng file có gì" trong [GAME_CODEX.md](GAME_CODEX.md).
- Support gắn được hay không do **loại kỹ năng** quyết định: mỗi support có biểu thức "cần" và "cấm", ví dụ cần Projectile, cấm Persistent.
  Support có thể gắn thêm loại mới cho kỹ năng, mở đường cho support khác.
- Hai support có chung ít nhất một mã trong `family` thì không dùng chung trên một kỹ năng, kể cả khi khác tên. Các bậc I, II, III chỉ là một trường hợp. Xem mục Category của support trong [GEM.md](game/GEM.md).
  App chặn theo đúng luật này ở mọi lời khuyên (`codex::clash`, `FAMILY.clash`).
- Khi tìm support, app chỉ thử bậc cao nhất của mỗi tên (Rage III thay cho Rage I, II). Các support khác tên đều được thử, kể cả khi cùng Category, ví dụ Phasing và Ballistics,
  hoặc Inexorable Critical và Avowed Inexorable Critical. Luật Category chỉ chặn việc gắn chung.
- **Inexorable Critical** (`INEXORABLE` trong `runeglass_pob.lua`): PoB tính như đã 10 giây chưa chí mạng (`SecondsSinceInevitableCrit`). App tính theo nhịp đánh và tỉ lệ chí mạng
  của chính build: tỉ lệ chí mạng tăng dần tới đòn chí mạng kế tiếp rồi về mức gốc, bản Avowed còn giảm Critical Damage Bonus theo cùng số giây. App lấy trung bình của cả hai trên mọi đòn.
  Người chơi tự nhập số giây khác 10 trong Path of Building thì theo số đó. Đây là giả định (`crit_ramp`), app hiện dưới bảng số, và coi mỗi lần dùng skill chỉ thử chí mạng một lần.
- 90 support là Lineage, hiếm và đắt. Gợi ý phải tách riêng để không đề xuất thứ người chơi không mua nổi.

## Aura, herald và Spirit

- 164 kỹ năng là loại bền (aura, herald, buff, minion thường trực). 73 kỹ năng giữ Spirit cố định, phần lớn 30, một số 60 hoặc 100;
  phần lớn minion giữ theo từng con, còn một bầy (Wolf Pack...) thì giữ một lần cho cả bầy.
- Spirit là ngân sách chung. Thêm aura là bỏ aura khác, hoặc phải lấy Spirit từ đồ và passive.
- Nhiều buff lấy chỉ số khác làm gốc. Archmage cho 4% sát thương thành Lightning **với mỗi 100 mana tối đa**, chỉ cho spell không channel,
  và làm spell tốn thêm mana. Vì vậy giá trị của Archmage nằm ở lượng mana trên cây và đồ, không nằm ở bản thân gem.

## Thứ tự tính sát thương của đòn đánh

1. Sát thương gốc của kỹ năng hoặc vũ khí, cộng sát thương thêm ("Adds X to Y").
2. Chuyển đổi loại: phần chuyển đổi của kỹ năng trước, rồi tới phần từ đồ và passive. Tổng quá 100% thì chia lại theo tỷ lệ.
3. "Gain as extra" tính trên sát thương **sau khi** chuyển đổi, không lấy bớt loại gốc.
4. Mọi "increased" hợp lệ **cộng dồn thành một nhóm**. Mỗi "more" **nhân riêng**.
5. Chí mạng, tốc độ, tỷ lệ trúng.
6. Kháng của kẻ địch, sau exposure, curse và penetration; rồi các hiệu ứng tăng sát thương nhận vào như Shock.

Hệ quả khi chọn đồ và passive:

- Nhiều "increased" cùng nhóm thì dòng sau giá trị ít hơn dòng trước.
- "More", "gain as extra", penetration và tốc độ nhân với nhau, nên build mạnh thường có mỗi thứ một ít.

## Ailment, theo hằng số trong PoB

| Ailment | Mỗi giây, so với sát thương đòn đánh | Kéo dài |
| --- | --- | --- |
| Bleed | 30%, thêm 100% (thành 60%) khi mục tiêu di chuyển hoặc Bleed bị Aggravated | 8 giây (lên người chơi: 5 giây) |
| Poison | 20% | 4 giây |
| Ignite | 20% | 5 giây |

## Luật lấy từ chữ trong game

Đọc ngày 26/12/2026 trong `keywords.json` (nguyên văn của GGG, PoB 0.28.1, bản game 1.0.1). Đây là luật, chưa phải thứ app đã tính; phần
app đang làm khác luật được ghi ở cột cuối.

| Cơ chế | Luật trong game | App hiện nay |
| --- | --- | --- |
| Glory | Tích theo Power của quái, mỗi skill tối đa một lần mỗi 0,5 giây trên một quái. Quá 15 giây không tích thì mất 2 mỗi giây. Skill đang chạy thì không tích thêm cho chính nó (trừ banner). Mỗi skill có Glory riêng | Chỉ tính cho Eclipse: lâu nhất bao lâu thì bật lại được |
| Combo | Tích khi đánh trúng bằng đòn Strike (cận chiến, không tính Slam), bằng đúng vũ khí gắn với skill. 6 giây không tích thêm hoặc đổi vũ khí thì mất hết | Không tính: app không biết bao lâu dùng lại được skill cần Combo |
| Skill có điều kiện (Conditional) | Chỉ dùng được khi đủ điều kiện, ví dụ Glory hoặc Combo. Shade và Ancestral Spirit không lặp lại được | Shade: không cộng, cả khi gem tự có điều kiện (loại `HasUsageCondition`) lẫn khi support thêm điều kiện (`adds` trong `supports.json`, xét trong `AMBUSH.echoes`). Chữ trong game không nói rõ điều kiện do support thêm có tính không, nên trường hợp sau là giả định và người chơi được báo. Mười hai support như vậy (hai viên cuối bắt có Glory): Ancestral Aid, Combo Finisher I và II, Culmination I và II, Dauntless, Echoing Cry, Garukhan's Resolve, Hit and Run, Vruun's Inevitability, Meginord's Pride, Zerphi's Infamy |
| Monster Power | Thường 1, Magic nhân 2, Rare nhân 5, Unique 20 | PoB đặt 20 khi đánh boss; dọn quái chưa dùng số thấp |
| Elemental Infusion | Nhặt Remnant mới có, giữ 20 giây, tối đa 3 mỗi loại. Skill lặp lại thì mỗi lần tiêu một cái | Phần cần Infusion được nêu là có điều kiện, không cộng |
| Archon | 10 giây, sau đó 20 giây không nhận Archon nào. Tức là nhiều nhất khoảng một phần ba thời gian nếu không có dòng kéo dài hay rút ngắn | Chưa tính |
| Corrupted Blood | Mất máu do sát thương thì mất gấp đôi, tới khi trừ hết Corrupted Blood. Tối đa nửa máu của mục tiêu. Đòn vừa gây ra nó thì không trừ nó | Chưa tính |
| Freeze, Electrocute | Phải tích đầy thanh. Freeze giữ quái 4 giây, Electrocute 5 giây. Chỉ một số skill tích được Electrocute, sát thương Lightning thường thì không | Phòng thử build tính bao lâu Freeze, Electrocute được boss, chỉ cho Freezing Mark và Voltaic Mark (`FUEL.activated`) |
| Shock | Quái chịu thêm 20% sát thương trong 8 giây. Cứ 4% Ailment Threshold cho 1% tỉ lệ gây Shock | PoB tính |
| Chill | Làm chậm 30 đến 50%, 8 giây. Dưới 30% thì bị bỏ qua, nên đòn nhỏ có khi không làm chậm | PoB tính |
| Heavy Stun | Sát thương Physical và đòn cận chiến của người chơi, mỗi thứ tích nhanh hơn 50%. Vừa bị choáng xong thì khó choáng lại. Daze làm quái tích thêm 50% trong 8 giây | Phần cần Primed được nêu là có điều kiện |
| Leech | Hồi trong 1 giây, mỗi loại chỉ một lượt cùng lúc. Đòn trên 40.000 sát thương chỉ tính 40.000. Quái level cao cho leech ít hơn. Đầy máu thì mất leech | PoB cho lượng hồi, chưa cộng vào khả năng sống |
| Guard | Chỉ có một lớp cùng lúc, tối đa 200% máu. Chỉ đỡ đòn đánh trúng | Phần lớn dòng chưa tính |
| Block | Chặn hết sát thương nhưng vẫn bị choáng. Đang choáng hoặc đóng băng thì không chặn được. Đòn boss có ánh đỏ thì không chặn được | Chưa trừ phần không chặn được |
| Accuracy | Trong 2 mét không bị trừ, quá 9 mét có thể mất tới 90% | PoB coi quái đứng cách 2 mét |
| Trap | Nổ 0,4 giây sau khi chạm đất nếu quái trong 1,6 mét, tối đa 7 cái. Đang Stealth thì bẫy không nổ, nhưng ném bẫy không phá Stealth, và vào Stealth được trả một lượt bẫy | PoB tính sát thương từng cái |
| Culling Strike | Giết quái thường từ 35% máu, Magic 20%, Rare 10%, Unique 5%. Quái còn Runic Ward thì không cull được | PoB tính |
| Exposure, Curse, làm chậm | Trên quái Magic, Rare, Unique yếu đi 15%, 30%, 50% | PoB dùng 50% cho boss |

### Riêng cho build Stealth

- **Stealth**: quái chỉ thấy bạn khi bạn vào tầm phát hiện. Quái to có tầm rộng hơn, boss rất rộng; đang Sprint thì bị thấy ngay. **Blind làm
  tầm này nhỏ đi nhiều**. Đánh trúng, bị đánh trúng, dùng skill, hoặc đệ và totem đánh trúng đều phá Stealth.
- Shade tồn tại 6 giây. Đánh boss, Shroud hồi 9 giây một lần thì Shade lần trước đã hết giờ khi vào Stealth lần sau. Vì vậy mỗi lần Ambush
  nhiều khả năng chỉ có một Shade, trừ khi còn nguồn Shade khác hoặc tăng Skill Effect Duration. **Đây là suy ra từ hai con số, chưa đo.**
- **Purple Flame**: gốc 7% sát thương thành Chaos mỗi ngọn, 8 giây, tối đa 10. Into the Breach tăng hiệu lực ngọn lửa 42% ở level 17, 50% ở level 20;
  PoB làm tròn xuống từng ngọn, nên là 9% và 10%. Into the Breach level 17 cứ khoảng 1,24 giây hiện một ngọn. Nếu
  ngọn cũ hết giờ riêng thì giữ được khoảng 6 (có Abundant Remnants II thì khoảng 8,7), nếu nhặt ngọn mới làm mới cả chồng thì giữ đủ 10. Chữ trong game không nói trường hợp nào.
- **Engulfed in Darkness** cũng gây Blind. Impale quái đang dính cho 1 Darkness, tối đa 50 mỗi giây.
- **Decay** (Herald of Chayula) tự nó không gây gì, phải có skill lấy nó đi mới thành sát thương.

## Craft, ngoài affix thường

Nguồn: `currencies.json` và `keywords.json`, bản game 1.0.1.

- **Desecrate** (xương, đầu lâu): thêm một dòng chưa lộ, đủ dòng thì bỏ ngẫu nhiên một dòng. Mở ở Well of Souls. Mỗi món một lần, dòng này không
  Fracture được.
- **Fracturing Orb**: khoá vĩnh viễn một dòng ngẫu nhiên, món Rare phải có ít nhất 4 dòng khoá được và chưa có dòng Fractured.
- **Forgemark** (kim loại và da của league Conquerors): thay một dòng **bạn chọn** bằng dòng Fractured mới khi đem Reforge. Bản Greater cho
  dòng từ level 35, Perfect từ level 50. Món đã có dòng Fractured thì không dùng được.
- **Sanctify** (Omen of Sanctification cùng Divine Orb): nhân riêng từng dòng với 78 đến 122%. Sau đó gần như không craft tiếp được.
- **Crafted** (essence, alloy, liquid emotion): mỗi món chỉ một dòng.
- **Omen**: phần lớn lái lần dùng currency kế tiếp. Các cặp Sinistral và Dextral chọn prefix hay suffix cho Chaos, Exalted, Regal, Annulment, Alchemy,
  essence và Desecrate. Tám loại không thấy giá trên poe.ninja ngày 26/12/2026 (Alchemy, Coronation, Corruption, Greater Annulment,
  Homogenising), có thể không còn rơi.

## Waystone và quái Rare

Nguồn: `map_mods.json`, `monster_mods.json`, bản game 1.0.1. Số ở bậc Waystone cao nhất.

- Dòng hại người chơi: kháng tối đa trừ 8 đến 10%; hồi máu và Energy Shield chậm 36 đến 40%; hồi cooldown chậm 25 đến 30%; flask nhận ít
  charge 30 đến 35%; quái xuyên 14 đến 16% kháng nguyên tố; bị Curse định kỳ (Enfeeble, Temporal Chains, Elemental Weakness).
- Dòng làm yếu sát thương của bạn: quái thêm 35 đến 40% kháng nguyên tố; chí mạng gây ít hơn 26 đến 30%; Curse yếu đi 40 đến 50%.
- Với build Stealth: dòng chậm cooldown làm Shroud lâu hồi hơn, dòng "Temporal Chains" cũng vậy.
- Quái Rare đáng ngại nhất theo con số: đòn Physical phá giáp gấp 10 lần sát thương, chí mạng thêm 300%, không cho hồi quá 50% máu, vùng làm cooldown hồi
  chậm 60%, hút charge flask, bất tử theo nhịp cho cả bầy. Dòng "50% kháng" còn nâng kháng tối đa thêm 10%.

## Kháng của boss: PoB đặt cao hơn thật

PoB coi mọi boss đỉnh có **50% kháng cả ba hệ nguyên tố và 0% chaos**. Chỉ số gốc trên poe2db (`bosses.json`, 19 boss, đọc 26/12/2026) khác
hẳn: trung bình Fire 13%, Cold 9%, Lightning 11%, Chaos 0%. Không boss nào quá 45%. Ví dụ:

| Boss | Fire | Cold | Lightning | Chaos |
| --- | --- | --- | --- | --- |
| Arbiter of Ash | 45 | -15 | 0 | 0 |
| Arbiter of Divinity | -15 | 0 | 45 | 0 |
| Xesht | 15 | 15 | 15 | 0 |
| Sevira, Raven Trickster, Kulemak, Bodach | 0 | 0 | 0 | 0 |
| Jamanra (Copper Citadel) | 45 | -15 | 45 | 0 |
| Count Geonor (Iron Citadel) | 0 | 45 | 0 | 0 |
| Doryani (Stone Citadel) | 45 | 0 | 45 | 0 |

Hệ quả nếu số này đúng trong trận: theo phép tính, build nguyên tố không có xuyên kháng gây tới 1,8 lần số app hiện. Build do app dựng thì
phần lớn đổi ít, vì nhiều build nguyên tố đã lấy khoảng 50% xuyên kháng trên cây passive: đo 259 build trong kho với đồ giữ nguyên,
161 build đổi dưới 1%, 25 build tăng trên 10%, nhiều nhất là 47% (Fireball của Witch). Build Fire đổi nhiều nhất.

Mức kháng cũng đổi cách app chọn đồ và node. Dựng 9 build nguyên tố hai lần ở mỗi mức: bản dựng ở mức 11% có DPS cao hơn trong cả 18 lần so
sánh, thường 10 đến 30%, đổi lại EHP thấp hơn khoảng 10%. Hai lần dựng cùng ở mức 50% chỉ lệch nhau tối đa 8%. Lý do chưa rõ hết: nhiều bản vẫn
lấy lượng xuyên kháng như cũ. Build có dòng đảo ngược kháng của quái (vài build Sorceress) thì giảm khoảng 5%.

App dùng mức kháng nào (`ASSUME.enemy_resist` trong `runeglass_pob.lua`), xét lần lượt:

1. Người chơi tự nhập kháng của một hệ trong Path of Building: theo số đó.
2. Đã chọn boss ở ô "Kháng của boss" trong Cố vấn (`Settings.build_aim.boss`): kháng cả bốn hệ của boss đó trong `bosses.json`. Boss chưa có đủ số
   thì app nói là chưa có và dùng mức chung. Cố vấn, "Hợp build?", danh sách đồ đang tìm và DPS ở trang nhân vật cùng theo lựa chọn này.
3. Chưa chọn boss: mức chung 11% Fire, Cold, Lightning (`ASSUME.BOSS_RESIST`, trung bình của 19 boss, có test giữ khớp với `bosses.json`), Chaos 0%.
   Mức này áp cho cả ba loại boss của PoB: boss thường (PoB đặt 30%), Pinnacle và Uber (PoB đặt 50%). Boss thường **chưa có số riêng**, vì kháng của
   boss map và campaign chỉ thấy ở trang chưa rõ quyền dùng lại, và 30% của PoB không có nguồn từ game. Để 30% thì boss thường lại có kháng cao hơn
   Pinnacle. Phần "nhận ít hơn 70% sát thương" của Uber vẫn theo PoB.
4. PoB đặt kẻ địch không phải boss: app không đặt kháng nào, trừ khi đã chọn boss.

App ghi đang dùng mức nào, và DPS theo mức mặc định của PoB khi hai số khác nhau. Build do app dựng (danh sách có sẵn, tab Tạo build) luôn dùng mức chung.
Chọn boss chỉ đổi kháng; giáp, né và sát thương của boss vẫn theo loại boss trong PoB. Chưa kiểm trong game: chưa biết từng trận có cộng thêm kháng hay
không, và Waystone có thể cộng 35 đến 40%.

## Impale, PoB chưa tính

Theo [poe2db](https://poe2db.tw/us/Impale):

- Hit gây Impale lưu 30% sát thương Physical (trước giảm trừ) của chính hit đó. Impale Magnitude nhân vào phần này.
- Mỗi hit Attack vào mục tiêu đã dính sẽ rút một Impale, lấy cái mạnh nhất trước, và cộng phần đã lưu vào hit. Phần cộng thêm không
  được khuếch đại lần nữa.
- Mục tiêu giữ tối đa 20 Impale; có đồ và passive nâng trần này. Hit có thể gây Impale thì không rút được Impale.
- Rút từ mục tiêu đang dính Poison gây thêm một vụ nổ bằng 20% phần đã lưu trong 1,5 mét.
- Spectral Impale cộng Chaos thay vì Physical, vụ nổ bằng 60% phần đã lưu.

Vì vậy build Impale chia làm hai việc: một skill bắn nhiều hit để chất đầy, một skill khác để rút. Sát thương nằm ở **cả vòng**, không ở
DPS của một skill. PoB 0.28.1 vẫn đặt cứng `ImpaleChance = 0` trong `CalcOffence.lua` và không đọc được các dòng "Maximum Impales", "Impale
Magnitude", "extract an additional Impale", nên những lựa chọn cốt lõi của build kiểu này đều ra 0. PoB cũng không đọc "with Ambushing Skills",
nhưng dòng này app đã dạy thêm (xem Đòn Ambush).

Runeglass có công cụ dòng lệnh tính vòng này (Cố vấn, "Hợp build?" và bộ dựng build chưa dùng): `Engine::impale` lấy hit gốc của từng skill ở từng bộ vũ khí từ PoB, `crates/buildmind/src/impale.rs` ghép
skill chất với skill rút rồi thử bỏ từng support, từng notable. Kết quả là sát thương **trước giảm trừ của mục tiêu**, chỉ dùng để so các
lựa chọn. Giả định một nửa số projectile trúng cùng mục tiêu và mục tiêu dính Poison; hai số này chưa đo trong game. Công cụ này chưa tính: Ambush và
Darkness, Fork, cơ hội nhân đôi projectile, Festering Wounds, sát thương Poison, và các dòng Impale có điều kiện ("per Impale extracted").

```
cargo run -p runeglass-pobengine --example impale -- <thư mục engine> <build.xml> > impale.json
cargo run -p runeglass-buildmind --example impale -- impale.json
```

## Phòng thủ

- Kháng nguyên tố bị trừ dần theo level khu, tới -60% từ khu level 65. Trần mặc định 75%, tối đa 90%. Path of Building để -60% cho mọi build chưa chọn mức, kể cả nhân vật level thấp; app tính theo khu, xem [CONG_THUC.md](game/CONG_THUC.md), mục Kháng.
- Armour giảm `armour / (armour + 10 × sát thương đòn)`, trần 90%: tốt với đòn nhỏ, kém với đòn lớn.
- Evasion trần 95% né. Deflect giảm 40% sát thương.
- Energy Shield hồi 12,5% mỗi giây, bắt đầu sau 4 giây.

## Đo mức hợp nhau

`Engine::synergy` lấy một build, thử thêm từng support, aura và notable, rồi thử từng cặp, mỗi lần PoB tính lại toàn bộ build.
Điểm là log(DPS), nên hai thứ nhân với nhau có mức hợp bằng 0. **Dương** là mạnh hơn phép nhân thường, **âm** là giẫm chân nhau.

Đo ngày 23/12/2026 với ba build do app tạo, level 75, đồ trắng:

| Build | Phép tính | Thời gian | Cặp hợp nhất | Cặp giẫm chân nhất |
| --- | --- | --- | --- | --- |
| Tempest Flurry, Acolyte of Chayula | 928 | 3,0 giây | Chaos Attunement và Spaghettification, +0,082 | Heightened Accuracy II và Finesse, -0,059 |
| Spark, Stormweaver | 869 | 3,7 giây | Archmage và Breath of Ice, +0,032 | Controlled Destruction và Avowed Inexorable Critical, -0,079 |
| Lightning Arrow, Deadeye | 950 | 3,5 giây | Ballistics và Feathered Fletching, +0,061 | Ballistics và Heavy Projectiles II, -0,213 |

- Tốc độ: khoảng 230 đến 310 lần tính mỗi giây cho mỗi tiến trình, khi chạy ba tiến trình cùng lúc trên máy 4 nhân.
- Chọn từng thứ theo điểm riêng có thể sai: Ballistics và Heavy Projectiles II đều tốt khi đi riêng, nhưng đi cùng thì thua hẳn Ballistics một mình (+0,139 so với +0,213).

## Giới hạn hiện tại

- PoB mặc định coi các điều kiện là **tắt**. `Engine::conditions` nhận ra điều kiện build tự tạo được từ tốc độ, tỉ lệ trúng, tỉ lệ gây ailment
  của từng skill và từ mô tả gem (Blind, Maim, Stealth), rồi bật chúng; thứ người chơi tự đặt trong PoB được giữ nguyên. Điều kiện chỉ được
  xét một lần trên build gốc: thử thêm một support gây Shock thì các passive ăn theo Shock chưa được tính lại. Việc tự nhận này chỉ áp ở
  phòng thử build; Cố vấn và "Hợp build?" dùng điều kiện người chơi đặt sẵn trong PoB.
- Điểm mới tính DPS của kỹ năng chính. Herald và aura phòng thủ ra 0 vì tác dụng nằm ở vụ nổ riêng hoặc ở EHP.
- Điểm 0 có hai nghĩa: "không có tác dụng" hoặc "PoB không hiểu". Cố vấn phải tách hai trường hợp này, không được khuyên bỏ một lựa chọn
  chỉ vì PoB không đọc được nó.
- Đo với đồ trắng, nên con số chỉ dùng để kiểm chứng cách làm. Lời khuyên phải đo trên build thật.
- Không đo được độ dễ chơi, tầm đánh, độ mượt.
- `links` (suy lý do từ mod) còn thô: phần lớn cặp đo được chưa có lời giải thích tự động.

## Bốn lớp dữ liệu trong code

| Lớp | Ở đâu | Cập nhật khi có patch |
| --- | --- | --- |
| Luật: gem, support, passive, điều kiện | `runeglass_knowledge` trong `runeglass_pob.lua`, đọc bởi `crates/buildmind` | Tự theo bản PoB đang cài |
| Bài học: support, node, skill phụ mà build tương tự từng dùng | `crates/buildgen/src/recall.rs`, rút từ `poe2_lab.json` | Dựng lại kho build thì bài học đổi theo |
| Cây chung và bản riêng theo class | `poe2_graph.json`, tạo bởi `tools/datapack/tree.py` | Workflow `Data pack` |
| Từ điển: mọi mục trong game và nghĩa từng dòng | `crates/buildgen/data/codex`, xem [GAME_CODEX.md](GAME_CODEX.md) | Workflow `Codex`, theo bản PoB mới |

Xem lại số liệu:

```
cargo run --release -p runeglass-pobengine --example knowledge -- <thư mục engine> > knowledge.json
cargo run --release -p runeglass-pobengine --example knowledge -- <thư mục engine> <build.xml> 30 > synergy.json
cargo run -p runeglass-buildmind --example explore -- knowledge.json "Spark" synergy.json
```

## Nguồn

- [Path of Building PoE2](https://github.com/PathOfBuildingCommunity/PathOfBuilding-PoE2): `CalcOffence.lua`, `CalcDefence.lua`, `Data/Misc.lua`, `Data/Skills`.
- [Bản xuất cây passive của GGG](https://github.com/grindinggear/poe2-skilltree-export).
- [Tóm tắt patch 1.0.0](https://metaroad.gg/poe2/news/poe2-1-0-0-full-release-patch-notes): thời gian Bleed, Poison, Ignite khớp với PoB.

## Phòng thử build: app tự dựng 5 đến 10 build mỗi class

Phần app tự tìm chỉ dùng dữ liệu game và phép tính của Path of Building. Build người dùng gửi và guide trên mạng không được dùng làm mẫu.

1. **Mặt bằng chung.** Mọi build được đo ở level 90 với cùng một kiểu đồ rare tầm trung: base thường, affix bậc cao nhất ra được ở item level bằng 2/3 level nhân vật, giá trị giữa khoảng roll, kèm thưởng quest không phải chọn (Spirit, máu, kháng). Đồ trắng không so được skill đánh thường với phép và đệ.
2. **Đo mọi skill.** Skill hợp class và tự gánh được build (không phải skill kết liễu, đi lại, nổ xác, aura). Skill dùng được nhiều loại vũ khí thì thử từng loại. Đệ được nhân với số con đang có và phần thời gian chúng còn sống (xem "Số đệ và thời gian chúng còn sống").
3. **Chọn build khác kiểu nhau** (`buildgen::lab::choose`). Điểm là log(DPS), log(đòn lớn nhất chịu được của hệ thấp nhất) và mức hợp class, trừ điểm khi giống build đã chọn về cách đánh, hệ sát thương, vũ khí hay Ascendancy. Các class lần lượt chọn từng build (`choose_all`) và trừ điểm skill mà class khác đã lấy, nên cả danh sách phủ nhiều skill hơn.
4. **Tối ưu cả bộ** (`runeglass_lab_build`, cũng dùng cho skill người chơi tự chọn trong app): Ascendancy, trang bị, support, aura trong phần Spirit còn trống, skill phụ, cây passive, rồi trang bị và support lần nữa vì cây đã đổi. Điều kiện build tạo được thì bật. Mục tiêu trừ điểm khi thiếu mana, thiếu Str/Dex/Int hoặc kháng nguyên tố dưới 75%.
   - **Điểm xuất phát** (`starts` trong `crates/pobengine/src/lab.rs`): cải thiện từng bước thì nơi bắt đầu quyết định nơi dừng, nên mỗi build được dựng từ kiểu phòng thủ của class, từ Evasion và từ Energy Shield, rồi giữ một bản theo luật ở mục "So các bản dựng" dưới đây. Đo 8 build mẫu với cả sáu kiểu, kiểu tốt nhất gần như luôn nằm trong ba kiểu này.
   - **Support được thử hết**, không cắt giờ. Trước đây mỗi lượt chỉ thử được khoảng một phần tư số support hợp với skill, có build vì vậy mất hơn nửa DPS. Cây passive mỗi vòng đổi nhiều node rồi mới đo lại cả cây.
   - **Bài học từ build đã dựng** (`crates/buildgen/src/recall.rs`, dùng ở `LEARN` trong `runeglass_pob.lua`): xem mục dưới.
   - **Skill phụ** (`add_combo`): tối đa một curse, một mark, một buff hoặc warcry, hai skill mở đường và một skill di chuyển. Curse, mark, buff được đo trực tiếp. Skill mở đường chỉ được giữ khi tạo ra trạng thái (Shock, Blind...) mà skill chính chưa tự tạo, và DPS vẫn tăng sau khi trừ thời gian bấm nó (xem "Thời gian bấm skill mở đường"), hoặc khi nó tạo Charge, Infusion mà skill chính tiêu (xem "Charge và Infusion skill chính tiêu"). Skill di chuyển chọn theo vũ khí và thuộc tính, vì PoB không đo được sự cơ động. Support của skill phụ là gợi ý của game, chưa đo.
   - **Trang bị** (`optimize_gear`): từng ô, thêm dần affix có ích nhất cho cả build, tối đa 3 prefix, 3 suffix và 5 affix mỗi món, chỉ lấy affix ra được trên base đó. Giày luôn có tốc độ chạy. Vũ khí, trang sức và đai được thử nhiều base; giáp theo hệ phòng thủ của build. Spell so gậy hai tay với wand kèm món tay trái. Affix trong danh sách xếp theo mức mất đi khi thiếu nó.
   - **Đóng góp của từng món** (`runeglass_lab_gains`): so với base trắng cùng loại, lấy trung bình của hai cách đo (lắp vào bộ đồ trắng, tháo khỏi bộ đồ đủ). App dùng số này cùng giá trên trade để xếp món nên mua trước (`crates/trade/src/shopping.rs`).
   - **Unique** chỉ là gợi ý: món hơn đồ rare ở cùng ô ít nhất 3% theo PoB, không tính vào số của build.
5. **Ghi số đo lại từ bản lưu**, nên app tính lại ra cùng con số.

### So các bản dựng của cùng một skill

Các bản dựng từ nhiều điểm xuất phát, bản đang có và bản vừa dựng trong kho, đều được so bằng cùng ba kết quả và cùng luật với Cố vấn (`lab::pick` trong `crates/pobengine/src/lab.rs`, luật ở `JUDGE.pick` trong `runeglass_pob.lua`). EHP không còn được dùng để so:

1. Bỏ bản phạm điều kiện cứng mà bản khác không phạm: thiếu kháng (dưới 75%), thiếu thuộc tính, dùng quá Spirit, đánh liên tục mà uống flask Mana đều vẫn thiếu Mana, hoặc mất Life nhanh hơn hồi (có hay không uống flask Life). Một bản đủ Mana thắng một bản thiếu Mana dù bản sau có DPS cao hơn nhiều. Khác Cố vấn ở một chỗ: phải uống flask Mana mới đủ thì không phải là lỗi, vì kho nhận build đó và ghi nhãn trên thẻ. Cố vấn vẫn không tự đổi build của người chơi từ không cần flask thành cần flask.
2. Bản phải uống flask Mana mà hơn bản không cần flask chưa tới 20% sức tấn công thì nhường bản không cần flask (`JUDGE.NEAR`, giả định `flask_near`). Đánh boss, trâu và đồ rẻ: đó là DPS lên boss. Dọn quái: đó là DPS và bầy mỗi phút gộp lại (`Play::offence`). Điểm của lối chơi (`Play::strength`) chỉ tính một phần sức tấn công (`Play::weight`: 0,6 khi đánh boss), nên mức 20% được nhân với phần đó khi so. Hai bản khác cả đòn chịu được thì phần chịu đòn cũng được tính theo trọng số ấy.
3. Bỏ bản mà có bản khác hơn hẳn: một kết quả tăng từ 1%, không kết quả nào giảm quá 1%.
4. Các bản còn lại được mặt này mất mặt kia. Khi đó lối chơi chọn (`Play::strength`, từ DPS lên boss, bầy mỗi phút và đòn lớn nhất chịu được). Hơn nhau chưa tới 1% thì giữ bản đứng trước.

Hai skill khác nhau thì không có chuyện bản nào thay bản nào: danh sách xếp theo kết quả mà lối chơi cần nhất. Riêng mức tối thiểu 5.000 EHP vẫn còn, chỉ để loại build quá mỏng, không để so.

**Điều kiện Mana và Life của kho** (`Entry::barred` trong `crates/buildgen/src/lab.rs`). Build app tự tìm mà uống flask đều trong trận 120 giây vẫn không trả nổi Mana hoặc Life thì không được giữ ở lần dựng sau, trừ khi bỏ đi thì class đó còn dưới 3 build cho lối chơi đó (`keep_unpaid`): lúc ấy bản mạnh nhất ở lại, thẻ vẫn ghi thiếu, và lần gộp nào có build trả nổi thay vào thì bỏ. Build của danh mục người chơi soạn thì vẫn giữ. Thẻ ghi "Cần uống flask Mana" khi uống đều thì đủ, và "Thiếu Mana" hoặc "Thiếu Life" khi uống đều vẫn thiếu; mở ra thì ghi đủ bao nhiêu phần thời gian, kể cả khi quên uống. Bài kiểm cả kho (`every_found_build_can_pay_when_drinking`) bắt buộc mọi build app tự tìm trong kho phải trả nổi khi uống đều.

**Kháng dưới 75%.** Phần hoàn thiện (jewel, rune, anoint, flask) ra build còn hệ nguyên tố dưới 75% kháng thì phòng thử chọn lại một lượt, lần này mỗi điểm thiếu mất 5% điểm thay vì 1% (`resist_loss_fill`), nên rune và jewel bù kháng trước (`fit_kit`, `short_resist` trong `crates/pobengine/src/lab.rs`). Build cũ trong kho cũng được chọn lại lúc gộp. Chọn lại mà build không còn đạt điều kiện vào kho thì giữ bản trước; kháng thật hiện ở ô Kháng khi mở build.

**Thẻ ghi điều chưa biết.** Build nào cũng ghi chưa thử trong game, kèm tên skill và node Ascendancy có dòng đổi sát thương hoặc độ sống sót mà số đo chưa gồm (`Entry::uncounted`, cùng danh sách `CODEX.uncounted` với Cố vấn).

### Support thêm điều kiện dùng

Vài support cho nhiều sát thương hoặc tốc độ, đổi lại chỉ được dùng skill khi đủ điều kiện: Hit and Run (chạy 10 mét trước mỗi lần dùng), Dauntless (đứng yên 1,5 giây), Ancestral Aid (chặn 3 đòn), Combo Finisher, Culmination, Garukhan's Resolve, Vruun's Inevitability (Combo), Echoing Cry (chạy 10 mét), Meginord's Pride và Zerphi's Infamy (Glory), Cadence (dùng từ 6 lần trong 4 giây thì nghỉ 10 giây). Nguồn: `lines` trong `codex/supports.json`. PoB tính như đánh liên tục, nên số đo cao hơn thật.

App chưa biết mỗi điều kiện mất bao lâu trong trận, nên không tự đặt một con số (`USAGE` trong `runeglass_pob.lua`):

- **Cố vấn**: thêm một viên như vậy luôn là đánh đổi, không bao giờ là một bước thường. Mục Đánh đổi có suất riêng cho chúng và ghi rõ điều kiện. Build đang gắn sẵn thì số vẫn là của PoB, kèm dòng giả định.
- **Phòng thử build**: không tự chọn chúng. Build trong kho có sẵn viên đó thì các số là khi không gắn nó, và app nói ra. Lúc gộp kho (`lab merge`, `lab::remeasure`), viên đó được thay ở cả bản cũ lẫn bản mới trước khi so: thử mọi support gắn được, lấy viên PoB chấm cao nhất, rồi chọn lại phần hoàn thiện và đo lại. Build đang trả nổi Mana và Life thì viên mới không được làm nó thiếu. Chọn lại phần hoàn thiện mà build không còn đạt điều kiện vào kho thì lùi từng bước: giữ phần hoàn thiện cũ với viên mới, rồi chỉ bỏ viên cũ và giữ nguyên phần còn lại (số đúng bằng số đang ghi), rồi bỏ viên và chọn lại. Nhờ vậy bản nào thắng thì thẻ cũng không còn support có điều kiện. Kho dựng lại ngày 2/1/2027 không còn build nào có support như vậy.

### Trạng thái tính theo phần thời gian

Shock, Ignite, "vừa chí mạng"... chỉ có mặt khi lần gây gần nhất chưa quá lâu. Path of Building chỉ có bật hoặc tắt, nên phòng thử tính phần thời gian có từng trạng thái rồi lấy trung bình (`UPTIME` trong `runeglass_pob.lua`, giả định `state_mix`):

- **Phần thời gian.** Cứ T giây một đòn, mỗi đòn gây được với tỉ lệ q (tỉ lệ trúng x tỉ lệ gây), mỗi lần kéo dài D giây và làm mới lần trước. Đặt n là phần nguyên và f là phần lẻ của D / T. Phần thời gian có trạng thái = 1 - (1 - q)^n x (1 - f x q). Tỉ lệ gây lấy trung bình giữa đòn chí mạng và đòn thường. Nhịp đánh đã trừ phần Path of Building bỏ qua.
- **DPS** = tổng của (phần thời gian x DPS khi đó) qua mọi tổ hợp bật tắt. Ví dụ Fireball của Shadow: "vừa chí mạng" 61%, Shock 26%, bốn tổ hợp 45%, 29%, 16%, 10% với DPS 198.939, 189.460, 240.229, 228.782, trung bình 205.998.
- **Nhiều trạng thái.** Cùng một sự kiện thì lồng nhau: "vừa chí mạng" (4 giây) nằm trong "chí mạng trong 8 giây qua". Khác sự kiện thì coi như độc lập, nhân các phần thời gian với nhau.
- **Skill phụ.** Skill mở đường (`openers` trong yêu cầu gửi PoB) theo nhịp ở mục "Thời gian bấm skill mở đường" dưới đây. Skill tự chạy (aura, skill kích hoạt, totem) theo nhịp của chính nó. Skill phụ khác (di chuyển, mark) chỉ tính một lần dùng mỗi khi trạng thái nó gây hết hạn, vì người chơi đang đánh bằng skill chính. Ví dụ Gathering Storm gây Shock 9,6% mỗi lần trúng thì chỉ giữ được Shock khoảng 10% thời gian, không phải 57% như khi đánh nó liên tục. Hai skill cùng gây một trạng thái thì lấy bên giữ được lâu hơn.
- **Đếm được** (số Poison vừa gây): giữ số trung bình. Dòng chỉ nhận số nguyên thì chia thời gian giữa hai mức sát nhau.
- **Điều kiện người chơi tự đặt trong Path of Building** giữ nguyên. Cố vấn và "Hợp build?" không dùng cách này, chỉ theo điều kiện đã tích.
- **Lúc dò tìm** support, cây, đồ thì vẫn bật hoặc tắt cho nhanh: trung bình từ một lần trở lên là luôn có, riêng skill mở đường thì phải giữ được từ nửa thời gian (giả định `lab_condition`). Số ghi vào kho và hiện ra luôn đo lại bằng cách trên.

Trước ngày 30/12/2026 số cuối cũng theo mức một lần, nên build nằm sát mức đó nhảy hẳn khi thêm một chút nhịp đánh.

- **Blind và Maim** (4 giây): Path of Building có ô bật nhưng không tính tỉ lệ gây. App đọc tỉ lệ từ chỉ số trên gem và support (`UPTIME.inflicts`), hoặc từ danh sách skill mà chữ trên gem nói rõ là gây (giả định `inflict_text`), rồi tính như Shock. Chỉ nhắc tới Blind thì không tính: Blindside mạnh hơn với kẻ địch bị Blind nhưng chính nó "cannot inflict Blind".
- **"Vừa giết quái"** chỉ có khi chạy map. DPS lên boss, đòn lớn nhất chịu được và EHP không tính các dòng đó, ở mọi lối chơi; số bầy mỗi phút thì có. Phần dò tìm chỉ bật nó khi lối chơi có phần dọn quái. Ví dụ Guts and Glory: "10% increased Damage if you've Killed Recently".

Chưa tính: nhiều phát bắn trúng cùng lúc chỉ tính một lần gây, đòn chí mạng dễ gây Shock hơn nên hai trạng thái đó thật ra hay đi cùng nhau, và Blind, Maim từ đồ hoặc cây. Chưa đo trong game.

### Thời gian bấm skill mở đường

Mỗi lần bấm skill mở đường là một lúc không đánh skill chính. `PACE` trong `runeglass_pob.lua` chọn nhịp dùng (giả định `opener_pace`):

- **Thời gian mỗi lần bấm**: thời gian niệm hoặc ra đòn từ Path of Building. Skill giữ chuột tính cả lúc tụ. Súng nạp đạn thì thời gian nạp chia đều cho mỗi viên. Niệm tức thì, skill tự chạy và build đệ thì không mất thời gian.
- **Nhịp nhanh nhất**: thời gian bấm hoặc thời gian hồi, bên nào lâu hơn.
- **Chọn nhịp**: cứ T giây bấm một lần, mỗi lần mất t giây, thì DPS = (1 - t / T) x (phần có trạng thái x DPS khi có + phần không có x DPS khi không có). Phần có trạng thái tính từ đúng số lần bấm đó, theo công thức ở mục trên. App thử vài mức T và cả việc không bấm, rồi lấy mức cho DPS cao nhất. Bấm kiểu nào cũng lỗ thì coi như không dùng, và app ghi rõ skill đó không nên bấm khi đánh boss.
- **Nhiều skill mở đường**: trừ thời gian của tất cả, thử mọi cách ghép nhịp.
- **Skill gây Engulfed cho đòn Ambush**: mỗi lần Ambush bấm một lần, vì đòn đó tiêu mất Engulfed.
- **Dùng được trong lúc đánh skill khác**: chữ trên Sand Scour, Shroud nói nó ngắt skill đang dùng ("to interrupt them"), nên vẫn trừ thời gian. Disengage và Frozen Locus chỉ nói "can be used while using other skills", không nói ngắt. App cũng trừ thời gian của hai skill này, nhưng đó là giả định (`beside_time`).
- **Skill không dùng được lên boss đứng một mình** (`FUEL_ALONE` trong `cycles.lua`): xem mục "Skill cần xác hoặc quái sắp chết".

Ví dụ tính tay: trạng thái tăng 50% DPS, kéo dài 4 giây, bấm mất 0,4 giây và chắc chắn gây được. Cứ 4 giây bấm một lần: 0,9 x 150 = 135% DPS. Bấm mất 0,8 giây: 0,8 x 150 = 120%. Bấm mất 1,6 giây: 0,6 x 150 = 90%, thua không bấm.

Số bầy mỗi phút cũng trừ phần thời gian bấm. Khi lúc chạy map khác lúc đánh boss (có skill cần giết quái, cần xác hoặc cần quái sắp chết) thì nhịp bấm cho map được chọn riêng. Chưa tính: Mana của skill mở đường, lúc chạy lại gần và lúc chuyển skill; thời gian bấm curse, skill di chuyển, và mark không tạo Charge cho skill chính.

Kho ghi nhịp của từng skill phụ (`Extra.pace`), nên thẻ build nói được "dùng khoảng mỗi mấy giây" hay "đánh boss không nên bấm" cả khi chưa cài Path of Building.

### Số đệ và thời gian chúng còn sống

Path of Building cho DPS của một đệ. `MINION` trong `runeglass_pob.lua` đếm số đệ ở mỗi lần Path of Building tính, dùng chung cho phòng thử build, Cố vấn, "Hợp build?" và trang nhân vật:

- **Đệ giữ Spirit theo từng con** (Skeletal Sniper, Reaver, Frost Mage, Storm Mage, Spectre...): số đệ = Spirit còn lại sau aura và skill khác, chia cho Spirit mỗi con giữ, làm tròn xuống. Giá mỗi con là giá sau support: Sniper gốc 30, gắn support thành 37. Các đệ này không có giới hạn số lượng, chỉ có Spirit.
- **Bầy** (Wolf Pack, Werewolf Pack, Cackling Companions): giữ Spirit một lần cho cả bầy, số con ghi trên gem theo level.
- **Một con** (Infernal Hound, Companion, Djinn): luôn là một.
- **Raging Spirits**: số con có mặt = số con tạo mỗi giây x thời gian tồn tại khi chúng ra đều, không quá giới hạn 10. Chỉ phép Fire tạo ra chúng: phép có vùng thì mỗi 1,5 mét bán kính một con, đạn thì trúng được một con, tối đa 2 con mỗi lần dùng. App coi như bấm liên tục phép tạo nhanh nhất (`spark_cast`), đủ số con tối đa thì thôi bấm; Mana của phép đó cộng vào chi phí mỗi giây của build, và phần thời gian phải bấm trừ vào skill phụ khác (`MINION.pay`). Ember Fusillade dồn 10 Ember rồi chờ 1,3 giây mới bắn cả loạt, cách nhau 0,1 giây, nên là 10 con mỗi 5,3 giây chứ không ra đều (`spark_volley`). Quá giới hạn thì con cũ nhất mất, loạt cũ hết hạn thì có lúc thiếu, nên số trung bình thấp hơn số con mỗi giây nhân thời gian tồn tại: `MINION.present` cộng thời gian sống thật của từng con trong một loạt. Skill giữ chuột, skill mỗi lúc chỉ có một cái, skill không ghi bán kính (Flame Wall), skill phải tiêu trạng thái hay cần xác thì chưa đủ căn cứ (`spark_spells`): chỉ có loại đó thì app tính một con và nói ra. Curse không kể. Phòng thử tự thử từng phép Fire và giữ phép cho build mạnh nhất (`KIT.sparks`). Build không có phép Fire thì số đệ là 0 và DPS là 0.
- **Ravenous Swarm**: gem ghi cứ 0,5 giây sinh một con, tối đa 3, 4, 5, 6, 7 con ở level gem 1, 9, 17, 25, 33 (chỉ số `ravenous_swarm_maximum_swarm_count` và `base_cooldown_modifiable_repeat_interval_ms` trong file gem của PoB). App tính đủ số tối đa và coi chúng ở lại suốt trận (`swarm_stays`), vì gem không ghi chúng tồn tại bao lâu.
- **Đệ tạm thời khác** (Raise Zombie...): chưa có dữ liệu về nhịp tạo, app tính một con và nói ra.

Build người chơi nhập: ô Count của gem trong Path of Building lớn hơn 1 thì app dùng số đó, và thêm đủ Spirit cho một con thì cộng thêm một. Ô đó là 1 hoặc trống thì không biết họ gọi mấy con: app lấp hết Spirit còn lại (`minion_fill`) và ghi rõ đang tính mấy con, vì sao.

**Đệ chết rồi hồi sinh.** Luật của game (`codex/keywords.json`, Reviving): con chết đầu tiên chờ 8 giây, mỗi con chết thêm trong lúc chờ cộng 8 chia cho số con đang chết vào giờ chờ chung, hết giờ thì tất cả hồi sinh. Companion chờ 15 giây. Tốc độ hồi sinh lấy từ `MinionRevivalSpeed` của Path of Building; số đó tính từ mốc 7,5 giây nên app đổi về mốc 8 giây.

Mỗi đệ sống được bao lâu khi đánh boss thì không có nguồn. App giả định trung bình 30 giây (`minion_lives`, thử lại ở 10 và 120 giây), lấy trung bình quanh mức đó (15 tới 45 giây) để số không nhảy bậc. Màn hình hiện DPS khi cả đội còn sống, DPS theo giả định, Life và đòn lớn nhất một đệ chịu được. Djinn và đệ tạm thời thì không tính chết.

| Build trong kho | Số đệ | Cả đội còn sống | Có mặt | DPS app dùng |
| --- | --- | --- | --- | --- |
| Skeletal Sniper (Witch, danh mục) | 342 / 26 = 13 (dư 4 Spirit) | 13 x 14.409 = 187.313 | 82,2% (hồi sinh 5,1 giây) | 153.991 |
| Wolf Pack (Warrior) | bầy 7 con | 7 x 16.761 = 117.324 | 75,0% (hồi sinh 8,8 giây) | 87.981 |
| Raging Spirits (Witch, danh mục) | 10 con, tạo bằng Ember Fusillade: 2,03 con mỗi giây, mỗi con 5 giây | 10 x 14.383 = 143.826 | 100% | 143.826 |

**Skill Command** của đệ không được tính, màn hình kể tên. Path of Building chọn sẵn một skill Command (Ruzhan) thì build app dựng đổi sang đòn đệ tự đánh.

Bầy mỗi phút: cả đội cùng ra đòn, mỗi con một nhóm quái (`minion_spread`), và phần thời gian có mặt lấy như khi đánh boss.

Chưa tính: lợi ích của Life và kháng của đệ (chưa có nguồn cho việc đệ sống lâu hơn bao nhiêu), đệ phải chạy tới mục tiêu, nhiều loại đệ cùng lúc (chỉ đệ của skill chính được lấp Spirit). Chưa đo trong game.

### Skill cần xác hoặc quái sắp chết

Boss đứng một mình thì không có xác, và chỉ dưới ngưỡng Cull ở cuối trận. Các skill sau vì vậy không giữ được trạng thái nào trên boss, và nếu là skill chính thì DPS lên boss là 0 (`FUEL_ALONE`, nguồn: chữ trên gem trong `codex/skills.json`):

- Cần quái dưới ngưỡng Cull: Lightning Warp, Vile Disruption, Power Siphon, Detonate Living.
- Cần xác: Devour của Wyvern, Profane Ritual, Detonate Dead, Volatile Dead, Corpse Cloud, Bitter Dead.

Số bầy mỗi phút vẫn tính như lúc nào cũng đủ điều kiện. Build của người chơi thì giữ số của Path of Building, app nói rõ đó là số khi luôn đủ điều kiện.

### Charge và Infusion skill chính tiêu

18 skill trong kho mạnh hơn khi tiêu Charge hoặc Infusion. Path of Building không biết build tạo được bao nhiêu, nên `FUEL` trong `runeglass_pob.lua` tính (bảng `FUEL_USES` và `FUEL_SOURCES` trong `cycles.lua`, giả định `fuel_cover`):

1. **Tạo.** Mỗi nguồn trong build cho mấy cái, bao lâu một lần:
   - Sniper's Mark: 3 Frenzy Charge khi boss (Unique) bị đánh chí mạng. Phần số lần được Charge = 1 - (1 - tỉ lệ trúng x tỉ lệ chí mạng)^(số đòn trước khi mark hết giờ hoặc bị đặt lại). Mỗi lần nhận không quá số giữ được: mặc định giữ 3 nên "50% chance ... to gain an additional Frenzy Charge" không thêm gì cho mark (`FUEL.more`).
   - Orb of Storms: để lại Remnant khi bắn đủ 6 tia, mỗi 4 giây một tia và mỗi lần niệm phép thêm một tia.
   - Living Bomb: nổ khi đủ sát thương bằng 2 lần ngưỡng Ailment. Không đủ trong thời gian của nó thì không cho gì.
   - Frost Bomb: nổ sau 4 giây, thời gian hồi 6 giây.
   - Siphoning Strike: ăn mất Shock, nên lần sau phải chờ skill chính gây lại.
   - Combat Frenzy: chờ Freeze, Electrocute hoặc Pin (giả định `fuel_buildup`).
   - Cần giết quái, cần xác, cần Parried, Primed hay Rage: đánh boss là 0. Loại giết quái và cần xác chỉ tính vào dọn quái, mỗi bầy một cái (giả định `fuel_kill`).
2. **Tiêu.** Một cái mỗi lần dùng, hoặc hết số đang có, theo chữ trên gem. Support có chỉ số "không mất Charge", node "Skills have ...% chance to not remove Elemental Infusions" thì trừ bớt. Support cấm tiêu thì không tính.
3. **Phần được phủ** = số tạo mỗi giây / số tiêu mỗi giây, tối đa 1 (`FUEL.cover`). Giữ được 3 cái mỗi loại trừ khi có dòng tăng thêm. Charge mất sau 15 giây, Infusion sau 20 giây.
4. **DPS** = (1 - phần thời gian bấm nguồn) x (phần được phủ x DPS khi có + phần còn lại x DPS khi không có). Path of Building đo cả hai số. Nhịp bấm nguồn chọn bằng `PACE`, thử cả nhịp vừa đủ và không bấm.

Skill chính không dùng được lên boss đứng một mình thì DPS lên boss là 0 với mọi vũ khí, nên điểm từng món đồ của build đó tính bằng DPS lúc chạy map. Tổ hợp có Charge tính bằng phần skill khác thì lấy trung bình số quái trúng, không ít hơn lúc không có Charge (`UPTIME.blend`).

"Cannot gain Charges while using this Skill" (Flicker Strike, Eviscerate, Oil Barrage): mark và Combat Frenzy cần đòn của chính skill đó nên không cho gì. Eviscerate không có Frenzy Charge thì không dùng được, nên không có nguồn thì DPS lên boss là 0. Vài skill không được thêm DPS lên một boss: Lightning Spear và Fireball chỉ trúng thêm quái khác, Bonestorm chỉ nổ rộng hơn, Whirlwind Lance chỉ thêm một tầng cho Whirlwind mà phần nổ khi bước vào không nằm trong DPS.

**Barrage** chỉ làm mạnh một đòn mỗi lần bấm, rồi nguội 2 giây cộng 410% thời gian đánh. Path of Building cộng nó cho mọi đòn. Phòng thử build tính đúng phần đòn được làm mạnh. Khi skill chính không được lợi gì từ Frenzy Charge thì Barrage tiêu số Charge đó. Build không nên bấm nó thì DPS đúng bằng khi tháo nó ra.

**Sniper's Mark** cũng vậy (`FUEL.ONCE`): gem nói "Next Critical Hit", đòn đó tiêu mất mark, nên mỗi lần đặt chỉ một đòn chí mạng được thêm (`FUEL.marked`), trong khi Path of Building cộng cho mọi đòn chí mạng.

**Freezing Mark và Voltaic Mark** cho buff 30% sát thương thành Cold hoặc Lightning, nhưng chỉ khi mục tiêu đang bị mark dính Freeze (hoặc Electrocute); lúc đó mark mất và buff kéo dài 10 giây. Path of Building cộng buff suốt trận. Phòng thử build tính phần thời gian thật có (`FUEL.activated`, giả định `mark_buff`):

1. Mỗi Hit tích bao nhiêu phần trăm thanh lấy từ Path of Building, đo lúc buff đang tắt. Tính Hit của skill chính, của skill mở đường theo nhịp được bấm, và của skill tự chạy. Curse và skill di chuyển không bấm đều nên không tính.
2. Bị mark thì mỗi Hit tích nhiều hơn (35% ở gem level 20, 34% ở level 18 mà kho dùng), và thanh đã qua 70% thì Hit kế tiếp là dính luôn.
3. Boss dính thì 4 giây (Freeze) hoặc 5 giây (Electrocute) không tích được. Sau đó thanh khó tích hơn gấp 6 trong 14 hoặc 15 giây kể từ lúc dính, nhiều lần thì cộng dồn. Đây là hằng số game trong Path of Building (`GameConstants.dat`: `FreezeThresholdModifier` 500, `FreezeModifierDuration` 14; Electrocute 500 và 15).
4. Phần thời gian có buff = thời gian buff chia khoảng cách giữa hai lần kích hoạt, tối đa 1. Không dính được lần nào trong một trận 120 giây thì là 0.
5. Nhịp đặt mark chọn bằng `PACE`, trừ 0,5 giây mỗi lần đặt, thử cả lúc thanh gần đầy (`FUEL.due`) và không đặt. Không đáng đặt thì DPS đúng bằng khi tháo mark.

Ví dụ tính tay: mỗi giây 5 Hit, mỗi Hit 2%, luôn bị mark, chưa tính phần tích nhanh hơn. Sau khi dính: 4 giây không tích, 10 giây tích chậm được 16,7%, rồi 27 Hit tới 70% và một Hit để dính. Khoảng cách là 14 + 27 / 5 = 19,4 giây, buff có 10 / 19,4 = 52% thời gian.

**Mana Tempest** cho spell tốn Mana thêm sát thương Lightning (70% ở gem level 16, 78% ở level 20) khi đứng trong bão. Bão hút 1% Mana tối đa mỗi giây, cộng 30% của mọi Mana và Life đã tiêu từ lúc nó bắt đầu, nên đứng càng lâu càng tốn. Path of Building cộng bão suốt trận và không trừ Mana. App tính lại (`FUEL.storm`, giả định `storm_mana`, `storm_linger`, `storm_still`, `storm_state`):

1. Một vòng: bấm 0,6 giây, đánh trong bão, bước ra hết bán kính 26 (tốc độ gốc 37 nhân tốc độ chạy của build), 2 giây phần thêm còn lại, rồi chờ hồi chiêu 1 giây.
2. Mana bão hút trong `t` giây đứng và `r` giây bước ra = 1% Mana tối đa x (t + r) + 30% x (Mana và Life tiêu mỗi giây) x (t x t / 2 + t x r).
3. Trung bình cả vòng, phần đó không được quá Mana hồi (kể cả flask đang đeo) trừ Mana các skill tiêu; lúc bấm bão và bước ra thì không tiêu. Mana hồi và tiêu lấy trung bình theo phần thời gian có từng trạng thái (`FUEL.purse`). Một cơn bão cũng không được làm cạn Mana. Vì thế gọi bão không bao giờ làm build thiếu Mana.
4. Phần thời gian có bão = (t + 2) / (vòng - 0,6 - r). Nhịp gọi chọn bằng `PACE`, trừ thời gian bấm và bước ra, thử từ vòng ngắn nhất tới hết trận, đúng nhịp mà Mana vừa đủ (`FUEL.storm_turns`), và cả không gọi.
5. Mana bão hút trung bình cộng vào Mana tiêu của build (`MANA.cost`), nên phần đủ hay thiếu Mana và nhãn cần flask đọc đúng số đó.
6. Không đáng gọi thì DPS, Mana và số bầy đúng bằng khi tháo gem.
7. Chạy map: mỗi bầy phải gọi lại. Gọi mà không dọn nhanh hơn thì không gọi.
8. Sát thương Lightning của bão làm skill vốn không gây Shock (như Bone Cage) gây được Shock. App đọc trạng thái cả lúc tắt và lúc bật bão (`UPTIME.detect`). Nguồn nào gây khác đi trong bão thì tính riêng phần thời gian có trạng thái lúc đánh trong bão và ngoài bão; vừa bước ra thì trạng thái gây trong bão còn lại cho hết thời gian của nó (`FUEL.storm_held`), và hai lúc đó ghép riêng (`UPTIME.combos`). Skill có Elemental Focus vẫn không gây được Shock.

Không tính: Mana đầy có sẵn lúc vào trận (số thật có thể nhỉnh hơn một chút), dòng "Benefits granted by Mana Tempest also apply to Attacks" của The Thaumic Draw (app chỉ nói ra), và dòng tự gọi bão khi dùng flask Mana mà Path of Building có nhưng từ điển chưa thấy món đồ nào mang. Build người chơi nhập vào giữ số của Path of Building, kèm dòng nói số đó coi như bão luôn có, bão cần thêm bao nhiêu Mana và đứng mãi thì bao lâu cạn (`FUEL.storm_dry`).

Ví dụ tính tay: Mana tối đa 1.000, tiêu 50 mỗi giây, hồi 65 mỗi giây, bước ra 0,5 giây. Đứng 4 giây thì bão hút 10 x 4,5 + 15 x (8 + 2) = 195, và vòng ngắn nhất là 0,6 + 4 + 0,5 + 2 + 1 = 8,1 giây. Vòng đó hồi 65 x 8,1 = 527, skill tiêu 50 x (8,1 - 1,1) = 350, còn 177, chưa đủ 195; đứng 3,7 giây (vòng 7,8 giây, hút 172, còn 172) thì vừa đủ. Bão làm mạnh 5,7 / (7,8 - 1,1) = 85% thời gian đánh.

Lúc chạy map thì mỗi bầy là quái mới: tích lại từ đầu, quái thường không có mức nhân ngưỡng của boss, và phải dính trước khi bầy chết (`FUEL.activated_map`).

Support Elemental Focus cấm gây Ailment hệ nguyên tố, nên build gắn nó không bao giờ Freeze hay Electrocute được.

Lúc dò tìm support, cây, đồ, jewel và rune, phòng thử tắt hẳn Barrage và cả ba mark (`FUEL.hush`), để không chọn thứ hợp với số quá cao của Path of Building. Build vẫn phải đủ thuộc tính cho chúng.

Cố vấn chấm bằng số của Path of Building nên không khuyên thêm Barrage hay ba mark trên. Build của người chơi đang gắn chúng thì app giữ số của Path of Building và ghi là cao hơn thật.

**Mưa tên và bão lửa** (Rain of Arrows, Firestorm): Path of Building tính như lúc nào cũng có một cái. Với Hourglass (nguội 10 giây) thì chỉ có trong phần thời gian nó kéo dài (`UpShare` trong `FUEL.install`, áp cho mọi số của Path of Building trong app).

Ví dụ tính tay: Arc niệm 0,6 giây, Orb of Storms cho 1 Infusion mỗi 4 giây và mất 0,4 giây bấm. Skill chính đánh 90% thời gian, tức 1,5 lần mỗi giây, nên phủ 0,25 / 1,5 = 17%. Infusion làm Arc mạnh gấp đôi: 0,9 x (0,17 x 2 + 0,83) = 105% DPS, vừa đủ đáng bấm.

Chưa tính: node và đồ tự cho Charge, Infusion (Infusion of Power, Conjurer's Cocktail, Defensive Styles...; không build nào trong kho có), Lightning Warp làm nổ Ball Lightning, và Endurance Charge.

### Sát thương cả vòng đánh của skill

PoB chỉ cho DPS của một phần skill. Nhiều skill gồm nhiều phần: chuỗi đòn (Tempest Flurry), đòn trễ (tia sét của Stormcaller Arrow, aftershock của Earthquake), sát thương kéo dài (Essence Drain), vụ nổ phải có skill khác kích (Gas Arrow). Bảng `CYCLES` (`crates/pobengine/lua/cycles.lua`) ghi cách ghép, lấy từ mô tả và dòng chỉ số trong từ điển game. `CYCLE.measure` (`runeglass_pob.lua`) đo từng phần bằng PoB rồi ghép:

- **Chuỗi đòn**: mỗi đòn đóng góp theo thời gian của nó. PoB chỉ tính một nhát cho đòn trúng nhiều nhát, nên nhân số nhát.
- **Cầm hai vũ khí**: vài skill trúng thêm nhát khi cầm hai vũ khí (Shadow Assault, Shadow Extraction), cột `dual`.
- **Grenade nổ lần hai** (Payload 50%, rune, passive; codex/supports.json): PoB 0.28.1 ghi phần thưởng vào chỉ số chung của nhân vật thay vì vào skill, nên mỗi lần app tính lại đòn thì nó nhân thêm một lần. Explosive Grenade có 75% ra gấp 28,7 lần thay vì 1,75. App bỏ phần của lần tính trước (`GRENADE` trong `runeglass_pob.lua`).
- **PoB để sát thương mỗi lần dùng thay cho DPS** (Shade Dash, Perfect Strike): đổi về mỗi giây trước khi ghép.
- **Đi kèm mỗi lần đánh**: cộng theo số lần đánh, không vượt nhịp PoB đã giới hạn cho phần đó.
- **Kéo dài**: cộng một lần, không nhân theo số lần đánh.
- **Ailment** của chuỗi đòn và của phần đi kèm không cộng dồn, chỉ lấy bên mạnh hơn.
- **Cần skill kích nổ**: dành một nhịp đánh cho skill đó.
- **Cần điều kiện** (tiêu charge, Primed for Stun, Parry...): không cộng, chỉ nêu ra cho người chơi.
- **Chỉ trúng quái khác** (tia sét của Lightning Arrow): tính vào dọn quái, không tính vào DPS. Phần nổ trễ từ 2 giây thì ngược lại.

PoB chuyển sang phần gây nhiều sát thương nhất của vòng, vì đó là phần cần tối ưu. Khi thử từng thay đổi, app giữ tỉ lệ giữa các phần và đo lại cả vòng sau các bước lớn. Build ghi sẵn một phần nằm ngoài vòng (danh mục, hoặc người chơi chọn trong PoB) thì giữ nguyên phần đó và app nói rõ. Skill có nhiều phần mà chưa có trong bảng: dùng số của một phần, app báo là chưa rõ cách ghép.

Đây là ước lượng: boss đứng yên, mọi đòn đều trúng, số giây trễ và thời gian khoan của Perforate là số gần đúng. Chưa thử trong game.

### Học từ các build đã dựng

Phần lớn thời gian dựng build là đo những thứ không có tác dụng với skill đang xét, trong khi cây passive bị cắt giờ lúc mới được khoảng nửa mức tăng. Vì vậy bộ dựng xem trong kho build (`poe2_lab.json`) những build giống nhất, theo skill, cách đánh, hệ sát thương, vũ khí và class, rồi đo trước những thứ chúng từng dùng:

- **Support**: ô đầu tiên đo hết. Các ô sau chỉ đo 30 support hay gặp ở build giống nhất và 15 support tốt nhất vừa thấy.
- **Cây passive**: vòng đầu đo mọi node quanh cây. Các vòng sau đo node build tương tự từng lấy và node đã thấy có ích. Hết thứ để đổi thì đo rộng lại một lần, vì lối chơi ít build trong kho (bẫy, phép Physical) cần những node chưa build nào từng lấy.
- **Skill mở đường**: đo những skill từng được giữ lại. Giờ còn dư dồn cho cây.
- Một phần tám thứ lạ vẫn được đo ở mỗi build, để gem và node mới của game có cơ hội vào kho.

Bài học chỉ chọn thứ đáng đo, không cho điểm: mọi lựa chọn vẫn do PoB chấm. Kho được dựng lại thì bài học đổi theo.

Kiểm ngày 26/12/2026 bằng `learn -- <thư mục engine> /tmp/u.jsonl 2 21 12` (example trong `crates/pobengine`): 20 skill, mỗi skill bị giấu hẳn khỏi bài học, dựng từ ba điểm xuất phát, có và không có bài học. 17 skill mạnh hơn, 1 bằng, 2 kém dưới 0,03 điểm. Trung bình DPS tăng 20%, EHP tăng 7%, thời gian bằng 86%. Đây là số của PoB, chưa thử trong game.

Hai cách khác đã thử và bỏ: xuất phát từ cây và support của build giống nhất (skill hơn, skill kém, không rõ lợi), và chỉ nhớ trong một lần dựng (gần như không khác bản cũ).

### Tự dựng lại mỗi tuần

Lịch `Build lab` trên GitHub (`.github/workflows/lab.yml`) chạy rạng sáng Chủ nhật giờ Việt Nam, cũng bấm chạy tay được ở tab Actions:

1. Cài bản Path of Building mới nhất, mỗi class một máy dựng đủ bốn lối chơi, một máy dựng danh mục soạn sẵn.
2. Mỗi lượt có một số riêng (`RUNEGLASS_LAB_SEED`). Số đó xê dịch điểm đo nhanh tối đa 30% khi chọn skill để dựng, và đổi nhóm thứ lạ được đo, nên lượt sau không lặp lại lượt trước.
3. `lab merge` đo lại mọi build, cũ lẫn mới, bằng cùng bản PoB rồi giữ một bản cho mỗi skill theo luật ở mục "So các bản dựng". Ngang nhau thì giữ bản đang có. Build có gem mà game đã bỏ, hoặc không đạt điều kiện vào danh sách (`Entry::barred`: thiếu thuộc tính, quá mỏng, thiếu phần hoàn thiện, uống flask đều vẫn thiếu Mana hoặc Life) thì bị loại trước khi chọn; riêng build cũ thiếu Mana hoặc Life thì ở lại khi chưa đủ 3 build để thay (`keep_unpaid`).
4. Chạy kiểm thử với kho mới. Có build đổi thì mở PR trên nhánh `lab/auto`, ghi rõ build nào đổi và đổi bao nhiêu; không thì thôi.

Người vẫn là bên quyết định gộp. PR chưa gộp thì lượt sau cộng tiếp vào nó, đóng PR là bỏ các build trong đó. Gộp xong thì app đã cài tự tải danh sách mới, và lượt dựng sau học từ danh sách mới. GitHub tự tắt lịch khi kho mã 60 ngày không có thay đổi nào; bật lại ở tab Actions.

### Bốn lối chơi

Build đánh boss mạnh nhất thường không phải build dọn quái nhanh nhất hay khó chết nhất, nên phòng thử dựng riêng cho từng lối chơi (`Play` trong `crates/buildgen/src/lab.rs`):

| Lối chơi | Phần sát thương trong điểm | Sát thương tính bằng | Đồ |
| --- | --- | --- | --- |
| Đánh boss | 60% | DPS lên một mục tiêu | rare tầm trung |
| Dọn quái | 60% | 70% là số bầy dọn được mỗi phút (`AIM.clear`, như Cố vấn), 30% là DPS | rare tầm trung |
| Trâu (phần còn lại là đòn lớn nhất chịu được) | 30% | DPS | rare tầm trung |
| Đồ rẻ | 50% | DPS | tối đa 3 dòng mỗi món, affix ở item level khoảng 45, rune đòi level từ 30 trở xuống, thêm tối đa 1 ổ jewel, không anoint |

- Số bầy mỗi phút là ước lượng, chỉ để so các build với nhau. Phần lớn thời gian là chạy giữa các bầy, nên các build mạnh chỉ hơn nhau vài bầy.
- Nhắm thẳng vào số bầy từ build trắng thì bộ dựng hay dừng sớm ở build yếu. Vì vậy với lối chơi dọn quái, `runeglass_lab_build` dựng sát thương trước rồi mới chỉnh cây, đồ và support.
- App không có giá của từng affix, nên "rẻ" là ít dòng và bậc thấp, không phải số tiền đã đo.
- Danh sách có sẵn: tối đa 10 build đánh boss tự tìm cho mỗi class (class có skill quá yếu so với nhóm đầu thì ít hơn) cùng 72 build của danh mục, và 3 build cho mỗi lối chơi còn lại. Build tìm được khi nhắm đánh boss mà dọn quái nhanh hoặc trâu hơn bản dựng riêng thì cũng được vào danh sách đó. Build trong danh sách dọn quái phải đạt 75% số bầy mỗi phút của skill đứng thứ ba trong class, build trâu phải đạt 60% đòn lớn nhất chịu được của skill đứng thứ ba, và build nào cũng phải có từ 5.000 EHP trước khi thêm jewel và rune.
- Trong `poe2_lab.json`, ba lối chơi sau nằm ở mục `plays`, vì bản app cũ đọc `builds` mà không biết lối chơi.
- Dựng lại một lối chơi: `PLAY=clear` (hoặc `tank`, `cheap`) `SHORT=8 BUILDS=4 SECONDS=8 lab -- <thư mục engine> /tmp/moi.json 4`, rồi `merge` như dưới.

### Danh mục build soạn sẵn

`crates/buildgen/data/poe2_plans.json` có 72 build cho mọi Ascendancy, mỗi build ghi skill chính, vũ khí, tay trái, hệ sát thương cần dồn, độ khó và hướng build. Phòng thử giữ nguyên các lựa chọn đó và tự chọn phần còn lại như bước 4, rồi lưu chung vào `poe2_lab.json` (mục `plan`).

- Skill có nhiều phần (chuông rung, vụ nổ của bẫy, cú dậm của totem) thì `part` chỉ phần dùng để tính DPS. PoB mặc định lấy phần đầu, nên totem và chuông từng ra 0. Không ghi `part` mà phần đầu không có sát thương thì phòng thử lấy phần mạnh nhất.
- `note` ghi điều chưa tính được của build đó, app hiện ngay trên thẻ.
- Xem DPS từng phần để chọn gem: `lab -- <thư mục engine> parts crates/buildgen/data/poe2_plans.json`.
- Chỉ đo lại số của kho sau khi cách tính đổi, giữ nguyên build và danh sách: `lab -- <thư mục engine> numbers crates/buildgen/data/poe2_lab.json`.
- Tính lại: `lab -- <thư mục engine> plans crates/buildgen/data/poe2_lab.json`, thêm `ONLY=<id,...>` để tính vài build.

Chạy lại: `cargo run --release -p runeglass-pobengine --example lab -- <thư mục engine> /tmp/moi.json 4`, rồi `lab -- <thư mục engine> merge crates/buildgen/data/poe2_lab.json /tmp/moi.json` để mỗi skill giữ bản mạnh hơn (mỗi lượt tìm chọn khác nhau, lượt sau không chắc hơn lượt trước). Kiểm bằng `lab -- <thư mục engine> check <file>`.

Giới hạn:

- EHP của PoB đếm theo số đòn nguyên nên nhảy bậc, có khi thêm máu lại làm EHP giảm. Vì vậy điểm phòng thủ (`defence_score`) lấy 75% từ đòn lớn nhất chịu được (5 hệ, chaos nửa trọng số) cùng tỉ lệ né và chặn, 25% từ EHP. Cố vấn và "Hợp build?" chỉ dùng điểm này để dò và xếp thứ tự. Điểm này không hiện ra; đòn lớn nhất và EHP hiện trên app là số của PoB.
- DPS là của cả vòng đánh của skill chính, nên có thể khác số trong PoB. Sát thương riêng của skill phụ không được cộng vào.
- Chưa tính giá: 5 affix đúng ý trên mọi món là mục tiêu để tìm dần, không phải đồ mua ngay.
- Kỹ năng có "+X% attack time" riêng (Oil Barrage: +350%) bị PoB bỏ qua (0.28.1 vẫn vậy), nên phòng thử, Cố vấn và "Hợp build?" chia DPS cho 1 + X/100. Dán mã sang PoB sẽ thấy số cao hơn đúng tỉ lệ đó.
- Skill có Impale bị đánh giá thấp vì cả PoB lẫn điểm của app chưa tính Impale. Ambush, Darkness và một Shade lặp lại đòn thì app đã tính thêm; phần còn thiếu ở cuối mục Đòn Ambush.
- Chỉ có mốc level 90. Đường đi leveling được suy từ thứ tự cộng điểm, chưa đo riêng từng chặng.
- DPS gấp hơn 3 lần nhóm đầu của class bị gắn dấu ngờ (`doubtful`), không bị loại.
- Phần đủ Mana chỉ tính ở một chỗ, `MANA` trong `runeglass_pob.lua`, và luôn có hai mức: không uống flask = (tự hồi + leech và Mana nhận khi đánh trúng) / tốn; uống flask đều = cộng thêm Mana mỗi giây từ flask đang đeo (xem "Mana và Life từ flask" ngay dưới). Cả hai tối đa 1. DPS lên boss nhân với mức uống đều, ở phòng thử, Cố vấn và "Hợp build?"; bầy mỗi phút thì không nhân, cả ở số hiện ra lẫn ở điểm. Cố vấn không nhận thay đổi làm một trong hai mức đang đủ thành thiếu. "Chỗ yếu" báo khi mức không uống flask chưa đủ, và ghi cả hai mức, kèm trận dài bao nhiêu và uống mấy lần.
- **Mana và Life từ flask** (`DRINK` trong `runeglass_pob.lua`). Mỗi giây = lượng hồi mỗi lần uống x số lần uống / độ dài trận.
  - Lượng hồi, thời gian hồi, charge tối đa, charge tốn mỗi lần, charge tự sinh lấy từ flask, thắt lưng và passive của build, theo đúng cách Path of Building ghi ở ô thông tin của flask. "Increased Recovery rate" chỉ làm hồi nhanh hơn, không hồi nhiều hơn.
  - Trận dài 120 giây, chung cho Mana, Life và quy tắc chọn flask, charm (giả định `fight_length`). Số lần uống bị chặn bởi hai thứ: charge (vào trận với flask đầy, cộng charge tự sinh, không tính charge từ giết quái) và mỗi thời gian hồi chỉ uống một lần.
  - Không đeo flask loại nào thì loại đó bằng 0. Đeo hai flask cùng loại thì cộng lại. Dòng làm flask không hồi được (Killjoy, Reverie, "cannot Recover Life other than from Leech") thì cũng bằng 0.
  - Skill đang đánh tự tiêu charge của flask thì đánh liên tục là hết charge để uống, nên loại đó bằng 0: support Ambrosia, support Bleeding tiêu charge flask Life, Grenade với Trarthan Ingenuity, đòn cung với The Lethal Draw. Phần mạnh thêm nhờ charge đó thì chỉ tính cho số lần dùng còn đủ charge (dòng dưới).
  - **Phần mạnh thêm của skill tiêu charge** (`DRINK.install`). Path of Building coi như charge không bao giờ hết. App lấy (charge lúc vào trận + charge tự hồi trong 120 giây) chia cho charge mỗi lần tiêu, làm tròn xuống, ra số lần dùng có thưởng, rồi lấy trung bình của số có thưởng và không thưởng theo phần số lần đó. Ví dụ flask 75 charge, Ambrosia II tiêu 26 mỗi lần, đánh 1,72 giây một lần: 2 lần trong 69,7 lần, tức 2,9%. Áp cho Ambrosia và Concoct. Grenade với Trarthan Ingenuity thì hết charge là không ném được, nên cả DPS nhân với phần đó. Dòng cho cung của The Lethal Draw thì Path of Building không cộng sát thương nào, nên không có gì để bớt.
  - Mẫu: Ultimate Mana Flask hồi 517,7 mỗi lần, uống được 7 lần thì trận 120 giây được 30,2 Mana mỗi giây, trận 45 giây được 80,5, trận 180 giây được 20,1.
  - Chưa tính: Mana và Life có sẵn lúc vào trận (thật ra đánh được lâu hơn), phần hồi thừa khi một lần uống nhiều hơn chỗ trống (thật ra được ít hơn), phần flask Life phải để dành cứu mạng. Chưa đối chiếu trong game.
  - Build app dựng mà chưa chọn đồ phụ thì đeo sẵn flask Life và Mana tốt nhất của level đó theo quy tắc `FLASK`.
- **Life mất khi đánh** (`LIFE` trong `runeglass_pob.lua`). Blood Magic, Lifetap, Price of Freedom, Tukohama's Brew đổi chi phí Mana sang Life. App lấy Life tốn mỗi giây của Path of Building (`LifePerSecondCost`, và phần trăm Life tối đa nếu có) so với Life hồi khi đang đánh (`LifeRegenRecovery` + `LifeLeechGainRate`), cũng ở hai mức: không uống flask, và uống flask Life đều, tính từ flask Life đang đeo như trên. DPS lên boss nhân với phần thời gian trả nổi cả Mana lẫn Life. Mức nào đang trả nổi mà thành không trả nổi thì phạm điều kiện cứng, chỉ được nằm ở Đánh đổi. Chưa tính: Life từ Remnant, Recoup, Life tự mất vì nguồn khác skill (Infernalist tự cháy), và phần Life mất làm đòn lớn nhất chịu được thấp hơn lúc Life đầy.
- Phòng thử build đôi khi chọn một phần skill mà riêng nó Path of Building không tính chi phí (Shade Dash của Shadow Assault). Khi đó build trong kho ghi như thể không tốn Mana lẫn Life. Cố vấn và "Hợp build?" đo đòn chính nên không bị. Chưa sửa.
- Dòng "if Empowered" (Unerring Power, Rakiata's Flow, Aftershock của Empowered Slam) khi Empowered chỉ đến theo nhịp: Ancestral Call I, II, Fist of War I, II, III, và node Ancestral Empowerment. Path of Building cộng đủ cho mọi đòn; app (`EMPOWER` trong `runeglass_pob.lua`) tính một lần có, một lần không có các dòng đó rồi lấy trung bình theo tỉ lệ đòn Empowered (thời gian một đòn chia số giây giữa hai lần Boost, tối đa 1, do Path of Building tính). Vì sửa ngay trong phép tính nên mọi nơi chọn support đều theo: thay, thêm, Đánh đổi, dựng build. Mọi đòn đều Empowered (The Empty Roar, Crescendo III ở Final Strike, hoặc người chơi tự tích trong Path of Building) thì giữ số của Path of Building. Không có tỉ lệ thì không cộng. App ghi rõ tỉ lệ đó dưới bảng số.
- Ancestral Aid và Ahuana's Aid làm mọi đòn của skill được Boost, nhưng Path of Building 0.28.1 chưa đọc dòng này của hai viên, nên dòng "if Empowered" đi cùng chúng không được cộng gì. App chưa bù.
- Phạt thiếu thuộc tính trong điểm (với build của người chơi chỉ để dò và xếp thứ tự, thiếu thêm thuộc tính là điều kiện cứng), cũng dùng chung cả ba nơi: khi đồ chưa chọn thì phòng thử bỏ qua 30 điểm đầu, mỗi điểm thiếu thêm trừ 0,004; khi đang chọn đồ thì không bỏ qua điểm nào, mỗi điểm trừ 0,02. Với build của người chơi, app không bỏ qua điểm nào; Cố vấn trừ 0,004 ở các bước trước bước trang bị, còn bước trang bị và "Hợp build?" trừ 0,02. Các mức này do app đặt.
- Phạt thiếu kháng nguyên tố trong điểm (với build của người chơi chỉ để dò và xếp thứ tự), cũng dùng chung cả ba nơi: mỗi điểm Fire, Cold, Lightning dưới 75% trừ 0,01, tính riêng từng hệ, không tính Chaos (`resistPenalty`). Riêng Cố vấn ở các bước trước bước trang bị chỉ trừ 0,002, vì đồ bù kháng rẻ hơn. Các mức này do app đặt.
- Trước bước trang bị, Cố vấn có xét rune cho ổ rune đang trống; bước đó dùng mức trừ đủ (0,02 cho thuộc tính, 0,01 cho kháng) vì rune là đồ.
- Mức thiếu thuộc tính tối đa khi thêm skill phụ hay aura: phòng thử 60 (ước lượng đồ bù được), build của người chơi thì không được thiếu hơn mức đang thiếu.

## Cố vấn cho build đang chơi

`runeglass_advise` (gọi từ `pobengine::advise`) xem build người chơi đã nhập. Thay đổi nào được khuyên thì theo một luật duy nhất, `JUDGE` trong `runeglass_pob.lua`, "Hợp build?" cũng dùng luật đó:

- **Được khuyên** khi ít nhất một trong ba kết quả (DPS lên boss, đòn lớn nhất chịu được, bầy mỗi phút) tăng rõ, không kết quả nào giảm quá 1%, và không phạm điều kiện cứng. Đòn chịu được xét riêng từng hệ, cả năm hệ, vì kháng của một hệ tụt thì hệ thấp nhất có khi không đổi.
- **Đánh đổi** khi có mặt tăng rõ nhưng mặt khác giảm quá mức, hoặc phạm điều kiện cứng. App nêu đủ số trước và sau, không trừ điểm ngầm, người chơi tự chọn.
- **Tăng rõ** là từ bao nhiêu (log, 0,01 là khoảng 1%): level, chất lượng gem 0,5%; đổi support hoặc node 1%; thêm support, aura, skill phụ, rune, anoint, dòng craft 2%; jewel 4%; món đồ 8%. Các mức này gấp khoảng hai lần ngưỡng của điểm gộp trước đây, vì ở mục tiêu Cân bằng một mặt tăng 8% chỉ làm điểm gộp tăng khoảng 4%.
- **Điều kiện cứng** (`JUDGE.broken`): kháng Fire, Cold, Lightning tụt xuống dưới mức cũ (phần thừa trên 75% không tính), thiếu thêm thuộc tính, dùng quá Spirit, đang đủ Mana thành thiếu, đang trả nổi Life khi đánh thành không trả nổi, lệch hướng build, mất ô charm đang dùng, mất chỗ Spirit trống đủ cho một aura, thu nhỏ vùng đánh (trừ khi chỉ đánh boss).
- **Lợi chỉ khi Mana còn đầy**: build đánh liên tục mà thiếu Mana kể cả khi uống flask đều thì app chấm thêm một lần với Mana đã cạn lúc ăn đòn (`JUDGE.dried`). Thay đổi chỉ đạt luật nhờ Mana đỡ đòn thì thành đánh đổi, kèm lý do. Số chính vẫn như Path of Building, bên cạnh có đòn lớn nhất khi Mana cạn.
- **Điểm passive còn dư** không cộng thì phí, nên có ích ở bất kỳ mặt nào là cộng, kể cả đòn của hệ khác hệ thấp nhất, né, chặn, EHP (`JUDGE.useful`), miễn không mặt nào giảm quá mức cho phép và không phạm điều kiện cứng.
- **Né và chặn** không nằm trong ba kết quả, nhưng phần sát thương lọt qua tăng quá 5% thì cũng là mất.
- Trước bước trang bị, đòn chịu được chỉ tính là tăng khi hệ thấp nhất tăng, vì đồ và rune bù kháng rẻ hơn gem và passive.
- Mỗi lần nhận một thay đổi, app giữ mức cao nhất từng mặt đã đạt làm mốc, nên cả chuỗi lời khuyên không bào mòn dần mặt nào.
- Nhãn của từng dòng trên món đồ ("Hợp build?"): bỏ dòng đó mà phạm điều kiện cứng thì là **Cần**, còn lại so theo kết quả mất nhiều nhất.
- Mục tiêu (Cân bằng, Sát thương, Phòng thủ) và điểm gộp `objective` chỉ dùng để dò (ghép dòng cho món đồ, chọn rune) và xếp thứ tự các thay đổi đã đạt luật. Vì mỗi thay đổi đo trên build đã có các thay đổi trước nó, thứ tự khác thì danh sách cuối cũng khác. Flask và charm Path of Building không đo được thì theo quy tắc `FLASK`, và app ghi rõ như vậy.

Các mức trên do app chọn, lý do nằm trong sổ giả định (`clear_gain`, `allowed_fall`, `allowed_leak`, `steer_fall`). Phòng thử build vẫn chọn theo điểm gộp.

**Vì sao khuyên và tin tới đâu** (`TRUST` trong `runeglass_pob.lua`, mức tin ở `Reason::settle` trong `reason.rs`). Câu nào cũng có một mức tin, và chỗ bấm mở ghi dòng nào tạo ra thay đổi, dòng nào chưa được tính, giả định nào đã thử mà câu vẫn đúng. Phần này chỉ ghi chú, không thêm, bớt hay xếp lại câu khuyên.

- **Theo số đo của Path of Building**: câu vẫn đạt luật ở mọi mức đã thử.
- **Dựa vào giả định**, kèm tên: có mức làm câu không còn đạt luật, hoặc ở mức đó app chọn support khác. App ghi mức nào và support nào. Cũng xếp vào đây khi câu dựa vào một giả định không có khoảng để thử: chỉ có số bầy mỗi phút tăng (số quái trúng mỗi đòn là ước lượng), Mana còn đầy lúc ăn đòn, nhịp của Inexorable Critical, Shade với support thêm điều kiện dùng, support chưa rõ Category.
- **Không đủ căn cứ**: Path of Building không đo được nên app chọn theo quy tắc (flask, charm, skill di chuyển); bước nằm trong build đang theo mà số đo không đạt luật; hoặc thứ bị thay có dòng không được tính, nên không biết mất bao nhiêu; hoặc thứ mới có mặt trái hay giới hạn khi dùng mà số đo chưa tính (Hit and Run phải chạy 10 mét mới dùng lại được), nên thực tế có thể kém hơn; hoặc có dòng chưa ai đọc được. Dòng chưa tính mà có lợi thì chỉ nêu ra, vì số đo không cộng công cho nó. Dòng nào là mặt trái do `codex::drawback` xếp, theo `downside` trong `purposes.json`.

| Giả định | App dùng | Thử từ | tới | Căn cứ của khoảng |
| --- | --- | --- | --- | --- |
| Uống flask Mana | uống đều | không uống | uống đều | hai mức app luôn hiện |
| Uống flask Life | uống đều | không uống | uống đều | như trên, chỉ thử khi skill tốn Life |
| Độ dài trận (giây) | 120 | 45 | 180 | trận ngắn và trận dài, app chọn; chưa có số đo. Chỉ thử khi flask đang đeo hồi được Mana hoặc Life |
| Số Shade lặp lại đòn Ambush | 1 | 0 | 3 | giới hạn gốc của game |
| Darkness khi đánh Ambush | đầy | phần chắc chắn | đầy | xem mục Ambush |
| Purple Flame | 10 hoặc số tự nhập | 0 | 10 | tối đa của Path of Building |
| Chạy giữa hai bầy | 2 giây | 1 | 4 | một nửa và gấp đôi; chưa có số đo |
| Kháng của boss | 11% | 0 | 30 | trung bình ba hệ thấp nhất và cao nhất trong `bosses.json` |

- **Mana lúc ăn đòn** (`MANA.install`, giả định `mana_full`). Path of Building tính "Damage taken from Mana before Life" bằng toàn bộ Mana chưa giữ chỗ, như thể Mana luôn đầy. Số đang hiện giữ như vậy. Khi thử không uống flask Mana hoặc thử độ dài trận khác mà ở mức đó đánh liên tục không đủ Mana, app coi Mana đã cạn lúc ăn đòn và để Path of Building tính lại phần phòng thủ với 0 Mana. Khi thử không uống, flask Mana bị bỏ hẳn, nên dòng như "if you've used a Mana Flask in the past 8 seconds" không có tác dụng. App ghi đòn lớn nhất chịu được khi Mana đầy và khi Mana cạn.
- **Độ dài trận** (`fight_length`). Câu nào đúng ở 120 giây mà hết đúng ở 45 giây thì app ghi chỉ đúng khi trận dài, hết đúng ở 180 giây thì ghi chỉ đúng khi trận ngắn, kèm số giây.
- **Flask Life** (`life_flask`). Khi thử không uống, app bỏ flask Life đang đeo và bỏ các ô "đang dùng", "vừa dùng trong 8 giây" mà người chơi tích, nên câu nào cần nó thì ghi là đổi khi không uống.
- **Ô đang tích** (`ticked_state`). Dòng cần quái đang Ignited, Chilled, Shocked... mà trạng thái đó chỉ có vì người chơi tích trong Path of Building, còn build không chắc tự gây được, thì câu khuyên ghi là dựa vào ô đang tích.
- Mỗi giả định thử riêng, các giả định khác giữ mức app chọn. Giả định không có trong build (không có Ambush, đã chọn boss có số riêng, đã tự nhập đủ kháng) thì không thử.
- Thay đổi áp dụng lần lượt, nên mỗi mức thử giữ mốc riêng của nó. Một câu không đạt ở mức nào thì mốc của mức đó đặt lại ngay sau câu ấy, để câu sau không bị trách lây.
- Với support, app chọn lại từ đầu trong mọi viên ở từng mức, theo đúng cách nó chọn ở mức chính. Passive, đồ, rune, anoint chỉ kiểm câu khuyên còn đạt luật không, không tìm lại xem có cái nào tốt hơn. Đánh đổi thì kiểm mặt được lợi còn tăng đủ để nêu không.
- App chỉ thử hai đầu, không tìm ngưỡng ở giữa.
- Hướng build tự nhận được giữ nguyên khi thử. Tự nhập số khác vào Path of Building thì hướng tự nhận có thể đổi theo, nên kết luận có thể khác.

Các bước:

Bước nào cũng chạy tới khi đã thử hết, không chia theo giây, nên máy nhanh hay chậm, bận hay rảnh đều ra cùng lời khuyên. Bước 2 đến 4 có chung một mức trần 120 giây (`LIMIT` trong `runeglass_pob.lua`) để app không treo; chạm trần thì màn hình ghi bước nào chưa tìm hết. Phòng thử build vẫn có giới hạn giờ riêng.

1. Gem chính: level cao nhất dùng được với thuộc tính đang có, rồi chất lượng.
2. Support: đổi cái yếu, làm lại tới khi một lượt qua mọi ô không đổi gì, rồi thêm vào ô trống. Support hợp với skill mà PoB thấy không có tác dụng thì giữ nguyên và báo cho người chơi.
3. Passive: cộng điểm chắc chắn còn dư tới khi không đường nào (dài tối đa 3 điểm) còn có ích, rồi đổi tới khi không đường nào quanh cây (dài tối đa 3 điểm) đạt luật, mỗi lần đo lại sau khi đổi thật. Khi theo guide thì mỗi lần xem nêu tối đa 8 đoạn, và ghi số điểm còn lại. Không đề nghị bỏ node về tốc độ chạy, Impale và độ bền của đệ, vì PoB không đo được.
4. Aura và skill phụ còn thiếu (curse, mark, buff, di chuyển).
5. Trang bị: thay dần từ ô có ích nhất bằng đồ rare tầm trung, đo lại sau mỗi món. Món tốt nhất theo điểm gộp mà không đạt luật thì app dò lại, lần này tránh những dòng làm một mặt giảm quá mức; vẫn không có thì món đầu nằm ở mục Đánh đổi. Unique chỉ ghi chú.
6. Jewel, sau khi đã thay đồ: mỗi ổ jewel đã cộng trên cây được dựng một jewel rare (Ruby, Emerald, Sapphire, tối đa 2 prefix và 2 suffix), ổ trống trước. Jewel unique và Time-Lost giữ nguyên vì ăn theo node quanh ổ. Một kết quả tăng từ 4% trở lên mới đề nghị (đồ mặc là 8%). "Hợp build?" dùng cùng mức này khi Ctrl+D vào jewel.
7. Unique đáng thử (tối đa 5, mỗi ô một món): đo mọi unique đủ level PoB biết, lấy giá trị giữa của mỗi dòng, trên build đã thay đồ rare và jewel, trước khi gắn rune. Chỉ nêu món đạt luật (một kết quả tăng từ 8%), vũ khí và tay trái phải đúng loại đang cầm. Dòng PoB không hiểu được ghi ra. Không tự thay, không tính vào kết quả. Chưa xét jewel, flask và charm unique.
8. Rune (gồm soul core, idol) cho đồ sẽ mặc: thử từng rune đủ level cho từng ô, tính cả rune đang gắn, rồi nêu tối đa 3 rune khác để chọn theo giá. Luật đã theo: gắn đè thì rune cũ mất; rune "Limited to" đếm trên cả build, vài nhóm chung một giới hạn; đồ corrupt không mở thêm ô và chỉ nhận rune cho phép; rune gắn chết (socket-bound, như Legacy từ Aldur's Legacy) không đề nghị và không thay. Rune đang gắn mà PoB không hiểu thì giữ nguyên và báo.

Số ô rune tính theo mức Artificer's Orb mở được: vũ khí hai tay và áo giáp 2, món khác 1 (`socketLimit` của PoB trừ 2, vì PoB tính cả ô thêm khi corrupt và món đặc biệt). Giá rune lấy từ bảng tỷ giá app đã tải cho currency, không gọi trade API.

PoB đếm số đòn chịu được sai khi có Runic Ward (25 Ward làm EHP gấp đôi), nên khi chấm build có Ward chỉ tin EHP tới 1,2 lần mức chịu đòn lớn nhất. Số EHP hiện trên app vẫn là số của PoB.

Flask và charm chấm bằng quy tắc (`FLASK` trong `runeglass_pob.lua`), vì PoB chỉ cho biết lượng hồi, số charge và build đang miễn nhiễm gì, không cho biết chúng giúp sống lâu hơn bao nhiêu:

- Flask: 45% lượng hồi trong giây đầu, 30% tổng lượng hồi, 25% số lần uống trong một trận (đều lấy log; phần hồi quá đầy không tính). Số lần uống có hai số, cùng cách đếm với "Mana và Life từ flask" (`DRINK`): trận boss 120 giây không có charge từ giết quái, và 120 giây chạy map có charge từ giết quái. Điểm pha hai số theo phần dọn quái của hướng build (chỉ đánh boss 0, cả hai 0,3, dọn quái 0,7), nên flask và charm có "increased Charges gained" chỉ được cộng ở phần chạy map. Mỗi bầy cho 5 charge: 10 quái Normal, mỗi con nửa charge (giả định `kill_charges`, ước lượng thấp). Màn hình ghi cả hai số. Charm cũng vậy. Trước đây phần này tính riêng trận 20 giây và 30 charge từ giết quái, nên nay flask nhiều charge được coi trọng hơn. Build không có máu (Chaos Inoculation) thì flask máu không có giá trị. Dòng có mặt trái (rút mana hoặc máu) không tự đề nghị.
- Charm: mỗi loại có một mức cần, đóng băng 1, choáng 0,9, chảy máu 0,65, làm chậm 0,6, đốt và sốc 0,5, độc 0,45, nguyền rủa 0,3, và giảm theo phần trăm build đã tránh được. Charm kháng tính theo kháng còn thiếu, tối đa 0,55 (chaos 0,4), vì đồ bù kháng rẻ hơn. Hai charm cùng loại chỉ tính một. Thứ tự này là đánh giá của app, không phải số đo.
- Miễn nhiễm được đọc khi mọi charm và flask trong PoB đã tắt, để charm đang bật không làm build trông như đã miễn nhiễm.
- Số ô charm lấy từ PoB (đai, passive), hoặc từ charm đang mang nếu nhiều hơn, vì ô từ quest có thể không có trong build đã nhập.
- Flask và charm unique không tự thay: hiệu ứng riêng của chúng chưa được tính.
- Chấm trên build đang có, trước khi giả định đồ mới, nên cùng kết quả với "Hợp build?". Mức tăng không cùng thang với trang bị nên không vào thứ tự nên mua.

Anoint (`INSTIL` trong `runeglass_pob.lua`), đo trên build sau các bước gem và passive:

- Thử mọi notable có công thức emotion trong dữ liệu của PoB lên dây chuyền đang đeo, trừ notable đã cộng trên cây (gắn trùng không có tác dụng) và notable build đang theo sẽ cộng. Nêu tối đa 4 cái đạt luật (một kết quả tăng từ 2%), kèm emotion cần và giá trong bảng tỷ giá.
- Kháng còn thiếu được tính nhẹ như ở bước gem và passive: đồ và rune bù kháng rẻ hơn.
- Dây chuyền hết chỗ thì thay notable ít ích nhất. Vài unique cho gắn 2 đến 4 notable. Đồ corrupt, mirror, sanctified thì không gắn được.
- So dây chuyền mới (Cố vấn và "Hợp build?") thì tính như đã gắn lại notable của dây đang đeo, vì nếu không dây mới luôn bị thiệt. App ghi rõ điều đó ở "Hợp build?".

Quái thường (`PACK`): PoB luôn đánh boss, nên dòng như "50% increased Damage with Hits against Rare and Unique Enemies" làm DPS cao lên. Khi build có dòng như vậy, app đo thêm một lần không có nó, và chỉ phần đó được tính vào tốc độ dọn quái. DPS hiện trên app vẫn là số của PoB.

Spirit còn trống:

- Đủ cho một aura (30) mà không aura nào PoB đo thấy có ích thì app nêu các skill vừa Spirit, đủ thuộc tính, dùng được với vũ khí đang cầm, đúng hệ, và không cần cơ chế build chưa có (`CHECK.NEEDS`). Không xếp hạng, vì không có số đo.
- Thay đổi làm mất chỗ Spirit trống đủ cho một aura không được khuyên (điều kiện cứng). Trước đó cố vấn từng bỏ một node Spirit để lấy chút mana, làm 40 Spirit trống còn 29 và không gắn được aura nào nữa.

Build ở tab Tạo build (`KIT` trong `runeglass_pob.lua`): khi gem, đồ rare và cây đã xong thì thêm lần lượt:

1. Jewel: tối đa 3 ổ, mỗi ổ cách cây không quá 5 điểm. Điểm lấy từ các node lá ít ích nhất. Mỗi vòng thử 3 ổ gần nhất, giữ ổ tốt nhất nếu điểm tăng đủ (`SOCKET.JEWEL_GAIN`).
2. Rune, anoint, flask và charm: cùng cách chấm với Cố vấn (`SOCKET.runes`, `INSTIL.advise`, `FLASK.advise`).

DPS, đòn lớn nhất và EHP app hiện là khi đã có đủ các phần này (`kit` trong `poe2_lab.json`). Các số ngoài `kit` là khi chưa có, vì app 1.5.0 trở về trước đọc cùng file mà không biết phần này.

- DPS ở tab Tạo build là khi đánh boss, nên dòng chỉ có tác dụng với quái Rare và Unique vẫn được chọn cho jewel.

Chưa có: Cố vấn chưa gợi ý cộng thêm ổ jewel nào trên cây đang chơi.

### Ba kết quả của build

Cố vấn và "Hợp build?" hiện ba số, trước và sau từng thay đổi, đều lấy từ `RESULT` trong `runeglass_pob.lua`:

- **DPS lên boss**: DPS của Path of Building lên boss đang chọn, tính cả vòng đánh và đòn Ambush theo nhịp, nhân phần thời gian trả nổi cả Mana lẫn Life khi uống flask đều (`LIFE.sustain`, tính từ flask đang đeo cho trận 120 giây). Bảng đầu ghi thêm mức khi không uống flask. Không cộng Eclipse. Build minion: DPS là của cả đội, theo số đệ và phần thời gian chúng còn sống (xem "Số đệ và thời gian chúng còn sống").
- **Đòn lớn nhất**: số `MaximumHitTaken` của Path of Building cho từng hệ, nêu hệ thấp nhất. Đây là đòn mạnh nhất còn sống được nếu bị trúng.
- **Bầy mỗi phút**: ước lượng của app (`AIM.clear`, xem Hướng build). Không trừ lúc thiếu Mana, vì chạy giữa hai bầy vẫn hồi Mana; điểm để xếp thứ tự và phòng thử build cũng tính như vậy. Máu quái lấy theo level nhân vật, tối đa level 82.
- **Né, chặn và EHP** để riêng bên cạnh, tính cho loại đòn đang chọn trong Path of Building. Deflect chỉ có trong EHP.

Các số này không nhân trọng số nào, nên đổi mục tiêu hay hướng build không làm số đổi. Luật nhận thay đổi (`JUDGE`) xét đúng ba số này. Dưới ba số, app ghi thêm đòn của hệ nào đổi khác với hệ thấp nhất.

### Đánh đổi và chìa khoá của build

DPS của skill chính không nói hết giá trị một build, nên các bước tự áp dụng và phần tự chọn tách riêng:

- **Tự áp dụng**: chỉ thay đổi đạt luật `JUDGE`, nên cũng không nhận thay đổi làm số quái trúng mỗi đòn giảm quá 5% hoặc vùng ảnh hưởng nhỏ đi quá 10%, trừ khi chọn chỉ đánh boss. Ví dụ: Close Combat II không còn bị đổi lấy Concentrated Area (thêm 30% sát thương, mất 50% vùng).
- **Vùng ảnh hưởng**: nhiều đòn cận chiến PoB không cho bán kính, chỉ cho mức tăng giảm. Khi đó lấy tầm vũ khí làm bán kính gốc (ước lượng).
- **Khoảng cách**: PoB mặc định quái cách 2 m, nên support mạnh khi đứng gần bị đo thiếu. Với cận chiến, support mới phải hơn cả khi quái cách 1 m. Người chơi đã ghi khoảng cách trong PoB thì theo số đó.
- **Đánh đổi** (`TRADE` trong `runeglass_pob.lua`): thử support, keystone và notable cách tối đa 8 điểm (đổi bằng các node ít ích nhất), unique và jewel unique. Nêu thứ làm một trong ba mặt (sát thương, dọn quái, chịu đòn) tăng từ 8% (unique cho ô đồ: 15%) mà không mặt nào mất quá 30%. Ba mặt này đúng là ba kết quả ở trên (`TRADE.axes`). Notable anoint tốt nhất mà không đạt luật cũng theo hai mức đó. Món rare thì khác: luật xếp là đánh đổi (có mặt tăng từ 8%, jewel 4%) là luôn nêu, dù mặt khác mất bao nhiêu, để ô đó không ghi "Chưa cần thay" trong khi có món tăng rõ một mặt. Mỗi món đồ ghi thêm số của build đang mang, vì số trước và sau của nó đo khi đã theo các lời khuyên khác. App chỉ nêu, không tự áp dụng.
- **Build đang dựa vào**: bỏ từng support, skill phụ, node lớn, unique, jewel; mặt nào mất từ 15% thì đó là chìa khoá.
- **Cùng công dụng mới tự đổi** (`ROLE`): nghĩa của từng support lấy từ [từ điển game](GAME_CODEX.md). Tự thay chỉ khi support mới làm mọi việc của support cũ và không mất thêm mặt nào PoB không trừ. Sát thương, chí mạng, cấp gem, phá phòng thủ, đánh trúng coi là một việc; phạm vi, số đạn, tốc độ, khống chế, ailment, thời lượng, hồi phục là các việc riêng. Khác việc thì sang mục Đánh đổi, ghi rõ được và mất công dụng nào.
- **Cặp unique và keystone**: đo cùng lúc, chỉ nêu khi đi cùng hơn hẳn tổng hai thứ đi riêng. Trên các build mẫu chưa ra cặp nào.
- **Support của skill phụ**: tối đa 6 skill có sát thương riêng, chấm bằng sát thương của chính skill đó, chỉ so support cùng công dụng.
- Chưa có: thử ba thứ trở lên cùng lúc, jewel đổi node quanh ổ mà PoB không tính khi so nhanh.

### Thứ Path of Building không đo được trong build đang chơi

PoB không tính Ambush, Darkness, Shade và Impale, nên điểm 0 của chúng không có nghĩa là vô ích. Ambush, Darkness và Shade lặp lại đòn do app tính thêm, xem mục dưới. Luật trong game (nguồn: từ điển game, trang từ khoá trên poe2db):

- **Darkness**: tối đa 30, chỉ bắt đầu giảm khi 30 giây không nhận thêm. Đòn Ambush dùng hết Darkness, mỗi điểm thêm 2% sát thương. Darkness và Rage tranh chỗ nhau.
- **Shade**: lặp lại đòn cận chiến Ambush, mỗi bóng gây 50% sát thương, tối đa 3 bóng, 6 giây. Không lặp lại skill cần Glory, Combo hoặc điều kiện khác (Eviscerate, Tempest Bell...).
- **Engulfed in Darkness**: 6 giây. Nổ khi quái chết, bị Immobilised hoặc bị Consume, để lại Remnant cho 3 Darkness. Quái Rare chịu thêm 1 lần Consume, Unique thêm 2 lần.
- **Shroud, Bloodstalker**: vào Stealth. Giết quái thì hồi ngay, nếu đã hết lượt dùng và không đang trong Stealth.
- **Stealth**: không có Presence, cooldown không hồi.

Vì vậy, với build người chơi nhập vào:

- Notable có dòng PoB không đọc được, hoặc có dòng theo điều kiện mà bỏ đi PoB thấy không mất gì, thì không bị đề nghị bỏ. App liệt kê chúng ở cuối phần "Nên đổi".
- Tự thay support theo luật `JUDGE` như mọi thay đổi khác: DPS lên boss không được giảm quá 1%.
- `CHECK` trong `runeglass_pob.lua` báo thứ không chạy hoặc chống nhau: skill giữ Spirit cần Impale mà build không gây Impale; dòng cho Rage trong build dùng Darkness, ở đồ, support, passive hay skill (`CHECK.gives_rage`; không báo Inner Rage, vì nó đổi Darkness đã tiêu thành Rage); ổ rune đang trống.
- Món mới làm mất ô charm đang dùng hoặc làm thiếu Spirit thì không được khuyên, và "Hợp build?" ghi rõ.
- Gem chính lên được level cao hơn mà app không tự đổi thì nêu DPS tăng, mana mỗi đòn, và thuộc tính còn thiếu nếu có.

**Đòn Ambush** (`AMBUSH` trong `runeglass_pob.lua`) được tính khi skill chính là đòn đánh và build có skill tự bấm để vào Stealth, ở Cố vấn, "Hợp build?" và bộ dựng build:

- App dạy PoB đọc ba loại dòng: "with Ambushing Skills", "to Maximum Darkness", "count as consuming X% increased amount of Darkness" (cả Grim Bargain). PoB đo thêm một lần với điều kiện Ambushing; DPS của PoB không đổi.
- Một đòn Ambush gồm những gì (`AMBUSH.tune`): phần "Ambushing" của PoB nếu có (Blade of Night), không thì mục `ambush` trong `cycles.lua` (Shadow Assault đánh ngay đòn cuối), không nữa thì một lần đánh của vòng đánh.
- Đòn Ambush nhân thêm 2% cho mỗi điểm Darkness. Phần chắc chắn có mỗi lần là phần nhận khi vào Stealth (support Conceal) cộng phần tự hồi. Darkness chỉ coi như đang đầy khi build gây Engulfed in Darkness **và** có cách lấy Darkness từ quái đó (`AMBUSH.fills`): Impale nó (mỗi lần 1 Darkness), hoặc tiêu Engulfed (Shadow Extraction) để nó nổ ra Remnant cho 3 Darkness. Mức đầy là **giả định**, vì chưa đo được mỗi giây lấy được bao nhiêu; app hiện kèm số ở mức chắc chắn. Gây Engulfed mà không có hai cách đó thì chỉ tính phần chắc chắn: đánh boss thì quái không chết để nổ. Dọn quái thì quái chết vẫn cho Remnant, và quái bị Immobilised cũng nổ, app chưa tính hai nguồn này.
- Shade: chỉ tính một Shade do chính skill vào Stealth tạo ra, lặp lại đòn cận chiến với 50% sát thương, coi như nó đứng đủ gần mục tiêu. Hieu đã thử trong game ngày 25/12/2026: Shroud rồi đánh ngay quái đứng gần thì Shade để lại có đánh theo. Mức 50% lấy từ chữ trong game, chưa đo.
- Shadow Extraction: khi build có skill gây Engulfed in Darkness, cộng đòn đâm lưng của Shade (`fed` trong `cycles.lua`), trừ một nhịp cho mỗi ba lần đánh.
- Bộ dựng build chọn skill vào Stealth và skill gây Engulfed trước support, cây và đồ (`KIT.partners`). Skill vào Stealth lúc đầu chưa có ích thì dựng thêm một lượt dồn cho Ambush rồi giữ bản mạnh hơn khi đánh boss (`Entry::boss_dps`). Bộ dựng chưa chấm tốc độ dọn quái, là chỗ Ambush mạnh nhất.
- Dọn quái: mỗi bầy mở đầu bằng một đòn Ambush nếu giết quái làm hồi skill vào Stealth. Đánh boss: mỗi lần hồi được một đòn, trừ đi 0,5 giây vào Stealth (ước lượng) và một nhịp đánh. Hồi chiêu dừng trong lúc đang Stealth, nên khoảng cách giữa hai đòn là hồi chiêu cộng thời gian ở trong Stealth (`AMBUSH.every`). App coi như bạn đánh ngay, tức một nhịp đánh; ở lại lâu hơn thì thưa hơn. Đây là **giả định**, chưa đo trong game.
- Support thêm điều kiện dùng vào skill chính (Combo Finisher, Culmination, Dauntless, Garukhan's Resolve, Hit and Run, Vruun's Inevitability, Ancestral Aid) thì không cộng Shade, và app nêu tên support đó. Từ khoá Echo ghi "Conditional Skills cannot be Echoed" nhưng không nói về điều kiện do support thêm, nên đây là **giả định**, chưa thử trong game. App xét lại mỗi lần thử đổi support, nên lời khuyên đổi sang một support như vậy cũng đã trừ đòn của Shade.
- Chọn skill vào Stealth: đường mà chữ trên gem nói rõ (Shroud, Bloodstalker) đứng trước, rồi mới tới hồi chiêu ngắn hơn (`AMBUSH.better`). Shadowstep mang loại `GrantsStealth` nhưng chữ trên gem không nói vào Stealth, nên chỉ được dùng khi build không còn đường nào khác, và app ghi đó là giả định.
- Mức mặc định của game là tối đa 3 Shade, cộng thêm các dòng "to Shade Limit". App nêu mức tối đa của build cạnh số Shade đang tính và ghi đó là giả định, vì chưa đo được trong trận có mấy Shade đánh theo.
- **Eclipse** (`AMBUSH.find_eclipse`, chỉ số đọc từ gem): app tính một lần bật kéo dài bao lâu và mỗi đòn trong lúc đó mạnh cỡ nào, vì mọi đòn được coi là Ambush với Darkness tối đa. 3 giây đầu không mất Darkness, sau đó mỗi giây mất nhiều hơn giây trước. Coi như không nhận thêm Darkness, nên thời gian thật có thể dài hơn một chút. Gem ghi mức mất "increasing by 100% each second": app hiểu là cộng dồn đều (giây thứ nhất, hai, ba mất 1, 2, 3 lần mức gốc). Nếu game nhân đôi (1, 2, 4 lần) thì Eclipse ngắn hơn, khoảng 0,2 giây trên build Stealth của Hieu. Chữ trong game không nói rõ, và chưa đo trong game.
- Bật lại Eclipse cần 100 Glory, mỗi Darkness nhận được cho 1 Glory. App ghi mức lâu nhất khi đánh boss, chỉ kể Darkness tự hồi (Grim Bargain hồi 3 mỗi giây khi vừa chí mạng) và Darkness nhận khi vào Stealth. Giữa hai lần vào Stealth, hai phần này cộng lại không vượt Darkness tối đa (`AMBUSH.refill`). Dòng hồi của Grim Bargain chỉ được cộng khi build bật "Have you Crit Recently?" trong Path of Building; chưa bật thì Cố vấn nêu dòng đó trong danh sách chưa tính. Remnant và Impale chưa tính, nên Eclipse để riêng, không cộng vào DPS và không dùng để chấm build.
- Chưa tính: Shade tạo từ trước, dòng "with Shades", Corrupted Blood, Poison và Bleed từ đòn Ambush, dòng chỉ của một vũ khí (sát thương Lucky, phá giáp).

**Giả định trong số đo** (`ASSUME` trong `runeglass_pob.lua`): thứ phụ thuộc cách chơi mà chưa đo được trong game. App không tự đặt số mới, chỉ ghi rõ đang tính ở mức nào. Mọi số app tự chọn, kể cả mức trừ điểm khi chấm build, có một dòng lý do trong `assumptions` của `tools/knowledge/sources.json`.

- Kháng của boss: xem mục "Kháng của boss: PoB đặt cao hơn thật". Người chơi chỉ tự nhập một hoặc hai hệ thì các hệ còn lại vẫn theo mức chung, và app ghi rõ hệ nào theo số tự nhập.
- Mức phạt kháng khi chưa tới khu level 65: app coi khu cùng level với nhân vật. PoB không ghi mức -60% vào file, nên người chơi level thấp cố ý chọn Endgame cũng được tính theo khu.
- Purple Flame của Into the Breach: Path of Building mặc định coi như luôn đủ 10 ngọn. App đo lại với 0 ngọn và ghi cả hai DPS, kèm số ngọn giữ được trung bình nếu nhặt hết ngay (tốc độ lửa hiện ra, nhân 8 giây, coi như mỗi ngọn hết giờ riêng). Cơ hội tạo thêm Remnant của support, cây và đồ (Abundant Remnants, Remnant Attraction, affix "of Amanamu" trên dagger, rune) được cộng chung; cơ hội nhặt một tính là hai (nhóm affix `RemnantGrantEffectTwiceChance`) nhân riêng. Cách cộng và nhân này suy từ chữ trong game, chưa đo. "Remnants you create to grant their effects twice" (Empowering Remnants) chưa tính, vì chữ trong game không nói có cho hai tầng Purple Flame hay không. Hieu báo ngày 26/12/2026: game không hiện số tầng, nên không đo bằng mắt được. Người chơi nhập số khác trong Path of Building thì theo số đó.
- Trận dài 120 giây và uống flask đều: xem "Mana và Life từ flask" ở mục phòng thử.
- Inexorable Critical: bao lâu mới chí mạng một lần, xem mục "Skill và support".
- Darkness đầy khi đánh Ambush, và thời gian ở trong Stealth: xem mục trên.
- Shade lặp lại đòn Ambush, và Shade không lặp lại khi support thêm điều kiện dùng: xem mục trên.
- Shadowstep đưa vào Stealth, khi build không có đường nào khác: xem mục trên.

**Số nào làm đổi lời khuyên** (28/12/2026, build Stealth của chủ dự án, tăng giảm từng số một, PoB 0.28.1; chưa đo trong game). Đo trong game trước những số này:

- Mana mỗi giây khi uống flask. Bảng này đo khi app còn đặt một mức chung là 40. Nay số đó tính từ flask đang đeo và độ dài trận (`fight_length`), nên phụ thuộc vào trận dài bao lâu hơn là vào việc đo.
- Số Shade lặp lại đòn Ambush, app tính 1: từ 2 trở lên thì bước đổi hai notable lấy tốc độ đánh không còn đáng, đồ và rune cũng đổi.
- Số Purple Flame giữ được, app theo mức 10 của PoB: 8 ngọn chỉ đổi mục Đánh đổi, 5 ngọn đổi thêm anoint, 3 ngọn đổi rune, 0 ngọn đổi cả đồ và skill phụ. DPS thì đổi mạnh: 12.293 với 10 ngọn, 8.298 với 5, 4.301 với 0.
- Dọn quái: thời gian chạy giữa hai bầy (app đặt 2 giây) và số quái trúng theo vùng ảnh hưởng. Gấp đôi thì đổi bước passive và đồ, một nửa thì đổi rune.

Không đổi lời khuyên: Darkness đầy (42) hay mức chắc chắn (30), kháng boss từ 0 tới 30%, thời gian ở trong Stealth.

Các lượt đo trên chạy khi Cố vấn còn chia 15 giây cho các bước, trước khi có luật ba kết quả. Các số khác chưa đo lại từng mức; nay mỗi câu khuyên tự ghi số nào làm nó đổi.

**Withered** (chữ của từ khóa; chữ trên skill Wither lại ghi khác, xem mục Chưa biết trong [CO_CHE_CLASS.md](game/CO_CHE_CLASS.md)): mỗi lần tăng 5% sát thương theo thời gian phải chịu, tối đa 10 lần. Đòn đánh trúng không hưởng gì, trừ khi build có dòng "Withered you inflict also increases Chaos (hoặc Fire) Hit Damage Taken". Vì vậy cố vấn chỉ giữ node Wither cho build sát thương theo thời gian hoặc build có dòng đó (`AIM.withers`).

### Craft tiếp một món (Ctrl+D)

`CRAFT` trong `runeglass_pob.lua`, chỉ với đồ magic và rare chưa corrupt, không phải flask hay charm:

- Game chỉ ghi các dòng, nên app thử mọi cách ghép dòng thành affix ra được trên base đó. Ra nhiều đáp án khác nhau về số prefix, suffix, hoặc không ghép được (dòng do cơ chế khác thêm vào) thì nói là không đoán được.
- Thử thêm từng affix còn ra được ở item level của món (bậc tầm trung), nêu tối đa 4 dòng đạt luật (một kết quả tăng từ 2%).
- Số chỗ trống tính cả dòng thêm hoặc bớt chỗ ("+1 Prefix Modifier allowed") ở dòng gốc, dòng thường và rune (`CRAFT.limits`).
- Mỗi món chỉ một dòng Crafted, trừ khi có dòng cho phép thêm (rune Astrid's Creativity). Đã đủ thì không gợi ý essence nào. Nhận ra dòng Crafted bằng chữ "(crafted)", hoặc vì dòng đó chỉ essence hay liquid emotion mới cho.
- Essence Lesser, thường, Greater: nâng đồ magic lên rare kèm một dòng chắc chắn. Perfect Essence: dùng cho đồ rare, bỏ ngẫu nhiên một dòng (cùng loại nếu loại đó đã đầy) rồi thêm dòng của nó, nên mức tăng là trung bình của mọi khả năng, coi các dòng có khả năng bị bỏ như nhau. Luật lấy từ hướng dẫn cộng đồng (Mobalytics, tháng 9/2025), chưa kiểm trong game ở bản 1.0.
- Không xét essence Corrupted, essence tăng phòng thủ hoặc thuộc tính (PoB ghi chung chung), omen, desecration.

### Chỗ yếu

Lấy từ `runeglass_buildscore::findings`. App không cho điểm build, và chỉ gọi là yếu khi mốc là luật của game hoặc một phép đủ, thiếu:

| Dòng | Mốc |
| --- | --- |
| Fire, Cold, Lightning dưới 75% | trần kháng mặc định (`MaximumResistances` trong `keywords.json`) |
| Thiếu Str, Dex, Int | mức đồ và gem đòi |
| Dùng quá Spirit | Spirit đang có |
| Ô trống | đồ đang mặc |
| Thiếu Mana khi đánh liên tục | tốn so với hồi (`MANA`) |
| Mất Life khi đánh liên tục nhanh hơn hồi | tốn so với hồi (`LIFE`) |
| Không hồi máu | regen, leech, recoup và sạc khiên đều bằng 0 |

Hai số chỉ nêu, không gọi là yếu, vì chưa có mốc nào có nguồn. Cả hai lấy từ `RESULT` và số của Path of Building, app không tính lại:

- **Kháng Chaos.** Game chỉ cho biết trần 75% và không bị phạt theo khu. Các hướng dẫn cộng đồng không thống nhất: Maxroll (tháng 12/2024) khuyên đủ 75%, ConquestCapped (tháng 12/2026) và Mobalytics (tháng 12/2025) không đưa mức nào theo level hay bậc map. Mốc cũ của app (0% tới level 70, 25% ở 90) là ước lượng tay.
- **Hệ chịu đòn thấp nhất.** Mốc cũ (dưới 90% trung bình năm hệ) chỉ so các hệ với nhau, không nói chịu được đòn nào. `Data/BossSkills.lua` của Path of Building PoE2 0.28.1 không thay được: cả 10 đòn là của boss PoE1 (Atziri, Shaper, Sirus, Cortex, Exarch, Eater, Maven), không có boss nào của `bosses.json` ngoài trùng tên Atziri. Mức sát thương boss mặc định của PoB là hệ số trung bình để tính EHP, cũng không phải đòn của boss nào. PoB có đòn boss PoE2 thì xem lại.

### Hướng build

Danh mục 50 hướng (cách đánh, cơ chế sát thương, phòng thủ, dồn chỉ số) nằm ở [BUILD_ARCHETYPES.md](BUILD_ARCHETYPES.md), dựa trên tài liệu của người chơi, đối chiếu và bổ sung bằng dữ liệu game. Cố vấn nhận ra hướng từ skill chính, vũ khí, support, node passive, keystone và chỉ số, rồi giữ các node nói về hướng đó.

Hai build cùng DPS có thể theo hướng khác hẳn, nên cố vấn không chỉ nhìn DPS tổng (bảng `AIM` trong `runeglass_pob.lua`):

- **Hệ sát thương**: hệ chiếm từ nửa DPS (tính cả poison, bleed, ignite) là hướng chính. Sát thương hệ khác chỉ tính 40%, và phần của hệ chính không được tụt quá 5 điểm phần trăm.
- **Kiểu**: chí mạng (tỉ lệ từ 30%, sát thương trung bình tăng từ 1,3 lần) hoặc theo thời gian (từ nửa DPS). Hướng chí mạng không được mất quá 5% tỉ lệ chí mạng đang có.
- **Đánh boss hay dọn quái**: tốc độ dọn quái là ước lượng riêng của Runeglass, PoB không có số này: thời gian giết một bầy 10 quái thường cùng level (theo DPS, tốc độ đánh, số đạn, nảy, tách, xuyên, bán kính) cộng thời gian chạy sang bầy kế. Các hệ số là giả định chưa đo trong game, chỉ dùng để so các phương án của cùng một build.
- Người chơi chọn hướng khác thì cố vấn theo lựa chọn đó, và cảnh báo khi PoB gần như không thấy hướng ấy trong build.
