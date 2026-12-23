# Runeglass

Overlay nhẹ cho **Path of Exile 1 & 2** trên Windows: trỏ chuột vào item, nhấn `Ctrl+D` để xem giá ngay trong game.

> This product isn't affiliated with or endorsed by Grinding Gear Games in any way.

**Trạng thái:** Giai đoạn 1 (MVP PoE2) đang làm. Chưa có bản phát hành.

## Cách hoạt động

1. Khi cửa sổ `Path of Exile` hoặc `Path of Exile 2` đang ở foreground, Runeglass đăng ký phím `Ctrl+D` / `Ctrl+Alt+D`.
2. Nhấn `Ctrl+D`: Runeglass gửi **một** lệnh `Ctrl+C` để game tự chép mô tả item vào clipboard, rồi đọc clipboard **một** lần.
3. Panel overlay hiện cạnh con trỏ với các bộ lọc. Bấm **Tìm giá** để gọi trade API chính thức (tuân thủ rate limit).
4. Với unique và currency (PoE1 và PoE2), panel hiện thêm giá tham khảo: currency lấy từ Currency Exchange của GGG (mỗi giờ), còn lại từ poe.ninja qua backend Runeglass (cache 30 phút).
5. `F5` về hideout, `Alt+W` mở wiki của món đồ, `Ctrl+Alt+T` mở cây passive theo guide đang theo.

Runeglass không đọc bộ nhớ game, không đụng file game, không tự động hoá thao tác. Chi tiết: [docs/COMPLIANCE.md](docs/COMPLIANCE.md).

Game cần chạy ở chế độ **Windowed** hoặc **Windowed Fullscreen**.

## Cấu trúc

| Thư mục | Nội dung |
| --- | --- |
| `apps/desktop` | App Tauri 2: `src-tauri` (Rust) + giao diện Vue 3 (cửa sổ chính và overlay) |
| `crates/parser` | Đọc text item PoE1/PoE2, pseudo stat |
| `crates/trade` | Dựng truy vấn trade, bộ giới hạn tốc độ theo header `X-Rate-Limit-*` |
| `crates/gamewin` | Win32: tìm cửa sổ game, gửi một `Ctrl+C`, đọc clipboard một lần, cửa sổ overlay không lấy focus |
| `tools/datapack` | Script tạo gói dữ liệu tĩnh (base type…) từ bản xuất RePoE, chạy ở CI |
| `services/backend` | Cloudflare Worker: gộp phản hồi poe.ninja của mỗi game/league thành một bundle, cache 30 phút |

### Backend giá (tuỳ chọn)

poe.ninja đề nghị các app desktop đi qua backend riêng thay vì gọi thẳng, nên Runeglass có một Worker nhỏ:

```powershell
pnpm --filter runeglass-backend test
pnpm --filter runeglass-backend dev      # chạy thử tại http://localhost:8787/v1/poe1/bundle?league=Standard
```

Cách deploy: [docs/DEPLOY_BACKEND.md](docs/DEPLOY_BACKEND.md). Sau khi deploy, nhập địa chỉ Worker vào ô **Backend giá** trong cửa sổ chính. Để trống thì app vẫn chạy, chỉ không có giá tham khảo.

## Chạy thử (Windows 10/11)

Yêu cầu: [Rust](https://rustup.rs) (stable, MSVC), Node.js 22+, pnpm, WebView2 (có sẵn trên Windows 11).

```powershell
pnpm install
pnpm dev          # chạy app ở chế độ phát triển
pnpm build        # tạo bộ cài NSIS trong target/release/bundle/nsis
cargo test --workspace
```

## Giấy phép

MIT. Xem [LICENSE](LICENSE).

---

**English:** Runeglass is a lightweight Windows overlay for Path of Exile 1 & 2 price checking. It only reads the clipboard text the game produces when you press Ctrl+C (one copy and one read per key press), never reads game memory or files, and never automates gameplay. MIT licensed.
