# Kiểm thử giai đoạn 3 (Tiện ích)

Cài bản build từ artifact `runeglass-nsis` của PR cuối cùng (hoặc bản release mới nhất), rồi kiểm tra từng mục.
Ghi "đạt" / "không đạt" kèm ảnh chụp nếu có lỗi.

| # | Tiêu chí | Cách kiểm tra |
| --- | --- | --- |
| 1 | Cửa sổ chính có 7 tab: Tổng quan, Build, Tạo build, Giá, Mua bán, Map, Cài đặt | Bấm lần lượt từng tab ở cột trái |
| 2 | Client.txt mặc định tắt | Cài mới hoặc mở Cài đặt → **Đọc Client.txt**: ô "Đọc Client.txt…" chưa được tích |
| 3 | Tự dò đường dẫn Client.txt | Tích ô, bấm **Tự dò** cho PoE1/PoE2; hiện "✓ Đã thấy file" (nếu không dò được, dán đường dẫn `…\logs\Client.txt`) rồi bấm Lưu |
| 4 | Nhận whisper mua bán | Nhờ bạn bè (hoặc acc phụ) bấm "Whisper" trên trade site cho một item của bạn: trong vài giây có thông báo Windows và dòng mới trong tab Mua bán (kèm tên item, giá, vị trí tab) |
| 5 | Nút copy | Bấm **Copy @trả lời** / **Copy /invite**, dán vào chat game: đúng tên người mua |
| 6 | Cảnh báo map | Trong game, Ctrl+D một map (PoE1) hoặc waystone (PoE2): overlay liệt kê mod, mod có trong danh sách nguy hiểm tô đỏ ⚠. Waystone có "maximum Player Resistances" hoặc "less Recovery Rate" phải được tô đỏ với danh sách mặc định |
| 7 | Sửa danh sách nguy hiểm | Tab Map: thêm một cụm từ có trong mod của map, Lưu, Ctrl+D lại map đó: mod đó chuyển đỏ |
| 8 | Tỷ giá | Tab Giá: có danh sách currency cho PoE2 và PoE1; quy đổi 1 Divine Orb sang Chaos Orb / Exalted Orb ra số hợp lý |
| 9 | Regex stash | Tab Map: bấm "Lấy từ danh sách nguy hiểm", nhập Item Quantity tối thiểu, bấm Copy, dán vào ô Search của stash map: chỉ map phù hợp sáng lên |
| 10 | Không ảnh hưởng game | Khi bật Client.txt, chơi bình thường 10 phút: không có phím hay tin nhắn nào tự gửi vào game |
