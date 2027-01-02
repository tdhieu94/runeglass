-- Kiểm các công thức thuần số và luật không cần đo trong runeglass_pob.lua mà không cần Path of Building. Chạy từ gốc repo, trong CI ở knowledge.yml:
--   lua5.1 crates/pobengine/lua/tests/formulas.lua
-- Hàm được cắt nguyên văn từ file thật rồi chạy, nên sửa công thức sai thì kiểm tra này đỏ.
local file = assert(io.open("crates/pobengine/lua/runeglass_pob.lua"))
local source = file:read("*a"):gsub("\r\n", "\n")
file:close()

AMBUSH = { ENTER = tonumber((assert(source:match("ENTER = ([%d%.]+),"), "không thấy ENTER"))) }
CHECK = {}
MANA = {}
DRINK = assert(loadstring("return " .. assert(source:match("\nDRINK = (%b{})\n"), "không thấy DRINK")))()
MANA.TICKS = assert(loadstring("return " .. assert(source:match("\nMANA%.TICKS = (%b{})\n"), "không thấy MANA.TICKS")))()
LIFE = {}
function num(v) return tonumber(v) or 0 end
EMPOWER = {}
ASSUME = { FLAME_SECONDS = tonumber((assert(source:match("\n\tFLAME_SECONDS = (%d+),"), "không thấy FLAME_SECONDS"))) }
ASSUME.BOSS_RESIST = tonumber((assert(source:match("\n\tBOSS_RESIST = (%d+),"), "không thấy BOSS_RESIST")))
ASSUME.RESISTS = assert(loadstring("return " .. assert(source:match("\n\tRESISTS = (%b{}),"), "không thấy RESISTS")))()
ASSUME.PENALTY = assert(loadstring("return " .. assert(source:match("\n\tPENALTY = (%b{}),"), "không thấy PENALTY")))()
ASSUME.PENALTY_UNSURE = assert(loadstring("return " .. assert(source:match("\n\tPENALTY_UNSURE = (%b{}),"), "không thấy PENALTY_UNSURE")))()
ASSUME.PENALTY_DEFAULT = tonumber((assert(source:match("\n\tPENALTY_DEFAULT = (%-%d+),"), "không thấy PENALTY_DEFAULT")))
CRAFT = {}
USAGE = assert(loadstring("return " .. assert(source:match("\nUSAGE = (%b{})\n"), "không thấy USAGE")))()
SOCKET = {}
FLASK = {}
UPTIME = assert(loadstring("return " .. assert(source:match("\nUPTIME = (%b{})\n"), "không thấy UPTIME")))()
PACE = assert(loadstring("return " .. assert(source:match("\nPACE = (%b{})\n"), "không thấy PACE")))()
FUEL = assert(loadstring("return " .. assert(source:match("\nFUEL = (%b{})\n"), "không thấy FUEL")))()
INEXORABLE = {}
LIMIT = {}
JUDGE = assert(loadstring("return " .. assert(source:match("\nJUDGE = (%b{})\n"), "không thấy JUDGE")))()
JUDGE.FAULTS = assert(loadstring("return " .. assert(source:match("\nJUDGE%.FAULTS = (%b{})\n"), "không thấy JUDGE.FAULTS")))()
TRADE = assert(loadstring("return " .. assert(source:match("\nlocal TRADE = (%b{})\n"), "không thấy TRADE")))()
RESULT = { HITS = assert(loadstring("return " .. assert(source:match("\nRESULT = { HITS = (%b{}) }"), "không thấy RESULT.HITS")))() }
MINION = assert(loadstring("return " .. assert(source:match("\nMINION = (%b{})\n"), "không thấy MINION")))()
TRUST = assert(loadstring("return " .. assert(source:match("\nTRUST = (%b{})\n"), "không thấy TRUST")))()
TRUST.STATES = assert(loadstring("return " .. assert(source:match("\nTRUST%.STATES = (%b{})\n"), "không thấy TRUST.STATES")))()
function sorted_keys(t) local out = {} for k in pairs(t) do out[#out + 1] = k end table.sort(out) return out end
for _, name in ipairs({ "AMBUSH.hit", "TRUST.list", "TRUST.note", "TRUST.start", "TRUST.stop", "TRUST.tested", "TRUST.at", "TRUST.output", "TRUST.anchor", "TRUST.fine", "TRUST.only_packs",
	"TRUST.follow", "TRUST.take", "TRUST.mana_full", "TRUST.probe", "TRUST.effects", "JUDGE.spend", "JUDGE.raise", "JUDGE.anchor", "AMBUSH.refill", "AMBUSH.eclipse_seconds", "AMBUSH.added_condition", "AMBUSH.echoes", "AMBUSH.better", "ASSUME.flames_held", "ASSUME.enemy_resist", "ASSUME.typed",
	"ASSUME.penalty_at", "ASSUME.player_penalty", "ASSUME.penalty", "CRAFT.each_rule", "CRAFT.limits", "CRAFT.crafted_limit",
	"INEXORABLE.cycle", "ASSUME.against", "LIMIT.new", "RESULT.boss", "RESULT.hits", "DRINK.fight", "DRINK.low", "DRINK.read", "DRINK.uses", "DRINK.taken", "DRINK.measure", "DRINK.tell", "MANA.supply", "MANA.cost", "MANA.uptime", "MANA.read", "MANA.lost", "MANA.shield", "EMPOWER.blend", "AMBUSH.every", "AMBUSH.effect_ways", "CHECK.gives_rage",
	"JUDGE.change", "JUDGE.broken", "JUDGE.call", "JUDGE.accept", "JUDGE.helps", "JUDGE.useful", "JUDGE.pick", "JUDGE.sift", "JUDGE.needs_flask", "FUEL.cover", "FUEL.more", "FUEL.marked", "FUEL.activated", "FUEL.activated_map", "FUEL.storm_loss", "FUEL.storm_hold", "FUEL.storm", "FUEL.storm_turns", "FUEL.storm_free", "FUEL.storm_map", "FUEL.storm_dry", "FUEL.storm_roam", "FUEL.storm_helps", "FUEL.spending", "FUEL.roams", "FUEL.hits", "FUEL.due", "FUEL.source", "FUEL.every", "FUEL.shares", "FUEL.shared", "FUEL.calls", "FUEL.storm_held", "FUEL.held", "FUEL.states_of", "FUEL.starved", "FUEL.spec", "PACE.tries", "PACE.free", "PACE.best", "UPTIME.held", "UPTIME.row", "UPTIME.keep", "UPTIME.storms", "UPTIME.inflicts", "UPTIME.plan", "UPTIME.mode", "UPTIME.blend", "UPTIME.share", "UPTIME.combos", "UPTIME.mean", "DRINK.kills", "DRINK.fed", "FLASK.uses", "TRADE.note", "USAGE.kind", "USAGE.of", "USAGE.added", "TRUST.runes", "MANA.install", "MANA.ticks", "LIFE.cost", "LIFE.supply", "LIFE.uptime", "LIFE.read", "LIFE.lost", "LIFE.sustain",
	"MINION.fit", "MINION.share", "MINION.alive", "MINION.present", "MINION.sparks", "MINION.many", "MINION.press", "MINION.doubtful", "USAGE.drop",
	"JUDGE.weigh", "JUDGE.dried", "JUDGE.needs_mana", "JUDGE.reasons", "JUDGE.gains", "TRUST.mana_dry", "TRUST.ticked", "TRADE.costs_life" }) do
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
local function stat(name, key) return { grantedEffect = { name = name, support = true, statSets = { { constantStats = { { key, 30 } } } } } } end
same("Shade, support bắt có Glory", shades(1, { stat("Meginord's Pride", "active_skill_requires_X_glory") }), 0)
same("Shade, Cadence không làm skill thành Conditional", shades(1, { stat("Cadence", "support_measured_speed_disabled_ms") }), 1)

-- Support thêm điều kiện dùng: nhận ra bằng loại skill hoặc hai chỉ số, cùng một viên ở bậc khác là cùng một điều kiện.
do
	local function on(...) return USAGE.of({ effectList = { ... } }) end
	local one, two = support("Combo Finisher I", { 1 }), support("Combo Finisher II", { 1 })
	one.grantedEffect.gemFamily, two.grantedEffect.gemFamily = { "ComboFinisher" }, { "ComboFinisher" }
	local function added(what, was, now, want) same("Điều kiện dùng: " .. what, USAGE.added(was, now) and 1 or 0, want) end
	added("support thường", on(), on(support("Rapid Attacks", { 2 })), 0)
	added("Hit and Run", on(), on(support("Hit and Run", { 1 })), 1)
	added("Cadence", on(), on(stat("Cadence", "support_measured_speed_disabled_ms")), 1)
	added("Glory", on(), on(stat("Meginord's Pride", "active_skill_requires_X_glory")), 1)
	added("đã có sẵn thì không phải thêm", on(support("Hit and Run", { 1 })), on(support("Hit and Run", { 1 })), 0)
	added("lên bậc", on(one), on(two), 0)
	added("đổi sang điều kiện khác", on(support("Hit and Run", { 1 })), on(one), 1)
	added("bỏ bớt", on(one), on(), 0)
	-- Đủ các support mà chữ trên gem nói có điều kiện, không thừa. Đọc `lines`, còn Lua đọc loại skill và chỉ số của PoB.
	-- nguồn: codex/supports.json
	local file = assert(io.open("crates/buildgen/data/codex/supports.json"))
	local gems, seen = file:read("*a"), 0
	file:close()
	for gem in gems:gmatch("\n{[^\n]*") do
		local lines, adds = (gem:match('"lines":(%b[])') or ""):lower(), gem:match('"adds":(%b[])') or ""
		local says = lines:find("cannot be used un") or lines:find("become usable after") or lines:find("are unusable for") or lines:find("expend all combo on use")
			or lines:find("supported skills require %d+ %a+ to use")
		local knows = adds:find("HasUsageCondition", 1, true) or adds:find("CanGainGlory", 1, true) or gem:find('"name":"Cadence"', 1, true)
		if (says ~= nil) ~= (knows and true or false) then
			failed = failed + 1
			print("SAI Điều kiện dùng: chữ trên gem và cách nhận khác nhau: " .. (gem:match('"name":"([^"]+)') or "?"))
		end
		seen = seen + (says and 1 or 0)
	end
	-- mức app chọn: 13 là số viên có trong từ điển lúc viết, để chắc là đã đọc được file.
	same("Đọc được các support có điều kiện dùng", seen >= 13 and 1 or 0, 1)
end

-- Rune mới có dòng PoB không đọc được thì ghi vào lý do. nguồn: codex/runes.json, Idol of Thruldana
do
	local lines = { Idol = { "30% increased Magnitude of Poison you inflict", "Poisons you inflict deal Damage 10% slower" }, Old = { "Không đọc được" } }
	local effects, held, known = TRUST.effects, build, understood
	SOCKET.effects = function(_, rune) return { lines[rune] or {} } end
	understood = function(l) return l:find("Magnitude") ~= nil end
	build = { calcsTab = { GetMiscCalculator = function() end }, configTab = { input = {} } }
	TRUST.effects = function(why) return why end
	local item = { BuildRaw = function() end }
	local why = TRUST.runes(TRUST.note(), "Weapon 1", item, { now = { "None", "Old" }, runes = { "Idol", "Old" } })
	same("Rune: dòng chưa tính của rune mới", #why.missing, 1)
	same("Rune: đúng dòng mặt trái", why.missing[1] == lines.Idol[2] and 1 or 0, 1)
	TRUST.effects, build, understood, SOCKET.effects = effects, held, known, nil
end

-- Mức thử không có flask mana bỏ cả hai ô người chơi tự tích, rồi trả lại đúng như cũ.
do
	local seen
	local calcs = { offence = function() end, initEnv = function() end }
	local real, tab = require, { BuildModList = function(self) seen = {} for k, v in pairs(self.configSets[1].input) do seen[k] = v end end }
	require, common = function() return calcs end, { classes = { ConfigTab = tab } }
	MANA.install()
	require = real
	local input = { conditionUsingManaFlask = true, conditionUsedManaFlaskInPast8Sec = true, enemyFireResist = 5 } -- mức app chọn: số ví dụ
	local config = { activeConfigSetId = 1, configSets = { { input = input } } }
	for try, want in pairs({ [0] = 0, [1] = 2 }) do
		DRINK.off.mana = try == 0
		tab.BuildModList(config)
		same("Flask mana ở mức thử " .. try .. ": số ô còn bật", (seen.conditionUsingManaFlask and 1 or 0) + (seen.conditionUsedManaFlaskInPast8Sec and 1 or 0), want)
		same("Thử xong thì ô người chơi tích còn nguyên", input.conditionUsingManaFlask and input.conditionUsedManaFlaskInPast8Sec and seen.enemyFireResist and 1 or 0, 1)
	end
	-- Flask Life cũng vậy. Ô chung "đang có flask chạy" chỉ bỏ khi không còn flask loại khác.
	DRINK.off.mana, DRINK.off.life = false, true
	local function off(ticks, worn)
		build = { itemsTab = { slots = { ["Flask 1"] = { active = worn ~= nil, selItemId = 1 }, ["Flask 2"] = { active = false, selItemId = 1 } }, items = { { base = { flask = worn } } } } }
		local out = MANA.ticks(ticks)
		table.sort(out)
		return table.concat(out, " ")
	end
	local life = "conditionUsedLifeFlaskInPast8Sec conditionUsingLifeFlask"
	same("Không uống flask Life: bỏ cả ô chung", off({ conditionUsingLifeFlask = true }, { life = 1 }) == "conditionUsedLifeFlaskInPast8Sec conditionUsingFlask conditionUsingLifeFlask" and 1 or 0, 1)
	same("Không uống flask Life nhưng còn đeo flask Mana", off({}, { mana = 1 }) == life and 1 or 0, 1)
	same("Không uống flask Life nhưng còn tích flask Mana", off({ conditionUsingManaFlask = true }) == life and 1 or 0, 1)
	DRINK.off.life = false
	same("Mức app chọn thì không bỏ ô nào", #off({}) , 0)
	common, build = nil, nil
end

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

-- Mana: build Stealth lưu ngày 24/12/2026 tốn 133,11, tự hồi 45,6 và leech 3,4 mỗi giây. `flask`: Mana mỗi giây từ flask. mức app chọn: số ví dụ
local function mana(cost, regen, leech, flask) return { ManaPerSecondCost = cost, ManaRegenRecovery = regen, ManaLeechGainRate = leech, FlaskMana = flask or 40 } end
local stealth = MANA.read(mana(133.11, 45.6, 3.4))
same("Mana, không uống flask", stealth.bare, 0.368)
same("Mana, uống flask đều", stealth.uptime, 0.669)
same("Mana, skill không tốn", MANA.uptime(mana(0, 0, 0), true), 1)
same("Mana, thừa thì vẫn là 1", MANA.uptime(mana(10, 50, 0), true), 1)
-- Đủ hay thiếu trong luật giữ phải trùng với hai mức hiện trên màn hình.
local function lost(a, b) return MANA.lost(a, b) and 1 or 0 end
same("Đủ khi không uống, thành phải uống", lost(mana(40, 45, 0), mana(60, 45, 0)), 1)
same("Đủ nhờ flask, thành thiếu cả khi uống", lost(mana(60, 45, 0), mana(100, 45, 0)), 1)
same("Đang thiếu sẵn cả hai mức", lost(mana(133, 45, 0), mana(150, 45, 0)), 0)
same("Vẫn đủ nhờ flask", lost(mana(60, 45, 0), mana(70, 45, 0)), 0)
same("Leech bù phần hồi mất đi", lost(mana(40, 45, 0), mana(40, 20, 25)), 0)
-- Không nơi nào ngoài `MANA` tự tính lại: tên trường của PoB chỉ được đọc trong hàm của nó (`JUDGE.KEEP` chỉ chép tên).
for field, times in pairs({ ManaPerSecondCost = 1, ManaRegenRecovery = 1, ManaLeechGainRate = 1 }) do
	local _, seen = source:gsub("o%." .. field .. "%f[%W]", "")
	same("số nơi đọc " .. field, seen, times)
end

-- Mana và Life từ flask đang đeo, tính tay từ số trên món đồ.
do
	SkillType = SkillType or {}
	SkillType.Grenade, SkillType.Bow, SkillType.Attack = "Grenade", "Bow", "Attack"
	-- nguồn: codex/bases.json, Ultimate Mana Flask 310 trong 3 giây, Transcendent Life Flask 840 trong 4 giây, đều tốn 10 trong 75 charge
	local function flask(kind, base, seconds, more)
		local d = { [kind .. "Base"] = base, duration = seconds, instantPerc = 0, chargesMax = 75, chargesUsed = 10, gainBase = 0, gainInc = 0, gainMod = 1 }
		for k, v in pairs(more or {}) do d[k] = v end
		return { base = { flask = { [kind] = true } }, flaskData = d, explicitModLines = {} }
	end
	local function worn(items, mods, more)
		mods, more = mods or {}, more or {}
		local function sum(_, kind, _, ...)
			local n = 0
			for _, k in ipairs({ ... }) do n = n + (mods[kind .. " " .. k] or 0) end
			return n
		end
		local db = { Sum = sum, More = function(_, _, k) return 1 + (mods["MORE " .. k] or 0) / 100 end, Flag = function(_, _, k) return mods[k] end }
		build = { itemsTab = { slots = { ["Flask 1"] = { selItemId = 1 }, ["Flask 2"] = { selItemId = 2 } }, items = items } }
		local o = {}
		DRINK.measure({ override = more.override, allocNodes = more.nodes or {} }, { output = o, modDB = db, itemList = more.list }, {
			skillTypes = { Grenade = more.grenade, Bow = more.bow, Attack = more.bow },
			skillModList = { Sum = function(_, _, _, k) return more.eats == k and 35 or 0 end },
		})
		return o
	end
	-- nguồn: file build Stealth của chủ dự án ngày 24/12/2026: flask Mana +67% lượng hồi; flask Life +57%, thắt lưng 32% và passive 30% Life từ flask.
	local mine = { flask("life", 840 * 1.57, 4), flask("mana", 310 * 1.67, 3) }
	local o = worn(mine, { ["INC FlaskLifeRecovery"] = 62, ["INC FlaskManaRecoveryRate"] = 33 })
	same("Flask Mana: 517,7 mỗi lần, 7 lần trong 120 giây", o.FlaskMana, 310 * 1.67 * 7 / 120)
	same("Flask Life: 2136,5 mỗi lần, 7 lần trong 120 giây", o.FlaskLife, 840 * 1.57 * 1.62 * 7 / 120)
	local m = DRINK.tell(o, "mana", {})
	same("Nói rõ uống mấy lần", m.uses, 7)
	same("Nói rõ mỗi lần hồi bao nhiêu", m.each, 517.7)
	same("Nói rõ trận dài bao lâu", m.fight, 120)
	-- Tốc độ hồi chỉ làm hồi xong sớm hơn, không thêm Mana; lượng hồi thì có. mức app chọn: 35% là số ví dụ để kiểm công thức, app không dùng.
	same("Dòng tốc độ hồi không thêm Mana", worn(mine).FlaskMana, o.FlaskMana)
	same("Dòng lượng hồi", worn(mine, { ["INC FlaskManaRecovery"] = 35 }).FlaskMana, 517.7 * 1.35 * 7 / 120)
	-- giả định: fight_length
	DRINK.at = 45
	same("Trận 45 giây: vẫn 7 lần", worn(mine).FlaskMana, 517.7 * 7 / 45)
	DRINK.at = 180
	same("Trận 180 giây", worn(mine).FlaskMana, 517.7 * 7 / 180)
	DRINK.at = nil
	-- Không có flask thì bằng 0, không phải một mức đoán.
	local none = worn({})
	same("Không có flask Mana", none.FlaskMana, 0)
	same("Không có flask Life", none.FlaskLife, 0)
	same("Không có flask: uống 0 lần", DRINK.tell(none, "mana", {}).uses, 0)
	same("Chỉ có flask Life thì Mana vẫn là 0", worn({ mine[1] }).FlaskMana, 0)
	none.ManaPerSecondCost, none.ManaRegenRecovery = 100, 30
	same("Không có flask: hai mức bằng nhau", MANA.uptime(none), MANA.uptime(none, true))
	same("Đang xem một flask khác", worn(mine, nil, { override = { repSlotName = "Flask 2", repItem = flask("mana", 100, 3) } }).FlaskMana, 700 / 120)
	same("Tháo flask ra", worn(mine, nil, { override = { repSlotName = "Flask 2" } }).FlaskMana, 0)
	DRINK.off.mana = true
	same("Đang thử không uống flask Mana", worn(mine).FlaskMana, 0)
	DRINK.off.mana = false
	local function uses(mods) return DRINK.tell(worn(mine, mods), "mana", {}).uses end
	-- Charge: tốn ít hơn, tự hồi mỗi giây, có lúc không tốn. mức app chọn: số ví dụ để kiểm công thức, app không dùng.
	same("Tốn ít charge hơn 25%: 7 charge mỗi lần", uses({ ["INC FlaskChargesUsed"] = -25 }), 10)
	same("Thắt lưng hồi 0,6 charge mỗi giây", uses({ ["BASE FlaskChargesGenerated"] = 0.6 }), 14)
	same("20% không tốn charge", uses({ ["BASE FlaskChanceNotConsumeCharges"] = 20 }), 7 / 0.8)
	same("Thừa charge thì mỗi 3 giây uống một lần", uses({ ["BASE FlaskChargesGenerated"] = 50 }), 40)
	-- Không hồi được gì.
	same("Killjoy: flask không hồi Life", worn(mine, nil, { list = { Gloves = { raw = "Killjoy\nFlasks do not recover Life\n" } } }).FlaskLife, 0)
	same("Chỉ hồi Life bằng leech", worn(mine, { CannotRecoverLifeOutsideLeech = true }).FlaskLife, 0)
	same("Grenade dùng hết charge flask Mana", worn(mine, nil, { nodes = { [DRINK.GRENADES] = true }, grenade = true }).FlaskMana, 0)
	same("Có node đó mà không dùng Grenade", worn(mine, nil, { nodes = { [DRINK.GRENADES] = true } }).FlaskMana, o.FlaskMana)
	local eats = worn(mine, nil, { eats = "Multiplier:ManaFlaskMaxChargesPercent" })
	same("Ambrosia tiêu charge flask Mana mỗi đòn", eats.FlaskMana, 0)
	same("Ambrosia không đụng flask Life", eats.FlaskLife, o.FlaskLife / 1.62)
	same("Support tiêu charge flask Life", worn(mine, nil, { eats = "Multiplier:LifeFlaskMaxChargesPercent" }).FlaskLife, 0)
	local quiver = { Quiver = { raw = "The Lethal Draw\nBow Attacks consume 10% of your maximum Life Flask Charges if possible to deal" } }
	same("The Lethal Draw: đòn cung tiêu charge flask Life", worn(mine, nil, { list = quiver, bow = true }).FlaskLife, 0)
	same("The Lethal Draw mà không đánh bằng cung", worn(mine, nil, { list = quiver }).FlaskLife, o.FlaskLife / 1.62)
	build = nil
	-- Màn hình ghi đúng độ dài trận đang tính, và chỉ có một độ dài.
	local shown = assert(io.open("apps/desktop/src/i18n.ts"))
	same("Độ dài trận trên màn hình", tonumber(shown:read("*a"):match("export const FIGHT = (%d+);")), DRINK.FIGHT)
	shown:close()
	same("Quy tắc chọn flask không có độ dài trận riêng", source:find("KILL_CHARGES", 1, true) and 1 or 0, 0)
end

-- Life mất khi đánh. mức app chọn: số ví dụ để kiểm công thức.
do
	local function life(cost, regen, leech, more)
		local o = { LifePerSecondCost = cost, LifeRegenRecovery = regen, LifeLeechGainRate = leech, Life = 2000, FlaskLife = 120 }
		for k, v in pairs(more or {}) do o[k] = v end
		return o
	end
	local short = life(240, 8, 12)
	same("Life, không uống flask", LIFE.uptime(short, true), 20 / 240)
	same("Life, uống flask đều", LIFE.uptime(short), (20 + 120) / 240) -- mức app chọn: số ví dụ
	same("Life, skill không tốn", LIFE.uptime(life(0, 0, 0), true), 1)
	same("Life, tốn theo phần trăm Life tối đa", LIFE.cost(life(10, 0, 0, { LifePercentPerSecondCost = 5 })), 110) -- mức app chọn: số ví dụ
	same("Life, không có flask Life", LIFE.uptime(life(240, 8, 12, { FlaskLife = 0 })), 20 / 240) -- mức app chọn: số ví dụ
	-- Tự cháy 185 mỗi giây không phải giá của skill: hồi coi là 0, không để phần tự cháy làm skill rẻ thành không trả nổi.
	same("Life, build tự mất Life vì nguồn khác", LIFE.uptime(life(16, -185, 0)), 1)
	same("Life, tự cháy mà có leech", LIFE.supply(life(16, -185, 12)), 12)
	-- Phải đủ cả hai: Mana đủ mà Life không trả nổi thì vẫn không đánh liên tục được, và ngược lại.
	same("Đánh được bao lâu: Life là thứ thiếu", LIFE.sustain(short), LIFE.uptime(short))
	same("Đánh được bao lâu: Mana là thứ thiếu", LIFE.sustain(mana(100, 30, 20), true), 0.5)
	local function lost(a, b) return LIFE.lost(a, b) and 1 or 0 end
	same("Đang không tốn Life thành tốn quá mức hồi", lost(life(0, 8, 0), short), 1)
	same("Tốn Life mà tự hồi kịp", lost(life(0, 60, 0), life(50, 60, 0)), 0)
	same("Đang thiếu Life sẵn", lost(life(300, 8, 0), short), 0)
	for field, times in pairs({ LifePerSecondCost = 1, LifePercentPerSecondCost = 1, LifeRegenRecovery = 2, LifeLeechGainRate = 2 }) do
		same("số nơi đọc " .. field, select(2, source:gsub("o%." .. field .. "%f[%W]", "")), times)
	end
	-- Cờ "Life" ở Đánh đổi.
	local c = { o = short, broken = {} }
	TRADE.costs_life(c, life(0, 8, 0))
	same("Đánh đổi: nói rõ là tốn Life", c.broken[1] == "life" and 1 or 0, 1)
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

-- Phần thời gian có một trạng thái. mức app chọn: số ví dụ để kiểm công thức, tính tay ở vế phải.
do
	same("Mỗi giây một đòn, 10% gây, kéo dài 4 giây", UPTIME.share(0.1, 1, 4), 1 - 0.9 ^ 4)
	same("Đòn nào cũng gây, kéo dài nửa nhịp đánh", UPTIME.share(1, 2, 1), 0.5)
	same("Đòn nào cũng gây, kéo dài hơn một nhịp", UPTIME.share(1, 2, 3), 1)
	same("Hai đòn rưỡi trong thời gian kéo dài", UPTIME.share(0.4, 2, 5), 1 - 0.36 * (1 - 0.5 * 0.4))
	same("Không gây được", UPTIME.share(0, 1, 4), 0)
	-- Không có chỗ nhảy: tăng nhịp đánh từng 1% thì phần thời gian không tăng quá 1%.
	local worst, last = 0, nil
	for i = 0, 200 do
		local v = UPTIME.share(0.25, 1.01 ^ (100 - i), 4)
		if last then worst = math.max(worst, v / last - 1) end
		last = v
	end
	same("Tăng nhịp đánh từng 1% thì không có bước nào nhảy quá 1%", worst <= 0.01 + 1e-9 and 1 or 0, 1)
	local function weights(states)
		local out, sum = {}, 0
		for _, c in ipairs(UPTIME.combos(states)) do
			local on = sorted_keys(c.set)
			for i, k in ipairs(on) do if c.set[k] ~= true then on[i] = k .. "=" .. c.set[k] end end
			out[table.concat(on, "+")], sum = c.weight, sum + c.weight
		end
		same("Các tổ hợp cộng lại đủ cả trận", sum, 1)
		return out
	end
	-- Khác sự kiện thì độc lập, cùng sự kiện thì lồng nhau.
	local w = weights({ { var = "a", value = true, share = 0.6, event = "crit" }, { var = "b", value = true, share = 0.5, event = "shock" } })
	same("Độc lập: có cả hai", w["a+b"], 0.3)
	same("Độc lập: không có gì", w[""], 0.2)
	w = weights({ { var = "a", value = true, share = 0.3, event = "crit" }, { var = "b", value = true, share = 0.5, event = "crit" } })
	same("Lồng nhau: có cả hai", w["a+b"], 0.3)
	same("Lồng nhau: chỉ cái dài hơn", w["b"], 0.2)
	same("Lồng nhau: không bao giờ chỉ có cái ngắn", w["a"] or 0, 0)
	w = weights({ { var = "n", value = 2, share = 1, event = "poison" }, { var = "n", value = 3, share = 0.4, event = "poison" } })
	same("Số đếm giữa hai mức: mức cao", w["n=3"], 0.4)
	same("Số đếm giữa hai mức: mức thấp", w["n=2"], 0.6)
	-- mức app chọn: số ví dụ
	local m = UPTIME.mean({ { weight = 0.75, out = { A = 100, H = math.huge, T = { B = 8 }, S = "x" } }, { weight = 0.25, out = { A = 200, H = 50, T = { B = 4 }, S = "y" } } })
	same("Trung bình theo phần thời gian", m.A, 125)
	same("Trung bình cả trong bảng con", m.T.B, 7)
	same("Miễn nhiễm chỉ một phần thời gian thì không phải miễn nhiễm", m.H, 50)
	same("Chữ lấy của tổ hợp nhiều nhất", m.S == "x" and 1 or 0, 1)
end

-- Skill tiêu charge flask: chỉ phần số lần dùng còn charge mới có thưởng. mức app chọn: số ví dụ để kiểm công thức.
do
	local r = { max = 75, gain = 0 }
	local share, times = DRINK.fed(r, 26, 0.5, 120)
	same("75 charge, mỗi lần 26, không tự hồi: hai lần có thưởng", times, 2)
	same("Hai trong 60 lần đánh", share, 2 / 60)
	same("Trận dài gấp đôi thì phần có thưởng còn một nửa", (DRINK.fed(r, 26, 0.5, 240)), 1 / 60)
	-- mức app chọn: số ví dụ
	same("Tự hồi 13 charge mỗi giây là vừa đủ cho mọi lần", (DRINK.fed({ max = 75, gain = 13 }, 26, 0.5, 120)), 1)
	-- mức app chọn: số ví dụ
	same("Không đủ charge cho một lần", (DRINK.fed({ max = 20, gain = 0 }, 26, 0.5, 120)), 0)
end

-- Chọn flask và charm: đánh boss không có charge từ giết quái, chạy map thì có. mức app chọn: số ví dụ để kiểm công thức.
do
	local r = { max = 60, gain = 0.5, used = 20, skip = 0, duration = 4, more = 1.2 }
	RESULT.packs = function() return 12 end
	aim = { clear = 0.3 }
	local u = FLASK.uses(r, {})
	same("Đánh boss: (60 + 0,5 x 120) / 20", u.uses, 6)
	same("Chạy map 12 bầy mỗi phút: thêm 1 charge mỗi giây x 1,2", u.map, math.floor((60 + 1.7 * 120) / 20 + 1e-9))
	same("Số để chấm nằm giữa hai số", u.value, 6 ^ 0.7 * 13 ^ 0.3)
	-- mức app chọn: số ví dụ
	local less = FLASK.uses({ max = 60, gain = 0.5, used = 20, skip = 0, duration = 4, more = 1 }, {})
	same("Bỏ dòng increased Charges gained: chạy map giảm", less.map, 12)
	same("Bỏ dòng increased Charges gained: đánh boss giữ nguyên", less.uses, u.uses)
	aim = { clear = 0 }
	same("Chỉ đánh boss thì chỉ chấm số của boss", FLASK.uses(r, {}).value, 6)
	aim = nil
end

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
	same("DPS lên boss khi không uống flask: đủ Mana một nửa thời gian", RESULT.boss(short, true), 500)
	same("DPS lên boss khi uống flask đều", RESULT.boss(short), 1000 * MANA.uptime(short))
	-- Số hiện ra không được dính phần chấm điểm, và phần gửi ra màn hình chỉ lấy ba số ở `RESULT`.
	local shown = assert(source:match("\nfunction RESULT%.dps%(.-\nfunction AIM%.damage%("), "không thấy khối RESULT")
	for _, name in ipairs({ "AIM%.damage%(o", "AIM%.offence", "defence_score%(", "objective%(", "OFF_TYPE", "OFF_STYLE", "MAX_HITS" }) do
		same("Khối RESULT không dùng " .. name, select(2, shown:gsub(name, "")), 0)
	end
	same("Số bầy mỗi phút chỉ lấy qua RESULT.packs", select(2, source:gsub("AIM%.clear%(o%)", "")), 2)
end

-- Luật nhận thay đổi: ba kết quả tách riêng, không gộp điểm. mức app chọn: số ví dụ để kiểm luật.
do
	local function build(change)
		local m = { boss = 0, packs = 0, leak = 0, hit = 0, lack = 0, spare = 0, drift = 0, targets = 3, area = 1, charms = 2,
			FireResist = 60, ColdResist = 80, LightningResist = 75, SpiritUnreserved = 10, ManaRegenRecovery = 60, ManaLeechGainRate = 0, ManaPerSecondCost = 45 }
		for _, k in ipairs({ "Physical", "Fire", "Cold", "Lightning", "Chaos" }) do m[k] = 0 end
		for k, v in pairs(change or {}) do m[k] = v end
		return m
	end
	local was, up = build(), JUDGE.UP.gear
	local function says(what, change, want, early)
		local got = JUDGE.call(was, build(change), up, early)
		same("Luật: " .. what .. " (ra " .. got .. ")", got == want and 1 or 0, 1)
	end
	local little, much = JUDGE.DOWN / 2, 2 * JUDGE.DOWN
	for _, k in ipairs(JUDGE.RESULTS) do
		says(k .. " tăng rõ", { [k] = 2 * up }, "better")
		says(k .. " tăng chưa rõ", { [k] = up / 2 }, "same")
		says(k .. " giảm quá mức", { [k] = -much }, "worse")
		says(k .. " tăng rõ, mặt khác giảm chút", { [k] = 2 * up, [k == "boss" and "packs" or "boss"] = -little }, "better")
		-- Được nhiều tới đâu cũng không bù ngầm cho mặt bị mất: hỏng ngay khi ai đó gộp điểm trở lại.
		says(k .. " tăng gấp nhiều lần, mặt khác giảm quá mức", { [k] = 3, [k == "boss" and "packs" or "boss"] = -much }, "trade")
	end
	says("găng tay thêm 38% DPS, đòn lớn nhất từ 2486 xuống 2309", { boss = math.log(23099 / 16717), Chaos = math.log(2309 / 2486), hit = math.log(2309 / 2486) }, "trade")
	says("anoint mất 10% DPS, chỉ thêm chặn", { boss = math.log(29746 / 33177), leak = -0.17 }, "worse")
	says("lọt thêm nhiều sát thương qua né và chặn", { boss = 1, leak = 2 * JUDGE.LEAK }, "trade")
	says("cùng miễn nhiễm một hệ", { Chaos = 0, boss = 1 }, "better")
	was.Chaos = math.huge
	says("cùng miễn nhiễm một hệ, vô cực", { Chaos = math.huge, boss = 1 }, "better")
	says("mất miễn nhiễm", { Chaos = 5, boss = 1 }, "trade")
	was = build()
	for name, change in pairs({
		resist = { FireResist = 55 }, attribute = { lack = 5 }, spirit = { SpiritUnreserved = -5 }, mana = { ManaRegenRecovery = 1 }, life = { LifePerSecondCost = 200 },
		aim = { drift = 0.1 }, charm = { charms = 1 }, spare = { spare = -1 }, usage = { usage = { HitAndRun = "Hit and Run" } },
	}) do
		playing = { charms = 2 }
		change.boss = 1
		says("DPS tăng nhiều nhưng phạm điều kiện " .. name, change, "trade")
		same("Luật: nêu đúng điều kiện " .. name, table.concat(JUDGE.broken(was, build(change)), " ") == name and 1 or 0, 1)
		change.boss = 0
		says("không được gì, phạm điều kiện " .. name, change, "worse")
	end
	-- Phòng thử build: nhiều bản dựng cho cùng một chỗ.
	local function left(what, list, want)
		local marks = {}
		for i, change in ipairs(list) do marks[i] = build(change) end
		local got = table.concat(JUDGE.pick(marks), " ")
		same("Chọn bản dựng: " .. what .. " (còn " .. got .. ")", got == want and 1 or 0, 1)
	end
	left("ngang nhau thì giữ cả", { {}, { boss = JUDGE.UP.swap / 2 } }, "1 2")
	left("bản hơn hẳn", { {}, { boss = 1 } }, "2")
	left("được mặt này mất mặt kia thì còn cả hai", { {}, { boss = 1, Chaos = -much } }, "1 2")
	left("mạnh gấp nhiều lần mà thiếu kháng", { {}, { boss = 3, FireResist = 20 } }, "1")
	left("mạnh gấp nhiều lần mà thiếu thuộc tính", { { boss = 3, lack = 20 }, {} }, "2")
	left("mạnh gấp nhiều lần mà không trả nổi Life", { { boss = 3, LifePerSecondCost = 900 }, {} }, "2")
	left("mỗi bản thiếu một thứ", { { lack = 20 }, { FireResist = 20 } }, "1 2")
	left("bớt Spirit trống không phải là lỗi", { { spare = 1 }, { boss = 1 } }, "1 2")
	left("EHP không có tiếng nói", { { TotalEHP = 1 }, { TotalEHP = 1e6 } }, "1 2") -- mức app chọn: số ví dụ
	left("ba bản", { { boss = 3, SpiritUnreserved = -5 }, {}, { packs = 1 } }, "3")
	-- Kho nhận build phải uống flask Mana mới đủ, nhưng gần ngang thì nhường bản không cần flask. mức app chọn: số ví dụ để kiểm luật.
	local weight = 0.6 -- nguồn: Play::weight của lối đánh boss trong crates/buildgen/src/lab.rs
	local function drinks(v) return { boss = math.log(v), strength = weight * math.log(v), weight = weight, ManaRegenRecovery = 30, FlaskMana = 30 } end
	local function free(v) return { boss = math.log(v), strength = weight * math.log(v), weight = weight } end
	left("bản cần flask mạnh gấp 3 lần thì thắng", { drinks(3), free(1) }, "1")
	left("bản cần flask chỉ mạnh hơn 15% thì bản không cần flask thắng", { drinks(1.15), free(1) }, "2")
	left("bản cần flask mạnh hơn 21% thì thắng", { free(1), drinks(1.21) }, "2")
	left("bản cần flask mạnh hơn 25% thì thắng", { drinks(1.25), free(1) }, "1")
	left("uống flask vẫn thiếu Mana thì thua bản đủ", { { boss = 3, strength = 3, weight = weight, ManaRegenRecovery = 10, FlaskMana = 10 }, drinks(1) }, "2")
	left("hai bản đều cần flask thì so như thường", { drinks(1), drinks(1.15) }, "2")
	left("gần ngang nhưng bản không cần flask bị thiếu kháng", { drinks(1.15), { boss = 0, strength = 0, weight = weight, FireResist = 20 } }, "1")
	-- Chỉ phòng thử build nới, Cố vấn cho build của người chơi thì không.
	says("Cố vấn: từ đủ Mana thành phải uống flask", drinks(3), "trade")
	same("Chọn xong thì luật của Cố vấn trở lại như cũ", JUDGE.drinks and 1 or 0, 0)
	-- Mana đỡ đòn mà đánh liên tục thì thiếu Mana: phải đạt luật cả khi Mana đã cạn.
	local function dry(v) return { hit = v, TotalEHP = 1000, Physical = v, Fire = v, Cold = v, Lightning = v, Chaos = v } end
	local full = { hit = 1, Physical = 1, Fire = 1, Cold = 1, Lightning = 1, Chaos = 1 }
	local function short(change, v) change.dry = v and dry(v) or nil return change end
	local function shield(what, change, want, reason)
		says(what, change, want)
		same("Luật: nêu lý do, " .. what, (JUDGE.reasons(was, build(change), up)[1] or "") == reason and 1 or 0, 1)
	end
	was = build(short({}, -1))
	shield("Mana đỡ thêm, đang đủ Mana", full, "better", "")
	shield("Mana đỡ thêm, cạn Mana thì không được gì", short(full, -1), "trade", "mana_dry")
	shield("chịu đòn tốt hơn cả khi cạn Mana", short(full, -0.5), "better", "")
	shield("DPS tăng, phần chịu đòn không đổi", short({ boss = 1 }, -1), "better", "") -- mức app chọn: số ví dụ
	shield("DPS tăng nhưng khi cạn Mana thì yếu đi", short({ boss = 1 }, -1.5), "trade", "mana_dry") -- mức app chọn: số ví dụ
	same("Điểm dư: chỉ được nhờ Mana còn đầy", JUDGE.spend(was, was, build(short(full, -1))) and 1 or 0, 0)
	same("Điểm dư: được cả khi cạn Mana", JUDGE.spend(was, was, build(short(full, -0.5))) and 1 or 0, 1)
	same("Mốc khi cạn Mana giữ mức cao nhất", JUDGE.raise(build(short({}, -0.5)), build(short({}, -0.8))).dry.Fire, -0.5)
	was = build()
	says("kháng thừa trên 75% bớt đi thì không tính là tụt", { boss = 1, ColdResist = 75 }, "better")
	aim = { clear = 0.3 } -- mức app chọn: chỉ cần khác 0
	says("đổi vùng đánh lấy DPS", { boss = 1, area = 0.8 }, "trade")
	aim = { clear = 0 }
	says("chỉ đánh boss thì không giữ vùng đánh", { boss = 1, area = 0.8 }, "better")
	aim, playing = nil, nil
	-- Trước bước trang bị, đòn chịu được chỉ tính là tăng khi hệ thấp nhất tăng; giảm thì hệ nào cũng tính.
	says("gem và passive thêm kháng một hệ không phải yếu nhất", { Fire = 1 }, "same", true)
	says("gem và passive nâng hệ thấp nhất", { Fire = 1, hit = 2 * up }, "better", true)
	says("gem và passive làm giảm một hệ", { boss = 1, Fire = -much }, "trade", true)
	-- Cả chuỗi lời khuyên không bào mòn dần: mốc giữ mức cao nhất từng mặt đã đạt.
	JUDGE.ref = was
	local mark = JUDGE.mark
	JUDGE.mark = function(m) return m end
	-- mức app chọn: mỗi lần mất 80% mức cho phép, hai lần cộng lại thì quá.
	JUDGE.accept(build({ boss = 1, Chaos = -0.8 * JUDGE.DOWN }))
	was = JUDGE.ref
	-- mức app chọn: như trên
	says("lần sau mất thêm một chút nữa thì cộng dồn", { packs = 1, Chaos = -1.6 * JUDGE.DOWN, boss = 1 }, "trade")
	same("Mốc giữ DPS cao nhất", JUDGE.ref.boss, 1)
	same("Mốc không hạ theo đòn chịu được", JUDGE.ref.Chaos, 0)
	-- Thứ bỏ đi mà build không kém (hay còn tốt lên) thì lo việc PoB không đo, không được gọi là yếu.
	-- mức app chọn: số ví dụ, chỉ cần lớn hơn `JUDGE.UP.seen`.
	same("Bỏ đi thì DPS giảm", JUDGE.helps(build(), build({ boss = -0.1 })) and 1 or 0, 1)
	-- mức app chọn: như trên
	same("Bỏ đi thì DPS tăng", JUDGE.helps(build(), build({ boss = 0.1 })) and 1 or 0, 0)
	-- Điểm passive còn dư: có ích ở mặt nào cũng cộng, dù chưa tới mức tăng rõ; giảm quá mức hoặc phạm điều kiện cứng thì không.
	JUDGE.ref = build()
	local function spend(what, change, want)
		change.TotalEHP = change.TotalEHP or 1000 -- mức app chọn: số ví dụ
		same("Điểm dư: " .. what, JUDGE.useful(build({ TotalEHP = 1000 }), build(change)) and 1 or 0, want)
	end
	local bit = JUDGE.UP.seen / 5
	for _, k in ipairs(JUDGE.RESULTS) do
		spend(k .. " tăng một chút", { [k] = bit }, 1)
		spend(k .. " tăng, mặt khác giảm trong mức cho phép", { [k] = bit, [k == "boss" and "packs" or "boss"] = -little }, 1)
		spend(k .. " tăng, mặt khác giảm quá mức", { [k] = 1, [k == "boss" and "packs" or "boss"] = -much }, 0)
	end
	spend("né hoặc chặn thêm một chút", { leak = -bit }, 1)
	spend("chỉ EHP tăng", { TotalEHP = 1010 }, 1) -- mức app chọn: số ví dụ
	spend("không được gì", {}, 0)
	spend("chỉ mất", { boss = -little }, 0)
	spend("phạm điều kiện cứng", { boss = 1, lack = 5 }, 0)
	-- Phần giảm tính từ mức cao nhất đã đạt, nên cộng nhiều điểm liền nhau cũng không bào mòn dần.
	JUDGE.ref = build({ boss = little })
	spend("giảm dần quá mức so với mốc", { packs = 1, boss = -1.5 * little }, 0)
	JUDGE.mark, JUDGE.ref = mark, nil
	-- Đánh đổi: món rare mà luật xếp là đánh đổi thì luôn nêu, dù mặt tăng nằm ngoài ba mặt đang hiện hay mặt mất rất nhiều.
	TRADE.axes, player_snapshot, TRADE.why = function(o) return o end, function(o) return o end, function() end
	local function noted(what, kind, after, win, axis)
		local out = {}
		TRADE.note(out, { kind = kind, o = after }, { dps = 0, clear = 0, hit = 0 }, win)
		same("Đánh đổi: " .. what, (out[1] and out[1].axis or "không nêu") == axis and 1 or 0, 1)
	end
	noted("đồ vừa đủ mức tăng rõ", "rare", { dps = 1.1 * up, clear = 0, hit = -much }, up, "dps")
	noted("đồ chỉ tăng đòn của hệ không thấp nhất", "rare", { dps = -much, clear = up / 2, hit = 0 }, up, "hit")
	noted("đồ mất nhiều một mặt", "rare", { dps = 1, clear = 2 * TRADE.LOSE, hit = 0 }, up, "dps") -- mức app chọn: số ví dụ
	noted("anoint tăng chưa đủ", "anoint", { dps = TRADE.WIN / 2, clear = 0, hit = -much }, TRADE.WIN, "không nêu") -- mức app chọn: số ví dụ
	noted("anoint mất quá nhiều", "anoint", { dps = 1, clear = 2 * TRADE.LOSE, hit = 0 }, TRADE.WIN, "không nêu") -- mức app chọn: số ví dụ
	same("Mức giảm cho phép không quá mức tăng nhỏ nhất khi đổi thứ khác", JUDGE.DOWN <= JUDGE.UP.swap and 1 or 0, 1)
	-- Điểm gộp chỉ để dò và xếp thứ tự: luật không được đọc nó.
	for _, name in ipairs({ "change", "broken", "call", "ok", "accept", "helps", "useful", "spend", "raise" }) do
		local code = assert(source:match("\nfunction JUDGE%." .. name .. "%(.-\nend\n"), name)
		same("JUDGE." .. name .. " không dùng điểm gộp", select(2, code:gsub("objective", "")) + select(2, code:gsub("defence_score", "")) + select(2, code:gsub("AIM%.offence", "")), 0)
	end
end

-- Mức tin của câu khuyên. Khoảng thử phải đúng như sổ giả định.
do
	local held = assert(io.open("tools/knowledge/sources.json"))
	local ledger, seen = held:read("*a"), 0
	held:close()
	for id, low, high in ledger:gmatch('{"id": "([%w_]+)",[^\n]-"range": {"low": (%d+), "high": (%d+), "why": "[^"]+"}') do
		seen = seen + 1
		local at
		for _, x in ipairs(TRUST.RANGES) do if x.id == id then at = x end end
		same("Khoảng thử của " .. id .. " như trong sổ", at and at.low == tonumber(low) and at.high == tonumber(high) and 1 or 0, 1)
	end
	same("Khoảng thử nào cũng có trong sổ", seen, #TRUST.RANGES)

	-- Một build giả: DPS và số bầy phụ thuộc thẳng vào từng giả định. mức app chọn: số ví dụ để kiểm luật.
	local level, mark, split = { flask = 1, fight = 120, resist = 11 }, JUDGE.mark, AIM and AIM.split
	local pob, built = 11, 0
	AIM = AIM or {}
	AIM.split = function() return {}, 0, 0 end
	aim = { clear = 0 }
	local function outcome(o) return { shield = o.shield, boss = o.boss + (o.flask or 0) * level.flask + (o.long or 0) * (level.fight - 120) + (o.resist or 0) * (o.at or pob) / 11, packs = o.packs or 0 } end
	JUDGE.mark = function(o)
		local m = { hit = 0, leak = 0, lack = 0, spare = 0, drift = 0, targets = 3, area = 1, charms = 0, TotalEHP = 1000,
			FireResist = 75, ColdResist = 75, LightningResist = 75, SpiritUnreserved = 0, ManaRegenRecovery = 60, ManaLeechGainRate = 0, ManaPerSecondCost = 45 }
		for _, k in ipairs(JUDGE.RESULTS) do m[k] = 0 end -- mức app chọn: số ví dụ
		for k, v in pairs(outcome(o)) do m[k] = v end
		return m
	end
	local now = { boss = 0 }
	build = { configTab = { BuildModList = function() pob, built = level.resist, built + 1 end }, calcsTab = {} }
	function build.calcsTab:GetMiscCalculator()
		-- Như PoB: hàm thì tính lại theo mức đang đặt, còn số đi kèm là số giữ từ lần dựng build trước.
		local function at(level)
			local o = { at = level }
			for k, v in pairs(now) do o[k] = v end
			return o
		end
		return function() return at(pob) end, at(11)
	end
	playing = { charms = 0 }
	TRUST.knob = function(id)
		if id == "mana_flask" then return 1, function(v) level.flask = v end end
		if id == "fight_length" then return 120, function(v) level.fight = v end end
		if id == "boss_resist" then return 11, function(v) level.resist = v end end
	end
	local function flips(why)
		local out = {}
		for _, f in ipairs(why.flips) do out[#out + 1] = f.id .. "=" .. f.value .. (f.other and " " .. f.other or "") end
		return table.concat(out, ", ")
	end
	local function says(what, got, want) same("Mức tin: " .. what .. " (ra \"" .. got .. "\")", got == want and 1 or 0, 1) end
	TRUST.start()
	JUDGE.anchor(now)
	same("Chỉ thử giả định có trong build, hai đầu mỗi cái (flask Mana chỉ còn đầu không uống)", #TRUST.ends, 5)
	local last
	local function accept(o, least)
		now = o
		JUDGE.accept(o, least or JUDGE.UP.add)
		last = TRUST.take()
		return last
	end
	says("không dựa vào giả định nào", flips(accept({ boss = 0.1 })), "")
	says("mất phần được khi không uống flask", flips(accept({ boss = 0.1, flask = 0.1 })), "mana_flask=0")
	says("câu sau không bị trách lây", flips(accept({ boss = 0.2, flask = 0.1 })), "")
	says("phần Path of Building phải tính lại", flips(accept({ boss = 0.2, flask = 0.1, resist = 0.1 })), "boss_resist=0")
	TRUST.rivals = { [1] = { name = "Lifetap", limits = { "dòng chưa tính" } } }
	says("ở một đầu app chọn support khác", flips(accept({ boss = 0.3, flask = 0.1, resist = 0.1 })), "mana_flask=0 Lifetap")
	same("Kèm dòng chưa tính của support khác", #last.flips[1].limits, 1)
	says("support khác chỉ tính cho đúng câu đó", flips(accept({ boss = 0.4, flask = 0.1, resist = 0.1 })), "")
	says("điểm passive còn dư: có ích một chút là đủ", flips(accept({ boss = 0.401, flask = 0.1, resist = 0.1 }, "spend")), "")
	says("chỉ tăng số bầy thì dựa vào số quái trúng mỗi đòn", table.concat(accept({ boss = 0.401, flask = 0.1, resist = 0.1, packs = 0.1 }).rests), "pack_hits")
	says("tăng cả DPS thì không", table.concat(accept({ boss = 0.5, flask = 0.1, resist = 0.1, packs = 0.2 }).rests), "") -- mức app chọn: số ví dụ
	-- Mana đỡ đòn thay Life. mức app chọn: số ví dụ
	says("Mana đỡ thêm, thiếu Mana thì mất phần được", table.concat(accept({ boss = 0.5, flask = 0.2, resist = 0.1, packs = 0.2, shield = 500 }).rests), "mana_full")
	says("Mana đỡ thêm mà vẫn được khi thiếu Mana", table.concat(accept({ boss = 0.6, flask = 0.2, resist = 0.1, packs = 0.2, shield = 900 }).rests), "")
	says("mất phần được khi thiếu Mana nhưng Mana không đỡ thêm", table.concat(accept({ boss = 0.6, flask = 0.3, resist = 0.1, packs = 0.2, shield = 900 }).rests), "")
	same("Phần Mana đỡ lấy hệ được đỡ nhiều nhất", MANA.shield({ LifeRecoverable = 1000, FireManaEffectiveLife = 1300, ChaosManaEffectiveLife = 1100 }), 300)
	-- Đánh đổi chỉ đứng được nhờ Mana còn đầy: nói thẳng, không liệt kê từng mức flask đã thử.
	local why = TRUST.note()
	why.rests[1], why.flips[1], why.flips[2] = "mana_full", { id = "mana_flask", value = 0 }, { id = "boss_resist", value = 0 }
	TRUST.mana_dry(why, { hit = 0, dry = { hit = -1 } }, { hit = 1, dry = { hit = -1 } }, function(a, b) return b.hit > a.hit end) -- mức app chọn: số ví dụ
	says("Mana cạn ở chính mức app chọn", table.concat(why.rests, " ") .. " " .. flips(why), "mana_dry boss_resist=0")
	-- Ô đang tích sẵn trong Path of Building.
	build.configTab.input = { conditionEnemyChilled = true, conditionEnemyIgnited = true }
	TRUST.made = { conditionEnemyIgnited = true }
	local function ticked(line) return table.concat(TRUST.ticked(TRUST.note(), { line }).ticked, " ") end
	says("rune cần Chill, build không tự gây ra", ticked("Adds 19 to 28 Cold Damage against Chilled Enemies"), "Chilled")
	says("rune cần Ignite, build tự gây ra được", ticked("Adds 23 to 34 Fire Damage to Attacks against Ignited Enemies"), "")
	says("rune cần Shock, ô không tích", ticked("Adds 1 to 60 Lightning Damage against Shocked Enemies"), "")
	says("rune không cần quái dính gì", ticked("Cannot be Chilled"), "")
	TRUST.made = nil
	-- mức app chọn: số ví dụ
	same("Không có dòng nào thì Mana không đỡ", MANA.shield({ LifeRecoverable = 1000, FireManaEffectiveLife = 1000 }), 0)
	says("lấy rồi thì không còn ghi chú cũ", TRUST.take() and "còn" or "hết", "hết")
	now = { boss = 0 }
	says("đo thử một món", flips(TRUST.probe({ boss = 0 }, { boss = 0, flask = 0.1 }, function() return { boss = 0, flask = 0.1 } end, function(a, b) return b.boss - a.boss > 0.01 end)), "mana_flask=0") -- mức app chọn: số ví dụ
	-- Trận 120 giây thì có lợi như nhau; `long` là phần lợi chỉ có khi trận dài hơn (hoặc ngắn hơn) 120 giây. mức app chọn: số ví dụ
	local function lasts(long)
		return flips(TRUST.probe({ boss = 0 }, { boss = 0.1, long = long }, function() return { boss = 0.1, long = long } end, function(a, b) return b.boss - a.boss > 0.01 end))
	end
	says("chỉ đúng với trận dài", lasts(0.002), "fight_length=45")
	says("chỉ đúng với trận ngắn", lasts(-0.002), "fight_length=180")
	says("trận dài ngắn đều đúng", lasts(0), "")
	same("Thử xong về lại mức của app", level.flask == 1 and level.fight == 120 and level.resist == 11 and pob == 11 and 1 or 0, 1)
	local fine = pcall(TRUST.at, TRUST.ends[1], function() error("x") end)
	same("Lỗi giữa lúc thử: vẫn báo lỗi, và về lại mức của app", not fine and level.flask == 1 and 1 or 0, 1)
	local tested = TRUST.tested()
	same("Ghi đúng khoảng đã thử", #tested == 3 and tested[1].low == 0 and tested[1].high == 1 and tested[1].chosen == 1 and tested[2].low == 45 and tested[2].high == 180 and 1 or 0, 1)
	-- Dòng nào tạo ra thay đổi. mức app chọn: số ví dụ
	local why = TRUST.effects(TRUST.note(), { boss = 1 }, {
		{ text = "mạnh", without = function() return { boss = 0.5 } end },
		{ text = "không đổi gì", without = function() return { boss = 1 } end },
		{ text = "có hại", without = function() return { boss = 1.2 } end },
		{ text = "lỗi", without = function() error("x") end },
	})
	says("chỉ nêu dòng làm một kết quả tăng", why.lines[1].text .. #why.lines, "mạnh1")
	TRUST.stop()
	JUDGE.accept({ boss = 9 }) -- mức app chọn: số ví dụ
	says("ngoài build của người chơi thì không thử gì", TRUST.now and "có" or "không", "không")
	JUDGE.mark, AIM.split, aim, playing, JUDGE.ref = mark, split, nil, nil, nil

	-- Đòn Ambush ở mức đang thử: ECHO là phần sát thương mỗi Shade lặp lại.
	AMBUSH.ECHO, AMBUSH.try = 0.5, {} -- nguồn: AMBUSH.ECHO trong runeglass_pob.lua
	local o = { AmbushHit = 150, AmbushSureHit = 120, AmbushShades = 1 }
	same("Ambush, mức app chọn", AMBUSH.hit(o), 150)
	AMBUSH.try = { shades = 0 }
	same("Ambush, không Shade nào", AMBUSH.hit(o), 100)
	AMBUSH.try = { shades = 3 } -- mức app chọn: số ví dụ
	same("Ambush, ba Shade", AMBUSH.hit(o), 250)
	same("Support thêm điều kiện dùng: mức nào cũng không có Shade", AMBUSH.hit({ AmbushHit = 100, AmbushShades = 0 }), 100)
	AMBUSH.try = { sure = true, shades = 0 }
	same("Ambush, chỉ phần Darkness chắc chắn, không Shade nào", AMBUSH.hit(o), 80)
	AMBUSH.try = {}
	-- Hai nơi đọc đòn Ambush để chấm phải đi qua đây, không thì thử mức khác mà số không đổi.
	for _, name in ipairs({ "AIM.fight", "AMBUSH.dps" }) do
		local code = assert(source:match("\nfunction " .. name:gsub("%.", "%%.") .. "%(.-\nend\n"), name)
		same(name .. " đọc đòn Ambush qua AMBUSH.hit", select(2, code:gsub("AmbushHit", "")) == 0 and code:find("AMBUSH.hit(o)", 1, true) and 1 or 0, 1)
	end
end

-- Skill mở đường: mỗi lần bấm mất thời gian của skill chính. mức app chọn: mọi số ở đây là ví dụ để kiểm công thức.
do
	-- Trạng thái tăng 50% DPS, kéo dài 4 giây, chắc chắn gây được.
	local function value(every) return 100 * (1 + 0.5 * UPTIME.share(1, every[1], 4)) end
	local function run(busy) return PACE.best({ { least = 1, busy = busy, span = 4 } }, value) end
	local every, free, dps = run(0.4)
	same("Bấm 0,4 giây: dùng đúng lúc trạng thái hết", every[1], 4)
	same("Phần thời gian còn lại", free, 0.9)
	same("DPS sau khi trừ", dps, 135)
	same("Bấm lâu gấp đôi thì DPS giảm", (select(3, run(0.8))), 120)
	every, free, dps = run(1.6)
	same("Bấm quá lâu thì không dùng", every[1] == math.huge and 1 or 0, 1)
	same("Không dùng thì không mất thời gian", free, 1)
	same("Không dùng thì DPS như khi không có trạng thái", dps, 100)
	-- mức app chọn: số ví dụ
	every, free, dps = PACE.best({ { least = 1, busy = 0, span = 4 } }, value)
	same("Tay rảnh thì dùng nhanh nhất có thể", every[1], 1)
	same("Tay rảnh thì không trừ gì", dps, 150)
	-- mức app chọn: số ví dụ
	every = PACE.best({ { least = 5, busy = 0.4, span = 4 } }, value)
	same("Không nhanh hơn thời gian hồi", every[1], 5)
	-- mức app chọn: số ví dụ
	every, free = PACE.best({ { least = 1, busy = 0.5, fixed = 10 } }, function() return 100 end)
	same("Nhịp đã định thì giữ nguyên", every[1], 10)
	same("Nhịp đã định vẫn trừ thời gian", free, 0.95)
	-- mức app chọn: số ví dụ
	free = select(2, PACE.best({ { least = 1, busy = 0.4, span = 4 }, { least = 1, busy = 0.2, span = 4 } }, function(e)
		return 100 * (1 + UPTIME.share(1, e[1], 4)) * (1 + UPTIME.share(1, e[2], 4))
	end))
	same("Hai skill thì trừ cả hai", free, 1 - 0.1 - 0.05)
	same("Không skill nào", (select(3, PACE.best({}, function() return 7 end))), 7)

	-- Hai nguồn cùng gây một trạng thái: skill chính tự gây được 20% thì skill mở đường chỉ thêm phần còn lại.
	local shock = { var = "s", value = true, event = "Shock", share = 1, from = { { main = true, chance = 0.1, every = 1, seconds = 2 }, { opener = 1, chance = 1, seconds = 4 } } }
	same("Skill mở đường không dùng thì còn phần skill chính gây", UPTIME.held(shock, { math.huge }, 1), 0.19)
	same("Skill chính đánh thưa hơn thì gây ít hơn", UPTIME.held(shock, { math.huge }, 0.5), 0.1)
	same("Lấy bên giữ lâu hơn", UPTIME.held(shock, { 8 }, 0.9), 0.5)
	local plan = UPTIME.plan({ shock }, { { name = "Arc", least = 1, busy = 0.4, span = 4 } }, function(set) return set.s and 150 or 100 end)
	same("Kế hoạch dùng: nhịp", plan.every[1], 4)
	same("Kế hoạch dùng: phần thời gian còn lại", plan.free, 0.9)
	same("Kế hoạch dùng: ghi lại phần thời gian có trạng thái", shock.share, 1)
	plan = UPTIME.plan({ shock }, { { name = "Arc", least = 1, busy = 0.4, span = 4 } }, function() return 100 end)
	same("Trạng thái không làm DPS tăng thì không bấm", plan.every[1] == math.huge and 1 or 0, 1)
	same("Không bấm thì trạng thái chỉ còn phần skill chính gây", shock.share, 0.19)

	RESULT.HITS = RESULT.HITS or {}
	-- mức app chọn: số ví dụ
	UPTIME.now = { free = 0.9 }
	local o = UPTIME.blend({ { weight = 0.5, dps = 100, out = { X = 1 } }, { weight = 0.5, dps = 200, out = { X = 3 } } })
	same("DPS trung bình trừ thời gian bấm", o.AveragedDPS, 135)
	same("Số khác không bị trừ", o.X, 2)
	-- mức app chọn: số ví dụ. Lúc có Charge PoB tính bằng vụ nổ, trúng 2 con; đòn thường trúng 4 con và vẫn đánh ra.
	local aim, fuel = AIM, FUEL.now
	AIM = { targets = function(x) return x.PackTargets or x.T end }
	FUEL.now = {}
	local mixed = UPTIME.blend({ { weight = 0.75, dps = 100, out = { T = 4 } }, { weight = 0.25, dps = 200, out = { T = 2 }, fed = true } })
	same("Có Charge không làm giảm số quái trúng", mixed.PackTargets, 4)
	-- mức app chọn: số ví dụ, vụ nổ trúng 8 con.
	mixed = UPTIME.blend({ { weight = 0.75, dps = 100, out = { T = 4 } }, { weight = 0.25, dps = 200, out = { T = 8 }, fed = true } })
	same("Vụ nổ rộng hơn thì chỉ thêm ở phần thời gian có Charge", mixed.PackTargets, 5)
	AIM, FUEL.now = aim, fuel
	UPTIME.now = nil

	-- mức app chọn: số ví dụ
	same("Lối chơi đánh boss: không vừa giết quái", UPTIME.mode({ clear = 0 }) == "boss" and 1 or 0, 1)
	same("Lối chơi dọn quái: vừa giết quái", UPTIME.mode({ clear = 0.5 }) == "map" and 1 or 0, 1)
end

-- Charge, Infusion: tạo bao nhiêu, tiêu bao nhiêu, phần thời gian đánh được phủ. mức app chọn: mọi số ở đây là ví dụ để kiểm công thức.
do
	local function cover(gain, every, use, free, more)
		local s = { gain = gain, every = every, use = use, free = free or 1, most = 3, lasts = 20, keep = 0 }
		for k, v in pairs(more or {}) do s[k] = v end
		return FUEL.cover(s)
	end
	same("Tạo 1 mỗi 4 giây, tiêu 1 mỗi giây", (cover(1, 4, 1)), 0.25)
	same("Skill chính chỉ đánh 80% thời gian thì tiêu cũng ít hơn", (cover(1, 4, 1, 0.8)), 1 / 3.2)
	same("Tạo vừa đủ", (cover(1, 1, 1)), 1)
	same("Tạo gấp đôi thì không hơn", (cover(2, 1, 1)), 1)
	same("Không có nguồn", (cover(0, 4, 1)), 0)
	same("Không bấm nguồn", (cover(1, math.huge, 1)), 0)
	same("Mỗi lần được 5 cái nhưng chỉ giữ được 3", (cover(5, 10, 1)), 0.3)
	same("Cái nào để quá 20 giây thì mất", (cover(3, 60, 10)), 2 * 10 / 60)
	same("Nửa số lần dùng không mất Charge", (cover(1, 4, 1, 1, { keep = 0.5 })), 0.5)
	same("Nửa số lần mới được một cái", (cover(0.5, 4, 1)), 0.125)
	local share, n = cover(3, 6, 1.5, 1, { all = true })
	same("Tiêu hết một lần: một lần dùng cho mỗi lần tạo", share, 0.25)
	same("Tiêu hết một lần: cả 3 cái", n, 3)
	-- mức app chọn: số ví dụ
	share, n = cover(1, 1, 2, 1, { all = true })
	same("Tiêu hết một lần: tạo nhanh hơn dùng thì lần nào cũng có", share, 1)
	same("Tiêu hết một lần: dồn được 2 cái giữa hai lần dùng", n, 2)

	-- mức app chọn: số ví dụ. Mark cho 3 cái ở 60% số lần: 1,8 cái, và 50% được thêm một cái chỉ ở những lần đó.
	same("Đang giữ được 3 thì nhận 3 cái không thêm được cái nào", FUEL.more(1.8, 3, 0.5, 0, 3), 1.8)
	-- mức app chọn: số ví dụ, giữ được 4 cái thì nửa số lần nhận được đủ 4.
	same("Giữ được 4 thì được thêm một cái ở nửa số lần nhận", FUEL.more(1.8, 3, 0.5, 0, 4), 2.1)
	-- mức app chọn: số ví dụ, giữ được 2 cái thì mỗi lần nhận chỉ được 2.
	same("Giữ được ít hơn số nhận thì phần dư mất", FUEL.more(1.8, 3, 0, 0, 2), 1.2)
	-- mức app chọn: số ví dụ. 2 đòn mỗi giây, nửa số đòn chí mạng: 4 giây có 4 đòn chí mạng, mark chỉ làm mạnh một.
	local mark = { crit = 0.5, strikes = 2, duration = 8 }
	same("Mark chỉ làm mạnh một đòn chí mạng mỗi lần đặt", FUEL.marked(mark, 4, 1), (1 - 0.5 ^ 8) / 4)
	same("Không đặt mark thì không đòn nào được", FUEL.marked(mark, math.huge, 1), 0)
	-- mức app chọn: số ví dụ, đánh một nửa thời gian thì có một nửa số đòn chí mạng.
	same("Đánh ít đòn hơn thì phần được làm mạnh lớn hơn", FUEL.marked(mark, 4, 0.5), (1 - 0.5 ^ 8) / 2)
	same("Một phần mười số lần nhận thì đầy", FUEL.more(0.5, 1, 0, 0.1, 3), 0.9 * 0.5 + 0.1 * 0.5 * 3)
	same("Không nhận lần nào", FUEL.more(0, 1, 1, 1, 3), 0)

	-- Nguồn: chỉ tính thứ xảy ra được khi đánh một boss. mức app chọn: số ví dụ
	local use = { least = 0.5, busy = 0.5, duration = 8 }
	local m = { crit = 0.5, strikes = 2, shock = 1, buildup = 0, dps = 100, threshold = 50, casts = 2, spell = true }
	local mark = { kind = "Frenzy", gain = 3, wait = "crit", own = true }
	same("Mark gần như chắc chắn có chí mạng trong 4 giây", FUEL.source(mark, "x", use, m).gain(4), 3 * (1 - 0.5 ^ 8))
	same("Mark đặt lại sau 1 giây thì hay mất", FUEL.source(mark, "x", use, m).gain(1), 2.25)
	m.blocks = true
	same("Skill chính không cho nhận Charge", FUEL.source(mark, "x", use, m).never == "blocks" and 1 or 0, 1)
	m.blocks = nil
	same("Không gây được Freeze thì Combat Frenzy không cho gì", FUEL.source({ kind = "Frenzy", wait = "buildup", least = 6 }, "x", use, m).never == "buildup" and 1 or 0, 1)
	same("Bom nổ khi đủ sát thương", FUEL.source({ kind = "Fire", wait = "bomb", threshold = 2 }, "x", use, m).least, 1)
	m.dps = 10
	same("Bom hết giờ trước khi nổ", FUEL.source({ kind = "Fire", wait = "bomb", threshold = 2 }, "x", use, m).never == "bomb" and 1 or 0, 1)
	same("Orb: 6 tia, mỗi 4 giây một tia cộng mỗi lần dùng phép một tia", FUEL.source({ kind = "Lightning", wait = "orb", bolts = 6, pulse = 4 }, "x", use, m).least, 6 / 2.25)

	-- Một build: skill chính 1 giây một lần, tiêu Fire Infusion. Nguồn thứ hai cần giết quái.
	local function one(most) return function() return most end end
	-- mức app chọn: số ví dụ
	FUEL.now = {
		uses = { kinds = { "Fire" } }, kinds = { "Fire" }, time = { none = 1, ["fuel Fire1"] = 1 }, most = { Fire = 3 }, lasts = { Fire = 20 }, keep = { Fire = 0 }, fight = 2, walk = 2,
		sources = { { kind = "Fire", opener = 1, least = 1, busy = 0, gain = one(1) }, { kind = "Fire", kill = true } },
	}
	same("Đánh boss: chỉ tính nguồn không cần giết quái", FUEL.shares({ 4 }, 1).Fire[1], 0.25)
	same("Không bấm nguồn nào", FUEL.shares({ math.huge }, 1).Fire[1] or 0, 0)
	same("Chạy map: mỗi bầy một cái từ giết quái, một cái từ nguồn kia, đánh 2 giây một bầy", FUEL.shares({ 4 }, 1, true).Fire[1], 1)
	same("Chạy map, chỉ có nguồn giết quái", FUEL.shares({ math.huge }, 1, true).Fire[1], 0.5)
	-- Barrage lấy Charge khi skill chính không được lợi gì lên boss: không tính hai lần.
	FUEL.now.uses = { kinds = { "Frenzy" }, packs = true }
	FUEL.now.kinds, FUEL.now.most.Frenzy, FUEL.now.lasts.Frenzy, FUEL.now.keep.Frenzy = { "Frenzy" }, 3, 15, 0
	FUEL.now.sources = { { kind = "Frenzy", opener = 1, least = 1, busy = 0, gain = one(3) } }
	-- mức app chọn: số ví dụ, Barrage là skill mở đường thứ hai.
	FUEL.now.barrage = { opener = 2 }
	local both = FUEL.shares({ 6, 6 }, 1)
	same("Barrage làm mạnh một đòn mỗi 6 giây", both.Barrage[1], 1 / 6)
	same("Barrage được cả 3 Charge", both.Barrage[4], 1 / 6)
	same("Skill chính không được lợi thì không lấy", both.Frenzy[1] or 0, 0)
	FUEL.now.uses.packs = nil
	both = FUEL.shares({ 6, 6 }, 1)
	same("Skill chính cần Charge thì Barrage không lấy", both.Barrage[2], 0)
	same("Skill chính dùng cả 3 Charge", both.Frenzy[1], 0.5)

	-- Freezing Mark, Voltaic Mark: buff chỉ có sau khi boss đang bị mark dính Freeze. mức app chọn: số ví dụ
	local mark = { more = 1, duration = 8, buff = 10, hold = 4, harder = 5, lasts = 14, boss = 50 }
	local function on(hit, rate, every, more)
		mark.more = more or 1
		return FUEL.activated(mark, { hit = hit, rate = rate }, every)
	end
	same("Không tích được Freeze thì không có buff", (on(0, 5, 1)), 0)
	same("Không đặt mark thì không có buff", (on(2, 5, math.huge)), 0)
	-- Mỗi Hit 2%, 5 Hit mỗi giây. Sau khi dính: 4 giây không tích, 10 giây khó gấp 6 được 16,67%, rồi 27 Hit nữa tới 70% và một Hit để dính.
	local share, gap = on(2, 5, 1)
	same("Bao lâu dính một lần", gap, 14 + 27 / 5)
	same("Phần thời gian có buff", share, 10 / (14 + 27 / 5))
	same("Đòn nào cũng dính: chỉ chờ boss hết bị giữ, buff luôn có", (on(10000, 1, 2)), 1)
	same("Dính mỗi 4 giây", select(2, on(10000, 1, 2)), 4)
	same("Bị mark thì tích nhanh hơn", select(2, on(2, 5, 1, 1.35)) < gap and 1 or 0, 1)
	same("Đặt mark thưa thì buff ít hơn", (on(2, 5, 40)) < share and 1 or 0, 1)
	same("Không kịp dính lần nào trong một trận", (on(0.05, 5, 1)), 0)
	-- Mỗi giây 10%: 10 giây khó gấp 6 được 16,67%, còn 68,33% nữa mới tới 85%. mức app chọn: số ví dụ để kiểm công thức
	local due = FUEL.due(mark, { hit = 2, rate = 5 }, 85)
	same("Bao lâu thì thanh gần đầy", due, 14 + (85 - 100 / 6) / 10)
	same("Đánh rất mạnh thì đầy trong lúc còn khó", FUEL.due(mark, { hit = 60, rate = 5 }, 85), 4 + 85 / 50)
	same("Không tích được", FUEL.due(mark, { hit = 0, rate = 5 }, 85) == math.huge and 1 or 0, 1)
	-- Đặt đúng lúc đó thì lần nào cũng được buff, đổi lại chỉ đặt một lần mỗi vòng.
	same("Đặt mark đúng lúc thì buff có đều", (on(2, 5, due)) > 0.95 * 10 / due and 1 or 0, 1)
	-- Skill chính 5 Hit mỗi giây, đánh 80% thời gian; skill phụ cứ 2 giây một Hit nặng gấp mười.
	mark.from = { { main = true, hit = 2, rate = 5 }, { opener = 1, hit = 20, hits = 1 } }
	local all = FUEL.hits(mark, { 2 }, 0.8)
	same("Số Hit mỗi giây của mọi skill thật sự được bấm", all.rate, 4.5)
	same("Tổng thanh tích mỗi giây", all.rate * all.hit, 18)
	same("Skill phụ không bấm thì không tính", FUEL.hits(mark, { math.huge }, 1).rate, 5)
	-- Quái thường dễ dính gấp 50 lần: một Hit là đủ, bầy sống 2 giây. mức app chọn: số ví dụ để kiểm công thức
	mark.more = 1
	same("Chạy map: kịp dính trước khi bầy chết", FUEL.activated_map(mark, { hit = 2, rate = 5 }, 20, 2, 5), 0.5)
	same("Chạy map: bầy chết trước khi dính", FUEL.activated_map(mark, { hit = 0.1, rate = 1 }, 20, 2, 5), 0)

	-- Mana Tempest. mức app chọn: mọi số ở phần này là ví dụ để kiểm công thức. 1000 Mana, tiêu 100 mỗi giây; bão hút 1% mỗi giây và 30% của phần đã tiêu.
	local storm = { cast = 0.6, leave = 0.5, linger = 2, cooldown = 1, base = 10, more = 0.3, pool = 1500, supply = 100, mana = 100, life = 0 }
	-- Hồi vừa bằng tiêu, 1500 Mana là đủ đánh 15 giây khi không hồi: bão hút 10t + 30 x t x t / 2 = 1500, t = 9,672.
	same("Bão đầu tiên tan sau bao lâu", FUEL.storm_dry(storm, 100, 0), (math.sqrt(100 + 2 * 30 * 1500) - 10) / 30)
	storm.base = 15
	-- Đúng ví dụ của người soát: 1% của 1500. 0,15t + 0,15 x t x t = 15 nên t = 9,512.
	same("Bão đầu tiên với 1% của 1500 Mana", FUEL.storm_dry(storm, 100, 0), (math.sqrt(1 + 4 * 100) - 1) / 2)
	storm.supply = 60
	same("Hồi ít hơn thì tan sớm hơn", FUEL.storm_dry(storm, 100, 0) < 9 and 1 or 0, 1)
	same("Tiêu Life cũng làm bão hút nhanh hơn", FUEL.storm_dry(storm, 100, 50) < FUEL.storm_dry(storm, 100, 0) and 1 or 0, 1)
	-- Đứng 4 giây rồi bước ra 0,5 giây: 15 x 4,5 + 30 x (4 x 4 / 2 + 4 x 0,5) = 367,5.
	same("Bão hút bao nhiêu trong một lần đứng", FUEL.storm_loss(storm, 4, 100, 0.5), 367.5)
	-- Hồi 120, tiêu 100, mỗi vòng 1,1 giây bấm và bước ra không tiêu. Vòng 12,875 giây: 120 x 12,875 - 100 x 11,775 = 367,5 nên đứng được đúng 4 giây;
	-- phần có bão là 4 + 2 giây trên 11,775.
	storm.supply = 120
	local on, hold, drain = FUEL.storm(storm, 12.875, 100, 0)
	same("Đứng trong bão bao lâu", hold, 4)
	same("Phần thời gian đánh có bão", on, 6 / 11.775)
	same("Bão hút trung bình đúng bằng phần Mana thừa", drain, 120 - 100 * 11.775 / 12.875)
	same("Vòng ngắn hơn bấm, bước ra, hồi chiêu thì không gọi kịp", (FUEL.storm(storm, 4, 100, 0)), 0)
	storm.supply = 90
	same("Không thừa Mana thì không gọi được bão", (FUEL.storm(storm, 20, 100, 0)), 0)
	storm.supply = 5000
	storm.pool = 100
	same("Mana hồi rất nhiều thì chỉ còn hồi chiêu giới hạn", (FUEL.storm(storm, 20, 100, 0)), (20 - 1.1 - 1) / (20 - 1.1))
	storm.supply, storm.pool = 130, 60
	-- Bình 60: 15 x (t + 0,5) + 30 x (t x t / 2 + t x 0,5) + 100t - 130 x (t + 0,5) = 60, tức 15t x t = 117,5.
	same("Một cơn bão không được làm cạn bình Mana", select(2, FUEL.storm(storm, 60, 100, 0)), math.sqrt(117.5 / 15))
	-- Thêm Mana hồi thì phần thời gian có bão ở nhịp tốt nhất không giảm, và không nhảy.
	storm.pool = 1500
	FUEL.now = { storm = storm, openers = {}, kinds = {}, sources = {}, fight = 3, walk = 2 }
	local tries, step = {}, 4.1
	while step < DRINK.FIGHT do step = step * FUEL.STORM_STEP tries[#tries + 1] = step end
	storm.steps = tries
	-- Hai chỗ gãy phải thử đúng: Mana vừa đủ cho cơn bão ngắn nhất, và Mana vừa đủ để đứng tới hết vòng.
	storm.supply = 95
	same("Hồi thiếu 5: bước ra ngay tốn 7,5, bấm và bước ra dành được 110, nên vòng dài nhất trả nổi là 20,5 giây", FUEL.storm_turns(storm)[1], 20.5)
	storm.supply = 120
	-- Đứng t giây, vòng t + 4,1: 15 x (t + 0,5) + 15t x t + 15t = 20 x (t + 4,1) + 110, tức 15t x t + 10t - 184,5 = 0.
	same("Hồi thừa 20: nhịp dài nhất mà bão đứng được tới hết vòng", FUEL.storm_turns(storm)[1], (math.sqrt(100 + 60 * 184.5) - 10) / 30 + 4.1)
	local gem = { least = 4.1, busy = 1.1, span = 0, extra = tries }
	for _, more in ipairs({ 1.005, 1.1, 1.3, 1.78 }) do
		local was, best = 0, 0
		for supply = 100, 400, 5 do
			storm.supply = supply
			gem.extra = FUEL.storm_turns(storm)
			for _, v in ipairs(tries) do gem.extra[#gem.extra + 1] = v end
			local every, _, dps = PACE.best({ gem }, function(e) return 100 * (1 + (more - 1) * (FUEL.storm(storm, e[1], 100, 0))) end)
			local now = (FUEL.storm(storm, every[1], 100, 0))
			-- Mana dư nhiều thì vài nhịp cho DPS gần như bằng nhau, nên phần thời gian được lệch ít; DPS thì không được giảm.
			same("Thêm Mana hồi thì bão không ít đi, hồi " .. supply, now >= was - 0.03 and 1 or 0, 1)
			same("Thêm Mana hồi thì DPS không giảm, hồi " .. supply, dps >= best - 1e-9 and 1 or 0, 1)
			was, best = math.max(was, now), dps
		end
		same("Bão chỉ thêm 0,5% sát thương thì không đáng gọi, thêm từ 10% thì đáng", was > 0 and 1 or 0, more >= 1.1 and 1 or 0)
	end
	-- Skill phụ bấm mỗi 2 giây, mỗi lần 30 Mana và 10 Life, cũng là Mana, Life đã tiêu. mức app chọn: số ví dụ.
	storm.opener, FUEL.now.openers = 1, { gem, { mana = 30, life = 10 } }
	local mana, life = FUEL.spending({ 10, 2 })
	same("Mana tiêu gồm cả skill phụ", mana, 115)
	same("Life tiêu gồm cả skill phụ", life, 5)
	-- Shock do bão gây ra. Vòng 12,1 giây: đánh trong bão 4 + 2 giây, đánh ngoài bão 5 giây. mức app chọn: số ví dụ.
	local none, sure = { chance = 0, seconds = 0 }, { chance = 1, seconds = 2.5 }
	local within, without = FUEL.storm_held(storm, 12.1, 4, none, sure, 0.001, true)
	same("Trong bão đòn nào cũng gây thì luôn có Shock", within, 1)
	same("Ra khỏi bão còn 2,5 trong 5 giây", without, 0.5)
	-- mức app chọn: số ví dụ. Từ cuối bão tới lần gọi sau là 5,6 giây: Shock 8 giây thì không lúc nào hết.
	sure.seconds = 8
	within, without = FUEL.storm_held(storm, 12.1, 4, none, sure, 0.001, true)
	same("Shock dài hơn lúc ngoài bão thì luôn còn", math.min(within, without), 1)
	within, without = FUEL.storm_held(storm, 12.1, 4, none, none, 0.5, true)
	same("Elemental Focus: không gây thì không có", math.max(within, without), 0)
	-- mức app chọn: số ví dụ. Không mất thời gian bấm và bão không làm đổi tỉ lệ thì đúng bằng cách tính thường.
	local still, even = { cast = 0, leave = 0, linger = 2 }, { chance = 0.3, seconds = 4 }
	within, without = FUEL.storm_held(still, 12, 4, even, even, 1, true)
	same("Tỉ lệ như nhau, trong bão", within, UPTIME.share(0.3, 1, 4))
	same("Tỉ lệ như nhau, ngoài bão", without, UPTIME.share(0.3, 1, 4))
	-- Ghép hai lần đọc: chí mạng không đổi, Shock chỉ có khi có bão.
	local list = { { var = "crit", value = true, share = 0.5, from = { { id = 1, main = true, chance = 0.5, every = 1, seconds = 1, share = 0.5 } } } }
	UPTIME.storms(list, {
		{ var = "crit", value = true, share = 0.5, from = { { id = 1, main = true, chance = 0.5, every = 1, seconds = 1, share = 0.5 } } },
		{ var = "shock", value = true, share = 1, from = { { id = 1, main = true, chance = 1, every = 1, seconds = 8, share = 1 } } },
	})
	same("Trạng thái bão không đổi thì để nguyên", list[1].stormy and 1 or 0, 0)
	same("Shock chỉ có khi có bão", list[2].stormy and list[2].from[1].chance == 0 and list[2].from[1].storm.chance or 0, 1)
	-- Bão 60% thời gian; Shock 100% lúc trong bão, 50% lúc ngoài: 60% có cả hai, chứ không phải 60% x 80%.
	local both, sum = 0, 0
	for _, x in ipairs(UPTIME.combos({ { var = "fuel Storm", value = 1, event = "a", share = 0.6 }, { var = "shock", value = true, event = "b", share = 0.8, within = 1, without = 0.5 } })) do
		sum = sum + x.weight
		if x.set["fuel Storm"] and x.set.shock then both = both + x.weight end
	end
	same("Có bão thì có Shock", both, 0.6)
	same("Các tổ hợp cộng lại là đủ", sum, 1)
	-- Chạy map: đánh 3 giây rồi chạy 2 giây, bầy nào cũng gọi lại.
	storm.supply = 5000
	same("Chạy map: đủ Mana thì cả bầy có bão", FUEL.storm_map(storm, 5, 100, 0, 3, 5), 1)
	same("Chạy map: gọi cách một bầy", FUEL.storm_map(storm, 10, 100, 0, 3, 5), 0.5)
	same("Chạy map: bấm 0,6 giây trong 3 giây đánh", FUEL.storm_roam(gem).busy / 5, 0.6 / 3)
	-- Thừa 1 Mana mỗi giây của cả bầy thì không nuôi nổi.
	storm.supply = 61
	same("Chạy map: hồi vừa đủ thì gần như không có bão", FUEL.storm_map(storm, 5, 100, 0, 3, 5) < 0.1 and 1 or 0, 1)
	same("Chạy map: bầy đánh lâu thì như đánh boss", FUEL.storm_map(storm, 20, 100, 0, 80, 82), (FUEL.storm(storm, 20, 100, 0)))
	SkillType = SkillType or {}
	SkillType.Spell = SkillType.Spell or "Spell"
	same("Spell tốn Mana thì nhận", FUEL.storm_helps({ skillTypes = { [SkillType.Spell] = true } }, { ManaCost = 20 }) and 1 or 0, 1)
	same("Spell không tốn Mana thì không", FUEL.storm_helps({ skillTypes = { [SkillType.Spell] = true } }, { ManaCost = 0 }) and 1 or 0, 0)
	same("Attack thì không", FUEL.storm_helps({ skillTypes = {} }, { ManaCost = 20 }) and 1 or 0, 0)
	same("Chạy map không gọi bão", FUEL.roams({ every = { math.huge } }) and 1 or 0, 0)
	-- Số sau dấu phẩy là các ô còn lại mà `starved` đọc ở dưới.
	FUEL.now = { uses = {}, kinds = { "Frenzy" } }

	-- Skill không dùng được khi không có Charge.
	FUEL.now.uses.required, FUEL.on = true, {}
	same("Không có Charge thì không đánh được", FUEL.starved() and 1 or 0, 1)
	-- mức app chọn: số ví dụ, đang có một Charge.
	FUEL.on = { Frenzy = 1 }
	same("Có Charge thì đánh được", FUEL.starved() and 1 or 0, 0)
	FUEL.now, FUEL.on = nil, {}
	same("Build của người chơi thì không đổi số của PoB", FUEL.starved() and 1 or 0, 0)

	-- Skill mở đường cần xác hay quái sắp chết: đánh boss thì không dùng, chạy map thì dùng.
	local shock = { var = "s", value = true, event = "Shock", share = 1, from = { { opener = 1, chance = 1, seconds = 4 } } }
	local warp = { name = "Lightning Warp", least = 1, busy = 0.4, span = 4, alone = "cull" }
	local function value(set) return set.s and 150 or 100 end
	same("Đánh boss: không dùng được", UPTIME.plan({ shock }, { warp }, value).every[1] == math.huge and 1 or 0, 1)
	same("Đánh boss: không có trạng thái của nó", shock.share, 0)
	same("Chạy map: dùng được", UPTIME.plan({ shock }, { warp }, value, true).every[1], 4)
	same("Chạy map: có trạng thái của nó", shock.hunt, 1)
	same("Đánh boss vẫn không có sau khi tính chạy map", shock.share, 0)
end

-- Blind, Maim: chỉ khi skill gây thật. nguồn: tên chỉ số trong codex/skills.json, codex/supports.json
do
	local function kinds(...)
		local list = {}
		for i, x in ipairs({ ... }) do list[i] = type(x) == "string" and { id = x } or { id = "x", statSets = { x } } end
		return UPTIME.inflicts(list)
	end
	same("Mô tả nhắc tới mà không gây", kinds({ constantStats = { { "damage_+%_vs_blinded_enemies", 30 } } }).Blinded, 0)
	same("Skill gây Blind", kinds("WhirlingSlashPlayer").Blinded, 1)
	same("Blindside không cho gây Blind", kinds("WhirlingSlashPlayer", { stats = { "cannot_inflict_blind" } }).Blinded, 0)
	same("Không gây Blind thì cũng không gây Maim", kinds("WhirlingSlashPlayer").Maimed, 0)
	same("Rapid Assault gây Maim", kinds("RapidAssaultPlayer").Maimed, 1)
end

-- Số đệ và phần thời gian chúng còn sống. mức app chọn: các số dưới đây là ví dụ để kiểm công thức, trừ chỗ ghi nguồn.
do
	-- Sniper trong kho: 210 Spirit, support làm mỗi con giữ 37.
	same("Số đệ theo Spirit còn lại", MINION.fit(210, 37, 0, 0), 5)
	same("Aura giữ thêm 30 Spirit", MINION.fit(210 - 30, 37, 0, 0), 4)
	same("Một con không tốn Spirit", MINION.fit(210, 37, 1, 0), 6)
	same("Người chơi ghi 3 con dù còn chỗ cho 5", MINION.fit(210, 37, 0, 2), 3)
	same("Thêm đủ Spirit cho một con thì người chơi đó cũng thêm một con", MINION.fit(247, 37, 0, 2), 4)
	same("Aura giữ hết Spirit thì không có con nào", MINION.fit(-10, 37, 0, 0), 0)

	-- Đệ tạm thời: số con tạo mỗi giây nhân thời gian tồn tại, không quá giới hạn.
	same("Đệ tạm thời có mặt trung bình", MINION.present(1, 0, 1 / 1.2, 5, 10), 6)
	same("Không quá giới hạn", MINION.present(1, 0, 1 / 4, 5, 10), 10)
	same("Hai con mỗi lần bấm", MINION.present(2, 0, 2, 5, 10), 5)
	same("Không tạo được con nào", MINION.present(0, 0, 1, 5, 10), 0)
	-- Ember Fusillade bắn cả loạt 10 con: dò từng 0,01 giây để so với công thức. Quá giới hạn thì con cũ nhất mất.
	local function watch(n, gap, period, lasts, limit)
		local total, steps = 0, 0
		for at = 20 * period, 21 * period - 1e-9, period / 1000 do
			local alive = 0
			for volley = 0, 21 do
				for i = 0, n - 1 do
					local born = volley * period + i * gap
					if born <= at and at < born + lasts then alive = alive + 1 end
				end
			end
			total, steps = total + math.min(alive, limit), steps + 1
		end
		return total / steps
	end
	for _, x in ipairs({ { 4.924, 6.006, 12 }, { 5.3, 5, 10 }, { 4.924, 12, 12 }, { 3, 6, 25 }, { 5.3, 2, 10 } }) do
		local got, want = MINION.present(10, 0.1, x[1], x[2], x[3]), watch(10, 0.1, x[1], x[2], x[3])
		same(("Loạt 10 con mỗi %.1f giây, sống %.1f giây, tối đa %d"):format(x[1], x[2], x[3]), math.abs(got / want - 1) < 0.005 and 1 or got, 1)
	end
	same("Loạt Ember của build trong kho", MINION.present(10, 0.1, 4.924, 6.006, 12), (8 * 5.124 + 2 * 6.006) / 4.924)
	-- nguồn: codex/skills.json (Raging Spirits: vùng nổ mỗi 1,5 mét bán kính một con, tối đa 2 con mỗi lần dùng). PoB: 10 đơn vị là 1 mét.
	same("Phép vùng bán kính 2,1 mét", MINION.sparks(21, false), 1)
	same("Phép vùng bán kính 1,4 mét", MINION.sparks(14, false), 0)
	same("Phép vùng rộng: tối đa 2", MINION.sparks(60, false), 2)
	same("Đạn trúng thì được một con", MINION.sparks(0, true), 1)
	same("Chưa đủ số con tối đa thì bấm cả trận", MINION.press(1, 0, 1 / 1.2, 5, 10), 1)
	same("Tạo gấp đôi mức cần thì bấm nửa thời gian", MINION.press(1, 0, 1 / 4, 5, 10), 0.5)
	same("Loạt ra có lúc thiếu thì bấm cả trận", MINION.press(10, 0.1, 4.924, 6.006, 12), 1)
	local slow = MINION.press(10, 0.1, 4, 12, 12)
	same("Loạt ra luôn đủ thì giãn nhịp mà vẫn đủ", slow < 1 and math.abs(MINION.present(10, 0.1, 4 / slow, 12, 12) - 12) < 1e-9 and 1 or 0, 1)
	same("Không tạo được con nào thì không bấm", MINION.press(0, 0, 1, 5, 10), 0)
	do
		local types, alone = SkillType, FUEL_ALONE
		-- mức app chọn: mã số giả để kiểm luật
		SkillType, FUEL_ALONE = { Channel = 1, Limit = 2, SkillConsumesIgnite = 3, Fire = 4 }, { DetonateDeadPlayer = "corpse" }
		local function unsure(id, t) return MINION.doubtful({ id = id, skillTypes = t }) and 1 or 0 end
		same("Fireball tính được", unsure("FireballPlayer", { [4] = true }), 0)
		same("Skill giữ chuột chưa đủ căn cứ", unsure("IncineratePlayer", { [1] = true, [4] = true }), 1)
		same("Skill mỗi lúc một cái chưa đủ căn cứ", unsure("TornadoPlayer", { [2] = true, [4] = true }), 1)
		same("Skill cần xác chưa đủ căn cứ", unsure("DetonateDeadPlayer", { [4] = true }), 1)
		SkillType, FUEL_ALONE = types, alone
	end
	-- Support có điều kiện mà không có gì thay thì rời khỏi build, các viên khác ở lại đúng thứ tự.
	do
		USAGE.held = { "Hit and Run" }
		local group = { gemList = { { id = "skill" }, { id = "a" }, { id = "held", rgHeld = true }, { id = "b" } } }
		USAGE.drop(group)
		local left = {}
		for _, g in ipairs(group.gemList) do left[#left + 1] = g.id end
		same("Bỏ support có điều kiện", table.concat(left, " ") == "skill a b" and #USAGE.held == 0 and 1 or 0, 1)
		USAGE.held = nil
	end

	-- nguồn: codex/keywords.json (Reviving: 8 giây, con chết thêm cộng 8 chia cho số con đang chết).
	-- Một con sống 30 giây rồi chờ 8 giây.
	same("Một đệ", MINION.share(1, 30, 8), 30 / 38)
	-- Hai con: con đầu chết ở giây 15, con sau ở giây 45, lúc đó con đầu đã hồi sinh ở giây 23.
	same("Hai đệ, chết cách xa nhau", MINION.share(2, 30, 8), (2 * 15 + 1 * 8) / (2 * 23))
	-- Hai con sống 6 giây: chết ở giây 3 và 9; con sau cộng 8 chia 2 vào giờ chờ chung, nên cả hai hồi sinh ở giây 15.
	same("Hai đệ, chết sát nhau", MINION.share(2, 6, 8), (2 * 3 + 1 * 6) / (2 * 15))
	same("Lấy trung bình quanh mức giả định", math.abs(MINION.alive(5, 30, 8) - MINION.share(5, 30, 8)) < 0.05 and 1 or 0, 1)
	same("Đệ bất tử thì luôn có mặt", MINION.alive(5, 30, nil), 1)
	local was = 0
	for n = 1, 20 do
		local now = n * MINION.alive(n, 30, 8)
		same("Thêm một đệ thì tổng số đang sống không giảm, " .. n, now > was and 1 or 0, 1)
		was = now
	end
	was = 0
	for step = 0, 60 do
		local now = MINION.alive(5, 30, 11 - step / 10)
		same("Hồi sinh nhanh hơn thì đệ có mặt nhiều hơn", now >= was - 1e-4 and 1 or 0, 1)
		same("Hồi sinh nhanh hơn 0,1 giây thì số không nhảy", step > 0 and now - was > 0.012 and 1 or 0, 0)
		was = now
	end
	-- giả định: minion_lives. nguồn: codex/keywords.json (Reviving: 8 giây)
	MINION.LIVES = 30
	-- mức app chọn: số ví dụ để kiểm công thức
	same("Cả đội nhân phần thời gian sống", MINION.many({ MinionCount = 5, MinionRevive = 8 }), 5 * MINION.alive(5, 30, 8))
	-- mức app chọn: số ví dụ để kiểm công thức
	same("Không có đệ nào thì bằng 0", MINION.many({ MinionCount = 0, MinionRevive = 8 }), 0)
end

if failed > 0 then os.exit(1) end
print("Công thức Lua: đạt")
