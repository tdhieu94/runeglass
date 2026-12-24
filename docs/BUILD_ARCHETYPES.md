# Danh mục hướng build PoE2

File này được tạo từ `crates/buildgen/data/poe2_archetypes.json` bằng `tools/archetypes_doc.py`, đừng sửa tay.
Cố vấn dùng danh mục để nhận ra hướng của build, giữ các node đúng hướng và nói nên ưu tiên gì.
Một build thường thuộc nhiều hướng cùng lúc, ví dụ cung + độc + chí mạng + né.

## Cách đánh

| Hướng | Ưu tiên | Tránh | Skill tiêu biểu | PoB tính |
|---|---|---|---|---|
| Cận chiến: đòn strike | sát thương vũ khí, tốc độ đánh, tầm đánh cận chiến | thiếu phòng thủ, vì phải đứng sát quái | Boneshatter, Ice Strike, Viper Strike | có |
| Cận chiến: đòn slam | sát thương vũ khí mỗi đòn, vùng ảnh hưởng, aftershock, choáng | chỉ lấy tốc độ đánh mà vũ khí yếu | Earthquake, Falling Thunder, Shockwave Totem | có |
| Cung | sát thương cung, số mũi tên, tốc độ đánh, quiver đúng hệ |  | Lightning Arrow, Ice Shot, Gas Arrow, Poisonburst Arrow, Tornado Shot | có |
| Nỏ | sát thương nỏ, tốc độ nạp, số đạn mỗi lần nạp |  | Permafrost Bolts, Galvanic Rounds, Fragmentation Rounds, Armour Piercing Rounds | có |
| Lựu đạn | hồi chiêu, vùng ảnh hưởng, số lựu đạn, skill kích nổ |  | Explosive Grenade, Gas Grenade, Oil Grenade, Cluster Grenade | có |
| Giáo | sát thương giáo, tốc độ đánh, frenzy charge nếu skill dùng charge |  | Lightning Spear, Rake, Whirlwind Lance | có |
| Phép bắn đạn | level gem phép, tốc độ niệm, số đạn, nảy hoặc xuyên |  | Spark, Fireball, Essence Drain, Ember Fusillade | có |
| Phép diện rộng | level gem phép, vùng ảnh hưởng, tốc độ niệm hoặc hồi chiêu |  | Ice Nova, Comet, Living Bomb, Detonate Dead | có |
| Triệu hồi đệ | Spirit, level gem đệ, sát thương và máu của đệ, rồi phòng thủ cho bản thân | sát thương ghi cho bản thân, vì đệ không hưởng | Skeletal Sniper, Skeletal Arsonist, Raging Spirits | có |
| Thú đồng hành | Spirit, sát thương và máu của companion, chỉ số khi companion ở gần |  | Tame Beast, Wolf Pack | có |
| Totem và ballista | số totem tối đa, máu totem, tốc độ đặt, sát thương của skill trong totem |  | Shockwave Totem, Artillery Ballista, Siege Ballista | có |
| Bẫy và hazard | hồi chiêu, số bẫy, vùng ảnh hưởng, tốc độ ném |  | Cluster Trap, Concussive Trap, Freezing Trap, Poison Trap | có |
| Biến hình (gấu, sói, wyvern) | sát thương talisman, chỉ số khi đang biến hình, rage với gấu | chỉ số chỉ chạy ở dạng người | Rampage, Maul, Shred, Rolling Magma | có |
| Phép cây cỏ | level gem phép, thời gian hiệu ứng, vùng ảnh hưởng |  | Entangle, Thrashing Vines, Toxic Growth | có |
| Vận liên tục | mana hoặc máu đủ dùng lâu, chống choáng, phòng thủ khi đứng yên |  | Cyclone, Bonestorm | có |
| Kích hoạt tự động | tốc độ tích energy của gem như Cast on Critical: chí mạng, ailment hoặc số đòn đúng với điều kiện kích hoạt, rồi level phép được kích hoạt |  |  | một phần |
| Tiếng hét | hồi chiêu và tốc độ hét, sát thương đòn được cường hoá |  | Infernal Cry, Seismic Cry | một phần |
| Banner và Glory | tốc độ tích Glory, hiệu quả banner, sức mạnh của đồng đội và đệ |  | War Banner, Dread Banner | một phần |
| Kiếm và thế đánh | sát thương kiếm, chỉ số của thế đang dùng, chảy máu với Blood Stance |  | Eviscerate, Charged Slash, Cyclone | một phần |
| Dao găm, claw và ẩn thân | chí mạng, đòn Ambush, tốc độ đánh, rồi độc hoặc chaos | đứng đánh lâu mà không có né hoặc deflect | Viper Strike, Whirling Blades, Blade of Night | một phần |
| Khiên, đỡ và parry | tỉ lệ đỡ, giáp hoặc né trên khiên, sát thương sau khi đỡ hoặc parry |  | Shield Wall, Parry | có |
| Chuỗi combo | tốc độ đánh để tích combo, sát thương của skill xả combo |  | Tempest Bell, Shattering Palm | một phần |
| Phản sát thương (Thorns) | sát thương Thorns trên đồ, giáp, đỡ, máu và hồi máu lớn | tốc độ đánh và chỉ số vũ khí khi Thorns là nguồn chính |  | một phần |
| Tay không (Hollow Palm) | né và energy shield trên đồ, cấp gem skill gậy, chí mạng | đeo vũ khí, vì keystone chỉ có tác dụng khi cả hai tay trống | Ice Strike, Tempest Flurry, Whirling Assault | một phần |
| Hai vũ khí (dual wield) | sát thương trên cả hai vũ khí, tốc độ đánh, node Dual Wielding | chỉ nâng một vũ khí, vì hai tay cùng góp sát thương | Perforate, Rain of Steel, Whirling Blades | có |
| Đổi hai bộ vũ khí | điểm passive theo bộ vũ khí, gán skill đúng bộ, mỗi bộ lo một việc | hai bộ làm cùng một việc |  | một phần |
| Hỗ trợ đồng đội | Presence rộng, aura và banner, curse, Spirit | chơi một mình, vì sát thương nằm ở đồng đội hoặc minion |  | một phần |

## Cơ chế sát thương

| Hướng | Ưu tiên | Tránh | Skill tiêu biểu | PoB tính |
|---|---|---|---|---|
| Chí mạng | tỉ lệ chí mạng gốc của vũ khí hoặc phép, tăng tỉ lệ chí mạng, rồi mới tới sát thương chí mạng | sát thương chí mạng khi tỉ lệ còn dưới 30%; Resolute Technique |  | có |
| Độc | sát thương vật lý hoặc chaos mỗi đòn, tỉ lệ gây độc, độ mạnh của độc, số độc cộng dồn | chuyển vật lý sang nguyên tố, vì độc chỉ tính từ vật lý và chaos | Poisonburst Arrow, Viper Strike | có |
| Chảy máu | sát thương vật lý một đòn thật lớn, tỉ lệ gây chảy máu, độ mạnh của chảy máu, aggravate | nhiều đòn nhỏ, chuyển vật lý sang hệ khác |  | có |
| Thiêu đốt | sát thương lửa một đòn thật lớn, flammability, độ mạnh của ignite | tốc độ đánh thay cho sát thương mỗi đòn |  | có |
| Chaos theo thời gian | level gem phép, sát thương chaos, Withered, thời gian hiệu ứng, nguyền Despair | chỉ số chỉ tăng đòn đánh trúng nếu phần lớn sát thương là theo thời gian | Essence Drain, Contagion | có |
| Đóng băng | sát thương lạnh mỗi đòn, tích đóng băng, sát thương lên quái bị đóng băng |  | Ice Nova, Permafrost Bolts, Ice Strike | một phần |
| Sốc điện | sát thương sét, tỉ lệ và độ mạnh của shock |  | Spark, Arc, Lightning Spear | có |
| Choáng và phá giáp | sát thương vật lý một đòn, tích choáng, phá giáp, đòn tận dụng quái đã choáng |  | Boneshatter, Shield Wall, Armour Breaker | một phần |
| Impale | sát thương vật lý mỗi đòn, số Impale cộng dồn, skill rút Impale |  |  | chưa |
| Darkness | Darkness tối đa, cách hồi Darkness, sát thương chaos |  |  | chưa |
| Lửa thành chaos (Blackflame) | level phép lửa, sát thương chaos, flammability, độ mạnh của ignite | xuyên kháng lửa, vì sát thương đã thành chaos |  | có |
| Không chí mạng (Resolute Technique) | sát thương mỗi đòn, tốc độ đánh, ailment hoặc choáng | mọi chỉ số chí mạng |  | có |
| Nguyền và mark | độ mạnh của nguyền, thêm một nguyền, nguyền đúng hệ sát thương |  | Despair, Vulnerability, Assassin's Mark | có |
| Infusion và remnant | cách tạo infusion hoặc remnant đều đặn, tầm nhặt, skill xả đúng hệ |  | Snap, Comet | một phần |

## Phòng thủ

| Hướng | Ưu tiên | Tránh | Skill tiêu biểu | PoB tính |
|---|---|---|---|---|
| Máu | máu trên mọi món, kháng 75%, một lớp giảm đòn như giáp, né hoặc đỡ |  |  | có |
| Energy Shield | energy shield trên đồ, tăng % energy shield, sạc lại nhanh, cách chống choáng và chaos | máu trên đồ nếu đã lấy Chaos Inoculation |  | có |
| Chaos Inoculation | energy shield, vì máu luôn bằng 1; không cần kháng chaos | máu và hồi máu |  | có |
| Mana đỡ đòn (Mind Over Matter) | mana tối đa, hồi mana, mana còn trống nhiều | skill tốn nhiều mana |  | có |
| Nightguard | Nightguard tối đa, thời gian không trúng đòn | aura và skill cần Spirit, vì Spirit bằng 0 |  | có |
| Giáp | giáp trên đồ, giáp áp dụng cho sát thương nguyên tố, máu lớn cho đòn nặng | chỉ dựa vào giáp trước đòn rất lớn |  | có |
| Né và deflect | né trên đồ, deflection, thêm máu hoặc energy shield cho đòn lọt | bỏ trống lớp máu, vì vẫn có đòn không né được |  | có |
| Runic Ward | Runic Ward từ giáp áo và rune, cách hồi Ward |  |  | một phần |
| Hút máu (leech) | leech trên vũ khí hoặc nhẫn, đòn đánh lớn, tốc độ leech | trông vào leech khi sát thương thấp hoặc đang phải né |  | có |
| Hồi máu theo thời gian và recoup | hồi máu mỗi giây, recoup, máu tối đa lớn | chỉ có hồi phục mà không giảm sát thương nhận vào |  | một phần |

## Dồn chỉ số

| Hướng | Ưu tiên | Tránh | Skill tiêu biểu | PoB tính |
|---|---|---|---|---|
| Dồn thuộc tính | Str, Dex, Int trên mọi món và chỉ số ăn theo thuộc tính |  |  | có |
| Dồn mana (Archmage) | mana tối đa, hồi mana, tốc độ niệm | giữ quá nhiều mana cho aura |  | có |
| Rage | cách tích rage đều, rage tối đa, tốc độ đánh |  |  | có |
| Charge | cách tạo charge đều, charge tối đa, skill tiêu charge |  |  | có |
| Máu thấp (Low Life) | energy shield hoặc lớp chịu đòn khác, vì máu luôn thấp | máu tối đa |  | có |
| Hồi chiêu nhanh | Cooldown Recovery Rate, support Second Wind, skill mạnh có hồi chiêu | dồn hồi chiêu khi skill chính không có hồi chiêu |  | một phần |
| Bình máu và charm | thêm ô charm, lượt dùng nhận được, hiệu lực bình | dựa vào bình khi đánh boss, vì ít quái để nạp lại |  | một phần |
