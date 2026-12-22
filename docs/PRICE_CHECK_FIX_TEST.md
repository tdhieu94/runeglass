# Kiểm tra: sửa lỗi kiểm giá (phím tắt, chọn theo dòng)

Hai lỗi Hieu báo:

1. **Bấm Ctrl+D thì nhân vật đi và túi đồ đóng.** Nguyên nhân chính: overlay được hiện bằng `show()` của
   Tauri (SW_SHOW), nên nó lấy focus khỏi game. Game mất focus thì đóng túi đồ, phím đang giữ bị kẹt.
   Giờ overlay, hub, khung leveling và dock hiện bằng SW_SHOWNOACTIVATE như Exiled Exchange 2: game giữ
   focus. Thêm vào đó, phím kiểm giá đổi được trong **Cài đặt → Phím kiểm giá** (mặc định vẫn Ctrl+D và
   Ctrl+Alt+D), phòng khi chơi bằng WASD.
2. **Không chọn được từng dòng để tìm giá.** Bảng stat của trang trade (dùng để biến từng dòng mod thành
   bộ lọc) chỉ được chờ 3 giây ở lần kiểm giá đầu. Quá 3 giây thì mọi dòng rơi vào "Dòng không lọc được"
   và lần sau cũng vậy, vì lần tải bị huỷ. Giờ app tải tiếp ở nền (một lần, rồi lưu cache 24 giờ), xong thì
   panel tự chuyển các dòng thành ô chọn có số min.

## Các bước

1. Giữ phím mặc định. Vào game, mở túi đồ, trỏ vào một món hiếm, bấm **Ctrl+D**: panel hiện, nhân vật
   đứng yên, túi đồ vẫn mở, bấm tiếp Ctrl+D lên món khác vẫn được ngay.
2. Ctrl+Alt+H (hub) và Ctrl+Alt+G (khung leveling): hiện ra mà túi đồ không đóng.
3. Cài đặt: đổi **Phím kiểm giá** thành `F2`, **giữ panel** thành `Ctrl+F2`, bấm Lưu. Trong game bấm F2
   và Ctrl+F2: đều mở panel như trên.
4. Gõ một phím sai (ví dụ `Ctrl+???`) rồi Lưu: app báo phím không hợp lệ, phím cũ vẫn dùng được.
5. Xoá cache để thử lần đầu: đóng app, xoá file
   `%LOCALAPPDATA%\io.github.tdhieu94.runeglass\cache\stats-poe2.json`, mở lại app, kiểm giá một món hiếm. Nếu lúc đầu các
   dòng nằm ở "Dòng không lọc được", đợi vài giây: các dòng chuyển thành ô chọn có tick và số min.
6. Bỏ tick vài dòng, sửa số min, bấm **Tìm giá**: kết quả chỉ theo các dòng đang tick.
