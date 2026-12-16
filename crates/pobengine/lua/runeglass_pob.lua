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

local function stats()
	local o = build.calcsTab.mainOutput or {}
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
