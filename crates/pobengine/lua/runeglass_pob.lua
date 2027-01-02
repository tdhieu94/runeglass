-- Runeglass: chạy Path of Building (PoE2) không giao diện để tính chỉ số build.
-- Tiến trình con chạy trong thư mục src của PoB, chỉ tính toán: không mạng, không đọc file game.
local dkjson

function runeglass_init()
	dkjson = require "dkjson"
	-- Phép tính gốc của PoB, trước mọi phần sửa ở dưới: dùng để hỏi chi phí của skill không phải skill chính.
	MINION.raw = require("Modules.CalcBase").offence
	GRENADE.install()
	-- Trước EMPOWER và AMBUSH: mỗi lần đo của hai phần đó cũng phải đi qua hai phép tính này.
	INEXORABLE.install()
	EMPOWER.install()
	DRINK.install()
	FUEL.install()
	AMBUSH.install()
	ASSUME.install()
	-- Sau cùng: cần chi phí Mana cuối cùng của skill.
	MANA.install()
	USAGE.install()
	MINION.install()
	return "ok"
end

local function num(v)
	return type(v) == "number" and v == v and v or 0
end

-- ===== Đòn Empowered theo nhịp =====
-- Ancestral Call và Fist of War chỉ làm Empowered một đòn mỗi vài giây, node Ancestral Empowerment thì cứ hai Slam một lần. PoB bật
-- `Condition:Empowered` cho mọi đòn, nên dòng "if Empowered" (Unerring Power, Rakiata's Flow, Aftershock của Empowered Slam) được cộng đủ
-- ở mọi đòn. App tính hai lần, có và không có các dòng đó, rồi lấy trung bình theo tỉ lệ đòn Empowered mà chính PoB tính ra. Lấy trung bình
-- kết quả chứ không nhân nhỏ con số của dòng, vì PoB làm tròn cost lên: giảm 3% một cost nhỏ sẽ thành không giảm gì.
-- Nguồn làm mọi đòn Empowered, hoặc người chơi tự tích trong PoB, thì giữ nguyên số của PoB. Không có tỉ lệ thì không cộng.
EMPOWER = {}

local function when_empowered(mod)
	-- `EmpoweredIncrease` đã được PoB nhân tỉ lệ (CalcOffence.lua, `ExertedAttackUptimeRatio`).
	if mod.name == "EmpoweredIncrease" then return false end
	for _, tag in ipairs(mod) do
		if tag.type == "Condition" and tag.var == "Empowered" and not tag.neg then return true end
	end
	return false
end

-- Mọi danh sách mod mà skill đọc: của riêng lần tính này, của skill và support, rồi của nhân vật (`ModDB`, chia theo tên mod).
-- `name`: ở nhân vật chỉ lấy danh sách của tên mod đó. Chạy ở mọi lần tính nên không chép danh sách nào khi chưa cần.
function EMPOWER.each(skill, name, see)
	local store = skill.skillModList
	while store do
		if not store.mods then
			see(store)
		elseif name then
			if store.mods[name] then see(store.mods[name]) end
		else
			for _, list in pairs(store.mods) do see(list) end
		end
		store = store.parent
	end
end

-- Bỏ các mod mà `drop` chọn khỏi skill và nhân vật. Trả danh sách mod đã bỏ, và hàm trả lại nguyên như cũ.
function EMPOWER.without(skill, name, drop)
	local gone, undo = {}, {}
	EMPOWER.each(skill, name, function(list)
		local first
		for i = 1, #list do if drop(list[i]) then first = i break end end
		if not first then return end
		local before, kept = {}, {}
		for i = 1, #list do
			before[i] = list[i]
			if i >= first and drop(list[i]) then gone[#gone + 1] = list[i] else kept[#kept + 1] = list[i] end
		end
		for i = 1, #before do list[i] = kept[i] end
		undo[#undo + 1] = function()
			-- Mod được thêm vào cuối trong lúc tính thì giữ, xếp sau phần cũ.
			local added = {}
			for i = #kept + 1, #list do added[#added + 1] = list[i] end
			for i = 1, #before do list[i] = before[i] end
			for i = 1, #added do list[#before + i] = added[i] end
		end
	end)
	return gone, function() for _, f in ipairs(undo) do f() end end
end

-- Empowered của skill chỉ đến từ Boost theo nhịp: bỏ các nguồn đó đi thì không còn Empowered.
function EMPOWER.by_rhythm(skill)
	local mods, cfg = skill.skillModList, skill.skillCfg
	if not mods:GetCondition("Empowered", cfg) then return false end
	local sources = {}
	EMPOWER.each(skill, "AncestralEmpowerment", function(list)
		for i = 1, #list do
			local m = list[i]
			if m.name == "FistOfWarCooldown" or m.name == "AncestralCallCooldown" or m.name == "AncestralEmpowerment" then sources[m.source or ""] = true end
		end
	end)
	if not next(sources) then return false end
	local gone, undo = EMPOWER.without(skill, "Condition:AncestrallyBoosted", function(m) return m.name == "Condition:AncestrallyBoosted" and sources[m.source or ""] end)
	local still = mods:GetCondition("Empowered", cfg)
	undo()
	return #gone > 0 and not still
end

-- Trung bình của hai lần tính: `share` số đòn là Empowered (`on`), còn lại thì không (`off`, được sửa tại chỗ).
function EMPOWER.blend(on, off, share)
	for k, v in pairs(off) do
		local w = on[k]
		if type(v) == "number" and type(w) == "number" and v ~= w and math.abs(v) < math.huge and math.abs(w) < math.huge then
			off[k] = v + share * (w - v)
		end
	end
end

local function line_source(source)
	local kind, id = (source or ""):match("^(%a+):(.+)$")
	if kind == "Skill" then return data.skills[id] and data.skills[id].name or id end
	if kind == "Tree" then
		local node = build.spec.nodes[tonumber(id)]
		return node and node.dn or id
	end
	return id and id:match("([^:]+)$") or source or "?"
end

-- Cho PoB tính hai lần, có và không có các mod mà `drop` chọn (`name`: chỉ tìm mod tên đó), rồi lấy trung bình theo phần số đòn có chúng:
-- `share(on)`, với `on` là số khi có. Kết quả nằm ở `actor.output` như một lần tính thường. Trả các mod đó và phần số đòn.
function EMPOWER.part(offence, env, actor, skill, name, drop, share)
	local lines, undo = EMPOWER.without(skill, name, drop)
	undo()
	if #lines == 0 then return lines, 0, offence(env, actor, skill) end
	local out, keep, sizes = actor.output, {}, {}
	for k, v in pairs(out) do keep[k] = v end
	EMPOWER.each(skill, nil, function(list) sizes[list] = #list end)
	offence(env, actor, skill)
	local on = {}
	for k, v in pairs(out) do on[k] = v end
	-- Xoá mọi mod lần tính này để lại (có mod PoB thêm thẳng vào nhân vật), không thì lần sau cộng hai lần.
	EMPOWER.each(skill, nil, function(list) for i = #list, (sizes[list] or 0) + 1, -1 do list[i] = nil end end)
	for k in pairs(out) do out[k] = nil end
	for k, v in pairs(keep) do out[k] = v end
	_, undo = EMPOWER.without(skill, name, drop)
	offence(env, actor, skill)
	undo()
	local part = share(on)
	EMPOWER.blend(on, out, part)
	for _, hand in ipairs({ "MainHand", "OffHand" }) do
		if type(on[hand]) == "table" and type(out[hand]) == "table" then EMPOWER.blend(on[hand], out[hand], part) end
	end
	return lines, part
end

-- Tên các nguồn của `lines`, không trùng, xếp theo chữ cái.
function EMPOWER.names(lines)
	local names, seen = setmetatable({}, { __jsontype = "array" }), {}
	for _, m in ipairs(lines) do
		local name = line_source(m.source)
		if not seen[name] then seen[name], names[#names + 1] = true, name end
	end
	table.sort(names)
	return names
end

function EMPOWER.install()
	local calcs = require("Modules.CalcBase")
	local offence = calcs.offence
	calcs.offence = function(env, actor, skill)
		if not EMPOWER.by_rhythm(skill) then return offence(env, actor, skill) end
		local lines, share = EMPOWER.part(offence, env, actor, skill, nil, when_empowered, function(on)
			return num(on.Speed) > 0 and math.min(100, num(on.ExertedAttackUptimeRatio)) / 100 or 0
		end)
		if #lines > 0 then actor.output.EmpoweredLines = { names = EMPOWER.names(lines), share = share } end
	end
end

-- ===== Đòn Ambush =====
-- Luật trong game (KeywordPopups.lua của PoB): đòn đánh ra từ Stealth là Ambush, dùng hết Darkness, mỗi điểm thêm 2% (more)
-- sát thương, mặc định tối đa 30 điểm. PoB không tính gì trong số này, nên app dạy PoB đọc các dòng về Ambush và Darkness, rồi
-- đo thêm một lần với điều kiện Ambushing. Mọi số DPS của PoB vẫn giữ nguyên, đòn Ambush nằm riêng ở `AmbushHit`.
-- Shade: đòn cận chiến Ambush được mỗi Shade trong tầm lặp lại, ít hơn 50% sát thương. Chỉ tính Shade do chính skill vào Stealth
-- tạo ra, coi như đứng đủ gần. Darkness chỉ coi như đầy khi build có cách lấy từ quái, xem `AMBUSH.fills`.
-- Chưa tính: Shade tạo từ trước, dòng "with Shades", Corrupted Blood, các dòng chỉ của một vũ khí.
AMBUSH = {
	DARKNESS = 30, PER_DARKNESS = 0.02, ECHO = 0.5,
	-- Thời gian bấm skill vào Stealth (giây). PoB chỉ cho thời gian hồi, nên đây là ước lượng.
	ENTER = 0.5,
	-- Dòng hồi Darkness của Grim Bargain, và điều kiện phải bật trong PoB thì dòng đó mới được cộng (xem `CODEX.uncounted`).
	REGEN = { stat = "skill_buff_grants_base_darkness_regeneration_per_minute_if_have_crit_recently", need = "CritRecently" },
	-- Skill mang loại GrantsStealth trong file game mà chữ trên gem không nói nó đưa bạn vào Stealth. Chỉ dùng khi build không còn
	-- đường nào khác, và người chơi thấy đó là giả định (`ASSUME.stealth`). giả định: shadowstep_stealth
	UNSURE = { ["Metadata/Items/Gem/SkillGemShadowstep"] = true },
	-- {skill, inst, unsure, ratio, cooldown, resets, shades, gain}: chỉ có khi build có skill vào Stealth, xem `AMBUSH.detect`.
	-- `shades` là số Shade skill đó để lại; bao nhiêu Shade thật sự lặp lại đòn thì xem `AMBUSH.echoes`.
	on = nil,
	-- {shades, sure}: mức đang thử khi `TRUST` đo lại, rỗng là mức app chọn.
	try = {},
}

-- Sát thương đòn Ambush của lần tính `o`, ở mức đang thử. Shade và Darkness chỉ nhân vào đòn này nên không cần PoB tính lại.
function AMBUSH.hit(o)
	local hit, shades = num(o.AmbushHit), AMBUSH.try.shades
	if AMBUSH.try.sure then hit = num(o.AmbushSureHit) end
	-- Support thêm điều kiện dùng làm Shade không lặp lại: khi đó mức nào cũng là 0.
	if shades and num(o.AmbushShades) > 0 then hit = hit * (1 + AMBUSH.ECHO * shades) / (1 + AMBUSH.ECHO * o.AmbushShades) end
	return hit
end

-- Dòng PoB chưa đọc được -> mod. Trả nil khi không phải dòng về Ambush hoặc Darkness.
function AMBUSH.parse(line, parse)
	if line:find("Radius") then return nil end
	local n = line:match("^%+([%d%.]+) to Maximum Darkness$")
	if n then return { modLib.createMod("MaxDarkness", "BASE", tonumber(n), "") } end
	n = line:match("^Regenerate ([%d%.]+) Darkness per second$")
	if n then return { modLib.createMod("DarknessRegen", "BASE", tonumber(n), "") } end
	n = line:match("^Skills that consume Darkness count as consuming ([%d%.]+)%% increased amount of Darkness$")
	if n then return { modLib.createMod("DarknessEffect", "INC", tonumber(n), "") } end
	local plain, found = line:gsub(" with Ambushing Skills$", "")
	if found == 0 then return nil end
	local mods, extra = parse(plain)
	if not mods or extra then return nil end
	for _, m in ipairs(mods) do m[#m + 1] = { type = "Condition", var = "Ambushing" } end
	return mods
end

-- ===== Quái thường =====
-- PoB luôn đánh boss, nên dòng chỉ có tác dụng với quái Rare và Unique cũng làm DPS cao lên. Khi chấm tốc độ dọn quái
-- thì không được tính các dòng đó: `PackShare` là phần DPS còn lại khi bỏ chúng. Chỉ đo khi build có dòng như vậy.
PACK = { on = false }

local function rare_only(mod)
	for _, tag in ipairs(mod) do
		if tag.type == "ActorCondition" and tag.actor == "enemy" and not tag.neg then
			if tag.var == "RareOrUnique" then return true end
			for _, v in ipairs(tag.varList or {}) do if v == "RareOrUnique" then return true end end
		end
	end
	return false
end

function PACK.needed(env, actor, skill)
	if not PACK.on or not env.enemyDB:Flag(nil, "Condition:RareOrUnique") then return false end
	for _, list in pairs(actor.modDB.mods) do
		for _, m in ipairs(list) do if rare_only(m) then return true end end
	end
	for _, m in ipairs(skill.skillModList) do if rare_only(m) then return true end end
	return false
end

function AMBUSH.install()
	local parse = modLib.parseMod
	modLib.parseMod = function(line, combined)
		local mods = AMBUSH.parse(line, parse)
		if mods then return mods end
		return parse(line, combined)
	end
	-- Cây đã nạp trước khi thêm cách đọc này.
	for _, tree in pairs(main.tree) do
		for _, node in pairs(tree.nodes) do
			for _, l in ipairs(node.sd or {}) do
				if l:find("Ambushing Skills") or l:find("Darkness") then tree:ProcessStats(node) break end
			end
		end
	end
	data.skillStatMap["skill_buff_grants_skills_count_as_consuming_darkness_amount_+%"] = {
		modLib.createMod("DarknessEffect", "INC", nil, "", 0, 0, { type = "GlobalEffect", effectType = "Buff" }),
	}
	-- Grim Bargain: hồi Darkness khi vừa chí mạng.
	data.skillStatMap[AMBUSH.REGEN.stat] = {
		modLib.createMod("DarknessRegen", "BASE", nil, "", 0, 0, { type = "Condition", var = AMBUSH.REGEN.need }, { type = "GlobalEffect", effectType = "Buff" }),
		div = 60,
	}
	local calcs = require("Modules.CalcBase")
	local offence = calcs.offence
	calcs.offence = function(env, actor, skill)
		local on = AMBUSH.on
		local main = actor == env.player and skill == actor.mainSkill
		local pack = main and PACK.needed(env, actor, skill)
		if not main or not on and not pack then return offence(env, actor, skill) end
		-- Đo riêng trước, xoá mọi dấu vết, rồi mới để PoB tính như thường.
		local out, mods, keep = actor.output, skill.skillModList, {}
		local count = #mods
		for k, v in pairs(out) do keep[k] = v end
		local function measure(read)
			offence(env, actor, skill)
			local v = read(out)
			for i = #mods, count + 1, -1 do mods[i] = nil end
			for k in pairs(out) do out[k] = nil end
			for k, v in pairs(keep) do out[k] = v end
			return v
		end
		local plain
		if pack then
			local flags = env.enemyDB.mods
			local rare = flags["Condition:RareOrUnique"]
			flags["Condition:RareOrUnique"] = nil
			plain = measure(function(o) return num(o.TotalDPS) end)
			flags["Condition:RareOrUnique"] = rare
		end
		local function finish()
			offence(env, actor, skill)
			if plain and num(out.TotalDPS) > 0 then out.PackShare = math.min(1, plain / out.TotalDPS) end
		end
		if not on then return finish() end
		actor.modDB.conditions.Ambushing = true
		local hit = measure(AMBUSH.per_use)
		actor.modDB.conditions.Ambushing = nil
		local most = AMBUSH.DARKNESS + actor.modDB:Sum("BASE", nil, "MaxDarkness")
		local effect = 1 + actor.modDB:Sum("INC", nil, "DarknessEffect") / 100
		local regen, fills = actor.modDB:Sum("BASE", nil, "DarknessRegen"), AMBUSH.fills(env)
		finish()
		out.AmbushEvery = AMBUSH.every(on.cooldown, num(out.Speed))
		local refill = AMBUSH.refill(most, on.gain, out.AmbushEvery, regen)
		-- giả định: darkness_full
		local held = fills and most or refill
		local darkness = held * effect
		out.AmbushDarkness, out.DarknessHeld, out.DarknessSure = darkness, held, refill
		out.AmbushShades = AMBUSH.echoes(env, on)
		out.AmbushHit = hit * on.ratio * (1 + AMBUSH.PER_DARKNESS * darkness) * (1 + AMBUSH.ECHO * out.AmbushShades)
		out.AmbushSureHit = out.AmbushHit * (1 + AMBUSH.PER_DARKNESS * refill * effect) / (1 + AMBUSH.PER_DARKNESS * darkness)
		if on.eclipse then
			-- Trong lúc Eclipse mọi đòn đều tính như dùng hết Darkness tối đa, dù ngoài đời đang có bao nhiêu.
			local full = most * effect
			out.EclipseHit = out.AmbushHit * (1 + AMBUSH.PER_DARKNESS * full) / (1 + AMBUSH.PER_DARKNESS * darkness)
			out.EclipseSeconds = AMBUSH.eclipse_seconds(on.eclipse, most)
			-- Darkness chắc chắn có mỗi giây khi đánh boss: tự hồi, và phần nhận mỗi lần vào Stealth. Remnant và Impale thì chưa tính.
			out.DarknessPerSecond = refill / out.AmbushEvery
		end
	end
end

-- Darkness chắc chắn có lại giữa hai lần vào Stealth: phần nhận khi vào Stealth cộng phần tự hồi, không vượt Darkness tối đa.
function AMBUSH.refill(most, gain, every, regen)
	return math.min(most, gain + every * regen)
end

-- Đánh boss thì bao lâu (giây) vào Stealth lại được một lần: hồi chiêu dừng trong lúc đang Stealth, nên cộng thêm thời gian đó.
-- nguồn: codex/keywords.json, Stealth ("Skill Cooldowns do not recover while in Stealth")
-- giả định: stealth_time. Coi như đánh ngay khi vào, nên ở trong Stealth đúng một nhịp đánh.
function AMBUSH.every(cooldown, speed)
	return math.max(cooldown, AMBUSH.ENTER) + 1 / math.max(0.1, speed)
end

-- Eclipse kéo dài bao lâu (giây) khi bật với `darkness` Darkness và không nhận thêm: `grace` giây đầu không mất gì, sau đó mỗi
-- giây mất `drain`, giây sau nhiều hơn giây trước một lượng bằng `drain * more`
-- (gem ghi "increasing by 100% each second", hiểu là cộng dồn đều: 1, 2, 3 lần; chữ trong game không nói rõ).
function AMBUSH.eclipse_seconds(e, darkness)
	local seconds, rate = e.grace, e.drain
	if rate <= 0 then return seconds end
	while darkness > rate do
		darkness, seconds, rate = darkness - rate, seconds + 1, rate + e.drain * e.more
	end
	return seconds + darkness / rate
end

-- Chỉ số của Eclipse nếu build có bật skill này (đọc từ dữ liệu gem, không đặt số nào ở đây).
function AMBUSH.find_eclipse()
	for _, active in ipairs(build.calcsTab.mainEnv.player.activeSkillList) do
		local e = active.activeEffect
		for _, set in ipairs(e.grantedEffect.statSets or {}) do
			local v = {}
			for _, s in ipairs(set.constantStats or {}) do v[s[1]] = s[2] end
			local row = set.levels and (set.levels[e.level] or set.levels[1])
			for i, name in ipairs(set.stats or {}) do v[name] = v[name] or row and row[i] end
			local drain = v["eclipse_base_darkness_drain_per_minute"]
			if drain then
				return {
					skill = e.grantedEffect.name, drain = drain / 60, more = num(v["eclipse_darkness_drain_+%"]) / 100,
					grace = num(v["eclipse_duration_until_darkness_drain_starts_ms"]) / 1000, glory = num(v["active_skill_requires_X_glory"]),
				}
			end
		end
	end
	return nil
end

-- Sát thương trung bình của một lần dùng skill.
function AMBUSH.per_use(o)
	local speed = num(o.HitSpeed) > 0 and num(o.HitSpeed) or num(o.Speed)
	return speed > 0 and num(o.TotalDPS) / speed or 0
end

local function stats(output)
	local o = output or build.calcsTab.mainOutput or {}
	local dps = num(o.FullDPS)
	if dps <= 0 then dps = num(o.CombinedDPS) end
	if dps <= 0 then dps = num(o.TotalDPS) end
	-- Build đệ: PoB để DPS của đệ ở bảng riêng.
	if dps <= 0 and o.Minion then dps = num(o.Minion.CombinedDPS) * MINION.many(o) end
	local group = build.mainSocketGroup and build.skillsTab.socketGroupList[build.mainSocketGroup]
	return {
		dps = dps,
		life = num(o.Life),
		energy_shield = num(o.EnergyShield),
		mana = num(o.Mana),
		ehp = num(o.TotalEHP),
		armour = num(o.Armour),
		evasion = num(o.Evasion),
		fire = num(o.FireResist),
		cold = num(o.ColdResist),
		lightning = num(o.LightningResist),
		chaos = num(o.ChaosResist),
		skill = group and group.displayLabel or nil,
		ascendancy = build.spec.curAscendClassName,
	}
end

-- Mã PoB (XML) -> chỉ số.
-- XML build đang nạp: xem nhiều món đồ liên tiếp không phải nạp lại build. Hàm nào nạp build khác phải đặt lại.
local loadedXml

function runeglass_calc_xml(xml)
	loadedXml = nil
	loadBuildFromXML(xml, "runeglass")
	local group = build.skillsTab.socketGroupList[build.mainSocketGroup]
	MINION.open(group and MINION.gem(group))
	local s = stats()
	MINION.on = nil
	return dkjson.encode(s)
end

local function sorted_keys(t)
	local list = {}
	for k in pairs(t or {}) do list[#list + 1] = k end
	table.sort(list)
	return list
end

local function esc(s)
	return (tostring(s):gsub("&", "&amp;"):gsub("<", "&lt;"):gsub(">", "&gt;"):gsub('"', "&quot;"))
end

-- Base cao nhất (theo level yêu cầu) thoả điều kiện, không lấy base chỉ dành cho unique.
local function best_base(pred, level)
	local best, bestLevel
	for key, b in pairs(data.itemBases) do
		local name = b.name or key
		local req = b.req and b.req.level or 0
		if not key:find("Unique") and not name:find("Unique") and not b.hidden and req <= level and pred(b)
			and (not bestLevel or req > bestLevel or (req == bestLevel and name < best)) then
			best, bestLevel = name, req
		end
	end
	return best
end

-- Trang bị trắng làm nền để chỉ số phòng thủ/sát thương có ý nghĩa (build tự tạo chưa có đồ).
local function baseline_items(req)
	local items, slots = {}, {}
	local function put(slot, base)
		if not base then return end
		items[#items + 1] = string.format('<Item id="%d">Rarity: NORMAL\n%s\n</Item>', #items + 1, esc(base))
		slots[#slots + 1] = string.format('<Slot name="%s" itemId="%d"/>', slot, #items)
	end
	for slot, typ in pairs({ Helmet = "Helmet", ["Body Armour"] = "Body Armour", Gloves = "Gloves", Boots = "Boots" }) do
		put(slot, best_base(function(b) return b.type == typ and b.subType == req.defence end, req.level))
	end
	local weapon = req.weapon
	if weapon then
		put("Weapon 1", best_base(function(b) return b.type == weapon end, req.level))
	end
	return table.concat(items, "\n"), table.concat(slots, "")
end

local function gem_of(gemId)
	local v = data.gemsByGameId[gemId]
	return v and (v[1] or select(2, next(v)))
end

-- Mọi loại vũ khí kỹ năng dùng được, xếp theo tên (rỗng với spell).
local function weapon_types(gemId)
	local g = gem_of(gemId)
	local list = {}
	for k in pairs(g and g.grantedEffect and g.grantedEffect.weaponTypes or {}) do list[#list + 1] = k end
	table.sort(list)
	return list
end

-- ===== Bộ đồ rare tầm trung: mặt bằng chung để so các build khác kiểu =====

-- Dòng affix ở giữa khoảng roll: "(10-20)% ..." -> "15% ...".
local function mid_roll(line)
	return (line:gsub("%((%-?[%d%.]+)%-(%-?[%d%.]+)%)", function(x, y)
		local v = (tonumber(x) + tonumber(y)) / 2
		return x:find(".", 1, true) and string.format("%.2f", v) or tostring(math.floor(v))
	end))
end

-- Affix thường (không essence, influence...) bậc cao nhất của `group` ra được trên `base` ở item level `ilvl`.
local function affix_for(base, group, ilvl)
	local best
	for id, m in pairs(data.itemMods.Item) do
		if m.group == group and (m.type == "Prefix" or m.type == "Suffix") and m.level <= ilvl
			and (not best or m.level > best.level or (m.level == best.level and id < best.id)) then
			for i, tag in ipairs(m.weightKey or {}) do
				if base.tags[tag] or tag == "default" then
					if m.weightVal[i] > 0 then best = { id = id, level = m.level, mod = m } end
					break
				end
			end
		end
	end
	return best and best.mod
end

-- Mức đồ của build app dựng. `level`: item level của affix so với level nhân vật; `affixes`: số dòng tốt trên một món rare;
-- `rune`: rune đòi level cao nhất; `sockets`: số ổ jewel cộng thêm. App không có giá của từng affix, nên các mức này là ước lượng:
-- "mid" là đồ mua được với giá vừa phải, "cheap" là đồ ít dòng, bậc thấp, rune thường và không anoint.
-- Một món rare có tối đa 3 prefix và 3 suffix; "mid" chừa một dòng vì hiếm khi mua được món đủ cả 6 dòng tốt.
local GEAR = {
	mid = { level = 0.67, affixes = 5, rune = 100, sockets = 3, anoint = true },
	cheap = { level = 0.5, affixes = 3, rune = 30, sockets = 1, anoint = false },
}
GEAR.now = GEAR.mid
local ARMOUR_LIFE = { "LocalPhysicalDamageReductionRatingPercent", "LocalEvasionRatingIncreasePercent", "LocalEnergyShieldPercent",
	"LocalArmourAndEvasion", "LocalArmourAndEnergyShield", "LocalEvasionAndEnergyShield", "IncreasedLife" }
local RESISTS = { "FireResistance", "ColdResistance", "LightningResistance" }
local WEAPON_AFFIXES = {
	attack = { "LocalPhysicalDamagePercent", "LocalPhysicalDamage", "LocalIncreasedAttackSpeed", "LocalBaseCriticalStrikeChance", "ManaLeechLocalPermyriad" },
	spell = { "GlobalIncreaseSpellSkillGemLevelWeapon", "WeaponSpellDamage", "IncreasedCastSpeed", "SpellCriticalStrikeChance", "ManaRegeneration" },
	minion = { "GlobalIncreaseMinionSpellSkillGemLevelWeapon", "LocalIncreasedSpiritPercent", "MinionLife", "ManaRegeneration" },
}

-- `key`: khoá trong bảng base của PoB (có thể là đường dẫn Metadata), hoặc tên hiện trong game.
local function rare_text(key, groups, level)
	local base = data.itemBases[key]
	if not base then
		for _, k in ipairs(sorted_keys(data.itemBases)) do
			if data.itemBases[k].name == key then base = data.itemBases[k] break end
		end
	end
	if not base then return nil end
	local lines = { "Rarity: RARE", "Runeglass", base.name or key, "Item Level: " .. level, "Implicits: 0" }
	-- Đủ mọi dòng: có base mang dòng bất lợi (nỏ "Cannot load or fire Ammunition").
	local implicits = 0
	for line in (base.implicit or ""):gmatch("[^\n]+") do
		implicits = implicits + 1
		lines[#lines + 1] = mid_roll(line)
	end
	lines[5] = "Implicits: " .. implicits
	for _, group in ipairs(groups) do
		local m = affix_for(base, group, level * GEAR.now.level)
		for _, line in ipairs(m or {}) do lines[#lines + 1] = mid_roll(line) end
	end
	return table.concat(lines, "\n")
end

-- Một món trong phòng thử: {base, implicit = {dòng}, mods = {dòng}} -> chữ của món rare cho PoB.
local function piece_text(p, level)
	local lines = { "Rarity: RARE", "Runeglass", p.base, "Item Level: " .. level, "Implicits: " .. #p.implicit }
	for _, l in ipairs(p.implicit) do lines[#lines + 1] = l end
	for _, l in ipairs(p.mods) do lines[#lines + 1] = l end
	return table.concat(lines, "\n")
end

-- Base rơi ra bình thường: không phải unique, đồ ẩn hay đồ Runeforged.
local function ordinary(key, b)
	return not b.hidden and not b.tags.not_for_sale and not key:find("Unique") and not (b.name or key):find("^Runeforged")
end

-- Loại đồ dùng trong app và khi tìm trên trade. PoB 0.28 tách "Shield" thành ba loại và đổi "Staff/Warstaff" thành "Quarterstaff".
local KINDS = { Targe = "Shield", ["Crest Shield"] = "Shield", ["Tower Shield"] = "Shield", Quarterstaff = "Warstaff" }
local function item_kind(base)
	return base.subType == "Warstaff" and "Warstaff" or KINDS[base.type] or base.type
end

local function weapon_kind(gemId)
	local g = gem_of(gemId)
	if g and g.tags and g.tags.minion then return "minion" end
	return #weapon_types(gemId) > 0 and "attack" or "spell"
end

local function weapon_power(b)
	local w = b.weapon
	if not w then return 0 end
	return ((w.PhysicalMin or 0) + (w.PhysicalMax or 0)) / 2 * (w.AttackRateBase or 1)
end

-- Base vũ khí mạnh nhất của một loại ở level này. Gậy phép và quarterstaff cùng loại "Staff", khác subType.
local function weapon_base(typ, level, kind)
	local best, power
	for key, b in pairs(data.itemBases) do
		local melee = b.subType == "Warstaff"
		if b.type == typ and ordinary(key, b) and not (b.implicit or ""):find("Cannot load") and (typ ~= "Staff" or melee == (kind == "attack")) and (b.req and b.req.level or 0) <= level then
			local p = weapon_power(b) * 1000 + (b.req and b.req.level or 0)
			if not power or p > power or (p == power and key < best) then best, power = key, p end
		end
	end
	return best
end

-- Vài base mạnh nhất của một loại, để đo cả dòng riêng của từng base.
local function weapon_bases(typ, level, kind)
	local list = {}
	for key, b in pairs(data.itemBases) do
		if b.type == typ and ordinary(key, b) and (typ ~= "Staff" or (b.subType == "Warstaff") == (kind == "attack"))
			and (b.req and b.req.level or 0) <= level then
			list[#list + 1] = key
		end
	end
	local function power(key)
		local b = data.itemBases[key]
		return weapon_power(b) * 1000 + (b.req and b.req.level or 0)
	end
	table.sort(list, function(x, y)
		local a, b = power(x), power(y)
		return a > b or (a == b and x < y)
	end)
	return { unpack(list, 1, 8) }
end

local function rare_items(req)
	local items, slots = {}, {}
	-- Build đã chọn xong đồ: dùng đúng các món đó.
	if req.items and #req.items > 0 then
		for i, p in ipairs(req.items) do
			items[i] = string.format('<Item id="%d">%s\n</Item>', i, esc(piece_text(p, req.level)))
			slots[i] = string.format('<Slot name="%s" itemId="%d"/>', p.slot, i)
		end
		return table.concat(items, "\n"), table.concat(slots, "")
	end
	local function put(slot, baseName, groups)
		local text = baseName and rare_text(baseName, groups, req.level)
		if not text then return end
		items[#items + 1] = string.format('<Item id="%d">%s\n</Item>', #items + 1, esc(text))
		slots[#slots + 1] = string.format('<Slot name="%s" itemId="%d"/>', slot, #items)
	end
	local function with(list, ...)
		local out = { unpack(list) }
		for _, v in ipairs({ ... }) do out[#out + 1] = v end
		return out
	end
	for _, typ in ipairs({ "Helmet", "Body Armour", "Gloves", "Boots" }) do
		local groups = with(ARMOUR_LIFE, RESISTS[1], RESISTS[2], RESISTS[3])
		put(typ, best_base(function(b) return b.type == typ and b.subType == req.defence and ordinary("", b) end, req.level), groups)
	end
	-- Không chọn base trang sức theo level: mỗi base có dòng riêng làm lệch phép so sánh.
	put("Ring 1", "Iron Ring", { "IncreasedLife", "IncreasedMana", RESISTS[1], RESISTS[2], "ManaRegeneration" })
	put("Ring 2", "Iron Ring", { "IncreasedLife", "IncreasedMana", RESISTS[3], RESISTS[1], "ManaRegeneration" })
	put("Amulet", "Crimson Amulet", { "IncreasedLife", "BaseSpirit", "AllResistances", "AllAttributes" })
	put("Belt", "Leather Belt", { "IncreasedLife", RESISTS[2], RESISTS[3] })
	local kind = weapon_kind(req.gems[1])
	put("Weapon 1", weapon_base(req.weapon, req.level, kind), WEAPON_AFFIXES[kind])
	return table.concat(items, "\n"), table.concat(slots, "")
end

-- Build do Runeglass tạo (JSON) -> XML của PoB.
local function to_xml(req)
	newBuild()
	local tree = build.spec.tree
	local classId = tree.classNameMap[req.class]
	assert(classId, "không có class " .. tostring(req.class))
	local class = tree.classes[classId]
	req.weapon = req.weapon or weapon_types(req.gems[1])[1] or (req.gear and weapon_kind(req.gems[1]) == "minion" and "Sceptre") or "Staff"
	local itemsXml, slotsXml = (req.gear == "rare" and rare_items or baseline_items)(req)
	local parts = {}
	local function add(s) parts[#parts + 1] = s end
	add('<?xml version="1.0" encoding="UTF-8"?>\n<PathOfBuilding2>\n')
	add(string.format('<Build level="%d" className="%s" mainSocketGroup="1" targetVersion="0_1"/>\n', req.level, esc(req.class)))
	add('<Skills activeSkillSet="1"><SkillSet id="1"><Skill enabled="true" mainActiveSkill="1">\n')
	for i, g in ipairs(req.gems) do
		add(string.format('<Gem gemId="%s" level="%d" quality="0" enabled="true"/>\n', esc(g), i == 1 and req.gem_level or 1))
	end
	add('</Skill>')
	local others = { unpack(req.auras or {}) }
	for _, id in ipairs(req.extras or {}) do others[#others + 1] = id end
	for _, id in ipairs(others) do
		add(string.format('<Skill enabled="true" mainActiveSkill="1"><Gem gemId="%s" level="%d" quality="0" enabled="true"/></Skill>\n', esc(id), req.gem_level))
	end
	add('</SkillSet></Skills>\n')
	local nodes = { unpack(req.nodes) }
	-- Nhân vật xong cốt truyện có sẵn thưởng quest (Spirit, máu, kháng); thưởng phải chọn thì bỏ qua.
	if req.gear == "rare" and req.level >= 65 then
		for id, node in pairs(tree.nodes) do
			if node.isQuestReward and not node.options then nodes[#nodes + 1] = id end
		end
	end
	add(string.format('<Tree activeSpec="1"><Spec treeVersion="%s" classInternalId="%s" ascendancyInternalId="%s" nodes="%s"/></Tree>\n',
		esc(build.spec.treeVersion), tostring(class.integerId), esc(req.ascendancy_id), table.concat(nodes, ",")))
	add(string.format('<Items activeItemSet="1">\n%s\n<ItemSet id="1">%s</ItemSet></Items>\n', itemsXml, slotsXml))
	add(ASSUME.config_xml(req.level))
	add('</PathOfBuilding2>\n')
	return table.concat(parts)
end

-- {class, ascendancy_id, level, defence, nodes[], gems[]} -> chỉ số + XML (để mở trong PoB).
function runeglass_calc_gen(json)
	local req = dkjson.decode(json)
	if req.gear == "rare" then return runeglass_lab_calc(json) end
	req.gem_level = req.gem_level or math.min(20, math.max(1, math.floor(req.level / 5)))
	local xml = to_xml(req)
	loadedXml = nil
	loadBuildFromXML(xml, "runeglass")
	MINION.open(build.skillsTab.socketGroupList[1].gemList[1], true)
	local s = stats()
	s.xml = xml
	s.assumes = { penalty = ASSUME.penalty_now(), minions = ASSUME.minions(function() return s.dps end) }
	MINION.on = nil
	return dkjson.encode(s)
end

-- ===== Tối ưu build tự tạo bằng phép tính của PoB (Giai đoạn C2) =====

-- Kỹ năng đánh chậm hơn PoB tính bao nhiêu lần (chỉ phòng thử build đặt khác 1).
local slowdown = 1

-- ===== Đệ =====
-- PoB tính DPS của một đệ, và mặc định build chỉ có một con. Số đệ đang có, và phần thời gian chúng còn sống, tính ở đây cho mọi nơi trong app:
-- phòng thử build, Cố vấn, "Hợp build?", trang nhân vật. Mỗi lần PoB tính là đếm lại, nên cây, đồ, support hay aura đổi thì số đệ đổi theo.
-- Đệ giữ Spirit theo từng con (`MultipleReservation`): lấp hết Spirit còn lại sau aura và skill khác, giá mỗi con là giá PoB tính sau support.
-- Bầy (`CreatesPackCompanion`): một lần giữ Spirit cho cả bầy, số con ghi trên gem. Raging Spirits: số con tạo mỗi giây nhân thời gian tồn tại.
-- Ravenous Swarm: số con tối đa ghi trên gem ở đúng level.
-- Đệ tạm thời khác thì chưa có dữ liệu về nhịp tạo: tính một con và nói ra.
MINION = {
	-- giả định: minion_lives. Mỗi đệ sống được trung bình bao nhiêu giây khi đánh boss.
	LIVES = 30,
	-- nguồn: codex/keywords.json (Reviving: 8 giây). `MinionRevivalSpeed` của PoB tính từ mốc 7,5 giây, nên chỉ lấy phần nhanh chậm của nó.
	REVIVE = 8, REVIVE_POB = 7.5,
	-- mức app chọn: các đệ không chết đều tăm tắp, nên lấy trung bình quanh mức giả định, từ một nửa tới gấp rưỡi, để số không nhảy bậc khi hồi
	-- sinh nhanh hơn một chút.
	SPREAD = 0.5, STEPS = 20,
	-- Chỉ số ghi số con trong một bầy. nguồn: tên chỉ số trong file gem của PoB.
	PACKS = { "skill_wolf_pack_size", "skill_werewolf_pack_size", "skill_hyena_cackle_size" },
	-- nguồn: codex/skills.json (Raging Spirits): phép Fire có vùng, mỗi 1,5 mét bán kính một con; đạn của phép Fire thì trúng được một con; tối đa 2 con
	-- mỗi lần dùng. PoB: 10 đơn vị là 1 mét.
	SPARK = { skill = "RagingSpiritsPlayer", radius = 15, most = 2 },
	-- Skill tự tạo đệ theo nhịp: chỉ số ghi số con tối đa và số mili giây giữa hai con. nguồn: tên chỉ số trong file gem của PoB, chữ ở
	-- codex/skills.json (Ravenous Swarm). Gem không ghi mỗi con tồn tại bao lâu: coi như ở lại tới hết trận. giả định: swarm_stays
	SWARM = { most = "ravenous_swarm_maximum_swarm_count", every = "base_cooldown_modifiable_repeat_interval_ms" },
	-- Cách đếm đang dùng {least, gap, typed}. nil: chưa mở build theo skill chính nào, giữ đúng ô Count của PoB.
	on = nil,
	seen = {},
}

-- Số đệ mà phần Spirit còn lại (`free`) nuôi được: mỗi con giữ `per`, `extra` con không tốn Spirit, `gap` là số con người chơi chừa lại.
function MINION.fit(free, per, extra, gap)
	return math.max(0, math.max(0, math.floor(free / per)) + extra - gap)
end

-- Phần thời gian một đội `n` con có mặt, khi mỗi con sống trung bình `lives` giây. Luật của game: con chết đầu tiên chờ `revive` giây, con chết
-- thêm trong lúc chờ cộng `revive` chia cho số con đang chết vào giờ chờ chung, hết giờ thì cả đội hồi sinh.
-- nguồn: codex/keywords.json (Reviving)
function MINION.share(n, lives, revive)
	local t, dead, due, sum = 0, 0, nil, 0
	while true do
		local nxt = dead < n and t + lives / (n - dead) or math.huge
		if due and due <= nxt then return (sum + (n - dead) * (due - t)) / (n * due) end
		sum = sum + (n - dead) * (nxt - t)
		t, dead = nxt, dead + 1
		due = (due or t) + revive / dead
	end
end

function MINION.alive(n, lives, revive)
	if not revive or revive <= 0 or n < 1 then return 1 end
	local key = n .. " " .. lives .. " " .. revive
	if not MINION.seen[key] then
		local sum = 0
		for i = 0, MINION.STEPS do
			sum = sum + MINION.share(n, lives * (1 + MINION.SPREAD * (2 * i / MINION.STEPS - 1)), revive)
		end
		MINION.seen[key] = sum / (MINION.STEPS + 1)
	end
	return MINION.seen[key]
end

-- Số đệ có mặt trung bình. Cứ `period` giây lại ra một loạt `n` con, cách nhau `gap` giây, mỗi con tồn tại `lasts` giây. Quá giới hạn thì con cũ
-- nhất mất (nguồn: codex/keywords.json, Limit), nên một con chỉ sống tới khi có thêm `limit` con nữa ra sau nó.
function MINION.present(n, gap, period, lasts, limit)
	if n <= 0 or limit <= 0 then return 0 end
	local total = 0
	for i = 0, n - 1 do
		local volleys, place = math.floor((i + limit) / n), (i + limit) % n
		total = total + math.min(lasts, volleys * period + (place - i) * gap)
	end
	return total / period
end

-- Một lần dùng phép Fire tạo mấy Raging Spirits.
function MINION.sparks(radius, projectile)
	return math.min(MINION.SPARK.most, projectile and 1 or math.floor(radius / MINION.SPARK.radius))
end

-- Phần thời gian đệ còn sống, và số đệ đang đánh tính trung bình.
function MINION.up(o)
	return MINION.alive(o.MinionCount or 1, MINION.LIVES, o.MinionRevive)
end
function MINION.many(o)
	return (o.MinionCount or 1) * MINION.alive(o.MinionCount or 1, MINION.LIVES, o.MinionRevive)
end

-- Số đệ làm tròn, để ghi vào kho: đệ tạm thời thì số có mặt trung bình lẻ.
function MINION.round()
	return math.floor((build.calcsTab.mainOutput.MinionCount or 1) + 0.5)
end

-- Skill của đệ chỉ dùng khi người chơi ra lệnh (Command).
function MINION.commanded(skill)
	for _, set in ipairs(skill.activeEffect.grantedEffect.statSets or {}) do
		for _, s in ipairs(set.stats or {}) do if s == "is_commandable_skill" then return true end end
	end
	return false
end

-- Tay phải bấm phép đó bao nhiêu phần thời gian: lúc nào cũng đủ số con tối đa thì giãn nhịp ra được, tới mức con mới vừa kịp thay con hết hạn.
-- Chưa đủ thì bấm cả trận. Ý nghĩa các số như `MINION.present`.
function MINION.press(n, gap, period, lasts, limit)
	if n <= 0 or limit <= 0 then return 0 end
	local slow = math.huge
	for i = 0, n - 1 do
		local volleys, late = math.floor((i + limit) / n), ((i + limit) % n - i) * gap
		if volleys > 0 then slow = math.min(slow, (lasts - late) / volleys) elseif late > lasts then return 1 end
	end
	return slow > period and period / slow or 1
end

-- Chưa đủ căn cứ để nói mỗi lần dùng tạo được mấy Raging Spirits lúc đánh boss: skill giữ chuột, skill mỗi lúc chỉ có một cái, skill phải tiêu
-- trạng thái của quái, skill cần xác hay quái sắp chết. Curse thì bỏ hẳn: dùng một lần cho cả trận chứ không bấm liên tục. giả định: spark_spells
function MINION.doubtful(e)
	local t = e.skillTypes
	for _, k in ipairs({ "Channel", "Limit", "SkillConsumesFreeze", "SkillConsumesIgnite", "SkillConsumesShock" }) do
		if SkillType[k] and t[SkillType[k]] then return true end
	end
	return FUEL_ALONE[e.id] ~= nil
end

-- Chi phí và số khác của một skill không phải skill chính, tính bằng chính phép tính của PoB. Không đụng tới số của skill chính.
function MINION.other(env, skill)
	local actor, o = env.player, env.player.output
	local copy = {}
	for k, v in pairs(o) do copy[k] = v end
	-- Skill chính giữ Spirit nên không tốn Mana, mà PoB cộng dồn chi phí mỗi giây: bỏ số cũ đi.
	for k in pairs(copy) do if type(k) == "string" and k:find("Cost") then copy[k] = nil end end
	actor.output = copy
	local ok, err = pcall(MINION.raw, env, actor, skill)
	actor.output = o
	if not ok then error(err, 0) end
	return copy
end

-- Phép Fire người chơi tự bấm giữ được nhiều Raging Spirits nhất: {name, id, skill, và khi bấm liên tục: n con mỗi loạt, cách nhau gap giây, period
-- giây một loạt, mỗi loạt bấm casts lần, trung bình có mặt count con}.
-- Trả thêm true khi có phép Fire mà app chưa đủ căn cứ để tính (`MINION.doubtful`).
function MINION.spell(env, lasts, limit)
	local best, odd
	for _, s in ipairs(env.player.activeSkillList) do
		local t, e = s.skillTypes, s.activeEffect.grantedEffect
		if t[SkillType.Spell] and t[SkillType.Fire] and not (t[SkillType.Minion] or t[SkillType.Triggered] or t[SkillType.Persistent] or t[SkillType.SummonsTotem]
			or t[SkillType.AppliesCurse]) and num(e.castTime) > 0 then
			local list, cfg = s.skillModList, s.skillCfg
			local radius = num(s.skillData.radius) * math.sqrt(math.max(0, calcLib.mod(list, cfg, "AreaOfEffect", "AreaOfEffectPrimary")))
			local casts = calcLib.mod(list, cfg, "Speed") / e.castTime
			if num(s.skillData.cooldown) > 0 then casts = math.min(casts, calcLib.mod(list, cfg, "CooldownRecovery") / s.skillData.cooldown) end
			local each = MINION.sparks(radius, t[SkillType.Projectile] or false)
			-- Skill có vùng mà không ghi bán kính (Flame Wall chỉ ghi chiều dài): không biết được mấy con, khác với vùng quá nhỏ.
			local unsized = each == 0 and t[SkillType.Area] and num(s.skillData.radius) == 0
			if unsized or each > 0 and MINION.doubtful(e) then odd = true
			elseif each * casts > 0 then
				local uses = FUEL_USES[e.id]
				local x = { name = e.name, id = s.activeEffect.gemData and s.activeEffect.gemData.gameId, skill = s, n = each, gap = 0, period = 1 / casts, casts = 1 }
				-- nguồn: codex/skills.json (Ember Fusillade: dồn tối đa 10 Ember, bay lên 1,3 giây rồi bắn lần lượt). giả định: spark_volley
				if uses and uses.casts then
					x.casts, x.n = uses.casts, each * uses.casts
					x.gap = num(calcLib.buildSkillInstanceStats(s.activeEffect, e, e.statSets[1]).blazing_cluster_delay_between_projectiles_ms) / 1000
					x.period = uses.casts / casts + num(MINION.other(env, s).Duration)
				end
				x.count = MINION.present(x.n, x.gap, x.period, lasts, limit)
				if not best or x.count > best.count then best = x end
			end
		end
	end
	return best, odd
end

-- Raging Spirits: ghi số con, phần thời gian tay phải bấm phép Fire, và cộng Mana, Life của phép đó vào chi phí mỗi giây của skill chính. Chạy
-- trước khi `MANA` đọc chi phí.
function MINION.pay(env, skill, o)
	local inst = skill.activeEffect.srcInstance or {}
	if skill.activeEffect.grantedEffect.id ~= MINION.SPARK.skill or num(inst.count) > 1 then return end
	local lasts, limit = num(o.Duration), num(o.ActiveMinionLimit)
	local spell, odd = MINION.spell(env, lasts, limit)
	o.MinionLasts = lasts
	o.MinionUnsure = not spell and odd or nil
	o.MinionSource, o.MinionSourceId, o.MinionRate = spell and spell.name, spell and spell.id, spell and spell.n / spell.period or 0
	if not spell then return end
	o.MinionPress = MINION.press(spell.n, spell.gap, spell.period, lasts, limit)
	o.MinionBurst = spell.n > 2 and spell.n or nil -- nguồn: codex/skills.json (Raging Spirits: tối đa 2 con mỗi lần bấm, hơn nữa là bắn theo loạt)
	o.MinionPresent = MINION.present(spell.n, spell.gap, spell.period / o.MinionPress, lasts, limit)
	o.MinionCasts = spell.casts / spell.period * o.MinionPress
	local cost = MINION.other(env, spell.skill)
	for _, k in ipairs({ "Mana", "Life", "LifePercent" }) do
		local each = num(cost[k .. "Cost"])
		if each > 0 then o[k .. "PerSecondCost"] = num(o[k .. "PerSecondCost"]) + each * o.MinionCasts end
	end
end

-- Đang tính skill chính là skill gọi đệ của người chơi.
function MINION.of(actor)
	local main = actor.mainSkill
	return main and main.minion and main.skillTypes[SkillType.Minion] and main or nil
end

function MINION.install()
	local calcs = require("Modules.CalcBase")
	local reserve, offence = calcs.doActorLifeManaSpiritReservation, calcs.offence
	calcs.doActorLifeManaSpiritReservation = function(actor)
		local on, main = MINION.on, MINION.of(actor)
		if not on or not main or not main.skillTypes[SkillType.MultipleReservation] then return reserve(actor) end
		local inst, o, db = main.activeEffect.srcInstance, actor.output, actor.modDB
		local held, low = inst.count, {}
		for _, pool in ipairs({ "Life", "Mana", "Spirit" }) do low[pool] = db.conditions["Low" .. pool] end
		-- Lần thử chỉ để biết giá một con: không để lại mod hay trạng thái nào.
		local extra = main.skillModList:Sum("BASE", main.skillCfg, "MinionFreeSpiritCount")
		local own = rawget(db, "NewMod")
		db.NewMod = function() end
		inst.count, main.skillData.SpiritReservedBase = extra + 1, nil
		local ok, err = pcall(reserve, actor)
		db.NewMod = own
		for pool in pairs({ Life = 1, Mana = 1, Spirit = 1 }) do db.conditions["Low" .. pool] = low[pool] end
		local per = num(main.skillData.SpiritReservedBase)
		local count = on.typed or 1
		if ok and per > 0 then
			local free = o.SpiritUnreserved + per
			local fit = MINION.fit(free, per, extra, 0)
			-- Người chơi đã ghi số đệ trong PoB: giữ khoảng cách với số lấp đầy, nên thêm Spirit thì vẫn thêm được đệ.
			on.gap = on.gap or on.typed and fit - on.typed or 0
			count = math.max(on.least, fit - on.gap)
		end
		inst.count, main.skillData.SpiritReservedBase = count, nil
		local fine, why = pcall(reserve, actor)
		inst.count = held
		if not ok or not fine then error(err or why, 0) end
		o.MinionCount, o.MinionCost, o.MinionSpirit = count, per, per * math.max(0, count - extra)
	end
	calcs.offence = function(env, actor, skill)
		offence(env, actor, skill)
		if actor ~= env.player or skill ~= actor.mainSkill or not MINION.of(actor) then return end
		MINION.read(env, skill, actor.output)
	end
end

-- Ghi vào số của PoB: `MinionCount` số đệ, `MinionHow` đếm bằng cách nào, `MinionRevive` giây hồi sinh của con đầu tiên (không có khi đệ không chết).
function MINION.read(env, skill, o)
	local e, inst = skill.activeEffect.grantedEffect, skill.activeEffect.srcInstance or {}
	-- Loại của chính gem: support có khi thêm loại cho skill.
	local t = e.skillTypes
	local typed = num(inst.count) > 1 and inst.count or nil
	if t[SkillType.MultipleReservation] then
		o.MinionHow = (not MINION.on or MINION.on.typed) and "typed" or "spirit"
		o.MinionCount = o.MinionCount or inst.count or 1
	elseif t[SkillType.CreatesPackCompanion] then
		local stats = calcLib.buildSkillInstanceStats(skill.activeEffect, e, e.statSets[1])
		o.MinionCount, o.MinionHow = 1, "unknown"
		for _, k in ipairs(MINION.PACKS) do if num(stats[k]) > 0 then o.MinionCount, o.MinionHow = stats[k], "pack" end end
	elseif typed then o.MinionCount, o.MinionHow = typed, "typed"
	elseif e.id == MINION.SPARK.skill then
		-- `MINION.pay` đã ghi phép nào tạo và nhịp tạo.
		o.MinionHow, o.MinionCount = "fire", num(o.MinionPresent)
		if o.MinionUnsure then o.MinionHow, o.MinionCount = "unknown", 1 end
	elseif MINION.swarm(skill) then
		local stats = calcLib.buildSkillInstanceStats(skill.activeEffect, e, e.statSets[1])
		-- Dòng trên gem: tốc độ hồi chiêu cũng làm nhịp tạo nhanh hơn. Nhịp tạo chỉ quyết định bao lâu thì đủ đàn.
		local faster = calcLib.mod(skill.skillModList, skill.skillCfg, "CooldownRecovery")
		o.MinionHow, o.MinionCount, o.MinionRate = "swarm", stats[MINION.SWARM.most], 1000 * faster / stats[MINION.SWARM.every]
	else o.MinionCount, o.MinionHow = 1, t[SkillType.Duration] and "unknown" or "one" end
	if num(o.MinionRevivalSpeed) > 0 and not t[SkillType.MinionsAreUndamagable] and not t[SkillType.Duration] then
		o.MinionRevive = o.MinionRevivalSpeed * (t[SkillType.CreatesCompanion] and 1 or MINION.REVIVE / MINION.REVIVE_POB)
	end
end

-- Skill tự tạo đệ theo nhịp ghi sẵn trên gem (`MINION.SWARM`).
function MINION.swarm(skill)
	local effect = skill.activeEffect
	local set = effect.grantedEffect.statSets and effect.grantedEffect.statSets[1]
	local stats = set and calcLib.buildSkillInstanceStats(effect, effect.grantedEffect, set) or {}
	return num(stats[MINION.SWARM.most]) > 0 and num(stats[MINION.SWARM.every]) > 0
end

-- Gem chính của một nhóm skill.
function MINION.gem(group)
	for _, g in ipairs(group.gemList) do
		if g.gemData and g.gemData.grantedEffect and not g.gemData.grantedEffect.support then return g end
	end
end

-- Mở build theo skill chính `inst`: từ đây mỗi lần PoB tính là đếm lại số đệ. `lab`: build app dựng, được phép không có đệ nào.
function MINION.open(inst, lab)
	MINION.on = nil
	local e = inst and inst.gemData and inst.gemData.grantedEffect
	if not e or not e.skillTypes or not e.skillTypes[SkillType.Minion] then return end
	local typed = not lab and num(inst.count) > 1 and inst.count or nil
	MINION.on = { inst = inst, typed = typed, gap = not typed and 0 or nil, least = lab and 0 or 1, lab = lab }
	build.buildFlag = true
	runCallback("OnFrame")
	if lab then MINION.idle(inst) end
end

-- Build app dựng: skill Command phải ra lệnh mới dùng, nên khi PoB chọn sẵn nó thì đổi sang đòn đệ tự đánh mạnh nhất. Không có thì giữ nguyên.
function MINION.idle(inst)
	local main = MINION.of(build.calcsTab.mainEnv.player)
	if not main or not MINION.commanded(main.minion.mainSkill) then return end
	local held, best, most = inst.skillMinionSkill, nil, 0
	local function use(i)
		inst.skillMinionSkill, inst.skillMinionSkillCalcs = i, i
		build.buildFlag = true
		runCallback("OnFrame")
	end
	for i, s in ipairs(main.minion.activeSkillList) do
		if not MINION.commanded(s) then
			use(i)
			local dps = num((build.calcsTab.mainOutput.Minion or {}).CombinedDPS)
			if dps > most then best, most = i, dps end
		end
	end
	use(best or held)
end

-- Ghi build ra file: số đệ app đang đếm cho build app dựng, hoặc số người chơi đã ghi. App tự lấp thì không ghi, để lần sau vẫn đếm lại.
function MINION.save()
	local on, o = MINION.on, build.calcsTab.mainOutput
	if not on or not (on.lab or on.typed) or o.MinionHow ~= "spirit" and o.MinionHow ~= "typed" then return build:SaveDB("runeglass") end
	local held = on.inst.count
	on.inst.count = o.MinionCount
	local xml = build:SaveDB("runeglass")
	on.inst.count = held
	return xml
end

-- ===== Inexorable Critical =====
-- Support này tăng tỉ lệ chí mạng mỗi giây chưa chí mạng, và mất hết ở đòn chí mạng. PoB coi như đã 10 giây chưa chí mạng
-- (`SecondsSinceInevitableCrit`, Modules/ConfigOptions.lua), tức gần như luôn ở mức tối đa, trong khi skill đánh nhanh thì chí mạng
-- mỗi một hai giây. App tính số giây đó từ nhịp đánh và tỉ lệ chí mạng của chính build. Người chơi tự nhập số khác 10 thì giữ số của họ;
-- PoB không ghi số 10 vào file nên không phân biệt được với số mặc định.
INEXORABLE = { VAR = "SecondsSinceInevitableCrit", DEFAULT = 10 } -- nguồn: Path of Building PoE2 0.28.1, Modules/ConfigOptions.lua

-- Một đòn mỗi `every` giây, đòn nào cũng có thể chí mạng với tỉ lệ `chance(% tăng thêm)`. `gain`, `loss`: {rate, cap} mỗi giây của tỉ lệ
-- chí mạng và của Critical Damage Bonus. Trả % tăng trung bình ở mọi đòn, % giảm trung bình ở những đòn chí mạng, và bao lâu
-- mới chí mạng một lần. Tỉ lệ chí mạng tăng đều theo %, nên mức trung bình cho đúng tỉ lệ chí mạng về lâu dài.
-- giả định: crit_ramp. Tính theo giây trọn như PoB, và cả lần dùng skill chỉ thử chí mạng một lần.
function INEXORABLE.cycle(every, gain, loss, chance)
	local left, hits, inc, less = 1, 0, 0, 0
	for n = 1, math.huge do
		local t = math.floor(n * every + 1e-9)
		local up, down = math.min(gain.cap, gain.rate * t), math.max(loss.cap, loss.rate * t)
		local p = chance(up)
		if gain.rate * t >= gain.cap and loss.rate * t <= loss.cap then
			-- Từ đây đòn nào cũng như nhau.
			if p <= 0 then return { inc = up, less = down, seconds = math.huge } end
			hits, inc, less = hits + left / p, inc + left / p * up, less + left * down
			break
		end
		hits, inc, less, left = hits + left, inc + left * up, less + left * p * down, left * (1 - p)
		if left < 1e-9 then break end
	end
	return { inc = inc / hits, less = less, seconds = hits * every }
end

-- Các mod của support ăn theo số giây: `gain` tăng tỉ lệ chí mạng, `loss` giảm Critical Damage Bonus. nil khi skill không có support này.
function INEXORABLE.mods(skill)
	local found
	for key, name in pairs({ gain = "CritChance", loss = "CritMultiplier" }) do
		EMPOWER.each(skill, name, function(list)
			for i = 1, #list do
				local m = list[i]
				if m.name == name then
					for _, tag in ipairs(m) do
						if tag.type == "Multiplier" and tag.var == INEXORABLE.VAR then
							found = found or {}
							found[key] = { mod = m, tag = tag, rate = m.value, cap = skill.skillModList:GetMultiplier(tag.limitVar, skill.skillCfg) }
						end
					end
				end
			end
		end)
	end
	return found and found.gain and found or nil
end

-- PoB ghi tỉ lệ Grenade nổ lần hai vào chỉ số chung của nhân vật chứ không vào skill, nên mỗi lần tính lại thì phần thưởng nhân thêm một lần:
-- 75% tính sáu lần ra gấp 28,7 thay vì 1,75. Bỏ phần của lần tính trước để nó chỉ được tính một lần.
-- nguồn: src/Modules/CalcOffence.lua của PoB, "Grenade Activate Twice"
GRENADE = { SOURCE = "Grenade Activate Twice" }
function GRENADE.install()
	local calcs = require("Modules.CalcBase")
	local offence = calcs.offence
	calcs.offence = function(env, actor, skill)
		local list = actor.modDB.mods.DPS or {}
		for i = #list, 1, -1 do if list[i].source == GRENADE.SOURCE then table.remove(list, i) end end
		return offence(env, actor, skill)
	end
end

function INEXORABLE.install()
	local calcs = require("Modules.CalcBase")
	local offence = calcs.offence
	calcs.offence = function(env, actor, skill)
		local on = INEXORABLE.mods(skill)
		if not on or build.configTab.input[INEXORABLE.VAR] ~= INEXORABLE.DEFAULT then return offence(env, actor, skill) end
		local out, mods, keep = actor.output, skill.skillModList, {}
		local count = #mods
		for k, v in pairs(out) do keep[k] = v end
		-- Đặt thẳng mức muốn đo vào mod, thay cho số giây của PoB (PoB cắt số giây về số nguyên).
		local function set(up, down)
			on.gain.mod.value, on.gain.tag.type = up, "Runeglass"
			if on.loss then on.loss.mod.value, on.loss.tag.type = down, "Runeglass" end
		end
		local function undo()
			for _, x in pairs(on) do x.mod.value, x.tag.type = x.rate, "Multiplier" end
		end
		-- Tỉ lệ chí mạng mỗi đòn (0 đến 1), đã tính cả lần đòn trượt.
		local function crit(up)
			set(up, 0)
			offence(env, actor, skill)
			local sum, n = 0, 0
			for _, hand in ipairs({ "MainHand", "OffHand" }) do
				local o = out[hand]
				if type(o) == "table" and o.CritChance then sum, n = sum + o.CritChance * (o.HitChance or 100), n + 1 end
			end
			local v = n > 0 and sum / n or num(out.CritChance) * (out.HitChance or 100)
			local speed = num(out.HitSpeed) > 0 and num(out.HitSpeed) or num(out.Speed)
			for i = #mods, count + 1, -1 do mods[i] = nil end
			for k in pairs(out) do out[k] = nil end
			for k, w in pairs(keep) do out[k] = w end
			return v / 10000, speed / slowdown
		end
		local ok, r = pcall(function()
			-- Nhịp chí mạng là của đòn đánh thường: đòn Ambush chỉ là một đòn xen vào.
			local ambushing = actor.modDB.conditions.Ambushing
			actor.modDB.conditions.Ambushing = nil
			local low, speed = crit(0)
			local high = crit(on.gain.cap)
			actor.modDB.conditions.Ambushing = ambushing
			-- PoB không cho nhịp đánh thì coi như một đòn mỗi giây: không có nhịp thì DPS cũng bằng 0.
			local loss = on.loss or { rate = 0, cap = 0 }
			local x = INEXORABLE.cycle(1 / (speed > 0 and speed or 1), on.gain, loss, function(up) return low + (high - low) * up / on.gain.cap end)
			set(x.inc, x.less)
			offence(env, actor, skill)
			return x
		end)
		undo()
		if not ok then error(r, 0) end
		out.Inexorable = { support = line_source(on.gain.mod.source), seconds = r.seconds < math.huge and r.seconds or nil, inc = r.inc, most = on.gain.cap, less = -r.less }
	end
end

-- ===== Vòng đánh =====
-- PoB chỉ cho DPS của một phần skill. Skill thật là cả vòng đánh: chuỗi đòn, vụ nổ trễ, sát thương kéo dài, nhịp dành cho
-- skill khác. `CYCLES` (cycles.lua) nói cách ghép, `CYCLE.measure` đo từng phần bằng PoB rồi ghép lại.
-- `on` = {factor, clear, pace, label}: đang chấm skill có vòng đánh. `factor` là sát thương cả vòng so với phần PoB đang tính, nên
-- khi thử từng thay đổi chỉ cần đo một phần; đo lại cả vòng sau mỗi bước lớn.
CYCLE = {
	on = nil,
	-- Quái thường chết hoặc chạy khỏi chỗ trước khi đòn trễ từ mức này (giây) kịp nổ. Ước lượng.
	LATE = 2,
	-- Phần của gem khác gắn kèm, không phải của skill đang xem.
	FOREIGN = { ["Living Lightning"] = true, ["Living Bolt (Attack)"] = true, ["Living Bolt (Spell)"] = true, ["Plague Burst"] = true, ["Ice Fragments"] = true },
}

-- DPS của phần skill PoB đang tính.
function CYCLE.part_dps(o)
	local dps = num(o.CombinedDPS) + (o.Minion and num(o.Minion.CombinedDPS) * MINION.many(o) or 0)
	if dps <= 0 then dps = num(o.TotalDPS) end
	-- Hết charge flask thì không dùng được nữa (`DRINK.install`); mưa tên, bão lửa không phải lúc nào cũng có (`FUEL.install`); không có Charge thì
	-- không dùng được (`FUEL.starved`).
	return FUEL.starved() and 0 or dps / slowdown * (o.FedShare or 1) * (o.UpShare or 1)
end

local function out_dps(o)
	-- Số đã lấy trung bình theo phần thời gian có từng trạng thái (`UPTIME.blend`).
	if o.AveragedDPS then return o.AveragedDPS end
	return CYCLE.part_dps(o) * (CYCLE.on and CYCLE.on.factor or 1)
end

-- Mục tiêu: trung bình có trọng số của log(DPS) và log(EHP), nên tăng 10% DPS
-- và tăng 10% EHP được tính ngang nhau khi weight = 0.5.
-- Với build của người chơi, điểm này chỉ để dò và xếp thứ tự; nhận hay không là việc của `JUDGE`.
-- Đủ Mana hay không: mọi nơi (điểm, luật giữ, "Chỗ yếu", số trên màn hình) đọc ở đây. Luôn có hai mức: không uống flask, và uống đều.
-- Mức uống đều đọc từ flask đang đeo (`DRINK`).
MANA = {}
-- Mana hồi mỗi giây khi đang đánh, chưa kể flask. `ManaLeechGainRate` của PoB gồm cả leech và Mana nhận khi đánh trúng.
function MANA.supply(o)
	return num(o.ManaRegenRecovery) + num(o.ManaLeechGainRate)
end
-- Mana tốn mỗi giây khi đánh liên tục. Phòng thử build đã cộng phần Mana Tempest hút (`UPTIME.blend`).
function MANA.cost(o)
	return num(o.ManaPerSecondCost)
end
-- Phần thời gian đủ Mana để đánh liên tục (0 đến 1). `bare`: không uống flask.
function MANA.uptime(o, bare)
	local cost = MANA.cost(o)
	if cost <= 0 then return 1 end
	return math.max(0, math.min(1, (MANA.supply(o) + (bare and 0 or num(o.FlaskMana))) / cost))
end
function MANA.read(o)
	return DRINK.tell(o, "mana", {
		cost = MANA.cost(o), supply = MANA.supply(o), flask = num(o.FlaskMana),
		bare = MANA.uptime(o, true), uptime = MANA.uptime(o),
	})
end
-- Đang đủ mà thành thiếu, ở một trong hai mức: build không cần flask thì không bị đổi thành build phải uống flask. Phòng thử build thì chỉ xét mức
-- uống đều (`JUDGE.drinks`): kho nhận build phải uống flask Mana, có ghi nhãn trên thẻ.
function MANA.lost(was, o)
	-- mức app chọn: 1 là trả đủ mọi lúc, theo định nghĩa của `MANA.uptime`
	for _, bare in ipairs(JUDGE.drinks and { false } or { true, false }) do
		if MANA.uptime(was, bare) >= 1 and MANA.uptime(o, bare) < 1 then return true end
	end
	return false
end

-- ===== Mana và Life từ flask đang đeo =====
-- Lượng hồi mỗi lần uống nhân số lần uống chia độ dài trận. Lượng hồi, thời gian hồi và charge lấy từ flask, thắt lưng và passive của build
-- theo đúng cách Path of Building ghi ở ô thông tin của flask. nguồn: Path of Building PoE2 0.28.1, `AddItemTooltip` trong
-- Classes/ItemsTab.lua. Vào trận với flask đầy charge, và không tính charge từ giết quái trong trận. Ô flask trống thì được 0.
-- Chưa tính: Mana, Life có sẵn lúc vào trận, phần hồi bị thừa khi một lần uống nhiều hơn chỗ trống, và phần flask Life phải dùng để cứu mạng.
DRINK = {
	-- Độ dài một trận (giây), dùng chung cho Mana, Life và quy tắc chọn flask, charm (`FLASK`). giả định: fight_length
	FIGHT = 120,
	-- `TRUST` đang thử: độ dài trận khác, hay không uống loại flask đó. giả định: mana_flask, life_flask
	at = nil, off = { mana = false, life = false },
	KINDS = { mana = "Mana", life = "Life" },
	-- nguồn: codex/uniques.json (Killjoy, Reverie). Path of Building không đọc hai dòng này.
	NO_LIFE = { "Flasks do not recover Life", "Cannot use Life Flasks" },
	-- Đánh một đòn là tiêu charge của flask, nên đánh liên tục thì không còn charge để uống.
	-- nguồn: codex/passives.json, Trarthan Ingenuity: Grenade tiêu charge của flask Mana.
	GRENADES = 33420, GRENADE_CHARGES = 10,
	-- nguồn: codex/uniques.json, The Lethal Draw: đòn bằng cung tiêu charge của flask Life.
	BOWS = "Bow Attacks consume 10% of your maximum Life Flask Charges",
	-- Charge nhận từ một bầy khi chạy map: 10 quái Normal (cùng cỡ bầy với `AIM.clear`), mỗi con Power 1 cho nửa Power. Magic, Rare cho nhiều hơn
	-- nên số thật thường cao hơn. nguồn: codex/keywords.json, Flask và Power. giả định: kill_charges
	PACK = 10 * 0.5,
}

-- Charge mỗi giây từ giết quái khi chạy map, theo số bầy mỗi phút.
function DRINK.kills(packs)
	return packs * DRINK.PACK / 60
end

function DRINK.fight()
	return DRINK.at or DRINK.FIGHT
end

-- Dòng "more Recovery if used while on Low Mana/Life" của flask: PoB bỏ qua. Người chơi hay uống lúc nguy, nhưng không phải lần nào cũng
-- vậy: tính một nửa. giả định: flask_low
function DRINK.low(item)
	local more = 1
	for _, l in ipairs(item.explicitModLines) do
		local low = l.line:match("(%d+)%% more Recovery if used while on Low")
		if low then more = more + tonumber(low) / 200 end
	end
	return more
end

-- Một flask trong build này: {kind, each: hồi mỗi lần, slow: phần không hồi ngay, duration, max, used, gain: charge mỗi giây, skip: tỉ lệ
-- uống không tốn charge}. `db`: modDB của nhân vật.
function DRINK.read(db, o, item)
	local kind = item.base.flask.life and "life" or item.base.flask.mana and "mana"
	if not kind then return nil end
	local d, K = item.flaskData, DRINK.KINDS[kind]
	local function inc(...) return 1 + db:Sum("INC", nil, ...) / 100 end
	local instant = math.min(1, (d.instantPerc + db:Sum("BASE", nil, "FlaskInstantRecovery", K .. "FlaskInstantRecovery")) / 100)
	local longer = inc("FlaskDuration")
	local all = d[kind .. "Base"] * inc("Flask" .. K .. "Recovery") * db:More(nil, "Flask" .. K .. "Recovery") 
		* (1 + db:Sum("INC", { actor = "player" }, "FlaskEffect") / 100) * DRINK.low(item)
	if kind == "life" then all = all * db:More(nil, "FlaskLifeRecoveryLowLife") end
	local slow = all * (1 - instant) * longer
	return {
		kind = kind, each = all * instant + slow * num(o[K .. "RecoveryRateMod"] or 1), slow = slow,
		duration = instant < 1 and d.duration * longer / inc("FlaskRecoveryRate") / inc("Flask" .. K .. "RecoveryRate") or 0,
		max = d.chargesMax,
		used = math.floor(d.chargesUsed * inc("FlaskChargesUsed", K .. "FlaskChargesUsed") * db:More(nil, "FlaskChargesUsed", K .. "FlaskChargesUsed") + 1e-9),
		gain = (d.gainBase + db:Sum("BASE", nil, "FlaskChargesGenerated", K .. "FlaskChargesGenerated")) * d.gainMod
			* (1 + (d.gainInc + db:Sum("INC", nil, "FlaskChargesGained", K .. "FlaskChargesGained")) / 100),
		skip = math.min(1, db:Sum("BASE", nil, "FlaskChanceNotConsumeCharges") / 100),
		-- Charge nhận từ giết quái được nhân bao nhiêu.
		more = d.gainMod * (1 + (d.gainInc + db:Sum("INC", nil, "FlaskChargesGained", K .. "FlaskChargesGained")) / 100),
	}
end

-- Uống được mấy lần trong `fight` giây: đủ charge tới đâu uống tới đó, và mỗi lần phải chờ lần trước hồi xong.
-- mức app chọn: flask hồi ngay thì coi như cách nhau ít nhất một giây. `kills`: charge mỗi giây từ giết quái, chưa nhân dòng "increased Charges
-- gained"; bỏ trống là đánh boss, không có quái để giết.
function DRINK.uses(r, fight, kills)
	local charges = math.floor((r.max + (r.gain + (kills or 0) * (r.more or 1)) * fight) / math.max(1, r.used) + 1e-9)
	return math.min(r.skip < 1 and charges / (1 - r.skip) or math.huge, fight / math.max(1, r.duration))
end

-- Skill đang đánh có tiêu charge của loại flask nào không: {mana, life}. Support Ambrosia và support Bleeding cùng kiểu thì PoB đọc được
-- phần trăm charge tiêu mỗi đòn. nguồn: codex/supports.json
function DRINK.taken(env, actor, skill)
	if not skill then return {} end
	local types, bow = skill.skillTypes, false
	for _, item in pairs(actor.itemList or {}) do bow = bow or (item.raw or ""):find(DRINK.BOWS, 1, true) ~= nil end
	local function eats(K) return skill.skillModList:Sum("BASE", skill.skillCfg, "Multiplier:" .. K .. "FlaskMaxChargesPercent") > 0 end
	return {
		mana = env.allocNodes[DRINK.GRENADES] and types[SkillType.Grenade] or eats("Mana"),
		life = bow and types[SkillType.Attack] and types[SkillType.Bow] or eats("Life"),
	}
end

-- Skill tiêu charge flask để mạnh thêm (Ambrosia, Concoct): trong `fight` giây chỉ có charge lúc đầu và charge tự hồi, nên chỉ chừng này phần
-- số lần dùng có thưởng (0 đến 1). `eaten`: charge mỗi lần dùng tiêu, `speed`: số lần dùng mỗi giây. Trả thêm số lần có thưởng.
-- Coi như đánh liên tục cả trận; PoB cũng làm tròn xuống số charge mỗi lần tiêu.
function DRINK.fed(r, eaten, speed, fight)
	if eaten <= 0 or speed <= 0 then return 1, 0 end
	local times = math.floor((r.max + r.gain * fight) / eaten + 1e-9)
	return math.min(1, times / (speed * fight)), times
end

-- Flask loại `kind` đang đeo, đọc theo build đang tính.
function DRINK.worn(env, actor, kind)
	local tab, swap = build.itemsTab, env.override
	for _, name in ipairs({ "Flask 1", "Flask 2" }) do
		local item = tab.items[tab.slots[name].selItemId]
		if swap and swap.repSlotName == name then item = swap.repItem end
		local r = item and item.base and item.base.flask and DRINK.read(actor.modDB, actor.output, item)
		if r and r.kind == kind then return r end
	end
	return nil
end

-- PoB cộng thưởng của charge đã tiêu cho mọi lần dùng, như thể charge không bao giờ hết. Tính hai lần, có và không có thưởng, rồi lấy trung bình
-- theo phần số lần có thưởng (`DRINK.fed`). Áp cho mọi support mà `DRINK.taken` nhận ra. giả định: fight_length
-- Grenade với Trarthan Ingenuity thì khác: hết charge là không ném được nữa ("require consuming"), nên cả đòn chỉ có chừng đó lần
-- (`FedShare`, đọc ở `CYCLE.part_dps`). Dòng cho cung của The Lethal Draw thì PoB không cộng sát thương nào, nên không có gì để bớt.
function DRINK.install()
	local calcs = require("Modules.CalcBase")
	local offence = calcs.offence
	local function with(kinds, env, actor, skill)
		local kind = table.remove(kinds)
		if not kind then return offence(env, actor, skill) end
		local var = "Multiplier:" .. DRINK.KINDS[kind] .. "FlaskMaxChargesPercent"
		local percent, r = skill.skillModList:Sum("BASE", skill.skillCfg, var), DRINK.worn(env, actor, kind)
		local rest = function(...) return with({ unpack(kinds) }, ...) end
		if not r then return rest(env, actor, skill) end
		local times, eaten = 0, math.floor(r.max * percent / 100)
		local lines, share = EMPOWER.part(rest, env, actor, skill, var, function(m) return m.name == var end, function(on)
			local part
			part, times = DRINK.fed(r, eaten, num(on.Speed) / slowdown, DRINK.fight())
			return part
		end)
		if #lines > 0 then actor.output.FedLines = { names = EMPOWER.names(lines), share = share, uses = times, eaten = eaten, fight = DRINK.fight() } end
	end
	calcs.offence = function(env, actor, skill)
		if actor ~= env.player then return offence(env, actor, skill) end
		local kinds = {}
		for _, kind in ipairs({ "life", "mana" }) do
			if skill.skillModList:Sum("BASE", skill.skillCfg, "Multiplier:" .. DRINK.KINDS[kind] .. "FlaskMaxChargesPercent") > 0 then kinds[#kinds + 1] = kind end
		end
		with(kinds, env, actor, skill)
		if env.allocNodes[DRINK.GRENADES] and skill.skillTypes[SkillType.Grenade] then
			local o, r = actor.output, DRINK.worn(env, actor, "mana")
			local share, times = 0, 0
			if r then share, times = DRINK.fed(r, DRINK.GRENADE_CHARGES, num(o.Speed) / slowdown, DRINK.fight()) end
			local names = setmetatable({ build.spec.nodes[DRINK.GRENADES].dn }, { __jsontype = "array" })
			o.FedShare, o.FedLines = share, { names = names, share = share, uses = times, eaten = DRINK.GRENADE_CHARGES, fight = DRINK.fight(), needed = true }
		end
	end
end

-- Ghi vào số của PoB: `FlaskMana`, `FlaskLife` là Mana, Life mỗi giây từ flask, `FlaskUse` là mỗi lần hồi bao nhiêu và uống mấy lần.
function DRINK.measure(env, actor, skill)
	local o, db, tab = actor.output, actor.modDB, build.itemsTab
	local use, got = {}, { mana = 0, life = 0 }
	local swap, no_life = env.override, db:Flag(nil, "CannotRecoverLifeOutsideLeech") or db:Flag(nil, "LifeFlaskDoesNotApply")
	for _, item in pairs(actor.itemList or {}) do
		for _, line in ipairs(DRINK.NO_LIFE) do no_life = no_life or (item.raw or ""):find(line, 1, true) ~= nil end
	end
	local taken = DRINK.taken(env, actor, skill)
	for _, name in ipairs(db:Flag(nil, "FlasksDoNotApplyToPlayer") and {} or { "Flask 1", "Flask 2" }) do
		local item = tab.items[tab.slots[name].selItemId]
		if swap and swap.repSlotName == name then item = swap.repItem end
		local r = item and item.base and item.base.flask and DRINK.read(db, o, item)
		if r and not DRINK.off[r.kind] and not taken[r.kind] then
			local n = DRINK.uses(r, DRINK.fight())
			local function add(kind, each)
				if each <= 0 or kind == "life" and no_life then return end
				local u = use[kind] or { total = 0, uses = 0 }
				u.total, u.uses = u.total + each * n, u.uses + n
				use[kind], got[kind] = u, u.total / DRINK.fight()
			end
			add(r.kind, r.each)
			if r.kind == "mana" and db:Flag(nil, "ManaFlaskAppliesToLife") then add("life", r.slow * num(o.LifeRecoveryRateMod or 1)) end
		end
	end
	o.FlaskMana, o.FlaskLife, o.FlaskUse = got.mana, got.life, use
end

-- Thêm vào số của `MANA.read`, `LIFE.read` cách ra được số từ flask, để màn hình nói rõ tính cho trận nào.
function DRINK.tell(o, kind, r)
	local u = o.FlaskUse and o.FlaskUse[kind]
	r.fight, r.uses, r.each = DRINK.fight(), u and u.uses or 0, u and u.total / u.uses or 0
	return r
end

-- ===== Life mất khi đánh =====
-- Blood Magic, Lifetap, Tukohama's Brew... đổi chi phí Mana sang Life: hết thiếu Mana nhưng mỗi đòn mất Life. Cùng cách tính với Mana: Life tốn mỗi
-- giây so với Life hồi được khi đang đánh, ở hai mức không uống flask Life và uống đều. Không trả nổi thì không đánh liên tục được.
-- Chưa tính: Life từ Remnant và Recoup, và phần flask phải dùng để hồi lại sau khi ăn đòn.
LIFE = {}
-- Life tốn mỗi giây khi đánh liên tục; có skill tốn theo phần trăm Life tối đa.
function LIFE.cost(o)
	return num(o.LifePerSecondCost) + num(o.LifePercentPerSecondCost) / 100 * num(o.Life)
end
-- Life hồi mỗi giây khi đang đánh, chưa kể flask. Build tự mất Life vì nguồn khác (Infernalist tự cháy) thì `LifeRegenRecovery` âm: phần đó mất
-- cả khi không đánh, không phải giá của skill, nên coi là không hồi được gì chứ không cộng vào chi phí.
function LIFE.supply(o)
	return math.max(0, num(o.LifeRegenRecovery)) + num(o.LifeLeechGainRate)
end
-- Phần thời gian trả nổi Life để đánh liên tục (0 đến 1). `bare`: không uống flask.
function LIFE.uptime(o, bare)
	local cost = LIFE.cost(o)
	if cost <= 0 then return 1 end
	return math.max(0, math.min(1, (LIFE.supply(o) + (bare and 0 or num(o.FlaskLife))) / cost))
end
function LIFE.read(o)
	return DRINK.tell(o, "life", {
		cost = LIFE.cost(o), supply = LIFE.supply(o), flask = num(o.FlaskLife),
		bare = LIFE.uptime(o, true), uptime = LIFE.uptime(o),
	})
end
-- Đang trả nổi mà thành không trả nổi, ở một trong hai mức (như `MANA.lost`).
function LIFE.lost(was, o)
	-- mức app chọn: 1 là trả đủ mọi lúc, theo định nghĩa của `LIFE.uptime`
	for _, bare in ipairs({ true, false }) do
		if LIFE.uptime(was, bare) >= 1 and LIFE.uptime(o, bare) < 1 then return true end
	end
	return false
end
-- Phần thời gian đánh được khi đánh liên tục: phải đủ cả Mana lẫn Life. `bare`: không uống flask nào.
function LIFE.sustain(o, bare)
	return math.min(MANA.uptime(o, bare), LIFE.uptime(o, bare))
end

-- Phần Life mà Mana đỡ thay khi ăn đòn ("Damage taken from Mana before Life"), lấy hệ được đỡ nhiều nhất.
function MANA.shield(o)
	local most = 0
	for _, k in ipairs(RESULT.HITS) do most = math.max(most, num(o[k .. "ManaEffectiveLife"]) - num(o.LifeRecoverable)) end
	return most
end
-- PoB tính phần đó như thể Mana luôn đầy lúc ăn đòn (`output.ManaUnreserved` trong CalcDefence.lua). Đánh liên tục mà không đủ Mana thì lúc
-- ăn đòn Mana đã cạn: tính thêm phần phòng thủ với Mana bằng 0. Ở mức app chọn, số chính giữ như PoB và số khi cạn nằm riêng trong
-- `output.Dry`, để `JUDGE` đòi thay đổi phải đúng ở cả hai. Khi `TRUST` thử không uống flask Mana hay thử độ dài trận khác thì lấy luôn số khi
-- cạn, là đầu xấu nhất. Đã thử không uống loại flask nào, nên dòng cần đang uống hay vừa uống flask đó cũng không có tác dụng. giả định: mana_full
function MANA.install()
	local calcs = require("Modules.CalcBase")
	local offence, initEnv = calcs.offence, calcs.initEnv
	calcs.offence = function(env, actor, skill)
		offence(env, actor, skill)
		if actor ~= env.player then return end
		local o = actor.output
		MINION.pay(env, skill, o)
		DRINK.measure(env, actor, skill)
		-- giả định: mana_full. Mốc 0 là Mana không đỡ gì, mốc 1 là đánh liên tục vẫn đủ Mana: hai trường hợp đó không phải tính lại.
		if MANA.shield(o) <= 0 or MANA.uptime(o) >= 1 then return end
		local keep, mana, worst = {}, o.ManaUnreserved, DRINK.off.mana or DRINK.at
		if not worst then for k, v in pairs(o) do keep[k] = v end end
		o.ManaUnreserved = 0
		calcs.buildDefenceEstimations(env, actor)
		o.ManaUnreserved = mana
		if worst then return end
		local dry = { TotalEHP = o.TotalEHP }
		for _, k in ipairs(RESULT.HITS) do dry[k .. "MaximumHitTaken"] = o[k .. "MaximumHitTaken"] end
		for k in pairs(o) do o[k] = nil end
		for k, v in pairs(keep) do o[k] = v end
		o.Dry = dry
	end
	calcs.initEnv = function(...)
		local out = { initEnv(...) }
		for kind, off in pairs(DRINK.off) do
			if off then
				for item in pairs(out[1].flasks) do if item.base.flask[kind] then out[1].flasks[item] = nil end end
			end
		end
		return unpack(out, 1, table.maxn(out))
	end
	local class = common.classes.ConfigTab
	local original = class.BuildModList
	class.BuildModList = function(self, ...)
		local input = self.configSets[self.activeConfigSetId].input
		-- Kể cả ô người chơi tự tích.
		local kept = {}
		for _, k in ipairs(MANA.ticks(input)) do kept[k], input[k] = input[k], nil end
		local out = original(self, ...)
		for k, v in pairs(kept) do input[k] = v end
		return out
	end
end
-- Các ô về flask trong PoB phải bỏ ở mức đang thử: đang uống, và vừa uống trong 8 giây. Ô chung "đang có flask chạy" chỉ bỏ khi không còn loại
-- flask nào khác đang tích hay đang đeo.
MANA.TICKS = {
	mana = { "conditionUsingManaFlask", "conditionUsedManaFlaskInPast8Sec" },
	life = { "conditionUsingLifeFlask", "conditionUsedLifeFlaskInPast8Sec" },
}
function MANA.ticks(input)
	local off = DRINK.off
	if not off.mana and not off.life then return {} end
	local out, other = {}, false
	for kind, list in pairs(MANA.TICKS) do
		for _, k in ipairs(list) do
			if off[kind] then out[#out + 1] = k else other = other or input[k] == true end
		end
	end
	local tab = build and build.itemsTab
	for _, name in ipairs({ "Flask 1", "Flask 2" }) do
		local slot = tab and tab.slots[name]
		local item = slot and slot.active and tab.items[slot.selItemId]
		local flask = item and item.base and item.base.flask or nil
		other = other or flask ~= nil and not (off.mana and flask.mana or off.life and flask.life)
	end
	if not other then out[#out + 1] = "conditionUsingFlask" end
	return out
end

-- ===== Điều kiện dùng do support thêm =====
-- Hit and Run, Dauntless, Combo Finisher... cho nhiều sát thương hoặc tốc độ, đổi lại chỉ được dùng skill khi đủ điều kiện (chạy 10 mét, đứng
-- yên, đủ Combo, đủ Glory...). PoB không tính điều kiện đó: số đo ra như thể đánh liên tục. App chưa đo được mỗi điều kiện mất bao lâu, nên:
-- build của người chơi giữ số của PoB và nói rõ (`ASSUME.usage`), còn thêm một viên như vậy thì luôn là đánh đổi (`JUDGE.broken`); phòng
-- thử build thì tháo viên đó ra khi đo và không tự chọn, để build dựa vào nó không đứng trên nhờ số không có thật.
-- giả định: usage_condition
USAGE = {
	-- Hai loại điều kiện PoB không xếp vào `HasUsageCondition`: cần Glory (Meginord's Pride, Zerphi's Infamy), và nghỉ 10 giây khi dùng dồn
	-- (Cadence). nguồn: `constantStats` của PoB; chữ trên gem ở codex/supports.json (formulas.lua giữ khớp).
	STATS = { active_skill_requires_X_glory = "condition", support_measured_speed_disabled_ms = "pause" },
	-- Tên viên đang bị tháo ra trong phòng thử build; nil ngoài phòng thử.
	held = nil,
}

-- "condition": skill thành skill có điều kiện dùng (Conditional). "pause": dùng dồn thì phải nghỉ. nil: support thường.
function USAGE.kind(e)
	if not (e and e.support) then return nil end
	for _, t in ipairs(e.addSkillTypes or {}) do if t == SkillType.HasUsageCondition then return "condition" end end
	for _, set in ipairs(e.statSets or {}) do
		for _, s in ipairs(set.constantStats or {}) do if USAGE.STATS[s[1]] then return USAGE.STATS[s[1]] end end
	end
	return nil
end

-- Các viên như vậy đang tác dụng lên skill PoB đang tính: {[nhóm] = tên}. Bậc khác của cùng một viên là cùng một điều kiện.
function USAGE.of(skill)
	local out = {}
	for _, e in ipairs(skill and skill.effectList or {}) do
		local g = e.grantedEffect
		if USAGE.kind(g) then out[g.gemFamily and g.gemFamily[1] or g.name] = g.name end
	end
	return out
end

-- Có điều kiện nào trước đó chưa có không.
function USAGE.added(was, now)
	for kind in pairs(now or {}) do if not (was and was[kind]) then return true end end
	return false
end

function USAGE.install()
	local calcs = require("Modules.CalcBase")
	local offence = calcs.offence
	calcs.offence = function(env, actor, skill)
		offence(env, actor, skill)
		if actor == env.player then actor.output.UsageLimits = USAGE.of(skill) end
	end
end

-- Bật cờ này thì điểm phòng thủ lấy 75% từ đòn lớn nhất chịu được và 25% từ EHP, sát thương nhân phần đủ mana, thiếu thuộc tính và kháng
-- thì trừ điểm. Phòng thử build bật (đồ ở đó là giả định); Cố vấn và "Hợp build?" cũng bật, qua `with_player_build`.
local planGear = false
-- Đang xem build của người chơi (`with_player_build`): không tự bán thứ họ chọn mà PoB không đo được.
local playing = false

-- Phần sát thương lọt qua né và chặn (0,01 tới 1), theo loại đòn đang chọn trong PoB.
local function taken_share(o)
	return math.max(0.01, (1 - num(o.ConfiguredNotHitChance) / 100) * (o.ConfiguredDamageChance and num(o.ConfiguredDamageChance) / 100 or 1))
end

-- EHP của PoB đếm theo số đòn nguyên nên nhảy bậc: thêm máu có khi làm nó giảm. Khi chọn đồ và passive,
-- phần lớn điểm phòng thủ lấy từ đòn lớn nhất chịu được (tăng đều) và tỉ lệ né, chặn.
-- giả định: defence_hits
local MAX_HITS = { Physical = 1, Fire = 1, Cold = 1, Lightning = 1, Chaos = 0.5 }
local function defence_score(o)
	local ehp = math.log(num(o.TotalEHP) + 1)
	if not planGear then return ehp end
	-- Phòng thử build chọn bằng chính điểm này, nên bản đánh liên tục thiếu Mana thì chấm theo số khi Mana cạn. Build của người chơi thì điểm
	-- chỉ để dò, việc đó `JUDGE` đã xét.
	local hits = not playing and o.Dry or o
	ehp = math.log(num(hits.TotalEHP) + 1)
	local sum, weight = 0, 0
	-- Miễn nhiễm một hệ (Chaos Inoculation) thì PoB trả vô cực: chặn lại, vì các hệ khác vẫn giết được.
	local cap = 2 * num(hits.PhysicalMaximumHitTaken) + 1
	for typ, k in pairs(MAX_HITS) do
		sum = sum + k * math.log(math.min(num(hits[typ .. "MaximumHitTaken"]), cap) + 1)
		weight = weight + k
	end
	local hold = sum / weight - math.log(taken_share(o))
	-- Có Runic Ward thì PoB đếm số đòn chịu được nhảy vọt (25 Ward làm EHP gấp đôi, một rune khác làm gấp 14 lần),
	-- nên chỉ tin EHP tới mức thường thấy so với đòn lớn nhất. Ward vẫn được tính trong đòn lớn nhất.
	-- giả định: ward_ehp
	if num(o.Ward) > 0 then ehp = math.min(ehp, hold + math.log(1.2)) end
	-- giả định: defence_mix
	return 0.25 * ehp + 0.75 * hold
end

-- Thiếu bao nhiêu thuộc tính thì còn bỏ qua: 30 khi đồ chưa chọn (đồ sẽ bù), 0 khi đang chọn đồ.
-- giả định: attribute_slack
local attributeSlack = 30
-- Mỗi điểm kháng nguyên tố thiếu so với 75% trừ bao nhiêu điểm.
-- giả định: resist_loss
local resistPenalty = 0.01
-- Cố vấn, trước bước trang bị: đồ sẽ bù thuộc tính rẻ hơn gem và passive, nên thiếu thì phạt nhẹ.
local gearLater = false

-- ===== Hướng build (cố vấn, "Hợp build?" và phòng thử build dùng chung) =====
-- Cùng một DPS nhưng build có thể theo hướng rất khác: hệ sát thương, chí mạng hay sát thương theo thời gian,
-- đánh boss hay dọn quái. `aim` = {type, style, clear, floor} là hướng đang theo; nil thì mục tiêu là DPS tổng.
local aim = nil
local AIM = { TYPES = { "Physical", "Fire", "Cold", "Lightning", "Chaos" } }
-- Sát thương lệch hướng vẫn có ích nhưng chỉ tính một phần, vì passive và đồ về sau không tăng được nó.
AIM.OFF_TYPE, AIM.OFF_STYLE = 0.4, 0.6
-- Chạy giữa hai bầy quái mất bao nhiêu giây ở tốc độ gốc.
-- giả định: pack_walk
AIM.WALK = 2

-- Build của đệ: sát thương nằm ở bảng riêng.
function AIM.source(o)
	return num(o.CombinedDPS) <= 0 and num(o.TotalDPS) <= 0 and o.Minion or o
end

-- Tay người chơi có rảnh không: đệ, skill tự chạy hay totem đánh thay. Raging Spirits thì không rảnh, vì phải bấm phép Fire tạo ra chúng.
function MINION.hands_free(o, types)
	if num(o.MinionPress) > 0 then return false end
	return AIM.source(o) ~= o or types[SkillType.Persistent] or types[SkillType.Triggered] or types[SkillType.SummonsTotem] or false
end

-- Đòn đánh bằng vũ khí: PoB để nhiều số theo từng tay, lấy trung bình các tay có số.
function AIM.read(m, key)
	if num(m[key]) > 0 and key ~= "CritEffect" then return num(m[key]) end
	local sum, n = 0, 0
	for _, hand in ipairs({ "MainHand", "OffHand" }) do
		local v = num(m[hand] and m[hand][key])
		if v > 0 then sum, n = sum + v, n + 1 end
	end
	return n > 0 and sum / n or num(m[key])
end

-- Phần của từng hệ trong DPS, phần của sát thương theo thời gian, và chí mạng.
function AIM.split(o)
	local m = AIM.source(o)
	local hits, sum = {}, 0
	for _, t in ipairs(AIM.TYPES) do
		local v = AIM.read(m, t .. "HitAverage")
		hits[t], sum = v, sum + v
	end
	local dot = {
		Chaos = num(m.TotalPoisonDPS or m.PoisonDPS) + num(m.CausticGroundDPS) + num(m.DecayDPS),
		Fire = num(m.TotalIgniteDPS or m.IgniteDPS) + num(m.BurningGroundDPS),
		Physical = num(m.TotalBleedDPS or m.BleedDPS),
	}
	local own = 0
	for _, t in ipairs(AIM.TYPES) do own = own + num(m[t .. "Dot"]) end
	local dots = 0
	for _, t in ipairs(AIM.TYPES) do
		dot[t] = num(dot[t]) + (own > 0 and num(m.TotalDot) * num(m[t .. "Dot"]) / own or 0)
		dots = dots + dot[t]
	end
	local hitDps = sum > 0 and num(m.TotalDPS) or 0
	local total = hitDps + dots
	local share = {}
	for _, t in ipairs(AIM.TYPES) do
		share[t] = total > 0 and ((sum > 0 and hitDps * hits[t] / sum or 0) + dot[t]) / total or 0
	end
	return share, total > 0 and dots / total or 0, AIM.read(m, "CritChance"), math.max(1, AIM.read(m, "CritEffect"))
end

-- Vùng ảnh hưởng của skill, tính bằng bình phương bán kính (mét). Nhiều đòn cận chiến (Boneshatter...) PoB không cho
-- bán kính mà chỉ cho mức tăng giảm: lấy tầm vũ khí làm bán kính gốc, để support làm nhỏ vùng không bị coi là vô hại.
function AIM.area(o)
	local m = AIM.source(o)
	local metres = AIM.read(m, "AreaOfEffectRadius") / 10
	if metres > 0 then return metres * metres end
	local change = AIM.read(m, "AreaOfEffectMod")
	if change <= 0 then return 0 end
	local range = num(m.WeaponRangeMetre)
	if range <= 0 then range = 1.5 end
	return range * range * change
end

-- Một lần đánh trúng khoảng bao nhiêu quái trong một bầy 10 con. PoB không có số này: ước lượng từ số đạn,
-- nảy, tách, xuyên và bán kính, chỉ dùng để so các phương án của cùng một skill.
function AIM.targets(o)
	-- Trung bình của các tổ hợp tính bằng phần skill khác nhau (`UPTIME.blend`).
	if o.PackTargets then return o.PackTargets end
	local m = AIM.source(o)
	local n = 1
	if num(m.ProjectileCount) > 0 then
		n = num(m.ProjectileCount) ^ 0.7 * (1 + 0.5 * math.min(4, num(m.ChainMax)) + 0.5 * num(m.ForkCountMax) + 0.25 * math.min(4, num(m.PierceCount)))
	end
	-- giả định: area_hits
	n = n + 0.6 * AIM.area(o)
	-- Càng phủ rộng thì phần thêm càng ít ích; không bao giờ vượt quá cả bầy.
	return math.max(1, 10 * (1 - math.exp(-n / 10)))
end

-- Số bầy quái thường dọn được mỗi phút: đánh cho chết cả bầy rồi chạy sang bầy kế.
function AIM.clear(o)
	-- Phòng thử build đo riêng lúc chạy map (`UPTIME.measure`).
	if o.Packs then return o.Packs end
	local fight, walk = AIM.fight(o)
	return 60 / (fight + walk)
end

-- Mấy giây để đánh hết một bầy, và mấy giây chạy sang bầy kế. Không gây được sát thương thì không bao giờ hết.
function AIM.fight(o)
	local m = AIM.source(o)
	local pack = o.PackShare or 1
	local dps = out_dps(o) * pack
	local walk = AIM.WALK / math.max(0.3, num(o.MovementSpeedMod))
	if dps <= 0 then return math.huge, walk end
	-- giả định: pack_level
	local level = math.min(82, math.max(1, build.characterLevel or 1))
	local life = num(data.monsterLifeTable[level]) * num((data.mapLevelLifeMult or {})[level] or 1)
	local speed = AIM.read(m, "Speed")
	-- Đệ đánh: cả đội cùng đánh, mỗi con một nhóm quái. giả định: minion_spread
	if m ~= o then speed = speed * MINION.many(o) end
	speed = speed > 0 and speed / slowdown * (o.Free or 1) or 1
	if CYCLE.on then dps, speed = dps * CYCLE.on.clear, speed * CYCLE.on.pace end
	-- Đánh dư sát thương thì thời gian do tốc độ đánh quyết định, thiếu thì do DPS.
	local swing = 1 / speed + life / dps
	local fight = 10 / AIM.targets(o) * swing
	local on, hit = AMBUSH.on, AMBUSH.hit(o) * pack
	if on and hit > 0 then
		-- Mở đầu bầy bằng Ambush: nhóm quái đầu tiên chỉ còn phần máu đòn đó chưa đánh hết. Vào Stealth tính vào lúc chạy.
		local opened = fight - swing + 1 / speed + math.max(0, life - hit) / dps
		local share = on.resets and 1 or math.min(1, (fight + walk) / AMBUSH.every(on.cooldown, num(o.Speed)))
		fight = fight + share * (opened - fight)
	end
	return fight, walk
end

-- Hướng mà build đang theo: hệ chiếm từ nửa DPS, và chí mạng hay sát thương theo thời gian nếu rõ.
function AIM.detect(o)
	local share, dot, crit, effect = AIM.split(o)
	local typ
	for _, t in ipairs(AIM.TYPES) do if share[t] >= 0.5 and (not typ or share[t] > share[typ]) then typ = t end end
	-- giả định: aim_detect
	local style = dot >= 0.5 and "dot" or (crit >= 30 and effect >= 1.3) and "crit" or nil
	return typ, style
end

-- Node nói về đúng hướng đang theo thì không đề nghị bỏ, kể cả khi PoB thấy nó yếu: người chơi chọn nó
-- có chủ ý, và PoB có thể không biết điều kiện để nó chạy.
AIM.WORDS = {
	Physical = { "Physical", "Bleed" }, Fire = { "Fire Damage", "Ignite", "Flammability" }, Cold = { "Cold Damage", "Freeze", "Chill" },
	Lightning = { "Lightning Damage", "Shock" }, Chaos = { "Chaos Damage", "Poison" },
	crit = { "Critical" }, dot = { "Damage over Time", "Ailment", "Bleed", "Poison", "Ignite" },
	-- Withered chỉ tăng sát thương theo thời gian (KeywordPopups.lua), nên đòn đánh trúng không hưởng gì.
	Wither = { "Wither" },
}
-- Withered có ích cho build không: gây sát thương theo thời gian, hoặc có dòng nói Withered cũng tăng sát thương đánh trúng.
function AIM.withers()
	local db = build.calcsTab.mainEnv.player.modDB
	return aim.style == "dot" or db:Flag(nil, "WitheredAddsChaosHitDamageTaken") or db:Flag(nil, "WitheredAddsFireHitDamageTaken")
end
function AIM.keeps(node)
	if not aim then return false end
	for _, k in ipairs({ aim.type or "", aim.style or "", AIM.withers() and "Wither" or "" }) do
		for _, word in ipairs(AIM.WORDS[k] or {}) do
			for _, l in ipairs(node.sd or {}) do if l:find(word, 1, true) then return true end end
		end
	end
	for _, word in ipairs(aim.keep or {}) do
		for _, l in ipairs(node.sd or {}) do if l:find(word, 1, true) then return true end end
	end
	return false
end

-- Các hướng trong danh mục (crates/buildgen/data/poe2_archetypes.json) mà build đang theo, rõ nhất đứng đầu.
-- Điểm: skill chính khớp tag 6 (đòi vũ khí thì phải đúng loại), vũ khí 3, support 3, node thường 1, notable 2, keystone 10.
function AIM.archetypes(list, o, mainInst, group)
	local m, found = AIM.source(o), setmetatable({}, { __jsontype = "array" })
	local tags = mainInst.gemData.tags or {}
	local weapon = build.itemsTab.items[build.itemsTab.slots["Weapon 1"].selItemId]
	weapon = weapon and weapon.base.type
	local dps = out_dps(o)
	local _, style = AIM.detect(o)
	local function has(text, words)
		for _, w in ipairs(words or {}) do if text:find(w, 1, true) then return true end end
		return false
	end
	local function value(k)
		if k == "TotalAttr" then return num(o.Str) + num(o.Dex) + num(o.Int) end
		return num(o[k])
	end
	for _, a in ipairs(list or {}) do
		local r, points, nodes, sure = a.rule, 0, 0, false
		local armed = false
		for _, w in ipairs(r.weapon or {}) do armed = armed or w == weapon end
		for _, set in ipairs(r.tags or {}) do
			local all = #set > 0
			for _, t in ipairs(set) do all = all and tags[t] or false end
			if all and (not r.weapon or armed) then sure = true end
		end
		if r.weapon and not r.tags and armed then sure = true end
		if armed then points = points + 3 end
		for _, node in pairs(build.spec.allocNodes) do
			if node.type == "Keystone" then
				for _, k in ipairs(r.keystones or {}) do if node.dn == k then sure, points = true, points + 10 end end
			end
			if r.nodes and has(table.concat(node.sd or {}, "\n"), r.nodes) then
				nodes = nodes + 1
				points = points + (node.type == "Notable" and 2 or 1)
			end
		end
		for _, g in ipairs(group.gemList) do
			local e = g.gemData and g.gemData.grantedEffect
			if e and e.support and g.enabled ~= false and has(g.gemData.name, r.supports) then points = points + 3 end
		end
		for _, sg in ipairs(r.gems and build.skillsTab.socketGroupList or {}) do
			for _, g in ipairs(sg.gemList) do if sg.enabled and g.gemData and has(g.gemData.name, r.gems) then sure = true end end
		end
		for _, k in ipairs(r.share or {}) do
			if dps > 0 and num(m["Total" .. k .. "DPS"] or m[k .. "DPS"]) / dps >= 0.2 then sure = true end
		end
		if r.style and r.style == style then sure = true end
		if r.ratio or r.floor then
			sure = (not r.ratio or value(r.ratio[1]) >= r.ratio[3] * math.max(1, value(r.ratio[2])))
				and (not r.floor or value(r.floor[1]) >= r.floor[2]) or sure
		end
		if sure then points = points + 6 end
		if sure or points >= (r.min or 5) then found[#found + 1] = { id = a.id, nodes = nodes, points = points } end
	end
	table.sort(found, function(x, y) return x.points > y.points or (x.points == y.points and x.id < y.id) end)
	return found
end

-- ===== Ba kết quả của build =====
-- Mọi số "DPS lên boss", "đòn lớn nhất chịu được", "bầy mỗi phút" mà Cố vấn và "Hợp build?" hiện ra đều lấy ở đây. Là số của Path of
-- Building hoặc tính thẳng từ đó, không nhân trọng số nào: trọng số chỉ nằm ở phần chấm điểm (`AIM.damage`, `defence_score`, `objective`).
RESULT = { HITS = { "Physical", "Fire", "Cold", "Lightning", "Chaos" } }

-- DPS lên một mục tiêu, tính cả vòng đánh và đòn Ambush theo nhịp, khi luôn đủ Mana.
function RESULT.dps(o)
	return AMBUSH.dps(o, out_dps(o))
end

-- DPS lên boss khi đánh lâu: lúc thiếu Mana hoặc không trả nổi Life thì không đánh được. `bare`: không uống flask nào, bỏ trống là uống đều.
function RESULT.boss(o, bare)
	return RESULT.dps(o) * LIFE.sustain(o, bare)
end

-- Số bầy dọn được mỗi phút. Không trừ lúc thiếu Mana: chạy giữa hai bầy vẫn hồi Mana, nên nhân thẳng `LIFE.sustain` (mức khi đánh
-- liên tục) thì ra thấp quá. Phần xếp thứ tự và phòng thử build cũng dùng đúng số này.
function RESULT.packs(o)
	return AIM.clear(o)
end

-- Đòn lớn nhất chịu được của từng hệ, số thấp nhất, và những hệ có số đó. Miễn nhiễm một hệ thì PoB trả vô cực (gửi ra là null).
function RESULT.hits(o)
	local hits, least, lowest = {}, math.huge, setmetatable({}, { __jsontype = "array" })
	for _, k in ipairs(RESULT.HITS) do
		hits[k] = num(o[k .. "MaximumHitTaken"])
		least = math.min(least, hits[k])
	end
	for _, k in ipairs(RESULT.HITS) do if hits[k] == least then lowest[#lowest + 1] = k end end
	return hits, least, lowest
end

-- Tỉ lệ né và chặn (%), cho loại đòn đang chọn trong Path of Building (mặc định lấy trung bình các loại), đúng số PoB dùng để ra EHP.
function RESULT.avoid(o)
	local kind = build.calcsTab.mainEnv.configInput.enemyDamageType or "Average"
	return num(o.ConfiguredNotHitChance), num(o[(kind == "Melee" or kind == "Untyped") and "EffectiveBlockChance" or "Effective" .. kind .. "BlockChance"])
end

-- Gửi ra ngoài (`pobengine::advise::Outcome`).
function RESULT.read(o)
	local hits, hit, lowest = RESULT.hits(o)
	local evade, block = RESULT.avoid(o)
	return {
		boss = RESULT.boss(o), boss_bare = RESULT.boss(o, true), minions = AIM.source(o) ~= o and (o.MinionCount or 1) or nil, packs = RESULT.packs(o),
		hits = hits, hit = hit, hit_dry = o.Dry and select(2, RESULT.hits(o.Dry)) or nil, lowest = lowest, evade = evade, block = block, ehp = num(o.TotalEHP),
	}
end

-- Sát thương để chấm điểm: DPS nhân hệ số theo hướng build. Không hiện số này ra, số để hiện là `RESULT.boss`.
function AIM.damage(o)
	local dps = RESULT.dps(o)
	if not aim then return dps end
	local share, dot, _, effect = AIM.split(o)
	if aim.type then dps = dps * (share[aim.type] + AIM.OFF_TYPE * (1 - share[aim.type])) end
	if aim.style == "dot" then dps = dps * (dot + AIM.OFF_STYLE * (1 - dot))
	-- giả định: crit_weight
	elseif aim.style == "crit" then dps = dps * effect ^ 0.25 end
	return dps
end

-- Lệch hướng bao nhiêu so với build gốc: hệ chính, chí mạng hoặc sát thương theo thời gian tụt quá mức cho phép.
function AIM.drift(o)
	if not aim then return 0 end
	local share, dot, crit = AIM.split(o)
	-- giả định: drift_room
	local off = aim.type and math.max(0, aim.floor.share - 0.05 - share[aim.type]) or 0
	if aim.style == "crit" then off = off + math.max(0, 0.95 - crit / math.max(1, aim.floor.crit))
	elseif aim.style == "dot" then off = off + math.max(0, aim.floor.dot - 0.1 - dot) end
	return off
end

-- Điểm tấn công (log): sát thương theo hướng, pha với tốc độ dọn quái.
function AIM.offence(o, uptime)
	local v = math.log(AIM.damage(o) * uptime + 1)
	local c = aim and aim.clear or 0
	if c <= 0 then return v end
	-- giả định: clear_weight
	return (1 - c) * v + c * 2 * math.log(RESULT.packs(o) + 0.01)
end

-- Tổng số điểm thuộc tính còn thiếu so với yêu cầu của gem và đồ.
local function attribute_lack(o)
	local n = 0
	for _, a in ipairs({ "Str", "Dex", "Int" }) do n = n + math.max(0, FUEL.requires(o, a) - num(o[a])) end
	return n
end

-- Món mới làm build của người chơi mất chỗ cho thứ đang dùng mà PoB không trừ vào số đo:
-- đai ít ô charm hơn thì mất hẳn một charm mỗi ô, áo hết dòng Spirit thì phải tắt bớt aura (tính theo mỗi điểm thiếu).
-- Spirit còn trống mà đủ cho một aura cũng có giá: bỏ một node Spirit rồi không gắn được aura nào nữa là mất.
-- giả định: room_loss
local CHARM_LOSS, SPIRIT_LOSS, SPARE_LOSS, AURA_COST = 0.1, 0.02, 0.003, 30
local function spare_spirit(o)
	-- Đệ lấp hết Spirit còn lại: thêm một con không phải là mất chỗ cho aura.
	return AURA_COST * math.max(0, math.floor((num(o.SpiritUnreserved) + num(o.MinionSpirit)) / AURA_COST))
end
local function room_lost(o)
	if not playing then return 0 end
	return CHARM_LOSS * math.max(0, playing.charms - num(o.CharmLimit)) + SPIRIT_LOSS * math.max(0, playing.spirit - num(o.SpiritUnreserved))
		+ SPARE_LOSS * math.max(0, playing.spare - spare_spirit(o))
end

-- Phòng thử build: aura và skill phụ phải tăng điểm từ mức này mới lấy (0,01 là khoảng 1%). Build của người chơi thì theo `JUDGE.UP`.
-- giả định: change_gain
LEAST = { ADD = 0.01 }

-- ===== Luật nhận thay đổi cho build của người chơi (Cố vấn và "Hợp build?") =====
-- Nhận khi ít nhất một trong ba kết quả (`RESULT`: DPS lên boss, đòn lớn nhất chịu được của từng hệ, bầy mỗi phút) tăng rõ, không kết quả
-- nào giảm quá mức cho phép, và không phạm điều kiện cứng (`JUDGE.broken`). Được mặt này mất mặt kia là đánh đổi, người chơi tự chọn.
-- `objective` chỉ dò và xếp thứ tự. Mọi mức là log, 0,01 là khoảng 1%.
JUDGE = {
	-- Tăng từ mức nào mới gọi là rõ. seen: level và chất lượng gem, là thứ không phải bỏ gì để có (điểm passive còn dư: `JUDGE.useful`).
	-- giả định: clear_gain
	UP = { seen = 0.005, swap = 0.01, add = 0.02, rune = 0.02, instil = 0.02, craft = 0.02, jewel = 0.04, gear = 0.08 },
	-- Mỗi kết quả được giảm tối đa bao nhiêu. Không cao hơn mức tăng nhỏ nhất phải đổi thứ khác để có, nên không bao giờ mất nhiều hơn được.
	-- giả định: allowed_fall
	DOWN = 0.01,
	-- Né và chặn không nằm trong ba kết quả, nhưng mất nhiều thì phải nói ra: phần sát thương lọt qua được tăng tối đa bao nhiêu.
	-- giả định: allowed_leak
	LEAK = 0.05,
	-- Khi dò tìm: mỗi phần giảm quá mức bị trừ nặng chừng này để tránh ra, và phương án đạt luật luôn đứng trước phương án không đạt.
	-- giả định: steer_fall
	AWAY = 3, FIRST = 100,
	RESULTS = { "boss", "packs", "Physical", "Fire", "Cold", "Lightning", "Chaos" },
	KEEP = { "FireResist", "ColdResist", "LightningResist", "ManaRegenRecovery", "ManaLeechGainRate", "ManaPerSecondCost", "SpiritUnreserved", "TotalEHP",
		"Life", "LifeRegenRecovery", "LifeLeechGainRate", "LifePerSecondCost", "LifePercentPerSecondCost", "FlaskMana", "FlaskLife" },
	-- Mốc để so khi đang xem build của người chơi; nil ở phòng thử build.
	ref = nil,
	-- Đang dò món đồ hay rune sao cho đạt luật: {ref, least}.
	steer = nil,
	-- Đang so các bản dựng của phòng thử build (`JUDGE.pick`): phải uống flask Mana không phải là lỗi.
	drinks = false,
	-- Bản phải uống flask Mana phải hơn bản không cần từ 20% sức tấn công (đánh boss, trâu, đồ rẻ: DPS lên boss) mới được chọn. Điểm của
	-- lối chơi (`Play::strength`) chỉ tính một phần sức tấn công (`weight`), nên khi so phải nhân mức này với phần đó.
	-- giả định: flask_near
	NEAR = math.log(1.2),
}

-- Đánh liên tục thì phải uống flask Mana mới đủ.
function JUDGE.needs_flask(m)
	return MANA.uptime(m, true) < 1 and MANA.uptime(m) >= 1 -- mức app chọn: 1 là đủ cả thời gian
end

-- Các số của một build mà luật cần: ba kết quả (log), né và chặn, và những thứ của điều kiện cứng.
function JUDGE.mark(o)
	local hits, least = RESULT.hits(o)
	local m = {
		boss = math.log(RESULT.boss(o) + 1), packs = math.log(RESULT.packs(o) + 0.01), leak = math.log(taken_share(o)), hit = math.log(least + 1),
		lack = attribute_lack(o), spare = spare_spirit(o), drift = AIM.drift(o), targets = AIM.targets(o), area = AIM.area(o), charms = num(o.CharmLimit),
		shield = MANA.shield(o), usage = o.UsageLimits or {},
	}
	for k, v in pairs(hits) do m[k] = math.log(v + 1) end
	for _, k in ipairs(JUDGE.KEEP) do m[k] = num(o[k]) end
	if o.Dry then
		local dry, low = RESULT.hits(o.Dry)
		m.dry = { hit = math.log(low + 1), TotalEHP = num(o.Dry.TotalEHP) }
		for k, v in pairs(dry) do m.dry[k] = math.log(v + 1) end
	end
	return m
end

-- Cùng các số đó khi Mana đã cạn lúc ăn đòn. Build đủ Mana, hoặc không để Mana đỡ đòn, thì không khác gì.
function JUDGE.dried(m)
	if not m.dry then return m end
	local out = {}
	for k, v in pairs(m) do out[k] = v end
	for k, v in pairs(m.dry) do out[k] = v end
	out.dry = nil
	return out
end

-- Kết quả tăng nhiều nhất và giảm nhiều nhất (log, đều từ 0 trở lên), và phần sát thương lọt qua né, chặn tăng bao nhiêu.
-- `early`: đồ và rune chưa chọn. Lúc đó đòn chịu được chỉ tính là tăng khi hệ thấp nhất tăng, vì đồ và rune bù kháng rẻ hơn gem và passive.
function JUDGE.change(was, now, early)
	local up, down = 0, 0
	for _, k in ipairs(JUDGE.RESULTS) do
		-- Hai bên cùng miễn nhiễm thì bằng nhau (vô cực trừ vô cực không ra số).
		local d = now[k] == was[k] and 0 or now[k] - was[k]
		if not early or k == "boss" or k == "packs" then up = math.max(up, d) end
		down = math.max(down, -d)
	end
	if early and now.hit ~= was.hit then up = math.max(up, now.hit - was.hit) end
	return up, down, now.leak - was.leak
end

-- Điều kiện cứng bị phạm, theo tên: kháng tụt dưới mức cũ (tối đa 75), thiếu thêm thuộc tính, dùng quá Spirit, đang đủ Mana hay Life thành thiếu,
-- lệch hướng build, mất ô charm đang dùng, mất chỗ Spirit trống đủ cho một aura, thu nhỏ vùng đánh, skill chính bị thêm điều kiện dùng mà số
-- đo chưa tính (`USAGE`).
function JUDGE.broken(was, now)
	local out = setmetatable({}, { __jsontype = "array" })
	local function add(bad, name) if bad then out[#out + 1] = name end end
	local short = false
	for _, k in ipairs({ "FireResist", "ColdResist", "LightningResist" }) do short = short or now[k] < math.min(was[k], 75) - 0.5 end
	add(short, "resist")
	add(now.lack > was.lack + 0.5, "attribute")
	add(now.SpiritUnreserved < 0 and now.SpiritUnreserved < was.SpiritUnreserved, "spirit")
	add(MANA.lost(was, now), "mana")
	add(LIFE.lost(was, now), "life")
	add(now.drift > was.drift + 1e-6, "aim")
	add(now.charms < was.charms and now.charms < (playing and playing.charms or 0), "charm")
	add(now.spare < was.spare, "spare")
	-- Phạm vi và số quái trúng là thứ người chơi chọn: không tự đổi lấy DPS, trừ khi chỉ đánh boss. Xem `TRADE`.
	-- giả định: keep_area
	add(aim and aim.clear > 0 and (now.targets < 0.95 * was.targets or now.area < 0.9 * was.area), "area")
	add(USAGE.added(was.usage, now.usage), "usage")
	return out
end

-- "better": nên đổi. "trade": có mặt tăng rõ nhưng mất mặt khác hoặc phạm điều kiện cứng. "worse": không mặt nào tăng rõ mà lại mất.
-- "same": không đổi gì đáng kể.
-- Đánh liên tục mà thiếu Mana thì phải đúng cả khi Mana đã cạn: thứ chỉ đứng được nhờ Mana đỡ đòn là đánh đổi, không phải bước nên làm.
function JUDGE.call(was, now, least, early)
	local call = JUDGE.weigh(was, now, least, early)
	if call == "better" and JUDGE.needs_mana(was, now, least, early) then return "trade" end
	return call
end

-- Thay đổi đạt luật với Mana đầy lúc ăn đòn, nhưng không đạt khi Mana đã cạn.
function JUDGE.needs_mana(was, now, least, early)
	return (was.dry or now.dry) and JUDGE.weigh(was, now, least, early) == "better"
		and JUDGE.weigh(JUDGE.dried(was), JUDGE.dried(now), least, early) ~= "better" or false
end

-- Vì sao không phải là bước nên làm: các điều kiện cứng, và "mana_dry" khi thay đổi chỉ đứng được nhờ Mana còn đầy.
function JUDGE.reasons(was, now, least, early)
	local out = JUDGE.broken(was, now)
	if JUDGE.needs_mana(was, now, least, early) then out[#out + 1] = "mana_dry" end
	return out
end

function JUDGE.weigh(was, now, least, early)
	local up, down, leak = JUDGE.change(was, now, early)
	local bad = down > JUDGE.DOWN or leak > JUDGE.LEAK or #JUDGE.broken(was, now) > 0
	if up >= least then return bad and "trade" or "better" end
	return bad and "worse" or "same"
end

-- Nhiều bản dựng cho cùng một chỗ (phòng thử build), theo cùng luật đó: bỏ bản phạm điều kiện cứng mà bản khác không phạm, rồi bỏ bản mà
-- có bản khác hơn hẳn ("better"). Còn lại nhiều bản thì chúng là đánh đổi của nhau, nơi gọi chọn theo lối chơi. Trả về vị trí các bản còn lại.
-- Ô charm, Spirit trống và vùng đánh là thứ người chơi đang có và chọn giữ, không phải lỗi của một bản dựng mới.
JUDGE.FAULTS = { resist = true, attribute = true, spirit = true, mana = true, life = true, aim = true, usage = true }
-- Bản đủ Mana nhờ uống flask thì không có lỗi, nhưng gần ngang bản không cần flask thì nhường bản đó (`JUDGE.NEAR`). `strength` của mỗi bản
-- là điểm theo lối chơi, `weight` là phần của sức tấn công trong điểm đó, đều do nơi gọi đặt.
function JUDGE.pick(marks)
	JUDGE.drinks = true
	local ok, r = pcall(JUDGE.sift, marks)
	JUDGE.drinks = false
	if not ok then error(r, 0) end
	return r
end
function JUDGE.sift(marks)
	local left = {}
	for i = 1, #marks do left[i] = i end
	local function faulty(was, now)
		for _, name in ipairs(JUDGE.broken(was, now)) do if JUDGE.FAULTS[name] then return true end end
		return false
	end
	local function drop(loses)
		local out = {}
		for _, i in ipairs(left) do
			local out_of_it = false
			for _, j in ipairs(left) do out_of_it = out_of_it or i ~= j and loses(marks[i], marks[j]) end
			if not out_of_it then out[#out + 1] = i end
		end
		-- Các bản hơn nhau vòng tròn (mỗi bước mất chưa tới 1%): coi như ngang nhau.
		if #out > 0 then left = out end
	end
	drop(function(a, b) return faulty(b, a) and not faulty(a, b) end)
	drop(function(a, b)
		-- giả định: flask_near
		return JUDGE.needs_flask(a) and MANA.uptime(b, true) >= 1 and a.strength and b.strength and a.strength - b.strength < a.weight * JUDGE.NEAR
	end)
	drop(function(a, b) return JUDGE.call(a, b, JUDGE.UP.swap) == "better" end)
	return left
end

-- Build `o` có đạt luật so với mốc đang giữ không.
function JUDGE.ok(o, least)
	return JUDGE.call(JUDGE.ref, JUDGE.mark(o), least, gearLater) == "better"
end

-- Điểm passive còn dư: không cộng thì phí, nên có ích ở bất kỳ mặt nào là nhận, kể cả đòn của hệ khác hệ thấp nhất, né, chặn, EHP.
-- Có ích là so với build ngay trước đó (`base`). Phần giảm và điều kiện cứng thì vẫn so với mốc như mọi thay đổi khác.
function JUDGE.useful(base, o)
	return JUDGE.spend(JUDGE.ref, JUDGE.mark(base), JUDGE.mark(o))
end

-- Như trên, từ các số đã đọc sẵn (`JUDGE.mark`).
function JUDGE.spend(ref, was, now)
	if was.dry or now.dry then
		return JUDGE.gains(ref, was, now) and JUDGE.gains(JUDGE.dried(ref), JUDGE.dried(was), JUDGE.dried(now))
	end
	return JUDGE.gains(ref, was, now)
end
function JUDGE.gains(ref, was, now)
	local up, _, leak = JUDGE.change(was, now)
	local _, down, lost = JUDGE.change(ref, now)
	-- mức app chọn: 1e-4 (0,01%) chỉ để bỏ sai số làm tròn, không phải một mức tăng phải đạt.
	return math.max(up, -leak, math.log((num(now.TotalEHP) + 1) / (num(was.TotalEHP) + 1))) > 1e-4
		and down <= JUDGE.DOWN and lost <= JUDGE.LEAK and #JUDGE.broken(ref, now) == 0
end

-- Đã nhận một thay đổi: từng kết quả giữ mức cao nhất đã đạt làm mốc, nên cả chuỗi lời khuyên không bào mòn dần mặt nào, và luôn có
-- lúc dừng vì mỗi lần nhận phải lập được mức cao mới.
-- `least`: mức tăng thay đổi đó phải đạt, hoặc "spend" với điểm passive còn dư. `TRUST` thử lại chính thay đổi này ở các mức khác của giả
-- định, nên `o` phải là số của build đang mở.
function JUDGE.accept(o, least)
	local now = JUDGE.mark(o)
	TRUST.follow(o, now, least)
	JUDGE.ref = JUDGE.raise(JUDGE.ref, now)
end

function JUDGE.raise(ref, now)
	local m = {}
	for k, v in pairs(now) do m[k] = v end
	for _, k in ipairs(JUDGE.RESULTS) do m[k] = math.max(m[k], ref[k]) end
	m.hit, m.leak = math.max(m.hit, ref.hit), math.min(m.leak, ref.leak)
	if now.dry then
		m.dry = {}
		for k, v in pairs(now.dry) do m.dry[k] = k ~= "TotalEHP" and ref.dry and math.max(v, ref.dry[k]) or v end
	end
	return m
end

-- Lấy build đang mở làm mốc mới, ở mức app chọn và ở mọi mức đang thử của giả định.
function JUDGE.anchor(o)
	JUDGE.ref = JUDGE.mark(o)
	TRUST.anchor(o)
end

-- Bỏ một thứ đi (`o`) thì Path of Building thấy build kém đi so với `base`, kể cả khi chỉ EHP giảm. Không kém đi, hay còn tốt lên, thì
-- thứ đó lo việc Path of Building không đo (choáng, kéo quái...): không gọi nó là yếu.
function JUDGE.helps(base, o)
	local _, down, leak = JUDGE.change(JUDGE.mark(base), JUDGE.mark(o))
	return math.max(down, leak, math.log((num(base.TotalEHP) + 1) / (num(o.TotalEHP) + 1))) >= JUDGE.UP.seen
end

-- Điểm gộp để dò và xếp thứ tự. Ở phòng thử build thì cũng là điểm để chọn.
local function objective(o, w)
	local drift = AIM.drift(o)
	local uptime, lack = 1, 0
	if planGear then
		uptime = LIFE.sustain(o)
		-- Mỗi 5 điểm thuộc tính thiếu quá mức bỏ qua mất 2%; khi đồ đã chọn thì thiếu là không mặc được, nên phạt nặng hơn.
		lack = attribute_lack(o)
		-- giả định: attribute_loss
		lack = ((attributeSlack > 0 or gearLater) and 0.004 or 0.02) * math.max(0, lack - attributeSlack)
		-- Cần đủ 75% kháng nguyên tố sau mức phạt của khu (`ASSUME.player_penalty`): mỗi điểm thiếu mất 1%.
		for _, k in ipairs({ "FireResist", "ColdResist", "LightningResist" }) do lack = lack + resistPenalty * math.max(0, 75 - num(o[k])) end
	end
	-- giả định: drift_loss
	return -lack - room_lost(o) - 3 * drift + w * AIM.offence(o, uptime) + (1 - w) * defence_score(o)
end

-- Điểm khi dò từng dòng của món đồ, từng rune: điểm gộp, và khi `JUDGE.steer` bật thì kéo về phía phương án đạt luật.
function JUDGE.value(o, w)
	local v, steer = objective(o, w), JUDGE.steer
	if not steer then return v end
	local now = JUDGE.mark(o)
	for _, k in ipairs(JUDGE.RESULTS) do
		if now[k] ~= steer.ref[k] then v = v - JUDGE.AWAY * math.max(0, steer.ref[k] - now[k] - JUDGE.DOWN) end
	end
	v = v - JUDGE.AWAY * math.max(0, now.leak - steer.ref.leak - JUDGE.LEAK)
	return v + (JUDGE.call(steer.ref, now, steer.least) == "better" and JUDGE.FIRST or 0)
end

-- Gọi `see(gem, group, inst)` với mọi gem đang bật.
local function each_gem(see)
	for _, g in ipairs(build.skillsTab.socketGroupList) do
		for _, inst in ipairs(g.enabled and g.gemList or {}) do
			if inst.enabled ~= false and inst.gemData and inst.gemData.grantedEffect then see(inst.gemData, g, inst) end
		end
	end
end

-- ===== Lý do và mức tin của từng câu khuyên =====
-- Vài số trong ba kết quả là giả định chưa đo được trong game. Câu nào Cố vấn đã khuyên thì được thử lại ở mức thấp và mức cao của từng giả
-- định: không còn đạt luật `JUDGE`, hoặc lúc đó app lại chọn support khác, thì câu đó dựa vào giả định ấy. Phần này chỉ ghi chú: không thêm,
-- bớt hay xếp lại câu khuyên nào. Mức tin do `Why::settle` trong advise.rs kết luận từ các ghi chú ở đây.
TRUST = {
	-- Khoảng thử, kèm lý do ở mục `range` của từng giả định trong tools/knowledge/sources.json (có test giữ khớp).
	-- `pob`: PoB phải tính lại; các số còn lại chỉ vào phần app tự tính nên dùng lại lần tính đã có.
	RANGES = {
		{ id = "mana_flask", low = 0, high = 1, pob = true },
		{ id = "life_flask", low = 0, high = 1, pob = true },
		{ id = "fight_length", low = 45, high = 180, pob = true },
		{ id = "shades", low = 0, high = 3 },
		{ id = "darkness_full", low = 0, high = 1 },
		{ id = "pack_walk", low = 1, high = 4 },
		{ id = "minion_lives", low = 10, high = 120 },
		{ id = "flames_full", low = 0, high = 10, pob = true },
		{ id = "boss_resist", low = 0, high = 30, pob = true },
	},
	-- Chỉ có khi đang xem build của người chơi: từng mức đang thử {id, value, chosen, set, pob, ref, floor, last}.
	ends = nil,
	-- Ghi chú của thay đổi vừa nhận, và support app sẽ chọn ở từng mức khác, chờ `TRUST.take` gắn vào câu khuyên.
	now = nil, rivals = nil,
}

function TRUST.list(t)
	return setmetatable(t or {}, { __jsontype = "array" })
end

function TRUST.note(basis)
	return { basis = basis or "measured", lines = TRUST.list(), missing = TRUST.list(), lost = TRUST.list(), rests = TRUST.list(), flips = TRUST.list(), ticked = TRUST.list() }
end

-- Giả định nào có mặt trong build này: mức app đang dùng, và cách đổi sang mức khác. nil: không có gì để thử.
function TRUST.knob(id)
	-- 1: uống đều, 0: không uống.
	if id == "mana_flask" then return 1, function(v) DRINK.off.mana = v == 0 end end
	if id == "life_flask" then return 1, function(v) DRINK.off.life = v == 0 end end
	if id == "pack_walk" then return AIM.WALK, function(v) AIM.WALK = v end end
	local o, config = build.calcsTab.mainOutput, build.configTab
	if id == "minion_lives" and o.Minion and o.MinionRevive then return MINION.LIVES, function(v) MINION.LIVES = v end end
	-- Không đeo flask nào hồi được gì thì trận dài hay ngắn cũng như nhau.
	if id == "fight_length" and num(o.FlaskMana) + num(o.FlaskLife) > 0 then return DRINK.FIGHT, function(v, reset) DRINK.at = not reset and v or nil end end
	if id == "shades" and AMBUSH.on and num(o.AmbushShades) > 0 then return o.AmbushShades, function(v, reset) AMBUSH.try.shades = not reset and v or nil end end
	if id == "darkness_full" and ASSUME.darkness() then return 1, function(v) AMBUSH.try.sure = v == 0 end end
	if id == "flames_full" then
		local count, held = config.input.purpleFlameStacks, false
		each_gem(function(gem) held = held or gem.name == "Into the Breach" end)
		if held and num(count) > 0 then return count, function(v) config.input.purpleFlameStacks = v end end
	end
	if id == "boss_resist" then
		local input, boss = config.configSets[config.activeConfigSetId].input, ASSUME.enemy
		local typed = ASSUME.typed(input)
		-- Boss đã chọn có số riêng, hoặc người chơi tự nhập đủ ba hệ: không còn là giả định.
		if boss and boss.resist or input.enemyIsBoss == "None" or typed.fire and typed.cold and typed.lightning then return nil end
		return ASSUME.BOSS_RESIST, function(v, reset) ASSUME.try = not reset and v or nil end
	end
end

function TRUST.start()
	TRUST.ends, TRUST.aim = {}, aim
	for _, range in ipairs(TRUST.RANGES) do
		local chosen, set = TRUST.knob(range.id)
		for _, v in ipairs(chosen and { range.low, range.high } or {}) do
			if v ~= chosen then TRUST.ends[#TRUST.ends + 1] = { id = range.id, value = v, chosen = chosen, set = set, pob = range.pob } end
		end
	end
end

function TRUST.stop()
	TRUST.ends, TRUST.now, TRUST.rivals, TRUST.aim, TRUST.made = nil, nil, nil, nil, nil
end

-- Khoảng đã thử, để màn hình nói câu nào vẫn đúng trong khoảng đó.
function TRUST.tested()
	local out, at = TRUST.list(), {}
	for _, e in ipairs(TRUST.ends or {}) do
		local t = at[e.id]
		if not t then
			t = { id = e.id, chosen = e.chosen, low = e.chosen, high = e.chosen }
			at[e.id], out[#out + 1] = t, t
		end
		t.low, t.high = math.min(t.low, e.value), math.max(t.high, e.value)
	end
	return out
end

-- Chạy `body` ở mức `e` rồi trả về mức app chọn, kể cả khi lỗi. Không dựng lại build, nên số đang giữ của build không đổi.
function TRUST.at(e, body)
	local ref, floor, main = JUDGE.ref, aim and aim.floor, aim == TRUST.aim
	e.set(e.value)
	if e.pob then build.configTab:BuildModList() end
	JUDGE.ref = e.ref
	if main and e.floor then aim.floor = e.floor end
	local ok, r = pcall(body)
	e.set(e.chosen, true)
	if e.pob then build.configTab:BuildModList() end
	JUDGE.ref = ref
	if main then aim.floor = floor end
	if not ok then error(r, 0) end
	return r
end

-- Số của build đang mở ở mức `e`; `o` là số ở mức app chọn. Số thứ hai mà `GetMiscCalculator` trả về là số PoB giữ từ lần dựng build trước,
-- không đổi theo mức đang thử, nên phải gọi hàm tính lại.
function TRUST.output(e, o)
	if not e.pob then return o end
	local calc = build.calcsTab:GetMiscCalculator()
	return calc(nil, false, nil, false)
end

function TRUST.anchor(o)
	for _, e in ipairs(TRUST.ends or {}) do
		e.floor = nil
		TRUST.at(e, function()
			local out = TRUST.output(e, o)
			-- Hướng build cũng đo lại ở mức này, không thì đổi kháng boss đã bị coi là lệch hướng.
			local share, dot, crit = AIM.split(out)
			e.floor = { share = aim.type and share[aim.type] or 0, crit = crit, dot = dot }
			aim.floor = e.floor
			e.ref = JUDGE.mark(out)
			e.last = e.ref
		end)
	end
	TRUST.last = JUDGE.ref
end

function TRUST.each_ref(change)
	for _, e in ipairs(TRUST.ends or {}) do change(e.ref) end
end

-- Thay đổi có đạt luật không: `ref` là mốc, `was` là build ngay trước nó.
function TRUST.fine(ref, was, now, least)
	if least == "spend" then return JUDGE.spend(ref, was, now) end
	return JUDGE.call(ref, now, least, gearLater) == "better"
end

-- Bỏ bầy mỗi phút ra thì không còn mặt nào tăng đủ: câu khuyên chỉ dựa vào số quái trúng mỗi đòn mà app ước lượng.
function TRUST.only_packs(ref, was, now, least)
	local held = now.packs
	now.packs = math.min(held, ref.packs, was.packs)
	local fine = TRUST.fine(ref, was, now, least)
	now.packs = held
	return not fine and TRUST.fine(ref, was, now, least)
end

-- Vừa nhận một thay đổi: thử lại nó ở mọi mức. Ở mức mà thay đổi không đạt thì lấy luôn build này làm mốc, để câu sau không bị trách lây.
function TRUST.follow(o, now, least)
	if not TRUST.ends then return end
	local why = TRUST.note()
	if TRUST.only_packs(JUDGE.ref, TRUST.last, now, least) then why.rests[1] = "pack_hits" end
	for i, e in ipairs(TRUST.ends) do
		local fine = TRUST.at(e, function()
			local mark = JUDGE.mark(TRUST.output(e, o))
			local fine = TRUST.fine(e.ref, e.last, mark, least)
			e.ref, e.last = fine and JUDGE.raise(e.ref, mark) or mark, mark
			return fine
		end)
		local other = TRUST.rivals and TRUST.rivals[i]
		if not fine or other then why.flips[#why.flips + 1] = { id = e.id, value = e.value, other = other and other.name, limits = other and other.limits } end
		if not fine then TRUST.mana_full(why, e, TRUST.last, now) end
	end
	TRUST.last, TRUST.now, TRUST.rivals = now, why, nil
end

-- Thay đổi hỏng khi thiếu Mana, và nó làm Mana đỡ được nhiều hơn: nó còn dựa vào việc Mana đầy lúc ăn đòn.
function TRUST.mana_full(why, e, was, now)
	if e.id ~= "mana_flask" and e.id ~= "fight_length" or num(now.shield) <= num(was.shield) then return end
	for _, id in ipairs(why.rests) do if id == "mana_full" then return end end
	why.rests[#why.rests + 1] = "mana_full"
end

-- Thứ ở Đánh đổi chỉ đứng được nhờ Mana đỡ đòn trong khi đánh liên tục đã thiếu Mana ở chính mức app chọn. Nói thẳng điều đó: thử mức flask
-- khác không ra thêm gì, ở mức nào thiếu Mana thì cũng hỏng như vậy.
function TRUST.mana_dry(why, was, now, fine)
	if not (was.dry or now.dry) or not fine(was, now) or fine(JUDGE.dried(was), JUDGE.dried(now)) then return end
	for i = #why.rests, 1, -1 do if why.rests[i] == "mana_full" then table.remove(why.rests, i) end end
	for i = #why.flips, 1, -1 do
		local f = why.flips[i]
		if (f.id == "mana_flask" or f.id == "fight_length") and not f.other then table.remove(why.flips, i) end
	end
	why.rests[#why.rests + 1] = "mana_dry"
end

-- Lấy ghi chú của thay đổi vừa nhận.
function TRUST.take()
	local why = TRUST.now
	TRUST.now = nil
	return why
end

-- Thử lại một thứ chỉ đo thử chứ không áp dụng (anoint, unique, đánh đổi, món đang xem). `base`, `o`: số trước và sau ở mức app chọn.
-- `again(calc)`: đo lại số sau. `fine(was, now)`: câu khuyên còn đúng không.
function TRUST.probe(base, o, again, fine, why)
	why = why or TRUST.note()
	for _, e in ipairs(TRUST.ends or {}) do
		local ok = TRUST.at(e, function()
			local b, x = base, o
			if e.pob then
				local calc = build.calcsTab:GetMiscCalculator()
				b, x = calc(nil, false, nil, false), again(calc)
			end
			return fine(JUDGE.mark(b), JUDGE.mark(x), e)
		end)
		if not ok then
			why.flips[#why.flips + 1] = { id = e.id, value = e.value }
			TRUST.mana_full(why, e, JUDGE.mark(base), JUDGE.mark(o))
		end
	end
	return why
end

-- Thay đổi dựa vào giả định không có khoảng để thử. giả định: crit_ramp, shade_condition, no_category
function TRUST.rest(why, base, o, names)
	local function add(yes, id) if yes then why.rests[#why.rests + 1] = id end end
	add((base.Inexorable ~= nil) ~= (o.Inexorable ~= nil), "crit_ramp")
	add(AMBUSH.on and (num(base.AmbushShades) > 0) ~= (num(o.AmbushShades) > 0), "shade_condition")
	for _, gem in ipairs(names or {}) do
		local e = gem.grantedEffect
		add(e and e.support and not (e.gemFamily and e.gemFamily[1]), "no_category")
	end
	return why
end

-- Bỏ từng phần của thay đổi ra rồi đo lại: phần nào làm mặt nào tăng. `parts`: {text, without() -> số khi thiếu phần đó}.
-- Nêu mọi phần đổi từ mức rõ nhỏ nhất, không có thì nêu phần đổi nhiều nhất.
function TRUST.effects(why, o, parts)
	local full, top = JUDGE.mark(o), nil
	for _, p in ipairs(parts) do
		local fine, less = pcall(p.without)
		if fine and less then
			local m = JUDGE.mark(less)
			local line = { text = p.text, gain = 0, need = JUDGE.broken(full, m)[1] }
			for _, k in ipairs(JUDGE.RESULTS) do
				local d = full[k] == m[k] and 0 or full[k] - m[k]
				if d > line.gain and d < math.huge then line.gain, line.on = d, k == "boss" and "dps" or k == "packs" and "clear" or "hit" end
			end
			if line.need or line.gain >= JUDGE.UP.seen then why.lines[#why.lines + 1] = line
			elseif line.gain > 1e-4 and (not top or line.gain > top.gain) then top = line end -- mức app chọn: dưới 0,01% là sai số làm tròn
		end
	end
	if #why.lines == 0 and top then why.lines[1] = top end
	-- Không phần nào làm ba kết quả tăng (điểm passive còn dư chỉ thêm né, chặn, EHP): vẫn nêu thay đổi gồm những dòng nào.
	if #why.lines == 0 then for i, p in ipairs(parts) do why.lines[i] = { text = p.text, gain = 0 } end end
	table.sort(why.lines, function(a, b) return a.gain > b.gain or (a.gain == b.gain and a.text < b.text) end)
	return why
end

local function movable(node)
	return node.modKey ~= "" and not node.ascendancyName and node.type ~= "ClassStart"
		and node.type ~= "AscendClassStart" and node.type ~= "Socket" and not node.isQuestReward
end

local function rebuild()
	build.buildFlag = true
	runCallback("OnFrame")
end

-- Trạng thái của quái mà một dòng cần, và ô tương ứng trong PoB.
TRUST.STATES = {
	Ignited = "conditionEnemyIgnited", Chilled = "conditionEnemyChilled", Shocked = "conditionEnemyShocked", Frozen = "conditionEnemyFrozen",
	Poisoned = "conditionEnemyPoisoned", Bleeding = "conditionEnemyBleeding", Blinded = "conditionEnemyBlinded", Maimed = "conditionEnemyMaimed",
}
-- Trạng thái nào của quái mà build chắc chắn giữ được, theo `detect_conditions`. Chỉ đo khi có câu khuyên cần tới, một lần cho mỗi lượt.
TRUST.made = nil
-- Dòng chỉ có tác dụng với quái đang dính một trạng thái mà ô đó đang tích sẵn trong PoB, còn build thì không chắc tự gây ra được: số đo dựa vào ô
-- đang tích. Dòng tự gây ra trạng thái đó thì không tính. giả định: ticked_state
function TRUST.ticked(why, lines)
	if not why then return nil end
	local input = build.configTab.input
	for _, state in ipairs(sorted_keys(TRUST.STATES)) do
		local var, needs = TRUST.STATES[state], false
		for _, l in ipairs(lines) do needs = needs or l:find("against [%a, ]-" .. state .. "[%a, ]- Enemies") ~= nil end
		if needs and input[var] == true then
			TRUST.made = TRUST.made or TRUST.makes()
			if not TRUST.made[var] then why.ticked[#why.ticked + 1] = state end
		end
	end
	return why
end

-- Các phần của skill chính: gem như totem hay bẫy có phần đặt (0 DPS) và phần gây sát thương riêng.
local function skill_parts(group)
	local list = {}
	for i, active in ipairs(group and group.displaySkillList or {}) do
		for j, set in ipairs(active.activeEffect.grantedEffect.statSets or {}) do
			list[#list + 1] = { label = set.label, skill = i, set = j, id = active.activeEffect.grantedEffect.id }
		end
	end
	return list
end

-- Cho PoB tính phần `p`; trả DPS của riêng phần đó.
local function use_part(group, inst, p)
	CYCLE.on = nil
	inst.statSet = inst.statSet or {}
	inst.statSet[p.id] = p.set
	group.mainActiveSkill = p.skill
	rebuild()
	local v = CYCLE.part_dps(build.calcsTab.mainOutput)
	-- Phần không tự đánh (đồ gắn trên người, vụ nổ) có khi ra vô cực hoặc không xác định.
	return v == v and v < math.huge and v or 0
end

-- Skill có nhiều phần gây sát thương mà chưa biết cách ghép.
function CYCLE.unsure()
	return { unsure = true }
end

-- Đo cả vòng đánh của skill `inst`: trả về `pobengine::Cycle` và đặt `CYCLE.on`. PoB chuyển sang phần gây nhiều sát thương
-- nhất của vòng, vì đó là phần cần tối ưu; `keep` thì giữ phần đang chọn. Phần đang chọn không nằm trong vòng (vụ nổ cần điều
-- kiện) là chủ ý của người chọn: khi `keep`, giữ nguyên số của PoB. Skill chỉ có một phần: nil.
function CYCLE.measure(group, inst, keep)
	CYCLE.on = nil
	if not inst.gemData then return nil end
	FUEL.rebase(group, inst)
	local spec, id
	local parts, seen, hurting = {}, {}, 0
	local before = { skill = group.mainActiveSkill or 1, set = copyTable(inst.statSet or {}) }
	for _, p in ipairs(skill_parts(group)) do
		if not CYCLE.FOREIGN[p.label] and not seen[p.label] then
			seen[p.label] = p
			-- Skill của nỏ: gem là đạn, sát thương nằm ở skill đi kèm.
			if not spec and CYCLES[p.id] then spec, id = CYCLES[p.id], p.id end
			parts[#parts + 1] = p
		end
	end
	if #parts < 2 then return nil end
	if spec and spec.fed and AMBUSH.engulfs() then spec = setmetatable(spec.fed, { __index = spec }) end
	-- Lần dùng có Charge, Infusion để tiêu thì vòng đánh khác, nên không giữ phần đang chọn.
	local fueled
	spec, fueled = FUEL.spec(id, spec)
	keep = keep and not fueled
	local function restore(p)
		inst.statSet, group.mainActiveSkill = p and inst.statSet or before.set, p and p.skill or before.skill
		if p then inst.statSet[p.id] = p.set end
		rebuild()
	end
	for _, p in ipairs(parts) do
		p.shown = use_part(group, inst, p)
		p.dps = p.shown
		local o = build.calcsTab.mainOutput
		local m = AIM.source(o)
		p.rate = (num(m.HitSpeed) > 0 and num(m.HitSpeed) or AIM.read(m, "Speed")) / slowdown
		p.speed = AIM.read(m, "Speed") / slowdown
		-- Vài phần (Shade Dash, Rolling Slam...) PoB để sát thương mỗi lần dùng ở chỗ của DPS: đổi về mỗi giây.
		if p.dps > 0 and build.calcsTab.mainEnv.player.mainSkill.skillData.showAverage and num(m.TotalDPS) < math.huge then
			p.dps = p.dps + (num(m.TotalDPS) - num(m.AverageDamage)) / slowdown
		end
		p.hit = p.dps > 0 and math.min(p.dps, num(m.TotalDPS) / slowdown) or 0
		p.targets = AIM.targets(o)
		p.dual = num(m.MainHand and m.MainHand.AverageDamage) > 0 and num(m.OffHand and m.OffHand.AverageDamage) > 0
		if p.dps > 0 then hurting = hurting + 1 end
	end
	local function hits(s) return seen[s[1]].dual and s.dual or s.hits end
	if not spec then
		restore()
		return hurting > 1 and CYCLE.unsure() or nil
	end
	local now
	for _, p in ipairs(parts) do if p.skill == before.skill and (before.set[p.id] or 1) == p.set then now = p end end
	-- Thời gian của một vòng, tính bằng nhịp đánh của từng đòn trong chuỗi.
	local time, swing, uses = 0, 0, 0
	for _, s in ipairs(spec.seq) do
		local p = seen[s[1]]
		if not p or p.rate <= 0 then restore() return CYCLE.unsure() end
		p.per_use = s.time or 1 / p.rate
		time, uses = time + s[2] * p.per_use, uses + s[2]
		-- Nhịp nhát trúng có thể khác nhịp ra đòn (mưa đạn, vùng nổ): nhịp ra đòn dùng cho tốc độ dọn quái.
		swing = swing + s[2] * (s.time or 1 / (p.speed > 0 and p.speed or p.rate))
	end
	time, swing = time * (1 + num(spec.wait) / uses), swing * (1 + num(spec.wait) / uses)
	local total, pack, list = 0, 0, setmetatable({}, { __jsontype = "array" })
	local main
	local function add(p, dps, late, only_others, hits)
		if not p or dps <= 0 then return end
		if not only_others then
			total = total + dps
			list[#list + 1] = { label = p.label, dps = dps, hits = hits, delay = late }
			p.share = (p.share or 0) + dps
			if not main or p.share > main.share then main = p end
		end
		if num(late) < CYCLE.LATE then pack = pack + dps * p.targets end
	end
	-- Bleed, Poison, Ignite không tăng theo số nhát, và của chuỗi đòn với của phần đi kèm không cộng dồn: chỉ tính bên mạnh hơn.
	local best_ailment, from = 0, nil
	for _, s in ipairs(spec.seq) do
		local p = seen[s[1]]
		best_ailment = best_ailment + (p.dps - p.hit) * s[2] * p.per_use / time
	end
	for _, s in ipairs(spec.also or {}) do
		local p = seen[s[1]]
		local v = p and p.rate > 0 and (p.dps - p.hit) * math.min(1, (s.per == "cycle" and 1 or uses) / time / p.rate) or 0
		if v > best_ailment then best_ailment, from = v, p end
	end
	for _, s in ipairs(spec.seq) do
		local p = seen[s[1]]
		add(p, (p.hit * (hits(s) or 1) + (from and 0 or p.dps - p.hit)) * s[2] * p.per_use / time, nil, false, s[2] * (hits(s) or s.time and math.floor(s.time * p.rate) + 1 or 1))
	end
	local function each_use(s, only_others)
		local p = seen[s[1]]
		if not p or p.rate <= 0 then return end
		-- PoB đã giới hạn nhịp của phần có trần (vùng nổ trễ của Earthquake), nên không vượt quá nhịp đó.
		local n = (s.per == "cycle" and 1 or uses) / time
		add(p, p.hit / p.rate * (hits(s) or 1) * (s.delay and p.rate < n and p.rate or n) + (p == from and not only_others and best_ailment or 0), s.delay, only_others, hits(s) or 1)
	end
	for _, s in ipairs(spec.also or {}) do each_use(s) end
	for _, s in ipairs(spec.others or {}) do each_use(s, true) end
	for _, s in ipairs(spec.lasting or {}) do if seen[s[1]] then add(seen[s[1]], seen[s[1]].dps) end end
	if total <= 0 then restore() return nil end
	if keep and now then
		if not now.share then restore() return { chosen = now.label } end
		main = now
	end
	restore(main)
	local needs = setmetatable({}, { __jsontype = "array" })
	for _, p in ipairs(parts) do
		local why = spec.needs and spec.needs[p.label]
		-- Đòn Ambush đã được `AMBUSH` tính riêng khi build có skill vào Stealth.
		if why == "stealth" and AMBUSH.on then why = nil end
		if why and p.dps > 0 then
			-- Phần do skill kích hoạt thì theo nhịp ra đòn của vòng, không theo nhịp riêng mà PoB đặt cho nó.
			local own = p.id == seen[spec.seq[1][1]].id or p.rate <= 0
			needs[#needs + 1] = { label = p.label, why = why, dps = own and p.dps or p.hit / p.rate * uses / time }
		end
	end
	CYCLE.on = {
		factor = total / main.shown, clear = pack / (total * main.targets), pace = main.speed > 0 and uses / swing / main.speed or 1,
		label = main.label,
	}
	return { dps = total, part = main.label, part_dps = main.shown, time = swing, parts = list, uses = spec.uses, needs = needs }
end

-- Chọn phần skill để PoB tính: `label` là phần đã định; không có mà phần đang chọn không gây sát thương thì lấy phần mạnh nhất.
-- Trả tên phần đã chuyển sang, nil khi giữ nguyên.
function CYCLE.choose(group, inst, label)
	CYCLE.on = nil
	if not label and out_dps(build.calcsTab.mainOutput) > 0 then return nil end
	local parts = skill_parts(group)
	local best, bestV
	for _, p in ipairs(parts) do
		if not label or p.label == label then
			local v = use_part(group, inst, p)
			if v > 0 and (not bestV or v > bestV) then best, bestV = p, v end
		end
	end
	if best or parts[1] then use_part(group, inst, best or parts[1]) end
	return best and best.label
end

-- Ghi build đúng như người chơi chọn phần skill, dù app đang tính theo phần khác.
function CYCLE.save()
	local h = CYCLE.held
	if not h then return MINION.save() end
	local set, skill = h.inst.statSet, h.group.mainActiveSkill
	h.inst.statSet, h.group.mainActiveSkill = h.set, h.skill
	local xml = MINION.save()
	h.inst.statSet, h.group.mainActiveSkill = set, skill
	return xml
end

-- Build có skill gây Engulfed in Darkness không: thứ đòn đâm lưng của Shadow Extraction cần. Riêng nó chưa nạp Darkness, xem `AMBUSH.fills`.
function AMBUSH.engulfs(env)
	for _, active in ipairs((env or build.calcsTab.mainEnv).player.activeSkillList) do
		if active.activeEffect.grantedEffect.id:find("^EngulfedInDarkness") then return true end
	end
	return false
end

-- Skill hoặc support này có gây Impale, có tiêu Engulfed in Darkness không (đọc tên chỉ số và mô tả).
local effectWays = setmetatable({}, { __mode = "k" })
function AMBUSH.effect_ways(e)
	local ways = effectWays[e]
	if ways then return ways.impale, ways.consume end
	ways = {}
	for _, set in ipairs(e.statSets or {}) do
		local ids = {}
		for _, st in ipairs(set.constantStats or {}) do ids[#ids + 1] = st[1] end
		for _, st in ipairs(set.stats or {}) do ids[#ids + 1] = st end
		for _, id in ipairs(ids) do
			-- "inflict_impale_X_times_on_hit", "ice_crystal_explosion_impales_X_times_on_hit", ...
			if type(id) == "string" and id:find("impale") and (id:find("inflict") or id:find("on_hit")) and not id:find("extract") and not id:find("cannot") then ways.impale = true end
			if type(id) == "string" and id:find("consume_engulfed_in_darkness", 1, true) then ways.consume = true end
		end
	end
	if (e.description or ""):find("[Ii]mpaling") or (e.description or ""):find("to Impale") then ways.impale = true end
	effectWays[e] = ways
	return ways.impale, ways.consume
end

-- Build lấy Darkness từ quái đang bị Engulfed bằng cách nào: "impale" (Impale nó, mỗi lần 1 Darkness), "consume" (tiêu Engulfed thì nó nổ
-- ra Remnant cho 3 Darkness). nil khi không gây Engulfed, hoặc gây mà không có cách nào: đánh boss thì quái không chết để nổ.
-- nguồn: codex/keywords.json, EngulfedInDarkness; codex/skills.json, Grasp of Darkness
-- Đọc `env` đang tính chứ không đọc lúc `detect`, vì cố vấn đổi skill, support, node và đồ sau đó.
function AMBUSH.fills(env)
	if not AMBUSH.engulfs(env) then return nil end
	if AMBUSH.impales(env) then return "impale" end
	for _, active in ipairs(env.player.activeSkillList) do
		for _, e in ipairs(active.effectList) do if select(2, AMBUSH.effect_ways(e.grantedEffect)) then return "consume" end end
	end
	return nil
end

-- Darkness có ngay khi vào Stealth (support Conceal gắn vào skill vào Stealth).
function AMBUSH.gain(group)
	local n = 0
	for _, gem in ipairs(group.gemList) do
		local e = gem.enabled and gem.gemData and gem.gemData.grantedEffect
		for _, set in ipairs(e and e.support and e.statSets or {}) do
			for _, s in ipairs(set.constantStats or {}) do if s[1] == "support_enter_shadow_gain_darkness_on_entering_stealth" then n = n + s[2] end end
		end
	end
	return n
end

-- Skill dùng từ Stealth thì có thành đòn Ambush không: chỉ đòn đánh phá Stealth. Bẫy không phá Stealth.
function AMBUSH.can(types)
	return types[SkillType.Attack] and not types[SkillType.DoesNotBreakStealth] and not types[SkillType.ThrowsTrap]
end

-- Tên support làm skill chính thành skill có điều kiện dùng (Combo Finisher, Dauntless, Hit and Run, Meginord's Pride...), nil khi không có.
-- Đọc skill PoB đang tính chứ không đọc lúc `detect`, vì cố vấn và phòng thử đổi support liên tục sau đó. PoB chỉ để trong `effectList`
-- những support thật sự gắn được. Cadence chỉ bắt nghỉ khi dùng dồn, không làm skill thành Conditional.
-- nguồn: `USAGE.kind`; codex/keywords.json, Conditional Usage (điều kiện gồm cả Glory)
function AMBUSH.added_condition(env, inst)
	for _, active in ipairs(env.player.activeSkillList) do
		local main = active.activeEffect
		if main.srcInstance == inst and main.grantedEffect.id == inst.gemData.grantedEffect.id then
			for _, e in ipairs(active.effectList) do
				if USAGE.kind(e.grantedEffect) == "condition" then return e.grantedEffect.name end
			end
		end
	end
	return nil
end

-- Mấy Shade lặp lại đòn Ambush. nguồn: codex/keywords.json, Echo ("Conditional Skills cannot be Echoed")
-- giả định: shade_condition. Chữ đó không nói rõ điều kiện do support thêm vào có tính không, nên app không cộng Shade.
function AMBUSH.echoes(env, on)
	return on.shades > 0 and not AMBUSH.added_condition(env, on.inst) and on.shades or 0
end

-- Skill vào Stealth `a` đáng dùng hơn `b`: đường chắc chắn vào được Stealth đứng trước, rồi mới tới hồi chiêu ngắn hơn.
function AMBUSH.better(a, b)
	if a.unsure ~= b.unsure then return not a.unsure end
	return a.cooldown < b.cooldown
end

-- Build mở trận bằng Ambush khi skill chính là đòn đánh và có skill tự bấm để vào Stealth (Shroud, Bloodstalker).
-- `inst` là gem skill chính. Đặt `AMBUSH.on`: bao lâu vào Stealth lại được, giết quái có hồi ngay không, mấy Shade lặp lại đòn,
-- vào Stealth thì nhận mấy Darkness. `ratio` do `AMBUSH.tune` đo.
function AMBUSH.detect(inst)
	AMBUSH.on = nil
	local effect = inst.gemData.grantedEffect
	if not AMBUSH.can(effect.skillTypes) then return end
	local enter
	local mainGroup = build.mainSocketGroup
	for i, g in ipairs(build.skillsTab.socketGroupList) do
		for _, gem in ipairs(g.enabled and i ~= mainGroup and g.gemList or {}) do
			local e = gem.enabled and gem.gemData and gem.gemData.grantedEffect
			if e and not e.support and e.skillTypes[SkillType.GrantsStealth] and e.skillTypes[SkillType.Cooldown]
				and not e.skillTypes[SkillType.Triggered] and not e.skillTypes[SkillType.InbuiltTrigger] then
				build.mainSocketGroup = i
				rebuild()
				local o = build.calcsTab.mainOutput
				local cooldown, resets = num(o.Cooldown), false
				for _, set in ipairs(e.statSets) do
					for _, stat in ipairs(set.stats or {}) do resets = resets or stat:find("^skill_reset_a_cooldown_charge.*on_kill") ~= nil end
				end
				-- Shade chỉ lặp lại đòn cận chiến, và không lặp lại skill Conditional (cần Glory, Combo...; PoB gọi là HasUsageCondition).
				-- Đây là loại của chính gem; điều kiện do support thêm thì `AMBUSH.echoes` xét.
				local echo = e.skillTypes[SkillType.CreatesShades] and effect.skillTypes[SkillType.Melee] and not effect.skillTypes[SkillType.HasUsageCondition]
				local way = {
					cooldown = cooldown, resets = resets, skill = gem.gemData.name, inst = inst, shades = echo and 1 or 0, gain = AMBUSH.gain(g),
					unsure = AMBUSH.UNSURE[gem.gemData.gameId] or false,
				}
				if cooldown > 0 and (not enter or AMBUSH.better(way, enter)) then enter = way end
			end
		end
	end
	if not enter then return end
	build.mainSocketGroup = mainGroup
	rebuild()
	enter.ratio, enter.eclipse = 1, AMBUSH.find_eclipse()
	AMBUSH.on = enter
end

-- Đòn Ambush mạnh gấp mấy lần một đòn của phần skill đang tính (`on.ratio`). Có skill đổi hẳn cách đánh khi Ambush: PoB có phần
-- riêng tên "Ambushing", hoặc `CYCLES` nói đòn đó gồm những gì. Gọi lại sau `CYCLE.measure`, vì lệnh đó đổi phần đang tính.
function AMBUSH.tune(group, inst)
	local on = AMBUSH.on
	if not on then return end
	on.ratio = 1
	local seen, spec = {}, nil
	for _, p in ipairs(skill_parts(group)) do
		seen[p.label] = seen[p.label] or p
		spec = spec or CYCLES[p.id]
	end
	if spec and spec.fed and AMBUSH.engulfs() then spec = setmetatable(spec.fed, { __index = spec }) end
	local hits = seen.Ambushing and { { "Ambushing" } } or spec and spec.ambush
	if not hits and spec then
		-- Một lần đánh: đòn đầu của chuỗi và những thứ đi kèm mỗi lần đánh.
		hits = { spec.seq[1] and { spec.seq[1][1], hits = spec.seq[1].hits, dual = spec.seq[1].dual } }
		for _, a in ipairs(spec.also or {}) do if a.per ~= "cycle" then hits[#hits + 1] = a end end
	end
	if not hits then rebuild() return end
	local skill, set, cycle = group.mainActiveSkill, copyTable(inst.statSet or {}), CYCLE.on
	AMBUSH.on = nil
	rebuild()
	local normal, total = AMBUSH.per_use(build.calcsTab.mainOutput), 0
	for _, h in ipairs(hits) do
		if seen[h[1]] then
			use_part(group, inst, seen[h[1]])
			local m = AIM.source(build.calcsTab.mainOutput)
			local dual = num(m.MainHand and m.MainHand.AverageDamage) > 0 and num(m.OffHand and m.OffHand.AverageDamage) > 0
			total = total + AMBUSH.per_use(build.calcsTab.mainOutput) * (dual and h.dual or h.hits or 1)
		end
	end
	inst.statSet, group.mainActiveSkill, CYCLE.on = set, skill, cycle
	if normal > 0 and total > 0 then on.ratio = total / normal end
	AMBUSH.on = on
	rebuild()
end

-- Nói cho người chơi biết đòn Ambush được tính thế nào (`pobengine::advise::Ambush`).
function AMBUSH.info(o)
	local on = AMBUSH.on
	if not on or num(o.AmbushHit) <= 0 then return nil end
	return { skill = on.skill, cooldown = on.cooldown, every = o.AmbushEvery, resets = on.resets, full = num(o.DarknessHeld) > num(o.DarknessSure), hit = o.AmbushHit, normal = AMBUSH.per_use(o), darkness = o.AmbushDarkness, shades = o.AmbushShades, dps = AMBUSH.dps(o, out_dps(o)), eclipse = AMBUSH.eclipse_info(o) }
end

-- Eclipse để riêng, không cộng vào DPS: chưa biết đánh boss bao lâu thì đủ Glory để bật lại. `again` là lâu nhất bao nhiêu giây,
-- nếu chỉ có phần Darkness chắc chắn; build không có nguồn nào như vậy thì bỏ trống.
function AMBUSH.eclipse_info(o)
	local e, hit = AMBUSH.on.eclipse, num(o.EclipseHit)
	if not e or hit <= 0 then return nil end
	return { skill = e.skill, seconds = o.EclipseSeconds, hit = hit, dps = hit * num(o.Speed), glory = e.glory, again = num(o.DarknessPerSecond) > 0 and e.glory / o.DarknessPerSecond or nil }
end

-- DPS tính cả đòn Ambush khi đánh boss: mỗi lần vào Stealth được một đòn, đổi lại mất thời gian vào Stealth và một nhịp đánh.
function AMBUSH.dps(o, dps)
	local on, hit = AMBUSH.on, AMBUSH.hit(o)
	if not on or hit <= 0 then return dps end
	local busy = AMBUSH.ENTER + 1 / math.max(0.1, num(o.Speed))
	-- Đánh thường còn hơn thì người chơi không cần bỏ nhịp để vào Stealth.
	return dps + math.max(0, hit - dps * busy) / AMBUSH.every(on.cooldown, num(o.Speed))
end

-- Node lá (bỏ đi không làm đứt cây) đang được cộng.
-- Build của người chơi: node lo việc PoB không đo (đệ sống lâu, chạy nhanh, Impale) thì không đề nghị bỏ.
-- PoB đọc không hết một dòng nào đó của node (Shade, Darkness, Ambush...) cũng vậy: đo ra 0 không có nghĩa là vô ích.
local function unmeasured_node(node)
	if node.extra or node.unknown then return true end
	for _, l in ipairs(node.sd or {}) do
		if l:find("Movement Speed") or l:find("Impale") or l:find("^Minions") and (l:find("Life") or l:find("Resist")) then return true end
	end
	return false
end

local function leaves(spec)
	local list = {}
	for _, node in pairs(spec.allocNodes) do
		if movable(node) and node.depends and #node.depends == 1 and not (playing and (unmeasured_node(node) or AIM.keeps(node))) then
			list[#list + 1] = node
		end
	end
	return list
end

-- Dòng chỉ chạy trong một tình huống. PoB đo ra 0 khi tình huống đó chưa bật, nên không phải là vô ích.
local SITUATION = { " while ", " if you", " when ", " against ", "Recently", " during " }
-- Bỏ khỏi `list` (lá đã có `rg_loss`) những node như vậy, khi đang xem build của người chơi.
local function without_dormant(list)
	if not playing then return list end
	local out = {}
	for _, n in ipairs(list) do
		local dormant = false
		if math.abs(n.rg_loss) < 1e-4 then
			for _, l in ipairs(n.sd or {}) do
				for _, word in ipairs(SITUATION) do dormant = dormant or l:find(word, 1, true) ~= nil end
			end
		end
		if not dormant then out[#out + 1] = n end
	end
	return out
end

-- Node chưa cộng, nối được vào cây bằng tối đa `maxDist` điểm.
local function frontier(spec, maxDist)
	local list = {}
	for _, node in pairs(spec.nodes) do
		if not node.alloc and movable(node) and node.path and #node.path > 0 and #node.path <= maxDist then
			local ok = true
			for _, p in ipairs(node.path) do
				if not movable(p) then ok = false break end
			end
			if ok then list[#list + 1] = node end
		end
	end
	return list
end

local function set_of(list)
	local s = {}
	for _, n in ipairs(list) do s[n] = true end
	return s
end

-- Đường mới vẫn nối được vào cây sau khi bỏ các lá trong `removed`.
local function still_attached(path, removed)
	local last = path[#path]
	for _, nb in ipairs(last.linked) do
		if nb.alloc and not removed[nb] then return true end
	end
	return false
end

-- Node app có trong dữ liệu cây (chỉ phòng thử build đặt). Cây của PoB có vài node app chưa có:
-- chọn chúng thì build mở ra sẽ thiếu điểm.
local knownNodes
local function known_path(path)
	for _, n in ipairs(path) do
		if knownNodes and not knownNodes[n.id] then return false end
	end
	return true
end

-- ===== Bài học từ các build đã dựng (`crates/buildgen/src/recall.rs`) =====
-- Chỉ quyết định thứ nào đáng đo, PoB vẫn chấm: thứ chưa build nào giống vậy từng dùng thì hầu như luôn đo ra 0.
-- Một phần nhỏ thứ lạ vẫn được đo để bài học không khép kín.
local LEARN = { now = nil, STRANGE = 8, FRESH = 15 }

function LEARN.load(req)
	local r = req.learned
	LEARN.now = r and {
		supports = set_of(r.supports or {}), extras = set_of(r.extras or {}), nodes = set_of(r.nodes or {}),
		flat = {}, -- node đã đo mà không có ích trong lượt này
		short = nil, -- support còn đáng đo sau ô đầu tiên
		salt = #req.gems[1] + #(req.ascendancy_id or "") + #(req.defence or "") + (req.seed or 0),
	} or nil
end

-- Thứ lạ này có tới lượt được đo không: mỗi build một nhóm khác nhau.
function LEARN.strange(id)
	local h = LEARN.now.salt
	for i = 1, #id do h = (h * 31 + id:byte(i)) % 1000003 end
	return h % LEARN.STRANGE == 0
end

function LEARN.worth(kind, id)
	return not LEARN.now or LEARN.now[kind][id] or LEARN.strange(tostring(id))
end

-- Chỉ số ghi vào từng bước; cố vấn thay bằng bản có thêm mức chịu đòn.
local step_stats = stats
-- `steps` (tuỳ chọn): ghi lại từng lần đổi để hiện cho người dùng. Build của người chơi: lần đổi nào cũng phải đạt luật `JUDGE` nên
-- luôn có lúc dừng, và chỉ dừng khi mọi đường quanh cây đều không đạt; điểm gộp chỉ quyết định thử đường nào trước.
local function optimize_tree(w, deadline, log, steps)
	local spec = build.spec
	local rounds, evals = 0, 0
	-- Vòng đầu đo mọi node quanh cây, các vòng sau chỉ node đã học, hết thứ để đổi thì đo rộng lại: lối chơi ít build trong
	-- kho (bẫy, phép Physical) cần những node chưa build nào từng lấy.
	local wide = true
	while os.clock() < deadline do
		rounds = rounds + 1
		local calcFunc, base = build.calcsTab:GetMiscCalculator()
		local function eval(override)
			evals = evals + 1
			local o = calcFunc(override, false, nil, false)
			return objective(o, w), o
		end
		local b = objective(base, w)
		-- Mất bao nhiêu khi bỏ từng lá.
		local ls = leaves(spec)
		for _, n in ipairs(ls) do
			local v, o = eval({ removeNodes = { [n] = true } })
			n.rg_loss = b - v
			if JUDGE.ref then n.rg_fall = select(2, JUDGE.change(JUDGE.mark(base), JUDGE.mark(o))) end
		end
		ls = without_dormant(ls)
		table.sort(ls, function(x, y) return x.rg_loss < y.rg_loss or (x.rg_loss == y.rg_loss and x.id < y.id) end)
		-- Được bao nhiêu mỗi điểm khi thêm từng đường ngắn.
		local cands = {}
		-- giả định: passive_path
		for _, n in ipairs(frontier(spec, 3)) do
			if os.clock() >= deadline then break end
			local learn = LEARN.now
			local worth = known_path(n.path) and (not learn or not learn.flat[n.id] and (wide or LEARN.worth("nodes", n.id)))
			local g, o = 0, nil
			if worth then
				g, o = eval({ addNodes = set_of(n.path) })
				g = g - b
			end
			if worth and learn then
				-- Đo rồi mà không có ích thì các vòng sau của build này không đo lại; có ích thì coi như đã học.
				learn.flat[n.id] = g <= 0 or nil
				if g > 0 then learn.nodes[n.id] = true end
			end
			local fine = g > 0
			-- Thêm không mà chưa kết quả nào tăng rõ thì bỏ bớt node khác cũng không thể.
			if JUDGE.ref then fine = o ~= nil and JUDGE.change(JUDGE.ref, JUDGE.mark(o), gearLater) >= JUDGE.UP.swap end
			if fine then
				cands[#cands + 1] = { node = n, path = n.path, per = g / #n.path, gain = g }
			end
		end
		table.sort(cands, function(x, y) return x.per > y.per or (x.per == y.per and x.node.id < y.node.id) end)
		-- Đổi: bỏ các lá rẻ nhất, thêm đường tốt nhất có lợi thật (tính lại cả gói).
		-- Build của phòng thử: mỗi vòng đổi nhiều chỗ, vì đo lại cả cây sau từng lần đổi thì hết giờ khi mới đổi được vài điểm.
		local done, many = false, not JUDGE.ref and not steps
		for ci = 1, math.min(#cands, many and 40 or math.huge) do
			if os.clock() >= deadline then break end
			local c = cands[ci]
			if done then
				-- Cây vừa đổi: đường tới node này và các lá có thể đã khác.
				if c.node.alloc or not c.node.path or #c.node.path > 3 or not known_path(c.node.path) then goto next end
				c.path = c.node.path
				local still = {}
				for _, l in ipairs(ls) do if l.alloc and l.depends and #l.depends == 1 then still[#still + 1] = l end end
				ls = still
			end
			local inPath = set_of(c.path)
			local function cheapest(from)
				local removed, rlist = {}, {}
				for _, l in ipairs(from) do
					if #rlist >= #c.path then break end
					if not inPath[l] then
						removed[l] = true
						rlist[#rlist + 1] = l
					end
				end
				if #rlist < #c.path or not still_attached(c.path, removed) then return nil end
				local v, o = eval({ addNodes = set_of(c.path), removeNodes = removed })
				if JUDGE.ref and not JUDGE.ok(o, JUDGE.UP.swap) or not JUDGE.ref and v <= b + 1e-4 then return nil end
				return rlist, v
			end
			local rlist, v = cheapest(ls)
			-- Các lá rẻ nhất theo điểm gộp có khi dồn hết phần mất vào một kết quả: thử các lá làm kết quả nào cũng giảm ít nhất.
			if not rlist and JUDGE.ref then
				local even = { unpack(ls) }
				table.sort(even, function(x, y) return x.rg_fall < y.rg_fall or (x.rg_fall == y.rg_fall and x.id < y.id) end)
				rlist, v = cheapest(even)
			end
			if rlist then
				local undo, before, whole = spec:CreateUndoState(), spec:CountAllocNodes(), true
				-- Hai lá trên cùng một vòng: bỏ lá này thì lá kia thành cầu nối, bỏ tiếp là rụng cả nhánh.
				for _, l in ipairs(rlist) do
					whole = whole and #l.depends == 1
					if whole then spec:DeallocNode(l) end
				end
				if not whole then
					spec:RestoreUndoState(undo)
					rebuild()
					goto next
				end
				spec:AllocNode(c.node)
				rebuild()
				-- Tính thử có khi khác tính thật: build của người chơi thì phải đo lại, không đạt luật thì trả về như cũ.
				if JUDGE.ref and (not JUDGE.ok(build.calcsTab.mainOutput, JUDGE.UP.swap) or spec:CountAllocNodes() > before) then
					spec:RestoreUndoState(undo)
					rebuild()
					goto next
				end
				if JUDGE.ref then JUDGE.accept(build.calcsTab.mainOutput, JUDGE.UP.swap) end
				if steps then
					local why = TRUST.nodes(TRUST.take(), c.path, rlist)
					local add, rem = {}, {}
					for _, n in ipairs(c.path) do add[#add + 1] = n.dn end
					for _, n in ipairs(rlist) do rem[#rem + 1] = n.dn end
					steps[#steps + 1] = { kind = "passive", add = add, remove = rem, after = step_stats(), reason = why }
				end
				log(string.format("vòng %d: +%s -%d lá (%.4f -> %.4f)", rounds, c.node.dn, #rlist, b, v))
				done = true
				if not many then break end
				calcFunc, base = build.calcsTab:GetMiscCalculator()
				b = objective(base, w)
			end
			::next::
		end
		if not done and (wide or not LEARN.now) then break end
		wide = not done
	end
	return rounds, evals
end

-- Support gắn được vào skill không, để app khuyên dùng: theo loại skill như PoB, và theo chữ trên gem. Dauntless ghi không hỗ trợ skill
-- có hồi chiêu mà danh sách loại bị cấm trong file game lại không có mục đó, nên PoB vẫn cho gắn. Chưa thử trong game thì không khuyên.
-- nguồn: crates/buildgen/data/codex/corrections.json, mục Dauntless
local function can_support(effect, active)
	if effect.support and active.skillTypes[SkillType.Cooldown] and (effect.description or ""):find("Cannot Support[^%.]-Cooldown") then return false end
	return calcLib.canGrantedEffectSupportActiveSkill(effect, active)
end

-- ===== Nhóm của support =====
-- Hai support có chung ít nhất một nhóm (Category trong game) thì không gắn chung một skill; một support có thể thuộc hai nhóm.
-- nguồn: `gemFamily` của PoB, chính là `family` trong crates/buildgen/data/codex/supports.json. Mã gem không nói được nhóm: Rage I
-- và Bloodthirst cùng nhóm, Eternal Flame II và Inferno (mã EternalFlameThree) thì không.
local FAMILY = {}

-- giả định: no_category. Support PoB không ghi nhóm chỉ trùng với chính nó, và người chơi được báo, xem `FAMILY.unsure`.
function FAMILY.clash(a, b)
	if not (a and b and a.grantedEffect and b.grantedEffect and a.grantedEffect.support and b.grantedEffect.support) then return false end
	if a.gameId == b.gameId then return true end
	for _, x in ipairs(a.grantedEffect.gemFamily or {}) do
		for _, y in ipairs(b.grantedEffect.gemFamily or {}) do
			if x == y then return true end
		end
	end
	return false
end

-- `gem` gắn thêm vào `list` được không; `except` là viên sẽ bị `gem` thế chỗ.
function FAMILY.fits(gem, list, except)
	for _, inst in ipairs(list) do
		if inst ~= except and FAMILY.clash(gem, inst.gemData) then return false end
	end
	return true
end

-- Hai bậc của cùng một support: Rage I và Rage III. Game ghi bậc bằng số La Mã ở cuối tên.
function FAMILY.same_gem(a, b)
	if not (a and b) then return false end
	local function stem(name) return (name:gsub(" [IV]+$", "")) end
	return a.gameId == b.gameId or FAMILY.clash(a, b) and stem(a.name) == stem(b.name)
end

-- Support chưa biết nhóm đang gắn chung với viên khác, và những viên như vậy trong lời khuyên (`names` = {[tên] = true}).
function FAMILY.unsure(names)
	local found = {}
	local function look(gem)
		local e = gem and gem.grantedEffect
		if e and e.support and not (e.gemFamily and e.gemFamily[1]) then found[gem.name] = true end
	end
	for _, g in ipairs(build.skillsTab.socketGroupList) do
		local list = {}
		for _, inst in ipairs(g.enabled and g.gemList or {}) do
			if inst.enabled ~= false and inst.gemData and inst.gemData.grantedEffect.support then list[#list + 1] = inst.gemData end
		end
		if #list > 1 then for _, gem in ipairs(list) do look(gem) end end
	end
	for _, gem in pairs(names and data.gems or {}) do if names[gem.name] then look(gem) end end
	return setmetatable(sorted_keys(found), { __jsontype = "array" })
end

-- PoB đặt quái cách 2 m khi người chơi không ghi khoảng cách. Cận chiến thật ra áp sát, nên support mạnh khi đứng gần
-- (Close Combat) bị đo thiếu. Chạy `body` với quái đứng cách 1 m; nil khi không phải cận chiến hoặc đã ghi khoảng cách.
local function up_close(body)
	local main, config = build.calcsTab.mainEnv.player.mainSkill, build.configTab
	if not main.skillTypes[SkillType.Melee] or config.input.enemyDistance ~= nil then return nil end
	config.input.enemyDistance = 10
	config:BuildModList()
	local ok, r = pcall(body)
	config.input.enemyDistance = nil
	config:BuildModList()
	if not ok then error(r, 0) end
	return r
end

-- ===== Công dụng của support =====
-- Lấy từ từ điển game (crates/buildgen/src/codex.rs), gửi kèm yêu cầu dưới dạng {[id gem] = {gain[], lose[]}}.
-- Hai support chỉ thay nhau được khi làm cùng một việc; khác việc thì là đánh đổi, người chơi tự chọn.
local ROLE = {
	known = {},
	-- Cùng một việc: làm đòn đánh đau hơn, và PoB đo được trọn vẹn.
	SAME = { damage = "hit", crit_chance = "hit", crit_damage = "hit", level = "hit", expose = "hit", accuracy = "hit" },
	-- Mất những thứ này thì PoB đã trừ vào số đo.
	MEASURED = { hit = true, cost = true, mana = true },
	-- Tên việc quá chung: hai support cùng ghi "buff" chưa chắc làm giống nhau.
	VAGUE = { buff = true, trigger = true, resource = true, ground = true, placement = true, condition = true, skill = true, info = true, limit = true, minion = true },
}

function ROLE.load(purposes)
	ROLE.known = {}
	for id, p in pairs(purposes or {}) do ROLE.known[id] = { gain = set_of(p.gain or {}), lose = set_of(p.lose or {}) } end
end

function ROLE.jobs(set)
	local jobs = {}
	for p in pairs(set) do jobs[ROLE.SAME[p] or p] = true end
	return jobs
end

-- `new` làm được mọi việc của `old` và không mất thêm mặt nào PoB không trừ vào số đo.
function ROLE.same(old, new)
	if FAMILY.same_gem(old, new) then return true end
	local a, b = ROLE.known[old.gameId], ROLE.known[new.gameId]
	if not a or not b or not next(a.gain) then return false end
	local has, lost = ROLE.jobs(b.gain), ROLE.jobs(a.lose)
	for job in pairs(ROLE.jobs(a.gain)) do
		if ROLE.VAGUE[job] or not has[job] then return false end
	end
	for job in pairs(ROLE.jobs(b.lose)) do
		if not lost[job] and not ROLE.MEASURED[job] then return false end
	end
	return true
end

-- Đổi `old` lấy `new` thì được thêm và mất đi những công dụng nào.
function ROLE.change(old, new)
	local a, b = ROLE.known[old.gameId], ROLE.known[new.gameId]
	local gets, gives = setmetatable({}, { __jsontype = "array" }), setmetatable({}, { __jsontype = "array" })
	if a and b then
		local got = {}
		for p in pairs(b.gain) do if not a.gain[p] then got[p] = true end end
		for p in pairs(a.lose) do if not b.lose[p] then got[p] = true end end
		for _, p in ipairs(sorted_keys(got)) do gets[#gets + 1] = p end
		local lost = {}
		for p in pairs(a.gain) do if not b.gain[p] then lost[p] = true end end
		for p in pairs(b.lose) do if not a.lose[p] then lost[p] = true end end
		for _, p in ipairs(sorted_keys(lost)) do gives[#gives + 1] = p end
	end
	return gets, gives
end

-- Thử thay từng support bằng support khác hợp với kỹ năng chính; giữ nếu tốt hơn.
-- `held`: chỉ thay các viên `USAGE.hold` đang tháo ra.
local function optimize_supports(w, pool, deadline, log, group, steps, held)
	group = group or build.skillsTab.socketGroupList[1]
	local main = build.calcsTab.mainEnv.player.mainSkill
	if not group or not main then return 0 end
	-- Gem kỹ năng (không phải support) đầu tiên của nhóm.
	local mainGem
	for _, g in ipairs(group.gemList) do
		if g.gemData and not (g.gemData.grantedEffect and g.gemData.grantedEffect.support) then
			mainGem = g.gemData
			break
		end
	end
	-- Support cho minion chỉ có nghĩa khi kỹ năng chính là minion (PoB vẫn cộng sát thương khi không có minion).
	local minionMain = mainGem and mainGem.tags and mainGem.tags.minion
	local fits = {}
	for _, id in ipairs(pool or {}) do
		local v = data.gemsByGameId[id]
		local gem = v and (v[1] or select(2, next(v)))
		if gem and gem.grantedEffect and gem.grantedEffect.support
			and (minionMain or not (gem.tags and gem.tags.minion))
			-- Phòng thử build không tự chọn viên thêm điều kiện dùng; với build của người chơi thì luật `JUDGE` lo.
			and (JUDGE.ref or not USAGE.kind(gem.grantedEffect))
			and can_support(gem.grantedEffect, main) then
			fits[#fits + 1] = { id = id, gem = gem }
		end
	end
	local evals = 0
	-- Có bài học thì chỉ ô đầu tiên đo hết; các ô sau đo support từng có ích và những support tốt nhất vừa thấy.
	local learn, found = LEARN.now, {}
	local function short_list()
		table.sort(found, function(x, y) return x.v > y.v or (x.v == y.v and x.f.id < y.f.id) end)
		learn.short = {}
		for _, f in ipairs(fits) do if LEARN.worth("supports", f.id) then learn.short[f.id] = true end end
		for i = 1, math.min(LEARN.FRESH, #found) do learn.short[found[i].f.id] = true end
	end
	for slot = 1, #group.gemList do
		if os.clock() >= deadline then break end
		local inst = group.gemList[slot]
		local isSupport = inst.gemData and inst.gemData.grantedEffect and inst.gemData.grantedEffect.support
		if not isSupport or inst.enabled == false and not inst.rgHeld or inst.rgKeep or held and not inst.rgHeld then goto continue end
		local calcFunc, base = build.calcsTab:GetMiscCalculator()
		local orig = { gemData = inst.gemData, gemId = inst.gemId, skillId = inst.skillId, nameSpec = inst.nameSpec, level = inst.level, enabled = inst.enabled }
		local best, bestV, tried = nil, objective(base, w), {}
		-- Thay viên có điều kiện: build đang trả nổi Mana và Life thì viên mới không được làm nó thiếu, vì thiếu là không được vào kho.
		-- nguồn: `LIFE.sustain`, 1 là đủ cả trận
		local paid = held and LIFE.sustain(base) >= 1
		local least = inst.rgFree and JUDGE.UP.add or JUDGE.UP.swap
		for _, f in ipairs(fits) do
			if os.clock() >= deadline then break end
			-- Build của người chơi: chỉ tự thay bằng support cùng công dụng. Ô vừa thêm thì chọn tự do.
			if FAMILY.fits(f.gem, group.gemList, inst) and (f.gem ~= orig.gemData or inst.rgFree) and (not learn or not learn.short or learn.short[f.id]) and (not JUDGE.ref or inst.rgFree or ROLE.same(orig.gemData, f.gem)) then
				inst.gemData = f.gem
				inst.level = 1
				inst.enabled = true
				evals = evals + 1
				local o = calcFunc(nil, false, nil, false)
				local v = objective(o, w)
				if learn and not learn.short then found[#found + 1] = { f = f, v = v } end
				if JUDGE.ref then tried[#tried + 1] = { f = f, o = o }
				elseif v > bestV + 1e-4 and not (paid and LIFE.sustain(o) < 1) then best, bestV = f, v end
			end
		end
		-- Build của người chơi: viên đạt luật có điểm cao nhất; cận chiến thì phải đạt luật cả khi áp sát. Gọi lại ở mức khác của giả định
		-- thì biết lúc đó app chọn viên nào.
		local function choose(list)
			local better = {}
			for _, c in ipairs(list) do if JUDGE.ok(c.o, least) then better[#better + 1] = { f = c.f, v = objective(c.o, w) } end end
			table.sort(better, function(x, y) return x.v > y.v or (x.v == y.v and x.f.id < y.f.id) end)
			if #better == 0 then return nil end
			local close = up_close(function()
				local calc = build.calcsTab:GetMiscCalculator()
				local function measure(gem)
					inst.gemData, inst.level = gem, gem == orig.gemData and orig.level or 1
					return JUDGE.mark(calc(nil, false, nil, false))
				end
				-- Áp sát thì số gốc cũng khác. Ô vừa thêm thì so với khi ô còn trống.
				inst.enabled = not inst.rgFree
				local was = measure(orig.gemData)
				inst.enabled = true
				for _, b in ipairs(better) do if JUDGE.call(was, measure(b.f.gem), least, gearLater) == "better" then return b.f end end
				return false
			end)
			if close == nil then return better[1].f end
			return close or nil
		end
		if JUDGE.ref then best = choose(tried) end
		if best then
			TRUST.rivals = {}
			for i, e in ipairs(TRUST.ends or {}) do
				local other = TRUST.at(e, function()
					local list = tried
					if e.pob then
						local calc = build.calcsTab:GetMiscCalculator()
						list = {}
						for n, c in ipairs(tried) do
							inst.gemData, inst.level = c.f.gem, 1
							list[n] = { f = c.f, o = calc(nil, false, nil, false) }
						end
					end
					return choose(list)
				end)
				if other and other ~= best then TRUST.rivals[i] = TRUST.rival(other.gem) end
			end
		end
		for k, v in pairs(orig) do inst[k] = v end
		if learn and not learn.short then short_list() end
		if best then
			log("support " .. slot .. ": " .. tostring(orig.nameSpec) .. " -> " .. best.gem.name)
			inst.enabled, inst.rgHeld = true, nil
			inst.gemData = best.gem
			inst.gemId = best.gem.id
			inst.skillId = best.gem.grantedEffectId
			inst.nameSpec = best.gem.name
			build.skillsTab:ProcessSocketGroup(group)
			rebuild()
			-- Ô vừa thêm thì nơi gọi đo lại rồi mới nhận.
			local why
			if JUDGE.ref and not inst.rgFree then
				JUDGE.accept(build.calcsTab.mainOutput, least)
				why = TRUST.gem(TRUST.rest(TRUST.take() or TRUST.note(), base, build.calcsTab.mainOutput, { best.gem }), best.gem, 1, orig.gemData, orig.level)
			end
			if steps then
				steps[#steps + 1] = { kind = "support", from = orig.gemData and orig.gemData.name or tostring(orig.nameSpec), to = best.gem.name, after = step_stats(), reason = why }
			end
		end
		::continue::
	end
	return evals
end

-- Node người chơi tự cộng: bỏ điểm xuất phát và thưởng quest.
local function allocated_nodes()
	local nodes = {}
	for id, node in pairs(build.spec.allocNodes) do
		if node.type ~= "ClassStart" and node.type ~= "AscendClassStart" and not node.isQuestReward then nodes[#nodes + 1] = id end
	end
	table.sort(nodes)
	return nodes
end

-- Id gem của nhóm skill chính.
local function main_gems()
	local gems = {}
	for _, g in ipairs(build.skillsTab.socketGroupList[1].gemList) do
		gems[#gems + 1] = g.gemData and g.gemData.gameId or g.gemId
	end
	return gems
end

-- ===== Chỉ số để tìm chỗ yếu của build đã import =====

-- Các ô trang bị chính được chấm (bỏ jewel, flask, charm).
local REPORT_SLOTS = {
	["Weapon 1"] = true, ["Weapon 2"] = true, Helmet = true, ["Body Armour"] = true, Gloves = true,
	Boots = true, Amulet = true, ["Ring 1"] = true, ["Ring 2"] = true, Belt = true,
}

local function short(o)
	local dps = num(o.FullDPS)
	if dps <= 0 then dps = num(o.CombinedDPS) end
	if dps <= 0 then dps = num(o.TotalDPS) end
	return { dps = dps, ehp = num(o.TotalEHP) }
end

-- Chỉ số để tìm chỗ yếu (`runeglass_buildscore::findings`): duy trì mana/máu, Spirit, thuộc tính. Đòn chịu được từng hệ nằm ở `RESULT`.
local function extended(o)
	local s = stats(o)
	s.spirit = num(o.Spirit)
	s.spirit_unreserved = num(o.SpiritUnreserved)
	s.mana_use = MANA.read(o)
	s.life_use = LIFE.read(o)
	s.life_regen = num(o.LifeRegenRecovery)
	s.life_leech = num(o.LifeLeechGainRate)
	s.life_recoup = num(o.LifeRecoup)
	s.es_recharge = num(o.EnergyShieldRecharge)
	s.attributes = {
		str = num(o.Str), dex = num(o.Dex), int = num(o.Int),
		req_str = num(o.ReqStr), req_dex = num(o.ReqDex), req_int = num(o.ReqInt),
	}
	return s
end

-- XML build -> {stats mở rộng, slots: [{slot, item, rarity, without: {dps, ehp}}]}.
-- without = chỉ số khi tháo món ở ô đó (ô trống: bằng chỉ số hiện tại).
function runeglass_report(xml)
	loadBuildFromXML(xml, "runeglass")
	loadedXml = xml
	local itemsTab = build.itemsTab
	local calcFunc, base = build.calcsTab:GetMiscCalculator()
	local report = extended(base)
	local weaponSet = build.calcsTab.mainEnv and build.calcsTab.mainEnv.weaponSet or itemsTab.activeItemSet.weaponSet
	-- Ô vũ khí phụ trống vì đang cầm vũ khí hai tay: không tính là ô trống.
	local w1slot = itemsTab.slots["Weapon 1"]
	local w1 = w1slot and itemsTab.items[w1slot.selItemId]
	local twoHanded = w1 and w1.base and w1.base.type and not (data.weaponTypeInfo[w1.base.type] or {}).oneHand
	local slots = {}
	for _, slot in ipairs(itemsTab.orderedSlots) do
		local name = slot.slotName
		if REPORT_SLOTS[name] and not slot.inactive and (not slot.weaponSet or slot.weaponSet == weaponSet) then
			local cur = itemsTab.items[slot.selItemId]
			if not (name == "Weapon 2" and not cur and twoHanded) then
				slots[#slots + 1] = {
					slot = name,
					item = cur and cur.name or nil,
					rarity = cur and cur.rarity or nil,
					without = cur and short(calcFunc({ repSlotName = name, repItem = nil })) or short(base),
				}
			end
		end
	end
	report.slots = slots
	return dkjson.encode(report)
end

-- ===== "Đã mặc món này": thay món vào một ô của build đã lưu =====

-- {xml, item, slot} -> XML build mới (PoB tự ghi), để app lưu lại thay bản cũ.
function runeglass_equip_item(json)
	local req = dkjson.decode(json)
	loadBuildFromXML(req.xml, "runeglass")
	local itemsTab = build.itemsTab
	local slot = itemsTab.slots[req.slot]
	assert(slot, "PoB không có ô " .. tostring(req.slot))
	local item = new("Item"):Item((req.item:gsub("\r\n", "\n")))
	assert(item.base, "PoB không nhận ra món đồ này")
	assert(itemsTab:IsItemValidForSlot(item, req.slot), "món này không mặc được ở ô " .. req.slot)
	itemsTab:AddItem(item, true)
	slot:SetSelItemId(item.id)
	itemsTab:PopulateSlots()
	build.buildFlag = true
	local xml = build:SaveDB("runeglass")
	assert(xml, "PoB không ghi được build")
	loadedXml = nil
	return xml
end

-- ===== Trang nhân vật: DPS từng kỹ năng, chỉ số, node ngoài bản đồ cây =====

-- Khoá giống PlayerStat trong XML của PoB, để giao diện dùng chung một bảng; thêm vài số PoB không ghi vào XML.
local CHARACTER_STATS = {
	"Str", "Dex", "Int", "EffectiveMovementSpeedMod", "PowerChargesMax", "FrenzyChargesMax", "EnduranceChargesMax",
	"Life", "EnergyShield", "Ward", "Mana", "Spirit", "SpiritUnreserved", "Armour", "PhysicalDamageReduction",
	"Evasion", "EvadeChance", "DeflectChance", "EffectiveBlockChance", "FireResist", "ColdResist", "LightningResist", "ChaosResist",
	"TotalEHP", "PhysicalMaximumHitTaken", "FireMaximumHitTaken", "ColdMaximumHitTaken",
	"LightningMaximumHitTaken", "ChaosMaximumHitTaken", "LifeRegenRecovery", "ManaRegenRecovery",
	"EnergyShieldRecharge",
}

-- {xml, nodes: [id cần tên], boss} -> {stats: {khoá: số}, skills: [{group, name, dps, speed, crit, crit_multi, hit}], nodes: [{id, name, stats}], assumes}.
-- PoB chỉ tính một kỹ năng chính mỗi lần, nên lần lượt chọn từng nhóm làm kỹ năng chính rồi trả về như cũ.
local function character(req)
	loadBuildFromXML(req.xml, "runeglass")
	loadedXml = nil
	local chosen = build.skillsTab.socketGroupList[build.mainSocketGroup]
	MINION.open(chosen and MINION.gem(chosen))
	local minions = MINION.on
	local stats = {}
	for _, k in ipairs(CHARACTER_STATS) do
		local v = build.calcsTab.mainOutput[k]
		if type(v) == "number" and v == v and math.abs(v) < math.huge then stats[k] = v end
	end
	local skills = setmetatable({}, { __jsontype = "array" })
	local main = build.mainSocketGroup
	for i, group in ipairs(build.skillsTab.socketGroupList) do
		local gem = group.gemList[1] and group.gemList[1].gemData
		-- Bỏ đòn đánh thường: PoB tính được DPS nhưng không phải kỹ năng người chơi chọn.
		local basic = not gem or tostring(gem.gameId):find("PlayerDefault", 1, true)
		if group.enabled and group.slotEnabled ~= false and not basic then
			build.mainSocketGroup, MINION.on = i, i == main and minions or nil
			rebuild()
			local o = build.calcsTab.mainOutput
			local dps = out_dps(o)
			if dps > 0 and dps < math.huge then
				skills[#skills + 1] = {
					group = i, name = group.displayLabel, dps = dps, speed = num(o.Speed),
					crit = num(o.CritChance), crit_multi = num(o.CritMultiplier) * 100, hit = num(o.HitChance),
				}
			end
		end
	end
	build.mainSocketGroup, MINION.on = main, minions
	local nodes = setmetatable({}, { __jsontype = "array" })
	for _, id in ipairs(req.nodes or {}) do
		local n = build.spec.nodes[id] or build.spec.tree.nodes[id]
		if n and n.dn then
			nodes[#nodes + 1] = { id = id, name = n.dn, stats = setmetatable(n.sd or {}, { __jsontype = "array" }) }
		end
	end
	rebuild()
	local team = ASSUME.minions(out_dps)
	MINION.on = nil
	return dkjson.encode({ stats = stats, skills = skills, nodes = nodes, assumes = { minions = team, boss = ASSUME.boss(out_dps), penalty = ASSUME.penalty_now(), crit_ramp = ASSUME.crit_ramp() } })
end

function runeglass_character(json)
	local req = dkjson.decode(json)
	return ASSUME.against(req.boss, function() return character(req) end)
end

-- ===== Kiến thức game: kỹ năng, support, aura, passive và cách chúng tác động (cho Cố vấn build) =====

-- Cờ bit của mod -> tên ("Attack", "Spell", "Fire"…).
local function flag_names(value, names)
	local list = {}
	for k, v in pairs(names) do
		if type(v) == "number" and v > 0 and bit.band(value or 0, v) == v and bit.band(v, v - 1) == 0 then list[#list + 1] = k end
	end
	table.sort(list)
	return #list > 0 and list or nil
end

local EFFECT_TAGS = { Aura = true, AuraDebuff = true, Buff = true, Debuff = true, Curse = true, Guard = true, Warcry = true }

-- Một mod của PoB -> dạng gọn: tên, loại (BASE/INC/MORE/FLAG), giá trị và điều kiện kèm theo.
local function plain_mod(m, value)
	local out = { n = m.name, t = m.type }
	local v = value or m.value
	if type(v) == "number" then out.v = v
	elseif type(v) == "table" and v.mod then
		-- "Kẻ địch có…", "Minion có…": giữ mod bên trong.
		local inner = plain_mod(v.mod)
		inner.on = m.name
		return inner
	end
	out.f = flag_names(m.flags, ModFlag)
	out.k = flag_names(m.keywordFlags, KeywordFlag)
	local cond
	for _, tag in ipairs(m) do
		local names = tag.varList or (tag.var and { tag.var }) or tag.statList or (tag.stat and { tag.stat })
			or (tag.skillType and { SkillTypeName[tag.skillType] }) or tag.skillNameList or (tag.skillName and { tag.skillName })
		if tag.type == "GlobalEffect" then
			if EFFECT_TAGS[tag.effectType] then out.e = tag.effectType end
		elseif names then
			local list = {}
			for _, n in ipairs(names) do list[#list + 1] = tostring(n) end
			cond = cond or {}
			cond[#cond + 1] = { t = tag.type, a = tag.actor, n = list, no = tag.neg or nil }
		end
	end
	out.c = cond
	return out
end

-- Vài loại skill có hai tên cho một số (Damage và Hit). PoB lấy tên nào là tuỳ lần chạy, nên chọn cố định một tên.
for name, id in pairs(SkillType) do
	if name > (SkillTypeName[id] or "") then SkillTypeName[id] = name end
end

local function type_names(expr)
	local list = {}
	for _, t in ipairs(expr or {}) do list[#list + 1] = SkillTypeName[t] or tostring(t) end
	return #list > 0 and list or nil
end

-- Mod mà các chỉ số của gem tạo ra ở một level (theo bảng quy đổi của PoB).
local function gem_mods(effect, level)
	local mods = {}
	for _, set in ipairs(effect.statSets or {}) do
		local function add(stat, value)
			local map = (set.statMap and set.statMap[stat]) or (effect.statMap and effect.statMap[stat]) or data.skillStatMap[stat]
			if not map then return end
			for _, m in ipairs(map) do
				if type(m) == "table" and m.name then
					local v = map.value or value
					if type(v) == "number" then v = v * (map.mult or 1) / (map.div or 1) + (map.base or 0) else v = nil end
					mods[#mods + 1] = plain_mod(m, type(m.value) ~= "table" and v or nil)
				end
			end
		end
		for _, s in ipairs(set.constantStats or {}) do add(s[1], s[2]) end
		local lv = set.levels and (set.levels[level] or set.levels[1]) or {}
		for i, s in ipairs(set.stats or {}) do add(s, lv[i]) end
	end
	return #mods > 0 and mods or nil
end

-- Kỹ năng bền (aura, herald, buff) giữ bao nhiêu Spirit.
local function spirit_cost(effect, level)
	local lv = effect.levels and (effect.levels[level] or effect.levels[1])
	return lv and lv.spiritReservationFlat or nil
end

local KNOWLEDGE_GEM_LEVEL = 14

-- "" -> {tree, skills[], supports[], passives[]}. Đọc từ dữ liệu của PoB đang cài nên luôn theo bản game mà PoB hỗ trợ.
function runeglass_knowledge()
	newBuild()
	local tree = build.spec.tree
	local skills, supports, passives = {}, {}, {}
	for _, key in ipairs(sorted_keys(data.gems)) do
		local gem = data.gems[key]
		local e = gem.grantedEffect
		if e and not e.hidden and not (gem.name or ""):find("DNT") then
			if e.support then
				supports[#supports + 1] = {
					id = gem.gameId, name = gem.name, text = e.description,
					family = e.gemFamily, lineage = e.isLineage or nil,
					require = type_names(e.requireSkillTypes), exclude = type_names(e.excludeSkillTypes),
					adds = type_names(e.addSkillTypes), spirit = spirit_cost(e, 1), mods = gem_mods(e, 1),
				}
			else
				local types = {}
				for t, on in pairs(e.skillTypes or {}) do
					if on then types[#types + 1] = SkillTypeName[t] or tostring(t) end
				end
				table.sort(types)
				local minion = {}
				for t, on in pairs(e.minionSkillTypes or {}) do
					if on then minion[#minion + 1] = SkillTypeName[t] or tostring(t) end
				end
				table.sort(minion)
				skills[#skills + 1] = {
					id = gem.gameId, name = gem.name, text = e.description, tier = gem.Tier,
					types = types, minion_types = #minion > 0 and minion or nil,
					weapons = e.weaponTypes and sorted_keys(e.weaponTypes) or nil,
					persistent = e.skillTypes and e.skillTypes[SkillType.Persistent] or nil,
					spirit = spirit_cost(e, KNOWLEDGE_GEM_LEVEL),
					no_support = e.cannotBeSupported or nil, mods = gem_mods(e, KNOWLEDGE_GEM_LEVEL),
				}
			end
		end
	end
	local function passive(node, id, class)
		local mods = {}
		for _, m in ipairs(node.modList or {}) do mods[#mods + 1] = plain_mod(m) end
		if #mods == 0 and #(node.sd or {}) == 0 then return end
		passives[#passives + 1] = {
			h = id, name = node.dn, kind = node.type, asc = node.ascendancyName, class = class,
			stats = node.sd, mods = #mods > 0 and mods or nil,
		}
	end
	for _, id in ipairs(sorted_keys(tree.nodes)) do
		local node = tree.nodes[id]
		if type(id) == "number" and node.type ~= "ClassStart" and node.type ~= "AscendClassStart" and node.type ~= "Socket" and not node.isAttribute then
			passive(node, id)
			-- Một số node đổi tác dụng theo class (cùng vị trí trên cây chung).
			if node.isSwitchable then
				for _, class in ipairs(sorted_keys(node.options)) do
					local o = node.options[class]
					if o.modList then passive(o, id, class) end
				end
			end
		end
	end
	return dkjson.encode({ tree = build.spec.treeVersion, skills = skills, supports = supports, passives = passives })
end

-- ===== Điều kiện build thật sự tạo ra =====
-- PoB mặc định tắt mọi điều kiện, nên passive "chống kẻ địch dính Poison" ra 0 dù build gây Poison liên tục.

local RECENTLY = 4 -- giây, định nghĩa "Recently" của game

-- ===== Thời gian bấm skill khác =====
-- Lúc bấm một skill khác thì không đánh skill chính được. Dùng chung cho mọi skill phải bấm lại đều để giữ một thứ gì đó (trạng thái, và sau này
-- là Charge, Infusion). Skill nói "can be used while using other Skills to interrupt them" ngắt skill kia nên cũng tính. nguồn: codex/skills.json. Disengage và
-- Frozen Locus chỉ nói "can be used while using other skills", không nói ngắt: vẫn tính. giả định: beside_time
-- (Sand Scour, Shroud; loại CanCancelActions)
PACE = {
	-- mức app chọn: các nhịp dùng lại được thử, so với thời gian thứ cần giữ kéo dài. Cứ `span * k` giây dùng một lần.
	TRIES = { 0.25, 0.35, 0.5, 0.7, 1, 1.4, 2 },
	-- Phần thời gian phải bấm skill chính: dưới 1 khi nó có thời gian hồi hoặc mỗi lúc chỉ có một cái (`FUEL.load`).
	load = 1,
}

-- Các nhịp thử cho một skill {least: nhanh nhất bao nhiêu giây một lần, span: thứ nó giữ kéo dài bao lâu, fixed: nhịp đã định, vì thứ khác cần nó}. math.huge là không dùng.
function PACE.tries(s)
	if s.fixed then return { s.fixed } end
	-- Không dùng được lên boss một mình (`FUEL_ALONE`).
	if s.never then return { math.huge } end
	-- Không mất thời gian thì dùng nhanh nhất có thể.
	if s.busy <= 0 then return { s.least } end
	local list = { math.huge, s.least }
	for _, k in ipairs(PACE.TRIES) do if s.span * k > s.least then list[#list + 1] = s.span * k end end
	-- Nguồn Charge, Infusion: nhịp nhanh nhất có ích và nhịp vừa đủ cho skill chính (`FUEL.states`).
	for _, v in ipairs(s.extra or {}) do if v > s.least then list[#list + 1] = v end end
	return list
end

-- Phần thời gian còn lại để đánh skill chính, khi skill thứ i (mỗi lần bấm mất `busy` giây) được dùng cứ `every[i]` giây một lần.
function PACE.free(skills, every)
	local left = 1
	for i, s in ipairs(skills) do left = left - s.busy / every[i] end
	-- Skill chính không phải bấm liên tục thì tay rảnh sẵn một phần.
	return math.max(0, math.min(1, left / PACE.load))
end

-- Nhịp cho sát thương cao nhất sau khi trừ thời gian bấm. `value(every)`: sát thương khi giữ các nhịp đó mà chưa trừ. Bằng nhau thì bấm ít hơn.
-- Trả về every, free, sát thương sau khi trừ.
function PACE.best(skills, value)
	local best, bestFree, bestDps
	local every = {}
	local function try(i)
		if i <= #skills then
			for _, v in ipairs(PACE.tries(skills[i])) do
				every[i] = v
				try(i + 1)
			end
			every[i] = nil
			return
		end
		local free = PACE.free(skills, every)
		if free <= 0 then return end
		local dps = value(every) * free
		-- mức app chọn: 1e-6 là sai số làm tròn.
		if not best or dps > bestDps * (1 + 1e-6) then best, bestFree, bestDps = { unpack(every, 1, #skills) }, free, dps end
	end
	try(1)
	if not best then
		best = {}
		for i in ipairs(skills) do best[i] = math.huge end
		bestFree, bestDps = 1, value(best)
	end
	return best, bestFree, bestDps
end

-- Thời gian đánh riêng của skill mà PoB bỏ qua (soát ở 0.28.1): "+350%" nghĩa là mỗi lần đánh lâu gấp 4,5.
local function attack_slowdown(gemId)
	local g = gem_of(gemId)
	local set = g and g.grantedEffect and g.grantedEffect.statSets and g.grantedEffect.statSets[1]
	for _, s in ipairs(set and set.constantStats or {}) do
		if s[1] == "display_attack_time_+%" and not data.skillStatMap[s[1]] then return 1 + s[2] / 100 end
	end
	return 1
end

-- Skill đang mở (`o`: số PoB vừa tính cho nó) bấm nhanh nhất bao lâu một lần, mỗi lần mất mấy giây, và trúng mấy lần. PoB gộp thời gian hồi vào nhịp
-- đánh; `CastRate` là nhịp trước khi gộp, nên là thời gian bấm thật.
function PACE.read(o, inst, types)
	local e, slow = inst.gemData.grantedEffect, attack_slowdown(inst.gemData.gameId)
	local function hand(key)
		local sum, n = 0, 0
		for _, h in ipairs({ o.MainHand or {}, o.OffHand or {} }) do if num(h[key]) > 0 then sum, n = sum + 1 / h[key], n + 1 end end
		return n > 0 and sum / n or num(o[key]) > 0 and 1 / o[key] or 0
	end
	local swing, strike = num(o.Speed) > 0 and slow / o.Speed or 0, hand("HitSpeed") * slow
	local least, busy, hits = swing, hand("CastRate") * slow, 1
	if types[SkillType.Channel] then
		-- Giữ chuột: một lần dùng là cả lúc tụ.
		least = strike > 0 and strike or swing
		busy = least
	elseif strike > 0 and strike < swing then hits = swing / strike end
	-- Bẫy: PoB tính vụ nổ nên không thấy thời gian hồi của skill đặt bẫy.
	local level = e.levels and e.levels[inst.level or 1]
	least = math.max(least, level and num(level.cooldown) or 0)
	-- Súng nạp đạn: thời gian nạp chia đều cho mỗi viên.
	if busy <= 0 or num((o.MainHand or o).BoltCount) > 0 then busy = swing end
	local t = e.skillTypes or {}
	if num(e.castTime) <= 0 and not t[SkillType.Attack] or t[SkillType.Instant] or t[SkillType.Persistent] or t[SkillType.Triggered] then busy = 0 end
	return { least = least, busy = math.min(busy, least), hits = hits }
end

-- ===== Trạng thái chỉ có một phần thời gian =====
-- Shock, Ignite, "vừa chí mạng"... chỉ có mặt khi đòn gần nhất gây ra nó chưa quá lâu. `UPTIME.share` tính phần thời gian đó từ nhịp đánh, tỉ lệ
-- trúng, tỉ lệ gây và thời gian kéo dài. PoB chỉ biết bật hoặc tắt, nên số ghi vào kho và hiện ra là trung bình của mọi tổ hợp bật tắt, theo phần
-- thời gian của từng tổ hợp (`UPTIME.combos`). Cách ghép nhiều trạng thái: cùng một sự kiện (cùng do chí mạng, cùng do Shock) thì lồng nhau, đang
-- "vừa chí mạng trong 4 giây" thì chắc chắn cũng "trong 8 giây"; khác sự kiện thì coi như độc lập. giả định: state_mix
-- Lúc dò tìm support, cây, đồ thì chỉ bật hoặc tắt cho nhanh (`detect_conditions`). giả định: lab_condition
UPTIME = {
	-- mức app chọn: phần thời gian dưới mức này thì coi là không có, cách 1 không tới mức này thì coi là luôn có. Chỉ để bớt lần tính.
	LEAST = 0.001,
	-- {combos, output}: đang đo theo trung bình, chỉ có ở lần đo cuối của phòng thử build (`UPTIME.measure`).
	now = nil,
	-- Các ô phần dò tìm đã bật (`apply_conditions`), để lần đo cuối bỏ ra.
	mine = {},
	-- Id gem của các skill mở đường trong build đang đo.
	openers = {},
	-- Chỉ số trên gem nói mỗi đòn trúng gây Blind, Maim: phần tên của chỉ số -> trạng thái. Chỉ số là cờ thì luôn gây.
	STATS = { ["chance_to_blind_on_hit_%"] = "Blinded", ["maim_on_hit"] = "Maimed" },
	-- Skill tự gây mà PoB không có chỉ số. nguồn: codex/keywords.json (Whirlwind), codex/skills.json (Shroud, Rapid Assault). Whirlwind của Maraketh
	-- Standard thì không tính: phải đủ Glory mới cắm được cờ, chưa có số cho việc đó.
	TEXT = { WhirlwindLancePlayer = "Blinded", WhirlingSlashPlayer = "Blinded", ShroudPlayer = "Blinded", RapidAssaultPlayer = "Maimed" },
	-- nguồn: codex/keywords.json (Blind, Maim: 4 giây nếu không ghi khác)
	LASTS = 4,
}

-- Các phần của skill PoB đang tính: chính nó và support gắn được vào nó.
function UPTIME.effects(main)
	local list = {}
	for _, e in ipairs(main and main.effectList or {}) do list[#list + 1] = e.grantedEffect end
	return list
end

-- Mỗi đòn trúng của skill có các phần `effects` (skill và support của nó) gây Blind, Maim với tỉ lệ bao nhiêu (0 đến 1). Mô tả chỉ nhắc tới Blind thì
-- không tính, ví dụ Blindside: tăng sát thương lên kẻ địch bị Blind, còn chính nó thì "cannot inflict Blind".
function UPTIME.inflicts(effects)
	local out, never = { Blinded = 0, Maimed = 0 }, {}
	for _, e in ipairs(effects) do
		-- Chữ trên gem không ghi tỉ lệ: đòn nào trúng cũng gây. giả định: inflict_text
		if UPTIME.TEXT[e.id] then out[UPTIME.TEXT[e.id]] = 1 end
		local function stat(id, v)
			if id == "cannot_inflict_blind" then never.Blinded = true elseif id == "cannot_inflict_maim" then never.Maimed = true end
			-- "Blind on Hit against targets on full life": boss chỉ đầy máu ở đòn đầu.
			for find, state in pairs(UPTIME.STATS) do
				if id:find(find, 1, true) and not id:find("consume", 1, true) then out[state] = math.min(1, out[state] + v / 100) end
			end
		end
		for _, set in ipairs(e.statSets or {}) do
			for _, s in ipairs(set.constantStats or {}) do stat(s[1], num(s[2])) end
			for _, s in ipairs(set.stats or {}) do if s:find("_on_hit$") or s:find("^cannot_inflict") then stat(s, 100) end end
		end
	end
	for state in pairs(never) do out[state] = 0 end
	return out
end

-- Phần thời gian có trạng thái (0 đến 1). Cứ `every` giây một đòn, mỗi đòn gây được với tỉ lệ `chance` (0 đến 1), mỗi lần gây kéo dài `seconds`
-- giây và làm mới lần trước. Lúc bất kỳ thì trong `seconds` giây vừa qua có n đòn, hoặc n + 1 đòn; không đòn nào gây được thì không có trạng thái.
function UPTIME.share(chance, every, seconds)
	if chance <= 0 or every <= 0 or every == math.huge or seconds <= 0 then return 0 end
	chance = math.min(1, chance)
	local n = math.floor(seconds / every + 1e-9)
	local more = math.max(0, seconds / every - n)
	return 1 - (1 - chance) ^ n * (1 - more * chance)
end

-- Mọi tổ hợp bật tắt của `states` ({var, value, share, event}), nhiều khả năng nhất đứng đầu: {{weight, set = {[var] = value}}}.
-- Có trạng thái do Mana Tempest gây thêm (`within`, `without`: phần thời gian có nó lúc đánh trong bão và ngoài bão) thì hai lúc đó ghép riêng, vì
-- Shock của bão có nhiều nhất đúng lúc bão đang làm mạnh.
function UPTIME.combos(states)
	local storm, split = nil, false
	for _, c in ipairs(states) do
		if c.var == "fuel Storm" then storm = c end
		split = split or c.within ~= nil
	end
	if storm and split and storm.share >= UPTIME.LEAST then
		local list, at = {}, {}
		local on = storm.share > 1 - UPTIME.LEAST and 1 or storm.share
		for _, side in ipairs({ { key = "within", weight = on }, { key = "without", weight = 1 - on } }) do
			if side.weight > 0 then
				local part = {}
				for _, c in ipairs(states) do
					if c ~= storm then part[#part + 1] = { var = c.var, value = c.value, event = c.event, share = c[side.key] or c.share } end
				end
				if side.key == "within" then part[#part + 1] = { var = storm.var, value = storm.value, event = storm.event, share = 1 } end
				for _, x in ipairs(UPTIME.combos(part)) do
					x.weight = x.weight * side.weight
					list[#list + 1] = x
				end
			end
		end
		for i, c in ipairs(list) do at[c] = i end
		table.sort(list, function(a, b) return a.weight > b.weight or (a.weight == b.weight and at[a] < at[b]) end)
		return list
	end
	local events, order = {}, {}
	for _, c in ipairs(states) do
		if c.share >= UPTIME.LEAST then
			if not events[c.event] then events[c.event], order[#order + 1] = {}, c.event end
			table.insert(events[c.event], { var = c.var, value = c.value, share = c.share > 1 - UPTIME.LEAST and 1 or c.share })
		end
	end
	local list = { { weight = 1, set = {} } }
	for _, event in ipairs(order) do
		local levels, out = events[event], {}
		-- Lồng nhau: thứ có nhiều thời gian hơn thì bật trước. Cùng một ô có hai mức thì mức cao, hiếm hơn, đè lên.
		table.sort(levels, function(a, b)
			if a.share ~= b.share then return a.share > b.share end
			if a.var ~= b.var then return a.var < b.var end
			return a.value ~= b.value and type(a.value) == "number" and a.value < b.value
		end)
		for _, c in ipairs(list) do
			for i = 0, #levels do
				local part = (i == 0 and 1 or levels[i].share) - (i < #levels and levels[i + 1].share or 0)
				if part > 0 then
					local set = {}
					for k, v in pairs(c.set) do set[k] = v end
					for j = 1, i do set[levels[j].var] = levels[j].value end
					out[#out + 1] = { weight = c.weight * part, set = set }
				end
			end
		end
		list = out
	end
	local at = {}
	for i, c in ipairs(list) do at[c] = i end
	table.sort(list, function(a, b) return a.weight > b.weight or (a.weight == b.weight and at[a] < at[b]) end)
	return list
end

-- Trung bình có trọng số của nhiều lần tính (`list`: {{weight, out}}, nhiều khả năng nhất đứng đầu). Bảng con (tay chính, đệ, từng phần của vòng đánh)
-- cũng vậy. Chữ, cờ và thứ không phải số thì lấy của tổ hợp đứng đầu. Có tổ hợp miễn nhiễm (vô cực), có tổ hợp không: lấy số nhỏ nhất.
function UPTIME.mean(list, depth)
	local out = {}
	for k, v in pairs(list[1].out) do out[k] = v end
	local keys = {}
	for _, x in ipairs(list) do for k, v in pairs(x.out) do keys[k] = keys[k] or type(v) end end
	for k, kind in pairs(keys) do
		if kind == "number" then
			local sum, least, whole = 0, math.huge, true
			for _, x in ipairs(list) do
				local v = num(x.out[k])
				sum, least = sum + x.weight * (math.abs(v) < math.huge and v or 0), math.min(least, v)
				whole = whole and math.abs(v) < math.huge
			end
			out[k] = whole and sum or least
		elseif kind == "table" and (depth or 0) < 3 then
			local some = {}
			for _, x in ipairs(list) do if type(x.out[k]) == "table" then some[#some + 1] = { weight = x.weight, out = x.out[k] } end end
			-- Tổ hợp nào cũng cùng một bảng thì không phải số đo.
			local same, total = #some == #list, 0
			for _, x in ipairs(some) do same, total = same and x.out == some[1].out, total + x.weight end
			if not same then
				for _, x in ipairs(some) do x.weight = x.weight / total end
				out[k] = setmetatable(UPTIME.mean(some, (depth or 0) + 1), getmetatable(some[1].out))
			end
		end
	end
	return out
end

-- Số của PoB lấy trung bình theo các tổ hợp. Số của app (bầy mỗi phút, đủ Mana bao lâu, đòn lớn nhất chịu được...) tính từ đó như từ một lần tính
-- thường, riêng DPS cả vòng đánh thì lấy trung bình của từng tổ hợp.
-- Thời gian bấm skill mở đường thì không đánh skill chính (`PACE`): trừ vào DPS ở đây.
-- `hunt`: lúc chạy map, nhịp bấm khác (`UPTIME.now.roam`), và skill chính chỉ dùng được với xác hay quái sắp chết thì vẫn đánh được.
function UPTIME.blend(list, hunt)
	local now = UPTIME.now or {}
	local free = (hunt and now.roam or now).free or 1
	if now.alone and not hunt then free = 0 end
	local drain = not hunt and now.drain or 0
	if #list == 1 and free == 1 and drain == 0 then return list[1].out end
	local dry = false
	for _, x in ipairs(list) do dry = dry or x.out.Dry ~= nil end
	local rows, dps = {}, 0
	for i, x in ipairs(list) do
		local o = x.out
		-- Tổ hợp vẫn đủ Mana thì lúc ăn đòn Mana chưa cạn: số khi cạn chính là số thường.
		if dry and not o.Dry then
			local filled = {}
			for k, v in pairs(o) do filled[k] = v end
			filled.Dry = { TotalEHP = o.TotalEHP }
			for _, k in ipairs(RESULT.HITS) do filled.Dry[k .. "MaximumHitTaken"] = o[k .. "MaximumHitTaken"] end
			o = filled
		end
		rows[i], dps = { weight = x.weight, out = o }, dps + x.weight * x.dps
	end
	local out = UPTIME.mean(rows)
	out.AveragedDPS, out.Free = dps * free, free
	-- Mana mà Mana Tempest hút, trung bình mỗi giây (`FUEL.storm`): cộng vào chi phí để `MANA` đọc như mọi chi phí khác.
	-- Lúc bấm bão và bước ra thì không tiêu Mana cho skill chính.
	if drain > 0 then out.ManaPerSecondCost = MANA.cost(out) * now.calling + drain end
	-- Tổ hợp có Charge, Infusion có khi tính bằng phần skill khác, nên lấy trung bình số quái trúng, không lấy trung bình bán kính. Phần đó thêm vào
	-- vòng đánh thường nên số quái trúng không ít hơn lúc không có.
	-- Chỉ có Mana Tempest mà không đáng gọi thì để nguyên như khi tháo gem.
	local mixed = FUEL.now and not FUEL.now.stormy
	for _, x in ipairs(list) do mixed = mixed or x.fed end
	if mixed then
		local least, sum = 0, 0
		for _, x in ipairs(list) do if not x.fed then least = math.max(least, AIM.targets(x.out)) end end
		for _, x in ipairs(list) do sum = sum + x.weight * math.max(least, AIM.targets(x.out)) end
		out.PackTargets = sum
	end
	return out
end

-- Bật đúng các ô của tổ hợp `c` rồi để PoB tính lại.
function UPTIME.set(c)
	local input = build.configTab.input
	for _, list in ipairs({ UPTIME.now.combos, UPTIME.now.kills }) do for _, x in ipairs(list) do for var in pairs(x.set) do input[var] = nil end end end
	for var, v in pairs(c.set) do if not var:find("^fuel ") then input[var] = v end end
	FUEL.set(c.set)
	-- Tổ hợp có Charge, Infusion có khi tính bằng phần skill khác.
	if c.pick and FUEL.now then
		local group = build.skillsTab.socketGroupList[build.mainSocketGroup]
		group.mainActiveSkill, group.gemList[1].statSet = c.pick.skill, copyTable(c.pick.set)
	end
	build.configTab:BuildModList()
	rebuild()
end

-- Tính lại build đang mở ở mọi tổ hợp, trả số trung bình. `see(o, i, c)` chạy ở từng tổ hợp. Xong thì build ở tổ hợp nhiều khả năng nhất, và
-- `mainOutput` vẫn là số trung bình của lần đo chính. Không đo theo trung bình thì chỉ tính lại một lần.
-- `combos`: tổ hợp khác, ví dụ lúc chạy map (`UPTIME.now.kills`).
function UPTIME.output(see, combos)
	local now = UPTIME.now
	if not now then
		build.configTab:BuildModList()
		rebuild()
		return build.calcsTab.mainOutput
	end
	local list = {}
	combos = combos or now.combos
	for i = #combos, 1, -1 do
		local c = combos[i]
		if combos ~= now.combos or #combos > 1 or now.kills then UPTIME.set(c) else build.configTab:BuildModList() rebuild() end
		if see then see(build.calcsTab.mainOutput, i, c) else CYCLE.on = c.cycle end
		list[i] = { weight = c.weight, out = build.calcsTab.mainOutput, dps = out_dps(build.calcsTab.mainOutput), fed = FUEL.fed(c.set) }
	end
	return UPTIME.blend(list, combos ~= now.combos), list
end

-- Trả build về số trung bình của lần đo chính, sau khi đã thử mức khác.
function UPTIME.back()
	local now = UPTIME.now
	if not now then return UPTIME.output() end
	UPTIME.set(now.combos[1])
	build.calcsTab.mainOutput, CYCLE.on = now.output, now.cycle
end

-- Bỏ các trạng thái không làm đổi số nào của build, để bớt tổ hợp: đo khi mọi thứ khác đều bật, và khi mọi thứ khác đều tắt.
function UPTIME.matter(states, cycle)
	local input, list = build.configTab.input, {}
	local all = {}
	for _, c in ipairs(states) do if c.share >= UPTIME.LEAST then all[#all + 1] = c end end
	local function measure(on)
		for _, c in ipairs(all) do input[c.var] = nil end
		for _, c in ipairs(all) do if on(c) then input[c.var] = c.value end end
		build.configTab:BuildModList()
		rebuild()
		-- Vòng đánh nhiều phần: trạng thái có khi chỉ đổi phần PoB không đang tính.
		if CYCLE.found and #(CYCLE.found.parts or {}) > 1 then cycle(false) end
		local o = build.calcsTab.mainOutput
		local s = JUDGE.mark(o)
		s.dps, s.ehp, s.move, s.mana, s.shield, s.speed, s.ambush = math.log(out_dps(o) + 1), math.log(num(o.TotalEHP) + 1), num(o.MovementSpeedMod), num(o.Mana), num(o.EnergyShield), num(o.Speed), num(o.AmbushHit)
		return s
	end
	local function differ(a, b)
		-- mức app chọn: 1e-5 là sai số làm tròn.
		for k, v in pairs(a) do if type(v) == "number" and v ~= b[k] and not (math.abs(v - num(b[k])) < 1e-5) then return true end end
		return false
	end
	local function sure(c) return c.share > 1 - UPTIME.LEAST end
	local function yes() return true end
	local full, none = measure(yes), measure(sure)
	for _, c in ipairs(all) do
		if sure(c) or differ(full, measure(function(x) return x ~= c end)) or differ(none, measure(function(x) return x == c or sure(x) end)) then list[#list + 1] = c end
	end
	for _, c in ipairs(all) do input[c.var] = nil end
	return list
end

-- Phần thời gian có trạng thái `c` khi skill mở đường thứ i được dùng cứ `every[i]` giây một lần, và skill chính chỉ đánh trong phần `free` thời
-- gian. Nhiều skill cùng gây thì lấy bên giữ được lâu hơn.
-- Charge, Infusion thì theo số tạo và số tiêu (`FUEL.held`), `hunt`: lúc chạy map.
-- Trạng thái Mana Tempest gây thêm (`c.stormy`) thì trả thêm phần thời gian có nó lúc đánh trong bão và ngoài bão.
function UPTIME.held(c, every, free, hunt)
	if c.fuel then return FUEL.held(c, every, free, hunt) end
	local function held(s)
		if s.opener then return UPTIME.share(s.chance, every[s.opener], s.seconds) end
		if s.main then return UPTIME.share(s.chance, s.every / free, s.seconds) end
		return s.share
	end
	local most = 0
	for _, s in ipairs(c.from) do most = math.max(most, held(s)) end
	local on = c.stormy and FUEL.calls(every, free, hunt)
	if not on then return most end
	local within, without = 0, 0
	for _, s in ipairs(c.from) do
		local a, b = held(s.storm or s), held(s)
		-- Chạy map: bầy nào cũng là quái mới nên không có gì còn lại từ bầy trước.
		if s.chance and not hunt then
			local gap = s.opener and every[s.opener] or s.main and s.every / free or s.every
			a, b = FUEL.storm_held(FUEL.now.storm, every[FUEL.now.storm.opener], on.hold, s, s.storm or s, gap, s.main)
		end
		within, without = math.max(within, a), math.max(without, b)
	end
	return on[1] * within + (1 - on[1]) * without, within, without
end

-- Dòng của `c` cho `UPTIME.combos` theo nhịp bấm `every`.
function UPTIME.row(c, every, free, hunt)
	local share, within, without = UPTIME.held(c, every, free, hunt)
	return { var = c.var, value = c.value, event = c.event, share = share, within = within, without = without }
end

-- Ghi lại các phần thời gian theo nhịp đã chọn: `share` khi đánh boss, `hunt` lúc chạy map.
function UPTIME.keep(states, every, free, hunt)
	for _, c in ipairs(states) do
		local x = UPTIME.row(c, every, free, hunt)
		if hunt then c.hunt, c.roaming = x.share, x else c.share, c.within, c.without = x.share, x.within, x.without end
	end
end

-- mode "map": đang dọn quái, nên cả "vừa giết quái" cũng đúng. Đánh boss thì không có quái nào chết.
-- `only`: chỉ xét nhóm skill ở vị trí này.
-- Trả về mọi trạng thái build tạo ra được: {var, value, why, share: phần thời gian có, event: do sự kiện nào, on: mức bật tắt khi dò tìm, from: các
-- skill gây ra nó}, và các skill mở đường cho `PACE.best`.
-- Skill mở đường (`UPTIME.openers`) được dùng để giữ trạng thái: ở đây là nhịp nhanh nhất, nhịp thật do `UPTIME.plan` chọn. Skill tự chạy (aura, kích
-- hoạt, totem) theo nhịp của chính nó. Skill
-- phụ khác (di chuyển, mark...) thì chỉ tính một lần dùng mỗi khi trạng thái nó gây hết hạn, vì người chơi đang đánh bằng skill chính.
-- Hai skill cùng gây một trạng thái thì lấy bên giữ được lâu hơn. giả định: state_mix
local function detect_states(mode, only)
	local found, order, openers, swing, at = {}, {}, {}, 1, nil
	-- Build đệ, hay skill chính tự chạy: tay người chơi rảnh.
	local idle = false
	-- Phép Fire tạo Raging Spirits: {id, every, press}.
	local spark = nil
	local function add(var, value, why, share, event, on, from)
		if share <= 0 then return end
		-- Số đếm được có hai mức (làm tròn xuống và lên) nên mỗi mức một dòng.
		local key = type(value) == "number" and var .. " " .. value or var
		local f = found[key]
		if not f then
			order[#order + 1] = key
			f = { var = var, value = value, share = 0, event = event, on = false, from = {} }
			found[key] = f
		end
		from = from or { share = share }
		from.id = at
		f.from[#f.from + 1] = from
		if share > f.share then f.share, f.why = share, why end
		if on and not f.on then f.on, f.why = true, why end
	end
	local keep = build.mainSocketGroup
	for i, group in ipairs(build.skillsTab.socketGroupList) do
		local gem = group.gemList[1] and group.gemList[1].gemData
		-- Đòn đánh thường có sẵn ở mọi nhân vật, không phải thứ người chơi dùng.
		if gem and group.enabled and (not only or i == only) and not tostring(gem.gameId):find("PlayerDefault", 1, true) then
			build.mainSocketGroup, at = i, i
			rebuild()
			local o = build.calcsTab.mainOutput
			local main = build.calcsTab.mainEnv.player.mainSkill
			local types = main and main.skillTypes or {}
			local function best(key)
				return math.max(num(o[key]), o.MainHand and num(o.MainHand[key]) or 0, o.OffHand and num(o.OffHand[key]) or 0)
			end
			-- Thời gian đánh riêng mà PoB bỏ qua (`slowdown`) là của skill chính.
			local slow = i == keep and slowdown or 1
			-- Nhịp trúng khác nhịp ra đòn ở vài skill (skill giữ chuột, vùng nổ): PoB cũng tính Ailment theo nhịp trúng.
			local swings, strikes = num(o.Speed) / slow, (num(o.HitSpeed) > 0 and num(o.HitSpeed) or num(o.Speed)) / slow
			local hit = best("HitChance") / 100
			local name, given = gem.name, gem.grantedEffect.skillTypes or {}
			if i == keep then
				swing = swings > 0 and swings or 1
				idle = MINION.hands_free(o, types)
				spark = num(o.MinionCasts) > 0 and { id = o.MinionSourceId, every = 1 / o.MinionCasts, press = o.MinionPress } or nil
			end
			-- Skill vào Stealth để mở đầu bằng Ambush: nhịp dùng và thời gian bấm đã tính trong `AMBUSH.dps`.
			local enters = AMBUSH.on and i ~= keep and AMBUSH.on.skill == name and AMBUSH.every(AMBUSH.on.cooldown, swing) or nil
			if given[SkillType.GrantsStealth] and not given[SkillType.Triggered] and i ~= keep and num(o.Cooldown) > 0 then
				local every = enters or math.max(num(o.Cooldown), RECENTLY)
				add("conditionStealthBrokenRecently", true, name, UPTIME.share(1, every, RECENTLY), "stealth", every <= RECENTLY)
			end
			if strikes * hit > 0 and out_dps(o) > 0 then
				local alone = i == keep or types[SkillType.Persistent] or types[SkillType.Triggered] or types[SkillType.SummonsTotem]
				local opener, use
				if UPTIME.openers[gem.gameId] and i ~= keep and not enters then
					use = PACE.read(o, group.gemList[1], types)
					opener = #openers + 1
					openers[opener] = { id = gem.gameId, name = name, least = use.least, busy = use.busy, span = 0, alone = FUEL_ALONE[gem.grantedEffect.id], mana = num(o.ManaCost), life = num(o.LifeCost) }
					-- Phép tạo Raging Spirits bấm đều theo nhịp đã tính, và thời gian bấm nó đã nằm ở `FUEL.load`.
					if spark and spark.id == gem.gameId then
						local s = openers[opener]
						s.fixed, s.least, s.busy, s.press = spark.every, math.min(s.least, spark.every), 0, spark.press
					end
					-- Gây Engulfed cho đòn Ambush tiêu: mức app chọn: mỗi lần Ambush bấm một lần, vì đòn đó tiêu mất Engulfed.
					for _, e in ipairs(AMBUSH.on and gem.additionalGrantedEffects or {}) do
						if e.id:find("^EngulfedInDarkness") then openers[opener].fixed = math.max(use.least, AMBUSH.every(AMBUSH.on.cooldown, swing)) end
					end
				end
				-- Nhịp gây của skill này, `again`: trạng thái kéo dài bao lâu, tức bao lâu mới phải dùng lại skill phụ.
				local function pace(rate, again) return enters and 1 / enters or alone and rate or math.min(rate, 1 / again) end
				-- `chance`: mỗi đòn gây được với tỉ lệ bao nhiêu.
				local function state(var, event, chance, seconds, rate, again)
					rate = rate or strikes
					-- giả định: lab_condition
					local on = chance * rate * seconds >= 1
					if opener then
						local each = 1 - (1 - math.min(1, chance)) ^ use.hits
						if each > 0 then openers[opener].span = math.max(openers[opener].span, seconds) end
						return add(var, true, name, UPTIME.share(each, use.least, seconds), event, on, { opener = opener, chance = each, seconds = seconds })
					end
					local every = 1 / pace(rate, again or seconds)
					local share = UPTIME.share(chance, every, seconds)
					add(var, true, name, share, event, on, { main = i == keep or nil, share = share, chance = chance, every = every, seconds = seconds })
				end
				-- Blind, Maim: PoB có ô bật nhưng không tính tỉ lệ gây.
				for name, chance in pairs(UPTIME.inflicts(UPTIME.effects(main))) do
					if chance > 0 then state("conditionEnemy" .. name, name, hit * chance, UPTIME.LASTS) end
				end
				state("conditionHitRecently", "hit", hit, RECENTLY)
				if types[SkillType.Melee] then state("conditionHitMeleeRecently", "hit", hit, RECENTLY) end
				if types[SkillType.Spell] then state("conditionHitSpellRecently", "hit", hit, RECENTLY) end
				if types[SkillType.Attack] and types[SkillType.Projectile] then state("conditionHitProjectileRecently", "hit", hit, RECENTLY) end
				if types[SkillType.Attack] and swings > 0 then state("conditionAttackedRecently", "attack", 1, RECENTLY, swings) end
				local crit = best("CritChance") / 100
				state("conditionCritRecently", "crit", hit * crit, RECENTLY)
				state("conditionCritInPast8Sec", "crit", hit * crit, 8)
				for ailment, var in pairs({ Poison = "Poisoned", Bleed = "Bleeding", Ignite = "Ignited", Shock = "Shocked", Chill = "Chilled" }) do
					-- Đòn chí mạng có tỉ lệ gây riêng: lấy trung bình theo tỉ lệ chí mạng, như Path of Building.
					local chance = hit * math.max(best(ailment .. "Chance"), best(ailment .. "ChanceOnHit") * (1 - crit) + best(ailment .. "ChanceOnCrit") * crit) / 100
					local seconds = best(ailment .. "Duration")
					if seconds <= 0 then seconds = RECENTLY end
					state("conditionEnemy" .. var, ailment, chance, seconds)
					if ailment ~= "Poison" and ailment ~= "Bleed" then state("condition" .. var .. "EnemyRecently", ailment, chance, RECENTLY, nil, seconds) end
					if ailment == "Poison" then
						-- Đếm được: giữ số trung bình. Các dòng theo số Poison chỉ nhận số nguyên, nên số lẻ là một phần thời gian ở mức cao hơn.
						local count = chance * pace(strikes, seconds) * RECENTLY
						local whole = math.floor(count + 1e-9)
						if whole > 0 then add("multiplierPoisonAppliedRecently", whole, name, 1, "Poison count", true) end
						add("multiplierPoisonAppliedRecently", whole + 1, name, count - whole, "Poison count", false)
					end
				end
				if best("LifeLeechRateTotal") > 0 then add("conditionLeechingLife", true, name, 1, "leech", true) end
				if mode == "map" then add("conditionKilledRecently", true, name, 1, "kill", true) end
			end
		end
	end
	build.mainSocketGroup = keep
	rebuild()
	local list = {}
	table.sort(order)
	for _, key in ipairs(order) do list[#list + 1] = found[key] end
	if idle then for _, s in ipairs(openers) do s.busy = 0 end end
	return list, openers
end

-- Như `detect_states`, đọc thêm một lần khi đang có Mana Tempest: bão thêm sát thương Lightning nên skill chính, skill mở đường có thể gây Shock (hay
-- trạng thái khác) mà bình thường chúng không gây. Nguồn nào gây khác đi trong bão thì ghi mức đó ở `storm`, và trạng thái ghi `stormy`.
-- Support cấm gây (Elemental Focus...) thì PoB cho 0 ở cả hai lần.
function UPTIME.detect(only)
	local storm = FUEL.once("Storm")
	local was = storm and storm.enabled
	if was then
		storm.enabled = false
		rebuild()
	end
	local list, openers = detect_states(nil, only)
	if not storm or not FUEL.storm_helps(select(2, FUEL.main_id()), build.calcsTab.mainOutput) then
		if was then
			storm.enabled = true
			rebuild()
		end
		return list, openers
	end
	storm.enabled = true
	rebuild()
	local more, pressed = detect_states(nil, only)
	storm.enabled = was
	rebuild()
	UPTIME.storms(list, more)
	-- Trạng thái chỉ skill mở đường gây được trong bão cũng là lý do để bấm nó.
	for i, x in ipairs(pressed) do if openers[i] and openers[i].id == x.id then openers[i].span = math.max(openers[i].span, x.span) end end
	return list, openers
end

-- Ghép trạng thái đọc lúc có bão (`more`) vào danh sách đọc lúc không có (`list`).
function UPTIME.storms(list, more)
	local function none(s)
		local out = {}
		for k, v in pairs(s) do out[k] = v end
		out.share, out.chance = 0, s.chance and 0
		return out
	end
	local function find(rows, of) for _, x in ipairs(rows) do if of(x) then return x end end end
	local function pair(c, off, on)
		for _, k in ipairs({ "share", "chance", "seconds" }) do
			-- mức app chọn: 1e-6 là sai số làm tròn.
			if math.abs(num(off[k]) - num(on[k])) > 1e-6 then off.storm, c.stormy = on, true end
		end
	end
	for _, m in ipairs(more) do
		local c = find(list, function(x) return x.var == m.var and x.value == m.value end)
		if not c then
			c = { var = m.var, value = m.value, why = m.why, share = 0, event = m.event, on = false, from = {} }
			list[#list + 1] = c
		end
		c.share, c.seen = math.max(c.share, m.share), true
		for _, on in ipairs(m.from) do
			local off = find(c.from, function(x) return x.id == on.id end)
			if not off then
				off = none(on)
				c.from[#c.from + 1] = off
			end
			pair(c, off, on)
		end
		for _, off in ipairs(c.from) do
			if not find(m.from, function(x) return x.id == off.id end) then pair(c, off, none(off)) end
		end
	end
	for _, c in ipairs(list) do
		if not c.seen then for _, off in ipairs(c.from) do pair(c, off, none(off)) end end
		c.seen = nil
	end
end

-- Chọn nhịp dùng các skill mở đường (`PACE.best`). `value(set)`: DPS khi bật đúng các ô của tổ hợp đó. Trả về {free, uses: {{name, every, busy}}, idle:
-- tên các skill không đáng bấm} và ghi `share` của từng trạng thái theo nhịp đã chọn.
-- `hunt`: chọn nhịp cho lúc chạy map, ghi vào `hunt` của từng trạng thái thay vì `share`. `every`: nhịp của từng skill trong `openers`; `without`: DPS
-- tốt nhất khi không tính Charge, Infusion nào.
function UPTIME.plan(states, openers, value, hunt)
	local used, at = {}, {}
	for i, s in ipairs(openers) do
		s.never = s.alone and not hunt or nil
		-- Mana Tempest lúc chạy map: chỉ bấm khi đang đứng đánh, nên thời gian bấm ăn vào phần đánh chứ không vào phần chạy.
		if hunt and FUEL.now and FUEL.now.storm and FUEL.now.storm.opener == i then s = FUEL.storm_roam(s) end
		if s.fixed or s.source then used[#used + 1], at[i] = s, #used + 1 end
		for _, c in ipairs(states) do
			for _, x in ipairs(c.from) do if x.opener == i and not at[i] then used[#used + 1], at[i] = s, #used + 1 end end
		end
	end
	local function spread(every)
		local all = {}
		for i in ipairs(openers) do all[i] = at[i] and every[at[i]] or math.huge end
		return all, PACE.free(used, every)
	end
	local seen = {}
	local function total(every)
		local all, left = spread(every)
		local now, sum = {}, 0
		for i, c in ipairs(states) do now[i] = UPTIME.row(c, all, left, hunt) end
		for _, x in ipairs(UPTIME.combos(now)) do
			local key = {}
			for var, v in pairs(x.set) do key[#key + 1] = var .. "=" .. tostring(v) end
			table.sort(key)
			key = table.concat(key, " ")
			seen[key] = seen[key] or value(x.set)
			sum = sum + x.weight * seen[key]
		end
		return sum
	end
	local every, free, dps = PACE.best(used, total)
	local without
	if FUEL.now and not hunt then
		FUEL.now.off = true
		without = select(3, PACE.best(used, total))
		FUEL.now.off = nil
	end
	local all = spread(every)
	UPTIME.keep(states, all, free, hunt)
	return { openers = openers, free = free, every = all, dps = dps, without = without }
end

-- Lúc dò tìm chỉ có một lần đo cho cả boss lẫn bầy: lối chơi dọn quái mới coi như vừa giết quái, để build đánh boss không chọn node chỉ mạnh sau khi
-- giết quái. giả định: lab_condition
function UPTIME.mode(req)
	return req.mode or (tonumber(req.clear) or 0) > 0 and "map" or "boss"
end

-- Bật hoặc tắt, cho phần dò tìm và cho câu "build có tự gây được trạng thái này không" của Cố vấn: đủ trung bình một lần trong thời gian nó kéo
-- dài thì coi như luôn có. giả định: lab_condition
local function detect_conditions(mode, only)
	local list, at = setmetatable({}, { __jsontype = "array" }), {}
	for _, c in ipairs((detect_states(mode, only))) do
		if c.on then
			local one = { var = c.var, value = c.value, why = c.why }
			if not at[c.var] then
				list[#list + 1], at[c.var] = one, #list + 1
			elseif c.value > list[at[c.var]].value then
				list[at[c.var]] = one
			end
		end
	end
	return list
end

function TRUST.makes()
	local out = {}
	for _, c in ipairs(detect_conditions()) do out[c.var] = true end
	return out
end

-- Bật các điều kiện đã nhận ra. Điều kiện người chơi tự đặt trong PoB được giữ nguyên.
local function apply_conditions(list)
	local input = build.configTab.input
	for _, c in ipairs(list) do
		c.set = input[c.var] == nil
		if c.set then input[c.var], UPTIME.mine[#UPTIME.mine + 1] = c.value, c.var end
	end
	build.configTab:BuildModList()
	rebuild()
end

-- Đo lần cuối: bỏ các ô phần dò tìm đã bật, nhận lại trạng thái từ build trắng, rồi lấy trung bình mọi tổ hợp. `cycle(first)` đo lại vòng đánh ở
-- từng tổ hợp. Xong thì `mainOutput` là số trung bình, để mọi thứ đọc sau đó dùng chung một số. `states`: dùng lại trạng thái đã nhận ra.
-- DPS là lúc đánh boss nên "vừa giết quái" tắt; số bầy mỗi phút là lúc chạy map nên đo thêm với ô đó bật.
function UPTIME.measure(cycle, again)
	local input = build.configTab.input
	for _, var in ipairs(UPTIME.mine) do input[var] = nil end
	UPTIME.mine, UPTIME.now, FUEL.now, PACE.load = {}, nil, nil, 1
	-- Trạng thái skill chính tự gây (Shock, chí mạng...) đọc ở đòn thường.
	if not again then FUEL.quiet(true) end
	build.configTab:BuildModList()
	rebuild()
	local states, plan, roam, kills
	if again then states, plan, roam, kills, FUEL.now = again.states, again.plan, again.roam, again.kills, again.fuel
	else
		states = {}
		-- Điều kiện đã đặt sẵn trong build thì giữ nguyên.
		local all, openers = UPTIME.detect()
		for _, c in ipairs(all) do if input[c.var] == nil then states[#states + 1] = c end end
		plan = { free = 1, openers = {}, every = {} }
		PACE.load = FUEL.load(build.calcsTab.mainOutput)
		local fuel = FUEL.detect(openers)
		if fuel then
			UPTIME.now = { combos = UPTIME.combos({}) }
			local extra, kept = FUEL.states(cycle), {}
			-- Trạng thái nào cũng phải thử cả lúc có và lúc không có Charge, Infusion.
			for _, set in ipairs({ {}, FUEL.top() }) do
				FUEL.set(set)
				for _, c in ipairs(UPTIME.matter(states, cycle)) do kept[c] = true end
			end
			FUEL.set({})
			local list = {}
			for _, c in ipairs(states) do if kept[c] then list[#list + 1] = c end end
			for _, c in ipairs(extra) do list[#list + 1] = c end
			states = list
		else states = UPTIME.matter(states, cycle) end
		if #openers > 0 or fuel then
			UPTIME.now = { combos = UPTIME.combos(states) }
			UPTIME.set(UPTIME.now.combos[1])
			cycle(true)
			local function value(set)
				local c = { set = set }
				UPTIME.now.combos[#UPTIME.now.combos + 1] = c
				UPTIME.set(c)
				cycle(false)
				return RESULT.dps(build.calcsTab.mainOutput)
			end
			FUEL.purse(states)
			plan = UPTIME.plan(states, openers, value)
			-- Lúc chạy map thì quái chết và để lại xác: thứ cần giết quái cũng dùng được, nên nhịp bấm chọn lại.
			local differs = #FUEL.states_of(states) > 0
			for _, x in ipairs(openers) do differs = differs or x.alone ~= nil end
			if differs then roam = UPTIME.plan(states, openers, value, true) end
			UPTIME.set({ set = {} })
		end
	end
	local alone = FUEL_ALONE[(FUEL.main_id())]
	UPTIME.now = { combos = UPTIME.combos(states), states = states, free = plan.free, plan = plan, roam = roam, alone = alone, drain = FUEL.drain(plan), calling = FUEL.calling(plan) }
	UPTIME.set(UPTIME.now.combos[1])
	cycle(true)
	-- Đo mọi tổ hợp của `combos`, trả số trung bình và vòng đánh trung bình.
	local function average(combos)
		local found = {}
		local group = build.skillsTab.socketGroupList[build.mainSocketGroup]
		local o, list = UPTIME.output(function(_, i, c)
			cycle(false)
			c.cycle, found[i] = CYCLE.on, CYCLE.found
			if FUEL.now then c.pick = { skill = group.mainActiveSkill, set = copyTable(group.gemList[1].statSet or {}) } end
		end, combos)
		local function mean(of, how)
			local rows = {}
			for i, c in ipairs(combos) do if of(i, c) then rows[#rows + 1] = { weight = c.weight, out = of(i, c) } end end
			return #rows == #list and how(rows) or of(1, combos[1])
		end
		return o, mean(function(_, c) return c.cycle end, UPTIME.mean), mean(function(i) return found[i] end, FUEL.now and FUEL.cycle or UPTIME.mean)
	end
	-- Lúc chạy map: cùng các tổ hợp đó, thêm "vừa giết quái". Build không có gì cần ô này thì số như cũ, khỏi đo lại.
	local packs
	if kills == nil then
		kills = false
		if input.conditionKilledRecently == nil then
			local function read()
				rebuild()
				cycle(false)
				local o = build.calcsTab.mainOutput
				return { out_dps(o), num(o.MovementSpeedMod), num(o.Speed), num(o.AmbushHit), AIM.targets(o) }
			end
			for _, on in ipairs({ UPTIME.now.combos[1], UPTIME.widest(states) }) do
				UPTIME.set(on)
				local without = read()
				input.conditionKilledRecently = true
				build.configTab:BuildModList()
				-- mức app chọn: 1e-6 là sai số làm tròn.
				for i, v in ipairs(read()) do kills = kills or math.abs(v - without[i]) > 1e-6 * math.max(1, math.abs(v)) end
				input.conditionKilledRecently = nil
			end
		end
	end
	-- `UPTIME.now.kills`, `hunt`, `hunted` và số bầy theo nhịp bấm đang chọn cho lúc chạy map.
	local function hunting()
		-- Tắt hết ô của lần trước, vì `UPTIME.set` chỉ tắt ô có trong các tổ hợp đang ghi ở `UPTIME.now`.
		UPTIME.set({ set = {} })
		local map = states
		if roam then
			map = {}
			for i, c in ipairs(states) do map[i] = c.roaming end
		end
		UPTIME.now.kills = UPTIME.combos(map)
		if kills then for _, c in ipairs(UPTIME.now.kills) do c.set.conditionKilledRecently = true end end
		local o, on = average(UPTIME.now.kills)
		CYCLE.on = on
		packs, UPTIME.now.hunt = RESULT.packs(o), on
		o.Packs, UPTIME.now.hunted = packs, o
	end
	if kills or roam or alone then hunting() end
	-- Nhịp cho lúc chạy map chọn theo DPS, mà bầy chết nhanh thì số bầy do tốc độ đánh quyết định: gọi Mana Tempest mà không dọn nhanh hơn thì thôi.
	if FUEL.roams(roam) and not again then
		local with = packs
		FUEL.now.storm.idle = true
		local other = UPTIME.plan(states, plan.openers, function(set)
			local c = { set = set }
			UPTIME.now.combos[#UPTIME.now.combos + 1] = c
			UPTIME.set(c)
			cycle(false)
			return RESULT.dps(build.calcsTab.mainOutput)
		end, true)
		UPTIME.set({ set = {} })
		UPTIME.now.combos = UPTIME.combos(states)
		local was = roam
		roam, UPTIME.now.roam = other, other
		hunting()
		if packs < with then
			FUEL.now.storm.idle = nil
			roam, UPTIME.now.roam = was, was
			UPTIME.keep(states, was.every, was.free, true)
			hunting()
		end
	end
	UPTIME.now.killed = kills
	local o, on, found = average(UPTIME.now.combos)
	CYCLE.on, CYCLE.found, o.Packs = on, found, packs
	build.calcsTab.mainOutput, UPTIME.now.output, UPTIME.now.cycle = o, o, CYCLE.on
	return { states = states, plan = plan, roam = roam, kills = kills, fuel = FUEL.now }
end

-- Tổ hợp bật mọi trạng thái cùng lúc.
function UPTIME.widest(states)
	local set = {}
	for _, c in ipairs(states) do if c.share >= UPTIME.LEAST then set[c.var] = c.value end end
	return { set = set }
end

-- {xml, mode} -> điều kiện nhận ra, vì kỹ năng nào, và chỉ số trước/sau khi bật.
function runeglass_conditions(json)
	local req = dkjson.decode(json)
	loadBuildFromXML(req.xml, "runeglass")
	loadedXml = nil
	local before = stats()
	local list = detect_conditions(req.mode)
	apply_conditions(list)
	return dkjson.encode({ conditions = list, before = before, after = stats() })
end

-- ===== Đo mức hợp nhau: tác động của từng thứ khi đi riêng và khi đi cùng =====

local function new_gem(gem, level)
	return { gemId = gem.id, nameSpec = gem.name, level = level, quality = 0, enabled = true, enableGlobal1 = true, enableGlobal2 = true, count = 1 }
end

-- {xml} hoặc {…PobRequest}, thêm {seconds, support_pool[], level, top, spirit, conditions, mode} ->
-- {base, main, singles[], pairs[], evals, seconds}.
-- Điểm là log(DPS): gain 0,1 nghĩa là khoảng +10,5%. synergy = gain(cả hai) - gain(a) - gain(b).
function runeglass_synergy(json)
	local req = dkjson.decode(json)
	local started = os.clock()
	local deadline = started + math.min(300, math.max(1, tonumber(req.seconds) or 30))
	local top = math.min(40, math.max(2, tonumber(req.top) or 12))
	if not req.xml then req.gem_level = req.gem_level or math.min(20, math.max(1, math.floor(req.level / 5))) end
	loadBuildFromXML(req.xml or to_xml(req), "runeglass")
	local conditions = req.conditions and detect_conditions(req.mode) or nil
	if conditions then apply_conditions(conditions) end
	local spec, groups = build.spec, build.skillsTab.socketGroupList
	local group = groups[build.mainSocketGroup or 1]
	local main = build.calcsTab.mainEnv.player.mainSkill
	assert(group and main, "build không có skill chính")
	local mainGem
	local used = {}
	for _, g in ipairs(group.gemList) do
		if g.gemData then
			local e = g.gemData.grantedEffect
			if not (e and e.support) then mainGem = mainGem or g.gemData end
		end
	end
	for _, gr in ipairs(groups) do
		for _, g in ipairs(gr.gemList) do if g.gemData then used[g.gemData.gameId or ""] = true end end
	end
	local minionMain = mainGem and mainGem.tags and mainGem.tags.minion
	local evals = 0
	local calcFunc, base = build.calcsTab:GetMiscCalculator()
	local function score(o) return math.log(out_dps(o) + 1) end
	local baseScore = score(base)
	local baseEhp = num(base.TotalEHP)

	-- Ứng viên: support thêm vào nhóm chính, kỹ năng bền thêm thành nhóm mới, notable kèm đường đi tới nó.
	local cands = {}
	for _, id in ipairs(req.support_pool or {}) do
		local v = data.gemsByGameId[id]
		local gem = v and (v[1] or select(2, next(v)))
		local e = gem and gem.grantedEffect
		if e and e.support and FAMILY.fits(gem, group.gemList) and (minionMain or not (gem.tags and gem.tags.minion))
			and can_support(e, main) then
			local inst = new_gem(gem, 1)
			build.skillsTab:ProcessSocketGroup({ gemList = { inst }, enabled = true })
			cands[#cands + 1] = { kind = "support", id = id, name = gem.name, inst = inst }
		end
	end
	local gemLevel = math.min(20, math.max(1, math.floor((tonumber(req.level) or build.characterLevel or 75) / 5)))
	for _, key in ipairs(sorted_keys(data.gems)) do
		local gem = data.gems[key]
		local e = gem.grantedEffect
		local cost = e and not e.support and not e.hidden and e.skillTypes and e.skillTypes[SkillType.Persistent] and spirit_cost(e, gemLevel)
		if cost and not e.skillTypes[SkillType.Minion] and not used[gem.gameId or ""] and not gem.name:find("DNT") then
			local inst = new_gem(gem, gemLevel)
			local g = { enabled = true, gemList = { inst }, label = "", mainActiveSkill = 1, mainActiveSkillCalcs = 1, slotEnabled = true }
			build.skillsTab:ProcessSocketGroup(g)
			cands[#cands + 1] = { kind = "aura", id = gem.gameId, name = gem.name, spirit = cost, group = g }
		end
	end
	for _, node in ipairs(frontier(spec, 8)) do
		if node.type == "Notable" then
			cands[#cands + 1] = { kind = "passive", id = tostring(node.id), name = node.dn, points = #node.path, nodes = node.path }
		end
	end
	table.sort(cands, function(a, b) return a.kind .. a.id < b.kind .. b.id end)

	local lastOut
	local function eval(list)
		evals = evals + 1
		local add, any = {}, false
		for _, c in ipairs(list) do
			if c.inst then group.gemList[#group.gemList + 1] = c.inst end
			if c.group then groups[#groups + 1] = c.group end
			for _, n in ipairs(c.nodes or {}) do add[n], any = true, true end
		end
		local ok, o = pcall(calcFunc, any and { addNodes = add } or nil, false, nil, false)
		for i = #list, 1, -1 do
			if list[i].inst then table.remove(group.gemList) end
			if list[i].group then table.remove(groups) end
		end
		if not ok then return nil end
		lastOut = o
		return score(o) - baseScore
	end

	local singles = {}
	for _, c in ipairs(cands) do
		if os.clock() >= deadline then break end
		local g = eval({ c })
		if g then
			c.gain = g
			c.ehp = baseEhp > 0 and num(lastOut.TotalEHP) / baseEhp - 1 or 0
			singles[#singles + 1] = c
		end
	end
	-- Ghép cặp giữa các ứng viên tốt nhất của mỗi loại, để aura và passive không bị support lấn hết.
	local byKind, pool = { support = {}, aura = {}, passive = {} }, {}
	for _, c in ipairs(singles) do
		local l = byKind[c.kind]
		l[#l + 1] = c
	end
	for _, kind in ipairs({ "support", "aura", "passive" }) do
		table.sort(byKind[kind], function(a, b) return a.gain == b.gain and a.id < b.id or a.gain > b.gain end)
		for i = 1, math.min(top, #byKind[kind]) do pool[#pool + 1] = byKind[kind][i] end
	end
	local combos, total = {}, 0
	for i = 1, #pool do
		for j = i + 1, #pool do
			local a, b = pool[i], pool[j]
			if not (a.inst and b.inst and FAMILY.clash(a.inst.gemData, b.inst.gemData)) then
				total = total + 1
				if os.clock() < deadline then
					local g = eval({ a, b })
					if g then combos[#combos + 1] = { a = a.id, b = b.id, gain = g, synergy = g - a.gain - b.gain } end
				end
			end
		end
	end
	table.sort(combos, function(x, y) return x.synergy > y.synergy end)
	local out = {}
	for _, c in ipairs(singles) do
		out[#out + 1] = { kind = c.kind, id = c.id, name = c.name, gain = c.gain, ehp = c.ehp, spirit = c.spirit, points = c.points }
	end
	table.sort(out, function(a, b) return a.gain == b.gain and a.id < b.id or a.gain > b.gain end)
	return dkjson.encode({
		main = mainGem and mainGem.gameId, base = stats(base), conditions = conditions, singles = out, pairs = combos,
		pairs_total = total, evals = evals, seconds = os.clock() - started,
	})
end

-- ===== Impale: PoB chưa tính, nên chỉ lấy số liệu gốc của từng hit để crates/buildmind tính cả vòng =====

local function impale_stats(gem)
	local out = setmetatable({}, { __jsontype = "array" })
	local effect = gem.gemData and gem.gemData.grantedEffect
	local set = effect and effect.statSets and effect.statSets[1]
	if not set then return out end
	for _, s in ipairs(set.constantStats or {}) do
		if s[1]:find("impale", 1, true) then out[#out + 1] = { n = s[1], v = num(s[2]) } end
	end
	for _, s in ipairs(set.stats or {}) do
		if type(s) == "string" and s:find("impale", 1, true) then out[#out + 1] = { n = s, v = 1 } end
	end
	return out
end

-- Trung bình hai tay khi cầm hai vũ khí.
local function hit_of(o)
	local function hands(key)
		local a, b = o.MainHand and num(o.MainHand[key]) or 0, o.OffHand and num(o.OffHand[key]) or 0
		if a > 0 and b > 0 then return (a + b) / 2 end
		return a > 0 and a or b > 0 and b or num(o[key])
	end
	local all = 0
	for _, t in ipairs({ "Physical", "Fire", "Cold", "Lightning", "Chaos" }) do all = all + hands(t .. "StoredCombinedAvg") end
	return {
		physical = hands("PhysicalStoredCombinedAvg"), total = all, speed = num(o.Speed),
		hits = math.max(1, num(o.ProjectileCount)), chance = hands("HitChance") / 100,
	}
end

-- {xml, ablate} -> từng kỹ năng tấn công ở từng bộ vũ khí: hit gốc, chỉ số Impale của gem, dòng Impale trên cây và đồ.
-- Có ablate thì thêm số liệu khi bỏ từng support và từng notable.
function runeglass_impale(json)
	local req = dkjson.decode(json)
	loadBuildFromXML(req.xml, "runeglass")
	loadedXml = nil
	local itemSet, spec = build.itemsTab.activeItemSet, build.spec
	local keepSet, keepGroup = itemSet.weaponSet, build.mainSocketGroup
	local lines = setmetatable({}, { __jsontype = "array" })
	local nodes = {}
	for id, node in pairs(spec.allocNodes) do
		if node.type == "Notable" or node.type == "Keystone" then nodes[#nodes + 1] = node end
		for _, s in ipairs(node.sd or {}) do
			if s:find("Impale", 1, true) then lines[#lines + 1] = { node = id, set = node.allocMode or 0, text = s } end
		end
	end
	table.sort(nodes, function(a, b) return a.id < b.id end)
	for _, slot in ipairs(build.itemsTab.orderedSlots) do
		local item = build.itemsTab.items[slot.selItemId]
		if item and not slot.inactive then
			for _, list in ipairs({ item.implicitModLines or {}, item.explicitModLines or {} }) do
				for _, l in ipairs(list) do
					if l.line:find("Impale", 1, true) then lines[#lines + 1] = { slot = slot.slotName, set = slot.weaponSet or 0, text = l.line } end
				end
			end
		end
	end
	local skills = setmetatable({}, { __jsontype = "array" })
	for set = 1, 2 do
		itemSet.weaponSet = set
		for i, group in ipairs(build.skillsTab.socketGroupList) do
			build.mainSocketGroup = i
			rebuild()
			local main = build.calcsTab.mainEnv and build.calcsTab.mainEnv.player.mainSkill
			local gem = group.gemList[1] and group.gemList[1].gemData
			if group.enabled and gem and main and main.skillTypes[SkillType.Attack] and not gem.grantedEffect.support then
				local calcFunc, base = build.calcsTab:GetMiscCalculator()
				local hit = hit_of(base)
				if hit.total > 0 and hit.speed > 0 then
					local entry = { group = i, set = set, id = gem.gameId, name = gem.name, hit = hit, gems = {}, without = setmetatable({}, { __jsontype = "array" }) }
					for g, inst in ipairs(group.gemList) do
						if inst.gemData and inst.enabled then
							entry.gems[#entry.gems + 1] = { id = inst.gemData.gameId, name = inst.gemData.name, stats = impale_stats(inst) }
							if req.ablate and g > 1 then
								inst.enabled = false
								local ok, o = pcall(calcFunc, nil, false, nil, true)
								inst.enabled = true
								if ok then entry.without[#entry.without + 1] = { gem = inst.gemData.gameId, name = inst.gemData.name, hit = hit_of(o) } end
							end
						end
					end
					for _, node in ipairs(req.ablate and nodes or {}) do
						if (node.allocMode or 0) == 0 or node.allocMode == set then
							local ok, o = pcall(calcFunc, { removeNodes = { [node] = true } }, false, nil, true)
							if ok then entry.without[#entry.without + 1] = { node = node.id, name = node.dn, hit = hit_of(o) } end
						end
					end
					skills[#skills + 1] = entry
				end
			end
		end
	end
	itemSet.weaponSet, build.mainSocketGroup = keepSet, keepGroup
	return dkjson.encode({ skills = skills, lines = lines })
end

-- ===== Kiến thức trang bị: loại đồ, affix kèm item level và nơi ra được, unique =====

-- PoB có hiểu trọn dòng chỉ số không (không hiểu thì tính DPS bằng 0, khác với vô dụng).
local function understood(line)
	local ok, mods, extra = pcall(modLib.parseMod, itemLib.applyRange(line, 0.5, 1))
	return ok and mods ~= nil and #mods > 0 and not extra
end

function runeglass_items()
	local bases, affixes, uniques = {}, {}, {}
	for _, key in ipairs(sorted_keys(data.itemBases)) do
		local b = data.itemBases[key]
		if not b.hidden then
			local tags = {}
			for t, on in pairs(b.tags or {}) do if on then tags[#tags + 1] = t end end
			table.sort(tags)
			bases[#bases + 1] = {
				name = b.name or key, type = b.type, sub = b.subType, tags = tags, implicit = b.implicit,
				level = b.req and b.req.level or 1, str = b.req and b.req.str, dex = b.req and b.req.dex, int = b.req and b.req.int,
			}
		end
	end
	for _, pool in ipairs({ "Item", "Jewel", "Flask", "Charm" }) do
		for _, id in ipairs(sorted_keys(data.itemMods[pool])) do
			local m = data.itemMods[pool][id]
			if m.type == "Prefix" or m.type == "Suffix" then
				local lines, unknown = {}, {}
				for i, l in ipairs(m) do
					lines[i] = l
					if not understood((l:gsub("\n", " "))) then
						for part in l:gmatch("[^\n]+") do
							if not understood(part) then unknown[#unknown + 1] = part end
						end
					end
				end
				local where = {}
				for i, t in ipairs(m.weightKey or {}) do where[i] = { t, m.weightVal[i] } end
				affixes[#affixes + 1] = {
					id = id, pool = pool, kind = m.type, name = m.affix, lines = lines, level = m.level, group = m.group,
					tags = m.modTags and #m.modTags > 0 and m.modTags or nil, where = where, unknown = #unknown > 0 and unknown or nil,
				}
			end
		end
	end
	for _, typ in ipairs(sorted_keys(data.uniques)) do
		for _, raw in ipairs(type(data.uniques[typ]) == "table" and data.uniques[typ] or {}) do
			-- Để PoB đọc: bản cũ của unique, dòng ghép và phần đánh dấu đều do nó xử lý.
			local ok, item = pcall(function() return new("Item"):Item("Rarity: UNIQUE\n" .. raw) end)
			if ok and item and item.base then
				local lines, unknown = {}, {}
				for _, list in ipairs({ item.implicitModLines or {}, item.explicitModLines or {} }) do
					for _, l in ipairs(list) do
						if item:CheckModLineVariant(l) then
							lines[#lines + 1] = l.line
							if l.extra or not l.modList or #l.modList == 0 then unknown[#unknown + 1] = l.line end
						end
					end
				end
				uniques[#uniques + 1] = {
					name = item.title or item.name, base = item.baseName, type = typ, level = item.requirements and item.requirements.level,
					lines = lines, unknown = #unknown > 0 and unknown or nil,
				}
			end
		end
	end
	return dkjson.encode({ bases = bases, affixes = affixes, uniques = uniques })
end

-- ===== Từ điển game: mọi class, skill, support, passive, món đồ và dòng chỉ số =====
-- Chỉ chép nguyên văn từ dữ liệu của PoB; ý nghĩa từng dòng do crates/buildgen/src/codex.rs đọc. Ghi ra file bằng
-- example `codex`, nên người và Claude tra được mà không cần mở PoB.
-- `MAX_LEVEL`: level cao nhất PoB có số, gem 20 cộng dòng +level. nguồn: PoB src/Data/Skills/*.lua
local CODEX = { SKILL_LEVEL = 20, MAX_LEVEL = 40 }

function CODEX.list(t)
	return setmetatable(t or {}, { __jsontype = "array" })
end

-- Từ đứng cuối mà câu chưa hết.
CODEX.OPEN = set_of({ "a", "an", "the", "to", "of", "for", "by", "with", "and", "or", "in", "on", "from", "that", "your", "their", "its", "deal", "per", "if", "when", "while", "as", "than", "at", "least", "every", "each", "more", "less", "increased", "reduced", "maximum", "additional", "other", "equal", "also" })

-- Tách theo xuống dòng, trừ khi dòng sau chỉ là phần viết tiếp của câu trước. PoB cắt câu dài thành nhiều dòng,
-- có chỗ bằng dấu xuống dòng, có chỗ thành nhiều phần tử của danh sách.
function CODEX.parts(list)
	local parts = {}
	for part in table.concat(list, "\n"):gmatch("[^\n]+") do
		-- "nSkills": lỗi gõ "\n" trong dữ liệu của PoB.
		part = part:gsub("^%s+", ""):gsub("^n(%u)", "%1")
		local last = parts[#parts] or ":"
		local open = CODEX.OPEN[last:match("(%a+)%s*$") or ""] or last:find(", you$") or last:find(" to gain$") or last:find(" Added Physical$")
		if not last:find(":$") and (open or part:find("^%l")) then parts[#parts] = last .. " " .. part else parts[#parts + 1] = part end
	end
	return parts
end

-- Chỉ số không có dòng chữ trong game mà chỉ nói về hoạt ảnh, nhắm mục tiêu, hiển thị: không phải cơ chế, không ghi vào từ điển.
CODEX.LOOKS = {
	"animation", "art_variation", "visual", "^display_", "^quality_display", "^quality_hide", "^hide_", "targeting", "contact_p", "facing", "aiming", "turn_duration", "queue_time",
	"acceleration", "locked_duration", "head_", "screenshake", "pvp", "console_", "_variation", "^triggerable", "^can_be_used_instantly", "cancel", "ballistic", "offset", "^is_",
	"^base_is_", "effect_index", "effects_type", "statset_index", "^base_skill_summons", "_show_", "pushiness", "duplicant_art", "action_distance", "height", "defer_damage", "firing_",
	"grace_period", "weapon_type", "wieldable", "^skill_triggered_by", "^secondary_skill_triggered", "^skill_desired", "^skill_specific", "^usable_with", "^check_for", "spread", "placement",
	"contact", "face_target", "angle", "pathing", "sound", "_track_", "^triggered_by", "^skill_triggered",
}

function CODEX.looks(stat)
	for _, p in ipairs(CODEX.LOOKS) do if stat:find(p) then return true end end
	return false
end

-- Một dòng đọc được: bỏ dấu ngoặc của từ khoá; một chỉ số là một câu, xuống dòng chỉ để vừa khung.
local function plain_line(l)
	return (l:gsub("%[([^%]|]*)|?([^%]]*)%]", function(a, b) return b ~= "" and b or a end):gsub("%s*\n%s*", " "))
end

-- Dòng chữ của một gem, kèm dòng PoB không tính (không có quy đổi chỉ số), và chỉ số ẩn: không có dòng chữ, PoB cũng không tính.
-- `counted`: chỉ số app đã tự tính (`counts` trong cycles.lua), không coi là còn thiếu. `all`: giữ cả dòng trùng chữ của các phần khác nhau.
function CODEX.gem_lines(e, level, counted, all)
	local lines, unknown, seen = CODEX.list(), CODEX.list(), {}
	local hidden = {}
	for _, set in ipairs(e.statSets or {}) do
		local stats, lv = {}, set.levels and (set.levels[level] or set.levels[1]) or {}
		for _, s in ipairs(set.constantStats or {}) do stats[s[1]] = (stats[s[1]] or 0) + s[2] end
		for i, s in ipairs(set.stats or {}) do stats[s] = (stats[s] or 0) + (lv[i] or 1) end
		local measured = {}
		for s in pairs(stats) do
			measured[s] = (counted and counted[s] or set.statMap and set.statMap[s] or e.statMap and e.statMap[s] or data.skillStatMap[s]) and true or false
		end
		local ok, text, from = pcall(data.describeStats, stats, set.statDescriptionScope)
		local told = {}
		for _, stat in pairs(ok and from or {}) do told[stat] = true end
		for s in pairs(stats) do if not measured[s] and not told[s] and not CODEX.looks(s) then hidden[s] = true end end
		for _, l in ipairs(ok and text or {}) do
			local line = plain_line(l)
			if all or not seen[line] then
				seen[line] = true
				lines[#lines + 1] = line
				if not measured[from[l]] then unknown[#unknown + 1] = line end
			end
		end
	end
	return lines, #unknown > 0 and unknown or nil, next(hidden) and CODEX.list(sorted_keys(hidden)) or nil
end

function CODEX.text_lines(list)
	local lines, unknown = CODEX.list(), CODEX.list()
	for _, part in ipairs(CODEX.parts(list or {})) do
		lines[#lines + 1] = part
		if not understood(part) then unknown[#unknown + 1] = part end
	end
	return lines, #unknown > 0 and unknown or nil
end

-- % sát thương vũ khí của một skill ở một level, và số riêng của từng phần. Cách đọc như PoB (`grantedEffectLevel` trong CalcActiveSkill.lua):
-- số ở phần đè số ở skill, phần không có số thì dùng số của skill. PoB bỏ trống đúng level nào là 100% (CalcOffence.lua coi thiếu là 1).
function CODEX.attack_damage(e, level)
	local function at(levels)
		local own = levels and levels[level] and levels[level].baseMultiplier
		if own then return own end
		for _, l in pairs(levels and levels[level] and levels or {}) do if l.baseMultiplier then return 1 end end
	end
	local base, parts = at(e.levels), CODEX.list()
	for i, set in ipairs(e.statSets or {}) do
		local own = at(set.levels)
		if own and i == 1 then base = own end
		if own then parts[#parts + 1] = { name = set.label, damage = own } end
	end
	base = base or parts[1] and parts[1].damage
	return base, #parts > 0 and parts or nil
end

-- Tỉ lệ chí mạng gốc của skill: số ở phần đầu đè số ở skill, như trên. Cả hai không có thì lấy phần đầu tiên có số.
function CODEX.crit(e, level)
	local crit = e.levels and e.levels[level] and e.levels[level].critChance
	for i, set in ipairs(e.statSets or {}) do
		local own = set.levels and set.levels[level] and set.levels[level].critChance
		if own and (i == 1 or not crit) then crit = own end
	end
	return crit
end

function CODEX.types(set)
	local types = CODEX.list()
	for t, on in pairs(set or {}) do if on then types[#types + 1] = SkillTypeName[t] or tostring(t) end end
	table.sort(types)
	return types
end

-- Mọi level của một gem: dòng chữ, chi phí, % sát thương. codex.rs gộp lại, chỉ giữ thứ đổi theo level.
function CODEX.by_level(e)
	local out = CODEX.list()
	for level = 1, CODEX.MAX_LEVEL do
		local lv = e.levels and e.levels[level]
		if not lv then break end
		local damage, parts = CODEX.attack_damage(e, level)
		out[level] = { lines = (CODEX.gem_lines(e, level, nil, true)), cost = lv.cost, cooldown = lv.cooldown, crit = CODEX.crit(e, level), attack_damage = damage, attack_parts = parts }
	end
	return #out > 1 and out or nil
end

function CODEX.gems()
	local skills, supports, by_level = CODEX.list(), CODEX.list(), CODEX.list()
	local list, granted = {}, {}
	for _, key in ipairs(sorted_keys(data.gems)) do
		local gem = data.gems[key]
		if gem.grantedEffect then
			granted[gem.grantedEffect.id] = true
			for _, x in ipairs(gem.additionalGrantedEffects or {}) do granted[x.id] = true end
			list[#list + 1] = gem
		end
	end
	-- Skill chỉ có khi mặc món đồ thì không có gem.
	for _, id in ipairs(sorted_keys(data.skills)) do
		local e = data.skills[id]
		if e.fromItem and not e.support and not granted[id] then list[#list + 1] = { gameId = id, name = e.name, grantedEffect = e, from_item = true } end
	end
	for _, gem in ipairs(list) do
		local e = gem.grantedEffect
		if (gem.name or "") ~= "" and not gem.name:find("DNT") then
			local lines, unknown, hidden = CODEX.gem_lines(e, e.support and 1 or CODEX.SKILL_LEVEL)
			local r = {
				id = gem.gameId, name = gem.name, text = e.description, tags = gem.tagString ~= "" and gem.tagString or nil,
				lines = lines, unmeasured = unknown, str = gem.reqStr ~= 0 and gem.reqStr or nil, dex = gem.reqDex ~= 0 and gem.reqDex or nil,
				int = gem.reqInt ~= 0 and gem.reqInt or nil, from_item = gem.from_item, internal = e.hidden and true or nil,
			}
			if e.support then
				r.lineage, r.require, r.exclude, r.adds, r.spirit = e.isLineage or nil, type_names(e.requireSkillTypes), type_names(e.excludeSkillTypes), type_names(e.addSkillTypes), spirit_cost(e, 1)
				r.ignore_minion_types = e.ignoreMinionTypes and true or nil
				-- Hai support có chung một mã trong `family` thì không gắn chung một skill (`addBestSupport` trong CalcSetup.lua). `category` là chữ game hiện.
				r.family, r.category = e.gemFamily, gem.gemFamily
				supports[#supports + 1] = r
			else
				r.kind, r.types, r.weapons, r.cast = gem.gemType, CODEX.types(e.skillTypes), e.weaponTypes and sorted_keys(e.weaponTypes) or nil, e.castTime
				r.spirit, r.tier = spirit_cost(e, CODEX.SKILL_LEVEL), gem.Tier
				local lv = e.levels and e.levels[CODEX.SKILL_LEVEL] or {}
				r.cost, r.cooldown, r.crit = lv.cost, lv.cooldown, CODEX.crit(e, CODEX.SKILL_LEVEL)
				r.attack_damage, r.attack_parts = CODEX.attack_damage(e, CODEX.SKILL_LEVEL)
				r.minion_types, r.unsupportable = e.minionSkillTypes and CODEX.types(e.minionSkillTypes) or nil, e.cannotBeSupported and true or nil
				by_level[#by_level + 1] = { id = gem.gameId, name = gem.name, levels = CODEX.by_level(e) }
				r.hidden = hidden
				-- Skill đi kèm gem (vụ nổ, bóng, bẫy) không có gem riêng nên ghi cùng chỗ.
				for _, x in ipairs(gem.additionalGrantedEffects or {}) do
					if not x.support then
						local l, u, h = CODEX.gem_lines(x, CODEX.SKILL_LEVEL)
						r.also = r.also or CODEX.list()
						local damage, parts = CODEX.attack_damage(x, CODEX.SKILL_LEVEL)
						r.also[#r.also + 1] = {
							name = x.name, text = x.description, lines = l, unmeasured = u, hidden = h, types = CODEX.types(x.skillTypes), attack_damage = damage, attack_parts = parts,
							unsupportable = x.cannotBeSupported and true or nil,
						}
						by_level[#by_level + 1] = { id = gem.gameId, name = gem.name, also = x.name, levels = CODEX.by_level(x) }
						if damage then r.attack_damage_from = r.attack_damage_from or "also" end
					end
				end
				-- Attack không có số của chính nó: số nằm ở skill đi kèm (`also`), hoặc PoB không ghi số nào (`none`).
				r.attack_damage_from = r.kind == "Attack" and not r.attack_damage and (r.attack_damage_from or "none") or nil
				skills[#skills + 1] = r
			end
		end
	end
	return skills, supports, by_level
end

function CODEX.tree()
	local tree = build.spec.tree
	local classes, passives = CODEX.list(), CODEX.list()
	for _, id in ipairs(sorted_keys(tree.classes)) do
		local c = tree.classes[id]
		local asc = CODEX.list()
		for _, a in ipairs(c.ascendancies or c.classes or {}) do asc[#asc + 1] = a.name end
		classes[#classes + 1] = { name = c.name, str = c.base_str, dex = c.base_dex, int = c.base_int, ascendancies = asc }
	end
	local function add(node, id, class)
		local lines, unknown = CODEX.text_lines(node.sd)
		if #lines == 0 and node.type ~= "Socket" then return end
		-- Node nhiều lựa chọn: PoB xếp tên từng lựa chọn xen giữa các dòng của nó.
		local options = CODEX.list()
		for _, o in ipairs(node.isMultipleChoiceVariant and node.options or {}) do options[#options + 1] = o.name end
		passives[#passives + 1] = {
			id = id, name = node.dn, kind = node.type, ascendancy = node.ascendancyName, class = class, lines = lines, unmeasured = unknown,
			anoint = node.recipe and #node.recipe > 0 and node.recipe or nil, choice = node.isMultipleChoiceOption or nil, options = #options > 0 and options or nil,
		}
	end
	for _, id in ipairs(sorted_keys(tree.nodes)) do
		local node = tree.nodes[id]
		if type(id) == "number" and node.type ~= "ClassStart" and node.type ~= "AscendClassStart" then
			add(node, id)
			for _, class in ipairs(node.isSwitchable and sorted_keys(node.options) or {}) do
				local o = node.options[class]
				if o.sd then add(o, id, class) end
			end
		end
	end
	return classes, passives
end

-- Dòng của một mod trong kho mod, tìm ở mọi kho.
function CODEX.mod(id)
	for _, pool in ipairs({ "Item", "Jewel", "Exclusive", "Corruption", "Desecrated" }) do
		local m = data.itemMods[pool][id]
		if m then return m end
	end
end

CODEX.TIMELESS = { kalguur = "Heroic Tragedy", abyss = "Undying Hate" }

-- Dòng của Unique mà bản PoB đang hiện không có: thuộc biến thể, base hoặc phiên bản khác. Mỗi dòng ghi nó thuộc cái nào.
function CODEX.other_lines(item)
	local out = CODEX.list()
	local function names(set, list)
		if not set then return nil end
		local r = CODEX.list()
		for _, i in ipairs(sorted_keys(set)) do r[#r + 1] = (list or {})[i] or tostring(i) end
		return #r > 0 and r or nil
	end
	for _, list in ipairs({ item.implicitModLines or {}, item.explicitModLines or {} }) do
		for _, l in ipairs(list) do
			if l.line ~= "" and not item:CheckModLineVariant(l) then
				local last = out[#out]
				-- PoB cắt câu dài, nửa sau bắt đầu bằng dấu cách.
				if last and l.line:sub(1, 1) == " " then
					last.line = last.line .. l.line
				else
					out[#out + 1] = {
						line = l.line, variants = names(l.variantList, item.variantList), versions = names(l.versionList, item.versionList),
						bases = names(l.baseVariantList, item.baseList),
					}
				end
			end
		end
	end
	return #out > 0 and out or nil
end

function runeglass_codex()
	newBuild()
	local out = {}
	out.skills, out.supports, out.skill_levels = CODEX.gems()
	out.classes, out.passives = CODEX.tree()

	out.bases = CODEX.list()
	for _, key in ipairs(sorted_keys(data.itemBases)) do
		local b = data.itemBases[key]
		local lines, unknown = CODEX.text_lines(b.implicit and { b.implicit } or {})
		local req = b.req or {}
		-- `hidden`: base chỉ có trên Unique hoặc không rơi thường. Trùng tên nhau nhiều nên phải kèm `id`.
		out.bases[#out.bases + 1] = {
			name = b.name or key, type = b.type, sub = b.subType, lines = lines, unmeasured = unknown, level = req.level or 1, str = req.str, dex = req.dex, int = req.int,
			weapon = b.weapon, armour = b.armour, flask = b.flask, charm = b.charm, spirit = b.spirit, sockets = b.socketLimit, quality = b.quality,
			hidden = b.hidden and true or nil, id = b.hidden and key or nil,
		}
	end

	out.affixes = CODEX.list()
	for _, pool in ipairs({ "Item", "Jewel", "Flask", "Charm", "Corruption", "Desecrated", "Bloodmarked", "Prospero's Coin" }) do
		for _, id in ipairs(sorted_keys(data.itemMods[pool])) do
			local m = data.itemMods[pool][id]
			local lines, unknown = CODEX.text_lines(m)
			local on, off = CODEX.list(), CODEX.list()
			for i, t in ipairs(m.weightKey or {}) do
				if num(m.weightVal[i]) > 0 then on[#on + 1] = t elseif t ~= "default" then off[#off + 1] = t end
			end
			if #lines > 0 then
				out.affixes[#out.affixes + 1] = {
					id = id, pool = pool, kind = m.type, name = m.affix ~= "" and m.affix or nil, lines = lines, unmeasured = unknown, level = m.level, group = m.group,
					on = on, except = #off > 0 and off or nil, tags = m.modTags and #m.modTags > 0 and m.modTags or nil,
				}
			end
		end
	end

	out.uniques = CODEX.list()
	for _, typ in ipairs(sorted_keys(data.uniques)) do
		for _, raw in ipairs(type(data.uniques[typ]) == "table" and data.uniques[typ] or {}) do
			local ok, item = pcall(function() return new("Item"):Item("Rarity: UNIQUE\n" .. raw) end)
			if ok and item and item.base then
				local text = {}
				for _, list in ipairs({ item.implicitModLines or {}, item.explicitModLines or {} }) do
					for _, l in ipairs(list) do
						if item:CheckModLineVariant(l) then text[#text + 1] = l.line end
					end
				end
				local lines, unknown = CODEX.text_lines(text)
				out.uniques[#out.uniques + 1] = {
					name = item.title or item.name, base = item.baseName, type = item.base.type, level = item.requirements and item.requirements.level,
					lines = lines, unmeasured = unknown, variants = #(item.variantList or {}) > 1 and item.variantList or nil, other = CODEX.other_lines(item),
				}
			end
		end
	end

	out.runes = CODEX.list()
	for _, name in ipairs(sorted_keys(data.itemMods.Runes)) do
		for _, slot in ipairs(sorted_keys(data.itemMods.Runes[name])) do
			local m = data.itemMods.Runes[name][slot]
			-- Dòng Bonded chỉ có hiệu lực khi nhân vật dùng được Bonded (ví dụ Shaman), nên để thành mục riêng.
			for _, from in ipairs({ m, m.bonded }) do
				local lines, unknown = CODEX.text_lines(from)
				out.runes[#out.runes + 1] = { name = name, on = slot, type = m.type, level = m.levelReq, limit = m.limit, lines = lines, unmeasured = unknown, bonded = from == m.bonded or nil }
			end
		end
	end

	-- Base nào runeforge thành base nào. `id` trỏ tới base ẩn trong `bases`.
	out.runeforge = CODEX.list()
	for _, from in ipairs(sorted_keys(data.runeforgingCrafts)) do
		for _, to in ipairs(data.runeforgingCrafts[from]) do
			out.runeforge[#out.runeforge + 1] = { from = from, name = to.name, id = to.baseTypeId }
		end
	end

	-- Passive mà Timeless Jewel của PoE2 đặt vào cây (kho của PoB còn cả jewel PoE1). Số trên jewel quyết định passive nào.
	out.timeless = CODEX.list()
	local legion = build.spec.tree.legion
	for _, list in ipairs({ legion.nodes, legion.additions }) do
		for _, k in ipairs(sorted_keys(list)) do
			local node = list[k]
			local jewel = CODEX.TIMELESS[tostring(node.id):match("^%a+")]
			if jewel then
				local lines, unknown = CODEX.text_lines(node.sd)
				out.timeless[#out.timeless + 1] = { id = node.id, jewel = jewel, name = node.dn, lines = lines, unmeasured = unknown }
			end
		end
	end

	out.essences, out.emotions = CODEX.list(), CODEX.list()
	for _, id in ipairs(sorted_keys(data.essences)) do
		local e = data.essences[id]
		for _, on in ipairs(sorted_keys(e.mods)) do
			local m = CODEX.mod(e.mods[on])
			local lines, unknown = CODEX.text_lines(m)
			out.essences[#out.essences + 1] = { name = e.name, tier = e.tierLevel, on = on, mod = e.mods[on], kind = m and m.type, lines = lines, unmeasured = unknown }
		end
	end
	for _, id in ipairs(sorted_keys(data.emotions)) do
		local e = data.emotions[id]
		for _, on in ipairs(sorted_keys(e.mods)) do
			for _, kind in ipairs(sorted_keys(e.mods[on])) do
				local m = CODEX.mod(e.mods[on][kind])
				local lines, unknown = CODEX.text_lines(m)
				out.emotions[#out.emotions + 1] = { name = e.name, tier = e.tierLevel, on = on, kind = kind, mod = e.mods[on][kind], lines = lines, unmeasured = unknown }
			end
		end
	end

	out.bonuses = CODEX.list()
	for from, list in pairs({ affinity = data.affinities, charm = data.charmEmpowerments }) do
		for _, name in ipairs(sorted_keys(list)) do
			local lines, unknown = CODEX.text_lines(list[name])
			out.bonuses[#out.bonuses + 1] = { from = from, name = name, tag = list[name].tag, lines = lines, unmeasured = unknown }
		end
	end
	table.sort(out.bonuses, function(a, b) return a.from < b.from or (a.from == b.from and a.name < b.name) end)

	out.minions = CODEX.list()
	for from, list in pairs({ minion = data.minions, spectre = data.spectres }) do
		for _, id in ipairs(sorted_keys(list)) do
			local m = list[id]
			out.minions[#out.minions + 1] = {
				from = from, id = id, name = m.name, life = m.life, damage = m.damage, armour = m.armour, evasion = m.evasion, energy_shield = m.energyShield,
				fire = m.fireResist, cold = m.coldResist, lightning = m.lightningResist, chaos = m.chaosResist, attack_time = m.attackTime, range = m.attackRange,
				spirit = m.spectreReservation, tags = m.monsterTags, skills = m.skillList,
			}
		end
	end
	table.sort(out.minions, function(a, b) return a.from < b.from or (a.from == b.from and a.id < b.id) end)
	-- Skill của đệ thường (không gồm spectre), `skills` ở trên trỏ tới `id`. Bỏ dòng "Deals …" vì sát thương của đệ
	-- nhân theo level của đệ, đọc riêng dòng này sẽ ra số sai.
	out.minion_skills = CODEX.list()
	local used = {}
	for _, m in pairs(data.minions) do for _, id in ipairs(m.skillList or {}) do used[id] = true end end
	for _, id in ipairs(sorted_keys(used)) do
		local e = data.skills[id]
		if e then
			local lines, unknown, hidden = CODEX.gem_lines(e, CODEX.SKILL_LEVEL)
			local kept = CODEX.list()
			for _, l in ipairs(lines) do if not l:find("^Deals ") then kept[#kept + 1] = l end end
			out.minion_skills[#out.minion_skills + 1] = { id = id, name = e.name, text = e.description, lines = kept, unmeasured = unknown, hidden = hidden }
		end
	end

	-- Chữ game hiện khi trỏ vào một từ khoá. `see`: các từ khoá khác được nhắc tới.
	out.keywords = CODEX.list()
	for _, id in ipairs(sorted_keys(data.keywordPopups)) do
		local k = data.keywordPopups[id]
		if (k.description or "") ~= "" and not (k.name .. k.description):find("DNT") then
			local see, seen = CODEX.list(), {}
			for to in k.description:gmatch("%[([^%]|]+)") do
				if to ~= id and not seen[to] and data.keywordPopups[to] then see[#see + 1], seen[to] = to, true end
			end
			local text = k.description:gsub("%[([^%]|]*)|?([^%]]*)%]", function(a, b) return b ~= "" and b or a end):gsub("%s*[\r\n]+%s*", "\n")
			out.keywords[#out.keywords + 1] = { id = id, name = k.name, text = text, see = #see > 0 and see or nil }
		end
	end
	return dkjson.encode(out)
end

-- ===== Phòng thử build: tự dựng một build hoàn chỉnh từ skill chính =====

local ATTRIBUTES = { "Str", "Dex", "Int" }

-- Thiếu bao nhiêu thuộc tính để dùng gem và đồ (0 = đủ).
local function attribute_shortage(o)
	local list, total = {}, 0
	for i, a in ipairs(ATTRIBUTES) do
		list[i] = math.max(0, FUEL.requires(o, a) - num(o[a]))
		total = total + list[i]
	end
	return list, total
end

-- Chọn Str/Dex/Int cho các node thuộc tính đã cộng: bù chỗ thiếu trước, còn lại theo thuộc tính cần nhiều nhất.
-- Cố vấn bật cờ này: node thuộc tính của người chơi giữ nguyên, đổi chúng tốn tiền mà không cần.
local keepAttributes = false
local function assign_attributes()
	if keepAttributes then return end
	local spec = build.spec
	local nodes = {}
	for id, node in pairs(spec.allocNodes) do
		if node.isAttribute then nodes[#nodes + 1] = id end
	end
	if #nodes == 0 then return end
	table.sort(nodes)
	-- Đưa hết về một loại rồi mới đo, để biết phần nền không tính các node này.
	local function apply()
		spec:BuildAllDependsAndPaths()
		rebuild()
	end
	for _, id in ipairs(nodes) do spec:SwitchAttributeNode(id, 1) end
	apply()
	local o = build.calcsTab.mainOutput
	local need, most = {}, 1
	for i, a in ipairs(ATTRIBUTES) do
		need[i] = FUEL.requires(o, a) - num(o[a]) + (i == 1 and #nodes * 5 or 0)
		if FUEL.requires(o, a) > FUEL.requires(o, ATTRIBUTES[most]) then most = i end
	end
	for _, id in ipairs(nodes) do
		local pick = most
		for i = 1, 3 do
			if need[i] > 0 and (need[pick] <= 0 or need[i] > need[pick]) then pick = i end
		end
		need[pick] = need[pick] - 5
		spec:SwitchAttributeNode(id, pick)
	end
	apply()
end

-- Thử từng loại vũ khí skill dùng được trên cùng cây passive; giữ loại cho DPS cao nhất.
local function best_weapon(req, fixed)
	local types = weapon_types(req.gems[1])
	if fixed or #types < 2 then return end
	local slot = build.itemsTab.slots["Weapon 1"]
	local calcFunc = build.calcsTab:GetMiscCalculator()
	local best, bestV
	for _, typ in ipairs(types) do
		local base = weapon_base(typ, req.level, "attack")
		local text = base and rare_text(base, WEAPON_AFFIXES.attack, req.level)
		local item = text and new("Item"):Item(text)
		if item and item.base then
			local ok, o = pcall(calcFunc, { repSlotName = "Weapon 1", repItem = item })
			local _, short = attribute_shortage(ok and o or {})
			-- Vũ khí đòi thuộc tính mà class khó có thì kém hấp dẫn hơn.
			local v = ok and out_dps(o) > 0 and math.log(out_dps(o)) - short / 200
			if v and (not bestV or v > bestV) then best, bestV = { typ = typ, item = item }, v end
		end
	end
	if best then
		build.itemsTab:AddItem(best.item, true)
		slot:SetSelItemId(best.item.id)
		build.itemsTab:PopulateSlots()
		rebuild()
		req.weapon = best.typ
	end
end

-- ===== Trang bị: chọn base và affix cho từng ô =====

local GEAR_SLOTS = { "Weapon 1", "Weapon 2", "Helmet", "Body Armour", "Gloves", "Boots", "Amulet", "Ring 1", "Ring 2", "Belt" }
local MAX_PER_KIND = 3
-- PoB không đo được sự cơ động, nhưng giày nào cũng cần tốc độ chạy.
local MUST_HAVE = { Boots = "MovementVelocity" }

local function split_lines(list)
	local out = {}
	for _, l in ipairs(list) do
		for part in l:gmatch("[^\n]+") do out[#out + 1] = mid_roll(part) end
	end
	return out
end

-- Mọi nhóm affix ra được trên base, mỗi nhóm lấy bậc cao nhất ở item level tầm trung.
local function affix_pool(base, level)
	local found = {}
	-- Jewel, Flask và Charm có bảng affix riêng.
	for id, m in pairs(data.itemMods[base.type] or data.itemMods.Item) do
		if (m.type == "Prefix" or m.type == "Suffix") and m.level <= level * GEAR.now.level then
			local cur = found[m.group]
			if not cur or m.level > cur.level or (m.level == cur.level and id < cur.id) then
				for i, tag in ipairs(m.weightKey or {}) do
					if base.tags[tag] or tag == "default" then
						if m.weightVal[i] > 0 then found[m.group] = { id = id, group = m.group, level = m.level, kind = m.type, lines = split_lines(m) } end
						break
					end
				end
			end
		end
	end
	local list = {}
	for _, g in ipairs(sorted_keys(found)) do list[#list + 1] = found[g] end
	return list
end

local function new_piece(key, affixes)
	local b = data.itemBases[key]
	local p = { base = b.name or key, key = key, implicit = split_lines({ b.implicit }), affixes = affixes or {}, mods = {} }
	for _, a in ipairs(p.affixes) do
		p.mods[#p.mods + 1] = table.concat(a.lines, "\n")
	end
	return p
end

-- ===== Anoint (game gọi là Instil): liquid emotion gắn một notable lên dây chuyền =====
-- Công thức lấy từ `recipe` của notable. Notable đã cộng trên cây thì gắn thêm không có tác dụng.
-- giả định: instil_gain
local INSTIL = { MIN_GAIN = 0.01, MOST = 4 }

function INSTIL.locked(item)
	return item.corrupted or item.mirrored or item.sanctified
end

function INSTIL.names(item)
	local out = {}
	for _, l in ipairs(item and item.enchantModLines or {}) do
		local name = l.line:match("^Allocates (.+)")
		if name then out[#out + 1] = name end
	end
	return out
end

-- Vài unique cho gắn hơn một notable.
function INSTIL.room(item)
	return item.canHaveFourEnchants and 4 or item.canHaveThreeEnchants and 3 or item.canHaveTwoEnchants and 2 or 1
end

-- Bản sao của món đồ, các notable đang gắn đổi thành `names`.
function INSTIL.with(item, names)
	local copy = new("Item"):Item(item:BuildRaw())
	for i = #copy.enchantModLines, 1, -1 do
		if copy.enchantModLines[i].line:find("^Allocates ") then table.remove(copy.enchantModLines, i) end
	end
	for _, name in ipairs(names) do table.insert(copy.enchantModLines, { enchant = true, line = "Allocates " .. name }) end
	copy:BuildAndParseRaw()
	return copy
end

-- Dây chuyền mới của người chơi: tính như đã gắn lại notable của dây đang đeo, nếu không thì dây mới luôn bị thiệt.
-- Trả về món để đo và các notable đã gắn lại.
function INSTIL.carry(item)
	if not playing or item.base.type ~= "Amulet" or INSTIL.locked(item) or #INSTIL.names(item) > 0 then return item end
	local worn = INSTIL.names(build.itemsTab.items[build.itemsTab.slots["Amulet"].selItemId])
	local names = {}
	for i = 1, math.min(#worn, INSTIL.room(item)) do names[i] = worn[i] end
	if #names == 0 then return item end
	return INSTIL.with(item, names), names
end

local function piece_item(p, level)
	local item = new("Item"):Item(piece_text(p, level))
	return item and item.base and INSTIL.carry(item) or nil
end

-- Điểm của build khi thay một món vào ô.
local function piece_scorer(slot, w, level)
	local calcFunc = build.calcsTab:GetMiscCalculator()
	return function(p)
		local item = piece_item(p, level)
		if not item then return -math.huge end
		local ok, o = pcall(calcFunc, { repSlotName = slot, repItem = item })
		local v = ok and JUDGE.value(o, w) or -math.huge
		-- PoB trả inf hoặc nan (ví dụ EHP chia cho 0) thì con số không so được.
		return v == v and v < math.huge and v or -math.huge
	end
end

-- Thêm dần affix có ích nhất cho cả build, tôn trọng giới hạn prefix/suffix.
local function fit_affixes(slot, key, w, level, deadline)
	-- Jewel rare có tối đa 2 prefix và 2 suffix.
	local jewel = data.itemBases[key].type == "Jewel"
	local maxAll, maxKind = jewel and math.min(4, GEAR.now.affixes) or GEAR.now.affixes, jewel and 2 or MAX_PER_KIND
	local score = piece_scorer(slot, w, level)
	local pool = affix_pool(data.itemBases[key], level)
	local chosen, used = {}, { Prefix = 0, Suffix = 0 }
	local function with(a)
		local l = { unpack(chosen) }
		l[#l + 1] = a
		return new_piece(key, l)
	end
	local function take(a)
		chosen[#chosen + 1] = a
		used[a.kind] = used[a.kind] + 1
		a.used = true
	end
	for _, a in ipairs(pool) do if a.group == MUST_HAVE[slot] then take(a) end end
	local current = score(new_piece(key, chosen))
	for _, a in ipairs(pool) do
		a.gain = a.used and 0 or (os.clock() < deadline and score(with(a)) - current or 0)
	end
	local first = true
	while #chosen < maxAll and os.clock() < deadline do
		table.sort(pool, function(x, y) return x.gain > y.gain or (x.gain == y.gain and x.group < y.group) end)
		local best, tried = nil, 0
		for _, a in ipairs(pool) do
			if tried == 10 then break end
			if not a.used and used[a.kind] < maxKind then
				tried = tried + 1
				if not first then a.gain = score(with(a)) - current end
				if a.gain > 0.0005 and (not best or a.gain > best.gain) then best = a end
			end
		end
		first = false
		if not best then break end
		take(best)
		current = current + best.gain
	end
	return new_piece(key, chosen), score(new_piece(key, chosen))
end

local function wear(slot, piece, level)
	local control = build.itemsTab.slots[slot]
	if not piece then
		control:SetSelItemId(0)
	else
		local item = piece_item(piece, level)
		build.itemsTab:AddItem(item, true)
		control:SetSelItemId(item.id)
	end
	build.itemsTab:PopulateSlots()
	rebuild()
end

-- Base nên thử cho một ô. Giáp theo hệ phòng thủ của build; trang sức thử mọi base vì mỗi base một dòng riêng.
local function slot_bases(slot, req)
	local typ = slot:gsub(" %d$", "")
	local out = {}
	if slot == "Weapon 1" then return weapon_bases(req.weapon, req.level, weapon_kind(req.gems[1])) end
	if slot:match("^Jewel ") then
		-- Diamond không rơi thường, Time-Lost phụ thuộc node quanh ổ: không đề nghị.
		for _, key in ipairs(sorted_keys(data.itemBases)) do
			local tags = data.itemBases[key].tags
			if data.itemBases[key].type == "Jewel" and not tags.not_for_sale and (tags.strjewel or tags.dexjewel or tags.intjewel) then out[#out + 1] = key end
		end
		return out
	end
	local best = {}
	for _, key in ipairs(sorted_keys(data.itemBases)) do
		local b = data.itemBases[key]
		local need = b.req and b.req.level or 0
		if ordinary(key, b) and need <= req.level then
			if slot == "Weapon 2" then
				local own = b.type == req.weapon and b.weapon
				if req.offhand and item_kind(b) ~= req.offhand then own = nil
				elseif own or b.type == "Focus" or item_kind(b) == "Shield" or b.type == "Buckler" or b.type == "Quiver" then
					local group = b.type .. "/" .. tostring(b.subType)
					local power = own and weapon_power(b) * 1000 + need or need
					if not best[group] or power > best[group].power then best[group] = { key = key, power = power } end
				end
			elseif b.type == typ then
				if typ == "Ring" or typ == "Amulet" or typ == "Belt" then out[#out + 1] = key
				elseif b.subType == req.defence and (not best[1] or need > best[1].power) then best[1] = { key = key, power = need } end
			end
		end
	end
	for _, group in ipairs(sorted_keys(best)) do out[#out + 1] = best[group].key end
	if slot == "Weapon 2" then
		local valid = {}
		for _, key in ipairs(out) do
			local item = piece_item(new_piece(key), req.level)
			if item and build.itemsTab:IsItemValidForSlot(item, slot) then valid[#valid + 1] = key end
		end
		return valid
	end
	return out
end

-- Món tốt nhất cho một ô khi các ô khác giữ nguyên; nil nếu không món nào hơn ô hiện tại.
local function best_piece(slot, req, w, deadline)
	local bases = slot_bases(slot, req)
	if #bases == 0 then return nil end
	-- Jewel trắng không có gì để so, nên phải dựng thử từng loại.
	if slot ~= "Weapon 2" and not slot:match("^Jewel ") and #bases > 1 then
		local score = piece_scorer(slot, w, req.level)
		local top, topV
		for _, key in ipairs(bases) do
			local v = score(new_piece(key))
			if not topV or v > topV then top, topV = key, v end
		end
		bases = { top }
	end
	local best, bestV
	for _, key in ipairs(bases) do
		local p, v = fit_affixes(slot, key, w, req.level, deadline)
		if os.clock() >= deadline then break end
		if not bestV or v > bestV then best, bestV = p, v end
	end
	return best, bestV
end

-- Chọn lại đồ từng ô, vũ khí trước. `gear` giữ món đang mặc theo ô.
local function optimize_gear(w, req, gear, deadline)
	for _, slot in ipairs(GEAR_SLOTS) do
		if os.clock() >= deadline then break end
		local p, v = best_piece(slot, req, w, deadline)
		if p and #p.mods > 0 and (not gear[slot] or v > objective(build.calcsTab.mainOutput, w)) then
			gear[slot] = p
			wear(slot, p, req.level)
		end
	end
end

-- Spell dùng gậy hai tay, hoặc wand kèm món tay trái: dựng cả hai rồi giữ bộ mạnh hơn.
local function choose_hands(w, req, gear, deadline)
	if weapon_kind(req.gems[1]) ~= "spell" or #weapon_types(req.gems[1]) > 0 then return end
	local types = req.keep_weapon and { req.weapon } or { "Staff", "Wand" }
	local bestV, bestHands, bestWeapon
	for _, typ in ipairs(types) do
		req.weapon = typ
		wear("Weapon 2", nil)
		local hands = {}
		for _, slot in ipairs({ "Weapon 1", "Weapon 2" }) do
			hands[slot] = best_piece(slot, req, w, deadline)
			if hands[slot] then wear(slot, hands[slot], req.level) end
		end
		local v = objective(build.calcsTab.mainOutput, w)
		if hands["Weapon 1"] and (not bestV or v > bestV) then bestV, bestHands, bestWeapon = v, hands, typ end
	end
	req.weapon = bestWeapon or "Staff"
	for _, slot in ipairs({ "Weapon 2", "Weapon 1" }) do
		gear[slot] = bestHands and bestHands[slot]
		wear(slot, nil)
	end
	for _, slot in ipairs({ "Weapon 1", "Weapon 2" }) do
		if gear[slot] then wear(slot, gear[slot], req.level) end
	end
end

-- Đồ của build xong, theo thứ tự ô; dòng trên món xếp theo mức mất đi khi thiếu nó.
local function gear_list(w, req, gear, order)
	local out = {}
	for _, slot in ipairs(order or GEAR_SLOTS) do
		local p = gear[slot]
		if p then
			local score = piece_scorer(slot, w, req.level)
			for i, a in ipairs(p.affixes) do
				local rest = {}
				for j, x in ipairs(p.affixes) do if j ~= i then rest[#rest + 1] = x end end
				a.loss = a.group == MUST_HAVE[slot] and math.huge or -score(new_piece(p.key, rest))
			end
			table.sort(p.affixes, function(x, y) return x.loss > y.loss or (x.loss == y.loss and x.group < y.group) end)
			p = new_piece(p.key, p.affixes)
			out[#out + 1] = { slot = slot, base = p.base, implicit = setmetatable(p.implicit, { __jsontype = "array" }), mods = setmetatable(p.mods, { __jsontype = "array" }) }
		end
	end
	return out
end

-- Unique làm build mạnh hơn món rare đang mặc, tính cả kháng và máu bị mất. Chỉ gợi ý, không tính vào số của build.
local MAX_UNIQUES = 3
local uniqueItems
-- Unique hơn món đang ở ô đó trên build đang mở, mỗi ô một món. `player` {weapon, offhand}: build của người chơi,
-- chỉ xét vũ khí và tay trái đúng loại đang cầm; không có thì bỏ qua vũ khí chính (phòng thử build).
local function unique_items()
	if not uniqueItems then
		uniqueItems = {}
		for _, typ in ipairs(sorted_keys(data.uniques)) do
			for _, raw in ipairs(type(data.uniques[typ]) == "table" and data.uniques[typ] or {}) do
				local ok, item = pcall(function() return new("Item"):Item("Rarity: UNIQUE\n" .. raw) end)
				if ok and item and item.base then uniqueItems[#uniqueItems + 1] = item end
			end
		end
	end
	return uniqueItems
end

local function unique_tips(w, req, player)
	local most = player and player.max or MAX_UNIQUES
	local calcFunc = build.calcsTab:GetMiscCalculator()
	local now = objective(build.calcsTab.mainOutput, w)
	local list = {}
	for _, item in ipairs(unique_items()) do
		if (item.requirements and item.requirements.level or 0) <= req.level then
			for _, slot in ipairs(GEAR_SLOTS) do
				-- Thay vũ khí hai tay làm rơi món tay trái: phép so một ô không còn đúng.
				local allowed = slot ~= "Ring 2" and slot ~= "Weapon 1"
				if player then
					local cur = build.itemsTab.items[build.itemsTab.slots[slot].selItemId]
					local hand = slot == "Weapon 1" or slot == "Weapon 2"
					allowed = not (cur and cur.title == item.title and cur.rarity == "UNIQUE")
						and (not hand or cur ~= nil and cur.base.type == item.base.type)
				end
				if allowed and build.itemsTab:IsItemValidForSlot(item, slot) then
					local item = INSTIL.carry(item)
					local ok, o = pcall(calcFunc, { repSlotName = slot, repItem = item })
					local gain = ok and objective(o, w) - now or 0
					local fine = gain > 0.03
					if player then fine = ok and JUDGE.ok(o, JUDGE.UP.gear) end
					if fine and gain < math.huge then
						list[#list + 1] = { slot = slot, name = item.title or item.name, base = item.baseName, gain = gain, item = player and item or nil }
					end
				end
			end
		end
	end
	table.sort(list, function(x, y) return x.gain > y.gain or (x.gain == y.gain and x.name < y.name) end)
	local out, seen = {}, {}
	for _, u in ipairs(list) do
		-- Một unique hợp cả hai ô nhẫn thì chỉ nêu ở ô lợi hơn.
		if not seen[u.slot] and not seen[u.name] and #out < most then
			seen[u.slot], seen[u.name] = true, player ~= nil
			out[#out + 1] = u
		end
	end
	return out
end

local ASCENDANCY_POINTS = 8

-- Cộng điểm Ascendancy theo mức tăng mục tiêu đo bằng PoB. Khi không còn gì đo được,
-- lấy tiếp theo thứ tự gợi ý `fallback` (PoB không hiểu hết node Ascendancy).
local function optimize_ascendancy(w, deadline, fallback, points)
	local spec = build.spec
	local left = points or ASCENDANCY_POINTS
	local function reachable(node)
		if node.alloc or not node.ascendancyName or node.ascendancyName ~= spec.curAscendClassBaseName and node.ascendancyName ~= spec.curAscendClassName then return false end
		if node.type == "AscendClassStart" or node.isMultipleChoiceVariant or node.isMultipleChoiceOption then return false end
		return node.path and #node.path > 0 and #node.path <= left and known_path(node.path)
	end
	local function take(node)
		left = left - #node.path
		spec:AllocNode(node)
		rebuild()
	end
	while left > 0 and os.clock() < deadline do
		local calcFunc, base = build.calcsTab:GetMiscCalculator()
		local b = objective(base, w)
		local best, bestPer
		for _, id in ipairs(sorted_keys(spec.nodes)) do
			local node = spec.nodes[id]
			if reachable(node) then
				local ok, o = pcall(calcFunc, { addNodes = set_of(node.path) }, false, nil, false)
				local per = ok and (objective(o, w) - b) / #node.path
				if per and per > 0.002 and (not bestPer or per > bestPer) then best, bestPer = node, per end
			end
		end
		if not best then break end
		take(best)
	end
	for _, id in ipairs(fallback or {}) do
		local node = spec.nodes[id]
		if left > 0 and node and reachable(node) then take(node) end
	end
end

-- Thiếu tối đa chừng này thuộc tính thì vài dòng trên đồ bù được.
local maxShortage = 60

-- Bỏ một nhóm skill vừa thử. Không lấy nhóm cuối danh sách: PoB xếp thêm nhóm skill do đồ và passive cho vào sau nó.
local function drop_group(group)
	local groups = build.skillsTab.socketGroupList
	for i = #groups, 1, -1 do if groups[i] == group then table.remove(groups, i) end end
end

-- Thêm aura/buff giữ Spirit chừng nào còn đủ Spirit và còn tăng mục tiêu.
local function add_auras(w, level, used, deadline)
	local groups = build.skillsTab.socketGroupList
	local cands, taken = {}, {}
	for _, key in ipairs(sorted_keys(data.gems)) do
		local gem = data.gems[key]
		local e = gem.grantedEffect
		local cost = e and not e.support and not e.hidden and e.skillTypes and e.skillTypes[SkillType.Persistent] and spirit_cost(e, level)
		if cost and cost > 0 and not e.skillTypes[SkillType.Minion] and gem.gameId and not used[gem.gameId] and not gem.name:find("DNT") then
			local g = { enabled = true, gemList = { new_gem(gem, level) }, label = "", mainActiveSkill = 1, mainActiveSkillCalcs = 1, slotEnabled = true }
			build.skillsTab:ProcessSocketGroup(g)
			cands[#cands + 1] = { id = gem.gameId, name = gem.name, cost = cost, group = g }
		end
	end
	while os.clock() < deadline do
		local calcFunc, base = build.calcsTab:GetMiscCalculator()
		local free, b = num(base.SpiritUnreserved), objective(base, w)
		local best, bestPer
		for _, c in ipairs(cands) do
			if not c.taken and c.cost <= free then
				groups[#groups + 1] = c.group
				local ok, o = pcall(calcFunc, nil, false, nil, false)
				table.remove(groups)
				local gain = ok and num(o.SpiritUnreserved) >= 0 and objective(o, w) - b or 0
				local fine = gain > LEAST.ADD
				if JUDGE.ref then fine = ok and JUDGE.ok(o, JUDGE.UP.add) end
				if fine and (not bestPer or gain / c.cost > bestPer) then best, bestPer = c, gain / c.cost end
			end
		end
		if not best then break end
		best.taken = true
		groups[#groups + 1] = best.group
		rebuild()
		assign_attributes()
		local _, short = attribute_shortage(build.calcsTab.mainOutput)
		if short > maxShortage then
			-- Class này không gánh nổi thuộc tính của gem: bỏ, thử aura khác.
			drop_group(best.group)
			rebuild()
			assign_attributes()
		else
			local why
			if JUDGE.ref then
				JUDGE.accept(build.calcsTab.mainOutput, JUDGE.UP.add)
				why = TRUST.gem(TRUST.take() or TRUST.note(), gem_of(best.id), level)
			end
			taken[#taken + 1] = { id = best.id, name = best.name, spirit = best.cost, reason = why }
		end
	end
	return taken
end

-- Skill phụ dùng được với vũ khí đang cầm (phép thì luôn được).
local function usable_with(gem, weapon)
	local types = gem.grantedEffect.weaponTypes
	return not types or types[weapon] == true
end

-- PoB có cho dùng skill này với đồ đang mặc không (đúng loại vũ khí, có khiên khi skill cần khiên...).
local function castable(gem)
	local env = build.calcsTab.mainEnv
	for _, active in ipairs(env and env.player.activeSkillList or {}) do
		if active.activeEffect.grantedEffect == gem.grantedEffect then
			return not active.disableReason and not (active.skillFlags and active.skillFlags.disable)
		end
	end
	return false
end

-- Đồ có thể đã đổi sau khi chọn skill phụ (ví dụ bỏ khiên): bỏ skill không còn dùng được.
local function drop_uncastable(taken)
	local groups = build.skillsTab.socketGroupList
	for i = #taken, 1, -1 do
		local gem = gem_of(taken[i].id)
		if not castable(gem) then
			table.remove(taken, i)
			for g = #groups, 2, -1 do
				if groups[g].gemList[1] and groups[g].gemList[1].gemData == gem then table.remove(groups, g) end
			end
			rebuild()
		end
	end
end

-- Phần hoàn thiện build phòng thử: jewel, rune, anoint, flask và charm. Hàm chấm dùng chung với cố vấn.
-- mức app chọn: số node đi xa nhất và số ứng viên được thử kỹ, để dựng build không quá lâu (chuyển từ dưới lên, số không đổi).
local KIT = { PATH = 5, TRY = 3 }
-- Flask tốt nhất đã chọn cho từng level (`KIT.flasks`).
KIT.planned = {}

local MAX_OPENERS = 2

-- Tìm skill phụ làm skill chính mạnh lên. PoB đo ba loại: curse, mark, buff/warcry đổi chỉ số trực tiếp;
-- skill mở đường tạo điều kiện (Shock, Poison...) mà skill chính chưa tự tạo được.
-- Skill di chuyển chọn theo luật vì PoB không đo được sự cơ động.
local function add_combo(w, req, pool, deadline, partners)
	local groups = build.skillsTab.socketGroupList
	local input = build.configTab.input
	local mode = UPTIME.mode(req)
	local taken = { unpack(partners or {}) }
	local has = {}
	for _, p in ipairs(partners or {}) do has[p.id] = true end
	local function group_of(gem)
		local g = { enabled = true, gemList = { new_gem(gem, req.gem_level) }, label = "", mainActiveSkill = 1, mainActiveSkillCalcs = 1, slotEnabled = true }
		build.skillsTab:ProcessSocketGroup(g)
		return g
	end
	local function shortage()
		return select(2, attribute_shortage(build.calcsTab.mainOutput))
	end
	-- Giữ skill nếu class gánh nổi thuộc tính và Spirit; không thì trả lại như cũ.
	local function keep(c, role, gain)
		-- `FUEL.trial` có khi đã tắt nó.
		c.group.enabled = true
		groups[#groups + 1] = c.group
		rebuild()
		assign_attributes()
		if not castable(c.gem) or shortage() > maxShortage or num(build.calcsTab.mainOutput.SpiritUnreserved) < 0 then
			drop_group(c.group)
			rebuild()
			assign_attributes()
			return false
		end
		c.taken = true
		taken[#taken + 1] = { id = c.gem.gameId, name = c.gem.name, role = role, gain = gain, gives = c.gives }
		if FUEL.ONCE[c.gem.grantedEffect.id] then FUEL.hush(true) end
		if JUDGE.ref then
			JUDGE.accept(build.calcsTab.mainOutput, JUDGE.UP.add)
			local why = TRUST.take() or TRUST.note()
			-- Skill di chuyển chọn theo luật, không phải theo số đo.
			if role == "move" then why = TRUST.note("rule") end
			taken[#taken].reason = TRUST.gem(why, c.gem, req.gem_level)
		end
		return true
	end
	-- Nguồn Charge, Infusion cho skill chính, và Barrage: DPS lên boss khi gắn thêm so với chưa gắn, đã trừ thời gian bấm (`FUEL.trial`). PoB coi Charge
	-- là có sẵn hoặc không có, và cộng Barrage, các mark (`FUEL.ONCE`) cho mọi đòn, nên không chấm bằng số của nó được.
	local uses = FUEL_USES[(FUEL.main_id())]
	local function fuels(gem)
		local once = FUEL.ONCE[gem.grantedEffect.id]
		if once == "Barrage" then
			local main = build.calcsTab.mainEnv.player.mainSkill
			return main and main.skillTypes[SkillType.Barrageable] or false
		end
		if once then return true end
		local spec = FUEL_SOURCES[gem.grantedEffect.id]
		if not spec or spec.kill or spec.never or not uses or uses.none then return false end
		for _, kind in ipairs(uses.kinds) do if kind == spec.kind then return true end end
		return false
	end
	local function measured()
		local r = FUEL.trial(function() KIT.cycle(req) end)
		rebuild()
		return r and r.dps or uses and uses.required and 0 or RESULT.dps(build.calcsTab.mainOutput), r
	end
	local function fuel_gain(c, before)
		groups[#groups + 1] = c.group
		rebuild()
		local after, plan = measured()
		drop_group(c.group)
		rebuild()
		-- mức app chọn: từ 0 mà có thì tính như tăng e lần, để so được với thứ khác.
		return after > 0 and w * math.log(after / math.max(before, after / math.exp(1))) or 0, plan and 1 - plan.free or 0
	end
	local direct, openers, moves = { curse = {}, mark = {}, buff = {} }, {}, {}
	for _, id in ipairs(pool or {}) do
		local gem = gem_of(id)
		local e = gem and gem.grantedEffect
		local t = e and e.skillTypes
		-- Cố vấn chấm bằng số của PoB, mà số đó cộng Barrage và các mark (`FUEL.ONCE`) cho mọi đòn: không khuyên thêm bằng số quá cao.
		if t and id ~= req.gems[1] and not has[id] and not (JUDGE.ref and FUEL.ONCE[e.id]) and usable_with(gem, req.weapon) then
			local c = { gem = gem, group = group_of(gem) }
			if t[SkillType.Travel] then moves[#moves + 1] = c
			elseif t[SkillType.Mark] then table.insert(direct.mark, c)
			elseif t[SkillType.AppliesCurse] then table.insert(direct.curse, c)
			elseif t[SkillType.Buff] or t[SkillType.Warcry] then table.insert(direct.buff, c)
			elseif t[SkillType.Damage] or t[SkillType.Attack] or t[SkillType.Spell] then openers[#openers + 1] = c end
		end
	end
	-- Mỗi loại một skill: kẻ địch chỉ chịu một curse, một mark; thêm nhiều buff thì khó bấm kịp.
	for _, role in ipairs({ "curse", "mark", "buff" }) do
		local calcFunc, base = build.calcsTab:GetMiscCalculator()
		local b = objective(base, w)
		local list = {}
		for _, c in ipairs(direct[role]) do
			if os.clock() >= deadline then break end
			groups[#groups + 1] = c.group
			local ok, o = pcall(calcFunc, nil, false, nil, false)
			table.remove(groups)
			c.gain = ok and objective(o, w) - b or 0
			if not JUDGE.ref and fuels(c.gem) then c.gain = (FUEL.ONCE[c.gem.grantedEffect.id] and 0 or c.gain) + fuel_gain(c, (measured())) end
			local fine = c.gain > LEAST.ADD
			if JUDGE.ref then fine = ok and JUDGE.ok(o, JUDGE.UP.add) end
			if fine then list[#list + 1] = c end
		end
		table.sort(list, function(x, y) return x.gain > y.gain or (x.gain == y.gain and x.gem.name < y.gem.name) end)
		for _, c in ipairs(list) do
			if keep(c, role, c.gain) then break end
		end
	end
	-- Mỗi skill mở đường tạo được điều kiện gì khi đi trong build này, và bấm mất bao lâu.
	local first = build.calcsTab.mainEnv.player.mainSkill
	local idle = MINION.hands_free(build.calcsTab.mainOutput, first and first.skillTypes or {})
	local busy = 0
	for _, c in ipairs(openers) do
		if os.clock() >= deadline then break end
		-- Skill cần xác hay quái sắp chết không mở đường được khi đánh boss (`FUEL_ALONE`).
		local lone = mode == "boss" and FUEL_ALONE[c.gem.grantedEffect.id]
		if not lone and (LEARN.worth("extras", c.gem.gameId) or fuels(c.gem)) then
			groups[#groups + 1] = c.group
			UPTIME.openers = { [c.gem.gameId] = true }
			local ok, found, uses = pcall(detect_states, mode, #groups)
			UPTIME.openers = {}
			table.remove(groups)
			c.conditions, c.use = ok and found or {}, ok and uses[1] or nil
			if c.use and idle then c.use.busy = 0 end
		end
	end
	rebuild()
	for _ = 1, MAX_OPENERS do
		local before
		local b, dps = objective(build.calcsTab.mainOutput, w), RESULT.dps(build.calcsTab.mainOutput)
		local seen, list = {}, {}
		for _, c in ipairs(openers) do
			local fresh, names = {}, {}
			for _, x in ipairs(c.conditions or {}) do
				if c.use and input[x.var] == nil and x.var:find("^conditionEnemy") and x.from[1].opener then
					fresh[#fresh + 1] = x
					names[#names + 1] = x.var
				end
			end
			local key = table.concat(names, ",")
			if #fresh > 0 and not c.taken and os.clock() < deadline then
				if not seen[key] then
					for _, x in ipairs(fresh) do input[x.var] = x.value end
					build.configTab:BuildModList()
					rebuild()
					seen[key] = { gain = objective(build.calcsTab.mainOutput, w) - b, dps = RESULT.dps(build.calcsTab.mainOutput) }
					for _, x in ipairs(fresh) do input[x.var] = nil end
				end
				-- Trừ thời gian bấm: DPS phải vẫn tăng ở nhịp tốt nhất. Nhiều trạng thái thì lấy phần thời gian của cái có ít nhất.
				local function held(every)
					local least = 1
					for _, x in ipairs(fresh) do least = math.min(least, (UPTIME.held(x, { every }, 1))) end
					return least
				end
				local on = seen[key]
				local every, free, net = PACE.best({ c.use }, function(e) return dps + held(e[1]) * (on.dps - dps) end)
				c.share, c.busy, c.gives, c.fresh = held(every[1]), 1 - free, names, fresh
				-- Skill mở đường thứ hai chỉ còn phần thời gian skill thứ nhất để lại.
				c.gain = busy + c.busy < 1 and c.share * on.gain + w * math.log((1 - busy - c.busy) / (1 - busy)) or 0
				if net * (1 - busy - c.busy) / ((1 - busy) * free) <= dps then c.gain = 0 end
			else c.share, c.busy, c.gives, c.fresh, c.gain = 0, 0, {}, {}, 0 end
			if not JUDGE.ref and not c.taken and c.use and os.clock() < deadline and fuels(c.gem) then
				before = before or (measured())
				local gain, spent = fuel_gain(c, before)
				if gain > LEAST.ADD then c.gain, c.busy = c.gain + gain, math.max(c.busy, spent) end
			end
			if c.gain > LEAST.ADD then list[#list + 1] = c end
		end
		build.configTab:BuildModList()
		rebuild()
		-- Cùng tác dụng thì lấy skill đòi ít thuộc tính ngoài class hơn.
		for _, c in ipairs(list) do
			groups[#groups + 1] = c.group
			rebuild()
			c.short = shortage()
			drop_group(c.group)
		end
		rebuild()
		table.sort(list, function(x, y)
			if math.abs(x.gain - y.gain) > 1e-9 then return x.gain > y.gain end
			if x.short ~= y.short then return x.short < y.short end
			return x.gem.name < y.gem.name
		end)
		local got
		for _, c in ipairs(list) do
			if keep(c, "opener", c.gain) then
				busy = busy + c.busy
				-- mức app chọn: có từ nửa thời gian trở lên thì phần dò tìm coi như luôn có.
				if c.share >= 0.5 then apply_conditions(c.fresh) end
				got = true
				break
			end
		end
		if not got then break end
	end
	for _, c in ipairs(moves) do
		groups[#groups + 1] = c.group
		rebuild()
		c.short = shortage()
		c.over = num(build.calcsTab.mainOutput.SpiritUnreserved) < 0
		drop_group(c.group)
	end
	rebuild()
	table.sort(moves, function(x, y)
		if x.short ~= y.short then return x.short < y.short end
		return x.gem.name < y.gem.name
	end)
	for _, c in ipairs(moves) do
		if not c.over and keep(c, "move", 0) then break end
	end
	return taken
end

local function lab_stats()
	local o = build.calcsTab.mainOutput
	local s = stats()
	s.dps, s.cycle, s.ambush, s.packs = out_dps(o), CYCLE.found, AMBUSH.info(o), RESULT.packs(o)
	s.spirit, s.spirit_free = num(o.Spirit), num(o.SpiritUnreserved)
	local _, short = attribute_shortage(o)
	s.attribute_shortage = short
	s.mana_uptime = LIFE.sustain(o)
	s.hit_chance = o.HitChance and num(o.HitChance) or nil
	-- Để so các bản dựng (`JUDGE.pick`). `hit`: đòn lớn nhất chịu được của hệ thấp nhất.
	s.hit, s.mark = select(2, RESULT.hits(o)), JUDGE.mark(o)
	return s
end

-- Đo lại vòng đánh của build phòng thử (`CYCLE.found`) sau mỗi bước làm nó đổi.
function KIT.cycle(req)
	local group = build.skillsTab.socketGroupList[1]
	AMBUSH.detect(group.gemList[1])
	CYCLE.found = CYCLE.measure(group, group.gemList[1], req.fixed_part)
	-- Phần của lần dùng có Charge, Infusion thì không phải phần người chơi chọn trong PoB.
	if CYCLE.on and not next(FUEL.on) then req.part = CYCLE.on.label end
	AMBUSH.tune(group, group.gemList[1])
end

-- Lần đo cuối của phòng thử build (`UPTIME.measure`). Mọi tổ hợp trạng thái đo cùng một phần skill, không thì số trung bình trộn hai skill khác nhau.
function KIT.settle(req, again)
	local fixed = req.fixed_part
	UPTIME.openers = {}
	for _, id in ipairs(req.openers or {}) do UPTIME.openers[id] = true end
	local ok, r = pcall(UPTIME.measure, function(first)
		req.fixed_part = fixed or not first
		KIT.cycle(req)
	end, again)
	req.fixed_part = fixed
	if not ok then error(r, 0) end
	return r
end

-- Phòng thử build: tháo các viên đó khỏi skill chính. Ô vẫn còn, để `optimize_supports` thay bằng viên khác.
function USAGE.hold(group)
	USAGE.held = {}
	for _, e in ipairs(build.calcsTab.mainEnv.player.mainSkill.effectList) do
		for _, inst in ipairs(USAGE.kind(e.grantedEffect) and group.gemList or {}) do
			if inst.gemData and inst.gemData.grantedEffect == e.grantedEffect then
				inst.enabled, inst.rgHeld = false, true
				USAGE.held[#USAGE.held + 1] = e.grantedEffect.name
			end
		end
	end
	if #USAGE.held == 0 then return end
	build.skillsTab:ProcessSocketGroup(group)
	rebuild()
end

-- Gắn lại trước khi ghi ra file: build của người chơi vẫn có viên đó.
function USAGE.release(group)
	for _, inst in ipairs(group.gemList) do if inst.rgHeld then inst.enabled = true end end
end

-- Bỏ hẳn viên chưa có gì thay: viên nằm trên thẻ mà số không tính tới nó thì người chơi bị hiểu nhầm.
function USAGE.drop(group)
	for i = #group.gemList, 1, -1 do if group.gemList[i].rgHeld then table.remove(group.gemList, i) end end
	USAGE.held = {}
end

local function lab_load(req)
	req.gem_level = req.gem_level or math.min(20, math.max(1, math.floor(req.level / 5)))
	req.gear = "rare"
	GEAR.now = req.cheap and GEAR.cheap or GEAR.mid
	-- Hướng định sẵn: hệ và kiểu sát thương của build trong danh mục, phần dọn quái của lối chơi (`Play` trong buildgen).
	local clear = math.min(1, math.max(0, tonumber(req.clear) or 0))
	if req.damage or req.style or clear > 0 then
		aim = { type = req.damage, style = req.style, clear = clear, keep = {}, floor = { share = 0, crit = 0, dot = 0 } }
	end
	PACK.on = PACK.on or clear > 0
	MINION.on, planGear, slowdown, CYCLE.on = nil, true, attack_slowdown(req.gems[1]), nil
	FUEL.now, FUEL.on, FUEL.hushed, PACE.load = nil, {}, nil, 1
	loadedXml = nil
	local fixed = req.weapon ~= nil
	loadBuildFromXML(to_xml(req), "runeglass")
	local group = build.skillsTab.socketGroupList[1]
	USAGE.hold(group)
	MINION.open(group.gemList[1], true)
	best_weapon(req, fixed)
	req.fixed_part = req.part ~= nil
	req.part = CYCLE.choose(group, group.gemList[1], req.part)
	KIT.cycle(req)
	if req.kit then KIT.wear(req.kit, req.level) else KIT.flasks(req.level) end
	assign_attributes()
	-- Đệ giữ Spirit theo từng con: để dành Spirit cho đệ, không tìm aura.
	return gem_of(req.gems[1]).grantedEffect.skillTypes[SkillType.MultipleReservation] or false
end

-- Raging Spirits chỉ sinh ra khi dùng phép Fire: thử từng phép Fire, giữ phép cho build mạnh nhất sau khi đã tính nhịp tạo, thời gian bấm và Mana
-- (`MINION.pay`). Gọi lại khi đồ và cây đã đổi: có thêm Mana thì phép tốn hơn mà tạo nhanh hơn có khi lại tốt hơn. `taken`: các skill phụ đã chọn.
function KIT.sparks(w, req, taken)
	local groups, now = build.skillsTab.socketGroupList, nil
	local has = {}
	for _, x in ipairs(taken) do
		has[x.id] = true
		if x.gives and x.gives[1] == "RagingSpirits" then now = x end
	end
	local function make(gem)
		local g = { enabled = true, gemList = { new_gem(gem, req.gem_level) }, label = "", mainActiveSkill = 1, mainActiveSkillCalcs = 1, slotEnabled = true }
		build.skillsTab:ProcessSocketGroup(g)
		return g
	end
	local was
	if now then
		for i = #groups, 2, -1 do if groups[i].gemList[1].gemData.gameId == now.id then was = table.remove(groups, i) end end
	end
	rebuild()
	-- Đồ và cây chưa chắc đã có Mana: không có phép nào thì điểm là của build không có đệ.
	local start, best = objective(build.calcsTab.mainOutput, w), nil
	-- Phép đang có xét trước: ngang nhau thì giữ nó.
	local pool = { now and now.id }
	for _, id in ipairs(req.extra_pool or {}) do if id ~= pool[1] then pool[#pool + 1] = id end end
	for _, id in ipairs(pool) do
		local gem = gem_of(id)
		local t = gem and gem.grantedEffect.skillTypes
		if t and t[SkillType.Spell] and t[SkillType.Fire] and (not has[id] or now and now.id == id) and usable_with(gem, req.weapon) then
			local g = now and now.id == id and was or make(gem)
			groups[#groups + 1] = g
			rebuild()
			local o = build.calcsTab.mainOutput
			local v = objective(o, w)
			-- mức app chọn: 1e-4 như `optimize_supports`
			if o.MinionSourceId == id and castable(gem) and v > (best and best.v + 1e-4 or start + LEAST.ADD) then best = { gem = gem, group = g, v = v } end
			drop_group(g)
		end
	end
	if best then
		groups[#groups + 1] = best.group
		if not now then
			now = { role = "opener", gives = { "RagingSpirits" } }
			taken[#taken + 1] = now
		end
		now.id, now.name, now.gain = best.gem.gameId, best.gem.name, best.v - start
	elseif was then groups[#groups + 1] = was end
	rebuild()
	KIT.cycle(req)
	assign_attributes()
end

-- Skill phụ mà cách đánh của skill chính cần: skill vào Stealth để mở đầu bằng Ambush, skill gây Engulfed in Darkness.
-- Chọn trước mọi thứ khác, vì support, cây và đồ phải tối ưu theo cách đánh đó. Chỉ giữ khi đo ra build mạnh hơn, trừ khi
-- `req.ambush`: lượt thử riêng hướng Ambush, vì đòn đó chỉ mạnh sau khi đã dồn support và cây cho nó. Trả thêm true khi có
-- skill vào Stealth dùng được mà chưa giữ, để `lab::best_start` biết còn lượt đó để thử.
function KIT.partners(w, req)
	local taken, groups, untried = {}, build.skillsTab.socketGroupList, false
	local main = groups[1].gemList[1]
	local types = main.gemData.grantedEffect.skillTypes
	if main.gemData.grantedEffect.id == MINION.SPARK.skill then
		KIT.sparks(w, req, taken)
		return taken
	end
	if not AMBUSH.can(types) then return taken end
	local function engulfing(gem)
		for _, e in ipairs(gem.additionalGrantedEffects or {}) do if e.id:find("^EngulfedInDarkness") then return true end end
		return false
	end
	for _, gives in ipairs({ "conditionEnemyEngulfed", "Stealth" }) do
		local before, best = objective(build.calcsTab.mainOutput, w), nil
		for _, id in ipairs(req.extra_pool or {}) do
			local gem = gem_of(id)
			local e = gem and gem.grantedEffect
			local t = e and id ~= req.gems[1] and usable_with(gem, req.weapon) and e.skillTypes
			local fits = t and (gives == "Stealth" and t[SkillType.GrantsStealth] and t[SkillType.Cooldown]
				or gives ~= "Stealth" and t[SkillType.Attack] and not t[SkillType.Channel] and engulfing(gem))
			if fits then
				local g = { enabled = true, gemList = { new_gem(gem, req.gem_level) }, label = "", mainActiveSkill = 1, mainActiveSkillCalcs = 1, slotEnabled = true }
				build.skillsTab:ProcessSocketGroup(g)
				groups[#groups + 1] = g
				rebuild()
				KIT.cycle(req)
				local gain = castable(gem) and objective(build.calcsTab.mainOutput, w) - before or 0
				local able = gives == "Stealth" and castable(gem) and AMBUSH.on ~= nil
				untried = untried or able and gain <= LEAST.ADD and not req.ambush
				if (gain > LEAST.ADD or able and req.ambush) and (not best or gain > best.gain) then best = { gem = gem, group = g, gain = gain } end
				drop_group(g)
				rebuild()
			end
		end
		if best then
			groups[#groups + 1] = best.group
			rebuild()
			taken[#taken + 1] = { id = best.gem.gameId, name = best.gem.name, role = "opener", gain = best.gain, gives = { gives } }
		end
		KIT.cycle(req)
	end
	assign_attributes()
	return taken, untried
end

local function set_ids(list)
	local s = {}
	for _, id in ipairs(list) do s[id] = true end
	return s
end

function runeglass_lab_run(json, body)
	local ok, r = pcall(body, dkjson.decode(json))
	MINION.on, planGear, slowdown, attributeSlack, CYCLE.on, CYCLE.found = nil, false, 1, 30, nil, nil
	knownNodes, aim, AMBUSH.on, PACK.on, GEAR.now, LEARN.now, USAGE.held = nil, nil, nil, false, GEAR.mid, nil, nil
	UPTIME.now, UPTIME.mine, resistPenalty = nil, {}, 0.01
	FUEL.now, FUEL.on, FUEL.hushed, PACE.load = nil, {}, nil, 1
	if not ok then error(r, 0) end
	return dkjson.encode(r)
end

-- Build phòng thử đã xong -> chỉ số đúng như lúc dựng, kèm XML có sẵn đồ, thuộc tính và điều kiện.
function runeglass_lab_calc(json)
	return runeglass_lab_run(json, function(req)
		-- Số bầy dọn được luôn đo với quái thường, để so được các build khác lối chơi.
		PACK.on = true
		lab_load(req)
		KIT.settle(req)
		local s = lab_stats()
		s.assumes = ASSUME.list(out_dps)
		s.uncounted = CODEX.uncounted(build.skillsTab.socketGroupList[1].gemList[1])
		FUEL.release()
		USAGE.release(build.skillsTab.socketGroupList[1])
		s.xml = MINION.save()
		return s
	end)
end

-- Mỗi món làm build mạnh lên bao nhiêu so với cùng base không có dòng nào:
-- {…PobRequest có items, weight} -> [{slot, kind, gain, dps, hit}].
-- Món mua đầu tiên giúp nhiều hơn món mua cuối cùng, nên `gain` lấy trung bình của hai cách đo:
-- lắp vào bộ đồ trắng, và tháo khỏi bộ đồ đủ. `dps`, `hit` (0,1 = 10%, đòn lớn nhất chịu được của hệ thấp nhất) là khi tháo khỏi bộ đủ.
function runeglass_lab_gains(json)
	return runeglass_lab_run(json, function(req)
		local w = math.min(1, math.max(0, tonumber(req.weight) or 0.5))
		local full, plain = req.items, {}
		for i, p in ipairs(full) do plain[i] = { slot = p.slot, base = p.base, implicit = p.implicit, mods = {} } end
		local function measure(worn, swap, conditions)
			req.items = worn
			lab_load(req)
			attributeSlack = 0
			conditions = KIT.settle(req, conditions)
			local base = build.calcsTab.mainOutput
			local function read(o) return { v = objective(o, w), dps = out_dps(o), hit = select(2, RESULT.hits(o)) } end
			local items, rows, hunts, out = {}, {}, {}, {}
			for i, p in ipairs(swap) do items[i], rows[i], hunts[i] = new("Item"):Item(piece_text(p, req.level)), {}, {} end
			-- Cùng trạng thái cho mọi món, cũng lấy trung bình theo từng tổ hợp.
			local function try(list, combos)
				UPTIME.output(function(_, n, c)
					CYCLE.on = c.cycle
					local calcFunc = build.calcsTab:GetMiscCalculator()
					for i, p in ipairs(swap) do
						local o = calcFunc({ repSlotName = p.slot, repItem = items[i] })
						list[i][n] = { weight = c.weight, out = o, dps = out_dps(o), fed = FUEL.fed(c.set) }
					end
				end, combos)
			end
			-- Lối chơi dọn quái: số bầy đo lúc chạy map, như `UPTIME.measure`.
			-- Skill chính không dùng được lên boss đứng một mình thì vũ khí nào cũng ra DPS 0: chấm đồ bằng DPS lúc chạy map.
			-- mức app chọn: 0 chỉ là phép so "không đánh được", không phải số của game.
			local lone = UPTIME.now.kills and out_dps(base) <= 0
			if lone then base = UPTIME.now.hunted end
			local hunting = lone or UPTIME.now.kills and (tonumber(req.clear) or 0) > 0
			if hunting then try(hunts, UPTIME.now.kills) end
			try(rows)
			UPTIME.back()
			for i in ipairs(swap) do
				local o = UPTIME.blend(rows[i])
				if hunting then
					CYCLE.on = UPTIME.now.hunt
					local roaming = UPTIME.blend(hunts[i], true)
					roaming.Packs = RESULT.packs(roaming)
					if lone then o = roaming else o.Packs = roaming.Packs end
					CYCLE.on = UPTIME.now.cycle
				end
				out[i] = read(o)
				out[i].kind = item_kind(items[i].base)
			end
			return read(base), out, conditions
		end
		local all, without, conditions = measure(full, plain)
		local none, with = measure(plain, full, conditions)
		local out = setmetatable({}, { __jsontype = "array" })
		for i, p in ipairs(full) do
			out[i] = {
				slot = p.slot, kind = without[i].kind,
				gain = ((all.v - without[i].v) + (with[i].v - none.v)) / 2,
				dps = without[i].dps > 0 and all.dps / without[i].dps - 1 or 0,
				-- Miễn nhiễm mọi hệ thì cả hai bên là vô cực: không chia được, và cũng không có gì khác nhau.
				hit = all.hit ~= without[i].hit and without[i].hit > 0 and all.hit / without[i].hit - 1 or 0,
			}
		end
		return out
	end)
end

-- Bước 1, nhanh: {…PobRequest} -> {weapon, minions, stats}. Để xếp hạng rất nhiều skill.
function runeglass_lab_screen(json)
	return runeglass_lab_run(json, function(req)
		lab_load(req)
		local out = { weapon = req.weapon, minions = MINION.round(), stats = lab_stats(), parts = setmetatable({}, { __jsontype = "array" }) }
		if req.all_parts then
			local group = build.skillsTab.socketGroupList[1]
			for i, p in ipairs(skill_parts(group)) do out.parts[i] = { label = p.label, dps = use_part(group, group.gemList[1], p) } end
		end
		return out
	end)
end

-- Bước 2: {…PobRequest, weight, seconds, support_pool[], asc_order[]} -> build hoàn chỉnh.
-- `quick`: chỉ chọn Ascendancy, để so các Ascendancy với nhau.
function runeglass_lab_build(json)
	return runeglass_lab_run(json, function(req)
		local w = math.min(1, math.max(0, tonumber(req.weight) or 0.5))
		local start = os.clock()
		local seconds = math.min(120, math.max(1, tonumber(req.seconds) or 20))
		-- Mỗi bước có phần giờ riêng, tính từ lúc bước đó bắt đầu.
		local function within(share) return os.clock() + seconds * share end
		local lines = {}
		local function log(s) lines[#lines + 1] = s end
		knownNodes = req.known_nodes and set_ids(req.known_nodes)
		LEARN.load(req)
		local summoner = lab_load(req)
		local before = lab_stats()
		local conditions = detect_conditions(UPTIME.mode(req))
		apply_conditions(conditions)
		KIT.cycle(req)
		-- Số bầy dọn được ít đổi theo từng thay đổi nhỏ (phần lớn thời gian là chạy), nên nhắm thẳng vào nó từ build trắng thì
		-- dừng sớm ở build yếu: dựng sát thương trước, rồi mới chỉnh cây, đồ và support cho dọn quái.
		local clear = aim and aim.clear or 0
		if aim then aim.clear = 0 end
		local partners, untried = {}, false
		if not req.quick then partners, untried = KIT.partners(w, req) end
		optimize_ascendancy(w, within(req.quick and 1 or 0.2), req.asc_order, req.asc_points)
		local auras = setmetatable({}, { __jsontype = "array" })
		local combo = setmetatable({}, { __jsontype = "array" })
		local gear, items, uniques = {}, {}, {}
		if not req.quick then
			attributeSlack = 0
			choose_hands(w, req, gear, math.huge)
			-- Không cắt giờ: thiếu một ô là build không đủ đồ.
			optimize_gear(w, req, gear, math.huge)
			-- Không cắt giờ: thử chưa hết support thì hay bỏ sót cái mạnh nhất.
			optimize_supports(w, req.support_pool, math.huge, log)
			-- Đệ dùng hết Spirit nên không chừa cho aura.
			if not summoner then auras = add_auras(w, req.gem_level, set_ids(req.gems), within(0.07)) end
			setmetatable(auras, { __jsontype = "array" })
			-- Skill phụ xong sớm thì cây dùng nốt phần giờ đó: cây là phần còn tăng được nhiều nhất khi hết giờ.
			local treeUntil = within(0.95)
			combo = add_combo(w, req, req.extra_pool, within(0.6), partners)
			setmetatable(combo, { __jsontype = "array" })
			FUEL.hush(true)
			if aim then aim.clear = clear end
			optimize_tree(w, math.max(within(0.35), treeUntil), log)
			assign_attributes()
			-- Support và cây đã đổi: điều kiện mới có thể bật được, support tốt nhất có thể khác.
			local more = detect_conditions(UPTIME.mode(req))
			apply_conditions(more)
			conditions = more
			KIT.cycle(req)
			-- Cây đã cho chỉ số nào thì đồ chuyển sang chỗ còn thiếu.
			optimize_gear(w, req, gear, math.huge)
			assign_attributes()
			optimize_supports(w, req.support_pool, math.huge, log)
			USAGE.drop(build.skillsTab.socketGroupList[1])
			assign_attributes()
			FUEL.hush(false)
			if gem_of(req.gems[1]).grantedEffect.id == MINION.SPARK.skill then KIT.sparks(w, req, combo) end
			drop_uncastable(combo)
			FUEL.hush(true)
			KIT.cycle(req)
			items, uniques = gear_list(w, req, gear), unique_tips(w, req)
			FUEL.hush(false)
		end
		setmetatable(items, { __jsontype = "array" })
		setmetatable(uniques, { __jsontype = "array" })
		-- Số bầy đo với quái thường như `runeglass_lab_calc`, để so được với build đã lưu.
		PACK.on = true
		req.openers = {}
		for _, x in ipairs(combo) do if x.role == "opener" then table.insert(req.openers, x.id) end end
		KIT.settle(req)
		return {
			items = items, uniques = uniques,
			can_ambush = untried or false, weapon = req.weapon, part = req.part, minions = MINION.round(), nodes = allocated_nodes(), gems = main_gems(), auras = auras, combo = combo,
			conditions = conditions, before = before, after = lab_stats(), log = lines, seconds = os.clock() - start,
		}
	end)
end

-- Build đã lưu có support thêm điều kiện dùng (`USAGE.kind`): thay đúng các viên đó bằng viên PoB chấm cao nhất cho build, mọi thứ khác giữ
-- nguyên. {…PobRequest có kit, weight, support_pool} -> {held: tên các viên đã thay, gems: danh sách gem mới, without: danh sách gem khi chỉ bỏ ra, không thay}. Không có viên nào thì `held` trống.
function runeglass_lab_swap(json)
	return runeglass_lab_run(json, function(req)
		local w = math.min(1, math.max(0, tonumber(req.weight) or 0.5))
		lab_load(req)
		local held, without = setmetatable({ unpack(USAGE.held) }, { __jsontype = "array" }), {}
		if #held > 0 then
			for _, g in ipairs(build.skillsTab.socketGroupList[1].gemList) do if not g.rgHeld then without[#without + 1] = g.gemData.gameId end end
			FUEL.hush(true)
			apply_conditions(detect_conditions(UPTIME.mode(req)))
			KIT.cycle(req)
			attributeSlack = 0
			optimize_supports(w, req.support_pool, math.huge, function() end, nil, nil, true)
			USAGE.drop(build.skillsTab.socketGroupList[1])
		end
		return { held = held, gems = main_gems(), without = setmetatable(without, { __jsontype = "array" }) }
	end)
end

-- Các bản dựng cho cùng một chỗ, theo luật của Cố vấn: {marks} (`LabStats.mark`) -> {keep = vị trí các bản còn lại, từ 0, least}.
function runeglass_lab_pick(json)
	local marks = dkjson.decode(json)
	for _, m in ipairs(marks) do
		-- JSON không có số vô cực: hệ miễn nhiễm về đây là trống.
		for _, k in ipairs(RESULT.HITS) do m[k] = m[k] or math.huge end
		m.hit = m.hit or math.huge
		-- Không đỡ đòn bằng Mana, hoặc đủ Mana, thì trống.
		if m.dry then for _, k in ipairs(RESULT.HITS) do m.dry[k] = m.dry[k] or math.huge end end
	end
	local keep = setmetatable({}, { __jsontype = "array" })
	for n, i in ipairs(JUDGE.pick(marks)) do keep[n] = i - 1 end
	return dkjson.encode({ keep = keep, least = JUDGE.UP.swap })
end

-- ===== Cố vấn: xem build người chơi đang dùng, thử từng thay đổi và giữ thay đổi có ích =====

-- Hai mục tiêu cách nhau dưới mức này thì coi như món đang mặc đã ổn.
-- Đi theo guide: nêu tối đa chừng này đoạn passive một lần xem, phần còn lại màn hình ghi số điểm.
-- giả định: guide_steps
local TREE_STEPS = 8

-- Jewel và rune của người chơi (cố vấn và "Hợp build?").
local FLASK
local SOCKET = {
	-- giả định: socket_gain
	JEWEL_GAIN = 0.02, RUNE_GAIN = 0.01, OTHERS = 3,
	SLOTS = { "Weapon 1", "Weapon 2", "Helmet", "Body Armour", "Gloves", "Boots" },
}

-- Món này phải làm một kết quả tăng từ mức nào mới đáng đổi.
function SOCKET.least(item)
	return item.base.type == "Jewel" and JUDGE.UP.jewel or JUDGE.UP.gear
end

-- Ổ jewel đã cộng trên cây, theo tên ô của PoB ("Jewel 1234").
function SOCKET.jewels()
	local out = {}
	for _, slot in ipairs(build.itemsTab.orderedSlots) do
		if slot.nodeId and build.spec.allocNodes[slot.nodeId] and not slot.inactive then out[#out + 1] = slot.slotName end
	end
	return out
end

-- Notable gần ổ jewel nhất, để người chơi biết là ổ nào.
function SOCKET.place(name)
	local slot = build.itemsTab.slots[name]
	local at = slot and slot.nodeId and build.spec.nodes[slot.nodeId]
	if not at or not at.x then return nil end
	local best, dist
	for _, n in pairs(build.spec.nodes) do
		if n.type == "Notable" and not n.ascendancyName and n.x then
			local d = (n.x - at.x) ^ 2 + (n.y - at.y) ^ 2
			if not dist or d < dist or (d == dist and n.dn < best) then best, dist = n.dn, d end
		end
	end
	return best
end

-- Bản sao của món đồ với các rune này; ô không có rune là "None".
function SOCKET.with(raw, runes)
	local item = new("Item"):Item(raw)
	item.itemSocketCount, item.sockets, item.runes = #runes, {}, {}
	for i, name in ipairs(runes) do item.sockets[i], item.runes[i] = { group = i }, name end
	item:UpdateRunes()
	item:BuildAndParseRaw()
	return item
end

-- Phần của rune có tác dụng trên món này (một rune cho mỗi loại đồ một dòng riêng).
function SOCKET.effects(item, rune)
	local broad, specific = item:GetSocketedAugmentTypes()
	local out = {}
	for typ, mod in pairs(data.itemMods.Runes[rune] or {}) do
		if typ == broad or typ == specific or (mod.type == "SoulCore" and item.socketedSoulCoreTypes[typ]) then out[#out + 1] = mod end
	end
	return out
end

-- Tên dùng để đếm giới hạn: vài nhóm rune chung một giới hạn.
function SOCKET.id(rune)
	for _, mod in pairs(data.itemMods.Runes[rune] or {}) do if mod.limitId then return mod.limitId end end
	return rune
end

-- Chọn rune cho món đang ở ô `name`. `used`: số rune có giới hạn đang dùng trên cả build.
-- nil khi rune đang gắn đã tốt (build của người chơi: khi không cách gắn nào đạt luật `JUDGE`), hoặc món không có ô rune. `empty_only`: chỉ gắn vào ổ đang trống, không mở thêm ổ.
function SOCKET.runes(name, w, used, empty_only)
	local itemsTab = build.itemsTab
	local item = itemsTab.items[itemsTab.slots[name].selItemId]
	if not item or not item.base.socketLimit then return nil end
	local fixed = item.corrupted or item.sanctified or item.mirrored
	local have = item.itemSocketCount
	-- Artificer's Orb mở tới mức thường; hai ô cuối của giới hạn chỉ có khi corrupt hoặc món đặc biệt.
	local count = (fixed or empty_only) and have or math.max(have, item.base.socketLimit - 2)
	if count == 0 then return nil end
	local raw = item:BuildRaw()
	local now, locked, unknown = {}, {}, setmetatable({}, { __jsontype = "array" })
	for i = 1, count do
		now[i] = item.runes[i] or "None"
		if empty_only and now[i] ~= "None" then locked[i] = true end
		for _, mod in ipairs(SOCKET.effects(item, now[i])) do
			-- Rune gắn chết (socket-bound) không thay được.
			if mod.isSocketBound then locked[i] = true end
			for _, l in ipairs(mod) do
				-- PoB không hiểu rune này thì không biết mất gì khi thay: giữ nguyên.
				if not understood(l) and not locked[i] then
					locked[i] = true
					unknown[#unknown + 1] = now[i]
				end
			end
		end
	end
	local pool, limit = {}, {}
	for _, rune in ipairs(sorted_keys(data.itemMods.Runes)) do
		local ok, any = true, false
		for _, mod in ipairs(SOCKET.effects(item, rune)) do
			any = true
			limit[SOCKET.id(rune)] = mod.limit
			-- Rune gắn chết đi kèm món đồ hoặc phải phá unique mới có, không phải thứ mua về gắn.
			if mod.isSocketBound or num(mod.levelReq) > math.min(build.characterLevel, GEAR.now.rune) or (fixed and not mod.canSocketInCorruptedSanctified)
				or (item.rarity == "UNIQUE" and not mod.canSocketInUniqueItems) then ok = false end
		end
		if ok and any then pool[#pool + 1] = rune end
	end
	local calcFunc, base = build.calcsTab:GetMiscCalculator()
	local steer = playing and { ref = JUDGE.ref or JUDGE.mark(base), least = JUDGE.UP.rune }
	-- Điểm để dò; điểm gộp, và có đạt luật không.
	local function score(list)
		local ok, o = pcall(function() return calcFunc({ repSlotName = name, repItem = SOCKET.with(raw, list) }) end)
		if not ok then return -math.huge, -math.huge, false end
		local held = JUDGE.steer
		JUDGE.steer = steer or nil
		local v, plain = JUDGE.value(o, w), objective(o, w)
		JUDGE.steer = held
		if v ~= v or v == math.huge then return -math.huge, -math.huge, false end
		return v, plain, steer and JUDGE.call(steer.ref, JUDGE.mark(o), steer.least) == "better"
	end
	local was = objective(base, w)
	local function copy(l) return { unpack(l) } end
	local function room(list, i, rune)
		local id = SOCKET.id(rune)
		if not limit[id] then return true end
		local n = used[id] or 0
		for j = 1, count do
			if j ~= i and SOCKET.id(list[j]) == id then n = n + 1 end
			if SOCKET.id(now[j]) == id then n = n - 1 end
		end
		return n < limit[id]
	end
	-- Rune đang gắn có thể thấp hơn mốc đã đạt, nên cũng chấm bằng `score`.
	local best, bestV, first = copy(now), steer and score(now) or was, {}
	local short = pool
	for round = 1, 2 do
		local moved = false
		for i = 1, count do
			if not locked[i] then
				local tried = {}
				for _, rune in ipairs(short) do
					if rune ~= best[i] and room(best, i, rune) then
						local list = copy(best)
						list[i] = rune
						local v = score(list)
						tried[#tried + 1] = { rune = rune, v = v, list = list }
					end
				end
				table.sort(tried, function(x, y) return x.v > y.v or (x.v == y.v and x.rune < y.rune) end)
				if short == pool then
					-- Các vòng sau chỉ thử lại những rune đứng đầu.
					first, short = tried, {}
					for k = 1, math.min(12, #tried) do short[k] = tried[k].rune end
				end
				if tried[1] and tried[1].v > bestV + 0.0005 then best, bestV, moved = tried[1].list, tried[1].v, true end
			end
		end
		if not moved then break end
	end
	local _, plain, fine = score(best)
	local gain = plain - was
	if steer and not fine or not steer and gain < SOCKET.RUNE_GAIN then return nil, unknown end
	-- Rune khác gần bằng, để chọn theo giá: gắn cùng một loại vào mọi ô được đổi.
	local others = setmetatable({}, { __jsontype = "array" })
	for _, t in ipairs(first) do
		if #others == SOCKET.OTHERS then break end
		local taken, list, fits = false, copy(best), true
		for i = 1, count do
			if best[i] == t.rune then taken = true end
			if best[i] ~= now[i] then
				if not room(list, i, t.rune) then fits = false end
				list[i] = t.rune
			end
		end
		if not taken and fits then
			local _, v, right = score(list)
			if steer and right or not steer and v - was >= SOCKET.RUNE_GAIN then others[#others + 1] = { name = t.rune, gain = v - was } end
		end
	end
	table.sort(others, function(x, y) return x.gain > y.gain or (x.gain == y.gain and x.name < y.name) end)
	local lines = setmetatable({}, { __jsontype = "array" })
	local fresh = SOCKET.with(raw, best)
	for _, l in ipairs(fresh.runeModLines) do if not l.bonded then lines[#lines + 1] = l.line end end
	local function array(t) return setmetatable(t, { __jsontype = "array" }) end
	return {
		slot = name, item = item.name, add_sockets = count - have, now = array(now), runes = array(best), lines = lines,
		gain = gain, others = others,
	}, unknown, fresh
end

-- ===== Flask và charm =====
-- PoB chỉ cho lượng hồi, số charge và build đang miễn nhiễm gì; nó không đo được uống flask hay charm chặn đóng băng
-- giúp build bao nhiêu. Nên phần này chấm bằng quy tắc viết rõ ở đây, cố vấn và "Hợp build?" cùng dùng.
FLASK = {
	-- giả định: flask_gain
	MIN_GAIN = 0.1,
	-- Dòng có mặt trái (rút máu hoặc mana) hoặc lo cho đệ tử: không tự đề nghị.
	SKIP = { FlaskExtraLifeCostsMana = true, FlaskExtraManaCostsLife = true, FlaskHealsMinions = true },
	-- Mức cần khi build chưa miễn nhiễm. Mất điều khiển đứng đầu, rồi tới sát thương theo thời gian.
	NEED = {
		["Thawing Charm"] = { avoid = "FreezeAvoidChance", need = 1 },
		["Stone Charm"] = { avoid = "StunAvoidChance", need = 0.9 },
		["Staunching Charm"] = { avoid = "BleedAvoidChance", need = 0.65 },
		["Silver Charm"] = { need = 0.6 },
		["Dousing Charm"] = { avoid = "IgniteAvoidChance", need = 0.5 },
		["Grounding Charm"] = { avoid = "ShockAvoidChance", need = 0.5 },
		["Antidote Charm"] = { avoid = "PoisonAvoidChance", need = 0.45 },
		["Cleansing Charm"] = { avoid = "CurseAvoidChance", need = 0.3 },
		["Ruby Charm"] = { resist = "FireResist", need = 0.55 },
		["Sapphire Charm"] = { resist = "ColdResist", need = 0.55 },
		["Topaz Charm"] = { resist = "LightningResist", need = 0.55 },
		["Amethyst Charm"] = { resist = "ChaosResist", need = 0.4 },
		["Golden Charm"] = { need = 0.05 },
	},
}

-- Chỉ số của build khi không charm hay flask nào đang chạy: charm bật sẵn trong PoB làm build trông như đã miễn nhiễm.
function FLASK.bare()
	local on = {}
	for _, slot in ipairs(build.itemsTab.orderedSlots) do
		if slot.slotName:match("^Flask %d") or slot.slotName:match("^Charm %d") then
			if slot.active then on[#on + 1] = slot end
			slot.active = false
		end
	end
	if #on == 0 then return build.calcsTab.mainOutput end
	rebuild()
	local o = build.calcsTab.mainOutput
	for _, slot in ipairs(on) do slot.active = true end
	rebuild()
	return o
end

-- Dùng được mấy lần, cùng cách đếm với `DRINK`: đánh boss (một trận, không tính charge từ giết quái) và chạy map (cũng chừng đó giây, có tính).
-- `value`: số để chấm, pha hai số theo phần dọn quái của hướng build như `AIM.offence`.
function FLASK.uses(r, o)
	if not o.MapPacks then o.MapPacks = RESULT.packs(o) end
	local boss = math.max(0.1, DRINK.uses(r, DRINK.FIGHT))
	local map = math.max(0.1, DRINK.uses(r, DRINK.FIGHT, DRINK.kills(o.MapPacks)))
	local c = aim and aim.clear or 0
	return { uses = boss, map = map, value = boss ^ (1 - c) * map ^ c }
end

-- Dùng khi chấm flask mà không theo build nào.
FLASK.NOBODY = { Sum = function() return 0 end, More = function() return 1 end }

-- Một lần uống hồi được gì: {pool, total, first (trong giây đầu), uses}. nil khi build không có máu hay mana để hồi. Lượng hồi là số ghi
-- trên flask, chưa nhân thắt lưng và passive (nhân vào thì flask nào cũng như nhau); số lần uống thì tính cả.
function FLASK.heal(item, o, db)
	local key = item.base.flask.life and "life" or "mana"
	local pool = key == "life" and num(o.Life) or num(o.Mana)
	if pool <= 1 then return nil end
	local d = item.flaskData
	local more = DRINK.low(item)
	local now, slow = num(d[key .. "Instant"]) * more, num(d[key .. "Gradual"]) * more
	local times = FLASK.uses(DRINK.read(db or build.calcsTab.mainEnv.player.modDB, o, item), o)
	return {
		pool = key, total = now + slow, first = now + slow / math.max(1, num(d.duration)), uses = times.uses, map = times.map, value = times.value,
		full = pool,
	}
end

function FLASK.flask(item, o, db)
	local h = item and item.base and item.base.flask and FLASK.heal(item, o, db)
	if not h then return 0 end
	-- Hồi quá đầy thì thừa.
	local first, total = math.min(h.first, h.full), math.min(h.total, h.full)
	-- giả định: flask_score
	return 0.45 * math.log(first + 1) + 0.3 * math.log(total + 1) + 0.25 * math.log(h.value)
end

-- Build cần loại charm này tới đâu, và vì sao: "immune" (đã miễn nhiễm), "capped" (kháng đã đủ), "resist", "open".
function FLASK.need(base, o)
	local n = FLASK.NEED[base]
	if not n then return 0.2, "open" end
	if n.resist then
		local lack = 75 - num(o[n.resist])
		if n.resist == "ChaosResist" and num(o.ChaosMaximumHitTaken) == math.huge then return 0, "immune" end
		if lack <= 0 then return 0.05, "capped", num(o[n.resist]) end
		return n.need * math.min(1, 0.4 + lack / 60), "resist", num(o[n.resist])
	end
	local avoid = n.avoid and num(o[n.avoid]) or 0
	if avoid >= 100 then return 0, "immune" end
	return n.need * (1 - avoid / 100), "open", avoid
end

function FLASK.charm(item, o)
	local need, why, now = FLASK.need(item.baseName, o)
	local d, life = item.charmData, math.max(1, num(o.Life) + num(o.EnergyShield))
	-- giả định: charm_score
	local more = d.gainMod * (1 + d.gainInc / 100)
	local uses = FLASK.uses({ max = d.chargesMax, used = d.chargesUsed, gain = d.gainBase * more, more = more, skip = 0, duration = d.duration }, o)
	local extra = 0.2 * math.log(uses.value / 2) + 0.2 * math.log(math.max(0.1, d.duration) / item.base.charm.duration)
	for _, l in ipairs(item.explicitModLines) do
		local heal = tonumber(l.line:match("Recover ([%d%.]+) Life when Used") or l.line:match("Also grants ([%d%.]+) Guard"))
		local mana = tonumber(l.line:match("Recover ([%d%.]+) Mana when Used"))
		if heal then extra = extra + 0.5 * math.min(1, heal / life) end
		if mana then extra = extra + 0.05 * math.min(1, mana / math.max(1, num(o.Mana))) end
	end
	return math.max(0, need * (1 + extra)), why, now, { uses = uses.uses, map = uses.map }
end

-- Điểm của cả bộ charm. Hai charm cùng loại chạy cùng lúc nên chỉ tính một.
function FLASK.set(charms, o)
	local best = {}
	for _, item in pairs(charms) do
		best[item.baseName] = math.max(best[item.baseName] or 0, (FLASK.charm(item, o)))
	end
	local sum = 0
	for _, v in pairs(best) do sum = sum + v end
	return sum
end

function FLASK.worn(slot)
	local s = build.itemsTab.slots[slot]
	return s and build.itemsTab.items[s.selItemId]
end

function FLASK.charms(o)
	local out, limit = {}, math.min(6, num(o.CharmLimit))
	-- Ô charm từ quest có thể không có trong PoB: charm đang mang là bằng chứng có ô.
	for i = 1, 6 do
		out[i] = FLASK.worn("Charm " .. i)
		if out[i] then limit = math.max(limit, i) end
	end
	return out, limit
end

-- Món tốt nhất của một base: tối đa một prefix và một suffix.
function FLASK.best(key, value, level)
	local best, bestV, bestItem
	local kinds = { Prefix = { false }, Suffix = { false } }
	for _, a in ipairs(affix_pool(data.itemBases[key], level)) do
		if not FLASK.SKIP[a.group] then table.insert(kinds[a.kind], a) end
	end
	for _, p in ipairs(kinds.Prefix) do
		for _, x in ipairs(kinds.Suffix) do
			local list = {}
			if p then list[#list + 1] = p end
			if x then list[#list + 1] = x end
			local piece = new_piece(key, list)
			local item = piece_item(piece, level)
			local v = item and value(item) or -1
			if not best or v > bestV + 1e-9 then best, bestV, bestItem = piece, v, item end
		end
	end
	return best, bestV, bestItem
end

function FLASK.bases(typ, sub, level)
	local out = {}
	for _, key in ipairs(sorted_keys(data.itemBases)) do
		local b = data.itemBases[key]
		if b.type == typ and (b.subType == sub) and not b.hidden and num(b.req and b.req.level) <= level then out[#out + 1] = key end
	end
	return out
end

-- Flask và charm nên có. Trả về {limit, picks, kept}.
function FLASK.advise(level)
	local o = FLASK.bare()
	local picks, kept = setmetatable({}, { __jsontype = "array" }), setmetatable({}, { __jsontype = "array" })
	local function pick(slot, piece, kind, cur, gain, more)
		more.slot, more.base, more.implicit, more.mods = slot, piece.base, setmetatable(piece.implicit, { __jsontype = "array" }), setmetatable(piece.mods, { __jsontype = "array" })
		more.kind, more.gain, more.dps_gain, more.hit_gain, more.replaces = kind, gain, 0, 0, cur and cur.name or nil
		picks[#picks + 1] = more
	end
	for i, sub in ipairs({ "Life", "Mana" }) do
		local slot = "Flask " .. i
		local cur = FLASK.worn(slot)
		local was = FLASK.flask(cur, o)
		local best, bestV, bestItem
		for _, key in ipairs(FLASK.bases("Flask", sub, level)) do
			local p, v, item = FLASK.best(key, function(x) return FLASK.flask(x, o) end, level)
			if p and v > (bestV or 0) then best, bestV, bestItem = p, v, item end
		end
		if best and not (cur and cur.rarity == "UNIQUE") and bestV - was >= FLASK.MIN_GAIN then
			pick(slot, best, sub .. " Flask", cur, bestV - was, { why = "flask", now = cur and FLASK.heal(cur, o) or nil, new = FLASK.heal(bestItem, o) })
		elseif cur then
			kept[#kept + 1] = { slot = slot, item = cur.name, why = cur.rarity == "UNIQUE" and "unique" or best and "fine" or "useless" }
		end
	end
	local worn, limit = FLASK.charms(o)
	local pool = {}
	for _, key in ipairs(limit > 0 and FLASK.bases("Charm", nil, level) or {}) do
		local p, _, item = FLASK.best(key, function(x) return (FLASK.charm(x, o)) end, level)
		if p then pool[#pool + 1] = { piece = p, item = item } end
	end
	local set, changed = {}, {}
	for i, item in pairs(worn) do set[i] = item end
	for _ = 1, limit do
		local was, best = FLASK.set(set, o), nil
		for i = 1, limit do
			if not changed[i] and not (worn[i] and worn[i].rarity == "UNIQUE") then
				local old = set[i]
				for _, c in ipairs(pool) do
					set[i] = c.item
					local gain = FLASK.set(set, o) - was
					if gain >= FLASK.MIN_GAIN and (not best or gain > best.gain + 1e-9) then best = { i = i, c = c, gain = gain } end
				end
				set[i] = old
			end
		end
		if not best then break end
		set[best.i], changed[best.i] = best.c.item, true
		local _, why, now, times = FLASK.charm(best.c.item, o)
		pick("Charm " .. best.i, best.c.piece, "Charm", worn[best.i], best.gain, { why = why, value = now, times = times })
	end
	for i = 1, limit do
		if worn[i] and not changed[i] then
			local _, why = FLASK.charm(worn[i], o)
			kept[#kept + 1] = { slot = "Charm " .. i, item = worn[i].name, why = worn[i].rarity == "UNIQUE" and "unique" or why == "immune" and "immune" or "fine" }
		end
	end
	return { charm_slots = limit, picks = picks, kept = kept }
end

-- "Hợp build?" cho flask và charm: từng ô mặc được, cùng cách chấm ở trên.
function FLASK.fit(item)
	local o = FLASK.bare()
	local slots = {}
	if item.base.flask then
		local slot = item.base.flask.life and "Flask 1" or "Flask 2"
		local cur = FLASK.worn(slot)
		local was = FLASK.flask(cur, o)
		local new = FLASK.heal(item, o)
		slots[1] = {
			slot = slot, equipped = cur and cur.name or nil, value = function(x) return FLASK.flask(x, o) - was end,
			rule = { why = not new and "useless" or item.rarity == "UNIQUE" and "unique" or "flask", now = cur and FLASK.heal(cur, o) or nil, new = new },
		}
		return slots
	end
	local worn, limit = FLASK.charms(o)
	local was = FLASK.set(worn, o)
	local _, why, now, times = FLASK.charm(item, o)
	for i = 1, limit do
		local set, dup = {}, false
		for k, x in pairs(worn) do
			set[k] = x
			if k ~= i and x.baseName == item.baseName then dup = true end
		end
		slots[#slots + 1] = {
			slot = "Charm " .. i, equipped = worn[i] and worn[i].name or nil,
			value = function(x)
				set[i] = x
				return FLASK.set(set, o) - was
			end,
			rule = { why = dup and "dup" or item.rarity == "UNIQUE" and "unique" or why, value = now, times = times },
		}
	end
	return slots
end

-- ===== Thứ trong build không chạy, hoặc chống lại nhau =====
-- PoB không báo những chỗ này: nó chỉ cho ra 0. Nghĩa của từng cơ chế lấy từ chữ trong game (docs/POE2_MECHANICS.md).
local CHECK = {}
local player_snapshot

-- Gọi `see(dòng, tên)` với mọi dòng của node đã cộng và đồ đang mặc. `tên` chỉ có với đồ.
local function each_line(see, nodes)
	for _, node in pairs(nodes or build.spec.allocNodes) do for _, l in ipairs(node.sd or {}) do see(l) end end
	for _, slot in ipairs(build.itemsTab.orderedSlots) do
		local item = build.itemsTab.items[slot.selItemId]
		if item and not slot.inactive and (not slot.nodeId or build.spec.allocNodes[slot.nodeId]) then
			for _, list in ipairs({ item.enchantModLines or {}, item.runeModLines or {}, item.implicitModLines or {}, item.explicitModLines or {} }) do
				for _, l in ipairs(list) do if item:CheckModLineVariant(l) then see(l.line, item.name, slot.slotName, l) end end
			end
		end
	end
end

-- ===== Giả định trong số đo =====
-- Thứ phụ thuộc cách chơi mà chưa ai đo được trong trận: số đo phải chọn một mức, và app phải nói đã chọn mức nào.
-- Mọi nơi hiện số của build (cố vấn, "Hợp build?", tab Tạo build) đều lấy từ đây (`pobengine::advise::Assumes`).
ASSUME = {
	-- Giới hạn Shade mặc định của game (KeywordPopups.lua, mục Shade).
	SHADES = 3,
	-- Purple Flame kéo dài bao lâu (giây). nguồn: codex/keywords.json, từ khoá FlamesOfChayula (có test giữ khớp)
	FLAME_SECONDS = 8,
	-- Mức chung khi chưa biết đang đánh boss nào: trung bình kháng Fire, Cold, Lightning của các boss trong
	-- crates/buildgen/data/codex/bosses.json (có test giữ khớp). PoB đặt 30% cho boss thường, 50% cho Pinnacle và Uber, không có nguồn
	-- từ game; không boss nào trong file quá 45%. Chưa kiểm trong game.
	BOSS_RESIST = 11,
	RESISTS = { fire = "enemyFireResist", cold = "enemyColdResist", lightning = "enemyLightningResist", chaos = "enemyChaosResist" },
	-- Boss người chơi chọn ({name, resist = {fire, cold, lightning, chaos}}), chỉ có trong lúc chạy `ASSUME.against`.
	-- Không có `resist` là từ điển chưa đủ số kháng của boss đó.
	enemy = nil,
	-- Mức chung đang thử khi `TRUST` đo lại; nil là `BOSS_RESIST`.
	try = nil,
	-- true: bỏ mọi mức app đặt, để đo theo mức mặc định của PoB.
	raw = false,
	-- Phạt kháng Fire, Cold, Lightning của người chơi: {từ khu level, %}. nguồn: codex/formulas.json, resist_penalty_by_area_level
	-- (có test giữ khớp).
	PENALTY = { { 1, 0 }, { 16, -10 }, { 33, -20 }, { 45, -30 }, { 54, -40 }, { 60, -50 }, { 65, -60 } },
	-- Khu level này nằm ở cuối một Act: tính theo level hay theo Act ra hai mức khác nhau, chưa biết bên nào đúng.
	-- nguồn: docs/game/CONG_THUC.md, mục Kháng
	PENALTY_UNSURE = { [45] = true, [46] = true, [60] = true },
	-- Mức PoB dùng khi không ai chọn. PoB không ghi mức này vào file, nên thấy nó thì không biết là chọn hay mặc định.
	-- nguồn: Path of Building PoE2 0.28.1, `resistancePenalty` trong Modules/ConfigOptions.lua
	PENALTY_DEFAULT = -60,
}

-- Mức phạt kháng ở khu level `area`, và vị trí của nó trong `ASSUME.PENALTY`.
function ASSUME.penalty_at(area)
	local at = 1
	for i, step in ipairs(ASSUME.PENALTY) do if area >= step[1] then at = i end end
	return ASSUME.PENALTY[at][2], at
end

-- Mức phạt dùng để tính: số người chơi đã chọn trong PoB, không thì theo khu.
-- File build không ghi đang ở khu nào, nên coi khu cùng level với nhân vật. giả định: area_by_level
function ASSUME.player_penalty(input, level)
	local chosen, ours = input.resistancePenalty, ASSUME.penalty_at(level)
	-- Build app dựng ghi sẵn đúng mức của khu (`ASSUME.config_xml`): đó không phải số người chơi chọn.
	if chosen and chosen ~= ASSUME.PENALTY_DEFAULT and chosen ~= ours then return chosen, true end
	return ours, false
end

-- Để nói cho người chơi: {level, value, unsure (mức nếu tính theo Act), next_level, next}. nil: đã tới mức cuối, hoặc người chơi tự chọn.
function ASSUME.penalty(input, level)
	local value, chosen = ASSUME.player_penalty(input, level)
	local _, at = ASSUME.penalty_at(level)
	local after = ASSUME.PENALTY[at + 1]
	if chosen or not after then return nil end
	return {
		level = level, value = value, next_level = after[1], next = after[2],
		unsure = ASSUME.PENALTY_UNSURE[level] and ASSUME.PENALTY[at - 1][2] or nil,
	}
end

function ASSUME.penalty_now()
	return ASSUME.penalty(build.configTab.input, build.characterLevel)
end

-- Kháng app đặt cho một hệ khi người chơi chưa tự nhập. nil: để PoB tự đặt. `kind` là loại kẻ địch đang chọn trong PoB.
function ASSUME.enemy_resist(kind, boss, element)
	if boss and boss.resist then return boss.resist[element] end
	if kind == "None" or element == "chaos" then return nil end
	return ASSUME.try or ASSUME.BOSS_RESIST
end

-- Các hệ người chơi tự nhập kháng trong PoB. Build app dựng ghi sẵn cả ba hệ ở mức chung (`ASSUME.config_xml`), đó không phải số tự nhập.
function ASSUME.typed(input)
	local out, ours = {}, true
	for element, var in pairs(ASSUME.RESISTS) do
		out[element] = input[var] ~= nil or nil
		if element ~= "chaos" and input[var] ~= ASSUME.BOSS_RESIST then ours = false end
	end
	if ours then out.fire, out.cold, out.lightning = nil, nil, nil end
	return out
end

-- Mọi lần PoB dựng lại cấu hình đều đi qua đây. Số người chơi nhập được giữ nguyên, và số app đặt không lọt vào build đã lưu.
function ASSUME.install()
	local class = common.classes.ConfigTab
	local original = class.BuildModList
	class.BuildModList = function(self, ...)
		local input = self.configSets[self.activeConfigSetId].input
		local typed, before = ASSUME.typed(input), {}
		for element, var in pairs(ASSUME.RESISTS) do
			before[var] = input[var]
			if not typed[element] then
				input[var] = not ASSUME.raw and ASSUME.enemy_resist(input.enemyIsBoss or "Pinnacle", ASSUME.enemy, element) or nil
			end
		end
		local r = original(self, ...)
		for _, var in pairs(ASSUME.RESISTS) do input[var] = before[var] end
		return r
	end
	-- PoB chỉ đọc mức phạt kháng lúc bắt đầu một lần tính. Đặt đúng lúc đó rồi trả lại, để số app đặt không lọt vào build đã lưu.
	local calcs = require("Modules.CalcBase")
	local initEnv = calcs.initEnv
	calcs.initEnv = function(b, ...)
		local input = b.configTab.input
		local before = input.resistancePenalty
		input.resistancePenalty = ASSUME.player_penalty(input, b.characterLevel)
		local out = { pcall(initEnv, b, ...) }
		input.resistancePenalty = before
		if not out[1] then error(out[2], 0) end
		return unpack(out, 2, table.maxn(out))
	end
end

-- Chạy `body` với boss người chơi chọn (nil: chưa chọn), rồi trả về mức chung. `body` phải tự nạp build.
function ASSUME.against(boss, body)
	ASSUME.enemy = boss
	local ok, r = pcall(body)
	ASSUME.enemy, ASSUME.raw = nil, false
	if not ok then
		-- Build có thể đang dừng giữa lúc đo ở mức khác: lần sau phải nạp lại.
		loadedXml = nil
		error(r, 0)
	end
	return r
end

-- Build do app dựng ghi sẵn mức kháng của boss và mức phạt kháng, để mở trong PoB vẫn ra cùng số.
function ASSUME.config_xml(level)
	local parts = { '<Config activeConfigSet="1"><ConfigSet id="1">' }
	for _, element in ipairs({ "fire", "cold", "lightning" }) do
		parts[#parts + 1] = string.format('<Input name="%s" number="%d"/>', ASSUME.RESISTS[element], ASSUME.BOSS_RESIST)
	end
	local penalty = ASSUME.penalty_at(level)
	if penalty ~= ASSUME.PENALTY_DEFAULT then parts[#parts + 1] = string.format('<Input name="resistancePenalty" number="%d"/>', penalty) end
	parts[#parts + 1] = "</ConfigSet></Config>\n"
	return table.concat(parts)
end

-- Kháng của boss đang tính, và DPS nếu dùng mức mặc định của PoB. Chưa chọn boss mà hai số như nhau thì không có gì để nói.
function ASSUME.boss(read)
	local config, boss = build.configTab, ASSUME.enemy
	local input = config.configSets[config.activeConfigSetId].input
	local kind, typed = input.enemyIsBoss or "Pinnacle", ASSUME.typed(input)
	-- Tự nhập một hệ thì hệ còn lại vẫn theo mức của app: chỉ khi nhập đủ ba hệ mới không còn giả định.
	if not boss and (kind == "None" or typed.fire and typed.cold and typed.lightning) then return nil end
	local dps = read(build.calcsTab.mainOutput)
	ASSUME.raw = true
	local ok, pob = pcall(function() return read((UPTIME.output())) end)
	-- Lỗi cũng phải trả về mức của app, không thì mọi lần tính sau dùng kháng mặc định của PoB.
	ASSUME.raw = false
	if not ok then error(pob, 0) end
	local default = num(config.configSets[config.activeConfigSetId].placeholder.enemyFireResist)
	UPTIME.back()
	if not boss and (dps <= 0 or math.abs(pob - dps) < 0.01 * dps) then return nil end
	local mine = setmetatable({}, { __jsontype = "array" })
	for _, element in ipairs({ "fire", "cold", "lightning", "chaos" }) do
		if typed[element] then mine[#mine + 1] = element end
	end
	return {
		resist = ASSUME.BOSS_RESIST, dps = dps, pob = pob, pob_resist = default, standard = kind == "Boss", typed = mine,
		chosen = boss and { name = boss.name, resist = boss.resist } or nil,
	}
end

-- Purple Flame của Into the Breach: PoB coi như luôn đủ 10 khi người chơi chưa tự nhập số khác.
function ASSUME.flames(read)
	local config, skill = build.configTab, nil
	each_gem(function(gem) if gem.name == "Into the Breach" then skill = gem.name end end)
	local count = config.input.purpleFlameStacks
	if not skill or num(count) <= 0 then return nil end
	local dps = read(build.calcsTab.mainOutput)
	config.input.purpleFlameStacks = 0
	local without = read((UPTIME.output()))
	config.input.purpleFlameStacks = count
	UPTIME.back()
	-- Support đổi ngọn lửa sang màu khác thì Purple Flame không có tác dụng gì.
	if without >= 0.999 * dps then return nil end
	-- giả định: flames_full
	return { skill = skill, count = math.min(10, count), dps = dps, without = without, kept = ASSUME.flames_kept() }
end

-- Phần trăm thêm Remnant từ cây và đồ: cơ hội tạo thêm một Remnant, và cơ hội nhặt một được tính là hai (nhóm affix
-- RemnantGrantEffectTwiceChance). nguồn: codex/passives.json, affixes.json, runes.json
function ASSUME.remnants()
	local create, twice = 0, 0
	each_line(function(l, _, _, mod)
		-- Dòng trên món đồ có thể còn ghi khoảng, ví dụ (10-20)%.
		if mod and l:find("additional Remnant", 1, true) then l = itemLib.applyRange(l, mod.range or 0.5, mod.valueScalar or 1) end
		create = create + (tonumber(l:match("^([%d%.]+)%% chance to create an additional Remnant$")) or 0)
		twice = twice + (tonumber(l:match("^([%d%.]+)%% chance for Remnants you pick up to count as picking up an additional Remnant$")) or 0)
	-- Danh sách node lúc PoB tính: có cả notable gắn lên dây chuyền (Remnant Attraction gắn được).
	end, build.calcsTab.mainEnv.allocNodes)
	return create, twice
end

-- Cứ `every` mili giây hiện một ngọn, mỗi ngọn có tác dụng FLAME_SECONDS giây, tối đa 10 ngọn. nguồn: codex/keywords.json, FlamesOfChayula
-- giả định: flame_expiry
function ASSUME.flames_held(every, create, twice)
	return math.min(10, ASSUME.FLAME_SECONDS * 1000 / every * (1 + create / 100) * (1 + twice / 100))
end

-- Trung bình giữ được mấy Purple Flame nếu nhặt hết ngay khi hiện và ngọn nào cũng màu tím. Cộng cơ hội thêm Remnant của support, cây và đồ.
function ASSUME.flames_kept()
	for _, active in ipairs(build.calcsTab.mainEnv.player.activeSkillList) do
		local e = active.activeEffect
		for _, set in ipairs(e.grantedEffect.statSets or {}) do
			local row = set.levels and (set.levels[e.level] or set.levels[1])
			for i, name in ipairs(set.stats or {}) do
				if name == "breach_flame_spawn_rate_ms" and row and num(row[i]) > 0 then
					local extra, twice = ASSUME.remnants()
					for _, support in ipairs(active.effectList) do
						for _, s in ipairs(support.grantedEffect.support and support.grantedEffect.statSets or {}) do
							for _, c in ipairs(s.constantStats or {}) do if c[1] == "chance_%_to_create_additional_remnant" then extra = extra + c[2] end end
						end
					end
					return ASSUME.flames_held(row[i], extra, twice)
				end
			end
		end
	end
	return nil
end

-- Shade lặp lại đòn Ambush: app chỉ tính số Shade do skill vào Stealth để lại, build có thể giữ được nhiều hơn.
-- `blocked`: support thêm điều kiện dùng nên app không cộng Shade nào.
function ASSUME.shades()
	local on = AMBUSH.on
	local left = on and on.shades or 0
	if left <= 0 then return nil end
	local env = build.calcsTab.mainEnv
	local counted, blocked = AMBUSH.echoes(env, on), AMBUSH.added_condition(env, on.inst)
	local limit = ASSUME.SHADES
	each_line(function(l) limit = limit + (tonumber(l:match("^%+(%d+) to Shade Limit$")) or 0) end)
	return { counted = counted, limit = limit, blocked = blocked }
end

-- Đường duy nhất vào Stealth là skill chưa chắc đưa vào Stealth (`AMBUSH.UNSURE`).
function ASSUME.stealth()
	return AMBUSH.on and AMBUSH.on.unsure and { skill = AMBUSH.on.skill } or nil
end

-- Darkness coi như đầy khi đánh Ambush, vì build có cách lấy từ quái bị Engulfed (`AMBUSH.fills`) mà chưa đo được mỗi giây được bao nhiêu.
-- `sure`: Darkness chắc chắn có mỗi lần (tự hồi, và nhận khi vào Stealth), `sure_hit`, `sure_dps`: đòn Ambush và DPS lên boss ở mức đó.
function ASSUME.darkness()
	local o = build.calcsTab.mainOutput
	-- giả định: darkness_full
	if not AMBUSH.on or num(o.AmbushHit) <= 0 or num(o.DarknessHeld) <= num(o.DarknessSure) then return nil end
	local sure = AMBUSH.dps({ AmbushHit = o.AmbushSureHit, Speed = o.Speed }, out_dps(o))
	return { by = AMBUSH.fills(build.calcsTab.mainEnv), full = o.DarknessHeld, sure = o.DarknessSure, hit = o.AmbushHit, sure_hit = o.AmbushSureHit, dps = AMBUSH.dps(o, out_dps(o)), sure_dps = sure }
end

-- Đủ Mana bao lâu, kèm số tính từ flask Mana đang đeo. nil khi skill không tốn Mana.
function ASSUME.mana()
	local m = MANA.read(build.calcsTab.mainOutput)
	return m.cost > 0 and m or nil
end

-- Skill tốn Life khi đánh: tốn, hồi, và phần thời gian trả nổi. nil khi không tốn.
function ASSUME.life()
	local l = LIFE.read(build.calcsTab.mainOutput)
	return l.cost > 0 and l or nil
end

-- Build có Mana đỡ đòn thay Life mà không uống flask thì thiếu Mana: đòn lớn nhất chịu được khi Mana đầy (số đang hiện) và khi Mana cạn.
function ASSUME.mana_full()
	local o = build.calcsTab.mainOutput
	-- giả định: mana_full. Mốc 0 là Mana không đỡ gì, mốc 1 là không uống flask vẫn đủ Mana.
	if MANA.shield(o) <= 0 or MANA.uptime(o, true) >= 1 then return nil end
	local chosen, set = TRUST.knob("mana_flask")
	set(0)
	local ok, dry = pcall(function()
		if UPTIME.now then return select(2, RESULT.hits((UPTIME.output()))) end
		build.configTab:BuildModList()
		return select(2, RESULT.hits(TRUST.output({ pob = true })))
	end)
	set(chosen, true)
	if UPTIME.now then UPTIME.back() else build.configTab:BuildModList() end
	if not ok then error(dry, 0) end
	local _, hit = RESULT.hits(o)
	return hit < math.huge and dry < hit and { hit = hit, dry = dry, short = MANA.uptime(o) < 1 } or nil
end

-- Dòng "if Empowered" của skill chính khi chỉ một phần số đòn là Empowered (`EMPOWER`). `share` bằng 0: chưa tính được tỉ lệ nên không cộng.
function ASSUME.empowered()
	return build.calcsTab.mainOutput.EmpoweredLines
end

-- Inexorable Critical ở skill chính: bao lâu mới chí mạng một lần, và mức tăng trung bình theo nhịp đó (`INEXORABLE`).
function ASSUME.crit_ramp()
	return build.calcsTab.mainOutput.Inexorable
end

-- Support thêm điều kiện dùng vào skill chính (`USAGE`). `counted`: số đang hiện coi như điều kiện lúc nào cũng đủ; ở phòng thử build thì
-- ngược lại, số là khi không gắn viên đó.
function ASSUME.usage()
	local names = CODEX.list()
	for _, name in pairs(USAGE.held or build.calcsTab.mainOutput.UsageLimits or {}) do names[#names + 1] = name end
	table.sort(names)
	return #names > 0 and { names = names, counted = USAGE.held == nil } or nil
end

-- Các trạng thái chỉ có một phần thời gian mà làm đổi số của build, để nói cho người chơi: {{var, share}}.
function ASSUME.states()
	local out = setmetatable({}, { __jsontype = "array" })
	for _, c in ipairs(UPTIME.now and UPTIME.now.states or {}) do
		-- mức app chọn: gần như luôn có hoặc không có thì không cần kể ra.
		if c.share >= UPTIME.LEAST and c.share <= 1 - UPTIME.LEAST and type(c.value) == "boolean" then out[#out + 1] = { var = c.var, share = c.share } end
	end
	table.sort(out, function(a, b) return a.share > b.share or (a.share == b.share and a.var < b.var) end)
	return #out > 0 and out or nil
end

-- Skill mở đường: app tính người chơi dùng lại bao lâu một lần, và mất bao nhiêu phần thời gian đánh (`PACE`).
function ASSUME.openers()
	local out = setmetatable({}, { __jsontype = "array" })
	local plan, roam = UPTIME.now and UPTIME.now.plan, UPTIME.now and UPTIME.now.roam
	local function finite(v) return v and v < math.huge and v or nil end
	for i, s in ipairs(plan and plan.openers or {}) do
		local every = finite(plan.every[i])
		out[#out + 1] = { id = s.id, skill = s.name, every = every, busy = s.press or every and s.busy / every or 0, alone = s.alone, map = roam and finite(roam.every[i]) }
	end
	return #out > 0 and out or nil
end

-- Skill chính tiêu charge flask để mạnh thêm: trong một trận chỉ đủ cho mấy lần dùng (`DRINK.install`).
function ASSUME.fed()
	return build.calcsTab.mainOutput.FedLines
end

-- ===== Charge và Infusion =====
-- Skill chính tiêu Charge hoặc Infusion thì mạnh hơn, nhưng chỉ ở những lần dùng thật sự có để tiêu. Bảng ai tiêu, ai tạo: `FUEL_USES`, `FUEL_SOURCES`
-- trong cycles.lua. App tính mỗi nguồn tạo được bao lâu một lần, skill chính tiêu bao nhiêu, rồi lấy trung bình DPS khi có và khi không theo phần thời
-- gian đánh có chúng (`FUEL.cover`). PoB đo cả hai mức. Nguồn phải bấm tay thì là một skill nữa của `PACE`: tốn thời gian bấm, thử nhiều nhịp, kể cả
-- không bấm. Đánh boss một mình thì không có quái nào chết nên nguồn cần giết quái chỉ tính cho số bầy.
-- Mỗi loại là một "trạng thái" của `UPTIME`, tên ô bắt đầu bằng "fuel ". Chỉ dùng ở lần đo cuối của phòng thử build; build người chơi giữ nguyên số
-- của PoB và ô người chơi tự tích (`ASSUME.fuel`).
FUEL = {
	-- Giữ được tối đa mấy cái, bao lâu thì mất. Charge đọc từ PoB; Infusion PoB không có. nguồn: codex/keywords.json (Charges, Infusion)
	MOST = 3, INFUSION_LASTS = 20,
	CHARGES = { Frenzy = true, Power = true },
	-- Barrage: nguội 2 giây cộng 410% thời gian đánh, tối đa 30 giây. nguồn: codex/skills.json (Barrage)
	BARRAGE = { slow = 4.1, most = 30 },
	-- Skill phụ chỉ làm mạnh một đòn mỗi lần bấm mà PoB cộng cho mọi đòn: Barrage một đòn, Sniper's Mark đòn chí mạng kế tiếp rồi mất. nguồn:
	-- codex/skills.json. Freezing Mark, Voltaic Mark mất khi boss bị Freeze hay Electrocute và để lại buff 10 giây, PoB cộng buff đó suốt trận: tên
	-- loại là tên trạng thái phải gây (`FUEL.activated`). Mana Tempest: PoB cộng suốt trận và không trừ Mana cơn bão hút (`FUEL.storm`).
	ONCE = { BarragePlayer = "Barrage", SnipersMarkPlayer = "Mark", FreezingMarkPlayer = "Freeze", VoltaicMarkPlayer = "Electrocute", ManaTempestPlayer = "Storm" },
	-- Các loại trong `ONCE`, theo thứ tự xét.
	KINDS = { "Barrage", "Mark", "Freeze", "Electrocute", "Storm" },
	BUFFS = { "Freeze", "Electrocute" },
	-- Đang bị mark mà thanh tích tới mức này thì trúng thêm một Hit là bị luôn: Unique, và quái thường. nguồn: codex/keywords.json (Primed for Freeze)
	PRIMED = 70, PRIMED_NORMAL = 40,
	-- Các nhịp thử cho Mana Tempest: mức app chọn: mỗi nhịp dài hơn nhịp trước 5%, tới hết một trận.
	STORM_STEP = 1.05,
	-- Phần dò tìm của phòng thử: các skill `ONCE` đang tắt (`FUEL.hush`), kèm thuộc tính chúng đòi.
	hushed = nil,
	-- Mỗi mũi tên của Rain of Arrows rơi cách nhau (giây). nguồn: codex/skills.json (Rain of Arrows)
	ARROW = 0.08,
	-- Đang đo build có skill tiêu Charge, Infusion: xem `FUEL.detect`.
	now = nil,
	-- {[loại] = số cái}: tổ hợp đang đo.
	on = {},
}

-- Phần thời gian đánh có Charge, Infusion (0 đến 1), và mỗi lần tiêu mấy cái.
-- `gain` cái mỗi `every` giây; skill chính đánh trong phần `free` thời gian, mỗi lần dùng lâu `use` giây, giữ được tối đa `most` cái trong `lasts` giây.
-- `keep`: tỉ lệ dùng mà không mất. `all`: một lần dùng tiêu hết.
function FUEL.cover(s)
	if s.gain <= 0 or s.every <= 0 or s.every == math.huge or s.free <= 0 then return 0, 0 end
	-- Trung bình chưa tới một cái mỗi lần: coi như thưa hơn, mỗi lần đúng một cái.
	local gain, gap = math.max(1, s.gain), s.every / math.min(1, s.gain) * s.free
	local spare = 1 - math.min(0.99, s.keep or 0)
	if s.all then return math.min(1, s.use / gap / spare), math.min(s.most, math.max(gain, gain * s.use / gap)) end
	local uses = math.min(math.min(s.most, gain) / spare, math.max(1, s.lasts * s.free / s.use))
	return math.min(1, uses * s.use / gap), 1
end

-- Skill nằm lại một lúc và chỉ có một cái (mưa tên, bão lửa): một lần dùng kéo dài mấy giây. nil với skill khác.
function FUEL.lasts(id, o)
	if id == "RainOfArrowsPlayer" then return num(o.ProjectileCount) * FUEL.ARROW / math.max(0.1, num(o.ProjectileSpeedMod)) end
	return id == "FirestormPlayer" and num(o.Duration) or nil
end

-- PoB cho DPS của mưa tên, bão lửa như thể lúc nào cũng có một cái. Skill nguội 10 giây (Hourglass) mà bão chỉ kéo dài 6 giây thì chỉ có 60% thời
-- gian (`UpShare`, đọc ở `CYCLE.part_dps`).
function FUEL.install()
	local calcs = require("Modules.CalcBase")
	local offence = calcs.offence
	calcs.offence = function(env, actor, skill)
		offence(env, actor, skill)
		if actor ~= env.player then return end
		local o = actor.output
		local lasts = FUEL.lasts(skill.activeEffect.grantedEffect.id, o)
		if lasts and num(o.Speed) > 0 then o.UpShare = math.min(1, lasts * o.Speed) end
	end
end

function FUEL.main_id()
	local main = build.calcsTab.mainEnv.player.mainSkill
	return main and main.activeEffect.grantedEffect.id, main
end

-- Một lần dùng skill chính mất mấy giây, ở số PoB đang tính.
function FUEL.use(o)
	local id, main = FUEL.main_id()
	local uses, speed = FUEL_USES[id] or {}, num(o.Speed) / slowdown
	if uses.seconds then return uses.seconds end
	if speed <= 0 then return 1 end
	local use = num(o.Repeats) > 1 and 1 / speed / o.Repeats or 1 / speed
	if uses.strikes then use = use * math.max(1, uses.first + main.skillModList:Sum("BASE", main.skillCfg, uses.strikes)) end
	return math.max(use * (uses.casts or 1), FUEL.lasts(id, o) or 0)
end

-- Skill chính chỉ dùng được mỗi `Cooldown` giây, hoặc mỗi lúc chỉ có một cái: tay rảnh trong phần còn lại. Trả phần thời gian phải bấm nó.
function FUEL.load(o)
	local id = FUEL.main_id()
	-- Raging Spirits: thứ phải bấm là phép Fire.
	if num(o.MinionPress) > 0 then return o.MinionPress end
	local cast = 0
	for _, h in ipairs({ o, o.MainHand or {}, o.OffHand or {} }) do if num(h.CastRate) > 0 then cast = math.max(cast, slowdown / h.CastRate) end end
	if cast <= 0 or num(o.Speed) <= 0 or num(o.Cooldown) <= 0 and not FUEL.lasts(id, o) then return 1 end
	return math.min(1, cast / math.max(slowdown / o.Speed, FUEL.lasts(id, o) or 0))
end

-- Dòng trên cây, đồ và chỉ số của support làm đổi cách tạo, cách tiêu.
function FUEL.lines(main)
	local r = { more = {}, full = {}, most = {}, swap = {}, keep = { charge = 0, infusion = 0 }, another = 0, longer = 0 }
	local function add(t, k, v) t[k] = (t[k] or 0) + v end
	each_line(function(l)
		local n, kind = l:match("^(%d+)%% chance when you gain an? (%a+) Charge to gain an additional")
		if n then add(r.more, kind, n / 100) end
		n, kind = l:match("^(%d+)%% chance that if you would gain (%a+) Charges, you instead gain up to")
		if n then add(r.full, kind, n / 100) end
		n = l:match("^(%d+)%% chance when collecting an Elemental Infusion to gain an additional")
		if n then add(r.more, "infusion", n / 100) end
		n = l:match("^Skills have (%d+)%% chance to not remove Elemental Infusions")
		if n then r.keep.infusion = r.keep.infusion + n / 100 end
		n = l:match("^(%d+)%% increased Elemental Infusion duration")
		if n then r.longer = r.longer + n / 100 end
		n, kind = l:match("^([%+%-]%d+) to maximum ?(%a-) Infusions$")
		if n then add(r.most, kind, tonumber(n)) end
		n = l:match("^([%+%-]%d+) to maximum number of Elemental Infusions")
		if n then add(r.most, "all", tonumber(n)) end
		if l:find("^When collecting an Elemental Infusion, gain another different") then r.another = 1 end
		local got, instead = l:match("^Gain (%a+) Charges instead of (%a+) Charges")
		if not got then got, instead = l:match("^Create (%a+) Infusion Remnants instead of (%a+)") end
		if got then r.swap[instead] = got end
	end)
	for _, e in ipairs(UPTIME.effects(main)) do
		for _, set in ipairs(e.statSets or {}) do
			for _, s in ipairs(set.constantStats or {}) do
				if s[1]:find("charge_skip_consume_chance_%", 1, true) and not s[1]:find("^rage") then r.keep.charge = r.keep.charge + num(s[2]) / 100 end
			end
		end
	end
	return r
end

-- Skill phụ loại `ONCE` trong build: `kind` là "Barrage" hay "Mark".
function FUEL.once(kind)
	for i, g in ipairs(build.skillsTab.socketGroupList) do
		local gem = g.gemList[1] and g.gemList[1].gemData
		if gem and FUEL.ONCE[gem.grantedEffect.id] == kind and i ~= build.mainSocketGroup then return g, i end
	end
end

-- Tắt (hoặc bật lại) các skill loại `ONCE`, để số của skill chính là số của đòn thường. Trả true khi có đổi.
function FUEL.quiet(off)
	local changed = false
	if FUEL.hushed then off = true end
	for _, kind in pairs(FUEL.ONCE) do
		local g = FUEL.once(kind)
		if g and g.enabled == off then g.enabled, changed = not off, true end
	end
	return changed
end

-- Phần dò tìm cây, đồ, support, jewel, rune: tắt hẳn các skill `ONCE`, không thì PoB cộng chúng cho mọi đòn và mọi lúc, và app chọn thứ hợp với số quá
-- cao đó. Build vẫn phải đủ thuộc tính cho chúng (`FUEL.requires`). `on` = false: bật lại.
function FUEL.hush(on)
	if not on then
		if not FUEL.hushed then return end
		FUEL.hushed = nil
		if FUEL.quiet(false) then rebuild() end
		return
	end
	FUEL.hushed = nil
	if FUEL.quiet(false) then rebuild() end
	local o, need = build.calcsTab.mainOutput, {}
	for _, a in ipairs({ "Str", "Dex", "Int" }) do need[a] = num(o["Req" .. a]) end
	FUEL.hushed = need
	if FUEL.quiet(true) then rebuild() end
end

-- Thuộc tính `a` build cần có, kể cả cho skill đang tắt để dò.
function FUEL.requires(o, a)
	return math.max(num(o["Req" .. a]), FUEL.hushed and FUEL.hushed[a] or 0)
end

-- Một nguồn trong build: {name, kind, least: nhanh nhất bao lâu một lần, busy: mất mấy giây bấm, gain(every): được mấy cái mỗi lần}. `m`: skill chính.
function FUEL.source(spec, name, use, m)
	local s = { name = name, kind = spec.kind, timed = spec.timed, kill = spec.kill, never = spec.never, least = math.max(use.least, spec.least or 0), busy = use.busy }
	local gain = spec.gain or 1
	s.each = gain
	function s.gain() return gain end
	-- Đang dùng skill này thì không nhận được Charge, mà nguồn này chỉ có nhờ đòn của chính nó.
	if spec.own and m.blocks then s.never = "blocks" end
	if s.kill or s.never then return s end
	if spec.wait == "crit" then
		-- Mark chờ đòn chí mạng kế tiếp, hết giờ hoặc bị thay thì không được gì.
		function s.gain(every) return gain * (1 - (1 - math.min(1, m.crit)) ^ (math.min(use.duration, every) * m.strikes)) end
	elseif spec.wait == "shock" then
		-- Ăn mất Shock, nên lần sau phải chờ skill chính gây lại.
		function s.gain(every) return gain * (1 - (1 - math.min(1, m.shock)) ^ (every * m.strikes)) end
	elseif spec.wait == "buildup" then
		-- giả định: fuel_buildup
		local time = m.buildup > 0 and m.strikes > 0 and 100 / m.buildup / m.strikes or math.huge
		s.least, s.busy, s.alone = math.max(spec.least, time), 0, true
		if time == math.huge then s.never = "buildup" end
	elseif spec.wait == "orb" then
		s.least = math.max(s.busy, math.min(use.duration, spec.bolts / (1 / spec.pulse + (m.spell and m.casts or 0))))
	elseif spec.wait == "bomb" then
		local time = m.dps > 0 and spec.threshold * m.threshold / m.dps or math.huge
		if time > use.duration then s.never = "bomb" end
		s.least = math.max(s.busy, time)
	elseif spec.wait == "fuse" then s.least = math.max(s.least, spec.seconds) end
	return s
end

-- Trung bình nhận được mấy cái mỗi lần dùng nguồn, khi tính cả các dòng cho thêm. `n`: trung bình khi chưa có dòng nào, mỗi lần nhận `each` cái.
-- `more`: tỉ lệ được thêm một cái mỗi lần nhận, `full`: tỉ lệ được đầy `most` cái. Nhận mấy cái cùng lúc là một lần nhận. Không lần nhận nào quá `most`
-- cái, nên chặn trước rồi mới lấy trung bình. giả định: fuel_cover
function FUEL.more(n, each, more, full, most)
	full, more = math.min(1, full), math.min(1, more)
	local got = (1 - more) * math.min(most, each) + more * math.min(most, each + 1)
	return math.min(1, n / each) * ((1 - full) * got + full * most)
end

-- Phần số đòn chí mạng được mark làm mạnh: mỗi lần đặt chỉ một đòn, và chỉ khi có chí mạng trước lúc mark hết giờ hay bị đặt lại. `crit`: tỉ lệ
-- mỗi đòn chí mạng, `strikes`: số đòn mỗi giây khi đang đánh, `free`: phần thời gian đánh.
function FUEL.marked(mark, every, free)
	local crits = mark.crit * mark.strikes * free
	if every == math.huge or crits <= 0 then return 0 end
	return math.min(1, (1 - (1 - math.min(1, mark.crit)) ^ (math.min(mark.duration, every) * mark.strikes)) / every / crits)
end

-- Freezing Mark, Voltaic Mark: phần thời gian có buff khi cứ `every` giây đặt mark một lần, và trung bình bao lâu buff được kích hoạt một lần (nil khi
-- không được trong một trận). Tính từng Hit một, từ `hits` = {hit: % thanh mỗi Hit khi chưa bị mark và chưa có buff, rate: số Hit mỗi giây}.
-- `mark`: {more: bị mark thì tích nhanh gấp mấy, duration: mark tồn tại bao lâu, buff: buff kéo dài bao lâu, hold: boss bị giữ bao lâu, lúc đó không
-- tích được; harder, lasts: mỗi lần bị thì khó tích hơn bao nhiêu lần, trong bao lâu, nhiều lần thì cộng dồn}. Bốn số sau lấy từ hằng số game trong
-- PoB, cách ghép theo `calcFreezeRate` của PoB. giả định: mark_buff
function FUEL.activated(mark, hits, every)
	if every == math.huge or hits.hit <= 0 or hits.rate <= 0 then return 0 end
	local rate, expiries, times = hits.rate, {}, {}
	-- `used`: lúc mark bị tiêu gần nhất. Đặt mark ở giây 0, `every`, 2 x `every`...
	local t, total, used = 1 / rate, 0, -1
	-- mức app chọn: 6 lần đầu chưa đều nên bỏ, đo 24 lần sau; quá 20 trận thì dừng.
	while #times < 30 and t < 20 * DRINK.FIGHT do
		if #times == 0 and t > DRINK.FIGHT then return 0 end
		while expiries[1] and expiries[1] <= t + 1e-9 do table.remove(expiries, 1) end
		local n = math.floor(t / every + 1e-9)
		local put = n * every
		local marked = put > used and t < put + mark.duration - 1e-9
		local each = hits.hit * (marked and mark.more or 1) / (1 + mark.harder * #expiries)
		local need = math.max(1, math.ceil((100 - total) / each - 1e-9))
		if marked then need = math.min(need, math.max(0, math.ceil((FUEL.PRIMED - total) / each - 1e-9)) + 1) end
		-- Tới lúc nào thì mức tích mỗi Hit đổi: hết một lần "khó hơn", mark hết giờ, hoặc đặt lại.
		local change = math.min(expiries[1] or math.huge, (n + 1) * every, marked and put + mark.duration or math.huge)
		local room = math.max(1, math.ceil((change - t) * rate - 1e-9))
		if need <= room then
			t = t + (need - 1) / rate
			if marked then times[#times + 1], used = t, t end
			expiries[#expiries + 1] = t + mark.lasts
			t, total = t + math.max(1, math.ceil(mark.hold * rate - 1e-9)) / rate, 0
		else t, total = t + room / rate, total + room * each end
	end
	-- mức app chọn: chỉ được một lần trong 20 trận thì coi như không có.
	if #times < 2 then return 0 end
	local from, on = math.min(7, #times - 1), 0
	for i = from, #times - 1 do on = on + math.min(mark.buff, times[i + 1] - times[i]) end
	local whole = times[#times] - times[from]
	return on / whole, whole / (#times - from)
end

-- Lúc chạy map: mỗi bầy là quái mới nên phải tích lại từ đầu, và mark phải kịp kích hoạt trước khi bầy chết. Quái thường không được nhân ngưỡng như boss.
function FUEL.activated_map(mark, hits, every, fight, pack)
	if every == math.huge or hits.hit <= 0 or hits.rate <= 0 then return 0 end
	local each = hits.hit * mark.more * mark.boss
	local need = math.min(math.ceil(100 / each), math.ceil(FUEL.PRIMED_NORMAL / each) + 1)
	-- Hit làm quái dính mà cũng giết nó thì không tính, nên phải còn thêm một Hit nữa.
	if (need + 1) / hits.rate > fight then return 0 end
	return math.min(1, mark.buff / math.max(every, pack))
end

-- Kể từ lần boss dính gần nhất, bao lâu thì thanh tích tới `level` phần trăm khi không bị mark. Đặt mark lúc thanh đã quá `PRIMED` thì Hit kế tiếp là
-- dính, nên đó là lúc đáng đặt nhất.
function FUEL.due(mark, hits, level)
	local speed = hits.hit * hits.rate
	if speed <= 0 then return math.huge end
	local slow = speed / (1 + mark.harder)
	local early = slow * math.max(0, mark.lasts - mark.hold)
	return early >= level and mark.hold + level / slow or math.max(mark.lasts, mark.hold) + (level - early) / speed
end

-- ===== Mana Tempest =====
-- Đứng trong bão thì spell tốn Mana được thêm sát thương, còn bão hút Mana: `base` mỗi giây, cộng `more` phần của mọi Mana và Life đã tiêu từ lúc bão bắt
-- đầu, nên càng đứng lâu càng tốn. nguồn: codex/skills.json (Mana Tempest). Mana bão hút không tự tính là "đã tiêu", vì chữ trên gem tách "drains" khỏi
-- "spending"; bước ra rồi thì phần thêm còn lại chặn hồi chiêu, vì chữ trên gem nói buff còn thì không hồi. Đánh boss thì đứng yên được, trừ lúc
-- tự bước ra. giả định: storm_mana, storm_linger, storm_still
-- Bão đã đứng `t` giây rồi bước ra mất `leave` giây thì hút bao nhiêu Mana. `spend`: Mana và Life tiêu mỗi giây khi đang đánh; lúc bước ra không đánh.
function FUEL.storm_loss(storm, t, spend, leave)
	local grow = storm.more * spend
	return storm.base * (t + leave) + grow * (t * t / 2 + t * leave)
end

-- Bão đứng được lâu nhất bao nhiêu giây, trong `most` giây, khi cứ `every` giây gọi một lần. Hai điều kiện: tính cả vòng thì Mana hút không quá phần Mana
-- hồi còn thừa sau khi trả cho các skill (`mana` mỗi giây lúc đang đánh, `active`: phần thời gian đánh), và trong một cơn bão thì không cạn Mana.
-- nil: không gọi được cơn nào.
function FUEL.storm_hold(storm, every, mana, life, leave, most, active)
	local spare = storm.supply - mana * (active or 1)
	local function fits(t)
		local loss = FUEL.storm_loss(storm, t, mana + life, leave)
		return loss <= spare * every and loss + mana * t - storm.supply * (t + leave) <= storm.pool
	end
	if most < 0 or not fits(0) then return nil end
	if fits(most) then return most end
	local low, high = 0, most
	-- mức app chọn: 40 lần chia đôi là quá đủ chính xác.
	for _ = 1, 40 do
		local mid = (low + high) / 2
		if fits(mid) then low = mid else high = mid end
	end
	return low
end

-- Phần thời gian còn đánh skill chính khi cứ `every` giây bấm và bước ra một lần: lúc bấm và bước ra thì không tiêu Mana cho skill chính.
function FUEL.storm_free(storm, every)
	return PACE.free({ { busy = storm.cast + storm.leave } }, { every })
end

-- Đánh boss, cứ `every` giây gọi bão một lần: phần thời gian đánh được bão làm mạnh, đứng trong bão mấy giây, bão hút trung bình bao nhiêu Mana mỗi giây.
-- Một vòng: bấm, đánh trong bão, bước ra, đánh tiếp lúc phần thêm còn lại, đánh thường ít nhất cho tới khi hồi chiêu xong.
function FUEL.storm(storm, every, mana, life)
	if every == math.huge then return 0, 0, 0 end
	local lost = storm.cast + storm.leave
	local hold = FUEL.storm_hold(storm, every, mana, life, storm.leave, every - lost - storm.linger - storm.cooldown + 1e-9, FUEL.storm_free(storm, every))
	if not hold then return 0, 0, 0 end
	return (hold + storm.linger) / (every - lost), hold, FUEL.storm_loss(storm, hold, mana + life, storm.leave) / every
end

-- Các nhịp phải thử đúng, không để rơi vào giữa hai nhịp của `STORM_STEP`: chỗ Mana vừa đủ cho một cơn bão ngắn nhất, và chỗ Mana vừa đủ để đứng tới hết
-- vòng. `steps`: các nhịp thử sẵn, tăng dần.
function FUEL.storm_turns(storm)
	local rest, out = storm.cast + storm.leave + storm.linger + storm.cooldown, {}
	local function hold(every)
		return FUEL.storm_hold(storm, every, storm.mana, storm.life, storm.leave, every - rest + 1e-9, FUEL.storm_free(storm, every))
	end
	for _, ok in ipairs({ function(e) return hold(e) ~= nil end, function(e) return (hold(e) or -1) >= e - rest - 1e-6 end }) do
		local last = rest
		for _, step in ipairs(storm.steps) do
			local low, high = last, step
			if ok(low) ~= ok(high) then
				-- mức app chọn: 40 lần chia đôi là quá đủ chính xác.
				for _ = 1, 40 do
					local mid = (low + high) / 2
					if ok(mid) == ok(low) then low = mid else high = mid end
				end
				out[#out + 1] = ok(low) and low or high
			end
			last = step
		end
	end
	return out
end

-- Lúc chạy map: đánh một bầy `fight` giây tại chỗ rồi chạy đi, nên bầy nào cũng phải gọi bão mới. Bầy đánh lâu hơn một vòng bão thì như đánh boss.
function FUEL.storm_map(storm, every, mana, life, fight, pack)
	if every == math.huge or fight == math.huge then return 0 end
	if every < fight then return (FUEL.storm(storm, every, mana, life)) end
	every = math.max(every, pack)
	return (FUEL.storm_hold(storm, every, mana, life, 0, fight, fight / pack) or 0) / fight * pack / every
end

-- Dòng của Mana Tempest cho `UPTIME.plan` lúc chạy map: thời gian bấm so với cả bầy, và thêm nhịp đúng một lần mỗi bầy.
function FUEL.storm_roam(s)
	local storm, fight, pack = FUEL.now.storm, FUEL.now.fight, FUEL.now.fight + FUEL.now.walk
	local out = { least = s.least, span = 0, source = true, extra = { pack }, busy = s.busy }
	for _, v in ipairs(s.extra) do out.extra[#out.extra + 1] = v end
	-- Bầy ngắn hơn một vòng bão: đánh xong là chạy đi, không mất thêm thời gian bước ra.
	if fight < s.least then out.least, out.busy = math.max(pack, storm.cast), storm.cast end
	if fight < math.huge then out.busy = out.busy * pack / fight end
	return out
end

-- Gọi bão lúc Mana đầy rồi đứng mãi thì bao lâu bão tan vì cạn Mana. nil: không cạn.
function FUEL.storm_dry(storm, mana, life)
	local grow, net = storm.more * (mana + life), storm.base + mana - storm.supply
	if grow <= 0 then return net > 0 and storm.pool / net or nil end
	return (math.sqrt(net * net + 2 * grow * storm.pool) - net) / grow
end

-- Số của gem Mana Tempest trong build. `o`: số PoB của skill chính.
function FUEL.storm_gem(group, o)
	local inst = group.gemList[1]
	local e = inst.gemData and inst.gemData.grantedEffect or inst.grantedEffect
	local stat = {}
	for _, s in ipairs(e.statSets[1].constantStats) do stat[s[1]] = num(s[2]) end
	local level = e.levels[inst.level or 1] or e.levels[1]
	return {
		cast = e.castTime, cooldown = num(level.cooldown), linger = stat["mana_tempest_effects_linger_X_ms"] / 1000,
		base = num(level.cost.ManaPercentPerMinute) / 60 / 100 * num(o.Mana), more = stat["mana_tempest_mana_cost_%_to_add_to_cost_per_second"] / 100,
		-- Bão gọi ngay chỗ đứng: bước ra là đi hết bán kính. Tốc độ gốc lấy từ hằng số game trong PoB. giả định: storm_still
		leave = stat["active_skill_base_area_of_effect_radius"] / data.characterConstants["base_speed"] / math.max(0.3, num(o.MovementSpeedMod)),
		supply = MANA.supply(o) + num(o.FlaskMana), pool = num(o.ManaUnreserved), mana = MANA.cost(o), life = LIFE.cost(o),
	}
end

-- Đồ có dòng cho phần thưởng của bão áp cho cả Attack. PoB chưa đọc dòng này. nguồn: codex/uniques.json (The Thaumic Draw)
function FUEL.storm_attacks()
	local found = nil
	each_line(function(l) if l:find("^Benefits granted by Mana Tempest also apply to Attacks") then found = true end end)
	return found
end

-- Mana mỗi giây bão hút theo nhịp đã chọn khi đánh boss.
function FUEL.drain(plan)
	local now = FUEL.now
	return now and now.storm and now.storm.opener and FUEL.shares(plan.every, plan.free).Storm.drain or 0
end

-- Phần thời gian còn đánh skill chính theo nhịp gọi bão đã chọn.
function FUEL.calling(plan)
	local storm = FUEL.now and FUEL.now.storm
	return storm and storm.opener and plan.every[storm.opener] < math.huge and FUEL.storm_free(storm, plan.every[storm.opener]) or 1
end

-- Nhịp cho lúc chạy map có gọi bão không.
function FUEL.roams(roam)
	local now = FUEL.now
	return now ~= nil and roam ~= nil and now.storm ~= nil and now.storm.opener ~= nil and roam.every[now.storm.opener] < math.huge
end

-- Skill chính có nhận gì từ bão không: phải là spell và tốn Mana. nguồn: codex/skills.json (Mana Tempest)
function FUEL.storm_helps(main, o)
	return main ~= nil and main.skillTypes[SkillType.Spell] and num(o.ManaCost) >= 1 or false
end

-- Mana hồi và Mana tiêu để tính bão: trung bình theo phần thời gian có từng trạng thái (Arcane Surge, chí mạng...), như `MANA` đọc ở số cuối cùng. Bấm bão
-- thì đánh ít hơn nên trạng thái cũng ít đi: tính từ lúc không bấm tới nhịp bấm dày nhất, rồi lấy mức còn thừa ít Mana nhất.
function FUEL.purse(states)
	local storm = FUEL.now and FUEL.now.storm
	if not storm or not storm.opener then return end
	local gem, seen, pick = FUEL.now.openers[storm.opener], {}, nil
	local least = PACE.free({ gem }, { gem.least })
	-- mức app chọn: năm mức cách đều nhau.
	for i = 0, 4 do
		local free = 1 - (1 - least) * i / 4
		local list, row = {}, { supply = 0, mana = 0, life = 0, pool = math.huge }
		for _, c in ipairs(states) do
			if not c.fuel then list[#list + 1] = { var = c.var, value = c.value, event = c.event, share = (UPTIME.held(c, setmetatable({}, { __index = function() return math.huge end }), free)) } end
		end
		for _, x in ipairs(UPTIME.combos(list)) do
			local key = {}
			for var, v in pairs(x.set) do key[#key + 1] = var .. "=" .. tostring(v) end
			table.sort(key)
			key = table.concat(key, " ")
			if not seen[key] then
				UPTIME.set(x)
				local o = build.calcsTab.mainOutput
				seen[key] = { supply = MANA.supply(o) + num(o.FlaskMana), mana = MANA.cost(o), life = LIFE.cost(o), pool = num(o.ManaUnreserved) }
			end
			local now = seen[key]
			for _, k in ipairs({ "supply", "mana", "life" }) do row[k] = row[k] + x.weight * now[k] end
			row.pool = math.min(row.pool, now.pool)
		end
		if not pick or row.supply - row.mana < pick.supply - pick.mana then pick = row end
	end
	UPTIME.set({ set = {} })
	for k, v in pairs(pick) do storm[k] = v end
	-- mức app chọn: chừa một phần nghìn Mana hồi, để số lẻ ở giữa các mức trên không làm build thiếu Mana.
	storm.supply = storm.supply * 0.999
	local extra = FUEL.storm_turns(storm)
	for _, v in ipairs(storm.steps) do extra[#extra + 1] = v end
	gem.extra = extra
end

-- Mana và Life tiêu mỗi giây khi các skill được bấm theo nhịp `every`: skill chính, và skill phụ phải bấm lại đều.
function FUEL.spending(every)
	local now = FUEL.now
	local mana, life = now.storm.mana, now.storm.life
	for i, s in ipairs(now.openers) do
		local e = every[i] or math.huge
		if i ~= now.storm.opener and e < math.huge then mana, life = mana + num(s.mana) / e, life + num(s.life) / e end
	end
	return mana, life
end

-- Mọi Hit tích thanh `kind` lên boss khi các skill được bấm theo nhịp `every`, skill chính đánh trong phần `free` thời gian.
function FUEL.hits(mark, every, free)
	local rate, sum = 0, 0
	for _, s in ipairs(mark.from) do
		local n = s.main and s.rate * free or s.opener and s.hits / (every[s.opener] or math.huge) or not s.opener and s.rate or 0
		rate, sum = rate + n, sum + n * s.hit
	end
	return { rate = rate, hit = rate > 0 and sum / rate or 0 }
end

-- Skill chính, các nguồn và Barrage của build đang mở. `openers`: các skill mở đường đã nhận ra, nguồn phải bấm thì thêm vào đó; skill vừa gây trạng
-- thái vừa tạo Infusion thì vẫn là một dòng, chỉ tính thời gian bấm một lần. nil khi không có gì để tính.
function FUEL.detect(openers)
	FUEL.now, FUEL.on = nil, {}
	if FUEL.quiet(true) then rebuild() end
	local tab, keep = build.skillsTab.socketGroupList, build.mainSocketGroup
	local id, main = FUEL.main_id()
	local uses, barrage = FUEL_USES[id], nil
	if main and main.skillTypes[SkillType.Barrageable] then barrage = FUEL.once("Barrage") end
	local mark, tempest = FUEL.once("Mark"), FUEL.once("Storm")
	local buffs = {}
	for _, kind in ipairs(FUEL.BUFFS) do
		local g, i = FUEL.once(kind)
		if g then buffs[#buffs + 1] = { kind = kind, group = g, index = i } end
	end
	local function nothing()
		if FUEL.quiet(false) then rebuild() end
		return nil
	end
	if not uses and not barrage and not mark and not tempest and #buffs == 0 then return nothing() end
	uses = uses or { kinds = {} }
	local o = build.calcsTab.mainOutput
	local lines = FUEL.lines(main)
	local function best(key) return math.max(num(o[key]), o.MainHand and num(o.MainHand[key]) or 0, o.OffHand and num(o.OffHand[key]) or 0) end
	local hit, crit = best("HitChance") / 100, best("CritChance") / 100
	local now = {
		id = id, uses = uses, base = { skill = tab[keep].mainActiveSkill or 1, set = copyTable(tab[keep].gemList[1].statSet or {}) },
		openers = openers, kinds = {}, sources = {}, states = {}, time = {}, most = {}, lasts = {}, keep = {}, buffs = buffs,
	}
	for _, kind in ipairs(uses.kinds) do
		local charge = FUEL.CHARGES[kind]
		if not main.skillModList:GetCondition(charge and "CannotConsumeCharges" or "CannotConsumeInfusion", main.skillCfg) then now.kinds[#now.kinds + 1] = kind end
	end
	for _, kind in ipairs({ "Frenzy", "Power", "Fire", "Cold", "Lightning" }) do
		local charge = FUEL.CHARGES[kind]
		now.most[kind] = charge and math.max(0, num(o[kind .. "ChargesMax"])) or math.max(0, FUEL.MOST + (lines.most.all or 0) + (lines.most[kind] or 0))
		now.lasts[kind] = charge and num(o[kind .. "ChargesDuration"]) or FUEL.INFUSION_LASTS * (1 + lines.longer)
		now.keep[kind] = charge and lines.keep.charge or lines.keep.infusion
	end
	local wanted = {}
	for _, kind in ipairs(now.kinds) do wanted[kind] = true end
	if barrage then wanted.Frenzy = true end
	local m = {
		blocks = uses.blocks, crit = hit * crit, dps = out_dps(o), threshold = num(o.EnemyAilmentThreshold), spell = main.skillTypes[SkillType.Spell],
		strikes = (num(o.HitSpeed) > 0 and o.HitSpeed or num(o.Speed)) / slowdown, casts = num(o.Speed) / slowdown,
		shock = hit * (best("ShockChanceOnHit") * (1 - crit) + best("ShockChanceOnCrit") * crit) / 100,
		buildup = math.max(num(o.FreezeBuildupAvg), num(o.ElectrocuteBuildupAvg), num(o.PinBuildupAvg)),
	}
	if m.shock <= 0 then m.shock = hit * best("ShockChance") / 100 end
	for i, g in ipairs(tab) do
		local inst = g.gemList[1]
		local gem = inst and inst.gemData
		local spec = gem and (g.enabled or g == mark) and i ~= keep and FUEL_SOURCES[gem.grantedEffect.id]
		if spec then
			local on = g.enabled
			build.mainSocketGroup, g.enabled = i, true
			rebuild()
			g.enabled = on
			local so = build.calcsTab.mainOutput
			local types = build.calcsTab.mainEnv.player.mainSkill.skillTypes
			local use = PACE.read(so, inst, types)
			use.duration = num(so.Duration)
			local s = FUEL.source(spec, gem.name, use, m)
			s.kind = lines.swap[s.kind] or s.kind
			if g == mark then
				openers[#openers + 1] = { id = gem.gameId, name = s.name, least = s.least, busy = s.busy, span = 0, source = true, extra = {}, mana = num(so.ManaCost), life = num(so.LifeCost) }
				now.mark = { opener = #openers, crit = m.crit, strikes = m.strikes, duration = use.duration }
			end
			if wanted[s.kind] or not s.kind then
				now.sources[#now.sources + 1] = s
				if not s.kill and not s.never and not s.alone then
					for n, x in ipairs(openers) do if x.name == s.name then s.opener = n end end
					if not s.opener then
						s.opener = #openers + 1
						openers[s.opener] = { id = gem.gameId, name = s.name, least = math.min(s.least, math.max(use.least, s.busy)), busy = s.busy, span = 0, mana = num(so.ManaCost), life = num(so.LifeCost) }
					end
					openers[s.opener].source = true
				end
			end
			-- "gain another different Elemental Infusion": hai loại kia mỗi loại một nửa số lần.
			if lines.another > 0 and s.kind and not FUEL.CHARGES[s.kind] then
				for _, other in ipairs({ "Fire", "Cold", "Lightning" }) do
					if other ~= s.kind and wanted[other] then
						local copy = {}
						for k, v in pairs(s) do copy[k] = v end
						copy.kind, copy.gain = other, function(every) return s.gain(every) / 2 end
						now.sources[#now.sources + 1] = copy
					end
				end
			end
		end
	end
	build.mainSocketGroup = keep
	rebuild()
	-- Dòng cho thêm Charge, Infusion mỗi lần nhận.
	for _, s in ipairs(now.sources) do
		if s.kind then
			local gain, charge = s.gain, FUEL.CHARGES[s.kind]
			local more, full, most = lines.more[charge and s.kind or "infusion"] or 0, lines.full[s.kind] or 0, now.most[s.kind]
			s.gain = function(every) return FUEL.more(gain(every), s.each, more, full, most) end
		end
	end
	if barrage then
		build.mainSocketGroup, barrage.enabled = select(2, FUEL.once("Barrage")), true
		rebuild()
		barrage.enabled = false
		local bo = build.calcsTab.mainOutput
		local rate, cooldown = num(bo.CastRate), num(bo.Cooldown)
		build.mainSocketGroup = keep
		rebuild()
		if rate > 0 and cooldown > 0 then
			-- Dòng tăng tốc độ hồi chiêu áp cho cả phần cộng thêm.
			local gem = barrage.gemList[1]
			local level = gem.gemData.grantedEffect.levels[gem.level or 1]
			local whole = math.min(FUEL.BARRAGE.most, num(level and level.cooldown) + FUEL.BARRAGE.slow / math.max(0.1, m.casts))
			local least = whole * cooldown / math.max(0.1, num(level and level.cooldown))
			openers[#openers + 1] = { id = gem.gemData.gameId, name = gem.gemData.name, least = math.max(least, 1 / rate), busy = 1 / rate, span = 0, source = true, extra = {}, mana = num(bo.ManaCost), life = num(bo.LifeCost) }
			now.barrage = { opener = #openers }
		else barrage = nil end
	end
	if #buffs > 0 then FUEL.read_buffs(buffs, openers, keep) end
	if tempest then
		local gem = tempest.gemList[1].gemData
		o = build.calcsTab.mainOutput
		now.storm = FUEL.storm_gem(tempest, o)
		now.storm.name = gem.name
		if FUEL.storm_helps(select(2, FUEL.main_id()), o) then
			local lost = now.storm.cast + now.storm.leave
			local least, extra = lost + now.storm.linger + now.storm.cooldown, {}
			local e = least * FUEL.STORM_STEP
			while e < DRINK.FIGHT do e, extra[#extra + 1] = e * FUEL.STORM_STEP, e end
			openers[#openers + 1] = { id = gem.gameId, name = gem.name, least = least, busy = lost, span = 0, source = true, extra = extra }
			now.storm.opener, now.storm.steps = #openers, extra
		end
	end
	-- `stormy`: ngoài Mana Tempest thì không có thứ nào khác ở đây phải tính.
	now.stormy = #now.kinds == 0 and not now.barrage and not now.mark and #buffs == 0
	if now.stormy and not tempest then return nothing() end
	FUEL.now = now
	return now
end

-- Freezing Mark, Voltaic Mark trong build: skill nào tích được thanh, và mark làm tích nhanh hơn bao nhiêu. Đo lúc mark đang tắt, vì buff cho thêm
-- sát thương Cold mà Cold lại tích Freeze. Skill phụ khác (di chuyển, curse) không được bấm đều nên không tính. giả định: mark_buff
function FUEL.read_buffs(buffs, openers, keep)
	local tab = build.skillsTab.socketGroupList
	local function boost(kind)
		local db = build.calcsTab.mainEnv.enemyDB
		return calcLib.mod(db, nil, kind .. "Buildup", "ImmobilisationBuildup"), db:More(nil, "PoiseThreshold")
	end
	local plain, const = {}, data.gameConstants
	for _, b in ipairs(buffs) do b.from, plain[b.kind], b.boss = {}, boost(b.kind) end
	for i, g in ipairs(tab) do
		local inst = g.gemList[1]
		local gem = inst and inst.gemData
		if gem and g.enabled and not tostring(gem.gameId):find("PlayerDefault", 1, true) then
			build.mainSocketGroup = i
			rebuild()
			local o, types = build.calcsTab.mainOutput, build.calcsTab.mainEnv.player.mainSkill.skillTypes
			local use = PACE.read(o, inst, types)
			local chance = math.max(num(o.HitChance), num((o.MainHand or {}).HitChance), num((o.OffHand or {}).HitChance)) / 100
			local rate = (num(o.HitSpeed) > 0 and o.HitSpeed or num(o.Speed)) / (i == keep and slowdown or 1) * chance
			local opener
			for n, x in ipairs(openers) do if x.name == gem.name and i ~= keep then opener = n end end
			local alone = types[SkillType.Persistent] or types[SkillType.Triggered] or types[SkillType.SummonsTotem]
			for _, b in ipairs(buffs) do
				local hit = num(o[b.kind .. "BuildupAvg"])
				if hit > 0 and rate > 0 and (i == keep or opener or alone) then
					b.from[#b.from + 1] = { main = i == keep, opener = opener, hit = hit, rate = rate, hits = use.hits * chance }
				end
			end
		end
	end
	for _, b in ipairs(buffs) do
		local inst = b.group.gemList[1]
		b.group.enabled, build.mainSocketGroup = true, b.index
		rebuild()
		local o = build.calcsTab.mainOutput
		local use = PACE.read(o, inst, build.calcsTab.mainEnv.player.mainSkill.skillTypes)
		b.name, b.duration, b.buff = inst.gemData.name, num(o.Duration), num(o.DurationSecondary)
		build.mainSocketGroup = keep
		rebuild()
		b.more = boost(b.kind) / plain[b.kind]
		b.group.enabled = false
		-- Hằng số game: Electrocute ghi bằng mili giây. nguồn: Data/Misc.lua của PoB (GameConstants.dat)
		b.hold = b.kind == "Freeze" and const.FreezeDuration or const.ElectrocuteDuration / 1000
		b.harder, b.lasts = const[b.kind .. "ThresholdModifier"] / 100, const[b.kind .. "ModifierDuration"]
		if #b.from > 0 then
			local extra = { b.buff, b.lasts }
			-- mức app chọn: thử thêm nhịp đặt mark đúng lúc thanh gần đầy, ở ba mức nằm giữa 70% (Primed) và 100%.
			for _, level in ipairs({ 75, 85, 95 }) do
				local due = FUEL.due(b, FUEL.hits(b, {}, 1), level)
				if due < DRINK.FIGHT then extra[#extra + 1] = due end
			end
			openers[#openers + 1] = { id = inst.gemData.gameId, name = b.name, least = use.least, busy = use.busy, span = b.duration, source = true, extra = extra, mana = num(o.ManaCost), life = num(o.LifeCost) }
			b.opener = #openers
		end
	end
	build.mainSocketGroup = keep
	rebuild()
end

-- Trả về phần skill và số nhát như trước khi đo tổ hợp nào có Charge, Infusion.
function FUEL.rebase(group, inst)
	local base = FUEL.now and FUEL.now.base
	if not base then return end
	group.mainActiveSkill, inst.statSet = base.skill, copyTable(base.set)
end

-- Vòng đánh của skill `id` ở tổ hợp đang đo: `spec` là mục trong `CYCLES`. Trả thêm true khi tổ hợp này đã thay vòng đánh.
function FUEL.spec(id, spec)
	local uses = FUEL.now and FUEL_USES[id]
	if not uses or not uses.with or not spec then return spec, false end
	local out, changed, used = {}, false, {}
	for k, v in pairs(spec) do out[k] = v end
	for _, kind in ipairs(uses.kinds) do
		local with = FUEL.on[kind] and uses.with[kind]
		if with then
			changed = true
			for _, k in ipairs({ "seq", "also", "others", "lasting" }) do if with[k] then out[k] = with[k] end end
			if with.add then
				local list = {}
				for _, x in ipairs(out.lasting or {}) do list[#list + 1] = x end
				for _, x in ipairs(with.add) do list[#list + 1] = x end
				out.lasting = list
			end
		end
	end
	if not changed then return spec, false end
	for _, k in ipairs({ "seq", "also", "others", "lasting" }) do for _, x in ipairs(out[k] or {}) do used[x[1]] = true end end
	out.needs = {}
	for label, why in pairs(spec.needs or {}) do if not used[label] then out.needs[label] = why end end
	return out, true
end

-- Skill không dùng được khi không có Charge mà tổ hợp đang đo không có cái nào.
function FUEL.starved()
	local now = FUEL.now
	return now ~= nil and now.uses.required and #now.kinds > 0 and not FUEL.on[now.kinds[1]]
end

-- Tổ hợp này có Charge hay Infusion để tiêu.
function FUEL.fed(set)
	for var in pairs(set) do if var:find("^fuel ") then return true end end
	return false
end

-- Đặt các ô của PoB theo tổ hợp: `set` là `UPTIME.combos(...).set`, chỉ đọc các ô "fuel ".
function FUEL.set(set)
	local now, input = FUEL.now, build.configTab.input
	if not now then return end
	FUEL.on = {}
	for var, v in pairs(set) do
		local kind = var:match("^fuel (%a+)$")
		if kind then FUEL.on[kind] = v end
	end
	for _, kind in pairs(FUEL.ONCE) do
		local g = FUEL.once(kind)
		if g then g.enabled = FUEL.on[kind] ~= nil end
	end
	for kind in pairs(FUEL.CHARGES) do
		local n = FUEL.on[kind]
		-- Đòn của Barrage: mức 1 là không có Charge nào để tiêu, mỗi mức sau thêm một.
		if kind == "Frenzy" and FUEL.on.Barrage then n = FUEL.on.Barrage - 1 end
		input["use" .. kind .. "Charges"], input["override" .. kind .. "Charges"] = n and n > 0 or nil, n and n > 0 and n or nil
	end
	if now.uses.config then input[now.uses.config] = FUEL.on[now.kinds[1] or ""] and true or nil end
end

-- Xong việc: build trở lại như khi không có Charge, Infusion nào, để ghi ra file.
function FUEL.release()
	if not FUEL.now then return end
	FUEL.set({})
	local group = build.skillsTab.socketGroupList[1]
	FUEL.quiet(false)
	FUEL.rebase(group, group.gemList[1])
	FUEL.now = nil
	build.configTab:BuildModList()
	rebuild()
end

-- Mức cao nhất của mọi loại, để biết trạng thái nào làm đổi số khi có Charge, Infusion.
function FUEL.top()
	local set = {}
	for _, c in ipairs(FUEL.now and FUEL.now.states or {}) do if c.level and (set[c.var] or 0) < c.level then set[c.var] = c.level end end
	return set
end

-- Các "trạng thái" cho `UPTIME`: mỗi loại một ô, skill tiêu hết một lần thì mỗi số Charge một mức. `cycle` đo lại vòng đánh.
function FUEL.states(cycle)
	local now, out = FUEL.now, {}
	if not now then return out end
	local function add(kind, levels)
		for level = 1, levels do out[#out + 1] = { var = "fuel " .. kind, value = level, level = level, kind = kind, share = 0, hunt = 0, event = "fuel " .. kind, fuel = true, from = {} } end
	end
	local function has(kind)
		for _, s in ipairs(now.sources) do if s.kind == kind and not s.never then return true end end
		return false
	end
	for _, kind in ipairs(now.kinds) do if has(kind) and not now.uses.none then add(kind, now.uses.all and now.most[kind] or 1) end end
	if now.barrage then add("Barrage", 1 + (has("Frenzy") and now.most.Frenzy or 0)) end
	if now.mark then add("Mark", 1) end
	for _, b in ipairs(now.buffs) do if b.opener then add(b.kind, 1) end end
	if now.storm and now.storm.opener then add("Storm", 1) end
	now.states = out
	-- Một lần dùng mất bao lâu ở từng mức.
	local function time(set)
		UPTIME.set({ set = set })
		cycle(false)
		return FUEL.use(build.calcsTab.mainOutput)
	end
	now.time.none = time({})
	now.load = FUEL.load(build.calcsTab.mainOutput)
	now.fight, now.walk = AIM.fight(build.calcsTab.mainOutput)
	for _, c in ipairs(out) do now.time[c.var .. c.level] = time({ [c.var] = c.level }) end
	if now.uses.required and #out > 0 then
		-- Một bầy thường chỉ cho một Charge. giả định: fuel_kill
		time({ [out[1].var] = 1 })
		now.fight, now.walk = AIM.fight(build.calcsTab.mainOutput)
	end
	-- "If you have consumed an Elemental Infusion Recently": PoB có ô nhưng không biết build có tiêu hay không.
	for _, kind in ipairs(now.kinds) do
		if not FUEL.CHARGES[kind] and has(kind) and not now.uses.none then
			out[#out + 1] = { var = "conditionInfusionConsumedRecently", value = true, recent = kind, share = 0, hunt = 0, event = "fuel " .. kind, fuel = true, from = {} }
			break
		end
	end
	-- Nhịp "vừa đủ": tạo đúng bằng số tiêu.
	for _, s in ipairs(now.sources) do
		if s.opener then
			local x, use = now.openers[s.opener], now.time.none
			-- Lâu hơn thì hết hạn trước khi tiêu kịp.
			local need = use * (now.uses.all and 1 or math.min(s.gain(s.least), math.max(1, now.lasts[s.kind] / use))) + s.busy
			x.extra = x.extra or {}
			x.extra[#x.extra + 1] = s.least
			if need > s.least then x.extra[#x.extra + 1] = need end
		end
	end
	UPTIME.set({ set = {} })
	return out
end

-- Nguồn này dùng cứ mấy giây một lần, ở các nhịp `every`.
function FUEL.every(s, every)
	return s.opener and math.max(every[s.opener] or math.huge, s.least) or s.alone and s.least or math.huge
end

function FUEL.states_of(states)
	local out = {}
	for _, c in ipairs(states) do if c.fuel then out[#out + 1] = c end end
	return out
end

-- Vòng đánh trung bình của các tổ hợp dùng phần skill khác nhau: ghép theo tên phần. `rows`: {{weight, out = CYCLE.measure}}.
function FUEL.cycle(rows)
	local out, at = {}, {}
	for k, v in pairs(rows[1].out) do out[k] = v end
	if not out.parts then return out end
	local parts, dps, time = setmetatable({}, { __jsontype = "array" }), 0, 0
	for _, x in ipairs(rows) do
		dps, time = dps + x.weight * num(x.out.dps), time + x.weight * num(x.out.time)
		for _, p in ipairs(x.out.parts or {}) do
			local one = at[p.label]
			if not one then
				one = { label = p.label, dps = 0, hits = p.hits, delay = p.delay }
				at[p.label], parts[#parts + 1] = one, one
			end
			one.dps = one.dps + x.weight * num(p.dps)
		end
	end
	out.dps, out.time, out.parts = dps, time, parts
	return out
end

-- Phần thời gian đánh ở từng mức của mỗi loại, khi các skill được bấm theo nhịp `every`, skill chính chỉ đánh trong phần `free`. `hunt`: lúc chạy map.
function FUEL.shares(every, free, hunt)
	local now, out = FUEL.now, {}
	for _, kind in ipairs(now.kinds) do out[kind] = {} end
	local pack = now.fight + now.walk
	-- Tổng số cái mỗi giây của một loại. `off`: đang tìm DPS khi không có cái nào.
	local function rate(kind)
		local sum = 0
		for _, s in ipairs(now.off and {} or now.sources) do
			if s.kind == kind and not s.never then
				local e = FUEL.every(s, every)
				-- Một bầy: mỗi skill giết quái cho một cái, vì chỉ tính nó kết liễu một con; mark lên quái thường cũng chỉ cho một. giả định: fuel_kill
				if s.kill then sum = sum + (hunt and 1 / pack or 0)
				elseif e < math.huge then sum = sum + (hunt and math.min(1, s.gain(e)) or s.gain(e)) / e end
			end
		end
		return sum
	end
	local barrage = now.barrage and every[now.barrage.opener] or math.huge
	for _, kind in ipairs(now.kinds) do
		-- Skill chính không được lợi gì lên boss thì Charge để dành cho Barrage.
		local mine = not (kind == "Frenzy" and barrage < math.huge and (now.uses.packs or now.uses.none))
		if mine then
			local levels = now.uses.all and now.most[kind] or 1
			local function time(n) return now.time["fuel " .. kind .. math.max(1, math.min(levels, math.floor(n + 0.5)))] or now.time.none end
			local function put(gain, e, active)
				local s = { gain = gain, every = e, free = active, use = time(math.min(gain, levels)), all = now.uses.all, most = now.most[kind], lasts = now.lasts[kind], keep = now.keep[kind] }
				local share, n = FUEL.cover(s)
				for k = 1, levels do out[kind][k] = math.min(1, (out[kind][k] or 0) + share * (now.uses.all and math.max(0, math.min(1, n - k + 1)) or 1)) end
			end
			if hunt then
				local g = rate(kind) * pack
				if g > 0 then put(g, now.fight, 1) end
			else
				for _, s in ipairs(now.off and {} or now.sources) do
					if s.kind == kind and not s.never and not s.kill then
						local e = FUEL.every(s, every)
						if e < math.huge then put(s.gain(e), e, free) end
					end
				end
			end
		end
	end
	if barrage < math.huge then
		local share = math.min(1, now.time.none / barrage / (hunt and now.fight / pack or free))
		local used = now.uses.packs or now.uses.none or not out.Frenzy
		local n = used and math.min(now.most.Frenzy, rate("Frenzy") * barrage) or 0
		out.Barrage = { share }
		for k = 1, now.most.Frenzy do out.Barrage[1 + k] = share * math.max(0, math.min(1, n - k + 1)) end
	end
	if now.mark then out.Mark = { FUEL.marked(now.mark, every[now.mark.opener] or math.huge, hunt and now.fight / pack or free) } end
	for _, b in ipairs(now.buffs or {}) do
		local e = b.opener and every[b.opener] or math.huge
		local share, gap
		if hunt then share = FUEL.activated_map(b, FUEL.hits(b, every, 1), e, now.fight, pack)
		else
			-- Thử nhiều nhịp thì cùng một phép tính lặp lại nhiều lần.
			local hits = FUEL.hits(b, every, free)
			local key = e .. " " .. hits.rate .. " " .. hits.hit
			b.seen = b.seen or {}
			b.seen[key] = b.seen[key] or { FUEL.activated(b, hits, e) }
			share, gap = b.seen[key][1], b.seen[key][2]
		end
		out[b.kind] = { share, gap = gap }
	end
	if now.storm and now.storm.opener then
		local e = every[now.storm.opener] or math.huge
		local mana, life = FUEL.spending(every)
		if hunt then out.Storm = { now.storm.idle and 0 or FUEL.storm_map(now.storm, e, mana, life, now.fight, pack) }
		else
			local share, hold, drain = FUEL.storm(now.storm, e, mana, life)
			out.Storm = { share, hold = hold, drain = drain }
		end
	end
	return out
end

-- `FUEL.shares` của một nhịp bấm: mọi trạng thái của nhịp đó (cùng bảng `every`) dùng chung một lần tính.
function FUEL.shared(every, free, hunt)
	local last = FUEL.now.last
	if not last or last.every ~= every or last.free ~= free or last.hunt ~= hunt or last.off ~= FUEL.now.off then
		last = { every = every, free = free, hunt = hunt, off = FUEL.now.off, shares = FUEL.shares(every, free, hunt) }
		FUEL.now.last = last
	end
	return last.shares
end

-- Nhịp này có gọi Mana Tempest không: trả {phần thời gian đánh trong bão, hold}, không gọi thì nil.
function FUEL.calls(every, free, hunt)
	local storm = FUEL.now and FUEL.now.storm
	if not storm or not storm.opener or (every[storm.opener] or math.huge) == math.huge then return nil end
	local on = FUEL.shared(every, free, hunt).Storm
	return on and on[1] > 0 and on or nil
end

-- Trạng thái một skill gây ra, tính theo vòng gọi bão: phần thời gian có nó lúc đánh trong bão, và lúc đánh ngoài bão. Vừa ra khỏi bão thì trạng thái gây
-- trong bão còn lại cho hết thời gian kéo dài. `off`, `on`: {chance, seconds} của mỗi lần trúng khi không có và khi có bão, `gap`: trung bình mấy
-- giây một lần trúng. Skill chính (`main`) chỉ trúng lúc đang đánh; skill mở đường, skill tự chạy coi như trúng đều cả vòng. giả định: storm_state
function FUEL.storm_held(storm, every, hold, off, on, gap, main)
	if gap == math.huge then return 0, 0 end
	local leave, inside = storm.leave, hold + storm.linger
	local live = every - storm.cast - leave
	local ends = inside + leave
	local rate = main and every / live / gap or 1 / gap
	-- Từ đầu vòng (vừa gọi bão xong) tới giây `t`: có bao nhiêu giây đánh trong bão, bao nhiêu giây đánh ngoài bão. Tính được cả `t` âm.
	local function spent(t)
		local n = math.floor(t / every)
		local x = t - n * every
		if not main then return n * ends + math.min(x, ends), n * (every - ends) + math.max(0, x - ends) end
		return n * inside + math.min(x, hold) + math.max(0, math.min(x - hold - leave, storm.linger)), n * (live - inside) + math.max(0, math.min(x - ends, live - inside))
	end
	-- Không lần trúng nào gây được, `n` lần trúng (có thể lẻ). Như `UPTIME.share`.
	local function miss(chance, n)
		chance = math.min(1, chance)
		local whole = math.floor(n + 1e-9)
		return (1 - chance) ^ whole * (1 - math.max(0, n - whole) * chance)
	end
	local function has(t)
		local a, b = spent(t)
		local a0, b0 = (spent(t - on.seconds)), select(2, spent(t - off.seconds))
		return 1 - miss(on.chance, (a - a0) * rate) * miss(off.chance, (b - b0) * rate)
	end
	-- mức app chọn: lấy trung bình ở 24 điểm cách đều.
	local within, without, points = 0, 0, 24
	for i = 1, points do
		local x = (i - 0.5) / points
		local t = x * inside
		within = within + has(t <= hold and t or t + leave) / points
		without = without + has(ends + x * (live - inside)) / points
	end
	return within, without
end

-- Như `UPTIME.held`, cho trạng thái của `FUEL.states`.
function FUEL.held(c, every, free, hunt)
	local shares = FUEL.shared(every, free, hunt)
	if c.recent then
		local now, most = FUEL.now, 0
		for _, kind in ipairs(now.kinds) do
			local uses = shares[kind][1] or 0
			most = math.max(most, UPTIME.share(uses, now.time.none / free, RECENTLY))
		end
		return most
	end
	return (shares[c.kind] or {})[c.level] or 0
end

-- Phòng thử build đang chọn skill phụ: DPS lên boss khi có các nguồn và Barrage đang gắn, và khi không tính chúng.
function FUEL.trial(cycle)
	local openers = {}
	if not FUEL.detect(openers) then return nil end
	UPTIME.now = { combos = {} }
	local ok, r = pcall(function()
		local states = FUEL.states(cycle)
		PACE.load = FUEL.now.load
		-- Trạng thái chỉ có nhờ bão (Shock của skill chính): không tính thì phòng thử chấm Mana Tempest thấp hơn thật.
		if FUEL.now.storm and FUEL.now.storm.opener then
			for _, c in ipairs((UPTIME.detect(build.mainSocketGroup))) do
				if c.stormy and build.configTab.input[c.var] == nil then states[#states + 1] = c end
			end
		end
		FUEL.purse(states)
		return UPTIME.plan(states, openers, function(set)
			local c = { set = set }
			UPTIME.now.combos[#UPTIME.now.combos + 1] = c
			UPTIME.set(c)
			cycle(false)
			return RESULT.dps(build.calcsTab.mainOutput)
		end)
	end)
	UPTIME.set({ set = {} })
	FUEL.release()
	UPTIME.now, PACE.load = nil, 1
	if not ok then error(r, 0) end
	return r
end

-- Gửi ra ngoài (`pobengine::advise::Fuel`).
function ASSUME.fuel()
	local list = setmetatable({}, { __jsontype = "array" })
	local now = FUEL.now
	if not now then
		-- Build của người chơi: PoB chỉ tính Charge, Infusion khi người chơi tích, và tích rồi thì coi như lần dùng nào cũng có.
		local uses, input = FUEL_USES[(FUEL.main_id())], build.configTab.input
		local once = setmetatable({}, { __jsontype = "array" })
		local main = build.calcsTab.mainEnv.player.mainSkill
		for _, kind in ipairs(FUEL.KINDS) do
			local g = FUEL.once(kind)
			if g and g.enabled and main and (kind ~= "Barrage" or main.skillTypes[SkillType.Barrageable]) then once[#once + 1] = kind end
		end
		if not uses and #once == 0 then return nil end
		uses = uses or { kinds = {} }
		-- PoB không trừ Mana bão hút: nói ra bão cần thêm bao nhiêu, và đứng mãi thì bao lâu cạn. Skill chính không nhận gì từ bão thì số của PoB đúng sẵn.
		local storm
		if FUEL.once("Storm") and once[#once] == "Storm" then
			local o = build.calcsTab.mainOutput
			local s = FUEL.storm_gem(FUEL.once("Storm"), o)
			local helps = FUEL.storm_helps(main, o)
			if not helps then once[#once] = nil end
			local attacks = not helps and main.skillTypes[SkillType.Attack] and FUEL.storm_attacks() or nil
			if helps or attacks then storm = { skill = "Mana Tempest", base = s.base, grow = s.more * (s.mana + s.life), dry = FUEL.storm_dry(s, s.mana, s.life), attacks = attacks } end
			if not storm and #once == 0 and #uses.kinds == 0 then return nil end
		end
		for _, kind in ipairs(uses.kinds) do
			local ticked = FUEL.CHARGES[kind] and input["use" .. kind .. "Charges"] or uses.config and input[uses.config]
			list[#list + 1] = { kind = kind, share = 0, ticked = ticked and true or nil }
		end
		return { counted = true, once = once, storm = storm, kinds = list, required = uses.required, none = uses.none and uses.why or uses.packs and "packs" or nil }
	end
	local plan, never = UPTIME.now.plan, {}
	for _, s in ipairs(now.sources) do if not s.kind then never[#never + 1] = { skill = s.name, why = s.never } end end
	for _, kind in ipairs(now.kinds) do
		local k = { kind = kind, share = 0, hunt = 0, sources = setmetatable({}, { __jsontype = "array" }), blocked = setmetatable({ unpack(never) }, { __jsontype = "array" }) }
		for _, c in ipairs(now.states) do if c.kind == kind and c.level == 1 then k.share, k.hunt = c.share, c.hunt end end
		for _, s in ipairs(now.sources) do
			if s.kind == kind then
				local e = plan and FUEL.every(s, plan.every) or math.huge
				if s.never or s.kill then k.blocked[#k.blocked + 1] = { skill = s.name, why = s.never or "kill" }
				elseif e < math.huge then
					local gain = s.gain(e)
					-- mức app chọn: dưới 1% một cái mỗi lần thì coi như không cho gì.
					if gain > 0.01 then k.sources[#k.sources + 1] = { skill = s.name, every = e, gain = gain, busy = s.busy / e, timed = s.timed } end
				end
			end
		end
		list[#list + 1] = k
	end
	local barrage = now.barrage and plan and plan.every[now.barrage.opener]
	local mark = now.mark and plan and plan.every[now.mark.opener]
	local marks = setmetatable({}, { __jsontype = "array" })
	for _, b in ipairs(now.buffs) do
		local e = plan and b.opener and plan.every[b.opener] or math.huge
		local on = e < math.huge and FUEL.shares(plan.every, plan.free)[b.kind] or { 0 }
		local hunt = 0
		for _, c in ipairs(now.states) do if c.kind == b.kind then hunt = c.hunt end end
		-- `never`: không skill nào trong build tích được thanh đó.
		marks[#marks + 1] = { skill = b.name, state = b.kind, share = on[1], hunt = hunt, every = e < math.huge and e or nil, gap = on.gap, never = #b.from == 0 or nil }
	end
	local storm
	if now.storm then
		local e = plan and now.storm.opener and plan.every[now.storm.opener] or math.huge
		local on = e < math.huge and FUEL.shares(plan.every, plan.free).Storm or { 0 }
		local hunt = 0
		for _, c in ipairs(now.states) do if c.kind == "Storm" then hunt = c.hunt or 0 end end
		-- `never`: skill chính không phải spell tốn Mana.
		storm = {
			skill = now.storm.name, share = on[1], hunt = hunt, every = e < math.huge and e or nil, hold = on.hold, drain = on.drain,
			never = not now.storm.opener or nil,
		}
	end
	return {
		storm = storm, marks = marks, kinds = list, required = now.uses.required, none = now.uses.none and now.uses.why or now.uses.packs and "packs" or nil,
		without = plan and plan.without or nil, barrage = barrage and barrage < math.huge and barrage or nil,
		mark = mark and mark < math.huge and mark or nil,
	}
end

-- Skill chính không làm gì được boss đánh một mình (`FUEL_ALONE`). `counted`: DPS đang hiện vẫn là số của PoB, như thể lúc nào cũng có xác hay quái
-- sắp chết (build của người chơi); phòng thử build thì tính DPS lên boss là 0.
function ASSUME.alone()
	local id, main = FUEL.main_id()
	local why = FUEL_ALONE[id]
	return why and { skill = main.activeEffect.grantedEffect.name, why = why, counted = UPTIME.now == nil } or nil
end

-- Đội đệ: đang tính mấy con, đếm bằng cách nào, bao nhiêu phần thời gian chúng còn sống. `full` là DPS khi cả đội luôn sống. `life`, `hit`: máu
-- và đòn lớn nhất một đệ chịu được, đúng số của PoB. `commands`: skill Command không được tính.
function ASSUME.minions(read)
	local o, main = build.calcsTab.mainOutput, MINION.of(build.calcsTab.mainEnv.player)
	if not main or not o.Minion or not o.MinionHow then return nil end
	local up, dps, one, hits = MINION.up(o), read(o), o.Minion, {}
	local count, commands = o.MinionCount, setmetatable({}, { __jsontype = "array" })
	for _, s in ipairs(main.minion.activeSkillList) do
		if s ~= main.minion.mainSkill and MINION.commanded(s) then commands[#commands + 1] = s.activeEffect.grantedEffect.name end
	end
	local _, hit = RESULT.hits(one)
	local revive = o.MinionRevive
	return {
		count = count, how = o.MinionHow, cost = num(o.MinionCost) > 0 and o.MinionCost or nil, spirit = num(o.Spirit),
		source = o.MinionSource, rate = o.MinionRate, burst = o.MinionBurst, lasts = o.MinionLasts, limit = o.MinionHow == "fire" and num(o.ActiveMinionLimit) or nil,
		up = up, lives = revive and MINION.LIVES or nil, revive = revive, undying = main.skillTypes[SkillType.MinionsAreUndamagable] or nil,
		full = dps / up, dps = dps, each = count > 0 and dps / up / count or num(one.CombinedDPS),
		life = not main.skillTypes[SkillType.MinionsAreUndamagable] and num(one.Life) or nil,
		hit = not main.skillTypes[SkillType.MinionsAreUndamagable] and hit > 0 and hit < math.huge and hit or nil,
		skill = main.minion.mainSkill.activeEffect.grantedEffect.name, commanded = MINION.commanded(main.minion.mainSkill) or nil, commands = commands,
	}
end

function ASSUME.list(read)
	return { minions = ASSUME.minions(read), fuel = ASSUME.fuel(), alone = ASSUME.alone(), states = ASSUME.states(), openers = ASSUME.openers(), killed = UPTIME.now and UPTIME.now.killed and true or nil, fed = ASSUME.fed(), usage = ASSUME.usage(), crit_ramp = ASSUME.crit_ramp(), darkness = ASSUME.darkness(), empowered = ASSUME.empowered(), mana = ASSUME.mana(), life = ASSUME.life(), mana_full = ASSUME.mana_full(), boss = ASSUME.boss(read), penalty = ASSUME.penalty_now(), flames = ASSUME.flames(read), shades = ASSUME.shades(), stealth = ASSUME.stealth(), category = FAMILY.unsure() }
end

-- Dòng nói đòn đánh gây Impale (khác với dòng chỉ làm Impale mạnh thêm).
function CHECK.inflicts_impale(line)
	return line:find("Impales? on Hit") or line:find("Impales? %d+ times? on Hit") or line:find("chance to Impale")
		or line:find("inflicts? %d* ?Impale") or line:find("Impales? enem") or false
end

-- Skill nào đó, support, node hay món đồ đang dùng có gây Impale không. `env` là lần tính của PoB đang xét.
local lineImpales = {}
function AMBUSH.impales(env)
	for _, active in ipairs(env.player.activeSkillList) do
		for _, e in ipairs(active.effectList) do if AMBUSH.effect_ways(e.grantedEffect) then return true end end
	end
	local function line(l)
		if lineImpales[l] == nil then lineImpales[l] = CHECK.inflicts_impale(l) and true or false end
		return lineImpales[l]
	end
	for _, node in pairs(env.allocNodes) do for _, l in ipairs(node.sd or {}) do if line(l) then return true end end end
	for _, item in pairs(env.player.itemList) do
		for _, list in ipairs({ item.enchantModLines or {}, item.runeModLines or {}, item.implicitModLines or {}, item.explicitModLines or {} }) do
			for _, l in ipairs(list) do if line(l.line) and item:CheckModLineVariant(l) then return true end end
		end
	end
	return false
end

-- Dòng này cho chính bạn Rage không. Dòng chỉ dùng Rage ("Every Rage also grants"), cho đồng đội, hoặc chỉ làm nguồn khác mạnh hơn thì
-- không tính. Inner Rage đổi Darkness đã tiêu thành Rage nên không tranh chỗ lúc nạp.
function CHECK.gives_rage(line)
	if line:find("Rage spent", 1, true) then return false end
	return (line:find("^Gain [%d%.%-%(%)]+ Rage") or line:find("^Regenerate [%d%.]+ Rage per second") or line:find("^Regenerate [%d%.]+%% of your maximum Rage per second")
		or line:find("^Supported Skills grant %d+ Rage") or line:find("also grant Gain [%d%.%-%(%)]+ Rage") or line:find("^Buff grants %d+ Rage")
		or line:find("^Each Remnant grants %d+ Rage") or line:find("^Warcries grant [%d%.%-%(%)]+ Rage")) and true or false
end

-- Những chỗ nên xem lại, không đổi được bằng số đo:
-- {kind = "idle", name, need, spirit}: skill giữ Spirit mà build không có thứ để nó chạy;
-- {kind = "rage", from, name, slot, line}: dòng cho Rage trong build dùng Darkness (hai thứ tranh chỗ nhau). `from` là "item", "passive",
-- "support" (`slot` là skill nó gắn vào) hoặc "skill".
function CHECK.notices()
	local out, darkness = setmetatable({}, { __jsontype = "array" }), false
	local env = build.calcsTab.mainEnv
	local impale = AMBUSH.impales(env)
	-- Build có thể sống bằng Darkness nhờ cây (Dark Fortune) hoặc support (Conceal, Dark Torture), không chỉ nhờ skill.
	darkness = env.player.modDB:Sum("BASE", nil, "DarknessRegen") > 0
	each_gem(function(gem)
		local text = gem.grantedEffect.description or ""
		if text:find("Darkness") and (not gem.grantedEffect.support or text:find("grant you Darkness") or text:find("spend Darkness")) then darkness = true end
		if text:find("extracting Impales") and gem.grantedEffect.skillTypes and gem.grantedEffect.skillTypes[SkillType.HasReservation] and not impale then
			out[#out + 1] = { kind = "idle", name = gem.name, need = "Impale" }
		end
	end)
	if darkness then
		each_line(function(l, name, slot)
			if name and CHECK.gives_rage(l) then out[#out + 1] = { kind = "rage", from = "item", name = name, slot = slot, place = SOCKET.place(slot), line = l } end
		end)
		local seen = {}
		local function add(from, name, slot, l)
			local key = from .. name .. slot .. l
			if CHECK.gives_rage(l) and not seen[key] then
				seen[key] = true
				out[#out + 1] = { kind = "rage", from = from, name = name, slot = slot, line = l }
			end
		end
		-- Danh sách node lúc PoB tính: có cả notable gắn lên dây chuyền.
		for _, id in ipairs(sorted_keys(env.allocNodes)) do
			local node = env.allocNodes[id]
			for _, l in ipairs(node.sd or {}) do add("passive", node.dn or "", "", l) end
		end
		-- `effectList` chỉ có support thật sự gắn được.
		for _, active in ipairs(env.player.activeSkillList) do
			-- Gọi theo tên gem, vì một gem có thể gồm nhiều skill (Shade của nó).
			local main, inst = active.activeEffect.grantedEffect, active.activeEffect.srcInstance
			local gem = inst and inst.gemData and inst.gemData.name or main.name
			for _, e in ipairs(active.effectList) do
				local support = e.grantedEffect.support
				for _, l in ipairs((CODEX.gem_lines(e.grantedEffect, e.level))) do
					add(support and "support" or "skill", e.grantedEffect.name, support and gem or "", l)
				end
			end
		end
	end
	-- Bỏ skill không chạy thì được lại bao nhiêu Spirit.
	for _, n in ipairs(out) do
		if n.kind == "idle" then
			local was = num(build.calcsTab.mainOutput.SpiritUnreserved)
			for _, g in ipairs(build.skillsTab.socketGroupList) do
				local first = g.enabled and g.gemList[1]
				if first and first.gemData and first.gemData.name == n.name then
					g.enabled = false
					rebuild()
					n.spirit = num(build.calcsTab.mainOutput.SpiritUnreserved) - was
					g.enabled = true
					rebuild()
				end
			end
		end
	end
	return out
end

-- Thứ một skill cần có sẵn trong build thì mới chạy: có chữ này trong mô tả mà build không nhắc tới thì không nêu.
CHECK.NEEDS = { "Rage", "Runic Ward", "Impale", "Remnant", "Darkness", "Minion", "Companion", "Totem", "Volatility", "Shapeshift", "Shield", "Invocation", "Corpse", "Charges" }

-- Spirit còn trống mà không aura nào PoB đo thấy có ích: nêu các skill vừa Spirit, đủ thuộc tính và chạy được với build,
-- để người chơi tự chọn. nil khi không còn đủ cho skill nào.
function CHECK.spare(used, level)
	local base = build.calcsTab.mainOutput
	local free = num(base.SpiritUnreserved)
	if free < AURA_COST then return nil end
	local has, shares = {}, AIM.split(base)
	local function mention(text) for _, k in ipairs(CHECK.NEEDS) do if text:find(k) then has[k] = true end end end
	each_line(mention)
	each_gem(function(gem) mention(gem.grantedEffect.description or "") mention(gem.name) end)
	local groups, options = build.skillsTab.socketGroupList, setmetatable({}, { __jsontype = "array" })
	local calcFunc = build.calcsTab:GetMiscCalculator()
	for _, key in ipairs(sorted_keys(data.gems)) do
		local gem = data.gems[key]
		local e = gem.grantedEffect
		local cost = e and not e.support and not e.hidden and e.skillTypes and e.skillTypes[SkillType.Persistent] and spirit_cost(e, level)
		local fits = cost and cost > 0 and cost <= free and not e.skillTypes[SkillType.Minion] and gem.gameId and not used[gem.gameId] and not gem.name:find("DNT")
		local text = e and e.description or ""
		for _, k in ipairs(fits and CHECK.NEEDS or {}) do if not has[k] and (text:find(k) or gem.name:find(k)) then fits = false end end
		-- Skill của hệ sát thương khác hệ build đang dùng. giả định: spare_share
		for _, typ in ipairs(fits and { "Fire", "Cold", "Lightning", "Chaos" } or {}) do
			if gem.tags and gem.tags[typ:lower()] and num(shares[typ]) < 0.1 then fits = false end
		end
		if fits then
			local g = { enabled = true, gemList = { new_gem(gem, level) }, label = "", mainActiveSkill = 1, mainActiveSkillCalcs = 1, slotEnabled = true }
			build.skillsTab:ProcessSocketGroup(g)
			groups[#groups + 1] = g
			local ok, o = pcall(calcFunc, nil, false, nil, false)
			table.remove(groups)
			if ok and attribute_lack(o) <= attribute_lack(base) and num(o.SpiritUnreserved) >= 0 then
				-- Có dùng được với vũ khí đang cầm không thì phải dựng lại build mới biết.
				groups[#groups + 1] = g
				rebuild()
				if castable(gem) then options[#options + 1] = { name = gem.name, spirit = free - num(o.SpiritUnreserved), text = text } end
				drop_group(g)
			end
		end
	end
	rebuild()
	return #options > 0 and { free = free, options = options } or nil
end

-- Rune cho các ổ còn trống của đồ đang mặc: gắn được ngay, không đợi thay đồ.
function CHECK.empty_runes(w)
	local out, used, undo = setmetatable({}, { __jsontype = "array" }), {}, {}
	local itemsTab, held = build.itemsTab, JUDGE.ref
	JUDGE.anchor(build.calcsTab.mainOutput)
	for _, name in ipairs(SOCKET.SLOTS) do
		local item = itemsTab.items[itemsTab.slots[name].selItemId]
		for _, rune in ipairs(item and item.runes or {}) do used[SOCKET.id(rune)] = (used[SOCKET.id(rune)] or 0) + 1 end
	end
	for _, name in ipairs(SOCKET.SLOTS) do
		local old = player_snapshot(build.calcsTab.mainOutput)
		local r, _, item = SOCKET.runes(name, w, used, true)
		if r then
			for _, rune in ipairs(r.runes) do used[SOCKET.id(rune)] = (used[SOCKET.id(rune)] or 0) + 1 end
			undo[name] = itemsTab.slots[name].selItemId
			itemsTab:AddItem(item, true)
			itemsTab.slots[name]:SetSelItemId(item.id)
			itemsTab:PopulateSlots()
			rebuild()
			local now = player_snapshot(build.calcsTab.mainOutput)
			JUDGE.accept(build.calcsTab.mainOutput, JUDGE.UP.rune)
			r.reason = TRUST.runes(TRUST.take(), name, item, r)
			r.new_item = false
			r.results = { before = old.result, after = now.result }
			out[#out + 1] = r
		end
	end
	JUDGE.ref = held
	for name, id in pairs(undo) do itemsTab.slots[name]:SetSelItemId(id) end
	itemsTab:PopulateSlots()
	rebuild()
	return out
end

-- Notable đáng gắn lên dây chuyền đang đeo, đo bằng PoB. `skip`: tên các notable build sẽ cộng trên cây.
-- `picks` xếp theo ích lợi; cái đầu là cái nên gắn, các cái sau để chọn theo giá emotion.
function INSTIL.advise(w, skip)
	local item = build.itemsTab.items[build.itemsTab.slots["Amulet"].selItemId]
	if not item or INSTIL.locked(item) then return nil end
	local function array(t) return setmetatable(t, { __jsontype = "array" }) end
	local calc = build.calcsTab:GetMiscCalculator()
	local function measure(it, node)
		local ok, o = pcall(calc, { repSlotName = "Amulet", repItem = it, addNodes = node and { [node] = true } or nil }, false, nil, false)
		local v = ok and objective(o, w) or -math.huge
		return v == v and v < math.huge and v or -math.huge, ok and o
	end
	local now = INSTIL.names(item)
	local was, base = measure(item)
	local ref = playing and JUDGE.mark(base)
	-- Build của người chơi: theo luật `JUDGE`, so với dây chuyền đang đeo. Thứ có được có mất thì để dành cho mục Đánh đổi.
	local function call(o) return JUDGE.call(ref, JUDGE.mark(o), JUDGE.UP.instil, gearLater) end
	local function worth(v, o)
		if not ref then return v - was >= INSTIL.MIN_GAIN end
		return o and call(o) ~= "worse" and call(o) ~= "same"
	end
	-- Hết chỗ thì thay notable ít ích nhất.
	local keep, bare, gone = now, item, nil
	if #now >= INSTIL.room(item) then
		local least
		for i = 1, #now do
			local names = {}
			for j, n in ipairs(now) do if j ~= i then names[#names + 1] = n end end
			local without = INSTIL.with(item, names)
			local v = measure(without)
			if not least or v > least then least, keep, bare, gone = v, names, without, now[i] end
		end
	end
	local taken = {}
	for _, n in ipairs(now) do taken[n:lower()] = true end
	for n in pairs(skip or {}) do taken[n:lower()] = true end
	for _, n in pairs(build.spec.allocNodes) do taken[(n.dn or ""):lower()] = true end
	local list = {}
	for _, id in ipairs(sorted_keys(build.spec.nodes)) do
		local node = build.spec.nodes[id]
		local known = node.dn and build.spec.tree.notableMap[node.dn:lower()]
		if node.type == "Notable" and node.recipe and #node.recipe > 0 and known and known.id == node.id and not taken[node.dn:lower()] then
			local v, o = measure(bare, node)
			if worth(v, o) then list[#list + 1] = { node = node, v = v } end
		end
	end
	table.sort(list, function(x, y) return x.v > y.v or (x.v == y.v and x.node.dn < y.node.dn) end)
	local emotion = {}
	for _, e in pairs(data.emotions) do
		if not e.radiusJewel then emotion[e.name:match("%S+$")] = e.name end
	end
	local picks, trades = array({}), {}
	for _, c in ipairs(list) do
		if #picks == INSTIL.MOST then break end
		-- Đo lại bằng chính dây chuyền đã gắn, đúng như người chơi sẽ có.
		local names = { unpack(keep) }
		names[#names + 1] = c.node.dn
		local v, o = measure(INSTIL.with(item, names))
		if worth(v, o) then
			local emotions = array({})
			for i, e in ipairs(c.node.recipe) do emotions[i] = emotion[e] or e end
			local lines, unknown = CODEX.text_lines(c.node.sd)
			local function again(calc) return calc({ repSlotName = "Amulet", repItem = INSTIL.with(item, names) }, false, nil, false) end
			local into, why = picks, nil
			if ref and call(o) == "trade" then
				into = {}
				trades[#trades + 1] = { kind = "anoint", name = c.node.dn, slot = "Amulet", from = gone, lines = array(lines), unmeasured = array(unknown or {}), o = o, again = again }
			end
			if into == picks and ref then
				why = TRUST.probe(base, o, again, function(a, b) return JUDGE.call(a, b, JUDGE.UP.instil, gearLater) == "better" end)
				if TRUST.only_packs(ref, ref, JUDGE.mark(o), JUDGE.UP.instil) then why.rests[1] = "pack_hits" end
				local old = gone and build.spec.tree.notableMap[gone:lower()]
				why.lost = array(old and select(2, CODEX.text_lines(old.sd)) or {})
			end
			into[#into + 1] = { name = c.node.dn, lines = array(lines), unmeasured = array(unknown or {}), emotions = emotions, gain = v - was, after = player_snapshot(o), reason = why }
		end
	end
	if #picks == 0 then return nil, trades, base end
	table.sort(picks, function(x, y) return x.gain > y.gain or (x.gain == y.gain and x.name < y.name) end)
	return { item = item.name, replaces = gone, keep = array(keep), base = player_snapshot(base), picks = picks }, trades, base
end

-- Mặc lại phần hoàn thiện đã lưu.
function KIT.wear(kit, level)
	local itemsTab = build.itemsTab
	local function put(slot, item)
		itemsTab:AddItem(item, true)
		itemsTab.slots[slot]:SetSelItemId(item.id)
	end
	for _, list in ipairs({ kit.jewels or {}, kit.flasks or {} }) do
		for _, p in ipairs(list) do if itemsTab.slots[p.slot] then put(p.slot, new("Item"):Item(piece_text(p, level))) end end
	end
	for _, r in ipairs(kit.runes or {}) do
		local item = itemsTab.items[itemsTab.slots[r.slot].selItemId]
		if item then put(r.slot, SOCKET.with(item:BuildRaw(), r.runes)) end
	end
	local amulet = itemsTab.items[itemsTab.slots["Amulet"].selItemId]
	if amulet and kit.anoints and kit.anoints[1] then put("Amulet", INSTIL.with(amulet, { kit.anoints[1].name })) end
	itemsTab:PopulateSlots()
	rebuild()
end

-- Chưa làm phần hoàn thiện thì đeo sẵn flask tốt nhất của level đó theo quy tắc `FLASK`, vì Mana và Life từ flask tính theo flask đang đeo.
-- `level` để trống: tháo ra, trước khi chọn flask riêng cho build.
function KIT.flasks(level)
	for i, sub in ipairs({ "Life", "Mana" }) do
		local slot, best, bestV = build.itemsTab.slots["Flask " .. i], nil, 0
		local key = level and sub .. level
		if key and not KIT.planned[key] then
			local function value(x) return FLASK.flask(x, { Life = math.huge, Mana = math.huge }, FLASK.NOBODY) end
			for _, base in ipairs(FLASK.bases("Flask", sub, level)) do
				local p, v = FLASK.best(base, value, level)
				if p and v > bestV then best, bestV = p, v end
			end
			KIT.planned[key] = best
		end
		local item = key and KIT.planned[key] and piece_item(KIT.planned[key], level)
		if item then build.itemsTab:AddItem(item, true) end
		slot:SetSelItemId(item and item.id or 0)
	end
	build.itemsTab:PopulateSlots()
	rebuild()
end

-- Cộng thêm ổ jewel khi jewel ở đó đáng hơn các node lá ít ích nhất phải bỏ để có điểm. Trả về các jewel đã mặc.
function KIT.jewels(w, req)
	local spec, itemsTab = build.spec, build.itemsTab
	local worn = setmetatable({}, { __jsontype = "array" })
	local function score() return objective(build.calcsTab.mainOutput, w) end
	local function fill(slot)
		local piece = best_piece(slot, req, w, math.huge)
		if not piece or #piece.mods == 0 then return nil end
		wear(slot, piece, req.level)
		return piece
	end
	local function keep(slot, piece, gain)
		local p = gear_list(w, req, { [slot] = piece }, { slot })[1]
		p.place, p.gain, p.kind = SOCKET.place(slot), gain, "Jewel"
		worn[#worn + 1] = p
	end
	for _, slot in ipairs(SOCKET.jewels()) do
		local was = score()
		local piece = fill(slot)
		if piece then keep(slot, piece, score() - was) end
	end
	-- Jewel mẫu để so các ổ với nhau; ổ được chọn thì dựng lại jewel riêng.
	local sample
	while #worn < GEAR.now.sockets do
		local near = {}
		for _, node in pairs(spec.nodes) do
			local ok = node.type == "Socket" and not node.alloc and not node.ascendancyName and node.path and #node.path > 0 and #node.path <= KIT.PATH
				and itemsTab.slots["Jewel " .. node.id] and known_path(node.path)
			for _, p in ipairs(ok and node.path or {}) do if p ~= node and not movable(p) then ok = false end end
			if ok then near[#near + 1] = node end
		end
		table.sort(near, function(x, y) return #x.path < #y.path or (#x.path == #y.path and x.id < y.id) end)
		if #near == 0 then break end
		local calc = build.calcsTab:GetMiscCalculator()
		local was = score()
		local ls = leaves(spec)
		for _, n in ipairs(ls) do n.rg_loss = was - objective(calc({ removeNodes = { [n] = true } }, false, nil, false), w) end
		table.sort(ls, function(x, y) return x.rg_loss < y.rg_loss or (x.rg_loss == y.rg_loss and x.id < y.id) end)
		-- Thử một ổ; `make` dựng jewel cho ổ đó. Trả về jewel và mức tăng.
		local function try(node, make)
			local path, removed, list = { unpack(node.path) }, {}, {}
			local inPath = set_of(path)
			for _, l in ipairs(ls) do
				if #list == #path then break end
				if not inPath[l] and l.alloc then removed[l], list[#list + 1] = true, l end
			end
			if #list < #path or not still_attached(path, removed) then return nil end
			for _, l in ipairs(list) do spec:DeallocNode(l) end
			spec:AllocNode(node)
			rebuild()
			local piece = make("Jewel " .. node.id)
			return piece, piece and score() - was
		end
		local undo, best, bestGain = spec:CreateUndoState(), nil, SOCKET.JEWEL_GAIN
		local function back(id)
			spec:RestoreUndoState(undo)
			itemsTab.slots["Jewel " .. id]:SetSelItemId(0)
			itemsTab:PopulateSlots()
			rebuild()
		end
		for i = 1, math.min(KIT.TRY, #near) do
			local id = near[i].id
			local piece, gain = try(near[i], function(slot)
				if not sample then sample = fill(slot) else wear(slot, sample, req.level) end
				return sample
			end)
			if piece and gain > bestGain then best, bestGain = id, gain end
			back(id)
		end
		if not best then break end
		local piece, gain = try(spec.nodes[best], fill)
		if not piece or gain < SOCKET.JEWEL_GAIN then back(best) break end
		keep("Jewel " .. best, piece, gain)
	end
	return worn
end

-- {…PobRequest có items, weight} -> phần hoàn thiện của build đó, kèm cây sau khi cộng thêm ổ jewel.
function runeglass_lab_kit(json)
	return runeglass_lab_run(json, function(req)
		local w = math.min(1, math.max(0, tonumber(req.weight) or 0.5))
		knownNodes = req.known_nodes and set_ids(req.known_nodes)
		req.kit = nil
		lab_load(req)
		FUEL.hush(true)
		-- Lượt trước ra build còn dưới 75% kháng nguyên tố: chọn lại, lần này mỗi điểm thiếu mất 5%, hơn phần tăng của một rune hay một jewel.
		-- giả định: resist_loss_fill
		if req.fill then resistPenalty = 0.05 end
		apply_conditions(detect_conditions(UPTIME.mode(req)))
		KIT.cycle(req)
		attributeSlack = 0
		local jewels = KIT.jewels(w, req)
		local runes, used = setmetatable({}, { __jsontype = "array" }), {}
		for _, name in ipairs(SOCKET.SLOTS) do
			local r, _, item = SOCKET.runes(name, w, used)
			if r then
				for _, rune in ipairs(r.runes) do used[SOCKET.id(rune)] = (used[SOCKET.id(rune)] or 0) + 1 end
				build.itemsTab:AddItem(item, true)
				build.itemsTab.slots[name]:SetSelItemId(item.id)
				build.itemsTab:PopulateSlots()
				rebuild()
				local others = setmetatable({}, { __jsontype = "array" })
				for i, o in ipairs(r.others) do others[i] = o.name end
				runes[#runes + 1] = { slot = name, runes = r.runes, lines = r.lines, others = others }
			end
		end
		local anoints = setmetatable({}, { __jsontype = "array" })
		local instil = GEAR.now.anoint and INSTIL.advise(w)
		for i, p in ipairs(instil and instil.picks or {}) do anoints[i] = { name = p.name, lines = p.lines, emotions = p.emotions, unmeasured = p.unmeasured } end
		local flasks = setmetatable({}, { __jsontype = "array" })
		KIT.flasks()
		for _, p in ipairs(FLASK.advise(req.level).picks) do flasks[#flasks + 1] = p end
		return { nodes = allocated_nodes(), jewels = jewels, runes = runes, anoints = anoints, flasks = flasks }
	end)
end

-- Dòng của mọi skill đang bật và của node Ascendancy đang cộng mà PoB lẫn app đều không tính. Skill chính đứng đầu.
-- `pobengine::advise` bỏ bớt dòng không ảnh hưởng sát thương hay sống sót.
-- Dòng app biết tính nhưng đang bỏ qua, vì build chưa bật điều kiện của nó trong PoB (hồi Darkness của Grim Bargain).
function CODEX.switched_off(e, level)
	if build.calcsTab.mainEnv.player.modDB:Flag(nil, "Condition:" .. AMBUSH.REGEN.need) then return nil end
	local out = CODEX.list()
	for _, set in ipairs(e.statSets or {}) do
		local row = set.levels and (set.levels[level] or set.levels[1]) or {}
		local v
		for _, s in ipairs(set.constantStats or {}) do if s[1] == AMBUSH.REGEN.stat then v = s[2] end end
		for i, name in ipairs(set.stats or {}) do if name == AMBUSH.REGEN.stat then v = row[i] end end
		local ok, text = pcall(data.describeStats, { [AMBUSH.REGEN.stat] = v }, set.statDescriptionScope)
		for _, l in ipairs(v and ok and text or {}) do out[#out + 1] = plain_line(l) end
	end
	return #out > 0 and out or nil
end

function CODEX.uncounted(main)
	local out, seen = CODEX.list(), {}
	local function skill(inst)
		local spec = CYCLES[inst.gemData.grantedEffect.id]
		local counted = set_of(spec and spec.counts or {})
		for _, e in ipairs(inst.gemData.grantedEffectList) do
			if not e.support and not seen[e.name] then
				seen[e.name] = true
				local _, unknown = CODEX.gem_lines(e, inst.level, counted)
				if unknown then out[#out + 1] = { name = e.name, kind = "skill", lines = unknown } end
				local off = CODEX.switched_off(e, inst.level)
				if off then out[#out + 1] = { name = e.name, kind = "skill", lines = off, off = true } end
			end
		end
	end
	skill(main)
	-- PoB tự thêm đòn đánh thường của vũ khí vào mọi build, người chơi không chọn nó.
	each_gem(function(_, group, inst) if group.source ~= "Default Attack" then skill(inst) end end)
	for _, id in ipairs(sorted_keys(build.spec.allocNodes)) do
		local node = build.spec.allocNodes[id]
		if node.ascendancyName and node.type ~= "AscendClassStart" then
			local _, unknown = CODEX.text_lines(node.sd)
			if unknown then out[#out + 1] = { name = node.dn, kind = "ascendancy", lines = unknown } end
		end
	end
	return out
end

-- Dòng của một món mà PoB đọc không hết.
function TRUST.unknown(l)
	return l.extra or not l.modList or #l.modList == 0
end

-- Dòng PoB không tính của món bị thay: mất nó thì số đo không thấy.
function TRUST.lost_lines(why, item)
	for _, list in ipairs(item and { item.implicitModLines or {}, item.explicitModLines or {} } or {}) do
		for _, l in ipairs(list) do if item:CheckModLineVariant(l) and TRUST.unknown(l) then why.lost[#why.lost + 1] = l.line end end
	end
	return why
end

-- Dòng PoB không tính của các node thêm vào và bỏ đi (`drop`: danh sách hoặc tập hợp).
function TRUST.unread(why, add, drop)
	local function read(node, into)
		local _, unknown = CODEX.text_lines(node.sd)
		for _, l in ipairs(unknown or {}) do into[#into + 1] = l end
	end
	for _, n in ipairs(add) do read(n, why.missing) end
	for k, n in pairs(drop or {}) do read(type(n) == "table" and n or k, why.lost) end
	table.sort(why.lost)
	return why
end

-- Node nào làm mặt nào tăng. Build đang mở đã có `add`.
function TRUST.nodes(why, add, drop)
	if not why then return nil end
	local calc, parts = build.calcsTab:GetMiscCalculator(), {}
	for i, n in ipairs(add) do
		parts[i] = { text = n.dn .. ": " .. table.concat(CODEX.parts(n.sd or {}), "; "), without = function() return calc({ removeNodes = { [n] = true } }, false, nil, false) end }
	end
	return TRUST.effects(TRUST.unread(why, add, drop), build.calcsTab.mainOutput, parts)
end

-- Support app sẽ chọn ở mức khác, kèm dòng PoB không tính của nó: phần Rust chỉ giữ điều kiện và mặt trái.
function TRUST.rival(gem)
	return { name = gem.name, limits = select(2, CODEX.gem_lines(gem.grantedEffect, 1)) or TRUST.list() }
end

-- Dòng của gem mới, và dòng PoB không tính của gem mới và gem cũ. Cùng một gem lên level thì chỉ nêu dòng đổi.
function TRUST.gem(why, new, level, old, old_level)
	if not why then return nil end
	local function read(gem, at)
		local lines, unknown = CODEX.gem_lines(gem.grantedEffect, at)
		return lines, set_of(unknown or {})
	end
	local lines, unknown = read(new, level)
	local before, gone = {}, {}
	if old then before, gone = read(old, old_level) end
	before = set_of(before)
	for _, l in ipairs(lines) do
		if unknown[l] then
			if new ~= old then why.missing[#why.missing + 1] = l end
		elseif not (new == old and before[l]) then why.lines[#why.lines + 1] = { text = l, gain = 0 } end
	end
	-- Viên mới cũng có đúng dòng đó thì không mất gì.
	for _, l in ipairs(sorted_keys(gone)) do if not unknown[l] and new ~= old then why.lost[#why.lost + 1] = l end end
	return why
end

-- Dòng nào của món mới làm mặt nào tăng. Build đang mở đã mặc `piece`.
function TRUST.piece(why, slot, piece, level, old)
	if not why then return nil end
	local calc, parts = build.calcsTab:GetMiscCalculator(), {}
	for i, text in ipairs(piece.mods) do
		parts[#parts + 1] = { text = text, without = function()
			local less = {}
			for k, v in pairs(piece) do less[k] = v end
			less.mods = { unpack(piece.mods) }
			table.remove(less.mods, i)
			return calc({ repSlotName = slot, repItem = piece_item(less, level) })
		end }
	end
	return TRUST.lost_lines(TRUST.effects(why, build.calcsTab.mainOutput, parts), old)
end

-- Rune nào làm mặt nào tăng. Build đang mở đã gắn `r.runes` vào `item`.
function TRUST.runes(why, slot, item, r)
	if not why then return nil end
	local calc, raw, parts, seen, needs = build.calcsTab:GetMiscCalculator(), item:BuildRaw(), {}, {}, {}
	for i, rune in ipairs(r.runes) do
		if rune ~= r.now[i] and not seen[rune] then
			seen[rune] = true
			-- Dòng PoB không đọc được của rune mới, có khi là mặt trái (Idol of Thruldana). Rune đang gắn mà có dòng như vậy thì không bị thay.
			for _, mod in ipairs(SOCKET.effects(item, rune)) do
				for _, l in ipairs(mod) do
					needs[#needs + 1] = l
					if not understood(l) then why.missing[#why.missing + 1] = l end
				end
			end
			parts[#parts + 1] = { text = rune, without = function()
				local list = {}
				for j, x in ipairs(r.runes) do list[j] = x == rune and "None" or x end
				return calc({ repSlotName = slot, repItem = SOCKET.with(raw, list) })
			end }
		end
	end
	return TRUST.ticked(TRUST.effects(why, build.calcsTab.mainOutput, parts), needs)
end

-- Mở build của người chơi (đã nạp) theo hướng trong `req` {damage, style, clear, archetypes}, chạy `body`, rồi trả mọi
-- cờ về như cũ. Cố vấn và "Hợp build?" đều đi qua đây nên luôn chấm theo cùng một mục tiêu.
local function with_player_build(req, body)
	local group = build.mainSocketGroup and build.skillsTab.socketGroupList[build.mainSocketGroup]
	local mainInst
	for _, g in ipairs(group and group.gemList or {}) do
		if g.gemData and g.gemData.grantedEffect and not g.gemData.grantedEffect.support then mainInst = g break end
	end
	if not mainInst then error("build chưa chọn skill chính trong Path of Building", 0) end
	local ok, r = pcall(function()
		planGear, keepAttributes, attributeSlack = true, true, 0
		MINION.open(mainInst)
		local worn = 0
		for i = 1, 3 do
			local slot = build.itemsTab.slots["Charm " .. i]
			if slot and build.itemsTab.items[slot.selItemId] then worn = worn + 1 end
		end
		playing = { charms = math.min(worn, num(build.calcsTab.mainOutput.CharmLimit)), spirit = math.min(0, num(build.calcsTab.mainOutput.SpiritUnreserved)), spare = spare_spirit(build.calcsTab.mainOutput) }
		slowdown = attack_slowdown(mainInst.gemData.gameId)
		AMBUSH.detect(mainInst)
		CYCLE.held = { group = group, inst = mainInst, set = copyTable(mainInst.statSet or {}), skill = group.mainActiveSkill }
		-- Mở đầu bằng Ambush thì phần đang chọn là đòn Ambush: giữ nguyên.
		CYCLE.found = CYCLE.measure(group, mainInst, AMBUSH.on ~= nil)
		AMBUSH.tune(group, mainInst)
		PACK.on = true
		knownNodes = req.known_nodes and set_ids(req.known_nodes)
		maxShortage = select(2, attribute_shortage(build.calcsTab.mainOutput))
		local o = build.calcsTab.mainOutput
		assert(out_dps(o) > 0, "Path of Building không tính được sát thương của skill chính. Hãy chọn đúng skill chính trong Path of Building rồi nhập lại")
		-- Hướng build: tự nhận, hoặc theo lựa chọn của người chơi.
		local share, dot, crit = AIM.split(o)
		local seenType, seenStyle = AIM.detect(o)
		local function pick(v, seen)
			if v == nil or v == "auto" then return seen end
			return v ~= "any" and v or nil
		end
		aim = {
			type = pick(req.damage, seenType), style = pick(req.style, seenStyle), clear = math.min(1, math.max(0, tonumber(req.clear) or 0)),
		}
		-- Từ khoá của các hướng nhận ra trong danh mục: node nói về chúng thì giữ.
		local archetypes = AIM.archetypes(req.archetypes, o, mainInst, group)
		aim.keep = {}
		for _, f in ipairs(archetypes) do
			-- Cộng nhiều node chí mạng là chủ ý, kể cả khi tỉ lệ chí mạng còn thấp.
			if f.id == "crit" and not seenStyle then
				seenStyle = "crit"
				aim.style = pick(req.style, seenStyle)
			end
			for _, a in ipairs(req.archetypes) do
				if a.id == f.id then for _, k in ipairs(a.keep or {}) do aim.keep[#aim.keep + 1] = k end end
			end
		end
		aim.floor = { share = aim.type and share[aim.type] or 0, crit = crit, dot = dot }
		TRUST.start()
		local direction = { type = aim.type, style = aim.style, seen_type = seenType, seen_style = seenStyle, clear = aim.clear }
		return body(group, mainInst, direction, archetypes)
	end)
	JUDGE.ref, JUDGE.steer = nil, nil
	TRUST.stop()
	aim, knownNodes, step_stats, resistPenalty, gearLater = nil, nil, stats, 0.01, false
	planGear, keepAttributes, attributeSlack, maxShortage, playing = false, false, 30, 60, false
	MINION.on, slowdown = nil, 1
	AMBUSH.on, PACK.on = nil, false
	-- `runeglass_item_fit` dùng lại build đang mở: trả phần skill người chơi chọn về chỗ cũ.
	local held, moved = CYCLE.held, CYCLE.on
	CYCLE.on, CYCLE.held, CYCLE.found = nil, nil, nil
	if held and moved then
		held.inst.statSet, held.group.mainActiveSkill = held.set, held.skill
		rebuild()
	end
	if not ok then error(r, 0) end
	return dkjson.encode(r)
end

-- Chỉ số để so trước và sau (`pobengine::advise::Snapshot`).
function player_snapshot(o)
	local s = stats(o)
	-- Điểm phòng thủ, chỉ để tính `hit_gain`; số để hiện nằm trong `result`.
	s.hit = math.exp(defence_score(o))
	s.result = RESULT.read(o)
	s.uptime, s.uptime_bare = MANA.uptime(o), MANA.uptime(o, true)
	if LIFE.cost(o) > 0 then s.life_use = LIFE.read(o) end
	s.dps, s.cycle = CYCLE.part_dps(o), CYCLE.on and out_dps(o) or 0
	s.attribute_lack = attribute_lack(o)
	s.shares, s.dot, s.crit, s.crit_effect = AIM.split(o)
	s.targets, s.area, s.move = AIM.targets(o), AIM.area(o), num(o.MovementSpeedMod)
	s.ambush = num(o.AmbushHit)
	return s
end

-- ===== Đi tới "Build đang theo" (guide hoặc build app dựng) =====

-- ===== Đánh đổi: thứ làm một mặt mạnh hẳn lên nhưng mặt khác yếu đi =====
-- Các bước tự áp dụng chỉ nhận thay đổi đạt luật `JUDGE`. Thứ có được có mất (bớt DPS lấy phạm vi, keystone, unique làm chìa khoá cho
-- build, món rare hay notable anoint mạnh mặt này yếu mặt kia) thì chỉ nêu ra kèm số của từng mặt, người chơi tự chọn.
local TRADE = {
	-- Mặt được phải tăng từ mức này, mặt mất không quá mức này (log), mỗi mặt nêu tối đa mấy thứ.
	-- giả định: trade_limits
	WIN = math.log(1.08), LOSE = math.log(0.7), PER_AXIS = 2, PATH = 8,
	-- Unique thay cả một ô nên đòi được nhiều hơn. Món rare thì theo `JUDGE.UP`, xem `TRADE.note`.
	ITEM_WIN = math.log(1.15),
	-- Bỏ đi mà một mặt mất từ mức này thì là chìa khoá của build.
	KEY = math.log(0.85),
	AXES = { "dps", "clear", "hit" },
	-- Cặp đi cùng phải hơn tổng hai thứ đi riêng từ mức này; thử tối đa bao nhiêu unique với mỗi keystone.
	SYNERGY = 0.05, PAIR_ITEMS = 60,
	-- Skill phụ: support mới phải hơn từ mức này, xem tối đa bao nhiêu skill.
	SKILL_WIN = math.log(1.08), SKILLS = 6,
}

-- Ba mặt để so, thang log: đúng ba số hiện ra (`RESULT`), mặt chịu đòn là đòn của hệ thấp nhất.
function TRADE.axes(o)
	return { dps = math.log(RESULT.boss(o) + 1), clear = math.log(RESULT.packs(o) + 0.01), hit = math.log(select(2, RESULT.hits(o)) + 1) }
end

-- Mặt mất nhiều nhất (log, âm hoặc 0).
function TRADE.worst(a, b)
	local lost = 0
	for _, k in ipairs(TRADE.AXES) do lost = math.min(lost, b[k] - a[k]) end
	return lost
end

-- Lý do và mức tin của một thứ ở Đánh đổi: ở mức khác của giả định, mặt được có còn tăng đủ để nêu không. `holds(was, now, a, b)` nhận số của
-- luật và ba mặt, trước và sau.
function TRADE.why(base, c, holds, axis)
	local function axes(m) return { dps = m.boss, clear = m.packs, hit = m.hit } end
	local why = TRUST.rest(TRUST.note(), base, c.o, c.gems)
	if axis == "clear" then why.rests[#why.rests + 1] = "pack_hits" end
	local function fine(was, now) return holds(was, now, axes(was), axes(now)) end
	TRUST.probe(base, c.o, c.again, fine, why)
	TRUST.mana_dry(why, JUDGE.mark(base), JUDGE.mark(c.o), fine)
	return c.tell and c.tell(why) or why
end

-- Món rare hay notable anoint tốt nhất cho một chỗ mà `JUDGE` xếp là đánh đổi. Món rare thì luôn nêu, vì không nêu thì người chơi tưởng ô
-- đó không có gì hơn; notable chỉ nêu khi có mặt tăng từ `win` và không mặt nào mất quá mức. `base` là build ngay trước khi thử, vì các
-- thứ này đo ở những bước khác nhau.
function TRADE.note(out, c, base, win)
	local now, a, axis, lost = TRADE.axes(base), TRADE.axes(c.o), nil, 0
	for _, k in ipairs(TRADE.AXES) do
		local d = a[k] - now[k]
		if d >= win and (not axis or d > a[axis] - now[axis]) then axis = k end
		lost = math.min(lost, d)
	end
	if c.kind == "rare" then
		-- Không mặt nào trong ba mặt tăng tới mức đó thì thứ tăng là đòn chịu được của hệ khác hệ thấp nhất.
		axis = axis or "hit"
	elseif not axis or lost < TRADE.LOSE then return end
	c.reason = TRADE.why(base, c, function(was, now, a, b)
		if c.kind == "rare" then return JUDGE.change(was, now) >= win end
		return b[axis] - a[axis] >= win and TRADE.worst(a, b) >= TRADE.LOSE
	end, axis)
	if c.kind ~= "rare" then TRADE.costs_life(c, base) end
	c.axis, c.before, c.after, c.o, c.again = axis, player_snapshot(base), player_snapshot(c.o), nil, nil
	out[#out + 1] = c
end

-- Thứ này làm đánh liên tục mất Life nhanh hơn hồi được: nói rõ, vì phần DPS nó thêm là trả bằng Life. Món rare thì `JUDGE.reasons` đã nêu.
function TRADE.costs_life(c, base)
	if not LIFE.lost(base, c.o) then return end
	c.broken = c.broken or CODEX.list()
	c.broken[#c.broken + 1] = "life"
end

-- Giá trị xấu hẳn: lệch hướng, thiếu thêm thuộc tính, âm Spirit.
function TRADE.valid(o, base)
	return AIM.drift(o) <= 0 and attribute_lack(o) <= attribute_lack(base) + 5
		and (num(o.SpiritUnreserved) >= 0 or num(base.SpiritUnreserved) < 0) and num(o.Life) > 0
end

-- Xếp `list` ({o, ...}) theo từng mặt và lấy những thứ đứng đầu.
function TRADE.pick(list, base, win, out)
	local now, taken = TRADE.axes(base), {}
	for _, axis in ipairs(TRADE.AXES) do
		local ranked = {}
		for _, c in ipairs(list) do if c.o then
			local a = TRADE.axes(c.o)
			local gain, lost, main = a[axis] - now[axis], 0, true
			for _, k in ipairs(TRADE.AXES) do
				lost = math.min(lost, a[k] - now[k])
				-- Mỗi thứ chỉ xếp vào mặt nó giúp nhiều nhất.
				if a[k] - now[k] > gain then main = false end
			end
			if main and gain >= win and gain < math.huge and gain == gain and lost >= TRADE.LOSE then
				-- giả định: trade_rank
				ranked[#ranked + 1] = { c = c, v = gain + 0.7 * lost }
			end
		end end
		table.sort(ranked, function(x, y) return x.v > y.v or (x.v == y.v and x.c.name < y.c.name) end)
		-- Viên thêm điều kiện dùng có suất riêng: số của nó cao hơn thật, xếp chung thì đẩy hết những viên đo được ra ngoài.
		local n = { [true] = 0, [false] = 0 }
		for _, r in ipairs(ranked) do
			local id, limited = r.c.name, r.c.broken ~= nil and #r.c.broken > 0
			if not taken[id] and n[limited] < TRADE.PER_AXIS then
				taken[id], n[limited] = true, n[limited] + 1
				r.c.axis, r.c.after = axis, player_snapshot(r.c.o)
				TRADE.costs_life(r.c, base)
				r.c.reason = TRADE.why(base, r.c, function(_, _, a, b) return b[axis] - a[axis] >= win and TRADE.worst(a, b) >= TRADE.LOSE end, axis)
				out[#out + 1] = r.c
			end
		end
	end
end

function TRADE.supports(group, pool, out)
	local main = build.calcsTab.mainEnv.player.mainSkill
	local minion = false
	for _, g in ipairs(group.gemList) do
		if g.gemData then
			if not g.gemData.grantedEffect.support and g.gemData.tags and g.gemData.tags.minion then minion = true end
		end
	end
	local calc = build.calcsTab:GetMiscCalculator()
	local base, list = calc(nil, false, nil, false), {}
	for _, inst in ipairs(group.gemList) do
		local e = inst.enabled ~= false and inst.gemData and inst.gemData.grantedEffect
		local helps = false
		if e and e.support then
			-- Bỏ đi mà PoB thấy như không thì nó lo việc PoB không đo: thay nó sẽ trông như được không, nên không nêu.
			inst.enabled = false
			helps = JUDGE.helps(base, calc(nil, false, nil, false))
			inst.enabled = true
		end
		if helps then
			local gem, level = inst.gemData, inst.level
			for _, id in ipairs(pool or {}) do
				local new = gem_of(id)
				if new and new.grantedEffect and new.grantedEffect.support and (minion or not (new.tags and new.tags.minion))
					and new ~= gem and FAMILY.fits(new, group.gemList, inst)
					and can_support(new.grantedEffect, main) then
					inst.gemData, inst.level = new, 1
					local ok, o = pcall(calc, nil, false, nil, false)
					if ok and TRADE.valid(o, base) then
						local gets, gives = ROLE.change(gem, new)
						local broken = CODEX.list()
						if USAGE.added(base.UsageLimits, o.UsageLimits) then broken[1] = "usage" end
						list[#list + 1] = { kind = "support", name = new.name, broken = broken, from = gem.name, lines = { new.grantedEffect.description }, gets = gets, gives = gives, o = o, gems = { new }, tell = function(why) return TRUST.gem(why, new, 1, gem, level) end,
							again = function(calc)
								inst.gemData, inst.level = new, 1
								local fine, x = pcall(calc, nil, false, nil, false)
								inst.gemData, inst.level = gem, level
								if not fine then error(x, 0) end
								return x
							end }
					end
				end
			end
			inst.gemData, inst.level = gem, level
		end
	end
	TRADE.pick(list, base, TRADE.WIN, out)
end

-- Keystone và notable ở xa: tính cả đường đi, đổi bằng các lá ít ích nhất.
function TRADE.nodes(w, out)
	local spec = build.spec
	local calc = build.calcsTab:GetMiscCalculator()
	local base, list = calc(nil, false, nil, false), {}
	local b = objective(base, w)
	local ls = leaves(spec)
	for _, n in ipairs(ls) do n.rg_loss = b - objective(calc({ removeNodes = { [n] = true } }, false, nil, false), w) end
	ls = without_dormant(ls)
	table.sort(ls, function(x, y) return x.rg_loss < y.rg_loss end)
	for _, n in ipairs(frontier(spec, TRADE.PATH)) do
		if (n.type == "Notable" or n.type == "Keystone") and known_path(n.path) then
			local removed, names, inPath = {}, setmetatable({}, { __jsontype = "array" }), set_of(n.path)
			for _, l in ipairs(ls) do
				if #names == #n.path then break end
				if not inPath[l] and l.type ~= "Keystone" then removed[l], names[#names + 1] = true, l.dn end
			end
			if #names == #n.path and still_attached(n.path, removed) then
				local ok, o = pcall(calc, { addNodes = set_of(n.path), removeNodes = removed }, false, nil, false)
				if ok and TRADE.valid(o, base) then
					list[#list + 1] = {
						kind = n.type == "Keystone" and "keystone" or "notable", name = n.dn, points = #n.path, remove = names, lines = n.sd, o = o,
						axes = TRADE.axes(o), add = set_of(n.path), drop = removed, path = n.path, tell = function(why) return TRUST.unread(why, n.path, removed) end,
						again = function(calc) return calc({ addNodes = set_of(n.path), removeNodes = removed }, false, nil, false) end,
					}
				elseif ok and n.type == "Keystone" then
					-- Đi một mình thì hỏng build, nhưng có thể sống được khi có unique đi kèm.
					list[#list + 1] = {
						kind = "keystone", name = n.dn, points = #n.path, remove = names, lines = n.sd, alone = false,
						axes = TRADE.axes(o), add = set_of(n.path), drop = removed, path = n.path,
					}
				end
			end
		end
	end
	TRADE.pick(list, base, TRADE.WIN, out)
	return list
end

function TRADE.item_lines(item)
	local lines, unknown = setmetatable({}, { __jsontype = "array" }), setmetatable({}, { __jsontype = "array" })
	for _, l in ipairs(item.explicitModLines) do
		if item:CheckModLineVariant(l) then
			local text = itemLib.applyRange(l.line, l.range or 0.5, l.valueScalar or 1)
			lines[#lines + 1] = text
			if not understood(l.line) then unknown[#unknown + 1] = text end
		end
	end
	return lines, unknown
end

-- Unique, kể cả jewel unique: mỗi món ở ô nó hợp nhất.
function TRADE.uniques(level, out)
	local itemsTab = build.itemsTab
	local calc = build.calcsTab:GetMiscCalculator()
	local base = calc(nil, false, nil, false)
	local worn, slots = {}, { unpack(GEAR_SLOTS) }
	for _, name in ipairs(SOCKET.jewels()) do slots[#slots + 1] = name end
	for _, name in ipairs(slots) do
		local cur = itemsTab.items[itemsTab.slots[name].selItemId]
		if cur and cur.rarity == "UNIQUE" then worn[cur.title or cur.name] = true end
	end
	local gear, jewels = {}, {}
	for _, item in ipairs(unique_items()) do
		local name = item.title or item.name
		if not worn[name] and (item.requirements and item.requirements.level or 0) <= level then
			item = INSTIL.carry(item)
			local best, bestV, at
			local now = TRADE.axes(base)
			for _, slot in ipairs(slots) do
				local cur = itemsTab.items[itemsTab.slots[slot].selItemId]
				local hand = slot == "Weapon 1" or slot == "Weapon 2"
				-- Vũ khí phải cùng loại; unique đang mặc thường là chủ ý nên không thay bằng unique khác.
				if (not hand or cur and cur.base.type == item.base.type) and not (cur and cur.rarity == "UNIQUE") and itemsTab:IsItemValidForSlot(item, slot) then
					local ok, o = pcall(calc, { repSlotName = slot, repItem = item })
					if ok and TRADE.valid(o, base) then
						local a, v = TRADE.axes(o), 0
						for _, k in ipairs(TRADE.AXES) do v = v + a[k] - now[k] end
						if v == v and v < math.huge and (not bestV or v > bestV) then best, bestV, at = o, v, slot end
					end
				end
			end
			if best then
				local cur = itemsTab.items[itemsTab.slots[at].selItemId]
				local lines, unknown = TRADE.item_lines(item)
				local list = at:find("^Jewel") and jewels or gear
				list[#list + 1] = {
					kind = "unique", name = name, slot = at, place = SOCKET.place(at), from = cur and cur.name or nil, lines = lines, unmeasured = unknown,
					variants = #(item.variantList or {}) > 1, o = best, axes = TRADE.axes(best), item = item,
					again = function(calc) return calc({ repSlotName = at, repItem = item }) end, tell = function(why) return TRUST.lost_lines(why, cur) end,
				}
			end
		end
	end
	TRADE.pick(gear, base, TRADE.ITEM_WIN, out)
	TRADE.pick(jewels, base, TRADE.WIN, out)
	for _, c in ipairs(jewels) do gear[#gear + 1] = c end
	return gear
end

-- Cặp unique và keystone: đo cùng lúc, chỉ nêu khi đi cùng hơn hẳn tổng hai thứ đi riêng.
function TRADE.pairs(nodes, items, out)
	local calc = build.calcsTab:GetMiscCalculator()
	local base = calc(nil, false, nil, false)
	local now, list = TRADE.axes(base), {}
	local function value(a)
		local v = 0
		for _, k in ipairs(TRADE.AXES) do v = v + a[k] - now[k] end
		return v
	end
	table.sort(items, function(x, y)
		local a, b = value(x.axes), value(y.axes)
		return a > b or (a == b and x.name < y.name)
	end)
	for _, n in ipairs(nodes) do
		for i = 1, n.kind == "keystone" and math.min(TRADE.PAIR_ITEMS, #items) or 0 do
			local u = items[i]
			local ok, o = pcall(calc, { addNodes = n.add, removeNodes = n.drop, repSlotName = u.slot, repItem = u.item }, false, nil, false)
			if ok and TRADE.valid(o, base) then
				local a = TRADE.axes(o)
				local extra = value(a) - math.max(0, value(n.axes)) - math.max(0, value(u.axes))
				if extra >= TRADE.SYNERGY and extra < math.huge then
					list[#list + 1] = {
						kind = "pair", name = u.name, with = n.name, points = n.points, remove = n.remove, slot = u.slot, place = u.place, from = u.from,
						lines = u.lines, with_lines = n.lines, unmeasured = u.unmeasured, variants = u.variants, o = o, tell = function(why) return u.tell(TRUST.unread(why, n.path, n.drop)) end,
						again = function(calc) return calc({ addNodes = n.add, removeNodes = n.drop, repSlotName = u.slot, repItem = u.item }, false, nil, false) end,
					}
				end
			end
		end
	end
	TRADE.pick(list, base, TRADE.ITEM_WIN, out)
end

-- Support của skill phụ có sát thương riêng: đặt nó làm skill chính rồi thử thay support yếu nhất bằng support cùng công dụng.
-- Theo luật `JUDGE` trên số của chính skill đó, không theo hướng của build, vì skill phụ có việc riêng.
function TRADE.skills(group, pool)
	local out, held, mainAt = setmetatable({}, { __jsontype = "array" }), aim, build.mainSocketGroup
	local clear = held and held.clear or 0
	local slow, minions, cycle = slowdown, MINION.on, CYCLE.on
	local seen = 0
	for at, g in ipairs(build.skillsTab.socketGroupList) do
		local first = g ~= group and g.enabled and g.gemList[1]
		local e = first and first.enabled ~= false and first.gemData and first.gemData.grantedEffect
		if e and not e.support and seen < TRADE.SKILLS then
			build.mainSocketGroup, slowdown, MINION.on = at, attack_slowdown(first.gemData.gameId), nil
			aim = { clear = clear, keep = {}, floor = { share = 0, crit = 0, dot = 0 } }
			local ok, r = pcall(function()
				CYCLE.on = nil
				rebuild()
				if out_dps(build.calcsTab.mainOutput) <= 0 then return nil end
				if build.calcsTab.mainEnv.player.mainSkill.activeEffect.grantedEffect ~= e then return nil end
				seen = seen + 1
				CYCLE.measure(g, first, true)
				local main = build.calcsTab.mainEnv.player.mainSkill
				local calc, now = build.calcsTab:GetMiscCalculator()
				local b, was = AIM.offence(now, LIFE.sustain(now)), JUDGE.mark(now)
				local weak, loss
				for _, inst in ipairs(g.gemList) do
					if inst ~= first and inst.enabled ~= false and inst.gemData and inst.gemData.grantedEffect.support then
						inst.enabled = false
						local o = calc(nil, false, nil, false)
						inst.enabled = true
						local l = b - AIM.offence(o, LIFE.sustain(o))
						-- PoB thấy như không thì có thể nó lo việc khác: không đụng.
						if JUDGE.helps(now, o) and (not loss or l < loss) then weak, loss = inst, l end
					end
				end
				if not weak then return nil end
				local gem, level = weak.gemData, weak.level
				local best, bestV, after
				for _, id in ipairs(pool or {}) do
					local new = gem_of(id)
					if new and new.grantedEffect and new.grantedEffect.support and new ~= gem and ROLE.same(gem, new) and not (new.tags and new.tags.minion)
						and FAMILY.fits(new, g.gemList, weak)
						and can_support(new.grantedEffect, main) then
						weak.gemData, weak.level = new, 1
						local fine, o = pcall(calc, nil, false, nil, false)
						if fine and AIM.targets(o) >= 0.95 * AIM.targets(now) and AIM.area(o) >= 0.9 * AIM.area(now) and TRADE.valid(o, now) then
							local v = AIM.offence(o, LIFE.sustain(o))
							if JUDGE.call(was, JUDGE.mark(o), TRADE.SKILL_WIN) == "better" and (not bestV or v > bestV) then best, bestV, after = new, v, o end
						end
					end
				end
				weak.gemData, weak.level = gem, level
				if not best then return nil end
				local why = TRUST.probe(now, after, function(calc)
					weak.gemData, weak.level = best, 1
					local fine, o = pcall(calc, nil, false, nil, false)
					weak.gemData, weak.level = gem, level
					if not fine then error(o, 0) end
					return o
				end, function(a, b) return JUDGE.call(a, b, TRADE.SKILL_WIN) == "better" end, TRUST.rest(TRUST.note(), now, after, { best }))
				if TRUST.only_packs(was, was, JUDGE.mark(after), TRADE.SKILL_WIN) then why.rests[#why.rests + 1] = "pack_hits" end
				return {
					skill = first.gemData.name, from = gem.name, to = best.name, lines = { best.grantedEffect.description }, before = player_snapshot(now), after = player_snapshot(after),
					reason = TRUST.gem(why, best, 1, gem, level),
				}
			end)
			if ok and r then out[#out + 1] = r end
		end
	end
	build.mainSocketGroup, slowdown, MINION.on, aim, CYCLE.on = mainAt, slow, minions, held, cycle
	rebuild()
	return out
end

-- Thứ build đang dựa vào: bỏ từng support, skill phụ, keystone, notable, unique, jewel rồi xem mặt nào sụp.
function TRADE.keys(group)
	local itemsTab, found = build.itemsTab, setmetatable({}, { __jsontype = "array" })
	local calc = build.calcsTab:GetMiscCalculator()
	local base = calc(nil, false, nil, false)
	local now = TRADE.axes(base)
	local function test(kind, name, o, extra)
		local a, axis = TRADE.axes(o), nil
		for _, k in ipairs(TRADE.AXES) do
			local d = a[k] - now[k]
			if d <= TRADE.KEY and (not axis or d < a[axis] - now[axis]) then axis = k end
		end
		if axis then
			extra = extra or {}
			extra.kind, extra.name, extra.axis, extra.without = kind, name, axis, RESULT.read(o)
			extra.loss = 1 - math.exp(math.max(-10, a[axis] - now[axis]))
			found[#found + 1] = extra
		end
	end
	for _, inst in ipairs(group.gemList) do
		local e = inst.enabled ~= false and inst.gemData and inst.gemData.grantedEffect
		if e and e.support then
			inst.enabled = false
			local ok, o = pcall(calc, nil, false, nil, false)
			inst.enabled = true
			if ok then test("support", inst.gemData.name, o) end
		end
	end
	for _, g in ipairs(build.skillsTab.socketGroupList) do
		local inst = g ~= group and g.enabled and g.gemList[1]
		if inst and inst.gemData then
			g.enabled = false
			local ok, o = pcall(calc, nil, false, nil, false)
			g.enabled = true
			if ok then test("skill", inst.gemData.name, o) end
		end
	end
	for _, node in pairs(build.spec.allocNodes) do
		if (node.type == "Keystone" or node.type == "Notable") and not node.isQuestReward then
			local ok, o = pcall(calc, { removeNodes = { [node] = true } }, false, nil, false)
			if ok then test(node.type == "Keystone" and "keystone" or "notable", node.dn, o) end
		end
	end
	local slots = { unpack(GEAR_SLOTS) }
	for _, name in ipairs(SOCKET.jewels()) do slots[#slots + 1] = name end
	for _, slot in ipairs(slots) do
		local item = itemsTab.items[itemsTab.slots[slot].selItemId]
		-- Bỏ vũ khí thì build nào cũng sụp: không nói lên điều gì.
		if item and (item.rarity == "UNIQUE" or slot:find("^Jewel")) and slot ~= "Weapon 1" then
			local ok, o = pcall(calc, { repSlotName = slot })
			if ok then test("item", item.title or item.name, o, { slot = slot, place = SOCKET.place(slot) }) end
		end
	end
	table.sort(found, function(x, y) return x.loss > y.loss or (x.loss == y.loss and x.name < y.name) end)
	for i = #found, 11, -1 do found[i] = nil end
	return found
end

function TRADE.advise(w, group, pool, level)
	local picks = setmetatable({}, { __jsontype = "array" })
	if up_close(function() TRADE.supports(group, pool, picks) return true end) == nil then TRADE.supports(group, pool, picks) end
	local closeBase = up_close(function() return player_snapshot(build.calcsTab:GetMiscCalculator()(nil, false, nil, false)) end)
	local nodes = TRADE.nodes(w, picks)
	TRADE.pairs(nodes, TRADE.uniques(level, picks), picks)
	local keys = TRADE.keys(group)
	-- Lời khuyên gắn Inexorable Critical cũng phải kèm giả định về nhịp chí mạng.
	local ramp
	for _, c in ipairs(picks) do ramp = ramp or c.kind == "support" and c.o.Inexorable or nil end
	-- Những thứ chỉ dùng khi tính, không gửi ra ngoài.
	for _, c in ipairs(picks) do c.o, c.axes, c.add, c.drop, c.path, c.item, c.gems, c.again, c.tell = nil end
	local skills = TRADE.skills(group, pool)
	return { picks = picks, keys = keys, skills = skills, base = player_snapshot(build.calcsTab.mainOutput), close_base = closeBase }, ramp
end

-- `dest` {skills: [{id, name, supports: [{id, name}]}], nodes[], later[]}, xem crates/buildgen/src/dest.rs.
local DEST = { MAX_SUPPORTS = 5, MAX_PATH = 8 }

local function is_support(g)
	return g.gemData and g.gemData.grantedEffect and g.gemData.grantedEffect.support
end

-- Vì sao support của đích chưa gắn được khi đã đủ level: `list` đang có viên cùng nhóm (`with`), không thì hết ô.
function DEST.why_not(gem, list)
	for _, g in ipairs(list) do
		if FAMILY.clash(gem, g.gemData) then return { name = gem.name, why = "category", with = g.gemData.name } end
	end
	return { name = gem.name, why = "full" }
end

-- Đổi support của skill chính sang support của đích, món nào PoB đo lợi nhất làm trước.
-- Trả về nil nếu đích không dùng skill chính của người chơi.
function DEST.supports(dest, group, mainInst, w, step)
	local want
	for _, s in ipairs(dest.skills) do
		if s.id == mainInst.gemData.gameId then want = s break end
	end
	if not want then return nil end
	local missing, later = {}, {}
	-- Bậc khác của cùng một support thì tính là đã có.
	local function has(gem)
		for _, g in ipairs(group.gemList) do if FAMILY.same_gem(gem, g.gemData) then return true end end
	end
	local function wanted(gem)
		for _, s in ipairs(want.supports) do if FAMILY.same_gem(gem_of(s.id), gem) then return true end end
	end
	for _, s in ipairs(want.supports) do
		local gem = gem_of(s.id)
		if gem and not has(gem) then
			local first = (gem.grantedEffect.levels or {})[1]
			if first and num(first.levelRequirement) > build.characterLevel then later[#later + 1] = { name = s.name, why = "level" }
			else missing[#missing + 1] = gem end
		end
	end
	local function score() return objective(build.calcsTab.mainOutput, w) end
	-- Gắn `gem`: thế chỗ mọi viên cùng nhóm với nó, không có thì vào chỗ `at`. Trả về các viên bị bỏ và cách hoàn lại.
	local function put(gem, at)
		local list, before, out, spot = group.gemList, { unpack(group.gemList) }, {}, nil
		for i = #list, 1, -1 do
			if FAMILY.clash(gem, list[i].gemData) then
				table.insert(out, 1, table.remove(list, i))
				spot = i
			end
		end
		if spot then table.insert(list, spot, new_gem(gem, 1))
		else out[1], list[at] = list[at], new_gem(gem, 1) end
		build.skillsTab:ProcessSocketGroup(group)
		rebuild()
		return out, function()
			for i = 1, math.max(#list, #before) do list[i] = before[i] end
		end
	end
	while #missing > 0 do
		-- Chỗ trống, hoặc support ngoài đích mà bỏ đi mất ít nhất.
		local n, spare, loss = 0, nil, nil
		local b = score()
		for i, g in ipairs(group.gemList) do
			if is_support(g) then
				n = n + 1
				if not wanted(g.gemData) then
					g.enabled = false
					rebuild()
					local l = b - score()
					g.enabled = true
					if not loss or l < loss then spare, loss = i, l end
				end
			end
		end
		rebuild()
		local at = n < DEST.MAX_SUPPORTS and #group.gemList + 1 or spare
		local best, bestV
		for i, gem in ipairs(missing) do
			-- Đích ghi hai support cùng nhóm: viên đã gắn được giữ, viên kia ở lại `later`.
			local blocked, clashes = false, false
			for _, g in ipairs(group.gemList) do
				if FAMILY.clash(gem, g.gemData) then
					clashes = true
					blocked = blocked or wanted(g.gemData)
				end
			end
			if not blocked and (clashes or at) then
				local _, undo = put(gem, at)
				local v = score()
				undo()
				if not best or v > bestV then best, bestV = i, v end
			end
		end
		if not best then
			rebuild()
			break
		end
		local gem = table.remove(missing, best)
		local old, names = put(gem, at), {}
		for _, g in ipairs(old) do names[#names + 1] = g.gemData and g.gemData.name or tostring(g.nameSpec) end
		local function tell(why)
			TRUST.gem(why, gem, 1, old[1] and old[1].gemData, old[1] and old[1].level)
			for i = 2, #old do
				for _, l in ipairs(old[i].gemData and TRUST.gem(TRUST.note(), gem, 1, old[i].gemData, old[i].level).lost or {}) do why.lost[#why.lost + 1] = l end
			end
		end
		if #names > 0 then step({ kind = "support", from = table.concat(names, " + "), to = gem.name }, tell)
		else step({ kind = "support_add", to = gem.name, socket = n + 1 }, tell) end
	end
	for _, gem in ipairs(missing) do later[#later + 1] = DEST.why_not(gem, group.gemList) end
	return later
end

-- Cộng dần các node của đích: đường nào PoB đo lợi nhất mỗi điểm thì làm trước. Hết điểm dư thì hoàn node ngoài đích.
-- Trả về số node của đích còn chưa cộng.
function DEST.passives(dest, w, left, deadline, step)
	local spec = build.spec
	local want, keep, bad = {}, {}, {}
	for _, id in ipairs(dest.nodes) do
		local n = spec.nodes[id]
		if n and not n.ascendancyName and n.type ~= "ClassStart" then want[n], keep[n] = true, true end
	end
	for _, id in ipairs(dest.later or {}) do if spec.nodes[id] then keep[spec.nodes[id]] = true end end
	local function count()
		local n = 0
		for node in pairs(want) do if not node.alloc then n = n + 1 end end
		return n
	end
	-- Đường từ cây hiện tại tới từng node của đích, chỉ đi qua node của đích.
	local function paths()
		local from, queue, out = {}, {}, {}
		for _, n in pairs(spec.allocNodes) do
			if not n.ascendancyName then queue[#queue + 1] = n from[n] = false end
		end
		table.sort(queue, function(a, b) return a.id < b.id end)
		local i = 1
		while queue[i] do
			for _, nb in ipairs(queue[i].linked) do
				if want[nb] and not nb.alloc and from[nb] == nil then
					from[nb] = queue[i]
					queue[#queue + 1] = nb
					local path, at = {}, nb
					while from[at] do table.insert(path, 1, at) at = from[at] end
					if #path <= DEST.MAX_PATH and not bad[nb] then out[#out + 1] = path end
				end
			end
			i = i + 1
		end
		return out
	end
	local steps = 0
	while steps < TREE_STEPS and os.clock() < deadline do
		local calcFunc = build.calcsTab:GetMiscCalculator()
		local b = objective(build.calcsTab.mainOutput, w)
		local list, big = paths(), {}
		for _, p in ipairs(list) do
			local t = p[#p].type
			if t == "Notable" or t == "Keystone" or t == "Socket" then big[#big + 1] = p end
		end
		-- Mỗi bước tới một notable, keystone hoặc ổ jewel; không còn thì lấy đoạn dài nhất.
		if #big == 0 and #list > 0 then
			table.sort(list, function(x, y) return #x > #y or #x == #y and x[#x].id < y[#y].id end)
			big = { list[1] }
		end
		local pick, per
		for _, p in ipairs(big) do
			local g = (objective(calcFunc({ addNodes = set_of(p) }, false, nil, false), w) - b) / #p
			if not pick or g > per then pick, per = p, g end
		end
		if not pick then break end
		local undo, removed, gone, ok = spec:CreateUndoState(), {}, {}, true
		-- Hoàn node lá ngoài đích, lá rẻ nhất trước; node cha thành lá thì xét tiếp.
		while #removed < #pick - left and ok do
			local weakest, loss
			local try = build.calcsTab:GetMiscCalculator()
			for _, n in pairs(spec.allocNodes) do
				if not keep[n] and not n.ascendancyName and n.type ~= "ClassStart" and not n.isQuestReward and n.depends and #n.depends == 1 then
					local l = -objective(try({ removeNodes = { [n] = true } }, false, nil, false), w)
					if not weakest or l < loss or l == loss and n.id < weakest.id then weakest, loss = n, l end
				end
			end
			if weakest then
				removed[#removed + 1], gone[#gone + 1] = weakest.dn, weakest
				spec:DeallocNode(weakest)
				rebuild()
			else ok = false end
		end
		local linked = false
		for _, nb in ipairs(pick[1].linked) do if nb.alloc then linked = true end end
		if ok and linked then
			-- Node thuộc tính trên đường lấy thuộc tính đang thiếu nhiều nhất.
			local o, most = build.calcsTab.mainOutput, 0
			for i, a in ipairs(ATTRIBUTES) do
				local lack = num(o["Req" .. a]) - num(o[a])
				if lack > most then spec.attributeIndex, most = i, lack end
			end
			for _, n in ipairs(pick) do if not n.alloc then spec:AllocNode(n) end end
			rebuild()
			left = math.max(0, left - #pick)
			local add = setmetatable({}, { __jsontype = "array" })
			for i, n in ipairs(pick) do add[i] = n.dn end
			step({ kind = "passive", add = add, remove = setmetatable(removed, { __jsontype = "array" }) }, function(why) TRUST.nodes(why, pick, gone) end)
			steps = steps + 1
		else
			spec:RestoreUndoState(undo)
			rebuild()
			-- Không đủ điểm hoặc bị đứt đường: thử đích khác.
			bad[pick[#pick]] = true
		end
	end
	return count()
end

-- Skill và node Ascendancy của đích mà build chưa có. Chỉ nêu tên, PoB không thử thêm.
function DEST.missing(dest)
	local have, skills, ascendancy = {}, setmetatable({}, { __jsontype = "array" }), setmetatable({}, { __jsontype = "array" })
	for _, g in ipairs(build.skillsTab.socketGroupList) do
		for _, inst in ipairs(g.enabled and g.gemList or {}) do
			if inst.gemData then have[inst.gemData.gameId or ""] = true end
		end
	end
	for _, s in ipairs(dest.skills) do
		if not have[s.id] then skills[#skills + 1] = s.name end
	end
	for _, id in ipairs(dest.nodes) do
		local n = build.spec.nodes[id]
		if n and n.ascendancyName and not n.alloc and n.type == "Notable" then ascendancy[#ascendancy + 1] = n.dn end
	end
	return skills, ascendancy
end

-- ===== Mức trần thời gian của Cố vấn =====
-- Các bước chạy tới khi đã thử hết, nên máy nhanh hay chậm, bận hay rảnh cũng ra cùng lời khuyên. Quá `seconds` giây (chung cho mọi
-- bước gem, passive, aura, skill phụ) thì dừng và ghi bước dở vào `cut`, để màn hình nói là chưa tìm hết.
LIMIT = {}

function LIMIT.new(seconds)
	local start = os.clock()
	local limit, seen = { at = start + seconds, cut = {} }, {}
	function limit.spent() return os.clock() - start end
	function limit.over(stage)
		if os.clock() < limit.at then return false end
		if not seen[stage] then limit.cut[#limit.cut + 1] = stage end
		seen[stage] = true
		return true
	end
	-- Chạy `f`, hàm tự dừng khi quá `limit.at`.
	function limit.run(stage, f, ...)
		local a, b = f(...)
		limit.over(stage)
		return a, b
	end
	return limit
end

-- `dest` (tuỳ chọn): build đang theo. Có nó thì gem và passive đi theo đích, không tự tìm phương án khác.
-- `free_only`: chỉ tìm thay đổi gem và passive trên build không có điểm dư (dùng để tìm chỗ PoB thấy hơn đích).
-- {xml, weight, seconds: mức trần, support_pool[], extra_pool[], known_nodes[]} -> {
--   cut[]: bước bị dừng vì chạm mức trần, searched: số giây đã tìm (phần có mức trần), report: chỉ số mở rộng, before, after_free, after: chỉ số trước, sau phần không cần mua đồ, sau tất cả,
--   steps[]: thay đổi gem, passive, aura, skill phụ theo thứ tự làm, mỗi bước có chỉ số sau đó,
--   slots[]: từng ô đang mặc gì và có món rare tầm trung nào đạt luật `JUDGE` hơn nó không,
--   gear[]: món nên thay, theo thứ tự có ích, unspent: số điểm passive chắc chắn còn dư, ascendancy_spent,
--   xml: build sau phần không cần mua đồ, xml_full: kèm cả đồ giả định }.
local function advise(req)
	local w = math.min(1, math.max(0, tonumber(req.weight) or 0.5))
	local function array(t) return setmetatable(t, { __jsontype = "array" }) end
	loadedXml = nil
	local report = dkjson.decode(runeglass_report(req.xml))
	loadedXml = nil
	ROLE.load(req.purposes)
	return with_player_build(req, function(group, mainInst, direction, archetypes)
		local function snapshot() return player_snapshot(build.calcsTab.mainOutput) end
		step_stats = snapshot
		-- Đồ sẽ bù kháng rẻ hơn, nên trước bước trang bị không đổi gem hay passive chỉ để lấy kháng. giả định: resist_loss_early
		resistPenalty, gearLater = 0.002, true
		local before, cycle = snapshot(), CYCLE.found
		local assumes = ASSUME.list(CYCLE.part_dps)
		local notices = CHECK.notices()
		resistPenalty, gearLater = 0.01, false
		local runesNow = not req.free_only and CHECK.empty_runes(w) or array({})
		resistPenalty, gearLater = 0.002, true
		-- Mốc để so: từ đây mỗi thay đổi phải đạt luật `JUDGE` so với mức cao nhất từng kết quả đã đạt.
		JUDGE.anchor(build.calcsTab.mainOutput)
		local steps = array({})
		local function accept(least) JUDGE.accept(build.calcsTab.mainOutput, least) end
		-- `tell`: ghi thêm vào lý do dòng nào tạo ra thay đổi, dòng nào chưa tính.
		local function step(s, tell)
			s.after = snapshot()
			if req.dest and not s.reason then
				-- Bước đi tới đích: làm vì đích có nó. Số đo không đạt luật thì nói rõ như vậy.
				local fine = JUDGE.ok(build.calcsTab.mainOutput, JUDGE.UP.swap)
				accept(JUDGE.UP.swap)
				s.reason = TRUST.take()
				if s.reason and not fine then s.reason.basis, s.reason.flips = "guide", TRUST.list() end
				JUDGE.anchor(build.calcsTab.mainOutput)
			end
			s.reason = s.reason or TRUST.take()
			if tell and s.reason then tell(s.reason) end
			steps[#steps + 1] = s
		end
		local function score() return objective(build.calcsTab.mainOutput, w) end
		local level = build.characterLevel
		local itemsTab = build.itemsTab
		-- Bước nào cũng thử tới hết; `limit` chỉ để app không treo.
		local limit = LIMIT.new(tonumber(req.seconds) or math.huge)

		-- 1. Level và chất lượng gem chính.
		local gemNext
		local ambush = AMBUSH.info(build.calcsTab.mainOutput)
		local dpsBefore, costBefore = out_dps(build.calcsTab.mainOutput), num(build.calcsTab.mainOutput.ManaCost)
		local levels = mainInst.gemData.grantedEffect.levels or {}
		local best = mainInst.level
		for l = mainInst.level + 1, 20 do
			if levels[l] and num(levels[l].levelRequirement) <= level then best = l end
		end
		for _, x in ipairs({ { key = "level", kind = "gem_level", to = best }, { key = "quality", kind = "gem_quality", to = 20 } }) do
			local from = num(mainInst[x.key])
			local function set(v)
				mainInst[x.key] = v
				build.skillsTab:ProcessSocketGroup(group)
				rebuild()
			end
			-- Level cao đòi nhiều thuộc tính hơn: không đủ thì lùi dần.
			for to = x.to, from + 1, x.key == "level" and -1 or -20 do
				set(to)
				if JUDGE.ok(build.calcsTab.mainOutput, JUDGE.UP.seen) then
					accept(JUDGE.UP.seen)
					local why = x.key == "level" and TRUST.gem(TRUST.take(), mainInst.gemData, to, mainInst.gemData, from) or nil
					step({ kind = x.kind, gem = mainInst.gemData.name, from = from, to = to, reason = why })
					break
				end
				-- Level cao nhất không được chọn: nói rõ được gì và mất gì, thay vì im lặng.
				if x.key == "level" and to == x.to then
					local now = build.calcsTab.mainOutput
					gemNext = { dps_gain = out_dps(now) / math.max(1, dpsBefore) - 1, cost_from = costBefore, cost_to = num(now.ManaCost), lack = attribute_lack(now) }
				end
				set(from)
			end
			if x.key == "level" and mainInst.level == x.to then gemNext = nil end
		end

		-- Điểm passive còn dư trước khi đổi gì.
		local spent, ascendancySpent = 0, 0
		for _, node in pairs(build.spec.allocNodes) do
			if node.type ~= "ClassStart" and node.type ~= "AscendClassStart" and not node.isQuestReward then
				if node.ascendancyName then ascendancySpent = ascendancySpent + 1 else spent = spent + 1 end
			end
		end
		-- Chắc chắn có ít nhất level - 1 điểm; điểm thưởng từ quest thì app không biết đã nhận chưa.
		local unspent = math.max(0, level - 1 - spent)
		local toward, unmeasured, keptNodes = nil, array({}), array({})
		local uniqueSlots = {}
		for _, u in ipairs(req.dest and req.dest.uniques or {}) do uniqueSlots[u.slot] = true end
		if req.dest then
			-- Đi theo đích: PoB chỉ xếp thứ tự, không bỏ bước nào vì đo thấy thấp hơn.
			local later = DEST.supports(req.dest, group, mainInst, w, step)
			local nodes = limit.run("passive", DEST.passives, req.dest, w, unspent, limit.at, step)
			local skills, ascendancy = DEST.missing(req.dest)
			toward = { same_skill = later ~= nil, later = array(later or {}), nodes_left = nodes, skills = skills, ascendancy = ascendancy }
			-- Đích có thể đổi hệ hoặc cách đánh: phần trang bị chấm theo build mới.
			local share, dot, crit = AIM.split(build.calcsTab.mainOutput)
			aim.floor = { share = aim.type and share[aim.type] or 0, crit = crit, dot = dot }
			JUDGE.anchor(build.calcsTab.mainOutput)
		end
		if not req.dest then
		-- 2. Support: đổi cái yếu, rồi thêm vào ô trống.
		local function adopt(list)
			for _, s in ipairs(list) do steps[#steps + 1] = s end
		end
		local function quiet() end
		-- Support hợp với skill mà bỏ đi PoB thấy như không: nó lo việc PoB không đo (bắn lan, cơ động, Impale...).
		-- Giữ nguyên và báo cho người chơi, vì thay nó là làm hỏng lối chơi mà không biết.
		do
			local active = build.calcsTab.mainEnv.player.mainSkill
			local calcFunc, base = build.calcsTab:GetMiscCalculator()
			for _, g in ipairs(group.gemList) do
				local e = g.enabled ~= false and g.gemData and g.gemData.grantedEffect
				if e and e.support and calcLib.canGrantedEffectSupportActiveSkill(e, active) then
					g.enabled = false
					local helps = JUDGE.helps(base, calcFunc(nil, false, nil, false))
					g.enabled = true
					if not helps then
						g.rgKeep = true
						unmeasured[#unmeasured + 1] = g.gemData.name
					end
				end
			end
			rebuild()
		end
		-- Notable PoB đọc không hết: giữ, và nói cho người chơi biết.
		for _, node in pairs(build.spec.allocNodes) do
			if node.type == "Notable" and not node.isQuestReward and not node.ascendancyName and (node.extra or node.unknown) then keptNodes[#keptNodes + 1] = node.dn end
		end
		table.sort(keptNodes)
		local found = {}
		-- Ô sau đổi rồi thì ô trước có khi cần viên khác: làm lại tới khi một lượt không đổi gì.
		repeat
			local n = #found
			limit.run("support", optimize_supports, w, req.support_pool, limit.at, quiet, group, found)
		until #found == n
		adopt(found)
		local function supports()
			local n = 0
			for _, g in ipairs(group.gemList) do
				if g.gemData and g.gemData.grantedEffect and g.gemData.grantedEffect.support then n = n + 1 end
			end
			return n
		end
		local main = build.calcsTab.mainEnv.player.mainSkill
		while supports() < 5 and not limit.over("support") do
			local first
			for _, id in ipairs(req.support_pool or {}) do
				local gem = gem_of(id)
				if gem and gem.grantedEffect and FAMILY.fits(gem, group.gemList) and can_support(gem.grantedEffect, main) then first = gem break end
			end
			if not first then break end
			local kept = {}
			for _, g in ipairs(group.gemList) do kept[g], g.rgKeep = g.rgKeep or false, true end
			group.gemList[#group.gemList + 1] = new_gem(first, 1)
			group.gemList[#group.gemList].rgFree = true
			local alone = build.calcsTab.mainOutput
			build.skillsTab:ProcessSocketGroup(group)
			rebuild()
			limit.run("support", optimize_supports, w, req.support_pool, limit.at, quiet, group)
			group.gemList[#group.gemList].rgFree = nil
			for g, keep in pairs(kept) do g.rgKeep = keep end
			if not JUDGE.ok(build.calcsTab.mainOutput, JUDGE.UP.add) then
				table.remove(group.gemList)
				rebuild()
				TRUST.rivals = nil
				break
			end
			accept(JUDGE.UP.add)
			local new = group.gemList[#group.gemList].gemData
			local why = TRUST.gem(TRUST.rest(TRUST.take(), alone, build.calcsTab.mainOutput, { new }), new, 1)
			step({ kind = "support_add", to = new.name, socket = supports(), reason = why })
		end

		-- 3. Điểm passive còn dư, rồi đổi node yếu.
		local left = req.free_only and 0 or unspent
		while left > 0 and not limit.over("passive") do
			local calcFunc, base = build.calcsTab:GetMiscCalculator()
			local b = objective(base, w)
			local pick, per
			-- giả định: passive_path
			for _, n in ipairs(frontier(build.spec, math.min(3, left))) do
				local o = known_path(n.path) and calcFunc({ addNodes = set_of(n.path) }, false, nil, false)
				if o and JUDGE.useful(base, o) then
					local g = (objective(o, w) - b) / #n.path
					if not per or g > per then pick, per = n, g end
				end
			end
			if not pick then break end
			local add = array({})
			for _, n in ipairs(pick.path) do add[#add + 1] = n.dn end
			left = left - #pick.path
			local path = { unpack(pick.path) }
			build.spec:AllocNode(pick)
			rebuild()
			accept("spend")
			step({ kind = "passive", add = add, remove = array({}), reason = TRUST.nodes(TRUST.take(), path) })
		end
		local swaps = {}
		limit.run("passive", optimize_tree, w, limit.at, quiet, swaps)
		adopt(swaps)
		end

		-- 4. Aura và skill phụ còn thiếu.
		local used, has, minion = {}, {}, false
		for _, g in ipairs(build.skillsTab.socketGroupList) do
			for _, inst in ipairs(g.gemList) do
				local e = inst.gemData and inst.gemData.grantedEffect
				if e and not e.support and g.enabled then
					local t = e.skillTypes or {}
					used[inst.gemData.gameId or ""] = true
					if t[SkillType.Travel] then has.move = true
					elseif t[SkillType.Mark] then has.mark = true
					elseif t[SkillType.AppliesCurse] then has.curse = true
					elseif not t[SkillType.Persistent] and (t[SkillType.Buff] or t[SkillType.Warcry]) then has.buff = true end
				end
			end
		end
		local gemLevel = math.min(20, math.max(1, math.floor(level / 5)))
		-- Dùng Spirit trống cho aura không phải là mất. mức app chọn: 0 là tạm bỏ mốc, bước aura xong thì đo lại.
		playing.spare, JUDGE.ref.spare = 0, 0
		TRUST.each_ref(function(ref) ref.spare = 0 end)
		for _, a in ipairs(req.dest and {} or limit.run("aura", add_auras, w, gemLevel, used, limit.at)) do step({ kind = "aura", to = a.name, spirit = a.spirit, reason = a.reason }) end
		local weaponSlot = itemsTab.slots["Weapon 1"]
		local weapon = itemsTab.items[weaponSlot.selItemId]
		local mini = {
			gems = { mainInst.gemData.gameId }, gem_level = gemLevel, level = level,
			weapon = weapon and weapon.base.type or weapon_types(mainInst.gemData.gameId)[1] or "Staff",
		}
		local pool = {}
		for _, id in ipairs(req.extra_pool or {}) do
			local gem = gem_of(id)
			local t = gem and not used[id] and gem.grantedEffect.skillTypes
			local role = t and (t[SkillType.Travel] and "move" or t[SkillType.Mark] and "mark" or t[SkillType.AppliesCurse] and "curse"
				or (t[SkillType.Buff] or t[SkillType.Warcry]) and "buff")
			if role and not has[role] then pool[#pool + 1] = id end
		end
		for _, c in ipairs(req.dest and {} or limit.run("skill", add_combo, w, mini, pool, limit.at)) do step({ kind = "skill", to = c.name, role = c.role, reason = c.reason }) end
		local searched = limit.spent()
		playing.spare = spare_spirit(build.calcsTab.mainOutput)
		JUDGE.ref.spare = playing.spare
		TRUST.each_ref(function(ref) ref.spare = playing.spare end)
		local spare = not req.dest and not req.free_only and CHECK.spare(used, gemLevel) or nil
		-- Support và cây đã đổi: tỉ lệ giữa các phần của vòng đánh cũng đổi, đo lại trước khi chấm đồ.
		CYCLE.measure(group, mainInst, true)
		local afterFree = snapshot()
		local xml = CYCLE.save()
		-- Flask và charm: chấm trên build đang có, trước khi giả định đồ mới.
		local flasks = not req.free_only and FLASK.advise(level) or nil
		assumes.crit_ramp = assumes.crit_ramp or ASSUME.crit_ramp()
		local trades, ramp
		if not req.free_only then trades, ramp = TRADE.advise(w, group, req.support_pool, level) end
		assumes.crit_ramp = assumes.crit_ramp or ramp

		-- Anoint: cây đã ổn định sau các bước trên, và notable của đích sẽ cộng trên cây thì không gắn.
		-- Kháng thiếu để đồ và rune bù: mỗi dây chuyền chỉ gắn được một notable.
		local instil
		if not req.free_only then
			local skip = {}
			for _, id in ipairs(req.dest and req.dest.nodes or {}) do
				local node = build.spec.nodes[id]
				if node and node.dn then skip[node.dn] = true end
			end
			local mixed, base
			instil, mixed, base = INSTIL.advise(w, skip)
			for _, c in ipairs(mixed or {}) do TRADE.note(trades.picks, c, base, TRADE.WIN) end
		end
		resistPenalty, gearLater = 0.01, false
		-- 5. Trang bị: đo từng ô, rồi thay dần từ ô có ích nhất, tính lại sau mỗi món.
		local names, twoHanded = {}, false
		local info = weapon and data.weaponTypeInfo[weapon.base.type]
		if weapon and not (info or {}).oneHand then twoHanded = true end
		for _, slot in ipairs(GEAR_SLOTS) do
			if not (slot == "Weapon 2" and twoHanded and not itemsTab.items[itemsTab.slots[slot].selItemId]) then names[#names + 1] = slot end
		end
		local body = itemsTab.items[itemsTab.slots["Body Armour"].selItemId]
		local function search(slot)
			local cur = itemsTab.items[itemsTab.slots[slot].selItemId]
			mini.defence = cur and cur.base.subType or body and body.base.subType or "Evasion"
			-- Tay trái giữ đúng loại đang cầm: skill khác của người chơi có thể cần nó.
			mini.offhand = slot == "Weapon 2" and cur and item_kind(cur.base) or nil
			-- Món tốt nhất theo điểm gộp. Nó không đạt luật thì dò lại, lần này tránh những dòng làm một mặt giảm quá mức.
			local least, mixed = slot:match("^Jewel ") and JUDGE.UP.jewel or JUDGE.UP.gear, nil
			for _, steer in ipairs({ false, { ref = JUDGE.ref, least = least } }) do
				JUDGE.steer = steer or nil
				local okPiece, piece = pcall(best_piece, slot, mini, w, math.huge)
				JUDGE.steer = nil
				if okPiece and piece and #piece.mods > 0 then
					local o = build.calcsTab:GetMiscCalculator()({ repSlotName = slot, repItem = piece_item(piece, level) })
					local call = JUDGE.call(JUDGE.ref, JUDGE.mark(o), least)
					-- Mức tăng chỉ để xếp thứ tự các ô.
					if call == "better" then return piece, math.max(0.001, objective(o, w) - score()), mixed end
					if call == "trade" and not mixed then mixed = { piece = piece, o = o, broken = JUDGE.reasons(JUDGE.ref, JUDGE.mark(o), least) } end
				end
			end
			return nil, 0, mixed
		end
		local slots, order = array({}), {}
		for _, slot in ipairs(req.free_only and {} or names) do
			local cur = itemsTab.items[itemsTab.slots[slot].selItemId]
			local _, gain = search(slot)
			local row = { slot = slot, item = cur and cur.name or nil, rarity = cur and cur.rarity or nil, better = gain > 0 }
			slots[#slots + 1] = row
			-- Unique hay đồ có chỉ số PoB không hiểu hết, nên chỉ báo, không tự thay.
			-- Ô mà đích dùng unique cũng vậy: tìm đúng unique đó, không thay bằng rare.
			if not uniqueSlots[slot] and (not cur or cur.rarity ~= "UNIQUE") then order[#order + 1] = { slot = slot, gain = gain, row = row } end
		end
		table.sort(order, function(x, y) return x.gain > y.gain or (x.gain == y.gain and x.slot < y.slot) end)
		local gear = array({})
		local function replace(name)
			local piece, gain, mixed = search(name)
			local cur = itemsTab.items[itemsTab.slots[name].selItemId]
			if mixed and trades then
				local p, lines = gear_list(w, { level = level }, { [name] = mixed.piece }, { name })[1], array({})
				for _, list in ipairs({ p.implicit, p.mods }) do for _, l in ipairs(list) do lines[#lines + 1] = l end end
				TRADE.note(trades.picks, {
					kind = "rare", name = p.base, slot = name, place = SOCKET.place(name), from = cur and cur.name or nil, lines = lines, o = mixed.o, broken = mixed.broken,
					again = function(calc) return calc({ repSlotName = name, repItem = piece_item(mixed.piece, level) }) end,
				}, build.calcsTab.mainOutput, name:match("^Jewel ") and JUDGE.UP.jewel or JUDGE.UP.gear)
			end
			if piece then
				local old = snapshot()
				-- Dòng quan trọng đứng đầu.
				piece = gear_list(w, { level = level }, { [name] = piece }, { name })[1]
				local base = piece_item(piece, level).base
				wear(name, piece, level)
				accept(name:match("^Jewel ") and JUDGE.UP.jewel or JUDGE.UP.gear)
				local why = TRUST.piece(TRUST.take(), name, piece, level, cur)
				local now = snapshot()
				gear[#gear + 1] = {
					slot = name, place = SOCKET.place(name), base = piece.base, implicit = piece.implicit, mods = piece.mods,
					kind = item_kind(base),
					gain = gain, dps_gain = now.dps / math.max(1, old.dps) - 1, hit_gain = now.hit / math.max(1, old.hit) - 1,
					replaces = cur and cur.name or nil, results = { before = old.result, after = now.result }, reason = why,
				}
			end
			return gain
		end
		for _, x in ipairs(order) do x.row.better = replace(x.slot) > 0 end

		-- 6. Jewel, sau khi đã thay đồ; ổ trống trước, vì chỉ thêm chứ không mất gì.
		local sockets = {}
		for _, name in ipairs(req.free_only and {} or SOCKET.jewels()) do
			local cur = itemsTab.items[itemsTab.slots[name].selItemId]
			sockets[#sockets + 1] = { name = name, item = cur }
		end
		table.sort(sockets, function(x, y)
			if not x.item ~= not y.item then return not x.item end
			return x.name < y.name
		end)
		for _, x in ipairs(sockets) do
			-- Jewel unique và Time-Lost ăn theo node quanh ổ nên không tự thay.
			local special = x.item and (x.item.rarity == "UNIQUE" or x.item.base.subType == "Radius")
			slots[#slots + 1] = {
				slot = x.name, place = SOCKET.place(x.name), item = x.item and x.item.name or nil, rarity = x.item and x.item.rarity or nil,
				better = not special and replace(x.name) > 0,
			}
		end

		-- 7. Unique đáng thử: hơn cả món đang mặc lẫn món rare vừa đề nghị cho ô đó. Chỉ nêu, không tự thay.
		local uniques = array({})
		for _, u in ipairs(req.free_only and {} or unique_tips(w, { level = level }, { max = 5 })) do
			if not uniqueSlots[u.slot] then
				local old = snapshot()
				local function wearing(calc) return calc({ repSlotName = u.slot, repItem = u.item }) end
				local out = wearing(build.calcsTab:GetMiscCalculator())
				local now = player_snapshot(out)
				local cur = itemsTab.items[itemsTab.slots[u.slot].selItemId]
				local why = TRUST.lost_lines(TRUST.probe(build.calcsTab.mainOutput, out, wearing, function(_, m, e) return JUDGE.call(e.ref, m, JUDGE.UP.gear, gearLater) == "better" end), cur)
				if TRUST.only_packs(JUDGE.ref, JUDGE.ref, JUDGE.mark(out), JUDGE.UP.gear) then why.rests[1] = "pack_hits" end
				local mods, implicit, unknown = array({}), array({}), array({})
				for _, l in ipairs(u.item.implicitModLines) do
					if u.item:CheckModLineVariant(l) then implicit[#implicit + 1] = itemLib.applyRange(l.line, l.range or 0.5, l.valueScalar or 1) end
				end
				for _, l in ipairs(u.item.explicitModLines) do
					if u.item:CheckModLineVariant(l) then
						local text = itemLib.applyRange(l.line, l.range or 0.5, l.valueScalar or 1)
						mods[#mods + 1] = text
						if not understood(l.line) then unknown[#unknown + 1] = text end
					end
				end
				uniques[#uniques + 1] = {
					slot = u.slot, name = u.name, base = u.base, implicit = implicit, mods = mods, unmeasured = unknown, variants = #(u.item.variantList or {}) > 1, kind = item_kind(u.item.base),
					gain = u.gain, dps_gain = now.dps / math.max(1, old.dps) - 1, hit_gain = now.hit / math.max(1, old.hit) - 1,
					results = { before = old.result, after = now.result }, reason = why,
				}
			end
		end

		-- 8. Rune cho đồ sẽ mặc: món giữ lại và món mới.
		local runes, runesKept, used, fresh = array({}), array({}), {}, {}
		for _, g in ipairs(gear) do fresh[g.slot] = true end
		for _, name in ipairs(req.free_only and {} or SOCKET.SLOTS) do
			local item = itemsTab.items[itemsTab.slots[name].selItemId]
			for _, rune in ipairs(item and item.runes or {}) do used[SOCKET.id(rune)] = (used[SOCKET.id(rune)] or 0) + 1 end
		end
		for _, name in ipairs(req.free_only and {} or SOCKET.SLOTS) do
			local old = snapshot()
			local r, unknown, item = SOCKET.runes(name, w, used)
			for _, rune in ipairs(unknown or {}) do runesKept[#runesKept + 1] = rune end
			if r then
				for _, rune in ipairs(r.now) do used[SOCKET.id(rune)] = (used[SOCKET.id(rune)] or 0) - 1 end
				for _, rune in ipairs(r.runes) do used[SOCKET.id(rune)] = (used[SOCKET.id(rune)] or 0) + 1 end
				itemsTab:AddItem(item, true)
				itemsTab.slots[name]:SetSelItemId(item.id)
				itemsTab:PopulateSlots()
				rebuild()
				accept(JUDGE.UP.rune)
				r.reason = TRUST.runes(TRUST.take(), name, item, r)
				local now = snapshot()
				r.new_item = fresh[name] or false
				if r.new_item then r.item = item.baseName end
				r.results = { before = old.result, after = now.result }
				runes[#runes + 1] = r
			end
		end
		-- Kết quả sau cùng gồm cả notable gắn lên dây chuyền, khi với đồ mới nó vẫn có ích.
		local amulet = itemsTab.items[itemsTab.slots["Amulet"].selItemId]
		if instil and not INSTIL.locked(amulet) then
			local id = itemsTab.slots["Amulet"].selItemId
			local names = { unpack(instil.keep) }
			names[#names + 1] = instil.picks[1].name
			local fresh = INSTIL.with(amulet, names)
			itemsTab:AddItem(fresh, true)
			itemsTab.slots["Amulet"]:SetSelItemId(fresh.id)
			itemsTab:PopulateSlots()
			rebuild()
			if not JUDGE.ok(build.calcsTab.mainOutput, JUDGE.UP.instil) then
				itemsTab.slots["Amulet"]:SetSelItemId(id)
				itemsTab:PopulateSlots()
				rebuild()
			end
		end
		CYCLE.measure(group, mainInst, true)
		local named = {}
		for _, s in ipairs(steps) do if s.kind == "support" or s.kind == "support_add" then named[s.to] = true end end
		for _, p in ipairs(trades and trades.picks or {}) do if p.kind == "support" then named[p.name] = true end end
		for _, s in ipairs(trades and trades.skills or {}) do named[s.to] = true end
		assumes.category = FAMILY.unsure(named)
		-- Build chưa có Mana đỡ đòn nhưng lời khuyên thêm vào: số này là của build sau khi theo hết.
		if not assumes.mana_full then
			assumes.mana_full = ASSUME.mana_full()
			if assumes.mana_full then assumes.mana_full.later = true end
		end
		return {
			archetypes = archetypes,
			direction = direction, instil = instil, spare = spare,
			report = report, before = before, after_free = afterFree, after = snapshot(), steps = steps, slots = slots, gear = gear,
			runes = runes, runes_kept = runesKept, flasks = flasks, uniques = uniques, trades = trades,
			tested = TRUST.tested(), toward = toward, cut = array(limit.cut), searched = searched, unmeasured = unmeasured, notices = notices, runes_now = runesNow, gem_next = gemNext, ambush = ambush, assumes = assumes, kept_nodes = keptNodes, uncounted = CODEX.uncounted(mainInst), impale = AMBUSH.impales(build.calcsTab.mainEnv),
			unspent = unspent, ascendancy_spent = ascendancySpent, skill = mainInst.gemData.name, gem_level = mainInst.level, gem_level_max = best,
			xml = #steps > 0 and xml or nil, xml_full = CYCLE.save(), cycle = cycle,
		}
	end)
end

function runeglass_advise(json)
	local req = dkjson.decode(json)
	return ASSUME.against(req.boss, function() return advise(req) end)
end

-- ===== Craft: thêm dòng nào vào món đồ thì lợi nhất cho build =====
-- Chỉ đo cái được và cái mất. Tỉ lệ ra từng dòng không có trong dữ liệu (trọng số chỉ là 0 hoặc 1) nên không nói tỉ lệ.
-- mức app chọn: nêu tối đa mấy dòng và mấy essence, cho vừa khung nhỏ của overlay.
local CRAFT = { LINES = 4, ESSENCES = 2 }

-- "+(20-30) to maximum Life" -> "+# to maximum Life", {{20, 30}}.
local function line_shape(line)
	local ranges = {}
	local shape = line:gsub("%((%-?[%d%.]+)%-(%-?[%d%.]+)%)", function(a, b)
		ranges[#ranges + 1] = { tonumber(a), tonumber(b) }
		return "\1"
	end):gsub("[%d%.]*%d", function(v)
		ranges[#ranges + 1] = { tonumber(v), tonumber(v) }
		return "\2"
	end)
	-- Số cố định và khoảng nằm lẫn nhau: xếp lại theo thứ tự trong dòng.
	local fixed, ordered, a, b = 0, {}, 0, 0
	for c in shape:gmatch("[\1\2]") do if c == "\1" then fixed = fixed + 1 end end
	for c in shape:gmatch("[\1\2]") do
		if c == "\1" then a = a + 1 ordered[#ordered + 1] = ranges[a] else b = b + 1 ordered[#ordered + 1] = ranges[fixed + b] end
	end
	return (shape:gsub("[\1\2]", "#")), ordered
end

local function line_matches(shape, values, want, ranges)
	if shape ~= want or #values ~= #ranges then return false end
	for i, r in ipairs(ranges) do
		local v = values[i][1]
		if v < math.min(r[1], r[2]) - 0.01 or v > math.max(r[1], r[2]) + 0.01 then return false end
	end
	return true
end

-- Mọi dòng đổi luật craft của món: dòng gốc, dòng thường, rune, enchant.
function CRAFT.each_rule(item, see)
	for _, list in ipairs({ "implicitModLines", "explicitModLines", "runeModLines", "enchantModLines" }) do
		for _, l in ipairs(item[list] or {}) do if not l.disabled then see(l.line) end end
	end
end

-- Món có tối đa mấy prefix, mấy suffix: Magic 1 và 1, Rare 3 và 3, jewel Rare 2 và 2, rồi cộng trừ theo dòng
-- "+1 Suffix Modifier allowed". nguồn: codex/crafting.json, limits; codex/keywords.json, từ khoá AllowedModCountChange
function CRAFT.limits(item, rarity)
	local base = rarity == "MAGIC" and 1 or item.base.type == "Jewel" and 2 or 3
	local most = { Prefix = base, Suffix = base }
	CRAFT.each_rule(item, function(line)
		local n, kind = line:match("([+-]%d+) (%a+) Modifiers? allowed")
		if most[kind] then most[kind] = most[kind] + tonumber(n) end
	end)
	return { Prefix = math.max(0, most.Prefix), Suffix = math.max(0, most.Suffix) }
end

-- Món được mang mấy dòng Crafted. nguồn: codex/keywords.json, từ khoá Crafted; codex/runes.json, Astrid's Creativity
function CRAFT.crafted_limit(item)
	local most = 1
	CRAFT.each_rule(item, function(line) most = most + (tonumber(line:match("Can have (%d+) additional Crafted Modifier")) or 0) end)
	return most
end

-- Mã affix mà essence và liquid emotion thêm vào: dòng loại đó không ra tự nhiên được, nên có nó tức là món đã có dòng Crafted,
-- kể cả khi game chỉ ghi "(fractured)" (Potent Liquid Contempt, Essence of the Breach).
function CRAFT.sources()
	if CRAFT.made then return CRAFT.made end
	CRAFT.made = {}
	local function walk(v)
		if type(v) == "table" then for _, x in pairs(v) do walk(x) end else CRAFT.made[v] = true end
	end
	for _, list in ipairs({ data.essences, data.emotions or {} }) do for _, e in pairs(list) do walk(e.mods) end end
	return CRAFT.made
end

-- Game chỉ ghi các dòng, không ghi affix. Thử mọi cách ghép dòng thành affix ra được trên base này. `most`: xem `CRAFT.limits`.
-- Trả về {Prefix, Suffix, groups, kinds (theo dòng), crafted (số dòng Crafted chắc chắn có)}, hoặc nil khi không ghép được hay có
-- nhiều đáp án khác nhau.
function CRAFT.affixes(item, most)
	local lines, flagged = {}, false
	for i, l in ipairs(item.explicitModLines) do
		local shape, values = line_shape(l.line)
		flagged = flagged or l.crafted
		lines[i] = { shape = shape, values = values, crafted = l.crafted }
	end
	local options, seen, made = {}, {}, CRAFT.sources()
	for _, id in ipairs(sorted_keys(data.itemMods[item.base.type] or data.itemMods.Item)) do
		local m = (data.itemMods[item.base.type] or data.itemMods.Item)[id]
		if m.type == "Prefix" or m.type == "Suffix" then
			local weight = 0
			for i, tag in ipairs(m.weightKey or {}) do
				if item.base.tags[tag] or tag == "default" then weight = m.weightVal[i] break end
			end
			-- Affix không ra tự nhiên chỉ nhận khi essence hay emotion cho nó, hoặc game ghi dòng đó là Crafted.
			local natural, used = weight > 0, {}
			local flagged_only = not natural and m.affix ~= "Essences" and not made[id]
			local ok = not flagged_only or flagged
			for _, whole in ipairs(ok and m or {}) do
				for part in whole:gmatch("[^\n]+") do
					local want, ranges = line_shape(part)
					local at
					for i, l in ipairs(lines) do
						if not used[i] and (l.crafted or not flagged_only) and line_matches(l.shape, l.values, want, ranges) then at = i break end
					end
					if at then used[at] = true else ok = false break end
				end
				if not ok then break end
			end
			if ok and next(used) then
				local key = { m.type, m.group }
				for i in pairs(used) do key[#key + 1] = i end
				table.sort(key, function(x, y) return tostring(x) < tostring(y) end)
				key = table.concat(key, "|")
				local crafted = not natural
				for i in pairs(used) do crafted = crafted or lines[i].crafted end
				if not seen[key] then
					seen[key] = { kind = m.type, group = m.group, used = used, crafted = crafted }
					options[#options + 1] = seen[key]
				elseif not crafted then
					seen[key].crafted = false
				end
			end
		end
	end
	local found, clash = nil, false
	local covered, chosen, count, groups = {}, {}, { Prefix = 0, Suffix = 0 }, {}
	local function search()
		if clash then return end
		local first
		for i = 1, #lines do if not covered[i] then first = i break end end
		if not first then
			local kinds, crafted = {}, 0
			for _, o in ipairs(chosen) do
				for i in pairs(o.used) do kinds[i] = o.kind end
				if o.crafted then crafted = crafted + 1 end
			end
			if found and (found.Prefix ~= count.Prefix or found.Suffix ~= count.Suffix) then clash = true return end
			found = found or { Prefix = count.Prefix, Suffix = count.Suffix, groups = {}, kinds = kinds, crafted = crafted }
			found.crafted = math.min(found.crafted, crafted)
			for g in pairs(groups) do found.groups[g] = true end
			return
		end
		for _, o in ipairs(options) do
			local free = o.used[first] and count[o.kind] < most[o.kind] and not groups[o.group]
			for i in pairs(o.used) do if covered[i] then free = false end end
			if free then
				for i in pairs(o.used) do covered[i] = true end
				chosen[#chosen + 1], count[o.kind], groups[o.group] = o, count[o.kind] + 1, true
				search()
				chosen[#chosen], count[o.kind], groups[o.group] = nil, count[o.kind] - 1, nil
				for i in pairs(o.used) do covered[i] = nil end
			end
		end
	end
	search()
	return not clash and found or nil
end

-- `gain(change)`: build đổi ra sao so với chính món này khi sửa danh sách dòng của nó. Trả về điểm gộp (chỉ để xếp thứ tự) và các số của
-- `JUDGE.mark`. `ref`: số của build khi mặc chính món này. Dòng nào cũng phải đạt luật `JUDGE` mới nêu.
function CRAFT.advise(item, ref, gain)
	if item.corrupted or item.mirrored or item.sanctified or (item.rarity ~= "MAGIC" and item.rarity ~= "RARE") then return nil end
	-- Đồ magic tính chỗ trống theo giới hạn khi lên rare.
	local most = CRAFT.limits(item, "RARE")
	local has = CRAFT.affixes(item, CRAFT.limits(item, item.rarity))
	if not has then return { known = false } end
	local function add(lines)
		return gain(function(list) for _, l in ipairs(lines) do list[#list + 1] = { line = l, modTags = {} } end end)
	end
	local out = {
		known = true, magic = item.rarity == "MAGIC", prefix = math.max(0, most.Prefix - has.Prefix), suffix = math.max(0, most.Suffix - has.Suffix),
		-- Essence thêm dòng Crafted, nên món đã đủ dòng Crafted thì không dùng được nữa.
		crafted = has.crafted >= CRAFT.crafted_limit(item),
		lines = setmetatable({}, { __jsontype = "array" }), essences = setmetatable({}, { __jsontype = "array" }),
	}
	local room = { Prefix = out.prefix, Suffix = out.suffix }
	local list = {}
	for _, a in ipairs(affix_pool(item.base, num(item.itemLevel) > 0 and item.itemLevel or build.characterLevel)) do
		if room[a.kind] > 0 and not has.groups[a.group] then list[#list + 1] = { kind = a.kind, text = table.concat(a.lines, "\n"), lines = a.lines } end
	end
	for _, x in ipairs(list) do
		local g, mark = add(x.lines)
		x.gain, x.fine, x.lines = g, JUDGE.call(ref, mark, JUDGE.UP.craft) == "better", nil
	end
	local function top(l, n, into)
		table.sort(l, function(x, y) return x.gain > y.gain or (x.gain == y.gain and x.text < y.text) end)
		for _, x in ipairs(l) do
			if #into < n and x.fine then into[#into + 1] = x end
			x.fine = nil
		end
	end
	top(list, CRAFT.LINES, out.lines)
	-- Essence thường nâng đồ magic lên rare kèm đúng một dòng. Perfect Essence dùng cho đồ rare: bỏ ngẫu nhiên một dòng
	-- (cùng loại nếu loại đó đã đầy) rồi thêm dòng của nó, nên lấy trung bình của mọi khả năng bị bỏ.
	-- Bảng essence viết liền tên khiên ("CrestShield") và gọi quarterstaff là "Warstaff".
	local typ = item_kind(item.base) == "Warstaff" and "Warstaff" or item.base.type:gsub(" Shield$", "Shield")
	local best = {}
	for _, id in ipairs(out.crafted and {} or sorted_keys(data.essences)) do
		local e = data.essences[id]
		local modId = e.mods[typ]
		local m = modId and (data.itemMods.Item[modId] or data.itemMods.Exclusive[modId])
		local perfect = e.name:find("^Perfect ") ~= nil
		local kind = m and m.type or "Suffix"
		local known = m and e.name:find("Essence of") and not m.group:find("^EssenceDisplay") and num(m.level) <= math.max(num(item.itemLevel), 1)
		if known and not has.groups[m.group] and perfect ~= out.magic and (perfect or num(e.tierLevel) >= 12) then
			local lines, sure = split_lines(m), true
			for _, l in ipairs(lines) do sure = sure and understood(l) end
			local g, worst, fine
			if sure and not perfect and room[kind] > 0 then
				local mark
				g, mark = add(lines)
				fine = JUDGE.call(ref, mark, JUDGE.UP.craft) == "better"
			elseif sure and perfect then
				-- Trung bình của từng kết quả phải đạt luật; `worst`: mức giảm nặng nhất trong mọi khả năng, 0 khi không khả năng nào giảm quá mức.
				local sum, n, mean = 0, 0, {}
				worst = 0
				for i, l in ipairs(item.explicitModLines) do
					if not l.fractured and (room[kind] > 0 or has.kinds[i] == kind) then
						local v, mark = gain(function(all)
							table.remove(all, i)
							for _, x in ipairs(lines) do all[#all + 1] = { line = x, modTags = {} } end
						end)
						sum, n = sum + v, n + 1
						local _, down = JUDGE.change(ref, mark)
						if down > JUDGE.DOWN then worst = math.min(worst, -down) end
						for _, k in ipairs(JUDGE.RESULTS) do mean[k] = (mean[k] or 0) + mark[k] end
					end
				end
				g = n > 0 and sum / n or nil
				if g then
					for k in pairs(mean) do mean[k] = mean[k] / n end
					mean.hit, mean.leak = ref.hit, ref.leak
					local up, down = JUDGE.change(ref, mean)
					fine = up >= JUDGE.UP.craft and down <= JUDGE.DOWN
				end
			end
			local old = g and best[e.type]
			if g and (not old or fine and not old.fine or fine == old.fine and g > old.gain) then best[e.type] = { name = e.name, text = table.concat(lines, "\n"), gain = g, worst = worst, fine = fine } end
		end
	end
	local all = {}
	for _, k in ipairs(sorted_keys(best)) do all[#all + 1] = best[k] end
	top(all, CRAFT.ESSENCES, out.essences)
	return out
end

-- ===== "Hợp build?": một món đồ so với món đang mặc, cùng cách chấm với cố vấn =====

-- {xml, item, weight, damage, style, clear, archetypes, boss} -> {item, direction, report, base, best,
--   slots: [{slot, equipped, gain, call, broken, after, report, rule (flask, charm)}], lines: [{text, gain}] cho ô `best`}.
-- `call` là kết luận theo luật `JUDGE`, `broken` là các điều kiện cứng bị phạm. `gain` cùng thang với gear[].gain của cố vấn, chỉ để
-- chọn ô khi nhiều ô cùng kết luận; `lines[].gain` là mức giảm nhiều nhất trong ba kết quả nếu món thiếu dòng đó.
local function item_fit(req)
	local w = math.min(1, math.max(0, tonumber(req.weight) or 0.5))
	-- Đổi boss thì phải nạp lại, vì kháng của boss cũ còn nằm trong build đang mở.
	local loading = req.xml .. (req.boss and "\n" .. req.boss.name or "")
	if loading ~= loadedXml then
		loadBuildFromXML(req.xml, "runeglass")
		loadedXml = loading
	end
	local raw = req.item:gsub("\r\n", "\n")
	local item = new("Item"):Item(raw)
	assert(item.base, "PoB không nhận ra món đồ này")
	return with_player_build(req, function(_, _, direction)
		local itemsTab = build.itemsTab
		local assumes = ASSUME.list(CYCLE.part_dps)
		local calcFunc, base = build.calcsTab:GetMiscCalculator()
		local was, ref, least = objective(base, w), JUDGE.mark(base), SOCKET.least(item)
		local carried
		item, carried = INSTIL.carry(item)
		if carried then raw = item:BuildRaw() end
		local weaponSet = build.calcsTab.mainEnv and build.calcsTab.mainEnv.weaponSet or itemsTab.activeItemSet.weaponSet
		local slots, best = setmetatable({}, { __jsontype = "array" }), nil
		-- mức app chọn: chỉ là thứ tự của bốn kết luận, để lấy ô lợi nhất.
		local outs = {}
		local RANK = { better = 3, trade = 2, same = 1, worse = 0 }
		local function add(s)
			slots[#slots + 1] = s
			local b = best and slots[best]
			if not b or RANK[s.call] > RANK[b.call] or s.call == b.call and s.gain > b.gain then best = #slots end
		end
		-- PoB không đo được ích lợi của flask và charm: chấm theo quy tắc của cố vấn.
		local rules = (item.base.flask or item.base.charm) and FLASK.fit(item)
		for _, r in ipairs(rules or {}) do
			local cur = FLASK.worn(r.slot)
			local gain = r.value(item)
			-- Hiệu ứng riêng của unique đang mang không được tính, nên không kết luận món khác hơn nó.
			if cur and cur.rarity == "UNIQUE" then gain, r.rule.why = math.min(gain, 0), "unique" end
			add({
				slot = r.slot, equipped = r.equipped, gain = gain, broken = setmetatable({}, { __jsontype = "array" }),
				call = gain >= FLASK.MIN_GAIN and "better" or gain <= -FLASK.MIN_GAIN and "worse" or "same",
				after = player_snapshot(base), report = extended(base), rule = r.rule,
			})
		end
		for _, slot in ipairs(itemsTab.orderedSlots) do
			local name = slot.slotName
			local usable
			if slot.nodeId then usable = build.spec.allocNodes[slot.nodeId]
			else usable = not name:match("Jewel") and (not slot.weaponSet or slot.weaponSet == weaponSet) and (slot.weaponSet or slot.shown()) end
			if not rules and usable and not slot.inactive and itemsTab:IsItemValidForSlot(item, name) then
				local cur = itemsTab.items[slot.selItemId]
				local o = calcFunc({ repSlotName = name, repItem = item })
				local now = JUDGE.mark(o)
				add({
					slot = name, place = SOCKET.place(name), equipped = cur and cur.name or nil, gain = objective(o, w) - was,
					call = JUDGE.call(ref, now, least), broken = JUDGE.reasons(ref, now, least), after = player_snapshot(o), report = extended(o),
				})
				outs[#slots] = o
			end
		end
		-- Đủ mana cả trước lẫn sau mà không cần flask: giả định về flask không đổi gì.
		if assumes.mana and assumes.mana.bare >= 1 then
			local short = false
			for _, s in ipairs(slots) do short = short or s.after.uptime_bare < 1 end
			if not short then assumes.mana = nil end
		end
		-- Kết luận ở ô lợi nhất có đổi không khi giả định ở mức khác: món nên đổi thành không nên, hoặc ngược lại.
		local why
		if rules then why = TRUST.note("rule")
		elseif best then
			local s = slots[best]
			JUDGE.anchor(base)
			why = TRUST.probe(base, outs[best], function(calc) return calc({ repSlotName = s.slot, repItem = item }) end, function(a, b)
				return (JUDGE.call(a, b, least) == "better") == (s.call == "better")
			end)
			if s.call == "better" and TRUST.only_packs(ref, ref, JUDGE.mark(outs[best]), least) then why.rests[1] = "pack_hits" end
			for _, l in ipairs(item.explicitModLines) do if item:CheckModLineVariant(l) and TRUST.unknown(l) then why.missing[#why.missing + 1] = l.line end end
			TRUST.lost_lines(why, itemsTab.items[itemsTab.slots[s.slot].selItemId])
			JUDGE.ref = nil
		end
		-- Bỏ từng dòng rồi đo lại: dòng nào đáng giá với build này.
		local lines = setmetatable({}, { __jsontype = "array" })
		local worn = best and not rules and JUDGE.mark(calcFunc({ repSlotName = slots[best].slot, repItem = item }))
		for i, l in ipairs(item.explicitModLines) do
			local gain, must = 0, false
			-- Chữ mô tả của flask và charm ("Lasts 3 Seconds") không phải affix.
			local note = rules and (l.line:match("^Lasts ") or l.line:match("^Consumes ") or l.line:match("^Currently ") or l.line:match("^Recovers "))
			if best and not note then
				local less = new("Item"):Item(raw)
				table.remove(less.explicitModLines, i)
				less:BuildAndParseRaw()
				if rules then gain = slots[best].gain - rules[best].value(less)
				else
					local now = JUDGE.mark(calcFunc({ repSlotName = slots[best].slot, repItem = less }))
					gain = select(2, JUDGE.change(worn, now))
					-- Thiếu dòng này thì không mặc được hoặc hỏng thứ đang ổn: dòng phải có.
					must = #JUDGE.broken(worn, now) > 0
				end
			end
			if not note then lines[#lines + 1] = { text = l.line, gain = gain, must = must } end
		end
		-- Craft tiếp món này: so với chính nó ở ô lợi nhất. Jewel cũng vậy; flask và charm thì không, vì PoB không đo được.
		local craft
		if best and not rules then
			craft = CRAFT.advise(item, worn, function(change)
				local new_item = new("Item"):Item(raw)
				change(new_item.explicitModLines)
				new_item:BuildAndParseRaw()
				local o = calcFunc({ repSlotName = slots[best].slot, repItem = new_item })
				return objective(o, w) - was - slots[best].gain, JUDGE.mark(o)
			end)
		end
		return {
			craft = craft, assumes = assumes, instilled = setmetatable(carried or {}, { __jsontype = "array" }), item = item.name, direction = direction, report = extended(base), base = player_snapshot(base),
			best = best and best - 1, slots = slots, lines = lines, reason = why, tested = TRUST.tested(),
		}
	end)
end

function runeglass_item_fit(json)
	local req = dkjson.decode(json)
	return ASSUME.against(req.boss, function() return item_fit(req) end)
end
