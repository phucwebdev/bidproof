"use client"

import * as React from "react"

import { FilterBar, KHUNG_BANG, FilterSelect, SearchInput, SoDong, demLuaChon, khop } from "@/components/shared/filter-bar"
import { GroupTables, gomNhom } from "@/components/shared/group-tables"
import { NoResults } from "@/components/shared/no-results"
import { Button } from "@/components/ui/button"
import { TableCell, TableHead, TableRow } from "@/components/ui/table"
import { useLuu } from "@/hooks/use-luu"
import { moGoi } from "@/lib/actions/quy-trinh"
import { conNgay, ngay } from "@/lib/format"
import { TEN_BUOC, type GoiTomTat } from "@/lib/types"

const linhVucCua = (g: GoiTomTat) => g.linh_vuc || "Chưa xếp lĩnh vực"
const buocCua = (g: GoiTomTat) => TEN_BUOC[g.buoc]

export function DanhSachGoi({ ds }: { ds: GoiTomTat[] }) {
  const [q, setQ] = React.useState("")
  const [linhVuc, setLinhVuc] = React.useState("")
  const [buoc, setBuoc] = React.useState("")
  const [dangMo, startTransition] = useLuu()

  if (ds.length === 0) return <p className="text-sm text-muted-foreground">Chưa có gói thầu.</p>

  const loc = ds.filter(
    (g) => (!linhVuc || linhVucCua(g) === linhVuc) && (!buoc || buocCua(g) === buoc) && khop(`${g.ten} ${g.ma} ${g.ben_moi_thau}`, q),
  )
  return (
    <div className={KHUNG_BANG}>
      <FilterBar>
        <SearchInput value={q} onChange={setQ} placeholder="Tên, mã, bên mời thầu" />
        <FilterSelect label="Lĩnh vực" value={linhVuc} onChange={setLinhVuc} options={demLuaChon(ds, linhVucCua)} />
        <FilterSelect label="Bước" value={buoc} onChange={setBuoc} options={demLuaChon(ds, buocCua, Object.values(TEN_BUOC))} />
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
        <GroupTables
          nhom={gomNhom(loc, linhVucCua)}
          dau={
            <TableRow>
              <TableHead>Gói thầu</TableHead>
              <TableHead className="hidden w-56 xl:table-cell">Bên mời thầu</TableHead>
              <TableHead className="hidden w-44 md:table-cell">Bước</TableHead>
              <TableHead className="hidden w-28 sm:table-cell">Đóng thầu</TableHead>
              <TableHead className="hidden w-24 sm:table-cell">Còn</TableHead>
              <TableHead className="w-20">
                <span className="sr-only">Mở</span>
              </TableHead>
            </TableRow>
          }
          dong={(g) => {
            const con = conNgay(g.ngay_dong_thau)
            return (
              <TableRow key={g.ma}>
                <TableCell className="whitespace-normal">
                  <div className="font-medium text-foreground">{g.ten}</div>
                  <div className="text-xs text-muted-foreground">
                    {g.ma}
                    <span className="xl:hidden"> · {g.ben_moi_thau}</span>
                  </div>
                  <div className="mt-1 text-xs md:hidden">
                    {TEN_BUOC[g.buoc]}
                    <span className="sm:hidden">, đóng thầu {ngay(g.ngay_dong_thau)}</span>
                  </div>
                </TableCell>
                <TableCell className="hidden whitespace-normal xl:table-cell">{g.ben_moi_thau}</TableCell>
                <TableCell className="hidden md:table-cell">{TEN_BUOC[g.buoc]}</TableCell>
                <TableCell className="so hidden sm:table-cell">{ngay(g.ngay_dong_thau)}</TableCell>
                <TableCell className="so hidden sm:table-cell">{con < 0 ? "Đã đóng" : `${con} ngày`}</TableCell>
                <TableCell className="text-right">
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
          }}
        />
      )}
      <SoDong hien={loc.length} tong={ds.length} />
    </div>
  )
}
