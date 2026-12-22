-- Runeglass: chạy Path of Building (PoE2) không giao diện để tính chỉ số build.
-- Tiến trình con chạy trong thư mục src của PoB, chỉ tính toán: không mạng, không đọc file game.
local dkjson

function runeglass_init()
	dkjson = require "dkjson"
	return "ok"
end

local function num(v)
	return type(v) == "number" and v == v and v or 0
end

local function stats(output)
	local o = output or build.calcsTab.mainOutput or {}
	local dps = num(o.FullDPS)
	if dps <= 0 then dps = num(o.CombinedDPS) end
	if dps <= 0 then dps = num(o.TotalDPS) end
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
function runeglass_calc_xml(xml)
	loadBuildFromXML(xml, "runeglass")
	return dkjson.encode(stats())
end

-- XML build đang nạp: so sánh nhiều món đồ liên tiếp không phải nạp lại build.
local loadedXml

-- So sánh một món đồ (text Ctrl+C của game) với đồ đang mặc trong build đã import.
-- {xml, item} -> {item, base: chỉ số hiện tại, slots: [{slot, equipped, stats}]}.
function runeglass_compare_item(json)
	local req = dkjson.decode(json)
	if req.xml ~= loadedXml then
		loadBuildFromXML(req.xml, "runeglass")
		loadedXml = req.xml
	end
	local item = new("Item"):Item((req.item:gsub("\r\n", "\n")))
	assert(item.base, "PoB không nhận ra món đồ này")
	local itemsTab = build.itemsTab
	local calcFunc, calcBase = build.calcsTab:GetMiscCalculator()
	local weaponSet = build.calcsTab.mainEnv and build.calcsTab.mainEnv.weaponSet or itemsTab.activeItemSet.weaponSet
	local slots = {}
	for _, slot in ipairs(itemsTab.orderedSlots) do
		local name = slot.slotName
		if not name:match("^Jewel") and not slot.inactive and itemsTab:IsItemValidForSlot(item, name)
			and (not slot.weaponSet or slot.weaponSet == weaponSet) and (slot.weaponSet or slot.shown()) then
			local cur = itemsTab.items[slot.selItemId]
			local output = calcFunc({ repSlotName = name, repItem = item })
			slots[#slots + 1] = {
				slot = name,
				label = slot.label or name,
				equipped = cur and cur.name or nil,
				stats = runeglass_extended(output),
			}
		end
	end
	return dkjson.encode({
		item = item.name,
		base = runeglass_extended(calcBase),
		slots = slots,
	})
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

-- Loại vũ khí kỹ năng cần (nil với spell): lấy loại đầu tiên theo thứ tự tên.
local function weapon_for(gemId)
	local v = data.gemsByGameId[gemId]
	local g = v and (v[1] or select(2, next(v)))
	local wt = g and g.grantedEffect and g.grantedEffect.weaponTypes
	if not wt then return nil end
	local list = {}
	for k in pairs(wt) do list[#list + 1] = k end
	table.sort(list)
	return list[1]
end

-- Build do Runeglass tạo (JSON) -> XML của PoB.
local function to_xml(req)
	newBuild()
	local tree = build.spec.tree
	local classId = tree.classNameMap[req.class]
	assert(classId, "không có class " .. tostring(req.class))
	local class = tree.classes[classId]
	req.weapon = weapon_for(req.gems[1]) or "Staff"
	local itemsXml, slotsXml = baseline_items(req)
	local parts = {}
	local function add(s) parts[#parts + 1] = s end
	add('<?xml version="1.0" encoding="UTF-8"?>\n<PathOfBuilding2>\n')
	add(string.format('<Build level="%d" className="%s" mainSocketGroup="1" targetVersion="0_1"/>\n', req.level, esc(req.class)))
	add('<Skills activeSkillSet="1"><SkillSet id="1"><Skill enabled="true" mainActiveSkill="1">\n')
	for i, g in ipairs(req.gems) do
		add(string.format('<Gem gemId="%s" level="%d" quality="0" enabled="true"/>\n', esc(g), i == 1 and req.gem_level or 1))
	end
	add('</Skill></SkillSet></Skills>\n')
	add(string.format('<Tree activeSpec="1"><Spec treeVersion="%s" classInternalId="%s" ascendancyInternalId="%s" nodes="%s"/></Tree>\n',
		esc(build.spec.treeVersion), tostring(class.integerId), esc(req.ascendancy_id), table.concat(req.nodes, ",")))
	add(string.format('<Items activeItemSet="1">\n%s\n<ItemSet id="1">%s</ItemSet></Items>\n', itemsXml, slotsXml))
	add('</PathOfBuilding2>\n')
	return table.concat(parts)
end

-- {class, ascendancy_id, level, defence, nodes[], gems[]} -> chỉ số + XML (để mở trong PoB).
function runeglass_calc_gen(json)
	local req = dkjson.decode(json)
	req.gem_level = req.gem_level or math.min(20, math.max(1, math.floor(req.level / 5)))
	local xml = to_xml(req)
	loadBuildFromXML(xml, "runeglass")
	local s = stats()
	s.xml = xml
	return dkjson.encode(s)
end

-- ===== Tối ưu build tự tạo bằng phép tính của PoB (Giai đoạn C2) =====

local function out_dps(o)
	local dps = num(o.CombinedDPS) + (o.Minion and num(o.Minion.CombinedDPS) or 0)
	if dps <= 0 then dps = num(o.TotalDPS) end
	return dps
end

-- Mục tiêu: trung bình có trọng số của log(DPS) và log(EHP), nên tăng 10% DPS
-- và tăng 10% EHP được tính ngang nhau khi weight = 0.5.
-- Khi gợi ý cho build đã import: chỉ số gốc; một thay đổi làm hỏng thứ đang ổn bị loại,
-- và chỉ giữ thay đổi tăng mục tiêu ít nhất 0,005 (khoảng 0,5% DPS/EHP), khỏi đổi vặt.
local guard = nil
local GUARD_KEYS = {
	"FireResist", "ColdResist", "LightningResist", "Str", "Dex", "Int", "ReqStr", "ReqDex", "ReqInt",
	"SpiritUnreserved", "ManaRegenRecovery", "ManaLeechRate", "ManaPerSecondCost",
}
local function mana_ok(o)
	return num(o.ManaRegenRecovery) + num(o.ManaLeechRate) >= num(o.ManaPerSecondCost)
end
-- Kháng tụt dưới mức cũ (tối đa 75), thiếu thuộc tính, dùng quá Spirit, hết mana.
local function breaks(o)
	if not guard then return false end
	for _, k in ipairs({ "FireResist", "ColdResist", "LightningResist" }) do
		if num(o[k]) < math.min(num(guard[k]), 75) - 0.5 then return true end
	end
	for _, a in ipairs({ "Str", "Dex", "Int" }) do
		if num(o[a]) < num(o["Req" .. a]) and num(guard[a]) >= num(guard["Req" .. a]) then return true end
	end
	if num(o.SpiritUnreserved) < 0 and num(guard.SpiritUnreserved) >= 0 then return true end
	if mana_ok(guard) and not mana_ok(o) then return true end
	return false
end

local function objective(o, w)
	if breaks(o) then return -math.huge end
	return w * math.log(out_dps(o) + 1) + (1 - w) * math.log(num(o.TotalEHP) + 1)
end

local function movable(node)
	return node.modKey ~= "" and not node.ascendancyName and node.type ~= "ClassStart"
		and node.type ~= "AscendClassStart" and node.type ~= "Socket"
end

local function rebuild()
	build.buildFlag = true
	runCallback("OnFrame")
end

-- Node lá (bỏ đi không làm đứt cây) đang được cộng.
local function leaves(spec)
	local list = {}
	for _, node in pairs(spec.allocNodes) do
		if movable(node) and node.depends and #node.depends == 1 then
			list[#list + 1] = node
		end
	end
	return list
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

-- `steps` (tuỳ chọn): ghi lại từng lần đổi để hiện cho người dùng; dừng sau `maxSteps` lần.
local function optimize_tree(w, deadline, log, steps, maxSteps)
	local spec = build.spec
	local rounds, evals = 0, 0
	while os.clock() < deadline and not (steps and maxSteps and #steps >= maxSteps) do
		rounds = rounds + 1
		local calcFunc, base = build.calcsTab:GetMiscCalculator()
		local function eval(override)
			evals = evals + 1
			return objective(calcFunc(override, false, nil, false), w)
		end
		local b = objective(base, w)
		-- Mất bao nhiêu khi bỏ từng lá.
		local ls = leaves(spec)
		for _, n in ipairs(ls) do
			n.rg_loss = b - eval({ removeNodes = { [n] = true } })
		end
		table.sort(ls, function(x, y) return x.rg_loss < y.rg_loss end)
		-- Được bao nhiêu mỗi điểm khi thêm từng đường ngắn.
		local cands = {}
		for _, n in ipairs(frontier(spec, 3)) do
			if os.clock() >= deadline then break end
			local g = eval({ addNodes = set_of(n.path) }) - b
			if g > 0 then
				cands[#cands + 1] = { node = n, path = n.path, per = g / #n.path, gain = g }
			end
		end
		table.sort(cands, function(x, y) return x.per > y.per end)
		-- Đổi: bỏ các lá rẻ nhất, thêm đường tốt nhất có lợi thật (tính lại cả gói).
		local done = false
		for ci = 1, math.min(#cands, 8) do
			if os.clock() >= deadline then break end
			local c = cands[ci]
			local removed, rlist, inPath = {}, {}, set_of(c.path)
			for _, l in ipairs(ls) do
				if #rlist >= #c.path then break end
				if not inPath[l] then
					removed[l] = true
					rlist[#rlist + 1] = l
				end
			end
			if #rlist == #c.path and still_attached(c.path, removed) then
				local v = eval({ addNodes = set_of(c.path), removeNodes = removed })
				if v > b + (guard and 0.005 or 1e-4) then
					for _, l in ipairs(rlist) do spec:DeallocNode(l) end
					spec:AllocNode(c.node)
					rebuild()
					if steps then
						local add, rem = {}, {}
						for _, n in ipairs(c.path) do add[#add + 1] = n.dn end
						for _, n in ipairs(rlist) do rem[#rem + 1] = n.dn end
						steps[#steps + 1] = { kind = "passive", add = add, remove = rem, after = stats() }
					end
					log(string.format("vòng %d: +%s -%d lá (%.4f -> %.4f)", rounds, c.node.dn, #rlist, b, v))
					done = true
					break
				end
			end
		end
		if not done then break end
	end
	return rounds, evals
end

local function gem_family(id)
	return (id:gsub("Three$", ""):gsub("Two$", ""))
end

-- Thử thay từng support bằng support khác hợp với kỹ năng chính; giữ nếu tốt hơn.
local function optimize_supports(w, pool, deadline, log, group, steps)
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
			and calcLib.canGrantedEffectSupportActiveSkill(gem.grantedEffect, main) then
			fits[#fits + 1] = { id = id, gem = gem }
		end
	end
	local evals = 0
	for slot = 1, #group.gemList do
		if os.clock() >= deadline then break end
		local inst = group.gemList[slot]
		local isSupport = inst.gemData and inst.gemData.grantedEffect and inst.gemData.grantedEffect.support
		if not isSupport or inst.enabled == false then goto continue end
		local calcFunc, base = build.calcsTab:GetMiscCalculator()
		local orig = { gemData = inst.gemData, gemId = inst.gemId, skillId = inst.skillId, nameSpec = inst.nameSpec, level = inst.level }
		local used = {}
		for i, g in ipairs(group.gemList) do
			if i ~= slot and g.gemData then used[gem_family(g.gemData.gameId or "")] = true end
		end
		local best, bestV = nil, objective(base, w)
		for _, f in ipairs(fits) do
			if os.clock() >= deadline then break end
			if not used[gem_family(f.id)] and f.gem ~= orig.gemData then
				inst.gemData = f.gem
				inst.level = 1
				evals = evals + 1
				local v = objective(calcFunc(nil, false, nil, false), w)
				if v > bestV + (guard and 0.005 or 1e-4) then best, bestV = f, v end
			end
		end
		for k, v in pairs(orig) do inst[k] = v end
		if best then
			log("support " .. slot .. ": " .. tostring(orig.nameSpec) .. " -> " .. best.gem.name)
			inst.gemData = best.gem
			inst.gemId = best.gem.id
			inst.skillId = best.gem.grantedEffectId
			inst.nameSpec = best.gem.name
			build.skillsTab:ProcessSocketGroup(group)
			rebuild()
			if steps then
				steps[#steps + 1] = { kind = "support", from = orig.gemData and orig.gemData.name or tostring(orig.nameSpec), to = best.gem.name, after = stats() }
			end
		end
		::continue::
	end
	return evals
end

-- {…PobRequest, weight, seconds, support_pool[]} -> {nodes[], gems[], before, after, rounds, evals, log[]}
function runeglass_optimize(json)
	local req = dkjson.decode(json)
	req.gem_level = req.gem_level or math.min(20, math.max(1, math.floor(req.level / 5)))
	local w = math.min(1, math.max(0, tonumber(req.weight) or 0.5))
	local deadline = os.clock() + math.min(120, math.max(1, tonumber(req.seconds) or 20))
	local lines = {}
	local function log(s) lines[#lines + 1] = s end
	loadBuildFromXML(to_xml(req), "runeglass")
	local before = stats()
	-- Phần lớn thời gian cho cây passive, phần còn lại cho support.
	local total = deadline - os.clock()
	local rounds, evals = optimize_tree(w, os.clock() + total * 0.7, log)
	evals = evals + optimize_supports(w, req.support_pool, deadline, log)
	local nodes = {}
	for id, node in pairs(build.spec.allocNodes) do
		if node.type ~= "ClassStart" and node.type ~= "AscendClassStart" then nodes[#nodes + 1] = id end
	end
	table.sort(nodes)
	local gems = {}
	for _, g in ipairs(build.skillsTab.socketGroupList[1].gemList) do
		gems[#gems + 1] = g.gemData and g.gemData.gameId or g.gemId
	end
	return dkjson.encode({ nodes = nodes, gems = gems, before = before, after = stats(), rounds = rounds, evals = evals, log = lines })
end

-- ===== Gợi ý chỉnh build đã import (passive + support) =====

-- {xml, weight, seconds, support_pool[], max_steps} -> {before, after, steps[], xml}
-- Đổi lần lượt trên bản sao trong bộ nhớ; không ghi gì ra đĩa.
function runeglass_suggest_build(json)
	local req = dkjson.decode(json)
	local w = math.min(1, math.max(0, tonumber(req.weight) or 0.5))
	local deadline = os.clock() + math.min(120, math.max(1, tonumber(req.seconds) or 20))
	local maxSteps = math.max(1, tonumber(req.max_steps) or 8)
	loadBuildFromXML(req.xml, "runeglass")
	local before = stats()
	guard = {}
	for _, k in ipairs(GUARD_KEYS) do guard[k] = num(build.calcsTab.mainOutput[k]) end
	local steps, lines = {}, {}
	local function log(s) lines[#lines + 1] = s end
	local total = deadline - os.clock()
	local ok, err = pcall(function()
		optimize_tree(w, os.clock() + total * 0.7, log, steps, maxSteps)
		local group = build.mainSocketGroup and build.skillsTab.socketGroupList[build.mainSocketGroup]
		optimize_supports(w, req.support_pool, deadline, log, group, steps)
	end)
	guard = nil
	if not ok then error(err) end
	return dkjson.encode({
		before = before,
		after = stats(),
		steps = steps,
		xml = #steps > 0 and build:SaveDB("runeglass") or nil,
	})
end

-- ===== Chấm điểm build đã import =====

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

-- Chỉ số mở rộng để chấm điểm: phòng thủ theo loại sát thương, duy trì mana/máu, Spirit, thuộc tính.
-- (Toàn cục để runeglass_compare_item, định nghĩa phía trên, gọi được.)
function runeglass_extended(o)
	local s = stats(o)
	s.level = build.characterLevel
	s.max_hit = {
		physical = num(o.PhysicalMaximumHitTaken),
		fire = num(o.FireMaximumHitTaken),
		cold = num(o.ColdMaximumHitTaken),
		lightning = num(o.LightningMaximumHitTaken),
		chaos = num(o.ChaosMaximumHitTaken),
	}
	s.spirit = num(o.Spirit)
	s.spirit_unreserved = num(o.SpiritUnreserved)
	s.mana_regen = num(o.ManaRegenRecovery)
	s.mana_leech = num(o.ManaLeechRate)
	s.mana_cost_per_sec = num(o.ManaPerSecondCost)
	s.life_regen = num(o.LifeRegenRecovery)
	s.life_leech = num(o.LifeLeechRate)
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
	local report = runeglass_extended(base)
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

-- ===== Dòng mod cần tìm cho từng ô đồ (cách tính Trade của PoB2) =====

local SLOT_TYPES = {
	Helmet = "Helmet", ["Body Armour"] = "Body Armour", Gloves = "Gloves", Boots = "Boots",
	Amulet = "Amulet", ["Ring 1"] = "Ring", ["Ring 2"] = "Ring", Belt = "Belt",
}

local tradeGen, modText
local function trade_generator()
	if not tradeGen then
		LoadModule("Classes/TradeQueryGenerator")
		-- Chỉ dùng dữ liệu mod và phép tính; không mở giao diện, không gọi mạng (QueryMods.lua có sẵn trong PoB).
		tradeGen = new("TradeQueryGenerator"):TradeQueryGenerator({ itemsTab = build.itemsTab })
		modText = {}
		for _, group in pairs(tradeGen.modData) do
			for _, entry in pairs(group) do
				if entry.tradeMod then modText[entry.tradeMod.id] = entry.tradeMod.text end
			end
		end
	end
	tradeGen.itemsTab = build.itemsTab
	return tradeGen
end

-- Một ô: thử từng dòng mod lên món đồ trắng cùng base, đo DPS/EHP thay đổi (như nút Trade của PoB2).
local function slot_weights(gen, slot, statWeights, limit)
	local tradeHelpers = LoadModule("Classes/TradeHelpers")
	local existing = build.itemsTab.items[slot.selItemId]
	local baseName = existing and existing.baseName
	if not baseName then
		local typ = SLOT_TYPES[slot.slotName]
		baseName = typ and best_base(function(b) return b.type == typ end, build.characterLevel)
	end
	if not baseName then return nil end
	local probe = existing or { base = data.itemBases[baseName], type = data.itemBases[baseName] and data.itemBases[baseName].type }
	local queryStr, category = tradeHelpers.getTradeCategory(slot.slotName, probe)
	if not category then return nil end
	local testItem = new("Item"):Item("Rarity: RARE\nStat Tester\n" .. baseName)
	local calcFunc, baseOutput = build.calcsTab:GetMiscCalculator()
	local blank = calcFunc({ repSlotName = slot.slotName, repItem = testItem })
	local ratio = gen.WeightedRatioOutputs
	gen.modWeights = {}
	gen.alreadyWeightedMods = {}
	gen.calcContext = {
		itemCategoryQueryStr = queryStr, itemCategory = category, special = {}, testItem = testItem,
		baseOutput = baseOutput, baseStatValue = ratio(baseOutput, blank, statWeights) * 1000,
		calcFunc = calcFunc, options = { statWeights = statWeights }, slot = slot,
	}
	-- GenerateModWeights nhường lượt (coroutine.yield) mỗi 50 ms: chạy trong coroutine tới khi xong.
	local co = coroutine.create(function()
		gen:GenerateModWeights(gen.modData.Explicit)
		gen:GenerateModWeights(gen.modData.Implicit)
	end)
	repeat
		local ok, err = coroutine.resume(co)
		assert(ok, err)
	until coroutine.status(co) == "dead"
	-- Giá trị món đang mặc (cùng thang), để đặt ngưỡng tìm trade như PoB: một nửa giá trị hiện tại.
	local current = 0
	if existing then
		local out = calcFunc({ repSlotName = slot.slotName, repItem = existing })
		current = ratio(baseOutput, out, statWeights) * 1000 - gen.calcContext.baseStatValue
	end
	table.sort(gen.modWeights, function(a, b)
		if a.meanStatDiff == b.meanStatDiff then return math.abs(a.weight) > math.abs(b.weight) end
		return a.meanStatDiff > b.meanStatDiff
	end)
	local mods = {}
	for i, m in ipairs(gen.modWeights) do
		if i > limit then break end
		mods[i] = { id = m.tradeModId, text = modText[m.tradeModId] or m.tradeModId, weight = m.weight, gain = m.meanStatDiff }
	end
	return {
		slot = slot.slotName, item = existing and existing.name or nil, base = baseName,
		category = queryStr, current = current, mods = mods,
	}
end

-- {xml, dps, ehp, limit} -> {slots: [{slot, item, base, category, current, mods: [{id, text, weight, gain}]}]}
function runeglass_slot_weights(json)
	local req = dkjson.decode(json)
	if req.xml ~= loadedXml then
		loadBuildFromXML(req.xml, "runeglass")
		loadedXml = req.xml
	end
	local gen = trade_generator()
	local statWeights = {
		{ stat = "FullDPS", weightMult = tonumber(req.dps) or 1.0 },
		{ stat = "TotalEHP", weightMult = tonumber(req.ehp) or 0.5 },
	}
	local itemsTab = build.itemsTab
	local weaponSet = build.calcsTab.mainEnv and build.calcsTab.mainEnv.weaponSet or itemsTab.activeItemSet.weaponSet
	local out = {}
	for _, slot in ipairs(itemsTab.orderedSlots) do
		local name = slot.slotName
		if REPORT_SLOTS[name] and not slot.inactive and (not slot.weaponSet or slot.weaponSet == weaponSet) then
			local r = slot_weights(gen, slot, statWeights, tonumber(req.limit) or 12)
			if r then out[#out + 1] = r end
		end
	end
	return dkjson.encode({ slots = out })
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

-- {xml, nodes: [id cần tên]} -> {stats: {khoá: số}, skills: [{group, name, dps, speed, crit, crit_multi, hit}], nodes: [{id, name, stats}]}.
-- PoB chỉ tính một kỹ năng chính mỗi lần, nên lần lượt chọn từng nhóm làm kỹ năng chính rồi trả về như cũ.
function runeglass_character(json)
	local req = dkjson.decode(json)
	loadBuildFromXML(req.xml, "runeglass")
	loadedXml = nil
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
			build.mainSocketGroup = i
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
	build.mainSocketGroup = main
	local nodes = setmetatable({}, { __jsontype = "array" })
	for _, id in ipairs(req.nodes or {}) do
		local n = build.spec.nodes[id] or build.spec.tree.nodes[id]
		if n and n.dn then
			nodes[#nodes + 1] = { id = id, name = n.dn, stats = setmetatable(n.sd or {}, { __jsontype = "array" }) }
		end
	end
	return dkjson.encode({ stats = stats, skills = skills, nodes = nodes })
end
