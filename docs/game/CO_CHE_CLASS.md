# Cơ chế từng class

Bản game 1.0.1. Số trong trang này phải khớp từ điển (`crates/buildgen/data/codex/`); khác nhau thì từ điển đúng. Lúc soát sau bản vá, sửa `checked` của trang trong `tools/knowledge/sources.json`.

Mỗi cơ chế dưới đây là một “đồng hồ” riêng mà app phải biết: cách tích, giới hạn, khi nào mất. Số lấy từ chữ giải thích trong game bản 1.0.1; số của skill lấy ở level 20.

## Tài nguyên tích lũy

| Cơ chế | Cách có | Giới hạn | Khi nào mất | Tác dụng |
| --- | --- | --- | --- | --- |
| Combo | Đánh trúng bằng Strike, đúng vũ khí mà skill Combo đang gắn | Tùy skill: Tempest Bell cần 4, Mantra of Destruction cần 8 | Mất hết sau 6 giây không có thêm, hoặc khi đổi vũ khí | Mở skill mạnh |
| Finality | Từ skill hoặc support riêng | 1 buff | Khi dùng Final Strike | Final Strike được tăng 100% Critical Hit Chance; skill nhảy thẳng tới Final Strike; không tích được Combo |
| Glory | Mỗi skill có cách riêng; thường bằng Power của quái | Tùy skill, 20 đến 270 | Mất 2 mỗi giây sau 15 giây không có thêm | Trả để dùng skill lớn |
| Rage | Đòn đánh có dòng cho Rage, tối đa 1 lần mỗi 0,5 giây | 30 | Mất 5 mỗi giây, tạm dừng 4 giây sau khi có Rage hoặc bị đánh | Mỗi điểm nhân thêm 1% sát thương Attack |
| Valour | Skill và dòng của nhóm khiên, Banner, Knight | 40 | Mất hết sau 20 giây không thêm, không tiêu | Mỗi điểm nhân thêm 1% Armour và Evasion |
| Darkness | Skill của nhóm Assassin | 30 | Giảm dần sau 30 giây không có thêm | Đòn Ambush tiêu hết, mỗi điểm thêm 2% sát thương |
| Charge (Endurance, Frenzy, Power) | Skill, passive | 3 mỗi loại | 15 giây, có thêm cùng loại thì tính lại | Không tự cho gì, chỉ để tiêu |
| Elemental Infusion (Fire, Cold, Lightning) | Nhặt Remnant | 3 mỗi loại | 20 giây hoặc khi skill khác tiêu | Skill tiêu Infusion có thêm hiệu ứng |
| Verisium Infusion | Skill Powered by Verisium, trả bằng Runic Ward | 3 | 20 giây | Thay được cho mọi loại Infusion, game dùng sau cùng |
| Volatility | Skill, đồ | 200 | Nổ sau 4 giây, mỗi điểm gây 100 Physical lên chính bạn | Sau khi nổ, mỗi điểm cho 1% sát thương thêm dạng Chaos trong 10 giây |
| Tailwind | Gathering Winds của Deadeye | 10 | Mất hết khi bị đánh trúng | Mỗi điểm: +1% tốc chạy, +2% Skill Speed, +10% Evasion, Deflect chặn thêm 1% |
| Dark Whispers | Skill nhóm Curse | 10 | 8 giây, hết thì mất 3% Life, Mana, ES mỗi điểm trong 4 giây | Mỗi điểm +4% độ mạnh của Curse |
| Reaper’s Touch | Assassin giết quái Rare, Unique | 100 | Mất 1 mỗi Hit lên quái Normal hoặc Magic; mất hết sau 15 giây không có thêm | Hit lên quái Normal, Magic là hạ ngay |

**Ba thứ chiếm chỗ nhau:** Rage và Darkness tranh chung chỗ. Có Valour thì không nhận được Rage hay Darkness. App không nên gợi ý build cần cả hai cùng lúc. App hiện nay: Cố vấn cảnh báo dòng cho Rage ở đồ, support, passive và skill khi build dùng Darkness.

## Monster Power

Power quyết định tốc độ tích Glory và độ mạnh của Warcry. Quái thường khoảng 1, quái khỏe 2 đến 3, quái yếu có thể 0,5. Số này nhân với độ hiếm: Normal ×1, Magic ×2, Rare ×5. Quái Unique luôn là 20.

Ví dụ: một skill cần 100 Glory và nhận 100% Power thì cần 5 lần ghi nhận trên boss, 20 lần trên quái Rare cỡ thường. Mỗi skill chỉ nhận Glory từ một con quái mỗi 0,5 giây, nên trên một boss nhanh nhất là khoảng 2 giây.

## Skill nào cần Glory

| Skill | Glory | Cách tích |
| --- | --- | --- |
| Hammer of the Gods | 20 | Heavy Stun địch, 100% Power |
| Spear of Solaris | 20 | Gây Freeze, Shock hoặc Ignite |
| Starborn Onslaught | 20 | Gây Freeze hoặc Chill |
| Rain of Steel | 40 | Heavy Stun địch, 200% Power |
| Shock and Awe | 50 | Mỗi lần gây Shock được 5 |
| Walking Calamity | 50 | Nhận Rage khi Rage đã đầy |
| Ancestral Cry | 100 | Ignite địch, 100% Power |
| Apocalypse (Shaman) | 100 | Gây sát thương nguyên tố |
| Archon of Chayula (Acolyte) | 100 | Gây Chaos bằng Hit hoặc theo thời gian |
| Eclipse | 100 | Nhận Darkness |
| Liberator’s Chariot (Knight) | 100 | Hit bằng Attack; quái Unique cho ít hơn 50% |
| Nightmare | 100 | Mỗi Shade tạo ra được 10 |
| Sandblast | 100 | Hit bằng Attack; quái Unique cho ít hơn 50% |
| Skyfall | 270 | Bằng 100% Runic Ward đã tiêu |
| War, Defiance, Dread Banner | Theo từng Banner | Attack địch khi Banner đang bật |

Skill đang chạy thì không tích được Glory cho chính nó, trừ Banner.

## Charge: ai tạo, ai tiêu

| Charge | Skill tạo | Skill tiêu |
| --- | --- | --- |
| Frenzy | Combat Frenzy, Sniper’s Mark, Cull The Weak, Rending Dash, Engage, Disengage, Blood Rage, Mist Raven | Barrage, Spiral Volley, Rain of Arrows, Lightning Spear, Glacial Lance, Storm Lance, Whirlwind Lance, Explosive Spear, Spear Throw, Eviscerate, Echoing Strikes, Slicing Winds, Bloodied Blade, Wind Serpent’s Fury, Gladiator’s Prowess, Sand Scour, Ice-Tipped Arrows (dùng để bỏ qua thời gian hồi) |
| Power | Killing Palm, Siphoning Strike, Power Siphon, Profane Ritual, Power Leylines, Devour, Lingering Illusion, Wing Blast | Falling Thunder, Flicker Strike, Charged Staff, Bonestorm, Pinnacle of Power, Raise Zombie, Hollow Form, Oil Barrage, Flame Breath, Rend, Moonbeams, Abyssal Apparition, Spell Totem |
| Endurance | Boneshatter, Magma Barrier, dạng Bear (1 mỗi 15 Rage đã tiêu) | Ancestral Warrior Totem (3), Spell Totem, Crater, Ancestral Cry; Seismic, Infernal, Fortifying Cry, Intimidate, Ferocious Roar, Arctic Howl dùng để bỏ qua thời gian hồi |

Các skill hạ gục cho Charge theo độ hiếm: Normal, Magic 1, Rare 2, Unique 3.

## Infusion và Archon

- **Tiêu Infusion:** Fireball (Fire), Comet (Fire), Ball Lightning (Fire), Incinerate (Fire), Candlemaker’s Incinerate (Fire), Arc (Lightning), Flame Wall (Lightning), Frost Wall (Lightning), Ember Fusillade (Lightning), Spark (Cold), Ice Nova (Cold), Frost Darts (Cold), Shard of Winter (Cold), Arohongui’s Bloodmoon (Cold), Firestorm (Fire, Cold, Lightning), Skyfall (Verisium).
  Loại ghi theo chữ trên gem (`text`) và `hidden`. Loại Infusion thường khác hệ của skill: Comet tiêu Fire, Spark tiêu Cold.
- **Tạo Infusion:** Siphon Elements (Fire, Cold, Lightning), Living Bomb (Fire), Frost Bomb (Cold), Orb of Storms (Lightning), Lightning Warp (Lightning), Snap, Powered by Verisium (Verisium).
  Phần lớn để lại Remnant phải nhặt. Lightning Warp và Powered by Verisium cho Infusion ngay, theo chữ trên gem. Snap ăn Freeze, Shock hoặc Ignite rồi để lại Remnant, chữ trên gem không nói loại nào.
  Support tạo Remnant chỉ có Runic Extraction: 35% cơ hội ra Remnant Verisium khi giết.
- **Archon:** buff 10 giây, xong phải chờ 20 giây mới nhận được Archon nào khác. Mỗi lúc chỉ có một Archon.
- Skill lặp lại thì mỗi lần lặp phải tiêu một Infusion riêng.

## Impale

1. Hit có Impale lưu 30% sát thương Physical trước giảm trừ. Tối đa 20 Impale trên một mục tiêu.
2. Attack Hit khác **rút** một Impale, ưu tiên cái mạnh nhất, cộng số đã lưu vào Hit đó. Số này không được tăng thêm nữa.
3. Hit nào gây được Impale thì không rút được Impale. Vì vậy build cần hai skill: một gây, một rút.
4. Rút Impale từ địch đang Poison thì nổ thêm 20% số đã lưu trong 1,5 mét.

**Skill gây:** Whirling Blades, Ethereal Knives, Shrapnel Trap, Cluster Trap, Bonestorm, Bonespear Field, Impaling Blade, Graven Stakes. **Skill rút hoặc dùng Impale:** Eternal Screams, Blade Vortex, Maligaro’s Extraction, Freezing Trap, Jagged Edge.

## Stealth, Ambush, Shade

- Trong Stealth, quái mất dấu bạn. Vào vùng phát hiện của quái thì có một hình nón vươn tới; chạm vào là lộ. Sprint trong vùng đó thì lộ ngay.
- **Làm mất Stealth:** gây hoặc nhận Hit, dùng skill, Minion hoặc Totem đánh trúng địch. **Không làm mất:** ném Trap, dùng Mark, Whispers of the Damned, Ethereal Knives; Snipe và Perfect Draw chỉ mất khi thả.
- **Ambush** là Attack làm bạn rời Stealth. Hit từ đòn đó tiêu hết Darkness.
- **Shade:** bản sao đứng yên, 6 giây, tối đa 3. Khi bạn Ambush bằng Melee, Shade lặp lại đòn đó, trừ skill có điều kiện dùng (Conditional).
- **Skill vào Stealth:** Shroud, Bloodstalker, Into The Shadows, Duplicity, Curtain Call, Shadowstep.
  Shadowstep mang loại `GrantsStealth` trong file game, nhưng chữ trên gem chỉ nói dịch chuyển, để lại một Shade và hồi nhanh hơn khi đang Stealth. Chưa rõ nó tự đưa vào Stealth hay cần thêm điều kiện, phải thử trong game. App chỉ tính nó là đường vào Stealth khi build không có skill nào khác, và ghi là giả định.
- **Eclipse:** mọi Attack tính là từ Stealth, Shade không hết giờ, nhận ít hơn 80% Darkness, và Darkness tụt nhanh dần sau 3 giây đầu.

## Trap và Grenade

Trap mở sau 0,4 giây, nổ khi có địch trong 1,6 mét, tối đa 7 cái. Trap không nổ khi bạn đang Stealth. Vào Stealth thì Trap được hồi một lần dùng. Ordnance (tối đa 3) cho phép bỏ qua thời gian hồi của Trap và Grenade. Grenade chỉ dùng với Crossbow, không Fork, không Chain.

## Biến hình

| Dạng | Được sẵn | Skill chính |
| --- | --- | --- |
| Bear | +10 Armour mỗi level, 30% Armour chặn cả nguyên tố, 1 Endurance Charge mỗi 15 Rage tiêu | Maul, Furious Slam, Rampage, Fury of the Mountain, Ferocious Roar, Walking Calamity, Molten Crash |
| Wyvern | +50% Stun Threshold, +50% ngưỡng ailment nguyên tố, ES bắt đầu hồi nhanh hơn 50% | Rend, Rolling Magma, Oil Barrage, Flame Breath, Devour, Wing Blast |
| Werewolf | +30% tốc chạy sau một lúc di chuyển, khi không Sprint | Shred, Lunar Assault, Cross Slash, Pounce, Arctic Howl, Lunar Blessing |
| Demon (Infernalist) | Mỗi Demonflame thêm 3% Spell damage, tăng 25% Cast Speed, mất Life ngày càng nhanh | Spell |

Dùng skill không hợp dạng thì tự trở lại hình người. Unbound Potential mất hết khi về hình người.

## Ready Stance và Parry

- Skill kiếm giữ nút để vào Ready Stance. Blood Stance và Sand Stance là hai bản đặc biệt, vẫn tính là Ready Stance. Dùng skill thì mất thế đứng, trừ Warcry, Mark và Rending Dash.
- Không cầm hai vũ khí thì mỗi lúc chỉ hưởng một thế. Bộ vũ khí 1 ưu tiên Blood, bộ 2 ưu tiên Sand.
- **Parried:** địch chịu thêm 50% sát thương Attack và không né được Attack, trong 2 giây. Engage, Disengage, Fangs of Frost, Bloodied Blade, Gladiator’s Prowess tiêu Parried.

## Mark, Warcry, Boost, Banner

- Mỗi địch chỉ chịu một Mark. Mark được kích hoạt thì bị tiêu.
- **Ancestral Boost:** Strike gọi hai linh hồn đánh lặp; skill khác được thêm 30% sát thương và 25% vùng.
  Đòn được Boost cũng là đòn Empowered. Ancestral Call I, II cho một đòn mỗi 5, 3 giây; Fist of War I, II, III mỗi 6, 4, 10 giây; Ancestral Aid và Ahuana's Aid thì mọi đòn của skill (nguồn: `codex/supports.json`).
  App hiện nay: dòng "if Empowered" (Unerring Power, Rakiata's Flow, Aftershock của Empowered Slam) chỉ tính theo tỉ lệ đòn Empowered thật (`EMPOWER` trong `runeglass_pob.lua`). Với Ancestral Aid và Ahuana's Aid thì chưa tính được, vì Path of Building chưa đọc hai viên này.
- Mỗi lúc chỉ đặt được một Banner. Banner cần đầy Glory mới đặt.

## Ngưỡng theo độ hiếm của địch

| Ngưỡng | Normal | Magic | Rare | Unique |
| --- | --- | --- | --- | --- |
| Culling Strike hạ khi Life còn | 35% | 20% | 10% | 5% |
| Opening Blow khi Life còn từ | 65% | 80% | 90% | 95% |
| Primed for Stun, Freeze khi thanh đầy | 40% | 50% | 60% | 70% |

**Thêm về Stealth:** skill không hồi trong Stealth (riêng Trap được trả một lần dùng khi vào Stealth; app hiện nay cộng thời gian ở trong Stealth vào hồi chiêu khi tính nhịp Ambush), bạn không có Presence, và quái quanh đó cảnh giác cao trong 8 giây với tầm phát hiện rộng hơn 30%.

## Từng class và ascendancy

Chỉ số gốc ghi theo thứ tự Str / Dex / Int. Cột cuối là thứ app cần đọc hoặc hỏi người chơi để tính đúng build.

| Class | Gốc | Ascendancy | Cơ chế riêng | App cần theo dõi |
| --- | --- | --- | --- | --- |
| Warrior | 15/7/7 | Titan | Slam có 35% cơ hội Aftershock; mỗi Slam thứ hai được Ancestral Boost; thêm 25% sát thương lên địch đang Heavy Stun; 15% more Life; passive nhỏ mạnh hơn 50% | Đếm Slam thứ hai, thứ ba; passive nhỏ phải nhân 1,5 |
| Warrior | 15/7/7 | Warbringer | Phá Armour 10% sát thương Hit, phá được xuống dưới 0; Jade mỗi giây 1 lớp; +1 Totem; Warcry không tốn lượt dùng; Block tối đa 75% nhưng vẫn chịu 15% đòn đã Block | Armour âm của địch; số lớp Jade |
| Warrior | 15/7/7 | Smith of Kitava | Chỉ mặc giáp thân Normal, mỗi notable nối liền cho +200 Armour và một dòng cho giáp; Fire Resistance cho 50% sang Cold, Lightning | Độ hiếm của giáp thân; số notable nối liền |
| Mercenary | 11/11/7 | Tactician | Projectile gây Pin; Buff duy trì giữ ít Spirit hơn 50%; Banner nhận 5 Glory mỗi giây; Armour tính gấp đôi nhưng trần giảm Physical và trần né là 50% | Trần 50% thay cho 90% và 95% |
| Mercenary | 11/11/7 | Witchhunter | Địch có Concentration bằng 30% Life; càng mất thì bạn đánh đau hơn, tối đa 40% more; giảm 50% Armour và Evasion, đổi lấy Sorcery Ward | Concentration còn lại; rào chắn tối đa 5.000 |
| Mercenary | 11/11/7 | Gemling Legionnaire | Thưởng theo màu support: đỏ thêm sát thương, xanh lá thêm tốc độ, xanh dương thêm Critical | Đếm support theo màu trên từng skill |
| Ranger | 7/15/7 | Deadeye | Thêm 1 Projectile; Tailwind khi dùng skill; 50% cơ hội có thêm Frenzy Charge | Số lớp Tailwind |
| Ranger | 7/15/7 | Pathfinder | Gấp đôi số Poison trên địch, Poison ngắn hơn 50%; không bị Slow làm chậm; 60% Evasion giảm sát thương nguyên tố | Giới hạn Poison; điểm thuộc tính đổi thành dòng 5% |
| Huntress | 7/15/7 | Amazon | Thấy điểm yếu của quái Rare, Unique, thêm 25% sát thương khi có điểm yếu; tỉ lệ trúng vượt 100% đổi 25% thành Critical; tiêu Charge cho Surge | Tỉ lệ trúng không được cắt ở 100% |
| Huntress | 7/15/7 | Spirit Walker | Wisp mỗi 10 mét, lông cú mỗi 4 giây; thuần phục được thú Unique | Số Wisp, số lông cú (tối đa 3) |
| Huntress | 7/15/7 | Ritualist | Thêm 1 ô nhẫn, thêm 1 ô Charm, trang sức mạnh hơn 25%; hiến tế xác quái Rare để lấy modifier 120 giây | Ô nhẫn thứ ba; hệ số 1,25 cho trang sức |
| Witch | 7/7/15 | Infernalist | Chó lửa; giữ 33% Life để lấy Mana, ES hoặc Spirit; dạng Demon với Demonflame tăng dần | Life bị giữ; số Demonflame |
| Witch | 7/7/15 | Blood Mage | Skill tốn Life bằng Mana; Critical gốc của Spell là 15%; hút 20% Spell damage thành Life; Remnant hồi Life tràn mức tối đa | Critical gốc bị thay, không phải cộng |
| Witch | 7/7/15 | Lich, Abyssal Lich | Hi sinh 5% ES mỗi Spell để thêm 30% sát thương; Curse vô hạn thời gian, thêm 1 Curse; Life không đổi khi còn ES; tiêu Power Charge để Spell thêm 40% | ES hiện có; số Curse |
| Sorceress | 7/7/15 | Stormweaver | Luôn có Arcane Surge; nhặt Infusion được thêm một loại khác; hai Shock, hai Chill cùng lúc; 20% sát thương trừ vào Mana trước | Hai lớp Shock mỗi lớp yếu hơn 25% |
| Sorceress | 7/7/15 | Chronomancer | Đặt lại thời gian hồi, dừng thời gian 3 giây, quay về vị trí cũ; nhận ít hơn 30% sát thương nhưng 4 giây sau bị trả 30% | Sát thương trả sau; lần đóng băng thứ hai ngắn đi một nửa |
| Sorceress | 7/7/15 | Disciple of Varashta | Ba Djinn chỉ hành động khi ra lệnh; 60% ES tính thành Armour; sát thương nguyên tố trừ vào Mana trước | Lệnh của từng Djinn; Mana là lớp thủ |
| Monk | 7/11/11 | Martial Artist | Combo nhận thêm 1, giữ được khi đổi vũ khí và tính cả mọi Attack Hit; ô Rune trên cơ thể; Gloves đổi thành Fists of Stone | Luật Combo khác các class kia; 5 ô Rune thêm |
| Monk | 7/11/11 | Invoker | 100 Unbound Fury thì vào Unbound, thêm 50% sát thương nguyên tố; Critical bỏ qua kháng nguyên tố dương; Spirit từ Evasion và ES của giáp thân | Unbound Fury; bỏ dòng Spirit trên đồ |
| Monk | 7/11/11 | Acolyte of Chayula | Flame of Chayula ba màu; người bạn Keeper of the Flame; Archon of Chayula sau 100 Glory | Lửa tím: gốc 7% thêm dạng Chaos mỗi ngọn, tối đa 10, 8 giây. Into the Breach tăng hiệu lực: 42% ở level 17, 50% ở level 20. PoB tính mỗi ngọn 7 × (1 + hiệu lực) rồi làm tròn xuống, thành 9% ở level 17 và 10% ở level 20 khi không có dòng tăng nào khác |
| Druid | 11/7/11 | Oracle | Critical không thể tránh; địch đánh bạn kém may; học được passive gần Keystone mà không cần nối đường | Cây passive có điểm rời |
| Druid | 11/7/11 | Shaman | Rage cho cả Spell (1% mỗi 2 Rage); Rage không tự mất, hồi 6% mỗi giây; +40 Spirit mỗi ô Charm trống; Bonded của Rune có hiệu lực | Ô Charm trống; dòng Bonded |
| Duelist | 11/11/7 | Master at Arms | Chọn Warband, văn hóa và Weapon Mastery; thêm một bộ vũ khí thứ ba | Các lựa chọn phải lưu cùng build |
| Duelist | 11/11/7 | Knight | Valour đầy thì thành Honourbound, mỗi Strike tiêu 5 Valour bắn sóng; Squire mặc đồ riêng; skill Glory nhận 3 mỗi 2 giây | Đồ của Squire; trạng thái Honourbound |
| Shadow | 7/11/11 | Assassin | Reaper’s Touch, Killstreak, Necrotic Poison, vào Stealth khi bị đánh; hồi 3 Darkness mỗi giây; đeo Prospero’s Coin | Darkness, Stealth, tối đa 2 đồng xu |
| Shadow | 7/11/11 | Infiltrator | Skill Area Fire thành Detonator, thêm 20%; Impale thành Spectral; Shade chịu thay 20% sát thương; thêm 1 lượt cho skill có hồi | Loại Impale; số Shade còn sống |

Marauder và Templar có trong dữ liệu cây passive nhưng chưa có ascendancy, nên app không nên cho chọn. Ranger, Druid, Duelist và Shadow mỗi class còn một ô ascendancy để trống tên.

Chữ đầy đủ của node ascendancy: `passives.json`. Cách app tính Ambush, Darkness, Shade: [POE2_MECHANICS.md](../POE2_MECHANICS.md).

## Chưa biết

- **Unique có bị Blind không:** từ khóa `HighAlert` nói quái Unique đang High Alert không thể bị Blind, và vào Stealth là quái quanh đó có High Alert 8 giây. Từ khóa `EngulfedInDarkness` và mô tả Shroud lại nói có Blind mà không trừ Unique. Chưa rõ bên nào thắng.
- **Wither và Withered:** skill Wither ghi "6% increased Chaos Damage taken", còn từ khóa `Withered` ghi 5% increased Damage Over Time Taken, tối đa 10 lần. Hai chữ khác cả số lẫn loại sát thương. Chưa rõ trong game tính theo bên nào.
- **Shadowstep** có tự đưa vào Stealth không (xem mục Stealth).
- **Support thêm điều kiện dùng** (Hit and Run, Dauntless...) có làm Shade thôi lặp lại đòn không: từ khóa `Echo` chỉ nói "Conditional Skills cannot be Echoed".

**Nguồn:** chữ giải thích và skill của bản 1.0.1 trong Path of Building PoE2 0.28.1, dữ liệu game RePoE 1.0.1.2.2, và cây passive GGG xuất ra. Chưa thử lại trong game.
