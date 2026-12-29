# Kiểm tra "Hợp build?" khi Ctrl+D

Chuẩn bị: đã cài engine PoB, đã import mã PoB của một build PoE2 có trang bị (tab Build).

"Hợp build?" dùng chung hướng build và luật nhận thay đổi (`JUDGE`) với Cố vấn (`runeglass_item_fit` và `runeglass_advise` đều đi qua `with_player_build`).

1. Tab Build, thẻ **Cố vấn build**: chọn Mục tiêu, Hệ sát thương, Kiểu, Đánh, rồi bấm **Xem build giúp tôi**. Đóng app, mở lại: bốn lựa chọn còn nguyên và có mục **Đồ đang tìm**.
2. Trong game, rê chuột lên một món cùng loại với món đang mặc, bấm **Ctrl+D**. Khung **Hợp build?** ghi hướng đang dùng, đúng như đã chọn ở bước 1. Lần đầu mất vài giây, các lần sau khoảng nửa giây.
3. Khung ghi **Nâng cấp** / **Đánh đổi** / **Ngang** / **Không hợp**, ô đồ, món bị thay và thay đổi DPS, chịu đòn, dọn quái, chí mạng, máu, kháng. Không có số điểm.
4. Mỗi dòng của món có nhãn **Cần**, **Có ích** hoặc **Thừa**: thiếu dòng đó thì kết quả mất nhiều nhất mất bao nhiêu.
5. Ô mà Cố vấn đề nghị thay: hiện danh sách dòng Cố vấn đang tìm, dòng nào món này có thì đánh dấu ✓ (đạt từ 70% giá trị). Có từ nửa số dòng thì ghi "Đúng món Cố vấn đang tìm". Món mua từ nút **Mở trên trade** ở thẻ Cố vấn phải ra dòng này.
6. Món làm build lệch hướng (ví dụ build chí mạng mà món làm tụt chí mạng) có dòng cảnh báo ⚠. Món làm thiếu Str/Dex/Int hoặc quá Spirit thì không bao giờ là **Nâng cấp**. Món làm tụt kháng xuống dưới 75% không phải **Nâng cấp**: có mặt tăng rõ thì là **Đánh đổi**, không thì **Không hợp**, kèm cảnh báo.
6a. Tìm một món tăng nhiều DPS nhưng ít máu hơn món đang mặc: ra **Đánh đổi**, có đủ ba số trước và sau, và một câu nhắc bạn tự chọn. Đổi mục tiêu sang Sát thương hay Phòng thủ: kết luận không đổi.
6b. Món đổi kháng của một hệ không phải hệ thấp nhất: dưới ba số có thêm dòng đòn của hệ đó.
7. Nhẫn: có kết quả cho cả Nhẫn 1 và Nhẫn 2, ô lợi hơn đứng đầu.
8. Bấm **Đã mặc vào <ô>** với món khớp danh sách: khung tự tính lại và ghi **Ngang**; ở tab Build ô đó rời mục **Đồ đang tìm**, các ô khác còn nguyên.
9. Đổi hướng ở tab Build khi panel đang mở: khung tự chấm lại theo hướng mới, và ghi cần bấm Xem build giúp tôi lần nữa.
10. Nhập build khác hoặc xoá build: mục **Đồ đang tìm** biến mất.
11. Cài đặt: bỏ tích "Ctrl+D trên đồ PoE2 thì tự xem…": chỉ có nút **Kiểm tra hợp build (PoB)**.
12. Cài đặt "Giữ PoB chạy khi đang chơi" bật: hơn 5 phút không Ctrl+D rồi bấm lại vẫn nhanh. Tắt game hoặc tắt tuỳ chọn: sau 5 phút tiến trình PoB tự thoát.
13. Ctrl+D trên map, currency, gem hoặc đồ PoE1: không có khung **Hợp build?**. Chưa import build: khung hướng dẫn import ở tab Build.
14. Ctrl+D vào món rare còn trống affix: mục **Craft tiếp** ghi đúng số prefix và suffix còn trống (so với bản mô tả khi giữ Alt), kèm vài dòng đáng có.
15. Ctrl+D vào món magic: có thêm essence nâng món lên rare. Dòng essence cho trong game giống dòng app ghi.
15a. Ctrl+D vào món Rare đã có dòng Crafted (chữ xanh nhạt): **Craft tiếp** ghi món đã có dòng Crafted và không gợi ý essence. Trong bản mô tả của game dòng đó phải có chữ "(crafted)"; không có thì báo lại nguyên văn.
15b. Jewel có dòng "+1 Prefix Modifier allowed", hoặc Dusk Ring: số prefix, suffix còn trống tính cả dòng đó.
16. Đồ corrupt, unique, flask, charm: không có mục **Craft tiếp**.
17. Dưới ba số của **Hợp build?** có mức tin và chỗ bấm **Vì sao**, giống ở Cố vấn. Kết luận nào đổi khi một giả định ở mức khác thì ghi rõ giả định và mức đó. Món có mặt trái số đo chưa tính thì nêu ngay ở ngoài.
