"use client"

import * as React from "react"

import { Badge } from "@/components/ui/badge"
import { TableCell, TableHead, TableRow } from "@/components/ui/table"
import { ExportCsvButton } from "@/components/shared/export-csv"
import { FilterBar, KHUNG_BANG, FilterSelect, SearchInput, SoDong, demLuaChon, khop } from "@/components/shared/filter-bar"
import { GroupTables, gomNhom } from "@/components/shared/group-tables"
import { NoResults } from "@/components/shared/no-results"
import { Person } from "@/components/shared/person"
import { SortableHead, useSort } from "@/components/shared/sortable"
import { ngay } from "@/lib/format"
import type { DuLieu } from "@/lib/types"

type Dong = DuLieu["xep"]["nguoi"][number]

const CHUA_XEP = "Chưa xếp"

export function StaffTable({ rows, vaiTro, initialQ = "" }: { rows: Dong[]; vaiTro: string[]; initialQ?: string }) {
  const [q, setQ] = React.useState(initialQ)
  const [vt, setVt] = React.useState("")
  const loc = rows.filter((r) => (!vt || (r.xep_vao ?? CHUA_XEP) === vt) && khop(`${r.nguoi.ho_ten} ${r.nguoi.so_dinh_danh ?? ""}`, q))
  const xepVao = (r: Dong) => r.xep_vao ?? r.tinh_trang
  const { sorted, sort, toggle } = useSort(loc, {
    ten: (r) => r.nguoi.ho_ten,
    cc: (r) => r.nguoi.chung_chi_het_han,
  })

  return (
    <div className={KHUNG_BANG}>
      <FilterBar
        trai={
          <>
            <ExportCsvButton
              filename="bidproof-nhan-su.csv"
              headers={["Họ tên", "Số định danh", "Làm được", "Chứng chỉ đến", "Xếp vào"]}
              rows={sorted.map((r) => [
                r.nguoi.ho_ten,
                r.nguoi.so_dinh_danh ?? "Chưa có",
                r.nguoi.vai_tro.join("; "),
                ngay(r.nguoi.chung_chi_het_han) || "Chưa có",
                xepVao(r),
              ])}
            />
          </>
        }
      >
        <SearchInput value={q} onChange={setQ} placeholder="Tìm người" />
        <FilterSelect label="Vai trò" value={vt} onChange={setVt} options={demLuaChon(rows, (r) => r.xep_vao ?? CHUA_XEP, vaiTro)} />
      </FilterBar>
      {loc.length === 0 ? (
        <NoResults
          what="người"
          onReset={() => {
            setQ("")
            setVt("")
          }}
        />
      ) : (
        <GroupTables
          nhom={gomNhom(sorted, (r) => r.xep_vao ?? CHUA_XEP, [CHUA_XEP, ...vaiTro])}
          mau={(ten) => (ten === CHUA_XEP ? "destructive" : "primary")}
          dau={(ten) => (
            <TableRow>
              <SortableHead label="Họ tên" k="ten" sort={sort} onSort={toggle} />
              <TableHead className="hidden w-28 sm:table-cell">Số định danh</TableHead>
              <TableHead className="hidden w-56 lg:table-cell xl:hidden 2xl:table-cell">Làm được</TableHead>
              <SortableHead label="Chứng chỉ" k="cc" sort={sort} onSort={toggle} className="hidden w-32 md:table-cell" />
              {ten === CHUA_XEP && <TableHead>Lý do chưa xếp</TableHead>}
            </TableRow>
          )}
          dong={(r) => (
            <TableRow key={`${r.nguoi.ho_ten}-${r.nguoi.so_dinh_danh ?? ""}`}>
              <TableCell className="whitespace-normal">
                <Person name={r.nguoi.ho_ten} />
                <div className="so text-xs text-muted-foreground md:hidden">
                  <span className="sm:hidden">{r.nguoi.so_dinh_danh ?? "Chưa có số"} · </span>
                  {r.nguoi.chung_chi_het_han ? `hạn ${ngay(r.nguoi.chung_chi_het_han)}` : "Chưa có chứng chỉ"}
                </div>
              </TableCell>
              <TableCell className="so hidden text-muted-foreground sm:table-cell">{r.nguoi.so_dinh_danh ?? "Chưa có"}</TableCell>
              <TableCell className="hidden whitespace-normal lg:table-cell xl:hidden 2xl:table-cell">
                <div className="flex flex-wrap gap-1">
                  {r.nguoi.vai_tro.map((v) => (
                    <Badge key={v} variant="outline">
                      {v}
                    </Badge>
                  ))}
                </div>
              </TableCell>
              <TableCell className="so hidden md:table-cell">{ngay(r.nguoi.chung_chi_het_han) || "Chưa có"}</TableCell>
              {!r.xep_vao && (
                <TableCell className="whitespace-normal">
                  {r.tinh_trang === "Dự phòng" ? (
                    <Badge variant="outline">Dự phòng</Badge>
                  ) : (
                    <span className="text-sm text-destructive">{r.tinh_trang}</span>
                  )}
                </TableCell>
              )}
            </TableRow>
          )}
        />
      )}
      <SoDong hien={sorted.length} tong={rows.length} />
    </div>
  )
}
