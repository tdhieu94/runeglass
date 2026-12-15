# Kiểm tra bản thử Giai đoạn 0 trên Windows

Mục tiêu: xác nhận Tauri 2 đạt các tiêu chí trước khi chốt stack.

| # | Tiêu chí | Cách kiểm tra | Đạt? |
| --- | --- | --- | --- |
| 1 | Overlay hiện trên PoE2 ở Windowed Fullscreen | Trỏ vào item, nhấn Ctrl+D | |
| 2 | Bấm vào panel không làm game mất focus | Bấm checkbox trong panel rồi bấm lại vào game, nhân vật không bị khựng | |
| 3 | Ctrl+D tới lúc panel hiện dưới 300 ms | Cảm nhận / quay màn hình 60 fps | |
| 4 | Đúng vị trí trên màn 4K và nhiều màn hình | Thử ở scale 150% và màn phụ | |
| 5 | Ctrl+D ở ứng dụng khác (trình duyệt) vẫn hoạt động bình thường | Mở trình duyệt, nhấn Ctrl+D (bookmark) | |
| 6 | RAM khi chạy nền dưới 60 MB | Task Manager, cộng cả tiến trình WebView2 | |
| 7 | CPU khi rảnh dưới 1% | Task Manager sau 1 phút | |
| 8 | Bộ cài dưới 15 MB | Dung lượng file .exe trong artifact CI | |
| 9 | Tìm giá trả kết quả, nút "Mở trên trade site" mở đúng trang | Đặt league đúng ở cửa sổ chính, bấm Tìm giá | |

Nếu tiêu chí 1–3 không đạt sau khi đã thử sửa, chuyển sang Electron như kế hoạch.
