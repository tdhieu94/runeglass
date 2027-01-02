# So sánh Runeglass với các app PoE phổ biến

Khảo sát ngày 23/12/2026 (PoE2 1.0, PoE1 3.30). Bản để đọc và bình luận:
[Claude Doc](https://claude.ai/artifact/6X1gA6SxpHmDZs4w1NaUKi). File này là bản lưu trong repo, dùng để
so tính năng và chọn việc làm tiếp mà không phải tổng hợp lại từ đầu.

## Cách dùng file này

- Muốn chọn việc tiếp theo: xem bảng **Trạng thái các tính năng còn thiếu** ngay dưới.
- Làm xong một tính năng: đổi cột trạng thái và ghi số PR, không cần sửa phần khảo sát.
- Khảo sát lại: chỉ xem lịch sử bản của từng app kể từ ngày ở trên, bổ sung vào mục của app đó rồi đổi ngày.

## Trạng thái các tính năng còn thiếu

| Tính năng | Trạng thái | Ghi chú |
| --- | --- | --- |
| Cây passive trên game, chỉ điểm kế tiếp | Đã làm, 12/2026 | `docs/COMPANION_TEST.md` |
| Mức phạt XP theo vùng | Đã làm, 12/2026 | Ước tính theo công thức PoE1 |
| Đồng hồ từng act | Đã làm, 12/2026 | Tính từ giờ trong Client.txt |
| Phím tắt về hideout, mở wiki | Đã làm, 12/2026 | Đổi hoặc tắt được trong Cài đặt |
| Tỷ giá từ Currency Exchange của GGG | Đã làm, 12/2026 | Không cần backend |
| Regex vendor, tablet, relic | Đã làm, 12/2026 | Tablet và relic lấy từ dữ liệu game |
| Đếm số lần chết mỗi map | Chưa làm | Cần xem dòng log trên máy thật |
| Gợi ý bố cục vùng | Chưa làm | Cần kiểm tra giấy phép ảnh |
| Lịch sử mua bán, lời lỗ | Chưa làm | Phải nhập tay một phần |
| Đổi currency số lượng lớn | Chưa làm | Game đã có Currency Exchange |
| Giá thưởng Ritual, Well of Souls, Expedition | Chưa làm | Cần nhận dạng chữ, đọc màn hình một lần mỗi lần bấm |
| Ước giá rare không cần tìm trade | Chưa làm | Cần dữ liệu bán thật |
| Mô phỏng và xác suất craft | Chưa làm | |
| Tổng giá trị stash PoE2 | Bị chặn | API stash của GGG chỉ có PoE1 |
| Tự lấy nhân vật qua OAuth | Bị chặn | GGG chưa nhận đăng ký app mới |

## Kết luận lúc khảo sát

Runeglass đã có phần lõi mà các app lớn đều có: xem giá, cảnh báo mod map, theo build khi leveling, so đồ với build. Phần còn thiếu rõ nhất là những thứ giúp người chơi **không phải alt-tab**. Thứ tự nên làm, theo đánh giá của mình:

1. **Cây passive hiện ngay trên game**, chỉ điểm kế tiếp cần cộng theo guide. Exile UI và Mobalytics đều có. Runeglass đã có dữ liệu guide và cây passive, nhưng cây mới nằm ở cửa sổ chính.
2. **Mức phạt XP và đồng hồ chạy act** trong khung leveling. Cả hai lấy được từ Client.txt mà app đang đọc.
3. **Phím tắt lệnh chat và wiki**, ví dụ F5 về hideout, Alt+W mở wiki. Exiled Exchange 2 và Sidekick đều có. GGG ghi rõ một lệnh chat tính là một hành động.
4. **Tỷ giá từ API Currency Exchange chính thức của GGG.** API này công khai, không cần OAuth, cập nhật mỗi giờ. Mình đã gọi thử và nhận được dữ liệu league Conquerors of Wraeclast.
5. **Regex cho vendor, tablet và relic.** Runeglass mới có cho map và waystone.

Việc lớn hơn, nên để sau: xem giá bảng thưởng Ritual, Well of Souls và Expedition bằng cách đọc màn hình khi bấm phím; mô phỏng craft; lịch sử mua bán.

**Tổng giá trị stash PoE2 chưa làm được bằng API chính thức**, kể cả khi có OAuth, vì API stash của GGG hiện chỉ có cho PoE1.

## Các app đang được dùng nhiều

PoE Overlay II có số lượt tải công khai lớn nhất trong nhóm overlay: 2,45 triệu. Các con số dưới đây khác loại nhau (lượt tải, sao GitHub) nên không so trực tiếp được. Không có thống kê chung về số người đang dùng.

| App | Loại | Game | Độ phổ biến | Bản mới nhất thấy được |
| --- | --- | --- | --- | --- |
| [PoE Overlay II](https://www.overwolf.com/app/kyusung4698-poe_overlay_ii) | Overlay giá, trade, act | PoE2 | 2,45 triệu lượt tải, 4,5/5 | 1.83.0, 22/12/2026 |
| [PoE Overlay](https://www.overwolf.com/app/Kyusung4698-PoE_Overlay) | Overlay giá, trade | PoE1 | 1,03 triệu lượt tải, 4,3/5 | 2.82.0, 22/12/2026 |
| [NeverSink](https://www.pathofexile.com/forum/view-thread/3693141) và [FilterBlade](https://filterblade.xyz) | Loot filter | Cả hai | khoảng 2.900 sao (bản PoE2) | 1.0.1a, 12/2026 |
| [Awakened PoE Trade](https://github.com/SnosMe/awakened-poe-trade) | Overlay giá | PoE1 | 2.600 sao | 3.29.108, 09/09 (\*) |
| [Path of Building PoE2](https://github.com/PathOfBuildingCommunity/PathOfBuilding-PoE2) | Tính build | PoE2 | 2.400 sao | 0.27.0, 20/12/2026 |
| [Exile UI](https://poe2k.com/db/tools/exile-ui) (Lailloken UI) | Overlay đa năng | Cả hai | khoảng 1.450 sao | 1.67.2, 16/12/2026 |
| [Exiled Exchange 2](https://github.com/Kvan7/Exiled-Exchange-2) | Overlay giá | PoE2 | khoảng 1.370 sao | 1.0.104, 18/12/2026 |
| [Sidekick](https://github.com/Sidekick-Poe/Sidekick) | Overlay giá, map | Cả hai | khoảng 530 sao | 2026.12.8, 19/12/2026 |
| [Exile Compass](https://exilecompass.com/) | Overlay leveling | Cả hai | 32.162 lượt tải | 1.7.15, 18/12/2026 |
| [Mobalytics](https://mobalytics.gg/lol/glp/poe2-build-tracker) | Guide, theo dõi build | PoE2 | không công bố | không thấy ngày |
| [poe.ninja](https://poe.ninja/posts/launching-builds) | Web giá, build | Cả hai | không công bố | web, đang chạy |
| [ePOE](https://epoe.io/features) | Overlay đa năng | PoE2 | không công bố | 0.23, không thấy ngày |
| [Xiletrade](https://maxensas.github.io/xiletrade) | Overlay giá | Cả hai | không thấy số | cập nhật 17/12/2026 |

(\*) Trang GitHub mình đọc được là bản lưu ngày 10/11, trước khi PoE1 3.30 ra ngày 13/11. Có thể đã có bản mới hơn.

Trang tổng hợp [poe2k](https://poe2k.com/db/tools/overlays) liệt kê 34 overlay và công cụ xem giá cho PoE2, trong đó 14 cái đã cập nhật cho 1.0. Tài liệu này chỉ đi sâu vào nhóm nổi bật, không phải cả 34.

## Tính năng từng app

### PoE Overlay II và PoE Overlay

Ứng dụng miễn phí có quảng cáo, gói Premium bỏ quảng cáo. Chạy qua Overwolf hoặc bản riêng. Nguồn: [trang chủ](https://poeoverlay.com/), [FAQ](https://www.poeoverlay.com/faq), [lịch sử bản](https://www.poeoverlay.com/changelog/poe-overlay-ii).

- Ước giá đồ rare tức thì bằng mô hình máy học, chỉ ra mod nào kéo giá lên.
- Xem giá thưởng Ritual, Expedition, Well of Souls và Runeshape bằng nhận dạng chữ trên màn hình.
- Campaign Guide đủ 6 act: bước tiếp theo, boss, quest cho điểm passive.
- Chợ trong overlay: tìm đồ, lưu tìm kiếm, lịch sử giá 7 ngày.
- Bảng trade: mời, nhắn, trade, kết thúc; ghi lại thu, chi và lời.
- Ước giá từng món và từng ô stash ở cả hai game; tổng giá trị stash chỉ có ở PoE1.
- Service Board (thuê người giúp boss, trial) và Replay (chỉ bản Overwolf).

### Exiled Exchange 2 và Awakened PoE Trade

Mã nguồn mở. Exiled Exchange 2 là bản cho PoE2, tách ra từ Awakened PoE Trade. Nguồn: [hướng dẫn](https://kvan7.github.io/Exiled-Exchange-2/quick-start), [các bản phát hành](https://github.com/Kvan7/Exiled-Exchange-2/releases).

- Ctrl+D xem giá, bảng mở tới khi người chơi tự đóng; tự gộp mod thành chỉ số tổng như tổng kháng.
- Item Editor: thử giá khi gắn thêm augment hoặc quality trước khi tốn currency.
- [XP Tracker](https://kvan7.github.io/Exiled-Exchange-2/xp-tracker.html): so level với vùng để báo mức phạt kinh nghiệm.
- F5 về hideout, F9 ra màn chọn nhân vật, Alt+W mở wiki, Ctrl+lăn chuột đổi tab stash.
- Lớp widget mở bằng Shift+Space; [đọc chữ trên màn hình](https://kvan7.github.io/Exiled-Exchange-2/ocr-guide) khi bấm phím.

### Exile UI (Lailloken UI)

Mã nguồn mở, viết bằng AutoHotkey, nhiều tính năng nhất trong nhóm miễn phí. Nguồn: [GitHub](https://github.com/Lailloken/Lailloken-UI), [wiki Act-Tracker](https://github.com/Lailloken/Exile-UI/wiki/Act%E2%80%90Tracker).

- Act-Tracker: từng bước theo vùng, tự chuyển trang, đồng hồ từng act, màu báo lệch level.
- Cây passive từ PoB phủ lên cây trong game: xanh là điểm mới, đỏ là điểm phải bỏ.
- Giữ phím trên gem để xem bộ support trong build; bấm nhóm gem để lọc trong bảng cắt gem.
- Act-Decoder: gợi ý bố cục vùng.
- Item-info: tier mod và mức roll. Stash-Ninja: giá phủ lên stash.
- Map-Tracker: ghi map, số lần chết, portal, sự kiện gặp trong map.
- Khác: Sanctum/Sekhema Planner, Rune-Ninja, Statlas, cheat sheet, chuỗi tìm kiếm, ghi chú, clone-frames (sao chép một vùng màn hình ra chỗ khác).

### Sidekick

Mã nguồn mở. Nguồn: [GitHub](https://github.com/Sidekick-Poe/Sidekick), [bài hướng dẫn](https://eloking.com/blog/complete-poe-2-sidekick-guide).

- Xem giá qua trade site.
- Tooltip waystone và boss, đưa mod nguy hiểm lên đầu.
- Tìm đồ trong stash, mở wiki, lệnh hideout, rời party, trả lời whisper.

### Exile Compass

Mã nguồn mở, miễn phí, chỉ đọc Client.txt và không gửi phím vào game. Nguồn: [trang chủ](https://exilecompass.com/), [FAQ](https://exilecompass.com/faq).

- Danh sách act, vùng, mục tiêu tự tiến theo log; theo dõi phần thưởng vĩnh viễn.
- Nhập PoB, pobb.in hoặc file .build.
- Tạo regex, đồng hồ speedrun, hướng dẫn craft từng bước, điều khiển bằng giọng nói, add-on cộng đồng.

### Path of Building PoE2

Chuẩn chung để tính build. Nguồn: [GitHub](https://github.com/PathOfBuildingCommunity/PathOfBuilding-PoE2), [các bản phát hành](https://github.com/PathOfBuildingCommunity/PathOfBuilding-PoE2/releases).

- Tính DPS, phòng thủ, cây passive, gem, đồ và craft đồ thử.
- Nhập nhân vật qua đăng nhập GGG; nút “Buy similar” tìm đồ tương tự trên trade.
- Từ 0.24.0 lấy giá từ API Currency Exchange của GGG thay cho poe.ninja.

### Mobalytics

Theo dõi build có phí, dùng thử 3 ngày. Nguồn: [Build Tracker](https://mobalytics.gg/lol/glp/poe2-build-tracker), [Build Files](https://mobalytics.gg/poe-2/guides/build-files).

- Kết nối tài khoản GGG để biết nhân vật đang ở đâu trong build.
- Chỉ điểm passive kế tiếp, thứ tự gem theo giai đoạn, món đồ nên kiếm tiếp và lý do.
- Tải file .build để xem guide ngay trong Build Planner của game.

### ePOE

Trang app liệt kê 109 tính năng, một phần còn beta. Nguồn: [danh sách tính năng](https://epoe.io/features).

- Giá và trade: bulk, giá trên stash, net worth, báo khi bị hạ giá, lịch sử bán.
- Build: nâng cấp đáng tiền nhất, passive nên cộng tiếp, thử thay gem, kiểm tra sức khoẻ build.
- Craft, Ritual, Well of Souls, Expedition, sửa loot filter, bảng vẽ, hỗ trợ tay cầm.

### Loot filter: NeverSink và FilterBlade

Nguồn: [bài của tác giả](https://www.pathofexile.com/forum/view-thread/3693141), [FilterBlade](https://filterblade.xyz).

- 7 mức lọc, nhiều bộ màu, tuỳ chỉnh màu, âm thanh và danh sách tier.
- Tự chỉnh theo class, mô phỏng đồ rơi, giải thích vì sao một món được tô sáng.
- Đồng bộ thẳng vào tài khoản PoE; tự cập nhật giá là tính năng trả phí qua Patreon.

### Công cụ web

- [poe.ninja](https://poe.ninja/posts/launching-builds): giá currency và unique, thống kê build đang được chơi, trang nhân vật, mã PoB.
- [Craft of Exile](https://www.craftofexile.com/): xác suất và chi phí craft, mô phỏng hàng loạt.
- [poe2.re](https://poe2k.com/db/tools): regex cho vendor, waystone, tablet, relic.
- [Better Trading](https://poexile.com/news/2026-12-07-allie-seven-tools/): tiện ích trình duyệt cho trade site, có thư mục lưu tìm kiếm.
- [Xiletrade](https://maxensas.github.io/xiletrade) là app Windows: đổi số lượng lớn, tìm kiếm trực tiếp chạy nền, quản lý regex.

## So với Runeglass

Phần Runeglass dựa trên mã nguồn nhánh main ngày 23/12/2026. Cột công sức là ước lượng của mình.

### Runeglass chưa có (lúc khảo sát)

| Tính năng | App đang có | Công sức | Ghi chú |
| --- | --- | --- | --- |
| Cây passive phủ trên game, chỉ điểm kế tiếp | Exile UI, Mobalytics | Vừa | Đã có dữ liệu cây và guide |
| Mức phạt XP theo vùng | Exiled Exchange 2, Exile UI | Nhỏ | Client.txt có level nhân vật và level vùng |
| Đồng hồ từng act | Exile UI, Exile Compass, ePOE | Nhỏ | Dùng cùng dữ liệu vào vùng |
| Gợi ý bố cục vùng | Exile UI | Vừa | Cần xin phép hoặc kiểm tra giấy phép ảnh |
| Phím tắt lệnh chat, mở wiki | Exiled Exchange 2, Sidekick, Xiletrade | Nhỏ | Runeglass hiện tự đặt luật không gửi chat, phải sửa COMPLIANCE.md |
| Regex vendor, tablet, relic | poe2.re, Exile Compass, ePOE | Nhỏ đến vừa | Mở rộng bộ regex map |
| Đếm số lần chết mỗi map | Exile UI, dIVa | Nhỏ | Cần kiểm tra dòng log trên máy thật |
| Giá thưởng Ritual, Well of Souls, Expedition | PoE Overlay II, ePOE | Lớn | Cần nhận dạng chữ, chỉ đọc một lần mỗi lần bấm |
| Ước giá rare không cần tìm trade | PoE Overlay II, StashSage | Lớn | Cần dữ liệu bán thật để huấn luyện |
| Mô phỏng và xác suất craft | Craft of Exile, ePOE | Lớn | Có thể mở Craft of Exile trước |
| Đổi currency số lượng lớn | Xiletrade, ePOE | Vừa | Trong game đã có Currency Exchange |
| Lịch sử mua bán, lời lỗ | PoE Overlay II, ePOE | Vừa | Chưa có nguồn tự động đầy đủ, phải nhập một phần |
| Tổng giá trị stash PoE2 | ePOE (một phần) | Bị chặn | API stash của GGG chỉ có PoE1 |

### Runeglass đã có

| Tính năng | App tương đương | Runeglass khác gì |
| --- | --- | --- |
| Xem giá bằng phím tắt | Hầu hết overlay | Kèm giá tham khảo poe.ninja, tier mod |
| Đồ này có hợp build không | ePOE, ExileLens | Chạy động cơ PoB ngay trong app |
| Cố vấn chỉnh build đang chơi | ePOE | Có hoàn tác, tính trên máy |
| Theo guide nhiều giai đoạn | Mobalytics, Exile Compass | Đọc thư mục .build tải về, tự chuyển theo act |
| Theo dõi quest và phần thưởng | PoE Overlay II, Exile Compass | Tự nhận một phần, còn lại đánh dấu tay |
| Loot filter theo giá | FilterBlade (trả phí để tự cập nhật) | Filter riêng cho PoE2, 4 giai đoạn, giá của GGG; tự làm mới khi mở app, miễn phí |
| Content nào kiếm được tiền | Trang hướng dẫn trên web | Cách chơi, vốn và giá phần thưởng của GGG mỗi giờ, xem được trong overlay |
| Cảnh báo mod map, regex waystone | Sidekick, poe2.re | Dùng chung một danh sách mod nguy hiểm |
| Trang nhân vật | poe.ninja | Từ mã PoB người chơi dán vào |
| Cheat sheet, whisper, thống kê map | Exile UI, PoE Overlay II | Gộp trong overlay trung tâm |

## Lấy dữ liệu nhân vật và quy định GGG

Chỉ đọc thông tin nhân vật để hiển thị thì không phải là sửa game, và GGG có cho phép. Điều GGG quy định là **lấy bằng đường nào**: phải qua API có tài liệu, với đăng nhập OAuth của người chơi.

| Cách lấy | App dùng | GGG cho phép? |
| --- | --- | --- |
| OAuth, quyền `account:characters` | [poe.ninja](https://poe.ninja/posts/dawn-of-the-hunt), PoB; [Mobalytics](https://mobalytics.gg/lol/glp/poe2-build-tracker) và [Maxroll](https://maxroll.gg/poe2/news/poe2planner-character-import-feature) cũng cho kết nối tài khoản GGG | Có, API này hỗ trợ PoE2 |
| Người chơi dán mã PoB hoặc file .build | Runeglass, Exile Compass, Exile UI | Không gọi máy chủ GGG |
| Đọc Client.txt | Runeglass, Exile UI, Exile Compass, ePOE | Có, nếu người chơi biết. Chỉ có level, vùng, vài sự kiện |
| Lấy nhân vật từ poe.ninja | ePOE | poe.ninja ghi API build [không dành cho bên thứ ba](https://poe.ninja/docs/api) |
| Endpoint web không có tài liệu | Không khuyến nghị | Không, GGG dẫn điều 7i |
| Đọc bộ nhớ hoặc file game | Không app nào ở trên nhận là có | Không, GGG ghi sẽ khoá tài khoản |

Runeglass đang kẹt ở một chỗ: [trang developer của GGG](https://www.pathofexile.com/developer/docs) vẫn ghi “We are currently unable to process new applications” khi kiểm tra ngày 23/12/2026. Các app đã có quyền từ trước vẫn dùng được, app mới thì chưa đăng ký được.

### Quy định ảnh hưởng tới tính năng mới

- Mỗi lần bấm phím chỉ được làm một hành động trong game. Gửi một tin nhắn hoặc lệnh chat tính là một hành động.
- Đọc màn hình hoặc clipboard chỉ một lần cho mỗi lần bấm.
- Không tự gửi phím theo hẹn giờ, theo thay đổi file hay theo nội dung màn hình.

Một app khác làm được không có nghĩa là GGG đã duyệt. Tác giả [Exile UI](https://github.com/Lailloken/Lailloken-UI) và [Exiled Exchange 2](https://kvan7.github.io/Exiled-Exchange-2/faq) đều nói rõ app của họ không được GGG phê duyệt.

## Nguồn và giới hạn

Tính năng lấy từ trang giới thiệu, tài liệu và lịch sử bản của từng app. Mình chưa cài và chạy thử app nào.

- Phiên bản và ngày cập nhật: [ARPG Hub](https://arpghub.gg/poe2), [poe2k](https://poe2k.com/db/tools), [Overwolf](https://www.overwolf.com/app/kyusung4698-poe_overlay_ii).
- Danh sách app: [poe2db](https://poe2db.tw/tr/Tools), [poedb](https://poedb.tw/us/Tools), [PoExile](https://poexile.com/news/2026-12-07-allie-seven-tools/).
- Quy định và API: [chính sách](https://www.pathofexile.com/developer/docs), [danh sách API](https://www.pathofexile.com/developer/docs/reference), [điều khoản sử dụng](https://www.pathofexile.com/legal/terms-of-use-and-privacy-policy).
- Sao GitHub của NeverSink, Exile UI, Exiled Exchange 2 và Sidekick lấy theo số trên poe2k, làm tròn.
- Trang tải app desktop của Mobalytics không mở được, nên phần Mobalytics chỉ gồm Build Tracker và Build Files.
- Một số trang là bản lưu cũ vài tuần, nên tính năng rất mới có thể bị sót.
