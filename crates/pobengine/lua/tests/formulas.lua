-- Kiểm các công thức thuần số và luật không cần đo trong runeglass_pob.lua mà không cần Path of Building. Chạy từ gốc repo, trong CI ở knowledge.yml:
--   lua5.1 crates/pobengine/lua/tests/formulas.lua
-- Hàm được cắt nguyên văn từ file thật rồi chạy, nên sửa công thức sai thì kiểm tra này đỏ.
local file = assert(io.open("crates/pobengine/lua/runeglass_pob.lua"))
local source = file:read("*a"):gsub("\r\n", "\n")
file:close()

AMBUSH = {}
ASSUME = { FLAME_SECONDS = tonumber((assert(source:match("\n\tFLAME_SECONDS = (%d+),"), "không thấy FLAME_SECONDS"))) }
ASSUME.BOSS_RESIST = tonumber((assert(source:match("\n\tBOSS_RESIST = (%d+),"), "không thấy BOSS_RESIST")))
ASSUME.RESISTS = assert(loadstring("return " .. assert(source:match("\n\tRESISTS = (%b{}),"), "không thấy RESISTS")))()
for _, name in ipairs({ "AMBUSH.refill", "AMBUSH.eclipse_seconds", "AMBUSH.added_condition", "AMBUSH.echoes", "AMBUSH.better", "ASSUME.flames_held", "ASSUME.enemy_resist", "ASSUME.typed" }) do
	local code = source:match("\n(function " .. name:gsub("%.", "%%.") .. "%(.-\nend)\n")
	assert(loadstring(assert(code, "không thấy hàm " .. name), name))()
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

if failed > 0 then os.exit(1) end
print("Công thức Lua: đạt")
