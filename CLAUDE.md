# Quy tắc cho người và Claude sửa Runeglass

Chủ dự án yêu cầu (2026-12-24): các phần của app phải đồng bộ. Đổi một phần thì sửa luôn mọi phần liên quan trong cùng PR, và bỏ phần dư thừa.

## Kiến thức game: tra trước, không đoán

Hieu yêu cầu (2026-12-27): app luôn đọc tài liệu game, và tài liệu phải theo kịp bản game. Mỗi phiên Claude bắt đầu lại từ đầu, không nhớ phiên
trước, nên quy tắc nằm ở đây và được `tools/knowledge/check.py` kiểm trong CI.

1. **Đọc `docs/GAME_CODEX.md` trước** khi viết, sửa hoặc trả lời bất cứ điều gì về luật, số, đồ, skill, quái của PoE2. Bảng "Hỏi gì thì mở file nào" ở đó
   chỉ tới file trong từ điển hoặc `docs/game/`. Tra một tên hay mã cụ thể bằng `python3 -I tools/knowledge/look.py "<tên>"` trước khi viết về nó. **Không dùng trí nhớ** về Path of Exile: trí nhớ hay lẫn PoE1 và bản cũ.
2. **Không có trong tài liệu thì không đoán.** Tìm nguồn, thêm vào tài liệu kèm nguồn, rồi mới dùng. Không tìm được thì app ghi "chưa có dữ liệu".
3. **Số mới trong code phải nói ở đâu ra**, bằng ghi chú cạnh nó: `nguồn: <file>`, `giả định: <id>` (id nằm ở `assumptions` trong
   `tools/knowledge/sources.json`, kèm lý do; người chơi phải thấy đó là giả định nếu nó đổi kết luận) hoặc `mức app chọn: <lý do>`.
4. **Mỗi file dữ liệu có một dòng trong `tools/knowledge/sources.json`**: nguồn, mức tin, cách cập nhật. Mức tin: `game`, `pob`, `community`, `inferred`,
   `app`. Hai nguồn khác nhau thì tin theo thứ tự: đo trong game, file game, PoB, cộng đồng, suy luận; ghi lại chỗ khác nhau.
5. **Mô tả PR có dòng `Đã tra:`** kể tên file đã đọc. PR không đụng luật game thì ghi `Đã tra: không liên quan: <lý do>`.
6. **Bản game mới thì cập nhật tài liệu trước, làm tính năng sau.** File chép từ game tự cập nhật qua PR của workflow. File làm tay thì soát lại, sửa,
   rồi đổi `checked` thành bản game đó; chưa soát thì CI báo đỏ. Không đổi `checked` khi chưa đọc lại.
7. **Dữ liệu thay nguyên file hoặc nguyên nhóm**, dựng bằng script. Không sửa tay từng mục trong file tự dựng, vì lần dựng sau sẽ mất và dễ sót.
8. Repo này công khai: không đưa vào dữ liệu của trang cộng đồng chưa rõ quyền dùng lại (danh sách ở `docs/GAME_CODEX.md`).

Không tắt, nới hay lách bước kiểm này để CI xanh. Quy tắc sai thì sửa quy tắc và nói rõ trong PR.

## Mỗi thứ chỉ có một nguồn

| Thứ | Nguồn duy nhất | Nơi dùng |
| --- | --- | --- |
| "Build đang theo" (guide đã nhập, build app dựng, hoặc không theo gì) | `Follow` trong `apps/desktop/src-tauri/src/guide.rs`, chọn bằng `FollowPick.vue`. `GuideState.book` và `plan` chỉ có giá trị khi đang theo cái đó; đưa về dạng chung bằng `crates/buildgen/src/dest.rs` | Khung leveling, cây passive, hub, Cố vấn, "Hợp build?" |
| Hướng build đang chơi (mục tiêu, hệ, kiểu, đánh) | `Settings.build_aim` (`Aim` trong `crates/pobengine/src/advise.rs`), chọn ở thẻ Cố vấn | Cố vấn, "Hợp build?" (Ctrl+D), đồ đang tìm |
| Đang đánh boss nào, lấy kháng nào để tính | `Settings.build_aim.boss` (`Aim::enemy` trong `advise.rs`), số từ `bosses.json` qua `codex::bosses`; luật ở `ASSUME.enemy_resist` trong `runeglass_pob.lua` | Cố vấn, "Hợp build?", đồ đang tìm, DPS ở trang nhân vật |
| Thay đổi nào được khuyên, thay đổi nào là đánh đổi: ba kết quả tăng rõ từ mức nào, được giảm tối đa bao nhiêu, điều kiện cứng | `JUDGE` trong `crates/pobengine/lua/runeglass_pob.lua`, gửi ra bằng `Call` trong `advise.rs`; kiểm với PoB thật bằng `crates/pobengine/examples/judge.rs`. Không dùng điểm gộp để quyết định câu khuyên | Cố vấn, "Hợp build?" |
| Vì sao khuyên và tin tới đâu: dòng nào tạo ra thay đổi, dòng nào chưa tính, thử lại ở mức thấp và cao của giả định nào | `TRUST` trong `runeglass_pob.lua` đo và ghi chú, không đổi câu khuyên; mức tin do `Reason::settle` trong `crates/pobengine/src/reason.rs`; khoảng thử ghi ở `range` trong `tools/knowledge/sources.json`; hiện bằng `WhyNote.vue`, chữ ở `whyNames`, `whyFlips` trong `buildAim.ts`; kiểm với PoB thật bằng `crates/pobengine/examples/trust.rs`. Mốc của luật chỉ đặt qua `JUDGE.anchor` và `JUDGE.accept`, để mốc ở các mức thử đi theo. Dòng chưa tính nào là mặt trái: `codex::drawback`, luật ở `downside` trong `purposes.json` | Cố vấn, "Hợp build?" |
| Chỗ yếu của build: chỉ gọi là yếu khi mốc là luật của game; kháng Chaos và hệ chịu đòn thấp nhất chưa có mốc có nguồn nên chỉ nêu số | `findings` trong `crates/buildscore/src/lib.rs`; hai số chỉ nêu lấy từ `RESULT` và số của PoB, hiện ở `numbers` trong `Advisor.vue`. `benchmarks.json` không còn ai đọc trong bản này, nhưng app đã cài vẫn tải: không xoá, không đổi cấu trúc | Cố vấn |
| Điểm gộp để dò và xếp thứ tự (ở phòng thử build thì cũng để chọn từng support, node, món đồ trong một lượt dựng) | `objective` và `AIM` trong `crates/pobengine/lua/runeglass_pob.lua`; build của người chơi mở qua `with_player_build` | Cố vấn, "Hợp build?", dựng build |
| Bản dựng nào được giữ cho một chỗ trong kho (các điểm xuất phát, bản cũ và bản mới khi gộp): cùng ba kết quả và luật của Cố vấn, còn ngang thì theo lối chơi | `JUDGE.pick` trong `runeglass_pob.lua`, gọi qua `lab::pick` trong `crates/pobengine/src/lab.rs`; `Play::strength` chỉ xếp thứ tự. Không so bằng EHP; kiểm với PoB thật bằng `crates/pobengine/examples/usage.rs` | Danh sách build có sẵn, tab Tạo build |
| Support thêm điều kiện dùng vào skill (Hit and Run, Dauntless, Glory, Cadence...): viên nào, PoB tính như đánh liên tục | `USAGE` trong `runeglass_pob.lua`; là điều kiện cứng `usage` của `JUDGE.broken` nên chỉ nằm ở Đánh đổi, phòng thử build đo khi tháo ra; hiện bằng `AssumeNote.vue` | Cố vấn, "Hợp build?", dựng build |
| Ba kết quả của build (DPS lên boss, đòn lớn nhất chịu được, bầy mỗi phút), cùng né, chặn, EHP: số để hiện ra, không nhân trọng số chấm điểm | `RESULT` trong `runeglass_pob.lua`, gửi ra bằng `Outcome` trong `advise.rs`; hiện bằng `ResultDelta.vue`, chữ ở `resultRows` và `resultAside` trong `buildAim.ts`; kiểm với PoB thật bằng `crates/pobengine/examples/results.rs`. Không hiện số của `AIM.damage`, `defence_score` | Cố vấn, "Hợp build?" |
| Skill hoạt động thế nào (đòn nào nối đòn nào, vụ nổ đi kèm, phần cần điều kiện) và sát thương cả vòng đánh | Bảng `CYCLES` trong `crates/pobengine/lua/cycles.lua`, tính bằng `CYCLE` trong `runeglass_pob.lua`; hiện bằng `CycleNote.vue` | Cố vấn, "Hợp build?", dựng build |
| Đồ nên tìm cho build đang chơi | `gear_wants.json` (`engine::wants`) | Cố vấn, "Hợp build?" |
| Cố vấn dừng khi nào: thử hết từng bước, mức trần thời gian, bước chưa tìm hết | `LIMIT` trong `runeglass_pob.lua`, mức trần `ADVISE_SECONDS` trong `engine.rs`; hiện bằng `Advice::cut`. Không chia giờ cho từng bước; kiểm với PoB thật bằng `crates/pobengine/examples/complete.rs` | Cố vấn |
| Phòng thử build: aura và skill phụ phải tăng điểm bao nhiêu mới lấy (build của người chơi theo `JUDGE.UP`) | `LEAST` trong `runeglass_pob.lua` | Dựng build |
| Việc nào chạy ở Path of Building nào: việc lâu (Cố vấn, dựng build) giữ PoB chính, Ctrl+D lúc đó dùng PoB thứ hai | `EngineSlot::take`, `with_engine`, `with_engine_long` trong `apps/desktop/src-tauri/src/engine.rs` | Mọi lệnh gọi PoB |
| Jewel và rune: ngưỡng, ổ jewel, luật gắn rune | `SOCKET` trong `runeglass_pob.lua` | Cố vấn, "Hợp build?" |
| Vùng ảnh hưởng, số quái trúng mỗi đòn | `AIM.area`, `AIM.targets` trong `runeglass_pob.lua` | Cố vấn, "Hợp build?" |
| Dòng chỉ có tác dụng với quái Rare và Unique không tính vào dọn quái | `PACK` trong `runeglass_pob.lua` | Cố vấn, "Hợp build?" |
| Đánh đổi và thứ build đang dựa vào | `TRADE` trong `runeglass_pob.lua` | Cố vấn |
| Thứ không chạy hoặc chống nhau trong build, ổ rune trống; notable PoB không đọc được thì giữ | `CHECK`, `unmeasured_node`, `without_dormant` trong `runeglass_pob.lua` | Cố vấn |
| Notable gắn lên dây chuyền (anoint), dây mới giữ notable cũ | `INSTIL` trong `runeglass_pob.lua` | Cố vấn, "Hợp build?" |
| Spirit còn trống: giá trị và skill dùng được | `spare_spirit`, `CHECK.spare` trong `runeglass_pob.lua` | Cố vấn, "Hợp build?" |
| Đòn Ambush, Darkness, Shade lặp lại đòn, Eclipse, nguồn Engulfed (PoB không tính): cách đọc dòng, sát thương, bao lâu một lần | `AMBUSH` trong `runeglass_pob.lua`, hiện bằng `CycleNote.vue`; bộ dựng build chọn skill đi kèm bằng `KIT.partners` | Cố vấn, "Hợp build?", dựng build |
| Mana và Life mỗi giây từ flask đang đeo, độ dài một trận, uống được mấy lần | `DRINK` trong `runeglass_pob.lua` (`DRINK.FIGHT` là độ dài trận duy nhất; `FLASK` cũng dùng); giao diện nhận `each`, `uses`, `fight` trong `Upkeep`, viết ra chữ bằng `flaskText` trong `buildAim.ts`; kiểm với PoB thật bằng `crates/pobengine/examples/flask.rs` | Cố vấn, "Hợp build?", dựng build |
| Đủ hay thiếu Mana: hai mức không uống flask và uống đều | `MANA` trong `runeglass_pob.lua`; Rust và giao diện chỉ nhận kết quả (`Upkeep` trong `crates/buildscore`), không tính lại. Mana còn đầy hay đã cạn lúc ăn đòn: `MANA.install`; build thiếu Mana thì thứ chỉ có lợi nhờ Mana đỡ đòn là đánh đổi, luật ở `JUDGE.dried` | Cố vấn (điểm, "Chỗ yếu"), "Hợp build?", dựng build |
| Life mất khi đánh (Blood Magic, Lifetap, Tukohama's Brew...): tốn so với hồi ở hai mức flask Life, và phần thời gian đánh được khi tính cả Mana lẫn Life | `LIFE` trong `runeglass_pob.lua` (`LIFE.sustain`), Rust đọc kết quả qua `Upkeep` và `lab::uptime`; hiện bằng `AssumeNote.vue`, `ResultDelta.vue`; kiểm với PoB thật bằng `crates/pobengine/examples/life.rs` | Cố vấn, "Hợp build?", dựng build |
| Câu khuyên dựa vào flask đang chạy hoặc trạng thái chỉ do ô tích trong PoB (Ignite, Chill... mà build không chắc tự gây) | `MANA.ticks`, `TRUST.STATES`, `TRUST.ticked` trong `runeglass_pob.lua`; hiện bằng `WhyNote.vue` | Cố vấn, "Hợp build?" |
| Dòng "if Empowered" khi Empowered chỉ đến theo nhịp (Ancestral Call, Fist of War, Ancestral Empowerment): tính theo tỉ lệ đòn thật | `EMPOWER` trong `runeglass_pob.lua`, sửa ngay trong phép tính của PoB; hiện bằng `AssumeNote.vue`; kiểm với PoB thật bằng `crates/pobengine/examples/empowered.rs` | Mọi số đo của PoB trong app |
| Inexorable Critical: bao lâu mới chí mạng một lần, và tăng được bao nhiêu tỉ lệ chí mạng (PoB coi như đã 10 giây) | `INEXORABLE` trong `runeglass_pob.lua`, sửa ngay trong phép tính của PoB; hiện bằng `AssumeNote.vue`; kiểm với PoB thật bằng `crates/pobengine/examples/crit.rs` | Mọi số đo của PoB trong app |
| Vì sao một support của guide chưa gắn được (chưa đủ level, cùng Category, hết ô) | `DEST.supports`, `DEST.why_not` trong `runeglass_pob.lua` | Cố vấn |
| Giả định trong số đo vì chưa đo được trong game (độ dài trận và uống flask đều, kháng của boss, Darkness đầy khi đánh Ambush, số Purple Flame, số Shade lặp lại đòn, Shadowstep vào Stealth) | `ASSUME` trong `runeglass_pob.lua` (độ dài trận ở `DRINK`), hiện bằng `AssumeNote.vue`; có số đo từ game thì sửa ở đây | Cố vấn, "Hợp build?", tab Tạo build |
| Dòng của mọi skill đang bật và của Ascendancy mà cả PoB lẫn app chưa tính | `CODEX.uncounted` trong `runeglass_pob.lua`, lọc bằng `codex::matters` | Cố vấn |
| Unique đáng thử cho một ô | `unique_tips` trong `runeglass_pob.lua` | Cố vấn, dựng build |
| Flask và charm: quy tắc chấm, mức cần của từng charm (PoB không đo được) | `FLASK` trong `runeglass_pob.lua`; lý do viết ra chữ bằng `flaskWhy` trong `buildAim.ts` | Cố vấn, "Hợp build?" |
| Mọi yếu tố của game, luật của từng từ khoá, dòng Waystone, quái, boss và nghĩa từng dòng chỉ số (tra ở đây, không dựa vào trí nhớ) | `crates/buildgen/data/codex/`, đọc dòng bằng `crates/buildgen/src/codex.rs`; phần ngoài PoB dựng bằng `tools/datapack/world.py` và `bosses.py`; cách dùng và cập nhật: `docs/GAME_CODEX.md` | Cố vấn |
| Mục nào nối với mục nào (support gắn vào skill nào, từ khoá nằm ở đâu, đồ cho skill gì) | `codex/links.json`, dựng bằng `tools/knowledge/links.py`, tra bằng `tools/knowledge/look.py` | Người và Claude sửa app, CI (`knowledge.yml`) |
| Nguồn, mức tin và bản game đã soát của từng file dữ liệu; các số giả định trong code | `tools/knowledge/sources.json`, kiểm bằng `tools/knowledge/check.py` | CI (`knowledge.yml`), nội dung PR của `Codex` và `Data pack` |
| Cơ chế class, công thức, luật ghép support, quy trình craft viết thành trang | `docs/game/`; công thức và ví dụ để kiểm: `codex/formulas.json`; luật từng currency: `codex/crafting.json` | Người và Claude sửa app |
| Support có gắn được vào skill không khi app khuyên dùng (loại skill và chữ trên gem) | `can_support` trong `runeglass_pob.lua` | Cố vấn, dựng build |
| Hai support có gắn chung một skill được không (Category) | `family` trong `supports.json`: Rust đọc qua `codex::clash`, Lua đọc cùng dữ liệu đó từ PoB qua `FAMILY` trong `runeglass_pob.lua`; kiểm với PoB thật bằng `crates/pobengine/examples/supports.rs` | Cố vấn, dựng build, danh sách build có sẵn |
| Hai support có thay nhau được không | `ROLE` trong `runeglass_pob.lua`, theo công dụng trong từ điển | Cố vấn |
| Mức phạt kháng Fire, Cold, Lightning của người chơi theo level khu | `ASSUME.PENALTY` trong `runeglass_pob.lua`, số từ `formulas.json`; đặt vào PoB lúc tính trong `ASSUME.install`, hiện bằng `AssumeNote.vue` | Cố vấn, "Hợp build?", trang nhân vật, tab Tạo build |
| Craft tiếp một món: đếm affix, số chỗ và dòng Crafted được mang, dòng đáng thêm, essence | `CRAFT` trong `runeglass_pob.lua` | "Hợp build?" |
| Jewel, rune, anoint, flask và charm của build app dựng | `KIT` trong `runeglass_pob.lua` (chấm bằng `SOCKET`, `INSTIL`, `FLASK`), lưu ở `kit` trong `poe2_lab.json` | Tab Tạo build, Build Planner, mã PoB |
| Dựng build đầy đủ, điểm xuất phát được thử; chọn skill nào cho danh sách | `build`, `starts` trong `crates/pobengine/src/lab.rs`; `choose_all` trong `crates/buildgen/src/lab.rs` | Danh sách build có sẵn, danh mục, tab Tạo build |
| Bài học từ các build đã dựng: thứ nào đáng đo trước khi dựng build cho một skill | `recall` trong `crates/buildgen/src/recall.rs`, rút từ `poe2_lab.json`; `LEARN` trong `runeglass_pob.lua` dùng nó, PoB vẫn chấm | Danh sách build có sẵn, danh mục, tab Tạo build |
| Đo lại số của kho build khi cách tính đổi, không đổi build | `renumber` trong `crates/pobengine/src/lab.rs`, chạy bằng `lab numbers` | `poe2_lab.json` |
| Dựng lại kho build định kỳ, luật giữ bản mạnh hơn | `.github/workflows/lab.yml`, `merge` trong `crates/pobengine/examples/lab.rs`, điều kiện vào danh sách ở `Entry::flaw` trong `crates/buildgen/src/lab.rs`, tóm tắt bằng `tools/datapack/lab_summary.py` | PR trên nhánh `lab/auto` |
| Lối chơi của build app dựng (đánh boss, dọn quái, trâu, đồ rẻ): cách chấm và mức đồ | `Play` trong `crates/buildgen/src/lab.rs`, `GEAR` trong `runeglass_pob.lua` | Danh sách build có sẵn, tab Tạo build |
| Tên ô đồ | `scSlots` trong `i18n.ts`, đọc qua `gearSlot` trong `buildAim.ts` | Cố vấn, thẻ đồ, Ctrl+D, trang nhân vật |
| Dòng đồ thế nào là đủ | `ENOUGH`, `coverage`, `open_tries` trong `crates/trade/src/shopping.rs` | Nút Mở trên trade, tra giá, "Hợp build?" |
| Dòng nào đáng tiền, dòng nào là rác, món có đáng tra giá không (chuyện bán, không phải chuyện mặc) | `crates/trade/data/line_worth.json`, tính bằng `worth` trong `crates/trade/src/worth.rs` | Bảng giá Ctrl+D, dòng chọn sẵn khi tìm giá |
| Tìm giá một món: lọc theo gì, nới dòng nào trước, loại món đang bán, giá ước lượng | `default_filters`, `price_tries`, `relax`, `build_search` trong `crates/trade/src/query.rs`; `STATUS` trong `lib.rs`; `estimate` trong `shopping.rs` | Bảng giá Ctrl+D, nút Trade, tra giá đồ của build |
| Loot filter riêng (PoE2): giai đoạn theo khu, độ gắt, màu, món nào hiện hay ẩn | `crates/trade/src/loot.rs`, giai đoạn ở `Stage` trong `filter.rs`, base đồ ở `crates/trade/data/poe2_loot.json` (dựng bằng `tools/datapack/loot.py`); chọn ở `LootFilter.vue` | Tab Giá → Loot filter, tự tạo lại khi mở app |
| Thẻ đồ cần tìm | `GearList.vue` | Tab Build, tab Tạo build |
| Chữ về hướng và thay đổi chỉ số | `apps/desktop/src/buildAim.ts` | `Advisor.vue`, `Overlay.vue` |
| Màn hình con của từng tab ở cửa sổ chính | `views` trong `App.vue`; mỗi màn hình một việc, giải thích dài để trong `Hint.vue` | Cửa sổ chính |
| Icon, cách viết giá | `Icon.vue`, `money.ts` | Mọi cửa sổ |
| Danh mục hướng build | `crates/buildgen/data/poe2_archetypes.json`, sửa xong chạy `tools/archetypes_doc.py` | Cố vấn, tab Tạo build, docs |

Không tạo cách tính hoặc bộ chọn thứ hai cho thứ đã có trong bảng. Có nguồn chung mới thì thêm một dòng.

## Trước khi xong một thay đổi

1. Tìm mọi nơi dùng thứ vừa đổi (`grep` tên hàm, lệnh, chữ dịch, tên file dữ liệu) ở mọi cửa sổ: chính, overlay, hub, dock, guide, tree.
2. Lệnh Tauri mới: khai báo ở `invoke_handler`, `build.rs` và `capabilities/<cửa sổ>.json`.
3. Bỏ thứ không còn ai dùng: lệnh, hàm Lua, chữ dịch, kiểu TypeScript, file kiểm tra trong `docs/`. Không xoá dữ liệu người dùng đã lưu.
4. Cả tiếng Việt lẫn tiếng Anh, cập nhật `docs/` liên quan.
5. App không cho điểm build. Mỗi món đồ chỉ có một kết luận, lấy từ số đo của PoB (riêng flask và charm theo quy tắc `FLASK`, và app nói rõ điều đó); dòng guide cần chỉ là dấu đi kèm. Kết luận "Đáng giữ / Nên tra giá thử / Thường là rác" chỉ nói về bán; món hợp build thì "Hợp build?" thắng (ghi "Giữ để mặc").

Kiểm tự động: `apps/desktop/src-tauri/tests/commands.rs` (lệnh và chữ dịch không thiếu, không thừa; giao diện không đọc trường mà Rust không gửi; loại chỗ yếu nào cũng có câu chữ), `tools/knowledge/check.py` (tài liệu game có nguồn, theo kịp bản game, số mới có chỗ dựa), `crates/pobengine/lua/tests/formulas.lua` (công thức và luật trong Lua không cần PoB: Eclipse, Darkness, nhịp Ambush, dòng cho Rage, Purple Flame, Shade, chọn skill vào Stealth, luật chọn kháng của boss, Mana, phạt kháng theo khu, số chỗ khi craft, Life mất khi đánh, Mana cạn lúc ăn đòn, nhịp chí mạng của Inexorable Critical, mức trần của Cố vấn, Mana và Life từ flask theo độ dài trận, ba kết quả không dính trọng số, luật nhận thay đổi, luật chọn bản dựng, support có điều kiện dùng, dòng chưa tính của rune, mức tin của câu khuyên và khoảng thử như trong sổ), `crates/pobengine/examples/shade.rs` (Shade và điều kiện dùng skill, chạy với PoB thật trong workflow `Codex`), `crates/pobengine/examples/boss.rs` (kháng của boss, cũng trong `Codex`), `crates/pobengine/examples/darkness.rs` (nguồn Darkness, nhịp Ambush, cảnh báo Rage, cũng trong `Codex`), `crates/pobengine/examples/empowered.rs` (dòng "if Empowered"), `penalty.rs` (phạt kháng theo khu), `craft.rs` (Craft tiếp) và `crit.rs` (Inexorable Critical), `complete.rs` (Cố vấn tìm hết, máy bận hay rảnh ra cùng lời khuyên), `results.rs` (ba kết quả đúng số PoB, đổi hướng chấm không làm số đổi, "Chỗ yếu" đọc được cả khi miễn nhiễm Chaos) và `judge.rs` (lời khuyên nào cũng tăng rõ một kết quả, không giảm kết quả nào quá mức, dưới mọi mục tiêu) và `trust.rs` (câu khuyên nêu đúng giả định làm nó đổi: tự nhập đúng mức đó vào build thì kết luận đổi thật) và `life.rs` (Life mất khi đánh khớp số PoB, Blood Magic hồi không kịp thì là đánh đổi, câu cần flask Life ghi là đổi khi không uống) và `flask.rs` (Mana, Life từ flask khớp số tính tay, tháo flask thì bằng 0, độ dài trận đổi thì kết luận đổi) và `usage.rs` (build trong kho không tính support có điều kiện dùng, các bản dựng so theo luật chung), cũng trong `Codex`, test trong `crates/pobengine/src/worker.rs` (lệnh PoB, hàm Lua và nơi gọi khớp nhau). Cần PoB trên máy: `cargo run --release -p runeglass-pobengine --example fit -- <thư mục engine> <build.xml>` đưa từng món Cố vấn đề nghị qua "Hợp build?" và báo nếu hai bên lệch.
