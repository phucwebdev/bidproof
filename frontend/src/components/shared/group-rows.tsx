"use client"

import * as React from "react"
import { ChevronDownIcon } from "lucide-react"

import { TableCell, TableRow } from "@/components/ui/table"
import { cn } from "@/lib/utils"

/** Gom các dòng theo nhãn, giữ thứ tự xuất hiện hoặc theo `thuTu` nếu có. */
export function gomNhom<T>(rows: T[], nhan: (r: T) => string, thuTu?: readonly string[]) {
  const map = new Map<string, T[]>()
  for (const r of rows) {
    const k = nhan(r)
    map.set(k, [...(map.get(k) ?? []), r])
  }
  const out = [...map].map(([ten, ds]) => ({ ten, ds }))
  return thuTu ? out.sort((a, b) => thuTu.indexOf(a.ten) - thuTu.indexOf(b.ten)) : out
}

/** Nhóm nào đang đóng. Mặc định mọi nhóm mở, trừ các tên trong `dongSan`. */
export function useNhomDong(dongSan: string[] = []) {
  const [dong, setDong] = React.useState(() => new Set(dongSan))
  const doi = (ten: string) =>
    setDong((s) => {
      const moi = new Set(s)
      if (!moi.delete(ten)) moi.add(ten)
      return moi
    })
  return { dong, doi }
}

/** Dòng đầu nhóm trong bảng: bấm để đóng hoặc mở các dòng bên dưới. */
export function GroupRow({
  ten,
  so,
  phu,
  dong,
  onToggle,
}: {
  ten: string
  so: number
  /** Chỉ dùng cho con số đáng chú ý của nhóm. */
  phu?: React.ReactNode
  dong: boolean
  onToggle: () => void
}) {
  return (
    <TableRow className="bg-muted/60 hover:bg-muted/60">
      <TableCell colSpan={99} className="p-0">
        <button
          type="button"
          onClick={onToggle}
          aria-expanded={!dong}
          className="flex min-h-9 w-full items-center gap-2 px-4 py-1.5 text-left text-[13px] outline-none focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-inset"
        >
          <ChevronDownIcon className={cn("size-4 shrink-0 text-muted-foreground transition-transform", dong && "-rotate-90")} />
          <span className="font-semibold">{ten}</span>
          <span className="so text-muted-foreground">{so}</span>
          {phu && <span className="ml-auto truncate text-xs text-muted-foreground">{phu}</span>}
        </button>
      </TableCell>
    </TableRow>
  )
}
