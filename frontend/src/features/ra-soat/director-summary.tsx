"use client"

import { FileTextIcon, PrinterIcon } from "lucide-react"

import { Button } from "@/components/ui/button"
import { Dialog, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle, DialogTrigger } from "@/components/ui/dialog"
import { Separator } from "@/components/ui/separator"
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from "@/components/ui/table"
import { StatusBadge } from "@/components/shared/status-badge"
import { ty } from "@/lib/format"
import type { KetLuan } from "@/lib/types"

export function DirectorSummary({
  defaultOpen,
  goi,
  dat,
  tongYc,
  tong,
  giaGoi,
  nghiGap,
  viec,
}: {
  defaultOpen: boolean
  goi: { ten: string; ben: string; dong: string }
  dat: number
  tongYc: number
  tong: number | null
  giaGoi: number
  nghiGap: string[]
  viec: { giay_to: string; ket_luan: KetLuan; nguoi: string; han: string }[]
}) {
  return (
    <Dialog defaultOpen={defaultOpen}>
      <DialogTrigger asChild>
        <Button>
          <FileTextIcon data-icon="inline-start" />
          Tóm tắt cho giám đốc
        </Button>
      </DialogTrigger>
      <DialogContent className="max-h-[90vh] overflow-y-auto sm:max-w-2xl">
        <DialogHeader>
          <DialogTitle>Tóm tắt cho giám đốc</DialogTitle>
          <DialogDescription>
            {goi.ten} · {goi.ben} · Đóng thầu {goi.dong}
          </DialogDescription>
        </DialogHeader>
        <div className="flex flex-col gap-4 text-sm">
          <dl className="grid grid-cols-1 gap-3 sm:grid-cols-2">
            <div className="rounded-lg border p-3">
              <dt className="text-xs text-muted-foreground">Yêu cầu đã đạt</dt>
              <dd className="so text-lg font-semibold">
                {dat}/{tongYc}
              </dd>
            </div>
            <div className="rounded-lg border p-3">
              <dt className="text-xs text-muted-foreground">Dự trù / giá gói</dt>
              <dd className="so text-lg font-semibold">{tong ? `${ty(tong)} / ${ty(giaGoi)}` : "Chưa lập được"}</dd>
            </div>
          </dl>
          {nghiGap.length > 0 && (
            <div className="flex flex-col gap-1.5">
              <p className="font-medium">{nghiGap.length} điểm phải xác minh trước khi quyết định:</p>
              <ul className="ml-5 list-disc text-muted-foreground">
                {nghiGap.map((n) => (
                  <li key={n}>{n}</li>
                ))}
              </ul>
            </div>
          )}
          <Separator />
          <Table>
            <TableHeader className="bg-muted/50">
              <TableRow>
                <TableHead className="pl-3">Còn vướng ({viec.length})</TableHead>
                <TableHead className="hidden sm:table-cell">Phụ trách</TableHead>
                <TableHead className="pr-3 text-right">Hạn</TableHead>
              </TableRow>
            </TableHeader>
            <TableBody>
              {viec.map((v) => (
                <TableRow key={v.giay_to}>
                  <TableCell className="pl-3 whitespace-normal">
                    <div className="flex flex-wrap items-center gap-2">
                      {v.giay_to}
                      <StatusBadge value={v.ket_luan} />
                    </div>
                    <div className="mt-1 text-xs text-muted-foreground sm:hidden">{v.nguoi}</div>
                  </TableCell>
                  <TableCell className="hidden sm:table-cell">{v.nguoi}</TableCell>
                  <TableCell className="so pr-3 text-right align-top sm:align-middle">{v.han}</TableCell>
                </TableRow>
              ))}
            </TableBody>
          </Table>
          <p className="text-xs text-muted-foreground">Quyết định dự thầu, ký và nộp do công ty tự làm ngoài BidProof.</p>
        </div>
        <DialogFooter>
          <Button variant="outline" onClick={() => window.print()}>
            <PrinterIcon data-icon="inline-start" />
            In trang này
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  )
}
