// Định dạng hiển thị, giống bộ lọc Jinja cũ trong bidproof/main.py. Không tính nghiệp vụ ở đây.

export const so = (n: number) => Math.round(n).toLocaleString("vi-VN")

export const ty = (n: number) =>
  (n / 1e9).toLocaleString("vi-VN", { minimumFractionDigits: 2, maximumFractionDigits: 2 }) + " tỷ"

export const pt = (x: number) =>
  (x * 100).toLocaleString("vi-VN", { minimumFractionDigits: 1, maximumFractionDigits: 1 }) + "%"

export const ngay = (iso: string | null | undefined) => {
  if (!iso) return ""
  const [y, m, d] = iso.split("-")
  return `${d}/${m}/${y}`
}

/** Số ngày từ hôm nay đến một ngày ISO, âm nếu đã qua. */
export const conNgay = (iso: string, homNay = new Date()) => {
  const [y, m, d] = iso.split("-").map(Number)
  const a = Date.UTC(y, m - 1, d)
  const b = Date.UTC(homNay.getFullYear(), homNay.getMonth(), homNay.getDate())
  return Math.round((a - b) / 86_400_000)
}
