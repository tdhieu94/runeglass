# Trang Kiếm tiền (content endgame PoE2)

Tab **Map → Kiếm tiền** ở cửa sổ chính và tab **Kiếm tiền** của overlay trung tâm (`Ctrl+Alt+H`): từng content vào thế nào, chơi thế nào, vốn bao nhiêu, bán được gì, và giá cả bộ chìa khoá của từng boss.

## Dữ liệu nằm ở đâu

- **Nội dung:** `crates/trade/data/poe2_content.json`, viết tay, hai ngôn ngữ. App tải file này từ `main` lúc mở, nên gộp PR là người dùng có bản mới, không cần bản phát hành.
- **Giá:** không ghi trong file. `crates/trade/src/content.rs` ghép giá Currency Exchange của GGG (mỗi giờ một bản), rồi tới poe.ninja qua backend nếu đã cấu hình. Trang tự tải lại 10 phút một lần khi đang mở.
- **`seen`:** giá ghi lại ngày `checked`, chỉ cho món không bán trên Currency Exchange (unique, Tablet). App ghi rõ ngày của giá đó.
- "Ít người đổi" nghĩa là cả giờ đó món này đổi chưa tới 1 divine.

## Khi có bản vá

Tài liệu "PoE2: các content và cách kiếm tiền" của chủ dự án và file JSON phải nói cùng một điều. Sửa tài liệu thì sửa JSON trong cùng đợt:

1. Sửa nội dung cả `vi` lẫn `en`. Tên món viết đúng như trong `poe2_exchange.json` (dấu `'` thẳng).
2. Cập nhật `version` (bản vá mới nhất đã xem), `checked` (ngày xem) và mọi giá `seen`. App chỉ dùng bản tải về khi `checked` không cũ hơn bản đóng gói.
3. `hourlyFrom` và các dòng `hourly`: chỉ sửa khi trang nguồn có bảng mới.
4. Không đổi kiểu của trường có sẵn: app đã cài không đọc được thì sẽ quay về bản đóng gói.
5. Chạy `cargo test -p runeglass-trade content`: bắt tên món sai, id lộ trình sai, thứ tự độ khó sai.

Bản vá đổi tên một món thì PR của workflow Data pack có mục "Phải sửa trang Kiếm tiền".

## Thử trên Windows

1. Mở **Map → Kiếm tiền**: có danh sách content, dòng cuối ghi league và giờ của giá.
2. Bấm **Abyss**: có cách chơi, vốn mỗi lượt, giá từng món, có ảnh món đồ.
3. Bấm **Boss và chìa khoá**: so một giá với Currency Exchange trong game.
4. Trong game bấm `Ctrl+Alt+H`, chọn biểu tượng đồng tiền, chọn một content, rồi bấm **Danh sách** để quay lại.
5. Đổi league trong Cài đặt: giá đổi theo.
6. Tắt mạng rồi mở lại app: vẫn đọc được cách chơi.
