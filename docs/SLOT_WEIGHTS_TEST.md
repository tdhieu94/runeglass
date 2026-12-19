# Kiểm tra dòng cần tìm cho từng ô đồ

Chuẩn bị: đã cài engine PoB, đã import mã PoB của một build PoE2 có trang bị, league PoE2 đã chọn trong Cài đặt.

1. Tab **Build**, thẻ **Dòng cần tìm cho từng ô đồ**: bấm **Tính dòng cần tìm**. Sau khoảng 5 đến 20 giây hiện một khung cho mỗi ô (vũ khí, mũ, áo, găng, giày, dây chuyền, nhẫn 1, nhẫn 2, thắt lưng).
2. Mỗi khung có tối đa 8 dòng, nhãn **Cần** (xanh) ở các dòng giá trị cao nhất, **Có ích** ở các dòng còn lại, thanh vàng dài theo giá trị.
3. So với PoB trên máy: tab Trade, bấm nút tìm cho cùng ô (Full DPS 1, EHP 0,5): các dòng đứng đầu gần giống nhau.
4. Đóng app, mở lại, bấm **Tính dòng cần tìm**: hiện ngay (đọc từ bản đã lưu). **Tính lại** thì tính lại từ đầu.
5. Đổi **Mục tiêu** sang "Ưu tiên phòng thủ": dòng máu, kháng, khiên lên đầu. "Ưu tiên sát thương": dòng sát thương lên đầu.
6. Bấm **Tìm trên trade** ở khung Mũ: trình duyệt mở trang trade PoE2 của league đang chọn, nhóm "Weighted Sum" đã điền các dòng, lọc loại đồ là mũ, không unique, level yêu cầu không quá level nhân vật. Kết quả xếp theo tổng trọng số.
7. Bấm **Chép**: dán ra Notepad thấy tên ô và các dòng kèm nhãn.
8. Đang theo một build guide (.build) có ghi chỉ số ưu tiên cho ô đó: dưới danh sách có dòng "Guide ghi: …".
9. Import build khác: kết quả cũ biến mất, phải bấm tính lại.
10. Ô trống (ví dụ chưa đeo nhẫn): khung ghi "trống · <base>" và vẫn có dòng cần tìm.
