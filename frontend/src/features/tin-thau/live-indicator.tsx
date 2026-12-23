"use client"

import { cn } from "@/lib/utils"
import { gioVN } from "@/lib/tin-thau"

import { useTinThau } from "./tin-thau-context"

/** Chấm "Trực tiếp" và tóm tắt lượt thu gần nhất. Chấm chỉ nhấp nháy khi đang nối được. */
export function LiveIndicator() {
  const { ketNoi, lanThu } = useTinThau()
  const song = ketNoi === "truc_tiep"
  const luc = lanThu ? (lanThu.ket_thuc ?? lanThu.bat_dau) : null

  return (
    <div role="status" aria-live="polite" className="flex min-h-8 flex-wrap items-center gap-x-2 gap-y-0.5 rounded-lg border bg-card px-3 py-1.5 text-[13px]">
      <span className="relative flex size-2 shrink-0" aria-hidden>
        {song && <span className="absolute inline-flex size-full animate-ping rounded-full bg-success opacity-50 [animation-duration:2s]" />}
        <span className={cn("relative inline-flex size-2 rounded-full", song ? "bg-success" : "bg-warning")} />
      </span>
      <span className="font-medium">{song ? "Trực tiếp" : ketNoi === "noi_lai" ? "Đang kết nối lại" : "Đang kết nối"}</span>
      {luc && (
        <span className="text-muted-foreground">
          · Lượt thu lúc <span className="so">{gioVN(luc)}</span>
          {lanThu?.loi ? ", nguồn báo lỗi" : `, mới ${lanThu?.so_moi ?? 0} tin`}
        </span>
      )}
    </div>
  )
}
