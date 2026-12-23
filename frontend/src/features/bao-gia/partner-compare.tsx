import { TriangleAlertIcon } from "lucide-react"

import { Badge } from "@/components/ui/badge"
import { Card, CardHeader, CardTitle } from "@/components/ui/card"
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from "@/components/ui/table"
import { ngay, so } from "@/lib/format"
import type { BaoGia } from "@/lib/types"
import { cn } from "@/lib/utils"

type Dong = { bao_gia: BaoGia; vuong: string[]; chon: boolean }

function NhanXet({ vuong, chon }: Pick<Dong, "vuong" | "chon">) {
  if (chon) return <Badge variant="success">Đang dùng trong dự trù</Badge>
  if (vuong.length > 0)
    return (
      <span className="inline-flex items-start gap-1.5 text-sm text-destructive">
        <TriangleAlertIcon className="mt-0.5 size-3.5 shrink-0" aria-hidden />
        {vuong.join(". ")}
      </span>
    )
  return <span className="text-sm text-muted-foreground">Dùng được, giá cao hơn</span>
}

/** Bảng so báo giá của một hạng mục, xếp theo giá đã gồm thuế; thanh ngang chỉ minh họa số backend trả về. */
export function PartnerCompare({ ten, ds }: { ten: string; ds: Dong[] }) {
  const max = Math.max(...ds.map((x) => x.bao_gia.gia_gom_thue ?? 0), 0) || 1
  const coGia = ds.filter((x) => x.bao_gia.gia_gom_thue !== null).sort((a, b) => a.bao_gia.gia_gom_thue! - b.bao_gia.gia_gom_thue!)
  const chuaRo = ds.filter((x) => x.bao_gia.gia_gom_thue === null)

  return (
    <Card className="gap-0 pb-0">
      <CardHeader className="pb-4">
        <CardTitle>{ten}</CardTitle>
      </CardHeader>
      <Table>
        <TableHeader className="bg-muted/50">
          <TableRow>
            <TableHead className="pl-4">Đối tác</TableHead>
            <TableHead className="hidden text-right lg:table-cell">Giá báo (đồng)</TableHead>
            <TableHead className="w-40 pr-4 text-right sm:w-56 md:pr-2">Đã gồm thuế (đồng)</TableHead>
            <TableHead className="hidden text-right xl:table-cell">Giao hàng</TableHead>
            <TableHead className="hidden text-right xl:table-cell">Bảo hành</TableHead>
            <TableHead className="hidden xl:table-cell">Báo giá đến</TableHead>
            <TableHead className="hidden pr-4 md:table-cell">Nhận xét</TableHead>
          </TableRow>
        </TableHeader>
        <TableBody>
          {[...coGia, ...chuaRo].map(({ bao_gia: b, vuong, chon }) => (
            <TableRow key={b.doi_tac} data-state={chon ? "selected" : undefined}>
              <TableCell className="pl-4 align-top whitespace-normal">
                <div className="font-medium lg:whitespace-nowrap">{b.doi_tac}</div>
                <div className="so mt-1 text-xs text-muted-foreground xl:hidden">
                  Giao {b.giao_ngay} ngày · Bảo hành {b.bao_hanh_thang} tháng · Đến {ngay(b.hieu_luc_den) || "không ghi"}
                </div>
                <div className="so mt-1 text-xs text-muted-foreground lg:hidden">Giá báo {so(b.don_gia)} đồng</div>
                <div className="mt-1.5 md:hidden">
                  <NhanXet vuong={vuong} chon={chon} />
                </div>
              </TableCell>
              <TableCell className="so hidden text-right align-top lg:table-cell">{so(b.don_gia)}</TableCell>
              <TableCell className="pr-4 align-top md:pr-2">
                <div className="flex flex-col items-end gap-1.5">
                  <span className="so">{b.gia_gom_thue !== null ? so(b.gia_gom_thue) : "Chưa rõ thuế"}</span>
                  {b.gia_gom_thue !== null ? (
                    <div className="h-1.5 w-full overflow-hidden rounded-full bg-muted" aria-hidden>
                      <div
                        className={cn("ml-auto h-full rounded-full", chon ? "bg-success" : vuong.length > 0 ? "bg-destructive/70" : "bg-chart-2")}
                        style={{ width: `${(100 * b.gia_gom_thue) / max}%` }}
                      />
                    </div>
                  ) : (
                    <div className="h-1.5 w-full rounded-full border border-dashed border-muted-foreground/40" aria-hidden />
                  )}
                </div>
              </TableCell>
              <TableCell className="so hidden text-right align-top xl:table-cell">{b.giao_ngay} ngày</TableCell>
              <TableCell className="so hidden text-right align-top xl:table-cell">{b.bao_hanh_thang} tháng</TableCell>
              <TableCell className="so hidden align-top xl:table-cell">{ngay(b.hieu_luc_den) || "Không ghi"}</TableCell>
              <TableCell className="hidden pr-4 align-top whitespace-normal md:table-cell">
                <NhanXet vuong={vuong} chon={chon} />
              </TableCell>
            </TableRow>
          ))}
        </TableBody>
      </Table>
    </Card>
  )
}
