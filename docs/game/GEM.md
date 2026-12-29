# Skill gem và support gem: luật ghép

Bản game 1.0.1. Số trong trang này phải khớp từ điển (`crates/buildgen/data/codex/`); khác nhau thì từ điển đúng. Lúc soát sau bản vá, sửa `checked` của trang trong `tools/knowledge/sources.json`.

Chữ và số của từng gem: `skills.json`, `supports.json` (số ở level 20). `require` và `exclude` của support là điều kiện ghép dưới đây.

## Luật ghép support

1. Support chỉ tác dụng lên skill mà nó gắn vào.
2. Một skill mở tối đa 5 ô support. Lesser, Greater và Perfect Jeweller’s Orb đưa skill lên 3, 4 và 5 ô.
3. Hai support **cùng Category** không gắn chung một skill. Ví dụ Brutality I và Brutality II. Gắn ở hai skill khác nhau thì được. Xem mục Category bên dưới.
4. **Lineage Support** mỗi loại chỉ dùng một viên trên cả nhân vật.
5. Support cho lợi ích chung lên skill duy trì (giữ Spirit) cũng không lặp lại ở nhiều skill.
6. Mỗi support cộng thêm yêu cầu thuộc tính, thường 5 điểm của màu tương ứng.
7. **Kalguuran Support** giới hạn theo level nhân vật: 1 viên từ level 1, 2 từ 17, 3 từ 33, 4 từ 45, 5 từ 65, 6 từ 80.
8. Meta Gem nhận được cả skill lẫn support. Meta Gem không gắn vào Meta Gem khác.

## Category của support

`supports.json` ghi `family` (mã của PoB, `gemFamily`) và `category` (chữ game hiện), 395 nhóm. Hai support có chung **ít nhất một** mã trong `family` thì không gắn chung một skill: PoB chỉ tính viên gắn sau (`addBestSupport` trong `CalcSetup.lua`, mức `pob`). Đừng đoán nhóm bằng tên: Magnified Area và Expanse khác tên mà cùng nhóm.

- Tám support thuộc hai nhóm, nên chặn cả hai phía: Tul’s Avalanche (Spell Echo, Seal), Vorana’s Siege (Increased Area of Effect, Concentrated Area), Alignment III (Alignment, Additional Projectiles), Burst Nova (Additional Projectiles, Nova Projectiles), Salvo (Additional Projectiles, Seal), Expand (Seal, Increased Area of Effect), Expanse (Grants Cooldown, Increased Area of Effect), Morgana’s Tempest (Advancing Storm, Overabundance).
- Decay, Escalating Totems và Runeforged Blades: PoB không ghi nhóm. Game nói support nào cũng có Category, nên ba viên này là **chưa biết**, không phải gắn chung với viên nào cũng được.
- App hiện nay: Cố vấn, bộ dựng build, đi theo guide và danh sách build có sẵn đều chặn theo `family`. Ba support chưa biết nhóm thì app chỉ coi là trùng với chính nó và báo cho người chơi đó là giả định (`no_category`).
- Tra nhanh: `python3 -I tools/knowledge/look.py "Expanse"`, xem phần "cùng Category".

## Cách biết support nào hợp skill nào

Mỗi support có điều kiện viết bằng loại skill. App kiểm hai bước:

1. Skill có loại nằm trong danh sách **cấm** thì loại support đó.
2. Skill phải khớp danh sách **cần**. Danh sách này có phép “và”, “hoặc”, “không”. Danh sách trống nghĩa là skill nào cũng được.

Ba support có chữ ghi không hỗ trợ skill có hồi chiêu mà danh sách cấm trong file game không có loại `Cooldown`: Dauntless, Tul’s Avalanche, Zarokh’s Revolt. PoB 0.28.1, RePoE và poe2db đều chép đúng danh sách đó, nên không phải từ điển chép sai: hai chỗ trong chính file game nói khác nhau. Chưa thử trong game, nên app theo chữ, là bên chặt hơn: không khuyên gắn ba viên này vào skill có hồi chiêu (`can_support` trong `runeglass_pob.lua`, `fits` trong `links.py`). `exclude` trong `supports.json` giữ nguyên như file game.

Một gem có thể gồm nhiều phần, ví dụ Fireball có quả cầu, vụ nổ và mảnh lửa. Chỉ cần một phần khớp là gắn được.

Mình đã chạy hai bước này cho mọi cặp và so với danh sách support mà game tự gợi ý: khớp 6.753 trên 6.763 cặp có đủ hai đầu trong từ điển. 10 cặp lệch thì theo gợi ý của game, `links.json` ghi chúng kèm `by`:

- Culling Strike I và Execute III với Dominate
- Defy I và Expanse với Herald of Chayula
- Avowed Inexorable Critical và Mana Flare với Apocalypse
- Deliberation với Skeletal Storm Mage
- Frozen Spite với Ice-Tipped Arrows
- Burst Nova với Ancestral Cry
- Second Wind I với Scapegoat

## Skill hay dùng, số ở level 1 và 20

Attack ghi % sát thương vũ khí. Spell ghi khoảng sát thương. Skill có nhiều phần thì ghi các phần cách nhau bằng dấu phẩy. Cột cuối là gợi ý của game.

| Skill | Level 1 | Level 20 | Mana ở 20 | Support game gợi ý |
| --- | --- | --- | --- | --- |
| Fireball | 9-13 Fire | 266-399 | 104 | Controlled Destruction, Fire Attunement, Arcane Surge, Elemental Penetration, Rising Tempest |
| Spark | 1-10 Lightning | 11-216 | 56 | Projectile Acceleration, Arcane Surge, Efficiency I, Considered Casting, Living Lightning I |
| Comet | 23-35 Cold | 787-1.181 | 173 | Spell Cascade, Spell Echo, Hourglass, Unleash, Considered Casting |
| Arc | 1-20 Lightning | 31-585 | 81 | Arcane Surge, Innervate, Controlled Destruction, Elemental Penetration, Living Lightning I |
| Ice Nova | 6-8 Cold | 131-196 | 74 | Arcane Surge, Ice Bite I, Unleash, Elemental Penetration, Considered Casting |
| Firestorm | 4-6 Fire | 133-200 | 147 | Overabundance I, Controlled Destruction, Prolonged Duration I, Elemental Penetration |
| Essence Drain | 5-9 Chaos, 7,8 mỗi giây | 138-257, 454,8 mỗi giây | 57 | Zenith I, Swift Affliction I, Profanity, Considered Casting, Acrimony |
| Contagion | 1,9 Chaos mỗi giây | 93,9 mỗi giây | 83 | Unleash, Magnified Area I, Profanity, Acrimony |
| Lightning Arrow | 80% | 250% | 40 | Chain I, Lightning Attunement, Innervate, Volt, Electrocute |
| Ice Shot | 95% | 344% | 40 | Chain I, Ice Bite I, Cold Attunement, Frozen Spite, Elemental Armament II |
| Gas Arrow | 30%, 160%, 180% | 94%, 779%, 876% | 62 | Corrosion, Fire Attunement, Prolonged Duration I, Bursting Plague |
| Rain of Arrows | 50% | 181% | 103 | Perpetual Charge, Pin, Heightened Charges, Armour Break |
| Lightning Spear | 110%, 75% | 343%, 234% | 46 | Innervate, Lightning Attunement, Elemental Armament I, Heightened Charges |
| Explosive Spear | 50%, 135%, 200% | 156%, 489%, 817% | 34 | Elemental Armament I, Short Fuse I, Retreat II, Deliberation |
| Whirling Slash | 70%, 60% | 218%, 217% | 39 | Rapid Attacks I, Rage I, Cadence |
| Earthquake | 40%, 184% | 125%, 666% | 56 | Fist of War I, Brutality I, Stoicism I, Heavy Swing, Aftershock I |
| Sunder | 160%, 65% | 653%, 265% | 106 | Fist of War I, Upheaval, Brutality I, Aftershock I, Jagged Ground |
| Hammer of the Gods | 580% | 1.529% | 73 | Fist of War I, Brutality I, Bleed I, Aftershock I |
| Rolling Slam | 75%, 150% | 272%, 543% | 96 | Fist of War I, Brutality I, Momentum, Brink II |
| Ice Strike | 60%, 130% | 187%, 405% | 36 | Crescendo I, Cold Attunement, Elemental Armament I, Frozen Spite |
| Tempest Flurry | 45%, 145% | 140%, 452% | 37 | Crescendo I, Shock, Lightning Attunement, Momentum |
| Falling Thunder | 140% | 437% | 76 | Perpetual Charge, Combo Finisher I, Lightning Attunement, Volt |
| Flicker Strike | 80% | 327% | 85 | Perpetual Charge, Brutality I, Combo Finisher I, Heightened Charges |
| Explosive Grenade | 215% | 878% | 68 | Fire Attunement, Short Fuse I, Adhesive Grenades I, Cooldown Recovery I |
| Maul | 80% | 290% | không | Rage I, Life Leech I, Armour Break II, Bleed II |
| Furious Slam | 70%, 110% | 254%, 398% | 69 | Fist of War I, Aftershock I, Magnified Area II, Rageforged I |
| Rolling Magma | 70% | 218% | 83 | Multishot I, Heavy Projectiles I, Elemental Armament II, Chain II |
| Shred | 40%, 35%, 60% | 125%, 109%, 187% | không | Rapid Attacks I, Frozen Spite, Life Leech II, Rage II |
| Viper Strike | 60% | 217% | 40 | Escalating Poison, Momentum, Bursting Plague, Deadly Poison I |
| Whirling Blades | 30% mỗi dao | 87% | 71 | Brutality I, Rapid Attacks I, Longshot I, Retreat II |

## Chọn support theo mục tiêu

| Muốn | Nhóm support nên xét |
| --- | --- |
| Tăng sát thương Physical thuần | Brutality, Heavy Swing, Fist of War (Slam) |
| Tăng nguyên tố | Attunement đúng loại, Elemental Armament (Attack), Elemental Penetration, Controlled Destruction (không Critical) |
| Bắn nhiều hơn, xa hơn | Multishot, Chain, Projectile Acceleration, Longshot |
| Tích Charge rồi xả | Perpetual Charge, Heightened Charges |
| Sát thương theo thời gian | Swift Affliction, Acrimony, Prolonged Duration, Deadly Poison |
| Lặp Spell | Spell Echo, Spell Cascade, Unleash |
| Giữ Rage | Rage I, II, III |

Bảng này là suy luận từ tác dụng ghi trên gem, không phải xếp hạng sức mạnh.

