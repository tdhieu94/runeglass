# Kiểm tra dòng ngon, dòng rác khi Ctrl+D

Mốc nằm ở `crates/trade/data/line_worth.json`: phần lớn là bậc thứ ba từ trên xuống của affix trong từ điển
game, chọn cho đồ cuối game. Mốc do Claude chọn, chưa đối chiếu với giá bán thật. Test
`every_threshold_is_a_real_tier` báo khi bản game mới đổi số.

1. Ctrl+D lên giày rare có Movement Speed từ 30%, Life từ 100 và một kháng từ 31%: đầu bảng ghi **Đáng giữ**, ba
   dòng đó có nhãn **Ngon**.
2. Kháng 12% ghi **Thấp, ngon từ 31**. Stun Threshold, Light Radius, Thorns, hồi khi giết quái ghi **Rác** và không
   được chọn sẵn để tìm giá.
3. Giày không có Movement Speed: ghi thiếu dòng này, và không bao giờ là **Đáng giữ**.
4. Nhẫn vừa có sát thương cho Attacks vừa có Cast Speed: chỉ đếm một kiểu, có dòng giải thích.
5. Món ít dòng ngon nhưng "Hợp build?" ghi **Nâng cấp**: đầu bảng đổi thành **Giữ để mặc**.
6. Unique, đồ trắng, đồ chưa giám định, quiver, jewel, flask, charm, đồ PoE1: không có kết luận này.
7. Dòng không có nhãn là dòng bình thường hoặc app chưa có mốc. Kết luận này không xét tổng DPS của vũ khí; tìm giá thì có.
8. Bấm **Tìm giá**: kết luận theo dòng được thay bằng giá thật vừa tìm được.
