# Kiểm tra cây passive, đồng hồ act, phím tắt, tỷ giá GGG và regex

Cần bật đọc `Client.txt` trong Cài đặt và đã nhập một guide (`.build`) cho mục 1 đến 7.

**Cây passive trên game**

1. Trong PoE2 nhấn `Ctrl+Alt+T`: cửa sổ cây passive hiện bên trái, game vẫn nhận phím. Nhấn lại thì ẩn. Mở từ icon Runeglass cũng được.
2. Điểm có vòng xanh là điểm cộng được ngay, đúng với cây trong game.
3. Cộng điểm đó trong game: vài giây sau cửa sổ chuyển sang điểm kế tiếp, số điểm ở góc phải tăng 1.
4. Hoàn một điểm: điểm đó trở lại danh sách cần cộng.
5. Cộng một điểm ngoài guide: cửa sổ báo "Nên hoàn 1 điểm guide không dùng".
6. Kéo bản đồ, phóng to thu nhỏ, bấm "Điểm kế tiếp" để quay lại. Kéo thanh tiêu đề để đổi chỗ cửa sổ.

**Khung leveling (`Ctrl+Alt+G`)**

7. Khung hiện dòng "Cộng tiếp: ..." trùng với cửa sổ cây passive.
8. Đồng hồ act chạy tiếp khi chơi, sang act mới thì về 0, tổng thời gian vẫn cộng dồn.
9. Vào khu vực lệch nhiều level: có dòng "Chỉ nhận khoảng ...% XP". Đây là số ước tính, nếu thấy lệch hẳn so với thực tế thì ghi lại level nhân vật và level khu vực.

**Phím tắt**

10. Đứng trong town hoặc hideout, nhấn `F5`: nhân vật về hideout. Clipboard vẫn giữ nội dung cũ.
11. Đang gõ dở trong ô chat rồi nhấn `F5`: ghi lại chuyện gì xảy ra (chữ đang gõ có bị gửi không).
12. Trỏ vào một món unique, nhấn `Alt+W`: trình duyệt mở đúng trang wiki của món đó.
13. Cài đặt: xoá trống ô phím hideout rồi lưu, `F5` không còn tác dụng. Đặt hai phím trùng nhau thì app báo lỗi, không lưu.

**Tỷ giá**

14. Thẻ Tỷ giá và tab Tỷ giá của overlay trung tâm có số ngay cả khi để trống địa chỉ backend, ghi nguồn "Currency Exchange của GGG" và giờ cập nhật.
15. So Divine và Chaos với Currency Exchange trong game: lệch ít, vì số của app là của giờ trước.
16. `Ctrl+D` vào một currency: dòng giá ghi "Currency Exchange".

**Regex**

17. Tab Map, mục Regex: chọn Tablet, tick 2 mod, copy, dán vào ô Search trong stash. Chỉ các tablet có một trong hai mod sáng lên.
18. Bật "Phải có đủ mọi mod đã chọn": chỉ tablet có cả hai sáng.
19. Làm lại với Relic, và với Vendor PoE2 ở một NPC bán đồ.
