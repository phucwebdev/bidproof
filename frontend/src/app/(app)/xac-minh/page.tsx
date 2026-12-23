import type { Metadata } from "next"

import { InfoTip } from "@/components/shared/info-tip"
import { PageHeader } from "@/components/shared/page-header"
import { Card, CardHeader, CardTitle } from "@/components/ui/card"
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from "@/components/ui/table"
import { VerifyList } from "@/features/xac-minh/verify-list"
import { duLieu } from "@/lib/data"

export const metadata: Metadata = { title: "Xác minh" }

export default async function XacMinhPage() {
  const d = await duLieu()
  const daLuu = d.trang_thai
  return (
    <>
      <PageHeader title="Xác minh"
        info="Điểm nên hỏi rõ trước khi quyết định dự thầu. Mức nhắc do đội tự đặt, không phải kết luận ai sai."
      />
      <VerifyList items={d.nghi_van} maGoi={d.goi.ma} daLuu={daLuu} />
      <Card className="gap-0 pb-0">
        <CardHeader className="pb-4">
          <CardTitle>Câu hỏi chung</CardTitle>
        </CardHeader>
        <Table>
          <TableHeader className="bg-muted/50">
            <TableRow>
              <TableHead className="pl-4">Câu hỏi</TableHead>
              <TableHead className="hidden pr-4 md:table-cell">Hỏi ai</TableHead>
            </TableRow>
          </TableHeader>
          <TableBody>
            {d.nc.cau_hoi_chung.map((c) => (
              <TableRow key={c.cau_hoi}>
                <TableCell className="pl-4 align-top whitespace-normal md:pr-2">
                  <span className="font-medium">{c.cau_hoi}</span>
                  <InfoTip label={c.cau_hoi} className="ml-1">
                    {c.vi_sao}
                    <span className="text-muted-foreground md:hidden">Hỏi: {c.hoi_ai}</span>
                  </InfoTip>
                </TableCell>
                <TableCell className="hidden pr-4 align-top whitespace-normal md:table-cell">{c.hoi_ai}</TableCell>
              </TableRow>
            ))}
          </TableBody>
        </Table>
      </Card>
    </>
  )
}
