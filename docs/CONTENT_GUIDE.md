# Trang Kiếm tiền (content endgame PoE2)

Tab **Map → Kiếm tiền** ở cửa sổ chính và tab **Kiếm tiền** của overlay trung tâm (`Ctrl+Alt+H`): từng content vào thế nào, chơi thế nào, vốn bao nhiêu, bán được gì, chuẩn bị ra sao (Atlas skill, Atlas Master, Tablet, Waystone, nhân vật), và giá cả bộ chìa khoá của từng boss.

## Dữ liệu nằm ở đâu

- **Nội dung:** `crates/trade/data/poe2_content.json`, viết tay, hai ngôn ngữ. App tải file này từ `main` lúc mở, nên gộp PR là người dùng có bản mới, không cần bản phát hành.
- **Giá:** không ghi trong file. `crates/trade/src/content.rs` ghép giá Currency Exchange của GGG (mỗi giờ một bản), rồi tới poe.ninja qua backend nếu đã cấu hình. Trang tự tải lại 10 phút một lần khi đang mở.
- **`seen`:** giá ghi lại ngày `checked`, chỉ cho món không bán trên Currency Exchange (unique, Tablet). App ghi rõ ngày của giá đó.
- "Ít người đổi" nghĩa là cả giờ đó món này đổi chưa tới 1 divine.

## Phần chuẩn bị

- `setup` của từng content: mỗi dòng có loại (`atlas`, `master`, `tablet`, `waystone`, `hero`) và `basis`, tức là dựa vào đâu. App luôn hiện `basis`:
  - `game`: dữ liệu game (tên và tác dụng node, Master, Tablet trên poe2db).
  - `guide`: lời khuyên của trang hướng dẫn, bắt buộc có link trong `sources`.
  - `guess`: AI suy ra từ mô tả trong game, chưa có hướng dẫn xác nhận.
  - `none`: không cần, hoặc chưa tìm được nguồn; câu chữ nói rõ là trường hợp nào.
- `atlas`: phần chung cho mọi content, gồm cách lấy điểm, 12 điểm nên lấy trước, ba Master, Tablet, Waystone. `atlas.nodes` là bảng node; `setup` và `path` chỉ gọi tên node.
- Sơ đồ nối node lấy từ bản 1.0.0. Tên và tác dụng xem ở 1.0.1.
- Giá unique Tablet không ghi vào file. App chỉ hiện giá khi nguồn giá đang có.

## Khi có bản vá

Tài liệu "PoE2: các content và cách kiếm tiền" của chủ dự án và file JSON phải nói cùng một điều. Sửa tài liệu thì sửa JSON trong cùng đợt:

1. Sửa nội dung cả `vi` lẫn `en`. Tên món viết đúng như trong `poe2_exchange.json` (dấu `'` thẳng).
2. Cập nhật `version` (bản vá mới nhất đã xem), `checked` (ngày xem) và mọi giá `seen` (poe.ninja; Tablet lấy bản Magic, unique nhiều loại lấy loại rẻ nhất). Sửa `checked` của file này trong `tools/knowledge/sources.json` nếu bản game đổi. App chỉ dùng bản tải về khi `checked` không cũ hơn bản đóng gói.
3. `hourlyFrom` và các dòng `hourly`: chỉ sửa khi trang nguồn có bảng mới.
4. Không đổi kiểu của trường có sẵn: app đã cài không đọc được thì sẽ quay về bản đóng gói.
5. Dò lại phần chuẩn bị: tên node trên poe2db `Atlas_passive_skill`, tên lựa chọn trên `Masters_of_the_Atlas`, dòng Tablet viết đúng chữ trong `codex/tablet_mods.json`, unique Tablet trong `codex/other_mods.json`. Có hướng dẫn mới xác nhận một dòng `guess` thì đổi thành `guide` và thêm link.
6. Chạy `cargo test -p runeglass-trade content`: bắt tên món sai, id lộ trình sai, thứ tự độ khó sai, node không có trong bảng, dòng `guide` thiếu link.

Bản vá đổi tên một món thì PR của workflow Data pack có mục "Phải sửa trang Kiếm tiền".

## Thử trên Windows

1. Mở **Map → Kiếm tiền**: có danh sách content, dòng cuối ghi league và giờ của giá.
2. Bấm **Abyss**: có cách chơi, vốn mỗi lượt, giá từng món, có ảnh món đồ.
3. Bấm **Chuẩn bị** ở trang Abyss: có Atlas skill, Master, Tablet, mỗi dòng ghi dựa vào đâu. So tên và lựa chọn của vài node với cây Atlas trong game, và thử xem đường đi có nối liền không.
4. Bấm **Boss và chìa khoá**: so một giá với Currency Exchange trong game.
5. Trong game bấm `Ctrl+Alt+H`, chọn biểu tượng đồng tiền, chọn một content, rồi bấm **Danh sách** để quay lại.
6. Đổi league trong Cài đặt: giá đổi theo.
7. Tắt mạng rồi mở lại app: vẫn đọc được cách chơi.
