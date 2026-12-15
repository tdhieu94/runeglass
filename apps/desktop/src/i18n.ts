// Bản dịch tối giản; sẽ thay bằng vue-i18n khi có thêm ngôn ngữ.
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
  leagueLoadFailed: "Không tải được danh sách league, hãy gõ tên league.",
  lastError: "Lỗi gần nhất",
  filters: "Bộ lọc (bỏ chọn để nới rộng)",
  search: "Tìm giá",
  searching: "Đang tìm…",
  results: (n: number) => `${n} kết quả`,
  noResults: "Không có kết quả với bộ lọc này.",
  openTrade: "Mở trên trade site",
  close: "Đóng",
  disclaimer: "This product isn't affiliated with or endorsed by Grinding Gear Games in any way.",
};

export const t = vi;
