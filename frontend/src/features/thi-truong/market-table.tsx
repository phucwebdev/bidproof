"use client"

import * as React from "react"

import { Badge } from "@/components/ui/badge"
import { Card } from "@/components/ui/card"
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from "@/components/ui/table"
import { ExportCsvButton } from "@/components/shared/export-csv"
import { FilterBar, KHUNG_BANG, FilterSelect, SearchInput, SoDong, khop } from "@/components/shared/filter-bar"
import { NoResults } from "@/components/shared/no-results"
import { SortableHead, useSort } from "@/components/shared/sortable"
import { SourceLink } from "@/components/shared/source-link"
import type { DuLieu } from "@/lib/types"

type Goi = DuLieu["ck"]["goi_tuong_tu"][number]
const hoa = (s: string) => s.charAt(0).toUpperCase() + s.slice(1)
const tyStr = (n: number) => `${n.toString().replace(".", ",")} tỷ`

export function MarketTable({ rows }: { rows: Goi[] }) {
  const [q, setQ] = React.useState("")
  const [loai, setLoai] = React.useState("")
  const dsLoai = [...new Set(rows.map((g) => hoa(g.loai_gia)))]
  const loc = rows.filter((g) => (!loai || hoa(g.loai_gia) === loai) && khop(`${g.goi} ${g.nha_thau}`, q))
  const { sorted, sort, toggle } = useSort(loc, {
    goi: (g) => g.goi,
    giaGoi: (g) => g.gia_goi_ty,
    giaNt: (g) => g.gia_nha_thau_ty,
    soNt: (g) => g.so_nha_thau,
  })

  return (
    <div className={KHUNG_BANG}>
      <FilterBar
        trai={
          <>
        <ExportCsvButton
          filename="bidproof-thi-truong.csv"
          headers={["Gói thầu", "Nhà thầu", "Giá gói", "Giá nhà thầu", "Loại giá", "Số nhà thầu", "Nguồn"]}
          rows={sorted.map((g) => [
            g.goi,
            g.nha_thau,
            tyStr(g.gia_goi_ty),
            tyStr(g.gia_nha_thau_ty),
            hoa(g.loai_gia),
            g.so_nha_thau,
            g.nguon,
          ])}
        />
          </>
        }
      >
        <SearchInput value={q} onChange={setQ} placeholder="Tìm gói" />
        <FilterSelect label="Loại giá" value={loai} onChange={setLoai} options={dsLoai} />
      </FilterBar>
      {loc.length === 0 ? (
        <NoResults
          what="gói"
          onReset={() => {
            setQ("")
            setLoai("")
          }}
        />
      ) : (
        <Card className="py-0">
          <Table>
            <TableHeader>
              <TableRow>
                <SortableHead label="Gói thầu" k="goi" sort={sort} onSort={toggle} />
                <TableHead className="hidden xl:table-cell">Nhà thầu</TableHead>
                <SortableHead label="Giá gói" k="giaGoi" sort={sort} onSort={toggle} align="right" className="hidden sm:table-cell" />
                <SortableHead label="Giá nhà thầu" k="giaNt" sort={sort} onSort={toggle} align="right" />
                <TableHead className="hidden sm:table-cell">Loại giá</TableHead>
                <SortableHead label="Số nhà thầu" k="soNt" sort={sort} onSort={toggle} align="right" className="hidden md:table-cell" />
                <TableHead className="hidden sm:table-cell">
                  <span className="sr-only">Liên kết nguồn</span>
                </TableHead>
              </TableRow>
            </TableHeader>
            <TableBody>
              {sorted.map((g) => (
                <TableRow key={g.goi + g.nguon}>
                  <TableCell className="whitespace-normal">
                    <div className="font-medium text-foreground">{g.goi}</div>
                    <div className="text-xs text-muted-foreground xl:hidden">{g.nha_thau}</div>
                    <div className="mt-1.5 flex flex-wrap items-center gap-x-3 gap-y-1 text-xs text-muted-foreground sm:hidden">
                      <span className="so">Gói {tyStr(g.gia_goi_ty)}</span>
                      <span>{hoa(g.loai_gia)}</span>
                      <SourceLink href={g.nguon} />
                    </div>
                  </TableCell>
                  <TableCell className="hidden whitespace-normal xl:table-cell">{g.nha_thau}</TableCell>
                  <TableCell className="so hidden text-right sm:table-cell">{tyStr(g.gia_goi_ty)}</TableCell>
                  <TableCell className="so text-right align-top sm:align-middle">{tyStr(g.gia_nha_thau_ty)}</TableCell>
                  <TableCell className="hidden sm:table-cell">
                    <Badge variant={g.loai_gia === "trúng" ? "secondary" : "outline"}>{hoa(g.loai_gia)}</Badge>
                  </TableCell>
                  <TableCell className="so hidden text-right md:table-cell">{g.so_nha_thau}</TableCell>
                  <TableCell className="hidden text-right sm:table-cell">
                    <SourceLink href={g.nguon} />
                  </TableCell>
                </TableRow>
              ))}
            </TableBody>
          </Table>
        </Card>
      )}
      <SoDong hien={sorted.length} tong={rows.length} />
    </div>
  )
}
