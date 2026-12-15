// Bản dịch gọn, không cần thư viện: hai ngôn ngữ, đổi tức thì qua setLang().
import { reactive } from "vue";

const vi = {
  appName: "Runeglass",
  overview: "Tổng quan",
  history: "Kiểm giá gần đây",
  emptyHistory: "Chưa có lần kiểm giá nào. Vào game, trỏ chuột vào item và nhấn Ctrl+D.",
  hotkeys: "Phím tắt",
  hkCheck: "Kiểm giá item dưới chuột",
  hkPinned: "Kiểm giá, giữ cửa sổ",
  status: "Trạng thái",
  gameRunning: (g: string) => `${g} đang ở foreground`,
  gameNotFound: "Chưa thấy cửa sổ game (cần chạy windowed / windowed fullscreen)",
  league: "League",
  save: "Lưu",
  saved: "Đã lưu",
  leaguesLoading: "Đang tải danh sách league…",
  retry: "Thử lại",
  logAt: "File log",
  leagueLoadFailed: "Không tải được danh sách league, hãy gõ tên league.",
  lastError: "Lỗi gần nhất",
  priceApi: "Backend giá (poe.ninja)",
  priceApiHint: "Địa chỉ backend Runeglass. Để trống nếu chưa có, overlay vẫn tìm giá trên trade.",
  ninjaPrice: "Giá tham khảo",
  watch: "Theo dõi giá",
  watchAdd: "📌 Theo dõi",
  watching: "Đang theo dõi",
  watchEmpty: "Chưa theo dõi item nào. Khi kiểm giá unique hoặc currency, bấm 📌 Theo dõi trên overlay.",
  watchRefresh: "Làm mới",
  watchRemove: "Bỏ theo dõi",
  watchNoPrice: "chưa có giá",
  watchHint: "Giá poe.ninja, tự làm mới mỗi 30 phút khi cửa sổ này mở.",
  ninjaSource: "nguồn poe.ninja",
  lowConfidence: "ít dữ liệu, chỉ để tham khảo",
  filters: "Bộ lọc (bỏ chọn để nới rộng)",
  search: "Tìm giá",
  searching: "Đang tìm…",
  results: (n: number) => `${n} kết quả`,
  noResults: "Không có kết quả với bộ lọc này.",
  openTrade: "Mở trên trade site",
  close: "Đóng",
  disclaimer: "This product isn't affiliated with or endorsed by Grinding Gear Games in any way.",
  language: "Ngôn ngữ",
};

type Dict = typeof vi;

const en: Dict = {
  appName: "Runeglass",
  overview: "Overview",
  history: "Recent price checks",
  emptyHistory: "No price checks yet. In game, hover an item and press Ctrl+D.",
  hotkeys: "Hotkeys",
  hkCheck: "Price check the item under the cursor",
  hkPinned: "Price check, keep the panel open",
  status: "Status",
  gameRunning: (g: string) => `${g} is in the foreground`,
  gameNotFound: "Game window not found (run in windowed / windowed fullscreen)",
  league: "League",
  save: "Save",
  saved: "Saved",
  leaguesLoading: "Loading leagues…",
  retry: "Retry",
  logAt: "Log file",
  leagueLoadFailed: "Couldn't load the league list, type the league name.",
  lastError: "Last error",
  priceApi: "Price backend (poe.ninja)",
  priceApiHint: "Runeglass backend URL. Leave empty if you don't have one; the overlay still searches trade.",
  ninjaPrice: "Reference price",
  watch: "Price watch",
  watchAdd: "📌 Watch",
  watching: "Watching",
  watchEmpty: "Nothing watched yet. When you price check a unique or currency, press 📌 Watch on the overlay.",
  watchRefresh: "Refresh",
  watchRemove: "Stop watching",
  watchNoPrice: "no price",
  watchHint: "poe.ninja prices, refreshed every 30 minutes while this window is open.",
  ninjaSource: "via poe.ninja",
  lowConfidence: "low data, for reference only",
  filters: "Filters (untick to widen)",
  search: "Search",
  searching: "Searching…",
  results: (n: number) => `${n} results`,
  noResults: "No results with these filters.",
  openTrade: "Open on trade site",
  close: "Close",
  disclaimer: "This product isn't affiliated with or endorsed by Grinding Gear Games in any way.",
  language: "Language",
};

export type Lang = "vi" | "en";
const dicts: Record<Lang, Dict> = { vi, en };

export const t = reactive({ ...vi });

export function setLang(lang: string | undefined) {
  Object.assign(t, dicts[(lang as Lang) in dicts ? (lang as Lang) : "vi"]);
}
