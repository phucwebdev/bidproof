"use client"

import * as React from "react"
import { usePathname, useRouter } from "next/navigation"
import { RotateCcwIcon } from "lucide-react"

import { Button } from "@/components/ui/button"
import { Card } from "@/components/ui/card"
import { Switch } from "@/components/ui/switch"
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from "@/components/ui/table"
import { ExportCsvButton } from "@/components/shared/export-csv"
import { FilterBar, FilterSelect, KHUNG_BANG, SearchInput, SoDong, khop } from "@/components/shared/filter-bar"
import { NoResults } from "@/components/shared/no-results"
import { SortableHead, useSort } from "@/components/shared/sortable"
import { SourceLink } from "@/components/shared/source-link"
import { ngay, pt, ty } from "@/lib/format"
import type { GoiSoSanh } from "@/lib/types"
import { cn } from "@/lib/utils"

/** Hình thức và các gói bị bỏ nằm trên địa chỉ trang, backend tính lại. */
export function BangGoiTuongTu({ rows, hinhThuc, dsHinhThuc }: { rows: GoiSoSanh[]; hinhThuc: string; dsHinhThuc: string[] }) {
  const router = useRouter()
  const duong = usePathname()
  const [dangTinh, startTransition] = React.useTransition()
  const [q, setQ] = React.useState("")
  const bo = rows.filter((g) => g.bo).map((g) => g.ma)
  const di = (ht: string, ds: string[]) => {
    const p = new URLSearchParams({ hinh_thuc: ht })
    if (ds.length) p.set("bo", ds.join(","))
    startTransition(() => router.replace(`${duong}?${p}`, { scroll: false }))
  }
  const loc = rows.filter((g) => khop(`${g.ten} ${g.ben_moi_thau} ${g.nha_thau.join(" ")}`, q))
  const { sorted, sort, toggle } = useSort(loc, {
    ngay: (g) => g.ngay_dang,
    gia: (g) => g.gia_goi,
    giam: (g) => g.giam,
    so: (g) => g.so_nha_thau,
  })

  return (
    <div className={KHUNG_BANG}>
      <FilterBar
        trai={
          <>
            <ExportCsvButton
              filename="bidproof-goi-tuong-tu.csv"
              headers={["Gói thầu", "Bên mời thầu", "Ngày đăng", "Giá gói", "Giá trúng", "Giảm", "Số nhà thầu", "Bên trúng", "Tính", "Nguồn"]}
              rows={sorted.map((g) => [g.ten, g.ben_moi_thau, ngay(g.ngay_dang), g.gia_goi, g.gia_trung, pt(g.giam), g.so_nha_thau, g.nha_thau.join("; "), g.bo ? "Không" : "Có", g.nguon])}
            />
            {bo.length > 0 && (
              <Button variant="outline" disabled={dangTinh} onClick={() => di(hinhThuc, [])}>
                <RotateCcwIcon data-icon="inline-start" />
                Tính lại đủ
              </Button>
            )}
          </>
        }
      >
        <SearchInput value={q} onChange={setQ} placeholder="Tìm gói" />
        <FilterSelect label="Hình thức" value={hinhThuc} onChange={(v) => di(v, [])} options={dsHinhThuc} tatCa={null} className="col-span-2" />
      </FilterBar>
      {loc.length === 0 ? (
        <NoResults what="gói" onReset={q ? () => setQ("") : undefined} />
      ) : (
        <Card className={cn("py-0 transition-opacity", dangTinh && "opacity-60")} aria-busy={dangTinh}>
          <Table>
            <TableHeader>
              <TableRow>
                <TableHead>Gói thầu</TableHead>
                <SortableHead label="Ngày đăng" k="ngay" sort={sort} onSort={toggle} className="hidden lg:table-cell" />
                <SortableHead label="Giá gói" k="gia" sort={sort} onSort={toggle} align="right" className="hidden sm:table-cell" />
                <SortableHead label="Giảm" k="giam" sort={sort} onSort={toggle} align="right" />
                <SortableHead label="Số nhà thầu" k="so" sort={sort} onSort={toggle} align="right" className="hidden md:table-cell" />
                <TableHead className="hidden xl:table-cell">Bên trúng</TableHead>
                <TableHead className="w-14 text-right">Tính</TableHead>
              </TableRow>
            </TableHeader>
            <TableBody>
              {sorted.map((g) => (
                <TableRow key={g.ma} className={cn(g.bo && "text-muted-foreground")}>
                  <TableCell className="whitespace-normal">
                    <div className="flex items-start gap-1">
                      <span className="font-medium text-pretty">{g.ten}</span>
                      {g.nguon.startsWith("http") && <SourceLink href={g.nguon} />}
                    </div>
                    <div className="text-xs text-muted-foreground">
                      {g.ben_moi_thau}
                      <span className="so sm:hidden"> · {ty(g.gia_goi)}</span>
                    </div>
                  </TableCell>
                  <TableCell className="so hidden lg:table-cell">{ngay(g.ngay_dang)}</TableCell>
                  <TableCell className="so hidden text-right sm:table-cell">{ty(g.gia_goi)}</TableCell>
                  <TableCell className="so text-right">{pt(g.giam)}</TableCell>
                  <TableCell className="so hidden text-right md:table-cell">{g.so_nha_thau ?? "Chưa rõ"}</TableCell>
                  <TableCell className="hidden whitespace-normal xl:table-cell">{g.nha_thau.join(", ")}</TableCell>
                  <TableCell className="text-right">
                    <Switch
                      checked={!g.bo}
                      disabled={dangTinh}
                      aria-label={`Tính gói ${g.ten}`}
                      onCheckedChange={(v) => di(hinhThuc, v ? bo.filter((m) => m !== g.ma) : [...bo, g.ma])}
                    />
                  </TableCell>
                </TableRow>
              ))}
            </TableBody>
          </Table>
        </Card>
      )}
      <SoDong hien={loc.length} tong={rows.length} />
    </div>
  )
}
