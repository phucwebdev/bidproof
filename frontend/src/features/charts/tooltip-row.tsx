import type * as React from "react"

/** Một dòng trong tooltip: chấm màu, tên, giá trị đã định dạng. */
export function TooltipRow({ color, name, value }: { color: string; name: React.ReactNode; value: React.ReactNode }) {
  return (
    <div className="flex w-full items-center gap-2">
      <span className="size-2.5 shrink-0 rounded-[2px]" style={{ backgroundColor: color }} />
      <span className="text-muted-foreground">{name}</span>
      <span className="so ml-auto font-mono font-medium text-foreground tabular-nums">{value}</span>
    </div>
  )
}

/** Cắt tên dài trên trục để biểu đồ vẫn đọc được ở màn hình hẹp. */
export const cat = (s: string, n = 22) => {
  if (s.length <= n) return s
  // Giữ phần đuôi ngắn sau dấu phẩy cuối (thường là năm, "lần 1") để các nhãn cùng đầu vẫn phân biệt được.
  const i = s.lastIndexOf(", ")
  const duoi = i > 0 ? s.slice(i) : ""
  if (duoi && duoi.length <= 8 && n - duoi.length >= 6) return `${s.slice(0, n - duoi.length - 1).trimEnd()}…${duoi}`
  return `${s.slice(0, n - 1).trimEnd()}…`
}

/** Nhãn trục Y một dòng, cắt bớt khi dài; tên đầy đủ nằm trong <title> để rê chuột xem. */
export function YTick({ x, y, payload, max = 22 }: { x?: number | string; y?: number | string; payload?: { value: string }; max?: number }) {
  const v = String(payload?.value ?? "")
  return (
    <text x={Number(x)} y={Number(y)} dy={4} textAnchor="end" className="fill-muted-foreground" fontSize={12}>
      <title>{v}</title>
      {cat(v, max)}
    </text>
  )
}
