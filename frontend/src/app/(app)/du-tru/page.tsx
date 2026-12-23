import type { Metadata } from "next"

import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card"
import { Empty, EmptyDescription, EmptyHeader, EmptyTitle } from "@/components/ui/empty"
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from "@/components/ui/table"
import { PageHeader } from "@/components/shared/page-header"
import { SourceLink } from "@/components/shared/source-link"
import { DonGiaChart } from "@/features/charts/du-tru-charts"
import { BudgetCalculator } from "@/features/du-tru/budget-calculator"
import { duLieu } from "@/lib/data"
import { so, ty } from "@/lib/format"

export const metadata: Metadata = { title: "Dự trù chi phí" }

export default async function DuTruPage() {
  const d = await duLieu()
  const q = d.nc.quy_mo
  const giaTrang = q.gia_goi / q.so_trang
  const co = d.nc.goi_tuong_tu.filter((g) => g.so_trang && g.don_gia).sort((a, b) => (a.don_gia ?? 0) - (b.don_gia ?? 0))

  return (
    <>
      <PageHeader
        title="Dự trù chi phí"
        description={`Ước tính chi phí làm gói ${ty(q.gia_goi)} (${so(q.so_trang)} trang trong ${q.so_ngay} ngày) và so đơn giá mỗi trang với các gói khác.`}
      />

      {d.du_tru.length ? (
        <BudgetCalculator
          rows={d.du_tru.map((r) => ({
            ten: r.hang_muc.ten,
            don_vi: r.hang_muc.don_vi,
            nguon: r.nguon,
            khoi_luong: r.hang_muc.khoi_luong,
            don_gia: r.don_gia,
          }))}
          duPhong={d.nc.du_phong_phan_tram}
          giaGoi={q.gia_goi}
          soTrang={q.so_trang}
        />
      ) : (
        <Empty className="border py-10">
          <EmptyHeader>
            <EmptyTitle>Chưa có bảng dự trù để xem</EmptyTitle>
            <EmptyDescription>Gói này chưa lập dự trù, hoặc tài khoản của bạn không được xem giá.</EmptyDescription>
          </EmptyHeader>
        </Empty>
      )}

      <div className="grid items-start gap-6 xl:grid-cols-2">
        <Card>
          <CardHeader>
            <CardTitle>Đơn giá mỗi trang</CardTitle>
            <CardDescription>
              Gói đang làm tính theo giá gói, các gói trước tính theo giá trúng
              {d.giua ? `; vạch đứt là mức giữa các gói trước (${so(d.giua)} đồng/trang)` : ""}. Chưa quy đổi trượt giá giữa các năm.
            </CardDescription>
          </CardHeader>
          <CardContent>
            <DonGiaChart
              giua={d.giua}
              rows={[
                { ten: "Gói đang làm", donGia: giaTrang, dangLam: true },
                ...co.map((g) => ({
                  ten: `${g.ben_moi_thau}, ${g.nam}`,
                  donGia: g.don_gia ?? 0,
                  dangLam: false,
                })),
              ]}
            />
          </CardContent>
        </Card>

        <Card className="pb-0">
          <CardHeader>
            <CardTitle>Đơn giá từ nguồn công khai</CardTitle>
            <CardDescription>
              Tổng tiền chia số trang. Phạm vi công việc mỗi nguồn có thể khác nhau, nên chỉ để tham khảo, không phải giá thành.
            </CardDescription>
          </CardHeader>
          <Table>
            <TableHeader className="bg-muted/50">
              <TableRow>
                <TableHead className="pl-4">Nguồn số liệu</TableHead>
                <TableHead className="hidden text-right sm:table-cell">Tổng tiền</TableHead>
                <TableHead className="text-right">Đồng/trang</TableHead>
                <TableHead className="pr-4">
                  <span className="sr-only">Liên kết nguồn</span>
                </TableHead>
              </TableRow>
            </TableHeader>
            <TableBody>
              {d.ck.don_gia_trang.map((r) => (
                <TableRow key={r.nguon_so_lieu}>
                  <TableCell className="pl-4 whitespace-normal">
                    <div className="font-medium">{r.nguon_so_lieu}</div>
                    <div className="so text-xs text-muted-foreground">
                      {so(r.so_trang)} trang
                      <span className="sm:hidden"> · {ty(r.tong_dong)}</span>
                    </div>
                  </TableCell>
                  <TableCell className="so hidden text-right sm:table-cell">{ty(r.tong_dong)}</TableCell>
                  <TableCell className="so text-right">{so(r.dong_moi_trang)}</TableCell>
                  <TableCell className="pr-4 text-right">
                    <SourceLink href={r.nguon} />
                  </TableCell>
                </TableRow>
              ))}
            </TableBody>
          </Table>
        </Card>
      </div>
    </>
  )
}
