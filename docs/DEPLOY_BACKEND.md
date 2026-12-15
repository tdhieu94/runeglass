# Deploy backend giá lên Cloudflare Workers

Backend (`services/backend`) chạy trên gói miễn phí của Cloudflare Workers (100.000 request/ngày).
GitHub Actions tự deploy mỗi khi `main` có thay đổi trong `services/backend`. Token chỉ nằm trong
GitHub Secrets, không bao giờ nằm trong code.

## 1. Tạo tài khoản Cloudflare

Đăng ký miễn phí tại <https://dash.cloudflare.com/sign-up>. Không cần tên miền riêng.

## 2. Lấy Account ID

Trong dashboard, vào **Workers & Pages**. Account ID nằm ở cột bên phải (hoặc trên URL:
`dash.cloudflare.com/<account-id>/...`). Lần đầu vào Workers, Cloudflare sẽ hỏi chọn subdomain
`<tên>.workers.dev`: chọn tên tuỳ ý.

## 3. Tạo API token

1. Mở <https://dash.cloudflare.com/profile/api-tokens> → **Create Token**.
2. Chọn template **Edit Cloudflare Workers** → **Use template**.
3. Ở **Account Resources** chọn tài khoản của bạn; **Zone Resources** chọn **All zones** (không có zone nào cũng được).
4. **Continue to summary** → **Create Token**, rồi copy token (chỉ hiện một lần).

## 4. Thêm vào GitHub Secrets

Repo `tdhieu94/runeglass` → **Settings** → **Secrets and variables** → **Actions** → **New repository secret**:

| Name | Value |
| --- | --- |
| `CLOUDFLARE_API_TOKEN` | token ở bước 3 |
| `CLOUDFLARE_ACCOUNT_ID` | Account ID ở bước 2 |

## 5. Deploy

Vào tab **Actions** → **Deploy backend** → **Run workflow** (hoặc merge một thay đổi trong `services/backend`).
Khi xong, log của bước wrangler in ra địa chỉ dạng `https://runeglass-api.<tên>.workers.dev`.

Kiểm tra: mở `https://runeglass-api.<tên>.workers.dev/v1/poe2/prices?league=Standard` trên trình duyệt.

## 6. Dùng trong app

Dán địa chỉ `https://runeglass-api.<tên>.workers.dev` vào ô **Backend giá** trong cửa sổ chính Runeglass, bấm **Lưu**.
