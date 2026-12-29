"use client"

import * as React from "react"
import { RefreshCwIcon, Rows3Icon } from "lucide-react"

import { Badge } from "@/components/ui/badge"
import { Sheet, SheetContent } from "@/components/ui/sheet"
import { TableCell, TableRow } from "@/components/ui/table"
import { Tooltip, TooltipContent, TooltipTrigger } from "@/components/ui/tooltip"
import { ExportCsvButton } from "@/components/shared/export-csv"
import { FilterBar, KHUNG_BANG, FilterSelect, SearchInput, SoDong, demLuaChon, khop } from "@/components/shared/filter-bar"
import { GroupTables, gomNhom, type MauNhom } from "@/components/shared/group-tables"
import { NoResults } from "@/components/shared/no-results"
import { SortableHead, useSort } from "@/components/shared/sortable"
import { Person } from "@/components/shared/person"
import { StatusBadge } from "@/components/shared/status-badge"
import { RequirementDetail } from "@/features/yeu-cau/requirement-detail"
import { KET_LUAN, type DongYeuCau } from "@/lib/types"

const chuaDat = (ds: DongYeuCau[]) => {
  const n = ds.filter((r) => r.kq.ket_luan !== "Đạt").length
  return n && ds.length > 1 ? `${n} chưa đạt` : null
}

const MAU_NHOM: Record<string, MauNhom> = { Thiếu: "destructive", "Cần người xem": "warning", Đạt: "success" }

const GOM = ["Theo nhóm", "Theo phòng", "Theo kết luận", "Không gom"] as const

export function RequirementsTable({
  rows,
  initialKl,
  initialMa = "",
  onOpenPage,
}: {
  rows: DongYeuCau[]
  initialKl: string
  initialMa?: string
  onOpenPage?: (trang: number) => void
}) {
  const [q, setQ] = React.useState("")
  const [kl, setKl] = React.useState(initialKl)
  const [phong, setPhong] = React.useState("")
  const [nhomHs, setNhomHs] = React.useState("")
  const [gom, setGom] = React.useState<string>(GOM[0])
  const [chon, setChon] = React.useState<DongYeuCau | null>(() => rows.find((r) => r.yc.ma === initialMa) ?? null)

  const loc = rows.filter(
    (r) =>
      (!kl || r.kq.ket_luan === kl) &&
      (!phong || r.yc.phong === phong) &&
      (!nhomHs || r.yc.nhom === nhomHs) &&
      khop(`${r.yc.ma} ${r.yc.noi_dung} ${r.yc.giay_to} ${r.yc.nguoi}`, q),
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
    setNhomHs("")
  }
  const nhanNhom = (r: DongYeuCau) =>
    gom === "Theo phòng" ? r.yc.phong : gom === "Theo kết luận" ? r.kq.ket_luan : gom === "Theo nhóm" ? r.yc.nhom : ""
  const nhom = gomNhom(sorted, nhanNhom, gom === "Theo kết luận" ? KET_LUAN : undefined)

  return (
    <div className={KHUNG_BANG}>
      <FilterBar
        trai={
          <>
            <ExportCsvButton
              filename="bidproof-yeu-cau.csv"
              headers={["Mã", "Yêu cầu", "Nhóm", "Giấy tờ", "Phụ trách", "Phòng", "Trang", "Kết luận"]}
              rows={sorted.map((r) => [r.yc.ma, r.yc.noi_dung, r.yc.nhom, r.yc.giay_to, r.yc.nguoi, r.yc.phong, r.yc.trang, r.kq.ket_luan])}
            />
            <FilterSelect label="Gom theo" value={gom} onChange={setGom} options={[...GOM]} icon={Rows3Icon} tatCa={null} />
          </>
        }
      >
        <SearchInput value={q} onChange={setQ} placeholder="Tìm yêu cầu" />
        <FilterSelect label="Nhóm hồ sơ" value={nhomHs} onChange={setNhomHs} options={demLuaChon(rows, (r) => r.yc.nhom)} />
        <FilterSelect label="Kết luận" value={kl} onChange={setKl} options={demLuaChon(rows, (r) => r.kq.ket_luan, KET_LUAN)} />
        <FilterSelect label="Phòng" value={phong} onChange={setPhong} options={demLuaChon(rows, (r) => r.yc.phong)} />
      </FilterBar>

      {loc.length === 0 ? (
        <NoResults what="yêu cầu" onReset={xoa} />
      ) : (
        <GroupTables
          nhom={nhom}
          phu={chuaDat}
          mau={(ten) => MAU_NHOM[ten] ?? "primary"}
          dau={
            <TableRow>
              <SortableHead label="Mã" k="ma" sort={sort} onSort={toggle} className="hidden w-20 sm:table-cell" />
              <SortableHead label="Yêu cầu" k="yc" sort={sort} onSort={toggle} />
              <SortableHead label="Phụ trách" k="nguoi" sort={sort} onSort={toggle} className="hidden w-44 md:table-cell" />
              <SortableHead label="Trang" k="trang" sort={sort} onSort={toggle} align="right" className="hidden w-20 sm:table-cell" />
              <SortableHead label="Kết luận" k="kl" sort={sort} onSort={toggle} className="w-36 sm:w-40" />
            </TableRow>
          }
          dong={(r) => (
            <TableRow
              key={r.yc.ma}
              className="cursor-pointer"
              onClick={() => setChon(r)}
              data-state={chon?.yc.ma === r.yc.ma ? "selected" : undefined}
            >
              <TableCell className="so hidden text-muted-foreground sm:table-cell">{r.yc.ma}</TableCell>
              <TableCell className="whitespace-normal">
                <button
                  type="button"
                  className="-my-0.5 min-h-6 py-0.5 text-left font-medium text-foreground hover:underline focus-visible:underline focus-visible:outline-none"
                  onClick={(e) => {
                    e.stopPropagation()
                    setChon(r)
                  }}
                >
                  {r.yc.noi_dung}
                </button>
                <div className="mt-0.5 flex flex-wrap items-center gap-2 text-xs text-muted-foreground">
                  <span className="so sm:hidden">{r.yc.ma}</span>
                  {r.doi && (
                    <Tooltip>
                      <TooltipTrigger asChild>
                        <Badge variant="secondary" className="h-4.5 text-[11px]">
                          <RefreshCwIcon data-icon="inline-start" />
                          Đổi
                        </Badge>
                      </TooltipTrigger>
                      <TooltipContent>Kết luận đổi theo văn bản sửa đổi</TooltipContent>
                    </Tooltip>
                  )}
                </div>
              </TableCell>
              <TableCell className="hidden md:table-cell">
                <Person name={r.yc.nguoi || "Chưa giao"} />
              </TableCell>
              <TableCell className="so hidden text-right text-muted-foreground sm:table-cell">
                {onOpenPage ? (
                  <button
                    type="button"
                    onClick={(e) => {
                      e.stopPropagation()
                      onOpenPage(r.yc.trang)
                    }}
                    className="rounded px-1.5 py-0.5 font-medium text-primary hover:bg-primary/10 hover:underline"
                    aria-label={`Mở trang ${r.yc.trang}`}
                  >
                    {r.yc.trang}
                  </button>
                ) : (
                  r.yc.trang
                )}
              </TableCell>
              <TableCell>
                <StatusBadge value={r.kq.ket_luan} />
              </TableCell>
            </TableRow>
          )}
        />
      )}
      <SoDong hien={loc.length} tong={rows.length} />

      <Sheet open={!!chon} onOpenChange={(o) => !o && setChon(null)}>
        <SheetContent className="sm:max-w-lg">{chon && <RequirementDetail row={chon} onOpenPage={onOpenPage} />}</SheetContent>
      </Sheet>
    </div>
  )
}
