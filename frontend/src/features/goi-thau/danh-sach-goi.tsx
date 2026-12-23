"use client"

import * as React from "react"

import { FilterBar, FilterSelect, SearchInput, khop } from "@/components/shared/filter-bar"
import { NoResults } from "@/components/shared/no-results"
import { Button } from "@/components/ui/button"
import { Card } from "@/components/ui/card"
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from "@/components/ui/table"
import { useLuu } from "@/hooks/use-luu"
import { moGoi } from "@/lib/actions/quy-trinh"
import { conNgay, ngay } from "@/lib/format"
import { TEN_BUOC, type GoiTomTat } from "@/lib/types"

export function DanhSachGoi({ ds }: { ds: GoiTomTat[] }) {
  const [q, setQ] = React.useState("")
  const [linhVuc, setLinhVuc] = React.useState("")
  const [buoc, setBuoc] = React.useState("")
  const [dangMo, startTransition] = useLuu()

  if (ds.length === 0) return <p className="text-sm text-muted-foreground">Chưa có gói thầu nào. Trưởng phòng thêm bạn vào gói thì gói sẽ hiện ở đây.</p>

  const loc = ds.filter(
    (g) => (!linhVuc || g.linh_vuc === linhVuc) && (!buoc || TEN_BUOC[g.buoc] === buoc) && khop(`${g.ten} ${g.ma} ${g.ben_moi_thau}`, q),
  )
  return (
    <div className="flex flex-col gap-3">
      <FilterBar>
        <SearchInput value={q} onChange={setQ} placeholder="Tên, mã, bên mời thầu" />
        <FilterSelect label="Lĩnh vực" value={linhVuc} onChange={setLinhVuc} options={[...new Set(ds.map((g) => g.linh_vuc).filter(Boolean))].sort()} />
        <FilterSelect label="Bước" value={buoc} onChange={setBuoc} options={[...new Set(ds.map((g) => TEN_BUOC[g.buoc]))]} />
      </FilterBar>
      {loc.length === 0 ? (
        <NoResults
          what="gói thầu"
          onReset={() => {
            setQ("")
            setLinhVuc("")
            setBuoc("")
          }}
        />
      ) : (
        <Card className="py-0">
          <Table>
            <TableHeader className="bg-muted/50">
              <TableRow>
                <TableHead className="pl-4">Gói thầu</TableHead>
                <TableHead className="hidden lg:table-cell">Lĩnh vực</TableHead>
                <TableHead className="hidden md:table-cell">Bước đang làm</TableHead>
                <TableHead className="hidden sm:table-cell">Đóng thầu</TableHead>
                <TableHead className="w-20 pr-4">
                  <span className="sr-only">Mở</span>
                </TableHead>
              </TableRow>
            </TableHeader>
            <TableBody>
              {loc.map((g) => {
                const con = conNgay(g.ngay_dong_thau)
                return (
                  <TableRow key={g.ma}>
                    <TableCell className="pl-4 align-top whitespace-normal">
                      <div className="font-medium">{g.ten}</div>
                      <div className="text-xs text-muted-foreground">
                        {g.ma} · {g.ben_moi_thau}
                      </div>
                      <div className="mt-1 text-xs md:hidden">
                        {TEN_BUOC[g.buoc]}
                        <span className="sm:hidden">, đóng thầu {ngay(g.ngay_dong_thau)}</span>
                      </div>
                    </TableCell>
                    <TableCell className="hidden align-top lg:table-cell">{g.linh_vuc || "Chưa ghi"}</TableCell>
                    <TableCell className="hidden align-top md:table-cell">{TEN_BUOC[g.buoc]}</TableCell>
                    <TableCell className="hidden align-top sm:table-cell">
                      <div className="so">{ngay(g.ngay_dong_thau)}</div>
                      <div className="so text-xs text-muted-foreground">{con < 0 ? "Đã đóng" : `còn ${con} ngày`}</div>
                    </TableCell>
                    <TableCell className="pr-4 text-right align-top">
                      <Button
                        variant="outline"
                        size="sm"
                        disabled={dangMo}
                        aria-label={`Mở gói ${g.ten}`}
                        onClick={() => startTransition(() => moGoi(g.ma))}
                      >
                        Mở
                      </Button>
                    </TableCell>
                  </TableRow>
                )
              })}
            </TableBody>
          </Table>
        </Card>
      )}
      <p className="text-xs text-muted-foreground">
        Hiển thị {loc.length}/{ds.length} gói.
      </p>
    </div>
  )
}
