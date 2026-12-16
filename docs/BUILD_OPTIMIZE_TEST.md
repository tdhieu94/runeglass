# Kiểm tra: tối ưu build tự tạo bằng Path of Building (PoE2)

Cần: bản cài từ artifact `runeglass-nsis` của PR, đã cài Path of Building trên máy (xem `POB_ENGINE_TEST.md`).

| # | Bước | Kết quả mong đợi |
|---|------|------------------|
| 1 | Tab **Tạo build**: Sorceress · Stormweaver · Spark · 90 → Tạo build | Có thêm ô Mục tiêu (Cân bằng / Ưu tiên sát thương / Ưu tiên phòng thủ) và nút Tối ưu bằng PoB |
| 2 | Mục tiêu Cân bằng → bấm **Tối ưu bằng PoB** | Khoảng 20–30 giây; báo DPS và EHP trước → sau (thử trên máy mình: DPS 1731 → ~3900, EHP 1248 → ~1900) |
| 3 | Mở "Các thay đổi" | Danh sách node được thêm / support được thay |
| 4 | Xem danh sách notable và support | Đã đổi theo bản tối ưu; support không có gem minion với kỹ năng không phải minion |
| 5 | Bấm Tối ưu lần nữa | Chỉ tăng thêm ít hoặc không đổi (đã gần tối ưu) |
| 6 | Tạo lại build, chọn Ưu tiên sát thương rồi Tối ưu | DPS tăng nhiều hơn, EHP tăng ít hơn so với Cân bằng |
| 7 | Chọn Ưu tiên phòng thủ | EHP tăng nhiều hơn |
| 8 | Bấm Gửi vào Build Planner, mở trong game | Cây vẫn là một đường liền từ điểm xuất phát; node mới hiện ở level cao hơn; support là bản đã tối ưu |
| 9 | Thử Warrior · Titan · Boneshatter, Ranger · Deadeye · Lightning Arrow | Tối ưu chạy xong, DPS tăng |
| 10 | Nhận xét | Ghi lại support/node nào vô lý khi chơi thật (ví dụ thiếu mana) để mình thêm ràng buộc |
