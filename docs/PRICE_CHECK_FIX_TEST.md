# Kiểm tra: sửa lỗi kiểm giá (phím tắt, chọn theo dòng)

Hai lỗi Hieu báo:

1. **Bấm Ctrl+D thì nhân vật đi và túi đồ đóng.** Nguyên nhân có thể là PoE2 đang chơi bằng WASD: game
   vẫn thấy phím D đang giữ nên cho nhân vật đi sang phải, đi thì túi đồ đóng. Giờ phím kiểm giá đổi được
   trong **Cài đặt → Phím kiểm giá** (mặc định vẫn là Ctrl+D và Ctrl+Alt+D). Lưu xong thì phím mới
   có tác dụng ngay, không cần mở lại app.
2. **Không chọn được từng dòng để tìm giá.** Bảng stat của trang trade (dùng để biến từng dòng mod thành
   bộ lọc) chỉ được chờ 3 giây ở lần kiểm giá đầu. Quá 3 giây thì mọi dòng rơi vào "Dòng không lọc được"
   và lần sau cũng vậy, vì lần tải bị huỷ. Giờ app tải tiếp ở nền (một lần, rồi lưu cache 24 giờ), xong thì
   panel tự chuyển các dòng thành ô chọn có số min.

## Các bước

1. Cài đặt: đổi **Phím kiểm giá** thành `F2`, **giữ panel** thành `Ctrl+F2`, bấm Lưu.
2. Vào game, mở túi đồ, trỏ vào một món hiếm, bấm **F2**: panel hiện, nhân vật đứng yên, túi đồ vẫn mở.
3. Bấm **Ctrl+F2**: panel giữ nguyên khi chuột rời khỏi panel.
4. Gõ một phím sai (ví dụ `Ctrl+???`) rồi Lưu: app báo phím không hợp lệ, phím cũ vẫn dùng được.
5. Xoá cache để thử lần đầu: đóng app, xoá file
   `%LOCALAPPDATA%\io.github.tdhieu94.runeglass\cache\stats-poe2.json`, mở lại app, kiểm giá một món hiếm. Nếu lúc đầu các
   dòng nằm ở "Dòng không lọc được", đợi vài giây: các dòng chuyển thành ô chọn có tick và số min.
6. Bỏ tick vài dòng, sửa số min, bấm **Tìm giá**: kết quả chỉ theo các dòng đang tick.
