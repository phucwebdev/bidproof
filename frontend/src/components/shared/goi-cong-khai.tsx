import { Badge } from "@/components/ui/badge"
import { SourceLink } from "@/components/shared/source-link"
import { ngay, pt, ty } from "@/lib/format"
import type { GoiCongKhai } from "@/lib/types"

/** Danh sách gói gọn, dùng trong bảng trượt bên phải. */
export function DanhSachGoi({ ds }: { ds: GoiCongKhai[] }) {
  return (
    <ul className="divide-y rounded-lg border text-[13px]">
      {ds.map((g) => (
        <li key={g.ma} className="flex items-start gap-2 px-3 py-2.5">
          <div className="min-w-0 flex-1">
            <div className="font-medium text-pretty">{g.ten}</div>
            <div className="text-muted-foreground">
              {g.ben_moi_thau} · <span className="so">{ngay(g.ngay_dang)}</span>
            </div>
          </div>
          <div className="so shrink-0 text-right">
            <div className="font-medium">{ty(g.gia_goi)}</div>
            <GiamGia goi={g} />
          </div>
          {g.nguon.startsWith("http") && <SourceLink href={g.nguon} />}
        </li>
      ))}
    </ul>
  )
}

/** Chỉ để hiển thị: giá trúng thấp hơn giá gói bao nhiêu. */
export function GiamGia({ goi: g }: { goi: GoiCongKhai }) {
  if (g.huy) return <Badge variant="destructive">Đã hủy</Badge>
  if (g.gia_trung === null) return <span className="text-muted-foreground">Chưa rõ</span>
  return <span className="so text-muted-foreground">Giảm {pt(1 - g.gia_trung / g.gia_goi)}</span>
}
