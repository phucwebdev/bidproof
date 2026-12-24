"use client"

import * as React from "react"

import { Sheet, SheetContent, SheetDescription, SheetHeader, SheetTitle } from "@/components/ui/sheet"
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from "@/components/ui/table"
import { DanhSachGoi } from "@/components/shared/goi-cong-khai"
import { NhanNhaThau, NutDanhDau } from "@/features/doi-thu/nut-danh-dau"
import { ngay, pt, ty } from "@/lib/format"
import type { NhaThau } from "@/lib/types"

const CHUA = <span className="text-muted-foreground">Chưa rõ</span>

const DONG: { ten: string; lay: (n: NhaThau) => React.ReactNode }[] = [
  { ten: "Gói đã trúng", lay: (n) => n.so_goi },
  { ten: "Cùng loại việc", lay: (n) => n.cung_viec },
  { ten: "Cùng bên mời thầu", lay: (n) => n.cung_ben },
  { ten: "Cùng tỉnh", lay: (n) => n.cung_tinh },
  { ten: "Gói lớn nhất", lay: (n) => (n.lon_nhat ? ty(n.lon_nhat) : CHUA) },
  { ten: "Giảm khi trúng", lay: (n) => (n.giam_giua !== null ? pt(n.giam_giua) : CHUA) },
  { ten: "Trúng gần nhất", lay: (n) => (n.gan_nhat ? ngay(n.gan_nhat) : CHUA) },
  { ten: "Trụ sở", lay: (n) => n.tinh || CHUA },
  { ten: "Chứng nhận", lay: (n) => n.chung_nhan.join(", ") || CHUA },
]

/** So một nhà thầu với công ty mình, kèm các gói đã trúng gần đây. */
export function ChiTietNhaThau({
  n,
  minh,
  maGoi,
  sua,
  dong,
  them,
}: {
  n: NhaThau | null
  minh: NhaThau | null
  maGoi: string
  sua: boolean
  dong: () => void
  them?: React.ReactNode
}) {
  return (
    <Sheet open={!!n} onOpenChange={(o) => !o && dong()}>
      <SheetContent className="w-full! gap-0 overflow-y-auto sm:w-[34rem]! sm:max-w-none!">
        {n && (
          <>
            <SheetHeader className="gap-2 pr-12">
              <div className="flex flex-wrap gap-1.5 empty:hidden">
                <NhanNhaThau n={n} />
              </div>
              <SheetTitle className="text-lg leading-snug text-pretty">{n.ten}</SheetTitle>
              <SheetDescription className="sr-only">So với công ty mình</SheetDescription>
            </SheetHeader>
            <div className="flex flex-col gap-5 border-t p-4">
              {them}
              <div className="overflow-hidden rounded-lg border">
                <Table className="table-fixed">
                  <TableHeader>
                    <TableRow>
                      <TableHead className="w-36">
                        <span className="sr-only">Tiêu chí</span>
                      </TableHead>
                      <TableHead className="text-right">Bên này</TableHead>
                      {minh && <TableHead className="text-right">Công ty mình</TableHead>}
                    </TableRow>
                  </TableHeader>
                  <TableBody>
                    {DONG.map((d) => (
                      <TableRow key={d.ten}>
                        <TableCell className="whitespace-normal text-muted-foreground">{d.ten}</TableCell>
                        <TableCell className="so text-right font-medium whitespace-normal">{d.lay(n)}</TableCell>
                        {minh && <TableCell className="so text-right whitespace-normal">{d.lay(minh)}</TableCell>}
                      </TableRow>
                    ))}
                  </TableBody>
                </Table>
              </div>
              {n.goi.length > 0 && (
                <section className="flex flex-col gap-2">
                  <h3 className="text-sm font-semibold">Gói gần đây</h3>
                  <DanhSachGoi ds={n.goi} />
                </section>
              )}
            </div>
            {sua && (
              <div className="sticky bottom-0 mt-auto flex flex-wrap gap-2 border-t bg-popover p-4">
                <NutDanhDau maGoi={maGoi} n={n} />
              </div>
            )}
          </>
        )}
      </SheetContent>
    </Sheet>
  )
}
