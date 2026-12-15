# Kiểm tra MVP PoE2 (Giai đoạn 1) trên Windows

Cài bộ cài mới nhất: tab **Actions → CI** trên nhánh `main`, lần chạy ✓ mới nhất, mục **Artifacts → runeglass-nsis**.

Chuẩn bị trong cửa sổ chính: chọn **League PoE2** là league hiện tại (không phải Standard), dán
`https://runeglass-api.hieutd194.workers.dev` vào ô **Backend giá**, bấm **Lưu**.

| # | Tiêu chí | Cách kiểm tra | Đạt? |
| --- | --- | --- | --- |
| 1 | Danh sách league tải được | Ô League PoE2 là danh sách chọn, có league hiện tại | |
| 2 | Cài đặt được giữ lại | Đóng hẳn app (cả icon khay), mở lại: league và backend vẫn như cũ | |
| 3 | Rare: bộ lọc hợp lý | Ctrl+D vào nhẫn/giáp rare có resist, life: thấy pseudo stat (tổng resist, life) được chọn sẵn và các mod khác | |
| 4 | Rare: tìm giá | Bấm **Tìm giá**: có số kết quả và tối đa 10 giá; **Mở trên trade site** mở đúng tìm kiếm | |
| 5 | Magic: nhận đúng base | Ctrl+D vào item magic (ví dụ "... Iron Ring of the ..."): dòng phụ hiện đúng base, Tìm giá ra item cùng base | |
| 6 | Unique: giá tham khảo | Ctrl+D vào một unique: có dòng **Giá tham khảo · nguồn poe.ninja** với giá divine và exalted | |
| 7 | Currency: giá tham khảo | Ctrl+D vào Exalted / Chaos / Divine Orb (hoặc rune, soul core, essence): có giá tham khảo | |
| 8 | Lịch sử | Cửa sổ chính, mục **Kiểm giá gần đây** có các item vừa kiểm, kèm giờ | |
| 9 | Rate limit | Bấm Tìm giá liên tục khoảng 10 lần: app chờ rồi trả kết quả, không bị trade site khoá | |
| 10 | Không có backend vẫn chạy | Xoá ô Backend giá, Lưu, Ctrl+D vào unique: panel vẫn hiện, chỉ thiếu giá tham khảo | |

Khi có tiêu chí không đạt, gửi kèm ảnh chụp panel và (nếu có) dòng **Lỗi gần nhất** ở cửa sổ chính.
