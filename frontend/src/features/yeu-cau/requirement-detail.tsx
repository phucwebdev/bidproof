"use client"

import Link from "next/link"
import { ArrowRightIcon } from "lucide-react"

import { Alert, AlertDescription, AlertTitle } from "@/components/ui/alert"
import { Button } from "@/components/ui/button"
import { SheetDescription, SheetFooter, SheetHeader, SheetTitle } from "@/components/ui/sheet"
import { StatusBadge } from "@/components/shared/status-badge"
import { ngay } from "@/lib/format"
import type { DongYeuCau } from "@/lib/types"

export function RequirementDetail({ row, onOpenPage }: { row: DongYeuCau; onOpenPage?: (trang: number) => void }) {
  const { yc, kq } = row
  const lienKet = yc.loai === "bao_lanh" ? { href: "/ra-soat", t: "Mở bảo lãnh" } : yc.loai === "nhan_su" ? { href: "/nhan-su", t: "Mở nhân sự" } : null
  const thongTin: [string, React.ReactNode][] = [
    [
      "Nguồn",
      onOpenPage ? (
        <button
          key="p"
          type="button"
          onClick={() => onOpenPage(yc.trang)}
          className="so font-medium text-primary underline-offset-2 hover:underline"
        >
          Trang {yc.trang} (mở tệp)
        </button>
      ) : (
        `Trang ${yc.trang}`
      ),
    ],
    ["Nhóm", yc.nhom],
    ["Giấy tờ", yc.giay_to],
    ["Phụ trách", `${yc.nguoi || "Chưa giao"}, ${yc.phong}`],
    ["Hạn", <span key="h" className="so">{ngay(row.han)}</span>],
  ]

  return (
    <>
      <SheetHeader>
        <span className="so text-xs text-muted-foreground">{yc.ma}</span>
        <SheetTitle className="text-lg leading-snug text-balance">{yc.noi_dung}</SheetTitle>
        <SheetDescription className="sr-only">Chi tiết yêu cầu {yc.ma}</SheetDescription>
      </SheetHeader>
      <div className="flex flex-col gap-5 overflow-y-auto px-4">
        <Alert variant={kq.ket_luan === "Thiếu" ? "destructive" : "default"}>
          <AlertTitle>
            <StatusBadge value={kq.ket_luan} />
          </AlertTitle>
          <AlertDescription className="text-foreground">{kq.ly_do}</AlertDescription>
        </Alert>
        <dl className="divide-y border text-[13px]">
          {thongTin.map(([k, v]) => (
            <div key={k} className="grid grid-cols-[7rem_1fr]">
              <dt className="border-r bg-muted/50 px-3 py-2">{k}</dt>
              <dd className="px-3 py-2 font-medium">{v}</dd>
            </div>
          ))}
        </dl>
      </div>
      {lienKet && (
        <SheetFooter>
          <Button asChild>
            <Link href={lienKet.href}>
              {lienKet.t}
              <ArrowRightIcon data-icon="inline-end" />
            </Link>
          </Button>
        </SheetFooter>
      )}
    </>
  )
}
