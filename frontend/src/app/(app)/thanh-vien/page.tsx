import type { Metadata } from "next"
import { CheckIcon } from "lucide-react"

import { PageHeader } from "@/components/shared/page-header"
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card"
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from "@/components/ui/table"
import { BangNguoiDung, ThemNguoiDung } from "@/features/thanh-vien/nguoi-dung"
import { layNguoiDung, layVaiTro } from "@/lib/api"
import { canMoTrang } from "@/lib/data"

export const metadata: Metadata = { title: "Thành viên" }

export default async function ThanhVienPage() {
  const t = await canMoTrang()
  const [ds, bang] = await Promise.all([layNguoiDung(), layVaiTro()])
  const sua = t.quyen.includes("quan_ly_nguoi_dung") && !t.la_mau

  return (
    <>
      <PageHeader title="Thành viên" description="Ai có tài khoản, giữ vai trò gì và vai trò đó làm được những việc nào.">
        {sua && bang && <ThemNguoiDung bang={bang} />}
      </PageHeader>
      <BangNguoiDung ds={ds} bang={bang} sua={sua} toiId={t.id} />
      {bang && (
        <Card className="gap-0 pb-0">
          <CardHeader className="pb-4">
            <CardTitle>Quyền của từng vai trò</CardTitle>
            <CardDescription>Bảng này đọc thẳng từ cơ sở dữ liệu, cũng là bảng máy chủ dùng để cho phép hay từ chối.</CardDescription>
          </CardHeader>
          <CardContent className="overflow-x-auto border-t px-0">
            <Table>
              <TableHeader className="bg-muted/50">
                <TableRow>
                  <TableHead className="min-w-64 pl-4">Việc</TableHead>
                  {bang.vai_tro.map((v) => (
                    <TableHead key={v.ma} className="min-w-28 text-center whitespace-normal last:pr-4" title={v.mo_ta}>
                      {v.ten}
                    </TableHead>
                  ))}
                </TableRow>
              </TableHeader>
              <TableBody>
                {bang.quyen.map((q) => (
                  <TableRow key={q.ma}>
                    <TableCell className="pl-4 whitespace-normal">{q.mo_ta}</TableCell>
                    {bang.vai_tro.map((v) => (
                      <TableCell key={v.ma} className="text-center last:pr-4">
                        {v.quyen.includes(q.ma) ? (
                          <CheckIcon className="mx-auto size-4 text-success" aria-label="Có" />
                        ) : (
                          <span className="sr-only">Không</span>
                        )}
                      </TableCell>
                    ))}
                  </TableRow>
                ))}
              </TableBody>
            </Table>
          </CardContent>
        </Card>
      )}
    </>
  )
}
