# Kiểm tra đợt 2: tài nguyên

Thay đổi:

- Hub (Ctrl+Alt+H) và khung leveling (Ctrl+Alt+G) không còn được tạo sẵn khi mở app. Chúng được
  tạo ở lần mở đầu tiên và đóng hẳn sau 10 phút bị ẩn, để trả lại RAM. Mở lại thì tạo mới.
  Overlay Ctrl+D và dock vẫn tạo sẵn để mở nhanh.
- Thẻ RAM/CPU trong Cài đặt có thêm dòng: số cửa sổ đang mở và RAM của PoB.
- Lệnh mới `game_status` cho hub biết đang chơi PoE1 hay PoE2 khi vừa được tạo.

Worker PoB đã chỉ được giữ chạy khi bật "Giữ PoB chạy" **và** cửa sổ game đang ở trước;
ngoài ra nó tắt sau 5 phút không dùng. Đợt này giữ nguyên phần đó.

## Các bước

1. Mở app, vào **Cài đặt**, xem thẻ RAM/CPU: dòng thứ hai ghi **3 cửa sổ đang mở** (chính,
   overlay, dock) và **PoB: không chạy**. Ghi lại RAM.
2. Vào game, bấm **Ctrl+Alt+H**: hub hiện ra (lần đầu có thể chậm hơn chừng nửa giây), đúng game
   đang chơi (PoE1 hoặc PoE2), các tab có nội dung. Số cửa sổ tăng lên 1.
3. Bấm **Ctrl+Alt+G**: khung leveling hiện act, khu vực và level như trước; chuột vẫn đi xuyên
   qua khung.
4. Ẩn cả hai. Sau khoảng 10 đến 11 phút, thẻ RAM/CPU trở lại số cửa sổ như bước 1 và RAM giảm.
5. Bấm lại Ctrl+Alt+H và Ctrl+Alt+G: cả hai mở lại bình thường.
6. Bấm icon dock để mở hub và khung leveling: giống bước 2 và 3.
7. Khi đã import build, bấm **Ctrl+D** lên một món đồ để chạy **Hợp build?**: thẻ RAM/CPU ghi
   **PoB: … MB**. Rời game hơn 5 phút: PoB về **không chạy**.
8. Gửi em số RAM ở bước 1, sau 30 phút chơi và sau bước 7 để so với bản trước.
