"use client"

import * as React from "react"
import { CircleAlertIcon, CircleCheckIcon, CircleDashedIcon, FileTextIcon } from "lucide-react"
import { cn } from "cn"

import { Switch } from "@/components/ui/switch"
import type { KetQua } from "@/lib/types"

const ICON = {
  "Đạt": { icon: CircleCheckIcon, cls: "text-success" },
  "Thiếu": { icon: CircleAlertIcon, cls: "text-destructive" },
  "Cần người xem": { icon: CircleAlertIcon, cls: "text-warning" },
  "Chưa kiểm được": { icon: CircleDashedIcon, cls: "text-muted-foreground" },
} as const

/**
 * Rà thư bảo lãnh ngay trên trang giới thiệu.
 * Hai bộ kết quả đều do FastAPI tính sẵn (trước và sau văn bản sửa đổi); ở đây chỉ chuyển qua lại.
 */
export function GuaranteeCheck({
  goc,
  suaDoi,
  ngayGoc,
  ngayMoi,
  soThu,
}: {
  goc: KetQua[]
  suaDoi: KetQua[]
  ngayGoc: string
  ngayMoi: string
  soThu: string
}) {
  const [doi, setDoi] = React.useState(false)
  const ds = doi ? suaDoi : goc
  const sai = ds.filter((k) => k.ket_luan !== "Đạt").length

  return (
    <div className="relative">
      <div aria-hidden className="absolute -inset-x-2 -inset-y-10 -z-10 rounded-[3rem] lg:-inset-10 bg-[radial-gradient(closest-side,var(--glow),transparent)] opacity-70 blur-2xl" />
      <div className="overflow-hidden rounded-2xl border bg-card shadow-[0_24px_60px_-24px_oklch(0.3_0.12_263/0.35)]">
        <div className="flex items-center gap-2 border-b px-4 py-3">
          <span className="flex gap-1.5" aria-hidden>
            <span className="size-2.5 rounded-full bg-foreground/15" />
            <span className="size-2.5 rounded-full bg-foreground/15" />
            <span className="size-2.5 rounded-full bg-foreground/15" />
          </span>
          <span className="ml-2 truncate text-xs text-muted-foreground">bidproof / rà soát bảo lãnh</span>
        </div>

        <div className="flex items-start justify-between gap-4 px-5 pt-5">
          <div className="flex min-w-0 items-start gap-3">
            <span className="flex size-9 shrink-0 items-center justify-center rounded-lg bg-primary/8 text-primary ring-1 ring-primary/15">
              <FileTextIcon className="size-4" />
            </span>
            <div className="min-w-0">
              <div className="truncate text-sm font-medium">Thư bảo lãnh dự thầu</div>
              <div className="truncate text-xs text-muted-foreground">{soThu}</div>
            </div>
          </div>
          <div className="text-right" aria-live="polite">
            <div className={cn("font-heading text-2xl leading-none font-semibold so", sai ? "text-destructive" : "text-success")}>{sai}</div>
            <div className="mt-1 text-[11px] text-muted-foreground">chỗ phải sửa</div>
          </div>
        </div>

        <ul className="mt-4 divide-y border-y">
          {ds.map((k) => {
            const I = ICON[k.ket_luan]
            return (
              <li key={k.muc} className="grid grid-cols-[1rem_1fr] gap-x-3 px-5 py-3 sm:grid-cols-[1rem_8.5rem_1fr]">
                <I.icon className={cn("mt-0.5 size-4", I.cls)} aria-label={k.ket_luan} />
                <span className="text-sm font-medium">{k.muc}</span>
                <span className="col-start-2 text-[13px] leading-snug text-muted-foreground sm:col-start-3">{k.ly_do}</span>
              </li>
            )
          })}
        </ul>

        <label className="flex cursor-pointer items-center gap-3 bg-muted/50 px-5 py-3.5">
          <Switch checked={doi} onCheckedChange={setDoi} />
          <span className="text-[13px] leading-snug">
            <span className="font-medium">Văn bản sửa đổi số 1</span>
            <span className="text-muted-foreground">
              {" "}· đóng thầu {doi ? ngayMoi : ngayGoc}. {doi ? "Hạn bảo lãnh tự tính lại." : "Bật để xem hạn tính lại."}
            </span>
          </span>
        </label>
      </div>
    </div>
  )
}
