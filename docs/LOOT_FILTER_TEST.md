# Loot filter riêng của Runeglass (PoE2)

## Cách hoạt động

- `crates/trade/src/loot.rs` dựng một file `Runeglass.filter` cho cả hành trình. Luật kèm `AreaLevel`, nên game tự đổi luật khi sang giai đoạn mới: leveling (1 đến 64), đầu map (65 đến 71), giữa map (72 đến 78), cuối game (79 trở lên).
- Giá currency, gem, rune, omen: API Currency Exchange của GGG. Giá unique: backend giá, nếu đã cấu hình; không có thì mọi unique hiện như nhau.
- Base trang bị: `crates/trade/data/poe2_loot.json`. Một base "lỗi thời" khi khu đang chơi đã rơi hai mốc base tốt hơn cùng dòng.
- Không chép luật hay danh sách của NeverSink. NeverSink chỉ dùng để đối chiếu cú pháp và tên lớp đồ game chấp nhận.

## Theo kịp bản vá

1. Workflow Data pack chạy 6 giờ một lần, dựng lại `poe2_loot.json` từ dữ liệu game mới và mở PR.
2. Gộp PR đó thì app tải dữ liệu mới ở lần mở kế tiếp và tạo lại `Runeglass.filter` ngay, không cần bản phát hành.
3. Trước khi có dữ liệu mới: đồ mới vẫn hiện (base mới như đồ tốt, lớp đồ lạ màu hồng).
4. Phải sửa tay: lớp đồ mới (workflow in cảnh báo) thêm vào `GEAR`; base GGG công bố đã bỏ thêm vào `loot_removed.txt`.

Nếu GGG xoá hẳn một tên khỏi file game, game báo lỗi và không nạp filter cho tới khi có dữ liệu mới.

## Thử trên Windows

1. Tab **Giá** → **Loot filter** → **Tạo loot filter**. Có file `Runeglass.filter` trong `Documents\My Games\Path of Exile 2`, dòng dưới ghi league, giờ của giá và phiên bản dữ liệu.
2. Trong game: Options → Game → Item Filter, chọn Runeglass. Khung chat không báo lỗi. Có lỗi thì chụp lại, trong đó có số dòng.
3. Chạy act: orb hiện vàng, đồ trắng và magic Rough Greaves (giày level 1) không còn hiện từ khu 16.
4. Vào map: rare còn hiện, phần lớn đồ trắng và magic ẩn. Waystone tier cao hơn map đang chơi có nền vàng.
5. Đổi **Cuối game** sang **Gắt**, tạo lại, bấm tải lại trong game: ít đồ hơn hẳn.
6. Mở lại app: hiện "Lúc mở app đã tự tạo lại". Tắt mạng rồi mở app: file cũ còn nguyên.
7. Đặt một file `Runeglass.filter` tự viết rồi bấm tạo: app báo lỗi, không ghi đè.
8. Có món nào màu hồng thì ghi lại tên: đó là thứ Runeglass chưa biết.

Xem filter ngoài app: `cargo run -p runeglass-trade --example loot -- <digest.json> <giờ Unix> <league> normal`.
