-- Kiểm các công thức thuần số và luật không cần đo trong runeglass_pob.lua mà không cần Path of Building. Chạy từ gốc repo, trong CI ở knowledge.yml:
--   lua5.1 crates/pobengine/lua/tests/formulas.lua
-- Hàm được cắt nguyên văn từ file thật rồi chạy, nên sửa công thức sai thì kiểm tra này đỏ.
local file = assert(io.open("crates/pobengine/lua/runeglass_pob.lua"))
local source = file:read("*a"):gsub("\r\n", "\n")
file:close()

AMBUSH = { ENTER = tonumber((assert(source:match("ENTER = ([%d%.]+),"), "không thấy ENTER"))) }
CHECK = {}
MANA = { FLASK = tonumber((assert(source:match("\nMANA = { FLASK = (%d+) }"), "không thấy MANA.FLASK"))) }
function num(v) return tonumber(v) or 0 end
EMPOWER = {}
ASSUME = { FLAME_SECONDS = tonumber((assert(source:match("\n\tFLAME_SECONDS = (%d+),"), "không thấy FLAME_SECONDS"))) }
ASSUME.BOSS_RESIST = tonumber((assert(source:match("\n\tBOSS_RESIST = (%d+),"), "không thấy BOSS_RESIST")))
ASSUME.RESISTS = assert(loadstring("return " .. assert(source:match("\n\tRESISTS = (%b{}),"), "không thấy RESISTS")))()
ASSUME.PENALTY = assert(loadstring("return " .. assert(source:match("\n\tPENALTY = (%b{}),"), "không thấy PENALTY")))()
ASSUME.PENALTY_UNSURE = assert(loadstring("return " .. assert(source:match("\n\tPENALTY_UNSURE = (%b{}),"), "không thấy PENALTY_UNSURE")))()
ASSUME.PENALTY_DEFAULT = tonumber((assert(source:match("\n\tPENALTY_DEFAULT = (%-%d+),"), "không thấy PENALTY_DEFAULT")))
CRAFT = {}
INEXORABLE = {}
LIMIT = {}
RESULT = { HITS = assert(loadstring("return " .. assert(source:match("\nRESULT = { HITS = (%b{}) }"), "không thấy RESULT.HITS")))() }
for _, name in ipairs({ "AMBUSH.refill", "AMBUSH.eclipse_seconds", "AMBUSH.added_condition", "AMBUSH.echoes", "AMBUSH.better", "ASSUME.flames_held", "ASSUME.enemy_resist", "ASSUME.typed",
	"ASSUME.penalty_at", "ASSUME.player_penalty", "ASSUME.penalty", "CRAFT.each_rule", "CRAFT.limits", "CRAFT.crafted_limit",
	"INEXORABLE.cycle", "ASSUME.against", "LIMIT.new", "RESULT.boss", "RESULT.hits", "MANA.supply", "MANA.uptime", "MANA.read", "MANA.lost", "EMPOWER.blend", "AMBUSH.every", "AMBUSH.effect_ways", "CHECK.gives_rage" }) do
	local code = source:match("\n(function " .. name:gsub("%.", "%%.") .. "%(.-\nend)\n")
	-- `effect_ways` nhớ kết quả trong một biến ở ngoài hàm.
	assert(loadstring("local effectWays = {}\n" .. assert(code, "không thấy hàm " .. name), name))()
end

local failed = 0
local function same(what, got, want)
	if math.abs(got - want) > 0.005 then
		failed = failed + 1
		print(("SAI %s: ra %.3f, đúng ra %.3f"):format(what, got, want))
	end
end

-- Eclipse: 3 giây đầu không mất gì, rồi mỗi giây mất 8, 16, 24... Darkness.
local eclipse = { grace = 3, drain = 8, more = 1 }
same("Eclipse, 42 Darkness (mất 8 + 16, còn 18 trong giây mất 24)", AMBUSH.eclipse_seconds(eclipse, 42), 5.75)
same("Eclipse, 24 Darkness (hết đúng sau hai giây)", AMBUSH.eclipse_seconds(eclipse, 24), 5)
same("Eclipse, 4 Darkness (hết trong giây đầu)", AMBUSH.eclipse_seconds(eclipse, 4), 3.5)
-- mức app chọn: số ví dụ để kiểm công thức, app không dùng.
same("Eclipse, mức mất không tăng", AMBUSH.eclipse_seconds({ grace = 3, drain = 8, more = 0 }, 40), 8)

-- Bao lâu đủ 100 Glory để bật lại, mỗi Darkness nhận được cho 1 Glory.
local function again(most, gain, cooldown, regen) return 100 / (AMBUSH.refill(most, gain, cooldown, regen) / cooldown) end
same("Bật lại khi Darkness đầy trước lúc skill hồi xong (10 + 27, chỉ giữ được 30)", again(30, 10, 9, 3), 30)
same("Bật lại khi Darkness chưa đầy", again(42, 10, 6.435, 3), 21.96)
same("Bật lại khi không tự hồi", again(30, 10, 9, 0), 90)

-- Hồi chiêu của skill vào Stealth dừng trong lúc đang Stealth: mỗi lần lâu hơn hồi chiêu một nhịp đánh.
same("Shroud hồi 9 giây, đánh 2 nhát mỗi giây", AMBUSH.every(9, 2), 9.5)
same("Hồi chiêu ngắn hơn lúc bấm skill thì tính lúc bấm", AMBUSH.every(0.1, 4), AMBUSH.ENTER + 0.25)
same("PoB không cho tốc độ đánh", AMBUSH.every(9, 0), 19)

-- Skill lấy Darkness từ quái bằng cách nào. mức app chọn: số ví dụ để kiểm luật.
local function ways(what, stat, description, wantImpale, wantConsume)
	local impale, consume = AMBUSH.effect_ways({ description = description, statSets = { { stats = { stat } } } })
	if (impale or false) ~= wantImpale or (consume or false) ~= wantConsume then
		failed = failed + 1
		print(("SAI %s: ra %s, %s"):format(what, tostring(impale), tostring(consume)))
	end
end
ways("Whirling Blades gây Impale", "inflict_impale_X_times_on_hit", "", true, false)
ways("Rút Impale không phải gây Impale", "extract_up_to_X_additional_impale_stacks_on_hit", "", false, false)
ways("Shadow Extraction tiêu Engulfed", "base_consume_engulfed_in_darkness_on_hit", "", false, true)
ways("Blade of Night chỉ gây Engulfed", "base_melee_dash_range", "Cleave with your dagger, Triggering Grasp of Darkness on enemies Hit.", false, false)

-- Dòng cho Rage. nguồn: chữ trong codex/supports.json, passives.json, skills.json, bases.json
for line, want in pairs({
	["Gain 1 Rage on Melee Hit"] = true, ["Gain 3 Rage when Hit by an Enemy"] = true, ["Gain (1-2) Rage when Hit by an Enemy"] = true,
	["Supported Skills grant 3 Rage on Melee Hit"] = true, ["Supported Skills grant 6 Rage on Hitting a Bleeding enemy"] = true,
	["Regenerate 6% of your maximum Rage per second"] = true, ["Regenerate 5 Rage per second"] = true, ["Buff grants 5 Rage regenerated per second"] = true,
	["Notable Passive Skills in Radius also grant Gain 1 Rage on Melee Hit"] = true, ["Warcries grant (1-2) Rage per 5 Power of Enemies in range"] = true,
	["Every Rage also grants 1% increased Armour"] = false, ["+5 to Maximum Rage"] = false, ["Cannot gain Rage while using this Skill"] = false,
	["Allies in your Presence Regenerate 5 Rage per second if you have gained Rage Recently"] = false,
	["Regenerate 1 Rage per second per 4 Rage spent Recently"] = false, ["Supported Skills grant Rage equal to 100% of Darkness Consumed"] = false,
	["4% chance that if you would gain Rage on Hit, you instead gain up to your maximum Rage"] = false,
}) do same("Dòng Rage: " .. line, CHECK.gives_rage(line) and 1 or 0, want and 1 or 0) end

-- Kháng của boss. Loại nào trong PoB cũng cùng mức chung, để boss thường không có kháng cao hơn Pinnacle.
local function resist(what, kind, boss, element, want)
	local got = ASSUME.enemy_resist(kind, boss, element)
	if got ~= want then
		failed = failed + 1
		print(("SAI %s: ra %s, đúng ra %s"):format(what, tostring(got), tostring(want)))
	end
end
-- mức app chọn: số ví dụ để kiểm luật, không phải số của boss nào.
local known = { name = "A", resist = { fire = 45, cold = -15, lightning = 0, chaos = 5 } }
for _, kind in ipairs({ "Boss", "Pinnacle", "Uber" }) do
	resist("Chưa chọn boss, " .. kind, kind, nil, "fire", ASSUME.BOSS_RESIST)
	resist("Chưa chọn boss, Chaos theo PoB, " .. kind, kind, nil, "chaos", nil)
	resist("Boss đã chọn, Cold âm, " .. kind, kind, known, "cold", -15)
	resist("Boss đã chọn, Lightning 0, " .. kind, kind, known, "lightning", 0)
	resist("Boss đã chọn, Chaos, " .. kind, kind, known, "chaos", 5)
	resist("Boss chưa có số thì theo mức chung, " .. kind, kind, { name = "B" }, "fire", ASSUME.BOSS_RESIST)
end
resist("Quái thường không bị đặt kháng của boss", "None", nil, "fire", nil)
local function typed(what, input, want)
	local got = {}
	for _, element in ipairs({ "fire", "cold", "lightning", "chaos" }) do if ASSUME.typed(input)[element] then got[#got + 1] = element end end
	if table.concat(got, " ") ~= want then
		failed = failed + 1
		print(("SAI %s: ra '%s', đúng ra '%s'"):format(what, table.concat(got, " "), want))
	end
end
local ours = ASSUME.BOSS_RESIST
typed("Không nhập gì", {}, "")
typed("Chỉ nhập Fire 0", { enemyFireResist = 0 }, "fire")
typed("Build app dựng ghi sẵn mức chung", { enemyFireResist = ours, enemyColdResist = ours, enemyLightningResist = ours }, "")
typed("Đổi một hệ của build app dựng", { enemyFireResist = ours, enemyColdResist = 40, enemyLightningResist = ours }, "fire cold lightning")

-- Purple Flame: mỗi ngọn còn tác dụng 8 giây.
same("Lửa, không có gì thêm", ASSUME.flames_held(1600, 0, 0), 5)
same("Lửa, 35% từ support và 20% từ cây", ASSUME.flames_held(1600, 55, 0), 7.75)
same("Lửa, 20% nhặt một tính hai", ASSUME.flames_held(1600, 0, 20), 6)
same("Lửa, tối đa 10 ngọn", ASSUME.flames_held(800, 50, 20), 10)

-- Shade lặp lại đòn Ambush, trừ khi support gắn vào skill chính thêm điều kiện dùng. `effectList` giả đúng hình của PoB.
SkillType = { HasUsageCondition = 1, Melee = 2 }
local inst = { gemData = { grantedEffect = { id = "Assault" } } }
local function support(name, adds) return { grantedEffect = { name = name, support = true, addSkillTypes = adds } } end
local function shades(count, supports, owner)
	local main = { srcInstance = owner or inst, grantedEffect = { id = "Assault", skillTypes = {} } }
	return AMBUSH.echoes({ player = { activeSkillList = { { activeEffect = main, effectList = { main, unpack(supports) } } } } }, { shades = count, inst = inst })
end
same("Shade, support thường", shades(1, { support("Rapid Attacks", { 2 }) }), 1)
same("Shade, Hit and Run đứng sau support thường", shades(1, { support("Rapid Attacks", {}), support("Hit and Run", { 1 }) }), 0)
same("Shade, Hit and Run gắn ở skill khác", shades(1, { support("Hit and Run", { 1 }) }, {}), 1)
same("Shade, skill vào Stealth không để lại Shade", shades(0, {}), 0)

-- Đường chắc chắn vào Stealth đứng trước, rồi mới tới hồi chiêu ngắn hơn.
local function first(a, b) return AMBUSH.better(a, b) and 1 or 0 end
local shroud, step, stalker = { cooldown = 9, unsure = false }, { cooldown = 4, unsure = true }, { cooldown = 7, unsure = false }
same("Shroud trước Shadowstep", first(shroud, step), 1)
same("Shadowstep không thay Shroud", first(step, shroud), 0)
same("Hai đường chắc chắn thì hồi chiêu ngắn hơn", first(stalker, shroud), 1)

-- Mức phạt kháng theo khu: đúng bảng trong từ điển.
local codex = assert(io.open("crates/buildgen/data/codex/formulas.json"))
local steps = assert(codex:read("*a"):match('"resist_penalty_by_area_level": %[(%b[].-)%]%s*,%s*"'), "từ điển không có mức phạt kháng")
codex:close()
local at = 0
for level, value in steps:gmatch("%[(%d+), (%-?%d+)%]") do
	at = at + 1
	same("Mốc phạt kháng thứ " .. at, ASSUME.PENALTY[at] and ASSUME.PENALTY[at][1] or -1, tonumber(level))
	same("Mức phạt kháng thứ " .. at, ASSUME.PENALTY[at] and ASSUME.PENALTY[at][2] or 1, tonumber(value))
end
same("Số mốc phạt kháng", #ASSUME.PENALTY, at)
local function penalty(level, chosen) return (ASSUME.player_penalty({ resistancePenalty = chosen }, level)) end
same("Khu level 40", penalty(40), -20)
same("Khu level 40, PoB để mặc định", penalty(40, -60), -20)
same("Khu level 40, người chơi chọn Act 1", penalty(40, 0), 0)
same("Khu level 72", penalty(72, -60), -60)
-- Khu cuối Act 3 và Act 5: chưa rõ tính theo level hay theo Act. Phải nói ra, và nêu mức còn lại.
for _, x in ipairs({ { 44 }, { 45, -20 }, { 46, -20 }, { 47 }, { 59 }, { 60, -40 }, { 61 } }) do
	same("Chưa rõ ở khu level " .. x[1], ASSUME.penalty({}, x[1]).unsure or 1, x[2] or 1)
end
same("Mức kế tiếp sau khu level 40", ASSUME.penalty({}, 40).next, -30)
same("Endgame thì không có gì để nói", ASSUME.penalty({}, 65) and 1 or 0, 0)
-- mức app chọn: số ví dụ để kiểm luật.
same("Người chơi tự chọn thì không phải giả định", ASSUME.penalty({ resistancePenalty = -10 }, 40) and 1 or 0, 0)

-- Craft: số chỗ prefix, suffix và số dòng Crafted của món.
local function room(what, kind, rarity, lists, prefix, suffix, crafted)
	local item = { base = { type = kind } }
	for list, lines in pairs(lists) do
		item[list] = {}
		for i, l in ipairs(lines) do item[list][i] = { line = l } end
	end
	local most = CRAFT.limits(item, rarity)
	same(what .. ", prefix", most.Prefix, prefix)
	same(what .. ", suffix", most.Suffix, suffix)
	same(what .. ", Crafted", CRAFT.crafted_limit(item), crafted or 1)
end
room("Nhẫn Rare", "Ring", "RARE", {}, 3, 3)
room("Nhẫn Magic", "Ring", "MAGIC", {}, 1, 1)
room("Jewel Rare", "Jewel", "RARE", {}, 2, 2)
room("Jewel có Potent Liquid Contempt", "Jewel", "RARE", { explicitModLines = { "+1 Prefix Modifier allowed" } }, 3, 2)
room("Dusk Ring", "Ring", "RARE", { implicitModLines = { "+1 Prefix Modifier allowed", "-1 Suffix Modifier allowed" } }, 4, 2)
room("Tenebrous Ring Magic", "Ring", "MAGIC", { implicitModLines = { "-2 Prefix Modifiers allowed", "+2 Suffix Modifiers allowed" } }, 0, 3)
room("Serle's Triumph và Astrid's Creativity", "Gloves", "RARE",
	{ runeModLines = { "+1 Suffix Modifier allowed", "Can have 1 additional Crafted Modifier" } }, 3, 4, 2)

-- Đòn Empowered theo nhịp: cost 26, giảm còn 19 ở 1 trên 10 đòn. Trường giống nhau, vô cực và trường chỉ có ở một lần tính thì giữ nguyên.
local off = { ManaCost = 26, Life = 2000, Time = math.huge, Only = 5 }
EMPOWER.blend({ ManaCost = 19, Life = 2000, Time = 3 }, off, 0.1) -- mức app chọn: số tự đặt để thử công thức
same("Empowered theo nhịp, cost", off.ManaCost, 25.3)
same("Empowered theo nhịp, trường không đổi", off.Life, 2000)
same("Empowered theo nhịp, vô cực", off.Time == math.huge and 1 or 0, 1)
same("Empowered theo nhịp, trường riêng", off.Only, 5)
off = { ManaCost = 26 }
EMPOWER.blend({ ManaCost = 19 }, off, 0) -- mức app chọn: số tự đặt để thử công thức
same("Không có tỉ lệ thì không cộng", off.ManaCost, 26)

-- Mana: build Stealth lưu ngày 24/12/2026 tốn 133,11, tự hồi 45,6 và leech 3,4 mỗi giây.
local function mana(cost, regen, leech) return { ManaPerSecondCost = cost, ManaRegenRecovery = regen, ManaLeechGainRate = leech } end
local stealth = MANA.read(mana(133.11, 45.6, 3.4))
same("Mana, không uống flask", stealth.bare, 0.368)
same("Mana, uống flask đều", stealth.uptime, 0.669)
same("Mana, skill không tốn", MANA.uptime(mana(0, 0, 0), 0), 1)
same("Mana, thừa thì vẫn là 1", MANA.uptime(mana(10, 50, 0), 0), 1)
-- Đủ hay thiếu trong luật giữ phải trùng với hai mức hiện trên màn hình.
local function lost(a, b) return MANA.lost(a, b) and 1 or 0 end
same("Đủ khi không uống, thành phải uống", lost(mana(40, 45, 0), mana(60, 45, 0)), 1)
same("Đủ nhờ flask, thành thiếu cả khi uống", lost(mana(60, 45, 0), mana(100, 45, 0)), 1)
same("Đang thiếu sẵn cả hai mức", lost(mana(133, 45, 0), mana(150, 45, 0)), 0)
same("Vẫn đủ nhờ flask", lost(mana(60, 45, 0), mana(70, 45, 0)), 0)
same("Leech bù phần hồi mất đi", lost(mana(40, 45, 0), mana(40, 20, 25)), 0)
-- Không nơi nào ngoài `MANA` tự tính lại: tên trường của PoB chỉ được đọc trong hàm của nó (`GUARD_KEYS` chỉ chép tên).
for field, times in pairs({ ManaPerSecondCost = 2, ManaRegenRecovery = 1, ManaLeechGainRate = 1 }) do
	local _, seen = source:gsub("o%." .. field .. "%f[%W]", "")
	same("số nơi đọc " .. field, seen, times)
end

-- Inexorable Critical: số đúng tính riêng bằng chuỗi đòn (giữ tỉ lệ còn chưa chí mạng sau từng đòn), không dùng hàm của app.
-- `rate`, `cap`: % tăng tỉ lệ chí mạng mỗi giây và mức tối đa của viên thường (10, 100) và Avowed (40, 200).
-- nguồn: codex/supports.json, Inexorable Critical, Avowed Inexorable Critical
local function ramp(what, every, base, rate, cap, inc, less, seconds)
	local r = INEXORABLE.cycle(every, { rate = rate, cap = cap }, { rate = -10, cap = -50 }, function(g) return math.min(1, base * (1 + g / 100)) end)
	same(what .. ", tăng tỉ lệ", r.inc, inc)
	same(what .. ", giảm thưởng ở đòn chí mạng", r.less, -less)
	same(what .. ", số giây giữa hai lần chí mạng", r.seconds, seconds)
end
-- mức app chọn: số ví dụ để kiểm công thức.
ramp("Đánh 1 lần mỗi giây, chí mạng gốc 10%", 1, 0.1, 40, 200, 123.6106, 35.223, 4.4721)
ramp("Đánh 2 lần mỗi giây, chí mạng gốc 5%, viên thường", 0.5, 0.05, 10, 100, 47.6384, 37.7014, 6.7733)
ramp("Đánh 2 giây một lần, chí mạng gốc 50%", 2, 0.5, 40, 200, 87.2727, 22, 2.2)
ramp("Đánh 5 lần mỗi giây, chí mạng gốc 40%", 0.2, 0.4, 40, 200, 3.8819, 1.3174, 0.4813)
-- nguồn: như trên, viên Avowed
local never = INEXORABLE.cycle(1, { rate = 40, cap = 200 }, { rate = -10, cap = -50 }, function() return 0 end)
same("Không bao giờ chí mạng thì giữ mức tối đa", never.inc, 200)

-- Lỗi giữa lúc đo không được để lại boss, mức kháng mặc định của PoB hay build dở dang cho lần sau.
ASSUME.enemy, ASSUME.raw, loadedXml = nil, false, "build"
local fine = pcall(ASSUME.against, { name = "A" }, function() ASSUME.raw = true error("x") end)
same("Lỗi vẫn được báo ra", fine and 1 or 0, 0)
same("Lỗi giữa lúc đo: về lại mức của app", ASSUME.raw and 1 or 0, 0)
same("Lỗi giữa lúc đo: bỏ boss đã chọn", ASSUME.enemy and 1 or 0, 0)
same("Lỗi giữa lúc đo: lần sau nạp lại build", loadedXml and 1 or 0, 0)

-- Mức trần của Cố vấn: chưa chạm thì không báo gì, chạm thì ghi mỗi bước dở đúng một lần.
do
	local real, now = os.clock, 100
	os.clock = function() return now end
	local limit = LIMIT.new(120) -- mức app chọn: số ví dụ
	same("Mức trần tính từ lúc bắt đầu", limit.at, 220)
	now = 219
	local a, b = limit.run("support", function(x) return x, 7 end, 5)
	same("Chạy bước và trả kết quả của nó", a * 10 + b, 57)
	same("Chưa chạm mức trần", #limit.cut, 0)
	now = 220
	limit.run("passive", function() end)
	limit.over("passive")
	limit.over("aura")
	same("Chạm mức trần: hai bước dở", #limit.cut, 2)
	same("Bước dở đầu tiên là passive", limit.cut[1] == "passive" and 1 or 0, 1)
	os.clock = real
	-- Cố vấn không tự chia giờ: chỉ `LIMIT` được đọc đồng hồ, và không bước nào dừng ở một số lần đổi mà không báo.
	local body = assert(source:match("\nlocal function advise%(req%)\n.-\nend\n"), "không thấy hàm advise")
	same("Cố vấn không đọc đồng hồ", select(2, body:gsub("os%.clock", "")), 0)
	same("Cố vấn lập mức trần một lần", select(2, body:gsub("LIMIT%.new%(", "")), 1)
	local tree = assert(source:match("\nlocal function optimize_tree%(.-\nend\n"), "không thấy hàm optimize_tree")
	same("Đổi passive không giới hạn số lần", select(2, tree:gsub("maxSteps", "")), 0)
end

-- Ba kết quả hiện ra. mức app chọn: số ví dụ để kiểm luật.
do
	local o = { PhysicalMaximumHitTaken = 900, FireMaximumHitTaken = 700, ColdMaximumHitTaken = 700, LightningMaximumHitTaken = 800, ChaosMaximumHitTaken = math.huge }
	local hits, least, lowest = RESULT.hits(o)
	same("Đòn lớn nhất: lấy số thấp nhất", least, 700)
	same("Đòn lớn nhất: nêu cả hai hệ cùng thấp nhất", table.concat(lowest, " ") == "Fire Cold" and 1 or 0, 1)
	same("Đòn lớn nhất: miễn nhiễm Chaos không phải là yếu nhất", hits.Chaos == math.huge and 1 or 0, 1)
	RESULT.dps = function() return 1000 end
	local short = mana(100, 30, 20)
	same("DPS lên boss khi không uống flask: đủ Mana một nửa thời gian", RESULT.boss(short, 0), 500)
	same("DPS lên boss khi uống flask đều", RESULT.boss(short), 1000 * MANA.uptime(short, MANA.FLASK))
	-- Số hiện ra không được dính phần chấm điểm, và phần gửi ra màn hình chỉ lấy ba số ở `RESULT`.
	local shown = assert(source:match("\nfunction RESULT%.dps%(.-\nfunction AIM%.damage%("), "không thấy khối RESULT")
	for _, name in ipairs({ "AIM%.damage%(o", "AIM%.offence", "defence_score%(", "objective%(", "OFF_TYPE", "OFF_STYLE", "MAX_HITS" }) do
		same("Khối RESULT không dùng " .. name, select(2, shown:gsub(name, "")), 0)
	end
	same("Số bầy mỗi phút chỉ lấy qua RESULT.packs", select(2, source:gsub("AIM%.clear%(o%)", "")), 2)
end

if failed > 0 then os.exit(1) end
print("Công thức Lua: đạt")
