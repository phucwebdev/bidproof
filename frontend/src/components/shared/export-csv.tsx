"use client"

import { DownloadIcon } from "lucide-react"
import { toast } from "sonner"

import { Button } from "@/components/ui/button"

/** Xuất bảng đang lọc ra CSV (UTF-8 có BOM để Excel đọc đúng tiếng Việt). */
export function ExportCsvButton({ filename, headers, rows }: { filename: string; headers: string[]; rows: (string | number | null | undefined)[][] }) {
  const xuat = () => {
    const esc = (v: string | number | null | undefined) => {
      const s = v == null ? "" : String(v)
      return /[",\n;]/.test(s) ? `"${s.replace(/"/g, '""')}"` : s
    }
    const csv = "﻿" + [headers, ...rows].map((r) => r.map(esc).join(",")).join("\r\n")
    const url = URL.createObjectURL(new Blob([csv], { type: "text/csv;charset=utf-8" }))
    const a = document.createElement("a")
    a.href = url
    a.download = filename
    a.click()
    URL.revokeObjectURL(url)
    toast.success(`Đã xuất ${rows.length} dòng`, { description: filename })
  }
  return (
    <Button variant="outline" size="icon" className="sm:ml-auto" aria-label="Xuất CSV" title="Xuất CSV" onClick={xuat} disabled={rows.length === 0}>
      <DownloadIcon />
    </Button>
  )
}
