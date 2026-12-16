# Kiểm tra: build theo giai đoạn + kỹ năng thiếu

Cần: bản cài từ artifact `runeglass-nsis` của PR, đã cài Path of Building trên máy.

| # | Bước | Kết quả mong đợi |
|---|------|------------------|
| 1 | Tab Tạo build, Giai đoạn = Tự chọn level, Class bất kỳ, gõ "Chayula" | Thấy Herald of Chayula (đánh dấu · vì không thuộc tính chính của class) |
| 2 | Danh sách kỹ năng | Kỹ năng hợp class đứng đầu, mỗi dòng có "từ lv …"; dòng ghi số kỹ năng hợp class / khác |
| 3 | Đổi Giai đoạn = Cốt truyện | Level tự đặt 55, mục tiêu tối ưu = Ưu tiên sát thương; danh sách chỉ còn kỹ năng mở từ lv 26 trở xuống (Spark, Frostbolt…), không còn Herald of Chayula |
| 4 | Sorceress · Stormweaver · Cốt truyện → **Gợi ý build tốt nhất (PoB)** | Hiện "Đang tính x/y kỹ năng…", khoảng 30–60 giây; ra 5 build kèm DPS/EHP (thử trên máy mình: Frostbolt, Bone Cage, Ember Fusillade, Essence Drain, Arc…) |
| 5 | Bấm **Dùng** ở một gợi ý | Kỹ năng được chọn và build được tạo; support chỉ gồm bậc nhặt được trong cốt truyện |
| 6 | Bấm Tối ưu bằng PoB rồi Gửi vào Build Planner | Như `BUILD_OPTIMIZE_TEST.md` |
| 7 | Đổi Giai đoạn = Bắt đầu chạy map, rồi Cuối game | Level 75 / 92; danh sách kỹ năng dài hơn; gợi ý khác giai đoạn cốt truyện |
| 8 | Warrior · Titan · Cuối game → Gợi ý | Ra 5 build kỹ năng str (Boneshatter…), không lỗi |
| 9 | Nhận xét | Ghi lại gợi ý nào vô lý khi chơi thật để mình chỉnh |
