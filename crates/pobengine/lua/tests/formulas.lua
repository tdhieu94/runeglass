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
for _, name in ipairs({ "AMBUSH.refill", "AMBUSH.every", "AMBUSH.effect_ways", "CHECK.gives_rage", "AMBUSH.eclipse_seconds", "AMBUSH.added_condition", "AMBUSH.echoes", "AMBUSH.better", "ASSUME.flames_held", "ASSUME.enemy_resist", "ASSUME.typed", "MANA.supply", "MANA.uptime", "MANA.read", "MANA.lost", "EMPOWER.blend" }) do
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

if failed > 0 then os.exit(1) end
print("Công thức Lua: đạt")
