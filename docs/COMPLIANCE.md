# Tuân thủ quy định của Grinding Gear Games

Runeglass được thiết kế theo mục "API Policies and Third-Party Requirements" trong
[tài liệu developer của GGG](https://www.pathofexile.com/developer/docs). Trang này liệt kê
chính xác Runeglass đọc gì và gửi gì vào game, để người chơi tự kiểm chứng.

## Runeglass làm gì

| Hành vi | Khi nào | Quy định liên quan |
| --- | --- | --- |
| Đọc tiêu đề cửa sổ đang ở foreground | Mỗi 300 ms, để biết game có đang mở không và chỉ bật phím tắt khi đó | Không tương tác với game hay tiến trình game |
| Gửi **một** tổ hợp `Ctrl+C` (hoặc `Ctrl+Alt+C`) vào game | Chỉ khi người chơi nhấn `Ctrl+D` / `Ctrl+Alt+D` trong game | Macro: một lần nhấn phím = một hành động |
| Đọc clipboard **một** lần | Ngay sau lệnh copy ở trên | "Reading from the screen or clipboard may only be performed once per manual key press" |
| Gọi trade API tìm kiếm (`/search`, `/fetch`) | Chỉ khi người chơi bấm **Tìm giá** | Tôn trọng `X-Rate-Limit-*`, `Retry-After`, User-Agent theo mẫu của GGG |
| Tải dữ liệu tĩnh của trade site (`/data/stats`, `/data/leagues`) | Tối đa một lần mỗi 24 giờ cho mỗi game, lưu cache trên đĩa | Cùng bộ giới hạn tốc độ ở trên |
| Lấy bảng giá tham khảo từ backend Runeglass (dữ liệu gốc của poe.ninja) | Khi overlay mở và đã cấu hình backend; tối đa một lần mỗi 30 phút cho mỗi game và league | Không gọi tới máy chủ GGG. Backend chỉ gửi tên league, không gửi gì về người chơi |
| Làm mới giá các item đang theo dõi | Mỗi 30 phút khi cửa sổ chính mở, hoặc khi bấm Làm mới; chỉ đọc bảng giá từ backend Runeglass | Không gọi trade API của GGG ở chế độ nền, không tương tác với game |
| Lưu cài đặt, lịch sử kiểm giá và danh sách theo dõi | Trên máy người dùng (thư mục AppData của Runeglass), không gửi đi đâu | Người dùng biết dữ liệu nào được lưu |

## Runeglass không bao giờ làm

- Đọc hoặc ghi bộ nhớ của game, chèn DLL, hook đồ hoạ.
- Đọc, sửa hoặc thay file của game (GGPK, bundle…) khi đang chạy.
- Gửi nhiều hành động cho một lần nhấn phím, dùng timer, hoặc phản ứng theo nội dung màn hình hay log.
- Tự di chuyển chuột, tự click, tự nhặt đồ, tự gửi tin nhắn kèm Enter.

## Dữ liệu tĩnh của game

Danh sách mod, stat, base item được trích xuất **ở phía dự án** (CI) từ các nguồn công khai như
RePoE và Data Exports của GGG, rồi phát hành thành gói JSON. Máy người chơi không trích xuất gì từ game.

Cụ thể: workflow `Data pack` chạy mỗi ngày, lấy bản xuất RePoE của PoE2 ([repoe-fork/poe2](https://github.com/repoe-fork/poe2)) và PoE1 ([repoe-fork/repoe-fork.github.io](https://github.com/repoe-fork/repoe-fork.github.io)),
chạy `tools/datapack/build.py` và mở PR khi patch mới làm dữ liệu thay đổi. Gói được nhúng vào app lúc build.

## Client.txt (tính năng tương lai)

Nếu có, việc đọc log `Client.txt` sẽ là tuỳ chọn, mặc định tắt, có giải thích rõ dữ liệu dùng để làm gì,
và chỉ dùng để hiển thị thông tin (không kích hoạt hành động trong game).

> This product isn't affiliated with or endorsed by Grinding Gear Games in any way.
