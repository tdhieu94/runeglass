import { createApp, type Component } from "vue";
import { invoke } from "@tauri-apps/api/core";

/**
 * Mở giao diện của một cửa sổ. Lỗi lúc vẽ làm Vue bỏ trống cả cửa sổ mà không báo gì, nên luôn ghi vào
 * file log. `onError` chạy sau khi ghi.
 */
export function mountWindow(root: Component, selector: string, onError?: () => void) {
  const app = createApp(root);
  app.config.errorHandler = (err, _instance, info) => {
    const e = err instanceof Error ? (err.stack ?? err.message) : String(err);
    console.error(err);
    invoke("log_ui", { level: "error", message: `${selector} (${info}): ${e}` }).catch(() => {});
    onError?.();
  };
  app.mount(selector);
}
