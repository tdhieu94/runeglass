import { invoke } from "@tauri-apps/api/core";

/**
 * Bắt đầu kéo cửa sổ hiện tại (gắn vào `pointerdown` của chỗ nắm). App dời cửa sổ theo chuột
 * tới khi nhả nút trái; trả về `true` nếu người chơi đã kéo, `false` nếu chỉ bấm.
 */
export function dragWindow(e: PointerEvent): Promise<boolean> {
  if (e.button !== 0) return Promise.resolve(false);
  return invoke<boolean>("window_drag").catch(() => false);
}

/** Như `dragWindow`, nhưng bỏ qua khi nhấn vào nút bên trong thanh nắm. */
export function dragBar(e: PointerEvent) {
  if (!(e.target as Element).closest("button")) dragWindow(e);
}
