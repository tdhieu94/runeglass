# Kiểm tra: tạo build tự động (PoE2)

Cần: bản cài từ artifact `runeglass-nsis` của PR, PoE2 1.0.

| # | Bước | Kết quả mong đợi |
|---|------|------------------|
| 1 | Mở tab **Tạo build** | Có ô Class, Ascendancy, Level mục tiêu (mặc định 90), Phòng thủ, danh sách kỹ năng |
| 2 | Đổi Class | Danh sách ascendancy và kỹ năng đổi theo class (Sorceress: spell int như Spark; Warrior: kỹ năng str như Boneshatter) |
| 3 | Gõ vào ô tìm kỹ năng | Danh sách lọc theo tên |
| 4 | Sorceress · Stormweaver · Spark · 90 → Dựng build (chưa cài PoB) | Hiện số điểm passive, phòng thủ Energy Shield, support gợi ý, 8 node ascendancy, notable theo level (đa số về spell/lightning/energy shield) |
| 5 | Đổi Phòng thủ sang Armour + Energy Shield rồi tạo lại | Notable về armour xuất hiện thêm |
| 6 | Bấm Gửi vào Build Planner | Báo đã ghi `...\BuildPlanner\Runeglass - Stormweaver Spark.build` |
| 7 | Trong game: mở cây passive → Build Planner → chọn build | Node hiện thành một đường liền từ điểm xuất phát, đúng ascendancy, có Spark + support |
| 8 | Nhân vật level thấp (ví dụ 20) mở Build Planner | Chỉ hiện node đến khoảng level hiện tại (node sau hiện dần khi lên level) |
| 9 | Thử thêm 2 class khác (ví dụ Warrior/Titan, Ranger/Deadeye) | Build hợp lý, không lỗi |
| 10 | Nhận xét chất lượng build | Ghi lại build nào có node vô lý để chỉnh bảng trọng số |
