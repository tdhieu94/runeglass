# Kiểm tra đợt 4: tìm giá Ctrl+D

Thay đổi:

- Sau khi đã tìm, nếu anh bật/tắt dòng lọc hoặc sửa số, nút **Tìm giá** đổi thành **Tìm lại** (có viền
  vàng) để biết kết quả đang hiện là của bộ lọc cũ.
- Khi trade API bắt chờ theo giới hạn tốc độ, nút hiện **Chờ trade Ns…** đếm ngược thay vì chỉ
  "Đang tìm". App chỉ đọc trạng thái chờ của chính nó, không gửi thêm request nào.

## Các bước

1. Ctrl+D lên một món đồ hiếm, bấm **Tìm giá**: ra bảng kết quả, nút trở lại **Tìm giá**.
2. Bỏ chọn một dòng lọc: nút đổi thành **Tìm lại** có viền vàng. Chọn lại đúng như cũ: nút trở về
   **Tìm giá**.
3. Bấm **Tìm lại**: kết quả mới, nút về **Tìm giá**.
4. Bấm tìm liên tục 6 đến 8 lần thật nhanh (đổi một dòng lọc giữa các lần): tới lúc bị giới hạn, nút hiện
   **Chờ trade …s** và đếm ngược, hết giờ thì ra kết quả.
