"use client"

import * as React from "react"
import { useRouter } from "next/navigation"
import { Rows3Icon } from "lucide-react"

import { Badge } from "@/components/ui/badge"
import { Button } from "@/components/ui/button"
import { Sheet, SheetContent } from "@/components/ui/sheet"
import { TableCell, TableHead, TableRow } from "@/components/ui/table"
import { ExportCsvButton } from "@/components/shared/export-csv"
import { FilterBar, FilterSelect, KHUNG_BANG, SearchInput, SoDong, demLuaChon, khop } from "@/components/shared/filter-bar"
import { GroupTables, gomNhom, type MauNhom } from "@/components/shared/group-tables"
import { NoResults } from "@/components/shared/no-results"
import { Person } from "@/components/shared/person"
import { ChiTietViec } from "@/features/viec/chi-tiet-viec"
import { TEN_TRANG_THAI, choToi, conVuong } from "@/features/viec/trang-thai"
import { conNgay, ngay } from "@/lib/format"
import type { GiayToNop, NguoiDung } from "@/lib/types"
import { cn } from "@/lib/utils"

const THU_TU = Object.values(TEN_TRANG_THAI)
const GOM = ["Theo trạng thái", "Theo phòng", "Theo hạn"] as const
const MOC_HAN = ["Quá hạn", "Trong 7 ngày", "Sau 7 ngày", "Đã duyệt"] as const
const MAU_NHOM: Record<string, MauNhom> = {
  "Còn nghi vấn": "destructive",
  "Quá hạn": "destructive",
  "Chưa nộp": "warning",
  "Trong 7 ngày": "warning",
  "Đang đọc": "info",
  "Đã duyệt": "success",
}
const AI = ["Chờ tôi", "Của tôi"] as const

const nguoiCua = (g: GiayToNop) => g.nguoi || "Chưa giao"
const mocHan = (g: GiayToNop) => {
  if (g.trang_thai === "da_duyet") return MOC_HAN[3]
  const con = conNgay(g.han)
  return con < 0 ? MOC_HAN[0] : con <= 7 ? MOC_HAN[1] : MOC_HAN[2]
}
const nutCua = (g: GiayToNop) => (g.duyet_duoc ? "Duyệt" : g.cua_toi && g.trang_thai === "chua_nop" ? "Nộp" : g.cua_toi && g.trang_thai === "con_nghi_van" ? "Xử lý" : "Xem")

function Han({ g, className }: { g: GiayToNop; className?: string }) {
  const con = conNgay(g.han)
  const xong = g.trang_thai === "da_duyet"
  return (
    <span className={cn("so", className)}>
      {ngay(g.han)}
      {!xong && con <= 7 && <span className={con < 0 ? "text-destructive" : "text-warning"}>{con < 0 ? " · quá hạn" : ` · ${con} ngày`}</span>}
    </span>
  )
}

function Vuong({ g }: { g: GiayToNop }) {
  const ds = g.nghi_van.filter(conVuong)
  const so = ds.filter((n) => n.muc === "do").length
  if (!g.tep || g.trang_thai === "dang_doc") return <span className="text-muted-foreground">Chưa soi</span>
  if (!ds.length) return g.trang_thai === "con_nghi_van" ? <Badge variant="warning">Kiểm số</Badge> : <span className="text-muted-foreground">Không còn</span>
  return (
    <span className="flex flex-wrap gap-1">
      {so > 0 && <Badge variant="destructive">{so} sai</Badge>}
      {ds.length - so > 0 && <Badge variant="outline">{ds.length - so} chưa rõ</Badge>}
    </span>
  )
}

export function BangViec({ rows, maGoi, nguoi, moDau }: { rows: GiayToNop[]; maGoi: string; nguoi: NguoiDung[]; moDau: string | null }) {
  const router = useRouter()
  const [mo, setMo] = React.useState(moDau)
  const [q, setQ] = React.useState("")
  // Mở ra thấy việc đang chờ mình trước; không có gì chờ thì thấy tất cả.
  const [ai, setAi] = React.useState<string>(() => (!moDau && rows.some(choToi) ? AI[0] : ""))
  const [tt, setTt] = React.useState("")
  const [phong, setPhong] = React.useState("")
  const [phuTrach, setPhuTrach] = React.useState("")
  const [gom, setGom] = React.useState<string>(GOM[0])

  // Máy đọc tệp ở nền: hỏi lại đến khi xong.
  const dangDoc = rows.some((g) => g.trang_thai === "dang_doc")
  React.useEffect(() => {
    if (!dangDoc) return
    const hen = setInterval(() => router.refresh(), 2500)
    return () => clearInterval(hen)
  }, [dangDoc, router])

  const loc = rows
    .filter(
      (g) =>
        (!ai || (ai === AI[0] ? choToi(g) : g.cua_toi)) &&
        (!tt || TEN_TRANG_THAI[g.trang_thai] === tt) &&
        (!phong || g.phong === phong) &&
        (!phuTrach || nguoiCua(g) === phuTrach) &&
        khop(`${g.ma} ${g.giay_to} ${g.noi_dung} ${g.nguoi}`, q),
    )
    .sort((a, b) => a.han.localeCompare(b.han))
  const nhom =
    gom === GOM[1]
      ? gomNhom(loc, (g) => g.phong)
      : gom === GOM[2]
        ? gomNhom(loc, mocHan, MOC_HAN)
        : gomNhom(loc, (g) => TEN_TRANG_THAI[g.trang_thai], THU_TU)
  const dangMo = rows.find((g) => g.ma === mo)

  return (
    <div className={KHUNG_BANG}>
      <FilterBar
        trai={
          <>
            <ExportCsvButton
              filename="bidproof-viec.csv"
              headers={["Mã", "Hạn", "Giấy tờ", "Phụ trách", "Phòng", "Trạng thái", "Nghi vấn còn lại"]}
              rows={loc.map((g) => [
                g.ma,
                ngay(g.han),
                g.giay_to,
                nguoiCua(g),
                g.phong,
                TEN_TRANG_THAI[g.trang_thai],
                g.nghi_van
                  .filter(conVuong)
                  .map((n) => `${n.tieu_de}: ${n.noi_dung}`)
                  .join("; "),
              ])}
            />
            <FilterSelect label="Gom theo" value={gom} onChange={setGom} options={[...GOM]} icon={Rows3Icon} tatCa={null} />
          </>
        }
      >
        <SearchInput value={q} onChange={setQ} placeholder="Tìm giấy tờ" />
        <FilterSelect
          label="Việc của ai"
          value={ai}
          onChange={setAi}
          options={[
            { value: AI[0], label: AI[0], so: rows.filter(choToi).length },
            { value: AI[1], label: AI[1], so: rows.filter((g) => g.cua_toi).length },
          ]}
        />
        <FilterSelect label="Trạng thái" value={tt} onChange={setTt} options={demLuaChon(rows, (g) => TEN_TRANG_THAI[g.trang_thai], THU_TU)} />
        <FilterSelect label="Phòng" value={phong} onChange={setPhong} options={demLuaChon(rows, (g) => g.phong)} />
        <FilterSelect label="Phụ trách" value={phuTrach} onChange={setPhuTrach} options={demLuaChon(rows, nguoiCua)} />
      </FilterBar>

      {loc.length === 0 ? (
        <NoResults
          what="việc"
          onReset={() => {
            setQ("")
            setAi("")
            setTt("")
            setPhong("")
            setPhuTrach("")
          }}
        />
      ) : (
        <GroupTables
          nhom={nhom}
          mau={(ten) => MAU_NHOM[ten] ?? "primary"}
          dau={
            <TableRow>
              <TableHead>Giấy tờ</TableHead>
              <TableHead className="hidden w-44 sm:table-cell">Hạn nộp</TableHead>
              <TableHead className="hidden w-48 lg:table-cell">Phụ trách</TableHead>
              <TableHead className="hidden w-44 md:table-cell">Nghi vấn</TableHead>
              <TableHead className="w-24">
                <span className="sr-only">Mở</span>
              </TableHead>
            </TableRow>
          }
          dong={(g) => (
            <TableRow key={g.ma} onClick={() => setMo(g.ma)} className="cursor-pointer">
              <TableCell className="whitespace-normal">
                <div className="font-medium text-pretty">{g.giay_to || g.noi_dung}</div>
                <div className="mt-0.5 flex flex-col gap-1 text-xs text-muted-foreground lg:hidden">
                  <span>{nguoiCua(g)}</span>
                  <Han g={g} className="sm:hidden" />
                </div>
                {g.tep && (
                  <div className="mt-1 md:hidden">
                    <Vuong g={g} />
                  </div>
                )}
              </TableCell>
              <TableCell className="hidden sm:table-cell">
                <Han g={g} />
              </TableCell>
              <TableCell className="hidden whitespace-normal lg:table-cell">
                <Person name={nguoiCua(g)} />
              </TableCell>
              <TableCell className="hidden whitespace-normal md:table-cell">
                <Vuong g={g} />
              </TableCell>
              <TableCell className="text-right">
                <Button
                  size="sm"
                  variant={choToi(g) ? "default" : "outline"}
                  aria-label={`${nutCua(g)} ${g.giay_to}`}
                  onClick={(e) => {
                    e.stopPropagation()
                    setMo(g.ma)
                  }}
                >
                  {nutCua(g)}
                </Button>
              </TableCell>
            </TableRow>
          )}
        />
      )}
      <SoDong hien={loc.length} tong={rows.length} />

      <Sheet open={!!dangMo} onOpenChange={(o) => !o && setMo(null)}>
        <SheetContent className="w-full! gap-0 overflow-y-auto sm:w-[32rem]! sm:max-w-none!">
          {dangMo && <ChiTietViec key={dangMo.ma} g={dangMo} maGoi={maGoi} nguoi={nguoi} />}
        </SheetContent>
      </Sheet>
    </div>
  )
}
