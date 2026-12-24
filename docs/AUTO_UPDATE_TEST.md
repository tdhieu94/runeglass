# Kiểm tra: tự cập nhật theo bản vá game

Bản build từ CI (artifact `runeglass-nsis`), Windows 10/11.

1. Cài đặt → **Cập nhật** → phần **Tự cập nhật theo bản vá game**: ô tự cập nhật đang bật. Mở lại app: dòng "Kiểm tra lần cuối" có giờ mới; thư mục `%APPDATA%\io.github.tdhieu94.runeglass\datapack` có các file `poe2.json`, `poe2_gems.json`, `poe2_graph.json`, `poe2_tree.json`, `poe2_acts.json`, `poe1.json` và `etags.json`.
2. Lần mở đầu tiên sau khi cài: hiện "Đã tải dữ liệu game mới. Mở lại app để áp dụng." (thanh vàng dưới tiêu đề). Mở lại app: thanh biến mất, thẻ ghi "Đang dùng 6 file dữ liệu đã tải về".
3. Bấm **Kiểm tra ngay** khi không có gì mới: không hiện lỗi, giờ kiểm tra cập nhật; không tải lại file (ETag).
4. Tắt mạng rồi bấm **Kiểm tra ngay**: hiện lỗi đỏ, app vẫn chạy bình thường với dữ liệu cũ.
5. Sửa hỏng một file trong `datapack` (ví dụ xoá nửa nội dung `poe2.json`), mở lại app: Ctrl+D item magic vẫn nhận đúng base (app tự dùng bản đóng gói).
6. Đã cài engine PoB: mở app, trong log (`Runeglass.log`) có dòng kiểm tra PoB; nếu PoB có bản mới thì tự cập nhật, Cài đặt → **Path of Building** hiện phiên bản mới.
7. Tab Giá → Loot filter: tạo filter từ `NeverSink's filter 2 - 1-REGULAR.filter` (bản cũ, ví dụ 1.0.0a). Mở lại app: dưới nút tạo hiện "Lúc mở app đã tự tạo lại … từ NeverSink 1.0.1a (hoặc bản mới nhất) với giá mới"; file `Runeglass - NeverSink's filter 2 - 1-REGULAR.filter` có `# VERSION:` mới; file NeverSink gốc trong Documents giữ nguyên.
8. Filter đã tuỳ biến (STYLE khác DEFAULT, hoặc tên khác NeverSink): mở lại app vẫn tạo lại bản Runeglass với giá mới, nhưng giữ nội dung gốc của bạn.
9. Có bản app mới: thanh vàng "Có bản mới …" kèm nút **Cài và khởi động lại**.
10. Tắt ô tự cập nhật: mở lại app không tải gì (log không có dòng tải dữ liệu / NeverSink), không tự tạo lại filter.
11. Cài đặt → **Cập nhật** → phần **Tự cập nhật theo bản vá game** có bảng phiên bản: Game PoE2/PoE1, Gem, Cây passive, Lộ trình act, Path of Building (nếu đã cài), NeverSink (nếu đã tải). Mỗi dòng ghi "bản tải về" hoặc "bản đóng gói"; dữ liệu mới tải hiện "→ <bản mới> khi mở lại app". Tổng quan hiện "Dữ liệu PoE2 / PoE1" cạnh league; so với số phiên bản game trong màn hình đăng nhập để biết app đã theo kịp bản vá chưa.
