# Tuân thủ quy định của Grinding Gear Games

Runeglass được thiết kế theo mục "API Policies and Third-Party Requirements" trong
[tài liệu developer của GGG](https://www.pathofexile.com/developer/docs). Trang này liệt kê
chính xác Runeglass đọc gì và gửi gì vào game, để người chơi tự kiểm chứng.

## Runeglass làm gì

| Hành vi | Khi nào | Quy định liên quan |
| --- | --- | --- |
| Đọc tiêu đề cửa sổ đang ở foreground | Mỗi 300 ms, để biết game có đang mở không và chỉ bật phím tắt khi đó | Không tương tác với game hay tiến trình game |
| Gửi **một** tổ hợp `Ctrl+C` (hoặc `Ctrl+Alt+C`) vào game | Chỉ khi người chơi nhấn `Ctrl+D` trong game | Macro: một lần nhấn phím = một hành động |
| Đọc clipboard **một** lần | Ngay sau lệnh copy ở trên | "Reading from the screen or clipboard may only be performed once per manual key press" |
| Gọi trade API tìm kiếm (`/search`, `/fetch`) | Chỉ khi người chơi bấm **Tìm giá** hoặc **Trade**; mỗi lần bấm tối đa năm lần tìm, dừng ngay khi có món khớp | Tôn trọng `X-Rate-Limit-*`, `Retry-After`, User-Agent theo mẫu của GGG |
| Tra giá trang bị của build đề xuất (`/search`, `/fetch`) | Chỉ khi người chơi bấm **Xem giá** (một món) hoặc **Tra giá cả bộ** (lần lượt từng món chưa có giá, tối đa 10 món, có nút Dừng); mỗi món tối đa hai lần tìm | Cùng bộ giới hạn tốc độ ở trên, gặp lỗi thì dừng. Không tự làm mới, không nhắn tin hay mua hộ |
| Tải dữ liệu tĩnh của trade site (`/data/stats`, `/data/leagues`) | Tối đa một lần mỗi 24 giờ cho mỗi game, lưu cache trên đĩa | Cùng bộ giới hạn tốc độ ở trên |
| Về hideout (`F5`, đổi hoặc tắt được trong Cài đặt) | Chỉ khi người chơi nhấn phím trong game: mở ô chat, dán `/hideout`, nhấn Enter. Clipboard được trả lại nội dung cũ ngay sau đó | Một lần nhấn phím = một lệnh chat của game. Chuỗi lệnh cố định trong app, không có timer hay điều kiện tự kích hoạt |
| Mở wiki của món đồ (`Alt+W`, đổi hoặc tắt được trong Cài đặt) | Chỉ khi người chơi nhấn phím: gửi một tổ hợp copy, đọc clipboard một lần, mở trình duyệt tới poe2wiki.net / poewiki.net | Giống `Ctrl+D`: một lần nhấn = một lần copy. Không gọi tới máy chủ GGG |
| Tỷ giá currency từ Currency Exchange của GGG | Khi overlay mở, khi xem thẻ Tỷ giá, hoặc khi làm mới danh sách theo dõi: tải bản tổng hợp theo giờ (`web.poecdn.com/api/currency-exchange`), dùng lại trong giờ đó | API công khai có trong tài liệu developer của GGG, không cần đăng nhập, không gửi gì về người chơi |
| Lấy bảng giá tham khảo từ backend Runeglass (dữ liệu gốc của poe.ninja) | Khi overlay mở hoặc khi xem thẻ Tỷ giá, và đã cấu hình backend; tối đa một lần mỗi 30 phút cho mỗi game và league | Không gọi tới máy chủ GGG. Backend chỉ gửi tên league, không gửi gì về người chơi |
| Làm mới giá các item đang theo dõi | Mỗi 30 phút khi cửa sổ chính mở, hoặc khi bấm Làm mới; chỉ đọc bảng giá từ backend Runeglass | Không gọi trade API của GGG ở chế độ nền, không tương tác với game |
| Đọc phần mới ghi thêm của `Client.txt` | Chỉ khi người dùng tự bật mục "Thông báo mua bán" (mặc định tắt); kiểm tra mỗi giây, bắt đầu từ cuối file | "Logs may be read if the user is aware". Chỉ hiển thị whisper và thông báo Windows, không gửi gì vào game |
| Khung hướng dẫn leveling (`Ctrl+Alt+G`) | Đọc thêm từ `Client.txt` (khi đã bật) các dòng lên cấp và vào khu vực (`Generating level … area`, `[SCENE] Set Source`) để hiện gem/passive theo build người dùng chọn | Chỉ hiển thị một cửa sổ của Runeglass, chuột đi xuyên qua (trừ khi người chơi bật chế độ di chuyển khung); phím tắt chỉ ẩn/hiện cửa sổ này, không gửi gì vào game |
| Kéo cửa sổ nhỏ (icon, overlay trung tâm, khung leveling, bảng giá) | Chỉ trong lúc người chơi giữ chuột trên cửa sổ của Runeglass: vị trí con trỏ | Chỉ đổi vị trí cửa sổ của Runeglass; giữ focus khi đang kéo rồi trả lại cho game, không gửi phím hay chuột vào game |
| Bảng giá Ctrl+D | Chỉ khi bảng đang mở: vị trí con trỏ | Chuột vào bảng thì bảng nhận focus, rời bảng thì trả cho game; không gửi phím hay chuột vào game |
| Cây passive trên game (`Ctrl+Alt+T`) | Đọc thêm từ `Client.txt` (khi đã bật) dòng `Successfully allocated / unallocated passive skill id` để biết điểm nào đã cộng, rồi chỉ điểm kế tiếp theo guide | Chỉ hiển thị trong cửa sổ của Runeglass. App không cộng điểm và không bấm vào cây trong game |
| Đồng hồ act và mức XP trong khung leveling | Tính từ giờ và khu vực trong `Client.txt` (khi đã bật); lưu trên máy theo tên nhân vật | Chỉ hiển thị, không gửi gì vào game |
| Theo dõi quest cốt truyện PoE2 | Đọc thêm từ `Client.txt` (khi đã bật) dòng "You have received 2 Passive Skill Points", lời thoại của vài boss/NPC cốt truyện, dòng cộng điểm ascendancy và "has joined/left the area" (để không nhầm người chơi khác); quest còn lại người chơi tự đánh dấu. Lưu trên máy theo tên nhân vật | Chỉ đọc log và hiển thị; bấm đánh dấu chỉ đổi dữ liệu của Runeglass, không gửi gì vào game |
| Thống kê phiên farm map | Dùng cùng các dòng vào khu vực trong `Client.txt` (khi đã bật) để đếm lượt map và thời gian; lưu lịch sử trên máy | Chỉ đọc log và hiển thị trong cửa sổ chính, không gửi gì vào game |
| Overlay trung tâm (`Ctrl+Alt+H`) | Hiện/ẩn một cửa sổ của Runeglass (không lấy focus của game) với tỷ giá, phiên map, whisper, build; nút chỉ ghi vào clipboard Windows | Các nút không gửi phím hay lệnh chat vào game: người chơi tự dán bằng Ctrl+V |
| Icon Runeglass bám cạnh cửa sổ game | Hiện khi game ở foreground (tắt được trong Cài đặt); bấm để mở menu overlay trung tâm / khung leveling / cửa sổ chính | Chỉ hiện/ẩn cửa sổ của Runeglass, không lấy focus và không gửi gì vào game |
| Copy `@tên` hoặc `/invite tên` vào clipboard | Khi người dùng bấm nút trong cửa sổ Runeglass | Người chơi tự dán và tự nhấn Enter trong game |
| Tải mã build từ link pobb.in / pastebin.com / poe.ninja/pob | Chỉ khi người dùng dán link và bấm Import | Không gọi tới máy chủ GGG; mã build được giải mã trên máy |
| Tạo loot filter riêng (PoE2) | Lần đầu khi người dùng bấm Tạo loot filter; sau đó tạo lại mỗi lần mở app (tắt được cùng ô tự cập nhật). Ghi `Runeglass.filter` trong `Documents\My Games\Path of Exile 2`; giá lấy từ API Currency Exchange công khai của GGG | Không ghi đè file trùng tên do người chơi tự viết; người chơi tự chọn filter trong menu Options của game |
| Tạo bản sao loot filter có thêm khối tô sáng theo giá | Chỉ khi người dùng bấm Tạo filter; đọc filter người dùng chọn và ghi file mới `Runeglass - <tên>.filter` trong `Documents\My Games\Path of Exile [2]` | Không sửa thư mục cài game hay file gốc; người chơi tự chọn filter trong menu Options của game |
| Ghi build thành file cho Build Planner của PoE2 | Chỉ khi người dùng bấm Gửi vào Build Planner; ghi `Runeglass - <tên>.build` (JSON) vào `Documents\My Games\Path of Exile 2\BuildPlanner`, định dạng GGG công bố cho công cụ bên thứ ba ([developer docs](https://www.pathofexile.com/developer/docs/game)) | Game chỉ hiển thị node/gem/trang bị gợi ý; app không cộng điểm passive, không gắn gem, không đụng thư mục cài game |
| Tạo build tự động (PoE2) | Chỉ tính trên máy từ dữ liệu tĩnh (cây passive của GGG, bảng gem RePoE); không gọi mạng. Kết quả hiển thị trong app, hoặc ghi file `.build` khi người dùng bấm Gửi vào Build Planner | Không cộng điểm, không gắn gem, không đọc dữ liệu nhân vật |
| Tính chỉ số build bằng Path of Building (PoE2) | Chỉ khi người dùng bấm cài: tải PoB (MIT) từ GitHub của PathOfBuildingCommunity theo `manifest.xml`, kiểm SHA-1 từng file, lưu trong thư mục dữ liệu của app. Khi người dùng dựng hoặc mở một build, xem Cố vấn, hoặc bấm Ctrl+D trên món đồ (tắt được trong Cài đặt): chạy PoB trong tiến trình con (chính Runeglass với `--pob-worker`), tự tắt sau 5 phút rảnh | Chỉ tính toán trên máy; không gọi tới GGG, không đọc/ghi file game, không tương tác với game. Biến `arg` của PoB để trống nên PoB không tự tải build từ mạng |
| Lưu cài đặt, lịch sử kiểm giá và danh sách theo dõi | Trên máy người dùng (thư mục AppData của Runeglass), không gửi đi đâu | Người dùng biết dữ liệu nào được lưu |
| Ảnh skill/gem, đồ, passive và ascendancy trong tab Build và Tạo build | Tải từ máy chủ ảnh của poe2db (`cdn.poe2db.tw`, bên thứ ba) khi hiển thị, theo lựa chọn của Hieu vì GGG không có nguồn công khai cho ảnh gem; đường dẫn dựng từ tên file ảnh trong dữ liệu RePoE và bản xuất cây passive của GGG. CSP chỉ thêm đúng host này | Repo và bộ cài không chứa ảnh của game; không gọi tới GGG |
| Ảnh item (currency, rune, omen, waystone…, ảnh item trong kết quả trade) | Ảnh tải trực tiếp từ máy chủ ảnh chính thức của GGG (`web.poecdn.com`); đường dẫn lấy từ API chính thức (`data/static` của trade, cache 24 giờ, và kết quả tìm kiếm người dùng tự bấm). CSP của app chỉ cho tải ảnh từ host này | Repo và bộ cài không chứa ảnh của game; không dùng ảnh để kiếm tiền hay làm giống giao diện chính thức |
| Cheat sheet (ảnh, ghi chú chữ) trong overlay trung tâm | Chỉ đọc file người chơi tự đặt trong thư mục `cheatsheets` của Runeglass (AppData), không đọc file game. Bấm một dòng chữ chỉ ghi vào clipboard; người chơi tự dán | Một lần bấm = một lần copy, không gửi phím vào game |
| Tự cập nhật theo bản vá (gói dữ liệu, PoB, filter) | Lúc mở app (người dùng tắt được trong Cài đặt): tải gói dữ liệu từ GitHub của Runeglass (`raw.githubusercontent.com`, ETag), manifest PoB từ GitHub của PoB, filter NeverSink chuẩn từ GitHub của NeverSink vào AppData. Bản Runeglass của filter được ghi lại trong Documents\My Games như khi người dùng bấm tạo | Không gọi tới máy chủ GGG; không ghi đè filter gốc của người dùng; không đụng tới thư mục cài game |

## Runeglass không bao giờ làm

- Đọc hoặc ghi bộ nhớ của game, chèn DLL, hook đồ hoạ.
- Đọc, sửa hoặc thay file của game (GGPK, bundle…) khi đang chạy.
- Gửi nhiều hành động cho một lần nhấn phím, hoặc tự gửi hành động vào game theo timer hay theo nội dung màn hình/log.
- Tự di chuyển chuột, tự click, tự nhặt đồ.
- Tự gửi tin nhắn cho người chơi khác. Lệnh chat duy nhất app gửi là `/hideout`, và chỉ khi người chơi nhấn phím.

## Dữ liệu tĩnh của game

Danh sách mod, stat, base item được trích xuất **ở phía dự án** (CI) từ các nguồn công khai như
RePoE và Data Exports của GGG, rồi phát hành thành gói JSON. Máy người chơi không trích xuất gì từ game.

Cụ thể: workflow `Data pack` chạy 6 giờ một lần, lấy bản xuất RePoE của PoE2 ([repoe-fork/poe2](https://github.com/repoe-fork/poe2)) và PoE1 ([repoe-fork/repoe-fork.github.io](https://github.com/repoe-fork/repoe-fork.github.io)),
chạy các script trong `tools/datapack` (mod, tên currency cho Currency Exchange, cụm regex tablet/relic) và mở một PR có tóm tắt thay đổi khi patch mới làm dữ liệu thay đổi. Gói được nhúng vào app lúc build; app đã cài tải gói mới từ nhánh `main` lúc mở.

Workflow `Codex` cũng chạy 6 giờ một lần: khi Path of Building PoE2 ra bản mới, nó tải PoB từ GitHub, dựng lại từ điển game
(`crates/buildgen/data/codex`) và mở PR. Xem [GAME_CODEX.md](GAME_CODEX.md).

Bảng tra cây passive PoE2 (`crates/pob/data/poe2_tree.json`) lấy từ bản xuất chính thức của GGG
[grindinggear/poe2-skilltree-export](https://github.com/grindinggear/poe2-skilltree-export), tạo trong CI bằng `tools/datapack/tree.py`.

## Client.txt

Tính năng "Thông báo mua bán" là tuỳ chọn, **mặc định tắt**, và giải thích ngay trong app dữ liệu được dùng làm gì.
Khi bật, Runeglass chỉ đọc các dòng mới mà game ghi thêm vào `logs\Client.txt`, nhận dạng whisper (`@From` / `@To`)
và các mẫu tin nhắn mua bán của trade site, cùng dòng hệ thống "<nhân vật> is now level N" để gợi ý mức loot filter, rồi hiển thị chúng.
Gợi ý mức filter chỉ là chữ trên màn hình: app không tự tạo filter hay làm gì khác khi nhân vật lên cấp. Nội dung log không rời khỏi máy người dùng
và chỉ được giữ trong bộ nhớ (danh sách tối đa 100 whisper, mất khi tắt app).

> This product isn't affiliated with or endorsed by Grinding Gear Games in any way.
