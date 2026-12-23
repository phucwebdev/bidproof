"use client"

import * as React from "react"
import { RefreshCwIcon } from "lucide-react"

import { Badge } from "@/components/ui/badge"
import { Card } from "@/components/ui/card"
import { Sheet, SheetContent } from "@/components/ui/sheet"
import { Table, TableBody, TableCell, TableHeader, TableRow } from "@/components/ui/table"
import { Tooltip, TooltipContent, TooltipTrigger } from "@/components/ui/tooltip"
import { ExportCsvButton } from "@/components/shared/export-csv"
import { FilterBar, FilterSelect, SearchInput, demLuaChon, khop } from "@/components/shared/filter-bar"
import { GroupRow, gomNhom, useNhomDong } from "@/components/shared/group-rows"
import { NoResults } from "@/components/shared/no-results"
import { SortableHead, useSort } from "@/components/shared/sortable"
import { StatusBadge } from "@/components/shared/status-badge"
import { RequirementDetail } from "@/features/yeu-cau/requirement-detail"
import { KET_LUAN, type DongYeuCau } from "@/lib/types"

const chuaDat = (ds: DongYeuCau[]) => {
  const n = ds.filter((r) => r.kq.ket_luan !== "Đạt").length
  return n ? `${n} chưa đạt` : "Đạt hết"
}

const GOM = ["Nhóm hồ sơ", "Phòng", "Kết luận", "Không gom"] as const

export function RequirementsTable({ rows, initialKl, initialMa = "" }: { rows: DongYeuCau[]; initialKl: string; initialMa?: string }) {
  const [q, setQ] = React.useState("")
  const [kl, setKl] = React.useState(initialKl)
  const [phong, setPhong] = React.useState("")
  const [nhomHs, setNhomHs] = React.useState("")
  const [gom, setGom] = React.useState<string>(GOM[0])
  const { dong, doi } = useNhomDong()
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
    gom === "Phòng" ? r.yc.phong : gom === "Kết luận" ? r.kq.ket_luan : gom === "Nhóm hồ sơ" ? r.yc.nhom : ""
  const nhom = gomNhom(sorted, nhanNhom, gom === "Kết luận" ? KET_LUAN : undefined)

  return (
    <div className="flex flex-col gap-4">
      <FilterBar>
        <SearchInput value={q} onChange={setQ} placeholder="Mã, nội dung, giấy tờ, người" />
        <FilterSelect label="Nhóm hồ sơ" value={nhomHs} onChange={setNhomHs} options={demLuaChon(rows, (r) => r.yc.nhom)} />
        <FilterSelect label="Kết luận" value={kl} onChange={setKl} options={demLuaChon(rows, (r) => r.kq.ket_luan, KET_LUAN)} />
        <FilterSelect label="Phòng" value={phong} onChange={setPhong} options={demLuaChon(rows, (r) => r.yc.phong)} />
        <FilterSelect label="Gom theo" value={gom} onChange={setGom} options={[...GOM]} tatCa={null} />
        <ExportCsvButton
          filename="bidproof-yeu-cau.csv"
          headers={["Mã", "Yêu cầu", "Nhóm", "Giấy tờ", "Phụ trách", "Phòng", "Trang", "Kết luận"]}
          rows={sorted.map((r) => [r.yc.ma, r.yc.noi_dung, r.yc.nhom, r.yc.giay_to, r.yc.nguoi, r.yc.phong, r.yc.trang, r.kq.ket_luan])}
        />
      </FilterBar>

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
              {nhom.map((n) => (
                <React.Fragment key={n.ten}>
                  {n.ten && (
                    <GroupRow ten={n.ten} so={n.ds.length} phu={chuaDat(n.ds)} dong={dong.has(n.ten)} onToggle={() => doi(n.ten)} />
                  )}
                  {!dong.has(n.ten) &&
                    n.ds.map((r) => (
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
                              <span className="so sm:hidden">{r.yc.ma}</span>
                              {gom !== GOM[0] && (
                                <>
                                  <span className="sm:hidden"> · </span>
                                  {r.yc.nhom}
                                </>
                              )}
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
                </React.Fragment>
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
