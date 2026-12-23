"use client"

import * as React from "react"
import { ArrowRightIcon } from "lucide-react"

import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card"
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from "@/components/ui/table"
import { StatusBadge } from "@/components/shared/status-badge"
import { cn } from "@/lib/utils"
import type { KetLuan, KetQua } from "@/lib/types"

const GACH: Record<KetLuan, string> = {
  "Đạt": "decoration-success",
  "Thiếu": "decoration-destructive",
  "Cần người xem": "decoration-warning",
  "Chưa kiểm được": "decoration-muted-foreground",
}
const NEN: Record<KetLuan, string> = {
  "Đạt": "bg-success/15",
  "Thiếu": "bg-destructive/15",
  "Cần người xem": "bg-warning/15",
  "Chưa kiểm được": "bg-muted",
}

/** Hai giá trị cạnh nhau: trong thư → phải là. Giá trị trong thư tô nền theo kết luận. */
function SoSanh({ k }: { k: KetQua }) {
  return (
    <div className="flex flex-wrap items-center gap-x-2 gap-y-1 text-sm">
      <span className={cn("rounded-sm px-1.5 py-0.5", NEN[k.ket_luan])}>
        <span className="sr-only">Trong thư: </span>
        {k.trong_ho_so}
      </span>
      <ArrowRightIcon className="size-3.5 shrink-0 text-muted-foreground" aria-hidden />
      <span className="font-medium">
        <span className="sr-only">Phải là: </span>
        {k.phai_la}
      </span>
    </div>
  )
}

export function GuaranteeReview({ items, thu }: { items: KetQua[]; thu: { ben: string; goi: string; hieuLuc: string; hetHan: string } }) {
  const [chon, setChon] = React.useState(() =>
    Math.max(
      0,
      items.findIndex((k) => k.ket_luan !== "Đạt"),
    ),
  )

  const Cho = ({ i, children }: { i: number; children: React.ReactNode }) => (
    <button
      type="button"
      onClick={() => setChon(i)}
      aria-pressed={chon === i}
      aria-label={items[i] ? `${items[i].muc}: ${items[i].ket_luan}` : undefined}
      className={cn(
        "-my-1 rounded-sm px-0.5 py-1 font-medium underline decoration-2 underline-offset-4 transition-colors",
        items[i] && GACH[items[i].ket_luan],
        chon === i && items[i] && NEN[items[i].ket_luan],
      )}
    >
      {children}
    </button>
  )

  const dangChon = items[chon]

  return (
    <div className="grid items-start gap-6 xl:grid-cols-[minmax(0,1.2fr)_minmax(0,1fr)]">
      <Card className="py-0">
        <Table>
          <TableHeader className="bg-muted/50">
            <TableRow>
              <TableHead className="pl-4">Mục</TableHead>
              <TableHead className="hidden md:table-cell">
                <span className="inline-flex items-center gap-1.5">
                  Trong thư
                  <ArrowRightIcon className="size-3.5 text-muted-foreground" aria-hidden />
                  Phải là
                </span>
              </TableHead>
              <TableHead className="pr-4">Kết luận</TableHead>
            </TableRow>
          </TableHeader>
          <TableBody>
            {items.map((k, i) => (
              <TableRow key={k.muc} className="cursor-pointer" data-state={chon === i ? "selected" : undefined} onClick={() => setChon(i)}>
                <TableCell className="pl-4 align-top whitespace-normal">
                  <button
                    type="button"
                    className="-my-0.5 min-h-6 py-0.5 text-left font-medium focus-visible:underline focus-visible:outline-none"
                    onClick={() => setChon(i)}
                  >
                    {k.muc}
                  </button>
                  <div className="text-xs text-muted-foreground">{k.ly_do}</div>
                  <div className="mt-2 md:hidden">
                    <SoSanh k={k} />
                  </div>
                </TableCell>
                <TableCell className="hidden align-top whitespace-normal md:table-cell">
                  <SoSanh k={k} />
                </TableCell>
                <TableCell className="pr-4 align-top">
                  <StatusBadge value={k.ket_luan} />
                </TableCell>
              </TableRow>
            ))}
          </TableBody>
        </Table>
      </Card>

      <Card className="xl:sticky xl:top-20">
        <CardHeader>
          <CardTitle>Thư bảo lãnh dự thầu</CardTitle>
          <CardDescription>Bấm phần gạch chân để xem mục tương ứng trong bảng.</CardDescription>
        </CardHeader>
        <CardContent className="flex flex-col gap-4">
          <article className="flex flex-col gap-4 rounded-lg border bg-muted/30 p-4 font-serif text-[15px] leading-8 break-words sm:p-6">
            <h3 className="text-center font-sans text-base font-semibold tracking-wide uppercase">Bảo lãnh dự thầu</h3>
            <p>
              Bên thụ hưởng: <Cho i={0}>{thu.ben}</Cho>
            </p>
            <p>
              Theo đề nghị của nhà thầu, ngân hàng bảo lãnh cho nhà thầu tham dự gói thầu “{thu.goi}” với số tiền{" "}
              <Cho i={1}>{items[1]?.trong_ho_so}</Cho>.
            </p>
            <p>
              Bảo lãnh này có hiệu lực kể từ ngày <Cho i={2}>{thu.hieuLuc}</Cho> đến hết ngày <Cho i={3}>{thu.hetHan}</Cho>.
            </p>
            <p className="mt-4 text-right">
              Đại diện ngân hàng
              <br />
              <span className="text-sm text-muted-foreground">(ký tên, đóng dấu)</span>
            </p>
          </article>
          {dangChon && (
            <div className="flex flex-col gap-1.5 text-sm xl:hidden" aria-live="polite">
              <div className="flex flex-wrap items-center gap-2">
                <span className="font-medium">{dangChon.muc}</span>
                <StatusBadge value={dangChon.ket_luan} />
              </div>
              <p className="text-muted-foreground">{dangChon.ly_do}</p>
            </div>
          )}
        </CardContent>
      </Card>
    </div>
  )
}
