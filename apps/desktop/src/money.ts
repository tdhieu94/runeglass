/** Giá: số lớn có dấu ngăn hàng nghìn, số nhỏ giữ đủ chữ số để còn so được. */
export const fmtPrice = (n: number) => (n >= 100 ? Math.round(n).toLocaleString() : n >= 1 ? n.toFixed(1) : n.toPrecision(2));

/** Giá theo divine, viết bằng đồng dễ hình dung: dưới 0.1 divine đổi ra chaos, dưới 0.1 chaos đổi ra exalted. */
export function fmtDiv(div: number, rates: Record<string, number> = {}): string {
  const { chaos, exalted } = rates;
  if (div >= 0.1 || !chaos) return `${fmtPrice(div)} div`;
  if (div * chaos >= 0.1 || !exalted) return `${fmtPrice(div * chaos)} chaos`;
  return `${fmtPrice(div * exalted)} exalted`;
}
