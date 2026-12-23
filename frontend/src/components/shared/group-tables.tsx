"use client"

import * as React from "react"
import { ChevronDownIcon } from "lucide-react"

import { Card } from "@/components/ui/card"
import { Table, TableBody, TableHeader } from "@/components/ui/table"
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

/** Nhóm nào đang đóng. Mặc định mọi nhóm mở. */
function useNhomDong() {
  const [dong, setDong] = React.useState(() => new Set<string>())
  const doi = (ten: string) =>
    setDong((s) => {
      const moi = new Set(s)
      if (!moi.delete(ten)) moi.add(ten)
      return moi
    })
  return { dong, doi }
}

export type MauNhom = "primary" | "destructive" | "warning" | "success" | "info"
const MAU: Record<MauNhom, string> = {
  primary: "bg-primary/10 text-primary",
  destructive: "bg-destructive/10 text-destructive",
  warning: "bg-warning/10 text-warning",
  success: "bg-success/10 text-success",
  info: "bg-info/10 text-info",
}

/** Mỗi nhóm một khung bảng riêng, bấm đầu nhóm để đóng hoặc mở. Nhóm tên rỗng thì chỉ có bảng.
 *  Bảng chia cột cố định nên các nhóm thẳng cột với nhau: đặt `w-*` cho mọi cột ở `dau`, trừ cột cần giãn. */
export function GroupTables<T>({
  nhom,
  dau,
  dong,
  phu,
  mau,
}: {
  nhom: { ten: string; ds: T[] }[]
  /** Hàng đầu cột, lặp lại ở từng nhóm. */
  dau: React.ReactNode | ((ten: string) => React.ReactNode)
  dong: (r: T) => React.ReactNode
  /** Chỉ dùng cho con số đáng chú ý của nhóm. */
  phu?: (ds: T[]) => React.ReactNode
  /** Màu số đếm khi tên nhóm có nghĩa tốt xấu. */
  mau?: (ten: string) => MauNhom
}) {
  const { dong: dangDong, doi } = useNhomDong()
  return nhom.map(({ ten, ds }) => {
    const mo = !dangDong.has(ten)
    const them = phu?.(ds)
    return (
      <Card key={ten} className="gap-0 py-0">
        {ten && (
          <button
            type="button"
            onClick={() => doi(ten)}
            aria-expanded={mo}
            className="flex min-h-11 w-full items-center gap-2.5 px-3 text-left outline-none focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-inset"
          >
            <span className="flex size-6 shrink-0 items-center justify-center rounded-full border bg-muted text-muted-foreground">
              <ChevronDownIcon className={cn("size-3.5 transition-transform", mo && "rotate-180")} />
            </span>
            <span className="text-sm font-medium">{ten}</span>
            <span className={cn("so flex h-5 min-w-5 items-center justify-center rounded-full px-1.5 text-xs font-medium", MAU[mau?.(ten) ?? "primary"])}>
              {ds.length}
            </span>
            {them && <span className="ml-auto truncate text-xs text-muted-foreground">{them}</span>}
          </button>
        )}
        {mo && (
          <div className={cn(ten && "border-t")}>
            <Table className="table-fixed">
              <TableHeader>{typeof dau === "function" ? dau(ten) : dau}</TableHeader>
              <TableBody>{ds.map(dong)}</TableBody>
            </Table>
          </div>
        )}
      </Card>
    )
  })
}
