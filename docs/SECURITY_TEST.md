# Kiểm tra đợt 1: bảo mật

Đợt này không thêm tính năng. Mục tiêu là mọi thứ vẫn chạy như cũ, trong khi:

- Mỗi cửa sổ chỉ gọi được những lệnh nó cần (`apps/desktop/src-tauri/capabilities/*.json`).
  Cửa sổ chính gọi được mọi lệnh. Overlay, hub, khung leveling và dock chỉ gọi được vài lệnh.
- App chỉ mở được link trade của `www.pathofexile.com` (nút **Trade ↗** và **Tìm trên trade**).
- CSP chặn thêm `object`, `<base>` và `<form>` gửi ra ngoài.
- PoB tải theo tag bản phát hành (ví dụ `v0.27.0`) thay vì nhánh master.
- Worker PoB chạy trong Windows Job Object: không tạo được tiến trình con, tối đa 3 GB RAM,
  và tự tắt khi app tắt.
- CI có thêm job `audit` (`cargo audit`, `pnpm audit`), và Dependabot báo bản cập nhật mỗi tuần.

Lấy bản cài từ artifact `runeglass-nsis` của CI trên PR.

## Các bước

1. **Overlay (Ctrl+D)** trên một món đồ hiếm: có giá poe.ninja, bấm **Tìm** ra bảng kết quả,
   mục **Hợp build?** và **Build đang theo** hiện như trước, bấm ★ thêm vào danh sách theo dõi được.
2. **Trade ↗** trên overlay: trình duyệt mở trang trade của pathofexile.com.
3. **Đã mặc món này** trên overlay (khi đã import build): build cập nhật, không báo lỗi.
4. **Hub (Ctrl+Alt+H)**: các tab đều có nội dung; bấm sao chép regex vẫn chép được.
5. **Khung leveling (Ctrl+Alt+G)**: hiện act, khu vực và level như trước.
6. **Dock**: bấm icon bám cạnh game mở được các mục như trước.
7. **Cửa sổ chính**: đi qua từng tab (Tổng quan, Build, Tạo build, Filter, Cài đặt...), không có
   ô nào báo lỗi `not allowed`. Ở tab Build, bấm **Tìm trên trade** ở một ô đồ: trang trade mở.
8. **Cài lại PoB** trong Cài đặt (Gỡ rồi Cài): cài xong, phiên bản hiện `0.27.0` (hoặc bản mới hơn).
   Cố vấn build và Ctrl+D **Hợp build?** vẫn chạy.
9. **Worker tự tắt cùng app**: khi PoB đang chạy (vừa xem build xong), mở Task Manager, thấy hai
   tiến trình Runeglass. Bấm End task tiến trình Runeglass chính: tiến trình worker cũng biến mất.
10. **Log**: mở `%LOCALAPPDATA%\io.github.tdhieu94.runeglass\logs\Runeglass.log`, tìm chữ
    `not allowed`. Không có dòng nào là đạt.

Nếu bước nào hỏng, gửi em tên bước và vài dòng cuối của log.
