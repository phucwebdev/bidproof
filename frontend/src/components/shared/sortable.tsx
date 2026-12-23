"use client"

import * as React from "react"
import { ArrowDownIcon, ArrowUpDownIcon, ArrowUpIcon } from "lucide-react"

import { Button } from "@/components/ui/button"
import { TableHead } from "@/components/ui/table"
import { cn } from "@/lib/utils"

export type SortDir = "asc" | "desc"
export interface SortState<K extends string> {
  key: K | null
  dir: SortDir
}

/** Sắp xếp phía client. `get` trả về giá trị so sánh của từng cột. */
export function useSort<T, K extends string>(rows: T[], get: Record<K, (r: T) => string | number | null>, initial?: SortState<K>) {
  const [sort, setSort] = React.useState<SortState<K>>(initial ?? { key: null, dir: "asc" })
  const sorted = React.useMemo(() => {
    if (!sort.key) return rows
    const f = get[sort.key]
    const out = [...rows].sort((a, b) => {
      const x = f(a),
        y = f(b)
      if (x == null && y == null) return 0
      if (x == null) return 1
      if (y == null) return -1
      return typeof x === "number" && typeof y === "number" ? x - y : String(x).localeCompare(String(y), "vi")
    })
    return sort.dir === "desc" ? out.reverse() : out
    // get thường là object literal mới mỗi lần render; chỉ phụ thuộc vào rows và sort.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [rows, sort])
  const toggle = (key: K) => setSort((s) => (s.key !== key ? { key, dir: "asc" } : s.dir === "asc" ? { key, dir: "desc" } : { key: null, dir: "asc" }))
  return { sorted, sort, toggle }
}

export function SortableHead<K extends string>({
  label,
  k,
  sort,
  onSort,
  className,
  align = "left",
}: {
  label: string
  k: K
  sort: SortState<K>
  onSort: (k: K) => void
  className?: string
  align?: "left" | "right"
}) {
  const active = sort.key === k
  const Icon = !active ? ArrowUpDownIcon : sort.dir === "asc" ? ArrowUpIcon : ArrowDownIcon
  return (
    <TableHead className={className} aria-sort={active ? (sort.dir === "asc" ? "ascending" : "descending") : "none"}>
      <Button
        variant="ghost"
        size="sm"
        onClick={() => onSort(k)}
        className={cn("-mx-2 h-7 px-2 font-medium", align === "right" && "ml-auto flex", !active && "text-foreground")}
      >
        {label}
        <Icon data-icon="inline-end" className={cn(!active && "opacity-40")} />
      </Button>
    </TableHead>
  )
}
