# Kiểm tra đợt 4: tìm giá Ctrl+D

Thay đổi:

- Sau khi đã tìm, nếu anh bật/tắt dòng lọc hoặc sửa số, nút **Tìm giá** đổi thành **Tìm lại** (có viền
  vàng) để biết kết quả đang hiện là của bộ lọc cũ.
- Khi trade API bắt chờ theo giới hạn tốc độ, nút hiện **Chờ trade Ns…** đếm ngược thay vì chỉ
  "Đang tìm". App chỉ đọc trạng thái chờ của chính nó, không gửi thêm request nào.

## Các bước

1. Ctrl+D lên một món đồ hiếm, bấm **Tìm giá**: ra bảng kết quả, nút trở lại **Tìm giá**.
2. Bỏ chọn một dòng lọc: nút đổi thành **Tìm lại** có viền vàng. Chọn lại đúng như cũ: nút trở về
   **Tìm giá**.
3. Bấm **Tìm lại**: kết quả mới, nút về **Tìm giá**.
4. Bấm tìm liên tục 6 đến 8 lần thật nhanh (đổi một dòng lọc giữa các lần): tới lúc bị giới hạn, nút hiện
   **Chờ trade …s** và đếm ngược, hết giờ thì ra kết quả.

## Trang trade mở ra là đã lọc sẵn

- Đồ rare và magic mặc được: bảng giá chọn sẵn mọi dòng tạo nên giá, trừ dòng rác. Kháng nguyên tố gộp vào
  dòng tổng; implicit và rune để tắt. Unique tìm theo tên và chỉ chọn sẵn dòng roll cao, waystone theo loại.
- Truy vấn đồ rare có thêm loại đồ (cung, nhẫn...). Trước đây chỉ gửi các dòng nên ra lẫn loại khác.
- Vũ khí và giáp dùng đúng bản "(Local)" của dòng mod. Dòng "Adds # to #" lọc theo trung bình hai số.
- Dòng nào đang chọn thì món tìm được phải có dòng đó.
- Dòng không chọn vẫn được gửi ở trạng thái tắt, trên trang trade chỉ cần bấm bật.

5. Ctrl+D lên một món rare, bấm ngay **Trade ↗** (không cần bấm Tìm giá trước): trang trade mở ra đúng loại
   đồ, các dòng đã chọn và giá trị tối thiểu đã điền.
6. Trên trang trade, các dòng bạn bỏ chọn trong app có mặt nhưng đang tắt.
7. Sửa một giá trị tối thiểu rồi bấm **Trade ↗**: trang trade mở theo số mới.
8. Tab Tạo build hoặc Build, mục "Trang bị cần tìm": bấm **Mở trên trade** ở món chưa tra giá, trang trade mở
   ra có đúng từng dòng của thẻ (kháng không gộp thành tổng). App thử khớp đủ mọi dòng trước, không có món
   nào mới nới bớt một rồi hai dòng, và ghi trên thẻ đã khớp mấy dòng.

## Giá phải khớp với trang trade

- App tìm món **mua ngay** (Instant Buyout). Trước đây app chỉ tìm người bán gặp trực tiếp nên sót hết món mua ngay.
- Lần tìm đầu đòi đủ mọi dòng đang chọn. Không có món nào thì bỏ dần dòng ít quan trọng nhất, tối đa bốn mức;
  khi đó giá ghi là **Ít nhất** và kể tên dòng đã bỏ.
- Vũ khí đánh thường tìm theo DPS, giáp theo tổng Armour, Evasion, Energy Shield, đều quy về 20% quality (món
  corrupt giữ nguyên). Gem tìm theo level, quality, số ổ. Đồ trắng và đồ xanh theo base và item level.
- Món sạch không so với món corrupt hoặc mirror, và ngược lại.
- Số từ 10 trở xuống (+3 level) tìm đúng số đó, số lớn hơn lấy 90%.
- Dòng fractured, crafted, desecrated tìm như dòng thường cùng chỉ số.
- Trang trade báo truy vấn quá phức tạp (chưa đăng nhập thì giới hạn thấp hơn): app bỏ các dòng đang tắt rồi tìm lại.
  Lời từ chối của trang trade được ghi nguyên văn vào log.

9. Lấy một món rare đang treo mua ngay trên trang trade, Ctrl+D rồi **Tìm giá**: giá rẻ nhất trong app trùng món đầu
   tiên trên trang mở bằng nút **Trade ↗** (xếp theo giá tăng dần).
10. Vũ khí: dòng đầu là Physical DPS, Elemental DPS hoặc DPS, gần bằng số trên trang trade.
11. Món rất hiếm: bảng ghi **Ít nhất** kèm dòng thiếu, hoặc **Chưa có giá để so**. Không bao giờ ghi "Thường là rác"
    sau khi đã tìm giá.
12. Gem 20/20 năm ổ: ba dòng level, quality, ổ được chọn sẵn.
13. Nút **Trade ↗** của món PoE2 mở `pathofexile2.com/trade` (đăng nhập trước), đúng league, có sẵn bộ lọc và danh sách.
