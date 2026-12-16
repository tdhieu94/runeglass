# Kiểm tra: tính chỉ số build bằng Path of Building (PoE2)

Cần: bản cài từ artifact `runeglass-nsis` của PR, có mạng tới github.com.

| # | Bước | Kết quả mong đợi |
|---|------|------------------|
| 1 | Mở tab **Build** hoặc **Tạo build** | Có thẻ "Path of Building trên máy", báo Chưa cài; nút Tính chỉ số bị khoá kèm dòng nhắc cài |
| 2 | Bấm **Tải và cài (~38 MB)** | Hiện "Đang tải x/1279 file…", xong báo "Đã cài PoB 0.26.0 (36 MB)" (số có thể khác) |
| 3 | Tab Tạo build: Sorceress · Stormweaver · Spark · 90 → Tạo build → **Tính chỉ số (PoB)** | Lần đầu vài giây; hiện DPS khoảng 1.700, ES khoảng 300, kháng -47% (đồ trắng chưa có mod) |
| 4 | Bấm Tính chỉ số lần nữa | Nhanh hơn (dưới 1–2 giây) vì PoB đã chạy sẵn |
| 5 | Thử Warrior · Titan · Boneshatter và Ranger · Deadeye · Lightning Arrow | Có DPS > 0; Titan giáp cao, Deadeye né cao |
| 6 | Tab Build: import một build PoE2 (link pobb.in) → **Tính chỉ số (PoB)** | DPS/EHP/kháng gần với số PoB trên máy bạn hiển thị cho cùng build (chênh nhỏ do cấu hình) |
| 7 | Task Manager | Thấy thêm một tiến trình Runeglass khi đang tính; khoảng 5 phút không bấm thì tự biến mất |
| 8 | Bấm **Cập nhật** khi đã cài | Xong nhanh (chỉ tải file đổi), vẫn tính được |
| 9 | Bấm **Gỡ** | Báo Chưa cài; thư mục `%APPDATA%\…\pob-engine` không còn |
| 10 | Mở game trong lúc tính | Game không bị ảnh hưởng; app không gửi phím hay đọc gì từ game |
