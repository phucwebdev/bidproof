import { so } from "@/lib/format"

import { DanhSachThanh } from "./market-charts"
import { LegendDots } from "./legend-dots"

/** Đơn giá mỗi trang: gói đang làm (màu chính) so với các gói trước (chart-2), vạch đứt là mức giữa. */
export function DonGiaChart({ rows, giua }: { rows: { ten: string; donGia: number; dangLam: boolean }[]; giua: number | null }) {
  return (
    <div className="flex flex-col gap-4">
      <DanhSachThanh
        xepDoc
        label="Đơn giá mỗi trang"
        moc={giua != null ? { value: giua, label: "Mức giữa" } : null}
        items={rows.map((r) => ({
          key: r.ten,
          label: r.ten,
          value: r.donGia,
          display: `${so(r.donGia)} đ`,
          noiBat: r.dangLam,
        }))}
      />
      <LegendDots
        items={[
          { label: "Gói đang làm", color: "var(--primary)" },
          { label: "Gói trước", color: "var(--chart-2)" },
        ]}
      />
    </div>
  )
}
