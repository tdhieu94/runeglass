# Loot filter riêng của Runeglass (PoE2)

## Cách hoạt động

- `crates/trade/src/loot.rs` dựng một file `Runeglass.filter` cho cả hành trình. Luật kèm `AreaLevel`, nên game tự đổi luật khi sang giai đoạn mới: leveling (1 đến 64), đầu map (65 đến 71), giữa map (72 đến 78), cuối game (79 trở lên).
- Giá currency, gem, rune, omen: API Currency Exchange của GGG. Giá unique: backend giá, nếu đã cấu hình; không có thì mọi unique hiện như nhau.
- Base trang bị: `crates/trade/data/poe2_loot.json`. Một base "lỗi thời" khi khu đang chơi đã rơi hai mốc base tốt hơn cùng dòng; base từ level 50 trở lên không bao giờ bị coi là lỗi thời.
- Không chép luật hay danh sách của NeverSink. NeverSink chỉ dùng để đối chiếu cú pháp và tên lớp đồ game chấp nhận.

## Không ẩn nhầm đồ quý

Chỉ ẩn khi chắc là rẻ. Các luật dưới đây đúng ở cả ba độ gắt, có test trong `loot.rs`:

- **Giá mỏng không dùng để ẩn.** Món đổi chưa tới 1 divine trong giờ đó có giá lệch hàng chục lần giữa các giờ, nên luôn hiện.
- **Món chưa ai đổi giờ đó thì hiện màu vàng.** Thường là vì hiếm (ví dụ Bat Idol, các Omen of Chaotic).
- **Orb chính luôn hiện rõ, mọi giai đoạn và độ gắt** (`BASICS` trong `loot.py`: Exalted, Chaos, Regal, Alchemy, Vaal...). Giá một món thấp vì rơi nhiều, nhưng gom lại là vốn.
- **Bậc giá tính bằng Exalted và theo cả chồng.** Chồng 20 Exalted hiện như một món 20 exalted. Món từ 1 divine luôn ở bậc cao nhất.
- **Món bán theo số lượng không bao giờ ẩn** (Breach Splinter, Verisium, rune, essence, omen...). Nhận ra từ dữ liệu của GGG: mỗi giờ đổi từ 1/30.000 số Exalted Orb được đổi, và lô 100 món đáng từ 2 exalted. Không có danh sách viết tay, nên món mới tự vào.
- **Uncut gem xét giá từng cấp.** Cấp thấp có khi đắt hơn cấp cao, nên không ẩn theo cấp.
- **Base hiếm luôn hiện, kể cả đồ trắng.** `rare_bases` lấy từ id của game: dòng ít hơn 8 base là đồ boss, league hoặc sự kiện. Base mới loại này tự vào danh sách.
- Đồ corrupt hai lần, thừa ổ rune, rare chưa nhận dạng tier 2 trở lên ở map, magic tier 3 trở lên, quality từ 10%.

Rà lại sau khi sửa luật (26/12/2026): so mọi base với NeverSink Strict 1.0.3b ở 8 mức khu, và chạy filter với giá của 24 mốc giờ trong 3 ngày. Mức Vừa không ẩn món nào NeverSink phát âm thanh. Currency bị ẩn chỉ còn Scroll of Wisdom. Waystone chỉ bị ẩn ở mức Gắt, khi kém khu đang chơi hơn 3 tier và dưới tier 12.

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
