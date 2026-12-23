"use client"

import * as React from "react"
import { RefreshCwIcon } from "lucide-react"

import { Badge } from "@/components/ui/badge"
import { Card } from "@/components/ui/card"
import { Sheet, SheetContent } from "@/components/ui/sheet"
import { Table, TableBody, TableCell, TableHeader, TableRow } from "@/components/ui/table"
import { ToggleGroup, ToggleGroupItem } from "@/components/ui/toggle-group"
import { Tooltip, TooltipContent, TooltipTrigger } from "@/components/ui/tooltip"
import { ExportCsvButton } from "@/components/shared/export-csv"
import { FilterBar, FilterSelect, SearchInput, khop } from "@/components/shared/filter-bar"
import { NoResults } from "@/components/shared/no-results"
import { SortableHead, useSort } from "@/components/shared/sortable"
import { StatusBadge } from "@/components/shared/status-badge"
import { RequirementDetail } from "@/features/yeu-cau/requirement-detail"
import { KET_LUAN, type DongYeuCau, type KetLuan } from "@/lib/types"

export function RequirementsTable({
  rows,
  dem,
  initialKl,
  initialMa = "",
}: {
  rows: DongYeuCau[]
  dem: Record<KetLuan, number>
  initialKl: string
  initialMa?: string
}) {
  const [q, setQ] = React.useState("")
  const [kl, setKl] = React.useState(initialKl)
  const [phong, setPhong] = React.useState("")
  const [chon, setChon] = React.useState<DongYeuCau | null>(() => rows.find((r) => r.yc.ma === initialMa) ?? null)

  const dsPhong = React.useMemo(() => [...new Set(rows.map((r) => r.yc.phong))].sort(), [rows])
  const loc = rows.filter(
    (r) => (!kl || r.kq.ket_luan === kl) && (!phong || r.yc.phong === phong) && khop(`${r.yc.ma} ${r.yc.noi_dung} ${r.yc.giay_to} ${r.yc.nguoi}`, q),
  )
  const { sorted, sort, toggle } = useSort(loc, {
    ma: (r) => r.yc.ma,
    yc: (r) => r.yc.noi_dung,
    nguoi: (r) => r.yc.nguoi,
    trang: (r) => r.yc.trang,
    // Thứ tự mức nghiêm trọng theo KET_LUAN: Thiếu > Cần người xem > Chưa kiểm được > Đạt.
    kl: (r) => KET_LUAN.indexOf(r.kq.ket_luan),
  })
  const xoa = () => {
    setQ("")
    setKl("")
    setPhong("")
  }

  return (
    <div className="flex flex-col gap-4">
      <div className="flex flex-col gap-3 2xl:flex-row 2xl:items-center 2xl:justify-between">
        <div className="-mx-4 min-w-0 overflow-x-auto px-4 [scrollbar-width:none] sm:mx-0 sm:px-0">
          <ToggleGroup type="single" variant="outline" value={kl} onValueChange={setKl} aria-label="Lọc theo kết luận" className="w-max">
            {KET_LUAN.map((k) => (
              <ToggleGroupItem key={k} value={k} className="gap-2">
                {k}
                <span className="so text-muted-foreground">{dem[k]}</span>
              </ToggleGroupItem>
            ))}
          </ToggleGroup>
        </div>
        <div className="2xl:shrink-0">
          <FilterBar>
            <SearchInput value={q} onChange={setQ} placeholder="Mã, nội dung, giấy tờ, người" />
            <FilterSelect label="Phòng" value={phong} onChange={setPhong} options={dsPhong} />
            <ExportCsvButton
              filename="bidproof-yeu-cau.csv"
              headers={["Mã", "Yêu cầu", "Nhóm", "Giấy tờ", "Phụ trách", "Phòng", "Trang", "Kết luận"]}
              rows={sorted.map((r) => [r.yc.ma, r.yc.noi_dung, r.yc.nhom, r.yc.giay_to, r.yc.nguoi, r.yc.phong, r.yc.trang, r.kq.ket_luan])}
            />
          </FilterBar>
        </div>
      </div>

      {loc.length === 0 ? (
        <NoResults what="yêu cầu" onReset={xoa} />
      ) : (
        <Card className="py-0">
          <Table>
            <TableHeader className="bg-muted/50">
              <TableRow>
                <SortableHead label="Mã" k="ma" sort={sort} onSort={toggle} className="hidden w-20 pl-4 sm:table-cell" />
                <SortableHead label="Yêu cầu" k="yc" sort={sort} onSort={toggle} className="pl-4 sm:pl-2" />
                <SortableHead label="Phụ trách" k="nguoi" sort={sort} onSort={toggle} className="hidden w-32 md:table-cell" />
                <SortableHead label="Trang" k="trang" sort={sort} onSort={toggle} align="right" className="hidden w-20 sm:table-cell" />
                <SortableHead label="Kết luận" k="kl" sort={sort} onSort={toggle} className="pr-4 sm:w-40" />
              </TableRow>
            </TableHeader>
            <TableBody>
              {sorted.map((r) => (
                <TableRow
                  key={r.yc.ma}
                  className="cursor-pointer"
                  onClick={() => setChon(r)}
                  data-state={chon?.yc.ma === r.yc.ma ? "selected" : undefined}
                >
                  <TableCell className="so hidden pl-4 text-muted-foreground sm:table-cell">{r.yc.ma}</TableCell>
                  <TableCell className="pl-4 whitespace-normal sm:pl-2">
                    <button
                      type="button"
                      className="-my-0.5 min-h-6 py-0.5 text-left font-medium hover:underline focus-visible:underline focus-visible:outline-none"
                      onClick={(e) => {
                        e.stopPropagation()
                        setChon(r)
                      }}
                    >
                      {r.yc.noi_dung}
                    </button>
                    <div className="mt-0.5 flex flex-wrap items-center gap-2 text-xs text-muted-foreground">
                      <span>
                        <span className="so sm:hidden">{r.yc.ma} · </span>
                        {r.yc.nhom}
                      </span>
                      {r.doi && (
                        <Tooltip>
                          <TooltipTrigger asChild>
                            <Badge variant="secondary" className="h-4.5 text-[11px]">
                              <RefreshCwIcon data-icon="inline-start" />
                              Đổi theo sửa đổi
                            </Badge>
                          </TooltipTrigger>
                          <TooltipContent>Kết luận khác với hồ sơ mời thầu ban đầu</TooltipContent>
                        </Tooltip>
                      )}
                    </div>
                  </TableCell>
                  <TableCell className="hidden whitespace-normal md:table-cell">
                    <div>{r.yc.nguoi || "Chưa giao"}</div>
                    <div className="text-xs text-muted-foreground">{r.yc.phong}</div>
                  </TableCell>
                  <TableCell className="so hidden text-right text-muted-foreground sm:table-cell">{r.yc.trang}</TableCell>
                  <TableCell className="pr-4">
                    <StatusBadge value={r.kq.ket_luan} />
                  </TableCell>
                </TableRow>
              ))}
            </TableBody>
          </Table>
        </Card>
      )}
      <p className="text-xs text-muted-foreground">
        Hiển thị {loc.length}/{rows.length} yêu cầu.
      </p>

      <Sheet open={!!chon} onOpenChange={(o) => !o && setChon(null)}>
        <SheetContent className="sm:max-w-lg">{chon && <RequirementDetail row={chon} />}</SheetContent>
      </Sheet>
    </div>
  )
}
