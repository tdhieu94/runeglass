# Kiểm tra so sánh đồ với build (PoB)

Chuẩn bị: đã cài engine PoB (tab Build), đã import build PoE2 của nhân vật bằng mã PoB.

1. Trong PoE2, Ctrl+D trên một chiếc nhẫn: overlay có nút **So với đồ đang mặc (PoB)**.
2. Bấm nút: vài giây sau (lần đầu lâu hơn vì khởi động PoB) hiện "Ring 1 thay …" và "Ring 2 thay …" với thay đổi DPS, EHP, Life, ES, kháng. Màu xanh là tăng, đỏ là giảm.
3. So với PoB trên máy (dán món đồ vào tab Items của PoB): số liệu gần giống tooltip so sánh của PoB.
4. Thử với giáp thân, vũ khí, khiên: chỉ hiện ô mặc được món đó. Món không mặc được (currency, waystone): không có nút hoặc báo "Build không có ô nào mặc được".
5. Chưa import build hoặc chưa cài engine: bấm nút hiện lỗi rõ ràng, overlay vẫn dùng bình thường.
6. Ctrl+D món khác: kết quả so sánh cũ biến mất, nút hiện lại.
7. Không bấm nút thì PoB không chạy (RAM không tăng).
