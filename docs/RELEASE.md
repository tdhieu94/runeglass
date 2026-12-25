# Phát hành bản mới

1. Tăng `version` trong `apps/desktop/src-tauri/tauri.conf.json`, `Cargo.toml` (workspace) và
   `apps/desktop/package.json` (ví dụ `0.2.0`), merge vào `main`.
2. Tạo tag trùng phiên bản và đẩy lên: `git tag v0.2.0 && git push origin v0.2.0`.
   Không tự tạo Release trên GitHub: workflow ở bước 3 tạo bản nháp, tạo tay sẽ thành hai Release.
3. Workflow **Release** build bộ cài NSIS, ký file cập nhật và tạo **bản nháp** Release kèm
   `latest.json`.
4. Mở Release nháp, kiểm tra, viết ghi chú rồi bấm **Publish**. Từ lúc này app đã cài sẽ thấy
   bản mới khi bấm **Kiểm tra cập nhật**.

## Khoá ký bản cập nhật

- Khoá riêng nằm trong secret `TAURI_SIGNING_PRIVATE_KEY` (mật khẩu: `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`).
  Chủ repo giữ bản gốc; mất khoá thì các bản đã cài không nhận cập nhật được nữa.
- Khoá công khai nằm trong `plugins.updater.pubkey` của `tauri.conf.json`.

## Chữ ký Authenticode

Bộ cài chưa được ký Authenticode (chứng chỉ có phí), nên Windows SmartScreen có thể cảnh báo
lần đầu chạy: bấm **More info → Run anyway**.
