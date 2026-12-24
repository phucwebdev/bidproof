"use client"

import * as React from "react"

import { Badge } from "@/components/ui/badge"
import { Card } from "@/components/ui/card"
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from "@/components/ui/table"
import { ExportCsvButton } from "@/components/shared/export-csv"
import { FilterBar, FilterSelect, KHUNG_BANG, SearchInput, SoDong, khop } from "@/components/shared/filter-bar"
import { NoResults } from "@/components/shared/no-results"
import { SortableHead, useSort } from "@/components/shared/sortable"
import { ChiTietNhaThau } from "@/features/doi-thu/chi-tiet-nha-thau"
import { NhanNhaThau } from "@/features/doi-thu/nut-danh-dau"
import { ngay, pt, ty } from "@/lib/format"
import type { NhaThau } from "@/lib/types"

const LOC: Record<string, (n: NhaThau) => boolean> = {
  "Đã đánh dấu": (n) => n.danh_dau === "doi_thu",
  "Từng trúng ở bên này": (n) => n.cung_ben > 0,
  "Cùng tỉnh": (n) => n.cung_tinh > 0,
}

/** Thứ tự mặc định do backend xếp theo khả năng dự. */
export function BangDoiThu({ rows, minh, maGoi, sua }: { rows: NhaThau[]; minh: NhaThau | null; maGoi: string; sua: boolean }) {
  const [q, setQ] = React.useState("")
  const [nhom, setNhom] = React.useState("")
  const [mo, setMo] = React.useState<string | null>(null)
  const loc = rows.filter((n) => (!nhom || LOC[nhom](n)) && khop(`${n.ten} ${n.tinh}`, q))
  const { sorted, sort, toggle } = useSort(loc, {
    viec: (n) => n.cung_viec,
    ben: (n) => n.cung_ben,
    tinh: (n) => n.cung_tinh,
    lon: (n) => n.lon_nhat,
    giam: (n) => n.giam_giua,
  })
  const dong = (n: NhaThau) => (
    <TableRow key={n.ten} onClick={() => !n.la_minh && setMo(n.ten)} className={n.la_minh ? "bg-muted/50" : "cursor-pointer"}>
      <TableCell className="whitespace-normal">
        {n.la_minh ? (
          <span className="font-medium">{n.ten}</span>
        ) : (
          <button
            type="button"
            className="text-left font-medium text-pretty outline-none hover:text-primary focus-visible:text-primary focus-visible:underline"
            onClick={() => setMo(n.ten)}
          >
            {n.ten}
          </button>
        )}
        <div className="mt-1 flex flex-wrap gap-1.5 empty:hidden">
          {n.la_minh && <Badge variant="secondary">Mình</Badge>}
          <NhanNhaThau n={n} />
        </div>
        <div className="so mt-1 text-xs text-muted-foreground md:hidden">
          Lớn nhất {n.lon_nhat ? ty(n.lon_nhat) : "chưa rõ"} · giảm {n.giam_giua !== null ? pt(n.giam_giua) : "chưa rõ"}
        </div>
      </TableCell>
      <TableCell className="so text-right">{n.cung_viec}</TableCell>
      <TableCell className="so text-right max-[359px]:hidden">{n.cung_ben}</TableCell>
      <TableCell className="so hidden text-right xl:table-cell">{n.cung_tinh}</TableCell>
      <TableCell className="so hidden text-right md:table-cell">{n.lon_nhat ? ty(n.lon_nhat) : "Chưa rõ"}</TableCell>
      <TableCell className="so hidden text-right md:table-cell">{n.giam_giua !== null ? pt(n.giam_giua) : "Chưa rõ"}</TableCell>
      <TableCell className="so hidden text-right xl:table-cell">{n.gan_nhat ? ngay(n.gan_nhat) : "Chưa rõ"}</TableCell>
    </TableRow>
  )

  return (
    <div className={KHUNG_BANG}>
      <FilterBar
        trai={
          <ExportCsvButton
            filename="bidproof-doi-thu.csv"
            headers={["Nhà thầu", "Cùng loại việc", "Cùng bên mời thầu", "Cùng tỉnh", "Gói lớn nhất", "Giảm khi trúng", "Trúng gần nhất"]}
            rows={sorted.map((n) => [n.ten, n.cung_viec, n.cung_ben, n.cung_tinh, n.lon_nhat, n.giam_giua !== null ? pt(n.giam_giua) : "", ngay(n.gan_nhat)])}
          />
        }
      >
        <SearchInput value={q} onChange={setQ} placeholder="Tìm nhà thầu" />
        <FilterSelect label="Nhóm" value={nhom} onChange={setNhom} options={Object.keys(LOC)} className="col-span-2" />
      </FilterBar>
      {loc.length === 0 ? (
        <NoResults
          what="nhà thầu"
          onReset={() => {
            setQ("")
            setNhom("")
          }}
        />
      ) : (
        <Card className="py-0">
          <Table>
            <TableHeader>
              <TableRow>
                <TableHead>Nhà thầu</TableHead>
                <SortableHead label="Cùng việc" k="viec" sort={sort} onSort={toggle} align="right" />
                <SortableHead label="Cùng bên" k="ben" sort={sort} onSort={toggle} align="right" className="max-[359px]:hidden" />
                <SortableHead label="Cùng tỉnh" k="tinh" sort={sort} onSort={toggle} align="right" className="hidden xl:table-cell" />
                <SortableHead label="Gói lớn nhất" k="lon" sort={sort} onSort={toggle} align="right" className="hidden md:table-cell" />
                <SortableHead label="Giảm khi trúng" k="giam" sort={sort} onSort={toggle} align="right" className="hidden md:table-cell" />
                <TableHead className="hidden text-right xl:table-cell">Gần nhất</TableHead>
              </TableRow>
            </TableHeader>
            <TableBody>
              {minh && dong(minh)}
              {sorted.map(dong)}
            </TableBody>
          </Table>
        </Card>
      )}
      <SoDong hien={loc.length} tong={rows.length} />
      <ChiTietNhaThau n={rows.find((n) => n.ten === mo) ?? null} minh={minh} maGoi={maGoi} sua={sua} dong={() => setMo(null)} />
    </div>
  )
}
