"use client"

import * as React from "react"

import { Badge } from "@/components/ui/badge"
import { Card } from "@/components/ui/card"
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from "@/components/ui/table"
import { ExportCsvButton } from "@/components/shared/export-csv"
import { FilterBar, FilterSelect, SearchInput, khop } from "@/components/shared/filter-bar"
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
    <div className="flex flex-col gap-3">
      <FilterBar>
        <SearchInput value={q} onChange={setQ} placeholder="Tên gói, nhà thầu" />
        <FilterSelect label="Loại giá" value={loai} onChange={setLoai} options={dsLoai} />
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
            <TableHeader className="bg-muted/50">
              <TableRow>
                <SortableHead label="Gói thầu" k="goi" sort={sort} onSort={toggle} className="pl-4" />
                <TableHead className="hidden lg:table-cell">Nhà thầu</TableHead>
                <SortableHead label="Giá gói" k="giaGoi" sort={sort} onSort={toggle} align="right" className="hidden sm:table-cell" />
                <SortableHead label="Giá nhà thầu" k="giaNt" sort={sort} onSort={toggle} align="right" className="pr-4 sm:pr-2" />
                <TableHead className="hidden sm:table-cell">Loại giá</TableHead>
                <SortableHead label="Số nhà thầu" k="soNt" sort={sort} onSort={toggle} align="right" className="hidden md:table-cell" />
                <TableHead className="hidden pr-4 sm:table-cell">
                  <span className="sr-only">Liên kết nguồn</span>
                </TableHead>
              </TableRow>
            </TableHeader>
            <TableBody>
              {sorted.map((g) => (
                <TableRow key={g.goi + g.nguon}>
                  <TableCell className="pl-4 whitespace-normal">
                    <div className="font-medium">{g.goi}</div>
                    <div className="text-xs text-muted-foreground lg:hidden">{g.nha_thau}</div>
                    <div className="mt-1.5 flex flex-wrap items-center gap-x-3 gap-y-1 text-xs text-muted-foreground sm:hidden">
                      <span className="so">Giá gói {tyStr(g.gia_goi_ty)}</span>
                      <span>{hoa(g.loai_gia)}</span>
                      <SourceLink href={g.nguon} />
                    </div>
                  </TableCell>
                  <TableCell className="hidden whitespace-normal lg:table-cell">{g.nha_thau}</TableCell>
                  <TableCell className="so hidden text-right sm:table-cell">{tyStr(g.gia_goi_ty)}</TableCell>
                  <TableCell className="so pr-4 text-right align-top sm:pr-2 sm:align-middle">{tyStr(g.gia_nha_thau_ty)}</TableCell>
                  <TableCell className="hidden sm:table-cell">
                    <Badge variant={g.loai_gia === "trúng" ? "secondary" : "outline"}>{hoa(g.loai_gia)}</Badge>
                  </TableCell>
                  <TableCell className="so hidden text-right md:table-cell">{g.so_nha_thau}</TableCell>
                  <TableCell className="hidden pr-4 text-right sm:table-cell">
                    <SourceLink href={g.nguon} />
                  </TableCell>
                </TableRow>
              ))}
            </TableBody>
          </Table>
        </Card>
      )}
      <p className="text-xs text-muted-foreground">
        Hiển thị {sorted.length}/{rows.length} gói.
      </p>
    </div>
  )
}
