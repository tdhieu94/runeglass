# Kiểm tra "Hợp build?" khi Ctrl+D

Chuẩn bị: đã cài engine PoB, đã import mã PoB của một build PoE2 có trang bị (tab Build). Nên bấm **Tính dòng cần tìm** ở tab Build một lần trước (để có nhãn Cần / Có ích / Thừa ngay); nếu chưa, lần Ctrl+D đầu tiên app tự tính với mục tiêu "Cân bằng" (chậm hơn vài giây).

1. Trong game PoE2, rê chuột lên một món đồ hiếm cùng loại với món đang mặc (ví dụ mũ), bấm **Ctrl+D**. Overlay hiện như cũ, thêm khung **Hợp build?**: lần đầu mất vài giây ("PoB đang tính…"), các lần sau dưới 1 giây.
2. Khung ghi kết luận **Nâng cấp** (xanh) / **Ngang** / **Không hợp** (đỏ), ô đồ (Mũ), số điểm, "thay <món đang mặc>" và các thay đổi DPS, EHP, máu, kháng.
3. So với PoB trên máy: mở build trong PoB, dán món đó vào tab Items, xem tooltip so sánh. Hướng DPS/EHP phải khớp (cùng tăng hoặc cùng giảm).
4. Mỗi dòng mod của món có nhãn **Cần** (xanh), **Có ích** (vàng) hoặc **Thừa** (xám). Bên dưới là "Thiếu dòng cần:" (tối đa 3 dòng quan trọng món này không có).
5. Món làm tụt kháng dưới 75%, thiếu Str/Dex/Int, hoặc dùng quá Spirit: hiện dòng cảnh báo ⚠ và kết luận không phải **Nâng cấp**.
6. Nhẫn: hiện kết quả cho cả Nhẫn 1 và Nhẫn 2, ô lợi hơn đứng đầu. Thử một chiếc nhẫn khi đang để trống ô nhẫn: phải là **Nâng cấp**.
7. Bấm **Đã mặc vào <ô>**: hiện "Đã cập nhật build đã lưu.", khung tự tính lại và giờ ghi **Ngang** (vì món đó đã là món đang mặc). Tab Build (cửa sổ chính) đổi món ở ô đó, thẻ chấm điểm tính lại sẽ dùng món mới.
8. Cài đặt: bỏ tích "Ctrl+D trên đồ PoE2 thì tự xem…": Ctrl+D không tự tính nữa, chỉ có nút **Kiểm tra hợp build (PoB)**; bấm nút thì ra kết quả như trên.
9. Cài đặt: "Giữ PoB chạy khi đang chơi" bật: chơi quá 5 phút không Ctrl+D, rồi Ctrl+D lại vẫn nhanh (Task Manager vẫn thấy tiến trình Runeglass thứ hai). Tắt game hoặc tắt tuỳ chọn: sau 5 phút tiến trình đó tự thoát.
10. Ctrl+D trên map, currency, gem hoặc đồ PoE1: không có khung **Hợp build?**. Chưa import build: khung ghi hướng dẫn import ở tab Build.
