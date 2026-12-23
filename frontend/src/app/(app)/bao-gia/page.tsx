import type { Metadata } from "next"

import { Card, CardDescription, CardHeader, CardTitle } from "@/components/ui/card"
import { Empty, EmptyDescription, EmptyHeader, EmptyTitle } from "@/components/ui/empty"
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from "@/components/ui/table"
import { PageHeader } from "@/components/shared/page-header"
import { SourceLink } from "@/components/shared/source-link"
import { PartnerList } from "@/features/bao-gia/partner-list"
import { duLieu } from "@/lib/data"
import { ngay, so } from "@/lib/format"

export const metadata: Metadata = { title: "Báo giá đối tác" }

// Giống bộ lọc capitalize của Jinja: viết hoa chữ đầu, phần còn lại viết thường.
const vietHoaDau = (s: string) => (s ? s.charAt(0).toUpperCase() + s.slice(1).toLowerCase() : s)

export default async function BaoGiaPage() {
  const d = await duLieu()

  return (
    <>
      <PageHeader
        title="Báo giá đối tác"
        description="So báo giá theo giá đã gồm thuế; báo giá thấp bất thường, chưa rõ thuế hoặc hết hạn trước ngày đóng thầu không được đưa vào dự trù."
      />

      {Object.keys(d.bao_gia).length ? (
        <PartnerList baoGia={d.bao_gia} />
      ) : (
        <Empty className="border py-10">
          <EmptyHeader>
            <EmptyTitle>Chưa có báo giá để xem</EmptyTitle>
            <EmptyDescription>Gói này chưa nhập báo giá, hoặc tài khoản của bạn không được xem giá.</EmptyDescription>
          </EmptyHeader>
        </Empty>
      )}

      <Card className="gap-0 pb-0">
        <CardHeader className="pb-4">
          <CardTitle>Giá máy quét đang niêm yết</CardTitle>
          <CardDescription>
            Tra trên trang nơi bán ngày {ngay(d.ck.ngay_tra)}, để cân nhắc mua máy thay vì thuê; chưa đưa vào dự trù.
          </CardDescription>
        </CardHeader>
        <Table>
          <TableHeader className="bg-muted/50">
            <TableRow>
              <TableHead className="pl-4">Máy</TableHead>
              <TableHead className="text-right">Giá niêm yết (đồng)</TableHead>
              <TableHead className="hidden md:table-cell">VAT</TableHead>
              <TableHead className="hidden text-right lg:table-cell">Công suất ghi trên trang</TableHead>
              <TableHead className="pr-4 text-right">Liên kết</TableHead>
            </TableRow>
          </TableHeader>
          <TableBody>
            {d.ck.may_quet.map((m) => (
              <TableRow key={`${m.nha_ban}-${m.may}`}>
                <TableCell className="pl-4 align-top whitespace-normal">
                  <div className="font-medium">{m.may}</div>
                  <div className="mt-1 text-xs text-muted-foreground">{m.nha_ban}</div>
                  <div className="so mt-1 text-xs text-muted-foreground lg:hidden">
                    <span className="md:hidden">VAT: {m.vat.toLowerCase()} · </span>
                    {m.cong_suat_to_ngay ? `${so(m.cong_suat_to_ngay)} tờ/ngày` : "Không nêu công suất"}
                  </div>
                </TableCell>
                <TableCell className="so text-right align-top">{so(m.gia_dong)}</TableCell>
                <TableCell className="hidden align-top md:table-cell">{vietHoaDau(m.vat)}</TableCell>
                <TableCell className="so hidden text-right align-top lg:table-cell">
                  {m.cong_suat_to_ngay ? `${so(m.cong_suat_to_ngay)} tờ/ngày` : "Không nêu"}
                </TableCell>
                <TableCell className="pr-4 text-right align-top">
                  <SourceLink href={m.nguon} />
                </TableCell>
              </TableRow>
            ))}
          </TableBody>
        </Table>
      </Card>
    </>
  )
}
