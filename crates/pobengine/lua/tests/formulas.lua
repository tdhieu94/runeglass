-- Kiểm các công thức thuần số trong runeglass_pob.lua mà không cần Path of Building. Chạy từ gốc repo, trong CI ở knowledge.yml:
--   lua5.1 crates/pobengine/lua/tests/formulas.lua
-- Hàm được cắt nguyên văn từ file thật rồi chạy, nên sửa công thức sai thì kiểm tra này đỏ.
local file = assert(io.open("crates/pobengine/lua/runeglass_pob.lua"))
local source = file:read("*a"):gsub("\r\n", "\n")
file:close()

AMBUSH = {}
ASSUME = { FLAME_SECONDS = tonumber((assert(source:match("\n\tFLAME_SECONDS = (%d+),"), "không thấy FLAME_SECONDS"))) }
for _, name in ipairs({ "AMBUSH.refill", "AMBUSH.eclipse_seconds", "ASSUME.flames_held" }) do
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

-- Purple Flame: mỗi ngọn còn tác dụng 8 giây.
same("Lửa, không có gì thêm", ASSUME.flames_held(1600, 0, 0), 5)
same("Lửa, 35% từ support và 20% từ cây", ASSUME.flames_held(1600, 55, 0), 7.75)
same("Lửa, 20% nhặt một tính hai", ASSUME.flames_held(1600, 0, 20), 6)
same("Lửa, tối đa 10 ngọn", ASSUME.flames_held(800, 50, 20), 10)

if failed > 0 then os.exit(1) end
print("Công thức Lua: đạt")
