// Ảnh item từ CDN chính thức của GGG (web.poecdn.com). Danh sách lấy từ dữ liệu tĩnh của trade,
// tải một lần mỗi game (backend cache 24 giờ); WebView tự cache ảnh.
import { reactive } from "vue";
import { invoke } from "@tauri-apps/api/core";
import type { Game } from "./types";

interface IconIndex {
  ids: Record<string, string>;
  names: Record<string, string>;
}

const loaded = reactive<Record<string, IconIndex | null>>({});
const pending: Record<string, Promise<void> | undefined> = {};

export function loadIcons(game: Game): Promise<void> {
  if (loaded[game] !== undefined) return Promise.resolve();
  pending[game] ??= invoke<IconIndex>("item_icons", { game })
    .then((idx) => {
      loaded[game] = idx;
    })
    .catch(() => {
      // Không có ảnh thì chỉ hiện chữ; thử lại lần sau.
      pending[game] = undefined;
    });
  return pending[game]!;
}

/** Ảnh theo id trade (ví dụ "exalted") hoặc theo tên item; rỗng nếu không có. */
export function iconFor(game: Game, key: { id?: string | null; name?: string | null }): string {
  const idx = loaded[game];
  if (!idx) return "";
  if (key.id && idx.ids[key.id]) return idx.ids[key.id];
  if (key.name) return idx.names[key.name.toLowerCase()] ?? "";
  return "";
}
