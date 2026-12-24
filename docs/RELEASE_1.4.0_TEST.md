# Thử một lượt trước khi ra bản 1.4.0

Gộp từ các danh sách test của PR 35 tới 54, chỉ giữ những bước quan trọng nhất. Bản cài lấy từ
artifact `runeglass-nsis` của lần chạy CI mới nhất trên `main`. Gặp lỗi ở bước nào thì ghi số
bước và gửi kèm `%LOCALAPPDATA%\io.github.tdhieu94.runeglass\logs\Runeglass.log`.
Danh sách chi tiết từng phần vẫn nằm trong các file `*_TEST.md` ghi ở cuối mỗi mục.

## A. Mở app (lỗi "Not responding" lần trước)

1. Mở app 3 lần liên tiếp: cửa sổ hiện ngay, không có "Not responding", league và giá tham khảo tải
   trong vài giây. Trong log có các dòng thời gian khởi động.

## B. Trong game

2. Icon Runeglass hiện ở cạnh trái cửa sổ game; bấm icon mở 3 nút, game không mất focus, icon
   không nhấp nháy. Alt+Tab ra ngoài thì icon ẩn. (DOCK_TEST)
3. `Ctrl+D` trên một món rare PoE2: overlay hiện giá, nhãn tier `P T#`/`S T#` và thanh roll khớp với
   Ctrl+Alt+C trong game. (MOD_TIERS_TEST)
4. `Ctrl+Alt+H`: overlay trung tâm với các tab Tỷ giá, Map, Whisper, Build, Ghi chú; game vẫn
   giữ focus. Bấm một dòng ghi chú rồi Ctrl+V vào ô Search stash: dán đúng. (HUB_TEST, CHEATSHEET_TEST)
5. Bật đọc Client.txt (Cài đặt → **Đọc Client.txt**): app tự tìm đúng đường dẫn PoE2 trên ổ F, khung leveling
   (`Ctrl+Alt+G`) hiện level và khu vực hiện tại ngay. (LEVELING_GUIDE_TEST)
6. Đổi khu vực: khung đổi tên khu vực trong vài giây; tiến độ act tính cả khu vực đã đi trước khi bật.
7. Chạy 2 map: tab Map ghi 2 lượt, đồng hồ chỉ chạy trong map. (MAP_SESSION_TEST)

3b. Panel kiểm giá mới: cao bằng cửa sổ game, nằm sát bảng inventory/stash, bảng kết quả Giá/iLvl/Đăng.
    (OVERLAY_LAYOUT_TEST)

## C. Build guide (.build của Mobalytics)

8. Tổng quan → **Build guide đang theo** → **Chọn thư mục guide** → thư mục Perma Eclipse: báo "Đã nhập 7 giai đoạn".
9. Trong game, khung leveling tự chọn giai đoạn theo act đang chơi, hiện gem, support, passive và
   đồ cần đổi; ghim "Late Endgame" rồi **Tự theo act** hoạt động. (GUIDEBOOK_TEST)

## D. PoB và build

10. Tab Build: dán mã PoB của một build PoE2, bấm **Chấm điểm**: ra điểm và mục "Nên sửa trước".
    (phần này đã được thay bằng cố vấn build)
11. **Tính dòng cần tìm** rồi **Tìm trên trade** ở ô Mũ: trang trade mở với nhóm Weighted Sum.
    (SLOT_WEIGHTS_TEST)
12. Ctrl+D lên một món đồ PoE2: overlay có khung **Hợp build?** với kết luận và nhãn Cần/Có ích/Thừa;
    **Đã mặc vào …** cập nhật build. (ITEM_FIT_TEST)
13. **Gợi ý** ở thẻ chỉnh passive/support: ra danh sách bước; **Áp dụng** rồi **Hoàn tác** đều chạy.
    (phần này đã được thay bằng cố vấn build)

10b. Ctrl+D lên một món đồ khi đang theo guide (không cần mã PoB): overlay có mục **Theo guide** với
    các dòng ưu tiên ✓/✗ của ô đó ở giai đoạn hiện tại. (GUIDE_ITEM_TEST)

## E. Tự cập nhật theo bản vá

14. Cài đặt: bảng phiên bản dữ liệu game hiện đủ; **Kiểm tra ngay** không lỗi. Mở lại app sau lần
    tải đầu: dùng dữ liệu đã tải về. (AUTO_UPDATE_TEST)
15. Loot filter đã tạo từ NeverSink: mở lại app thì tự tạo lại với giá mới, file gốc giữ nguyên.

Qua hết thì tôi mở PR tăng phiên bản lên 1.4.0; merge xong anh tag `v1.4.0` như `docs/RELEASE.md`.
