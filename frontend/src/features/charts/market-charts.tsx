import { cn } from "@/lib/utils"
import { pt } from "@/lib/format"

import { LegendDots } from "./legend-dots"

export interface HangThanh {
  key: string
  label: React.ReactNode
  value: number
  display: React.ReactNode
  /** Tô màu chính (primary); còn lại tô chart-2. */
  noiBat?: boolean
}

/**
 * Danh sách thanh ngang thay cho biểu đồ trục: tên đầy đủ, không bị cắt ở màn hẹp.
 * Màn hẹp: tên và số trên một dòng, thanh ở dưới. Từ sm: tên | thanh | số.
 * `moc` vẽ một vạch đứt (ví dụ mức giữa) trên mọi thanh, cùng thang đo.
 */
export function DanhSachThanh({
  items,
  label,
  moc,
  xepDoc = false,
}: {
  items: HangThanh[]
  label: string
  moc?: { value: number; label: string } | null
  /** Luôn xếp tên và số trên một dòng, thanh ở dưới (dùng trong cột hẹp). */
  xepDoc?: boolean
}) {
  const max = Math.max(...items.map((i) => i.value), moc?.value ?? 0, 0) || 1
  const phanTram = (v: number) => `${Math.max(0, Math.min(100, (100 * v) / max))}%`
  return (
    <ul aria-label={label} className="flex flex-col gap-3.5">
      {items.map((it) => (
        <li
          key={it.key}
          className={cn("grid gap-1.5", !xepDoc && "sm:grid-cols-[minmax(0,13rem)_minmax(0,1fr)_5.5rem] sm:items-center sm:gap-x-4")}
        >
          <div className={cn("flex items-baseline justify-between gap-3", !xepDoc && "sm:contents")}>
            <span className={cn("min-w-0 text-sm sm:order-1", it.noiBat && "font-medium")}>{it.label}</span>
            <span className="so shrink-0 text-sm text-muted-foreground sm:order-3 sm:text-right">{it.display}</span>
          </div>
          <div aria-hidden className="relative h-2 rounded-full bg-muted sm:order-2">
            <div className={cn("h-full rounded-full", it.noiBat ? "bg-primary" : "bg-chart-2")} style={{ width: phanTram(it.value) }} />
            {moc && (
              <span
                title={moc.label}
                className="absolute -top-1 -bottom-1 border-l border-dashed border-muted-foreground"
                style={{ left: phanTram(moc.value) }}
              />
            )}
          </div>
        </li>
      ))}
    </ul>
  )
}

export interface GoiThiTruong {
  goi: string
  giamGia: number // tỷ lệ 0..1
  trung: boolean
}

/** Mỗi dòng một gói: giá nhà thầu thấp hơn giá gói bao nhiêu phần trăm. */
export function GiamGiaChart({ rows }: { rows: GoiThiTruong[] }) {
  return (
    <div className="flex flex-col gap-4">
      <DanhSachThanh
        label="Mức giảm so với giá gói"
        items={rows.map((r) => ({
          key: r.goi,
          label: r.goi,
          value: r.giamGia,
          display: pt(r.giamGia),
          noiBat: r.trung,
        }))}
      />
      <LegendDots
        items={[
          { label: "Giá trúng", color: "var(--primary)" },
          { label: "Giá dự thầu", color: "var(--chart-2)" },
        ]}
      />
    </div>
  )
}
