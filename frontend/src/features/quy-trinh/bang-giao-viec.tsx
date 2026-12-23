"use client"

import * as React from "react"
import { PlusIcon, Trash2Icon } from "lucide-react"
import { toast } from "sonner"

import { FormDialog, OChon, OChu } from "@/components/shared/form-dialog"
import { Button } from "@/components/ui/button"
import { Card, CardAction, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card"
import { Select, SelectContent, SelectGroup, SelectItem, SelectTrigger, SelectValue } from "@/components/ui/select"
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from "@/components/ui/table"
import { useLuu } from "@/hooks/use-luu"
import { giaoViec, themYeuCau, xoaYeuCau } from "@/lib/actions/quy-trinh"
import type { NguoiDung, YeuCau } from "@/lib/types"

const LOAI = [
  { ma: "khac", ten: "Giấy tờ, người đọc xác nhận" },
  { ma: "han", ten: "Giấy tờ phải còn hạn khi đóng thầu" },
  { ma: "bao_lanh", ten: "Thư bảo lãnh dự thầu" },
  { ma: "nhan_su", ten: "Nhân sự chủ chốt" },
]

/** Bảng yêu cầu nhìn theo người phụ trách. `nguoi` rỗng thì chỉ xem. */
export function BangGiaoViec({
  ma,
  rows,
  nguoi,
  phong,
  suaDuoc,
}: {
  ma: string
  rows: YeuCau[]
  nguoi: NguoiDung[]
  phong: string[]
  suaDuoc: boolean
}) {
  const [dangGui, startTransition] = useLuu()
  const lam = (viec: () => Promise<{ loi: string | null }>) =>
    startTransition(async () => {
      const { loi } = await viec()
      if (loi) toast.error("Chưa lưu được", { description: loi })
    })

  return (
    <Card className="gap-0 pb-0">
      <CardHeader className="pb-4">
        <CardTitle>Yêu cầu và người phụ trách</CardTitle>
        <CardDescription>
          {suaDuoc ? "Nhập đủ yêu cầu trong hồ sơ mời thầu trước khi chốt. Chốt xong thì không thêm, xóa được." : "Bảng yêu cầu đã chốt hoặc bạn chỉ có quyền xem."}
        </CardDescription>
        {suaDuoc && (
          <CardAction>
            <FormDialog
              trigger={
                <Button size="sm">
                  <PlusIcon data-icon="inline-start" />
                  Thêm yêu cầu
                </Button>
              }
              title="Thêm yêu cầu"
              nut="Thêm yêu cầu"
              action={themYeuCau.bind(null, ma)}
            >
              <OChu label="Nội dung yêu cầu" name="noi_dung" required maxLength={1000} />
              <OChon label="Cách kiểm" name="loai" options={LOAI} defaultValue="khac" />
              <OChu label="Giấy tờ cần có" name="giay_to" required maxLength={80} placeholder="Ghi đúng tên trong kho giấy tờ" />
              <OChu label="Trang trong hồ sơ mời thầu" name="trang" type="number" min={1} required className="so" />
              <OChon label="Phòng lo" name="phong" options={phong.map((p) => ({ ma: p, ten: p }))} />
              <OChu label="Nhóm" name="nhom" maxLength={60} placeholder="Tư cách, Tài chính, Kỹ thuật" />
              <OChu label="Xong trước ngày đóng thầu (ngày)" name="truoc_dong_thau" type="number" min={0} max={180} defaultValue={7} required className="so" />
            </FormDialog>
          </CardAction>
        )}
      </CardHeader>
      <CardContent className="border-t px-0">
        {rows.length === 0 ? (
          <p className="px-4 py-6 text-sm text-muted-foreground">Chưa có yêu cầu nào.</p>
        ) : (
          <Table>
            <TableHeader className="bg-muted/50">
              <TableRow>
                <TableHead className="pl-4">Yêu cầu</TableHead>
                <TableHead className="hidden md:table-cell">Phòng</TableHead>
                <TableHead className="w-44 pr-4 sm:w-56">Phụ trách</TableHead>
                {suaDuoc && (
                  <TableHead className="w-10 pr-4">
                    <span className="sr-only">Xóa</span>
                  </TableHead>
                )}
              </TableRow>
            </TableHeader>
            <TableBody>
              {rows.map((y) => (
                <TableRow key={y.ma}>
                  <TableCell className="pl-4 align-top whitespace-normal">
                    <div className="font-medium">{y.giay_to || y.noi_dung}</div>
                    <div className="text-xs text-muted-foreground">
                      {y.ma} · trang {y.trang} · {y.noi_dung}
                    </div>
                  </TableCell>
                  <TableCell className="hidden align-top md:table-cell">{y.phong}</TableCell>
                  <TableCell className="pr-4 align-top whitespace-normal">
                    {nguoi.length > 0 ? (
                      <Select
                        value={y.nguoi_dung_id ? String(y.nguoi_dung_id) : ""}
                        disabled={dangGui}
                        onValueChange={(v) => lam(() => giaoViec(ma, y.ma, Number(v)))}
                      >
                        <SelectTrigger size="sm" className="w-full" aria-label={`Người phụ trách ${y.ma}`}>
                          <SelectValue placeholder={y.nguoi || "Chưa giao"} />
                        </SelectTrigger>
                        <SelectContent>
                          <SelectGroup>
                            {/* Người của phòng lo việc này đứng trước. */}
                            {[...nguoi]
                              .sort((a, b) => Number(b.phong === y.phong) - Number(a.phong === y.phong))
                              .map((n) => (
                                <SelectItem key={n.id} value={String(n.id)}>
                                  {n.ho_ten}, {n.phong}
                                </SelectItem>
                              ))}
                          </SelectGroup>
                        </SelectContent>
                      </Select>
                    ) : (
                      y.nguoi || "Chưa giao"
                    )}
                  </TableCell>
                  {suaDuoc && (
                    <TableCell className="pr-4 align-top">
                      <Button variant="ghost" size="icon-sm" disabled={dangGui} aria-label={`Xóa ${y.ma}`} onClick={() => lam(() => xoaYeuCau(ma, y.ma))}>
                        <Trash2Icon />
                      </Button>
                    </TableCell>
                  )}
                </TableRow>
              ))}
            </TableBody>
          </Table>
        )}
      </CardContent>
    </Card>
  )
}
