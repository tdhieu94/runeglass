/** Giá: số lớn có dấu ngăn hàng nghìn, số nhỏ giữ đủ chữ số để còn so được. */
export const fmtPrice = (n: number) => (n >= 100 ? Math.round(n).toLocaleString() : n >= 1 ? n.toFixed(1) : n.toPrecision(2));
