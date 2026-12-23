"use client"

import Link from "next/link"
import { ArrowRightIcon } from "lucide-react"

import { Alert, AlertDescription, AlertTitle } from "@/components/ui/alert"
import { Button } from "@/components/ui/button"
import { Separator } from "@/components/ui/separator"
import { SheetDescription, SheetFooter, SheetHeader, SheetTitle } from "@/components/ui/sheet"
import { StatusBadge } from "@/components/shared/status-badge"
import { ngay } from "@/lib/format"
import type { DongYeuCau } from "@/lib/types"

export function RequirementDetail({ row }: { row: DongYeuCau }) {
  const { yc, kq } = row
  const lienKet = yc.loai === "bao_lanh" ? { href: "/ra-soat", t: "Mở rà soát thư bảo lãnh" } : yc.loai === "nhan_su" ? { href: "/nhan-su", t: "Mở xếp nhân sự" } : null
  const thongTin: [string, React.ReactNode][] = [
    ["Nguồn", `Hồ sơ mời thầu, trang ${yc.trang}`],
    ["Nhóm", yc.nhom],
    ["Giấy tờ", yc.giay_to],
    ["Phụ trách", `${yc.nguoi || "Chưa giao"}, ${yc.phong}`],
    ["Hạn xong", <span key="h" className="so">{ngay(row.han)}</span>],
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
        <Separator />
        <dl className="grid grid-cols-[6rem_1fr] gap-x-4 gap-y-3 text-sm">
          {thongTin.map(([k, v]) => (
            <div key={k} className="contents">
              <dt className="text-muted-foreground">{k}</dt>
              <dd>{v}</dd>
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
