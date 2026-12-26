# Quy tắc cho người và Claude sửa Runeglass

Chủ dự án yêu cầu (2026-12-24): các phần của app phải đồng bộ. Đổi một phần thì sửa luôn mọi phần liên quan trong cùng PR, và bỏ phần dư thừa.

## Mỗi thứ chỉ có một nguồn

| Thứ | Nguồn duy nhất | Nơi dùng |
| --- | --- | --- |
| "Build đang theo" (guide đã nhập, build app dựng, hoặc không theo gì) | `Follow` trong `apps/desktop/src-tauri/src/guide.rs`, chọn bằng `FollowPick.vue`. `GuideState.book` và `plan` chỉ có giá trị khi đang theo cái đó; đưa về dạng chung bằng `crates/buildgen/src/dest.rs` | Khung leveling, cây passive, hub, Cố vấn, "Hợp build?" |
| Hướng build đang chơi (mục tiêu, hệ, kiểu, đánh) | `Settings.build_aim` (`Aim` trong `crates/pobengine/src/advise.rs`), chọn ở thẻ Cố vấn | Cố vấn, "Hợp build?" (Ctrl+D), đồ đang tìm |
| Cách chấm build và món đồ | `objective` và `AIM` trong `crates/pobengine/lua/runeglass_pob.lua`; build của người chơi mở qua `with_player_build` | Cố vấn, "Hợp build?", dựng build |
| Skill hoạt động thế nào (đòn nào nối đòn nào, vụ nổ đi kèm, phần cần điều kiện) và sát thương cả vòng đánh | Bảng `CYCLES` trong `crates/pobengine/lua/cycles.lua`, tính bằng `CYCLE` trong `runeglass_pob.lua`; hiện bằng `CycleNote.vue` | Cố vấn, "Hợp build?", dựng build |
| Đồ nên tìm cho build đang chơi | `gear_wants.json` (`engine::wants`) | Cố vấn, "Hợp build?" |
| Jewel và rune: ngưỡng, ổ jewel, luật gắn rune | `SOCKET` trong `runeglass_pob.lua` | Cố vấn, "Hợp build?" |
| Vùng ảnh hưởng, số quái trúng mỗi đòn | `AIM.area`, `AIM.targets` trong `runeglass_pob.lua` | Cố vấn, "Hợp build?" |
| Dòng chỉ có tác dụng với quái Rare và Unique không tính vào dọn quái | `PACK` trong `runeglass_pob.lua` | Cố vấn, "Hợp build?" |
| Đánh đổi và thứ build đang dựa vào | `TRADE` trong `runeglass_pob.lua` | Cố vấn |
| Thứ không chạy hoặc chống nhau trong build, ổ rune trống; notable PoB không đọc được thì giữ | `CHECK`, `unmeasured_node`, `without_dormant` trong `runeglass_pob.lua` | Cố vấn |
| Notable gắn lên dây chuyền (anoint), dây mới giữ notable cũ | `INSTIL` trong `runeglass_pob.lua` | Cố vấn, "Hợp build?" |
| Spirit còn trống: giá trị và skill dùng được | `spare_spirit`, `CHECK.spare` trong `runeglass_pob.lua` | Cố vấn, "Hợp build?" |
| Đòn Ambush, Darkness, Shade lặp lại đòn, nguồn Engulfed (PoB không tính): cách đọc dòng, sát thương, bao lâu một lần | `AMBUSH` trong `runeglass_pob.lua`, hiện bằng `CycleNote.vue`; bộ dựng build chọn skill đi kèm bằng `KIT.partners` | Cố vấn, "Hợp build?", dựng build |
| Dòng của skill và Ascendancy mà cả PoB lẫn app chưa tính | `CODEX.uncounted` trong `runeglass_pob.lua`, lọc bằng `codex::matters` | Cố vấn |
| Unique đáng thử cho một ô | `unique_tips` trong `runeglass_pob.lua` | Cố vấn, dựng build |
| Flask và charm: quy tắc chấm, mức cần của từng charm (PoB không đo được) | `FLASK` trong `runeglass_pob.lua`; lý do viết ra chữ bằng `flaskWhy` trong `buildAim.ts` | Cố vấn, "Hợp build?" |
| Mọi yếu tố của game và nghĩa từng dòng chỉ số (tra ở đây, không dựa vào trí nhớ) | `crates/buildgen/data/codex/`, đọc dòng bằng `crates/buildgen/src/codex.rs`; cách dùng và cập nhật: `docs/GAME_CODEX.md` | Cố vấn |
| Hai support có thay nhau được không | `ROLE` trong `runeglass_pob.lua`, theo công dụng trong từ điển | Cố vấn |
| Craft tiếp một món: đếm affix, dòng đáng thêm, essence | `CRAFT` trong `runeglass_pob.lua` | "Hợp build?" |
| Jewel, rune, anoint, flask và charm của build app dựng | `KIT` trong `runeglass_pob.lua` (chấm bằng `SOCKET`, `INSTIL`, `FLASK`), lưu ở `kit` trong `poe2_lab.json` | Tab Tạo build, Build Planner, mã PoB |
| Dựng build đầy đủ, điểm xuất phát được thử; chọn skill nào cho danh sách | `build`, `starts` trong `crates/pobengine/src/lab.rs`; `choose_all` trong `crates/buildgen/src/lab.rs` | Danh sách build có sẵn, danh mục, tab Tạo build |
| Bài học từ các build đã dựng: thứ nào đáng đo trước khi dựng build cho một skill | `recall` trong `crates/buildgen/src/recall.rs`, rút từ `poe2_lab.json`; `LEARN` trong `runeglass_pob.lua` dùng nó, PoB vẫn chấm | Danh sách build có sẵn, danh mục, tab Tạo build |
| Dựng lại kho build định kỳ, luật giữ bản mạnh hơn | `.github/workflows/lab.yml`, `merge` trong `crates/pobengine/examples/lab.rs`, tóm tắt bằng `tools/datapack/lab_summary.py` | PR trên nhánh `lab/auto` |
| Lối chơi của build app dựng (đánh boss, dọn quái, trâu, đồ rẻ): cách chấm và mức đồ | `Play` trong `crates/buildgen/src/lab.rs`, `GEAR` trong `runeglass_pob.lua` | Danh sách build có sẵn, tab Tạo build |
| Tên ô đồ | `scSlots` trong `i18n.ts`, đọc qua `gearSlot` trong `buildAim.ts` | Cố vấn, thẻ đồ, Ctrl+D, trang nhân vật |
| Dòng đồ thế nào là đủ | `ENOUGH`, `coverage`, `open_tries` trong `crates/trade/src/shopping.rs` | Nút Mở trên trade, tra giá, "Hợp build?" |
| Dòng nào đáng tiền, dòng nào là rác, món có đáng tra giá không (chuyện bán, không phải chuyện mặc) | `crates/trade/data/line_worth.json`, tính bằng `worth` trong `crates/trade/src/worth.rs` | Bảng giá Ctrl+D, dòng chọn sẵn khi tìm giá |
| Tìm giá một món: lọc theo gì, nới dòng nào trước, loại món đang bán, giá ước lượng | `default_filters`, `price_tries`, `relax`, `build_search` trong `crates/trade/src/query.rs`; `STATUS` trong `lib.rs`; `estimate` trong `shopping.rs` | Bảng giá Ctrl+D, nút Trade, tra giá đồ của build |
| Loot filter riêng (PoE2): giai đoạn theo khu, độ gắt, màu, món nào hiện hay ẩn | `crates/trade/src/loot.rs`, giai đoạn ở `Stage` trong `filter.rs`, base đồ ở `crates/trade/data/poe2_loot.json` (dựng bằng `tools/datapack/loot.py`); chọn ở `LootFilter.vue` | Tab Giá → Loot filter, tự tạo lại khi mở app |
| Content endgame: cách chơi, vốn, món bán, chìa khoá boss, chuẩn bị (Atlas skill, Atlas Master, Tablet, Waystone, nhân vật) | `crates/trade/data/poe2_content.json`, giá ghép bằng `crates/trade/src/content.rs`; hiện bằng `ContentGuide.vue`, danh sách node bằng `NodePath.vue`; sửa theo bản vá: `docs/CONTENT_GUIDE.md` | Tab Map → Kiếm tiền, overlay trung tâm |
| Thẻ đồ cần tìm | `GearList.vue` | Tab Build, tab Tạo build |
| Chữ về hướng và thay đổi chỉ số | `apps/desktop/src/buildAim.ts` | `Advisor.vue`, `Overlay.vue` |
| Màn hình con của từng tab ở cửa sổ chính | `views` trong `App.vue`; mỗi màn hình một việc, giải thích dài để trong `Hint.vue` | Cửa sổ chính |
| Icon, cách viết giá (`fmtPrice`; giá theo divine: `fmtDiv`) | `Icon.vue`, `money.ts` | Mọi cửa sổ |
| Danh mục hướng build | `crates/buildgen/data/poe2_archetypes.json`, sửa xong chạy `tools/archetypes_doc.py` | Cố vấn, tab Tạo build, docs |

Không tạo cách tính hoặc bộ chọn thứ hai cho thứ đã có trong bảng. Có nguồn chung mới thì thêm một dòng.

## Trước khi xong một thay đổi

1. Tìm mọi nơi dùng thứ vừa đổi (`grep` tên hàm, lệnh, chữ dịch, tên file dữ liệu) ở mọi cửa sổ: chính, overlay, hub, dock, guide, tree.
2. Lệnh Tauri mới: khai báo ở `invoke_handler`, `build.rs` và `capabilities/<cửa sổ>.json`.
3. Bỏ thứ không còn ai dùng: lệnh, hàm Lua, chữ dịch, kiểu TypeScript, file kiểm tra trong `docs/`. Không xoá dữ liệu người dùng đã lưu.
4. Cả tiếng Việt lẫn tiếng Anh, cập nhật `docs/` liên quan.
5. App không cho điểm build. Mỗi món đồ chỉ có một kết luận, lấy từ số đo của PoB (riêng flask và charm theo quy tắc `FLASK`, và app nói rõ điều đó); dòng guide cần chỉ là dấu đi kèm. Kết luận "Đáng giữ / Nên tra giá thử / Thường là rác" chỉ nói về bán; món hợp build thì "Hợp build?" thắng (ghi "Giữ để mặc").

Kiểm tự động: `apps/desktop/src-tauri/tests/commands.rs` (lệnh và chữ dịch không thiếu, không thừa; giao diện không đọc trường mà Rust không gửi), test trong `crates/pobengine/src/worker.rs` (lệnh PoB, hàm Lua và nơi gọi khớp nhau). Cần PoB trên máy: `cargo run --release -p runeglass-pobengine --example fit -- <thư mục engine> <build.xml>` đưa từng món Cố vấn đề nghị qua "Hợp build?" và báo nếu hai bên lệch.
