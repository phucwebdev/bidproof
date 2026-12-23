"use client"

import * as React from "react"
import { CalendarDaysIcon, ChartColumnIcon, ListChecksIcon, UsersIcon } from "lucide-react"
import { cn } from "cn"

import { StatusBadge } from "@/components/shared/status-badge"
import type { KetLuan } from "@/lib/types"

export interface TourData {
  yeuCau: { ma: string; giayTo: string; nguoi: string; ketLuan: KetLuan }[]
  nhanSu: { vaiTro: string; can: number; co: number }[]
  lich: { ngay: string; viec: string; con: number }[]
  thiTruong: { ten: string; giam: number; trung: boolean }[]
}

const TABS = [
  { id: "yc", icon: ListChecksIcon, ten: "Bảng yêu cầu", mo: "Mỗi yêu cầu của hồ sơ mời thầu thành một dòng, kèm kết luận và người phụ trách." },
  { id: "ns", icon: UsersIcon, ten: "Xếp nhân sự", mo: "Mỗi người một vai trò. Thấy ngay vị trí nào còn thiếu người có chứng chỉ." },
  { id: "lh", icon: CalendarDaysIcon, ten: "Lịch hạn", mo: "Hạn từng việc tính lùi từ ngày đóng thầu, tự dời khi có văn bản sửa đổi." },
  { id: "tt", icon: ChartColumnIcon, ten: "Thị trường", mo: "Các gói tương tự đã công bố, mức giảm giá khi trúng. Mỗi số kèm nguồn." },
] as const

export function ProductTour({ d }: { d: TourData }) {
  const [tab, setTab] = React.useState<(typeof TABS)[number]["id"]>("yc")
  const maxGiam = Math.max(...d.thiTruong.map((g) => g.giam), 0.01)

  return (
    <div className="grid gap-6 lg:grid-cols-[20rem_1fr] lg:gap-10">
      <div role="tablist" aria-label="Các màn hình chính" className="-mx-4 flex gap-2 overflow-x-auto px-4 pb-1 lg:mx-0 lg:px-0 lg:flex-col lg:overflow-visible">
        {TABS.map((t) => {
          const on = tab === t.id
          return (
            <button
              key={t.id}
              role="tab"
              id={`tab-${t.id}`}
              aria-selected={on}
              aria-controls={`panel-${t.id}`}
              onClick={() => setTab(t.id)}
              className={cn(
                "group flex min-w-56 shrink-0 flex-col gap-1 rounded-xl border p-4 text-left transition-[background-color,border-color,box-shadow] duration-200 lg:min-w-0",
                on ? "border-primary/30 bg-card shadow-[0_8px_24px_-12px_oklch(0.3_0.12_263/0.3)]" : "border-transparent hover:bg-card/60",
              )}
            >
              <span className="flex items-center gap-2 text-sm font-medium">
                <t.icon className={cn("size-4", on ? "text-primary" : "text-muted-foreground")} />
                {t.ten}
              </span>
              <span className="text-[13px] leading-snug text-muted-foreground">{t.mo}</span>
            </button>
          )
        })}
      </div>

      <div
        role="tabpanel"
        id={`panel-${tab}`}
        aria-labelledby={`tab-${tab}`}
        className="min-h-[22rem] overflow-hidden rounded-2xl border bg-card"
      >
        {tab === "yc" && (
          <table className="w-full text-sm">
            <thead>
              <tr className="border-b text-left text-xs text-muted-foreground">
                <th className="px-5 py-3 font-medium">Mã</th>
                <th className="px-2 py-3 font-medium">Giấy tờ</th>
                <th className="hidden px-2 py-3 font-medium sm:table-cell">Phụ trách</th>
                <th className="px-5 py-3 text-right font-medium">Kết luận</th>
              </tr>
            </thead>
            <tbody className="divide-y">
              {d.yeuCau.map((r) => (
                <tr key={r.ma}>
                  <td className="so px-5 py-3 text-muted-foreground">{r.ma}</td>
                  <td className="px-2 py-3 font-medium">{r.giayTo}</td>
                  <td className="hidden px-2 py-3 text-muted-foreground sm:table-cell">{r.nguoi}</td>
                  <td className="px-5 py-3 text-right">
                    <StatusBadge value={r.ketLuan} />
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        )}

        {tab === "ns" && (
          <ul className="flex flex-col gap-5 p-6">
            {d.nhanSu.map((v) => (
              <li key={v.vaiTro} className="flex flex-col gap-2">
                <div className="flex items-baseline justify-between gap-3 text-sm">
                  <span className="font-medium">{v.vaiTro}</span>
                  <span className={cn("so text-[13px]", v.co < v.can ? "text-destructive" : "text-muted-foreground")}>
                    {v.co}/{v.can} người{v.co < v.can ? ` · thiếu ${v.can - v.co}` : ""}
                  </span>
                </div>
                <div className="flex gap-1" aria-hidden>
                  {Array.from({ length: v.can }).map((_, i) => (
                    <span key={i} className={cn("h-2 flex-1 rounded-full", i < v.co ? "bg-primary" : "bg-destructive/25 ring-1 ring-destructive/40 ring-inset")} />
                  ))}
                </div>
              </li>
            ))}
          </ul>
        )}

        {tab === "lh" && (
          <ol className="relative flex flex-col p-6">
            {d.lich.map((m, i) => (
              <li key={m.viec + i} className="grid grid-cols-[4.5rem_1.25rem_1fr] items-start gap-x-3 pb-5 last:pb-0">
                <span className="so pt-0.5 text-sm font-medium">{m.ngay}</span>
                <span className="relative flex h-full justify-center" aria-hidden>
                  <span className={cn("relative z-10 mt-1.5 size-2.5 rounded-full ring-4 ring-card", m.con <= 7 ? "bg-destructive" : "bg-primary")} />
                  {i < d.lich.length - 1 && <span className="absolute top-3 bottom-[-1.25rem] w-px bg-border" />}
                </span>
                <span className="flex flex-col">
                  <span className="text-sm font-medium">{m.viec}</span>
                  <span className="text-xs text-muted-foreground">còn {m.con} ngày</span>
                </span>
              </li>
            ))}
          </ol>
        )}

        {tab === "tt" && (
          <ul className="flex flex-col gap-4 p-6">
            {d.thiTruong.map((g) => (
              <li key={g.ten} className="grid grid-cols-[minmax(0,11rem)_1fr_3.5rem] items-center gap-3 text-sm">
                <span className="truncate text-muted-foreground" title={g.ten}>{g.ten}</span>
                <span className="h-2 overflow-hidden rounded-full bg-muted">
                  <span
                    className={cn("block h-full rounded-full", g.trung ? "bg-primary" : "bg-chart-2")}
                    style={{ width: `${(100 * g.giam) / maxGiam}%` }}
                  />
                </span>
                <span className="so text-right font-medium">{(g.giam * 100).toLocaleString("vi-VN", { maximumFractionDigits: 1 })}%</span>
              </li>
            ))}
            <li className="flex gap-4 pt-2 text-xs text-muted-foreground">
              <span className="flex items-center gap-1.5"><span className="size-2 rounded-full bg-primary" />Giá trúng</span>
              <span className="flex items-center gap-1.5"><span className="size-2 rounded-full bg-chart-2" />Giá dự thầu</span>
              <span className="ml-auto">Mức thấp hơn giá gói</span>
            </li>
          </ul>
        )}
      </div>
    </div>
  )
}
