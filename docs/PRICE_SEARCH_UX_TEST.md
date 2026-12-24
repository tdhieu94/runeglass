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

## Trang trade mở ra là đã lọc sẵn

- Đồ rare và magic mặc được: bảng giá chọn sẵn các dòng mod chính. Kháng và máu gộp vào dòng tổng; implicit
  và rune để tắt. Unique tìm theo tên, waystone tìm như cũ.
- Truy vấn đồ rare có thêm loại đồ (cung, nhẫn...). Trước đây chỉ gửi các dòng nên ra lẫn loại khác.
- Vũ khí và giáp dùng đúng bản "(Local)" của dòng mod. Dòng "Adds # to #" lọc theo trung bình hai số.
- **Món cần khớp ít nhất N trong M dòng**: mặc định khoảng 2/3 với đồ rare.
- Dòng không chọn vẫn được gửi ở trạng thái tắt, trên trang trade chỉ cần bấm bật.

5. Ctrl+D lên một món rare, bấm ngay **Trade ↗** (không cần bấm Tìm giá trước): trang trade mở ra đúng loại
   đồ, các dòng đã chọn và giá trị tối thiểu đã điền.
6. Trên trang trade, các dòng bạn bỏ chọn trong app có mặt nhưng đang tắt.
7. Đổi số dòng cần khớp rồi bấm **Trade ↗**: trang trade mở theo số mới.
8. Tab Tạo build hoặc Build, mục "Trang bị cần tìm": bấm **Mở trên trade** ở món chưa tra giá, trang trade mở
   ra có đúng từng dòng của thẻ (kháng không gộp thành tổng). App thử khớp đủ mọi dòng trước, không có món
   nào mới nới bớt một rồi hai dòng, và ghi trên thẻ đã khớp mấy dòng.
