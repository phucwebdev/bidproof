"use client"

import * as React from "react"

import { Badge } from "@/components/ui/badge"
import { Card } from "@/components/ui/card"
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from "@/components/ui/table"
import { ExportCsvButton } from "@/components/shared/export-csv"
import { FilterBar, FilterSelect, SearchInput, demLuaChon, khop } from "@/components/shared/filter-bar"
import { GroupRow, gomNhom, useNhomDong } from "@/components/shared/group-rows"
import { NoResults } from "@/components/shared/no-results"
import { SortableHead, useSort } from "@/components/shared/sortable"
import { ngay } from "@/lib/format"
import type { DuLieu } from "@/lib/types"

type Dong = DuLieu["xep"]["nguoi"][number]

const CHUA_XEP = "Chưa xếp"

export function StaffTable({ rows, vaiTro, initialQ = "" }: { rows: Dong[]; vaiTro: string[]; initialQ?: string }) {
  const [q, setQ] = React.useState(initialQ)
  const [vt, setVt] = React.useState("")
  const { dong, doi } = useNhomDong()
  const loc = rows.filter((r) => (!vt || (r.xep_vao ?? CHUA_XEP) === vt) && khop(`${r.nguoi.ho_ten} ${r.nguoi.so_dinh_danh ?? ""}`, q))
  const xepVao = (r: Dong) => r.xep_vao ?? r.tinh_trang
  const { sorted, sort, toggle } = useSort(loc, {
    ten: (r) => r.nguoi.ho_ten,
    cc: (r) => r.nguoi.chung_chi_het_han,
    xep: (r) => xepVao(r),
  })

  return (
    <div className="flex flex-col gap-3">
      <FilterBar>
        <SearchInput value={q} onChange={setQ} placeholder="Họ tên, số định danh" />
        <FilterSelect label="Vai trò" value={vt} onChange={setVt} options={demLuaChon(rows, (r) => r.xep_vao ?? CHUA_XEP, vaiTro)} />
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
        <Card className="py-0">
          <Table>
            <TableHeader className="bg-muted/50">
              <TableRow>
                <SortableHead label="Họ tên" k="ten" sort={sort} onSort={toggle} className="pl-4" />
                <TableHead className="hidden sm:table-cell">Số định danh</TableHead>
                <TableHead className="hidden lg:table-cell xl:hidden 2xl:table-cell">Làm được</TableHead>
                <SortableHead label="Chứng chỉ đến" k="cc" sort={sort} onSort={toggle} className="hidden md:table-cell" />
                <SortableHead label="Xếp vào" k="xep" sort={sort} onSort={toggle} className="pr-4" />
              </TableRow>
            </TableHeader>
            <TableBody>
              {gomNhom(sorted, (r) => r.xep_vao ?? CHUA_XEP, [CHUA_XEP, ...vaiTro]).map((n) => (
                <React.Fragment key={n.ten}>
                  <GroupRow ten={n.ten} so={n.ds.length} dong={dong.has(n.ten)} onToggle={() => doi(n.ten)} />
                  {!dong.has(n.ten) &&
                    n.ds.map((r) => (
                      <TableRow key={`${r.nguoi.ho_ten}-${r.nguoi.so_dinh_danh ?? ""}`}>
                        <TableCell className="pl-4 whitespace-normal">
                          <div className="font-medium">{r.nguoi.ho_ten}</div>
                          <div className="so text-xs text-muted-foreground md:hidden">
                            <span className="sm:hidden">{r.nguoi.so_dinh_danh ?? "Chưa có số định danh"} · </span>
                            {r.nguoi.chung_chi_het_han ? `Chứng chỉ đến ${ngay(r.nguoi.chung_chi_het_han)}` : "Chưa có chứng chỉ"}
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
                        <TableCell className="pr-4 whitespace-normal">
                          {r.xep_vao ? (
                            <Badge variant="secondary">{r.xep_vao}</Badge>
                          ) : r.tinh_trang === "Dự phòng" ? (
                            <Badge variant="outline">Dự phòng</Badge>
                          ) : (
                            <span className="text-sm text-destructive">{r.tinh_trang}</span>
                          )}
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
        Hiển thị {sorted.length}/{rows.length} người.
      </p>
    </div>
  )
}
