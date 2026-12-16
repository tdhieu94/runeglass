# Kiểm tra: gửi build vào Build Planner (PoE2)

Cần: bản cài từ artifact `runeglass-nsis` của PR, PoE2 1.0, một mã PoB của build PoE2
(tự xuất từ Path of Building PoE2, hoặc link pobb.in / poe.ninja/pob).

| # | Bước | Kết quả mong đợi |
|---|------|------------------|
| 1 | Thẻ Build: dán mã PoB PoE2, bấm Import | Hiện build như trước, thêm thẻ "Đi theo build trong game (Build Planner)" |
| 2 | Xem ô Tên build | Điền sẵn "<Ascendancy> <kỹ năng chính>", sửa được |
| 3 | Build có nhiều cây passive (leveling/endgame) | Có ô chọn cây, mặc định là cây đang dùng trong PoB, thêm lựa chọn "Tất cả cây" |
| 4 | Bấm Gửi vào Build Planner | Báo đã ghi file vào `...\Documents\My Games\Path of Exile 2\BuildPlanner`, tên `Runeglass - <tên>.build` |
| 5 | Chọn "Tất cả cây" rồi gửi | Mỗi cây một file `Runeglass - <tên> - <tên cây>.build` |
| 6 | Vào game, mở cây passive (P), mở Build Planner, chọn build Runeglass | Game đánh dấu đúng các node của build, đúng ascendancy |
| 7 | Xem phần skill trong Build Planner | Đúng kỹ năng và support như trong PoB, có "Level N" |
| 8 | Xem phần trang bị | Các ô có tên item/base như trong PoB |
| 9 | Import một mã PoB của PoE1 | Thẻ Build Planner báo chỉ có trong PoE2, không có nút gửi |
| 10 | Nếu app báo "không tra được N node/gem" | Chụp màn hình gửi lại (thường do build từ bản cây cũ) |
