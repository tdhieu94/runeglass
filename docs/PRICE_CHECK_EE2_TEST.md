# Kiểm tra Ctrl+D làm theo Exiled Exchange 2

Bản này đổi cách Ctrl+D hoạt động cho giống Exiled Exchange 2 (đã đọc mã nguồn EE2: `main/src/shortcuts/Shortcuts.ts`, `main/src/windowing/WidgetAreaTracker.ts`).

## Đã đổi gì

1. **Gửi phím copy như EE2**
   - Trước khi copy, nhả phím D của Ctrl+D, để game không coi D là đang bị giữ.
   - PoE2 chỉ gửi Ctrl+C, không gửi Alt nữa (EE2 cũng ép đúng như vậy). PoE1 vẫn gửi Ctrl+Alt+C nếu bật "tier mod".
   - Phím gửi đi có scan code như phím thật, và Ctrl được nhả sau 10 ms vì game hay bỏ sót lệnh nhả.
2. **Focus như EE2**
   - Bảng giá hiện lên mà không lấy focus, nên túi đồ vẫn mở.
   - Khi chuột đi vào bảng, bảng mới lấy focus, nên click tick dòng không lọt xuống game làm nhân vật đi.
   - Khi chuột rời bảng, focus trả lại cho game, bảng vẫn mở.
   - Bảng không bao giờ tự đóng, dù rê chuột hay bấm chuột vào game (khác EE2, theo yêu cầu của Hieu 2026-12-26). Vì vậy bỏ phím Ctrl+Alt+D (giữ bảng mở).
   - Đóng bảng: ✕, hoặc Esc hay Ctrl+D khi chuột đang ở trong bảng.
3. **Mọi dòng mod đều tick được**: khớp thêm dạng `(Local)` của giáp và vũ khí, bỏ dấu `+`, và "reduced" được tính là "increased" với số âm. Trước đây các dòng này rơi xuống mục "Dòng không lọc được".

## Danh sách test (PoE2, mở túi đồ)

1. Rê chuột lên một món đồ trong túi rồi bấm Ctrl+D. Bảng giá hiện bên trái túi đồ, túi đồ vẫn mở, nhân vật đứng yên.
2. Rê chuột sang bảng giá, không giữ Ctrl. Bảng vẫn mở.
3. Click tick một dòng mod trong bảng. Dòng được tick, nhân vật không đi, túi đồ vẫn mở.
4. Gõ số vào ô min của một dòng. Gõ được (bảng có focus).
5. Bấm "Tìm" hoặc "Tìm lại". Kết quả hiện ra.
6. Rê chuột ra khỏi bảng. Bảng vẫn mở, game nhận lại phím ngay (thử bấm I đóng/mở túi đồ).
7. Bấm Ctrl+D lên món đồ khác khi bảng đang mở: bảng đổi sang món mới. Rê chuột đi đâu bảng cũng không đóng.
   Bấm ✕, hoặc Esc hay Ctrl+D khi chuột ở trong bảng: bảng đóng.
8. Mũ hoặc giáp có dòng `+# to maximum Energy Shield`, `#% increased Armour`, hoặc `#% reduced Attribute Requirements`: các dòng này có ô tick, không còn nằm ở "Dòng không lọc được".
9. Bảng đang mở, bấm chuột trái vào túi đồ, stash, đổi tab stash, đi lại: bảng vẫn mở.
10. Kiểm tra tier mod (số T trên dòng) với PoE2 khi chỉ gửi Ctrl+C. Nếu mất tier thì báo lại để bật lại Alt cho PoE2.
11. Ctrl+D rồi để yên chuột 10 giây, kể cả khi món nằm giữa màn hình hoặc sát cạnh bảng: bảng vẫn mở và không che
    món đang trỏ.
12. Giữ luôn Ctrl+D khoảng 2 giây: bảng mở một lần, không nháy, không tắt.
13. Bảng tự đóng thì log có dòng "bảng giá: đóng vì ...", ghi rõ lý do.
14. Đang mở bảng, bấm Ctrl+D nhanh qua nhiều món rồi bấm vào chỗ trống: bảng vẫn mở. Lần nào không đọc được món thì đầu
    bảng có dòng đỏ "Chưa đọc được món vừa bấm", bảng giữ món trước. Đọc được món mới thì dòng đó mất.
15. Bật "Hợp build?" tự chạy, Ctrl+D một món mặc được rồi chờ ô "Hợp build?" có kết quả: nội dung bảng vẫn còn, bấm ô đó
    xem được chi tiết. Bảng mất nội dung thì log có dòng `[ui] #overlay`.
