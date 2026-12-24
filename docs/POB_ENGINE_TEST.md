# Kiểm tra: tính chỉ số build bằng Path of Building (PoE2)

Cần: bản cài từ artifact `runeglass-nsis` của PR, có mạng tới github.com.

| # | Bước | Kết quả mong đợi |
|---|------|------------------|
| 1 | Mở tab **Build** hoặc **Tạo build** | Có thẻ "Path of Building trên máy", báo Chưa cài |
| 2 | Bấm **Tải và cài (~38 MB)** | Hiện "Đang tải x/1279 file…", xong báo "Đã cài PoB 0.26.0 (36 MB)" (số có thể khác) |
| 3 | Tab Tạo build: mở một build có sẵn | Lần đầu vài giây; DPS, EHP, máu và kháng tự hiện, DPS khớp số trên thẻ build |
| 4 | Mở build khác | Nhanh hơn vì PoB đã chạy sẵn |
| 5 | Thử Warrior · Titan · Boneshatter và Ranger · Deadeye · Lightning Arrow | Có DPS > 0; Titan giáp cao, Deadeye né cao |
| 6 | Tab Build: import một build PoE2 (link pobb.in) | DPS/EHP/kháng ở trang nhân vật gần với số PoB trên máy bạn cho cùng build |
| 7 | Task Manager | Thấy thêm một tiến trình Runeglass khi đang tính; khoảng 5 phút không bấm thì tự biến mất |
| 8 | Bấm **Cập nhật** khi đã cài | Xong nhanh (chỉ tải file đổi), vẫn tính được |
| 9 | Bấm **Gỡ** | Báo Chưa cài; thư mục `%APPDATA%\…\pob-engine` không còn |
| 10 | Mở game trong lúc tính | Game không bị ảnh hưởng; app không gửi phím hay đọc gì từ game |
