import type { Metadata } from "next"

import { PageHeader } from "@/components/shared/page-header"
import { Card, CardDescription, CardHeader, CardTitle } from "@/components/ui/card"
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from "@/components/ui/table"
import { VerifyList } from "@/features/xac-minh/verify-list"
import { duLieu } from "@/lib/data"

export const metadata: Metadata = { title: "Cần xác minh" }

export default async function XacMinhPage() {
  const d = await duLieu()
  const daLuu = d.trang_thai
  return (
    <>
      <PageHeader
        title="Cần xác minh"
        description="Những điểm nên hỏi rõ trước khi quyết định dự thầu; mức nhắc do đội tự đặt, không phải kết luận về bên mời thầu hay đối tác."
      />
      <VerifyList items={d.nghi_van} maGoi={d.goi.ma} daLuu={daLuu} />
      <Card className="gap-0 pb-0">
        <CardHeader className="pb-4">
          <CardTitle>Câu hỏi chung cho gói số hóa</CardTitle>
          <CardDescription>Nên hỏi ở mọi gói, không gắn với số liệu riêng của gói này.</CardDescription>
        </CardHeader>
        <Table>
          <TableHeader className="bg-muted/50">
            <TableRow>
              <TableHead className="pl-4">Câu hỏi</TableHead>
              <TableHead className="hidden lg:table-cell">Vì sao</TableHead>
              <TableHead className="hidden pr-4 md:table-cell">Hỏi ai, tra ở đâu</TableHead>
            </TableRow>
          </TableHeader>
          <TableBody>
            {d.nc.cau_hoi_chung.map((c) => (
              <TableRow key={c.cau_hoi}>
                <TableCell className="pl-4 align-top whitespace-normal md:pr-2">
                  <div className="font-medium">{c.cau_hoi}</div>
                  <div className="mt-1 text-xs text-muted-foreground lg:hidden">{c.vi_sao}</div>
                  <div className="mt-1 text-xs md:hidden">{c.hoi_ai}</div>
                </TableCell>
                <TableCell className="hidden align-top whitespace-normal text-muted-foreground lg:table-cell">{c.vi_sao}</TableCell>
                <TableCell className="hidden pr-4 align-top whitespace-normal md:table-cell">{c.hoi_ai}</TableCell>
              </TableRow>
            ))}
          </TableBody>
        </Table>
      </Card>
    </>
  )
}
