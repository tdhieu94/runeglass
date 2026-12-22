import type { Settings } from "./types";

/** Phóng to nội dung overlay, hub và khung leveling theo cài đặt (cửa sổ được backend nới theo). */
export function applyZoom(s: Settings | null | undefined) {
  const z = Math.min(150, Math.max(80, s?.ui_zoom ?? 100)) / 100;
  const root = document.documentElement.style;
  root.setProperty("zoom", String(z));
  // 100vh cũng bị phóng to theo zoom, nên chiều cao toàn cửa sổ dùng calc(100vh / var(--zoom)).
  root.setProperty("--zoom", String(z));
}
