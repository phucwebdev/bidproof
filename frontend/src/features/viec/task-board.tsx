"use client"

import * as React from "react"
import Link from "next/link"
import { Rows3Icon } from "lucide-react"
import { toast } from "sonner"

import { Select, SelectContent, SelectGroup, SelectItem, SelectTrigger, SelectValue } from "@/components/ui/select"
import { TableCell, TableHead, TableRow } from "@/components/ui/table"
import { ExportCsvButton } from "@/components/shared/export-csv"
import { FilterBar, KHUNG_BANG, FilterSelect, SearchInput, SoDong, demLuaChon, khop } from "@/components/shared/filter-bar"
import { GroupTables, gomNhom, type MauNhom } from "@/components/shared/group-tables"
import { NoResults } from "@/components/shared/no-results"
import { SortableHead, useSort } from "@/components/shared/sortable"
import { Person } from "@/components/shared/person"
import { StatusBadge } from "@/components/shared/status-badge"
import { useLuu } from "@/hooks/use-luu"
import { luuTrangThai } from "@/lib/actions"
import { conNgay, ngay } from "@/lib/format"
import type { DongYeuCau, Toi } from "@/lib/types"
import { cn } from "@/lib/utils"

const GOM = ["Theo hạn", "Theo phòng", "Theo trạng thái", "Không gom"] as const
const MOC_HAN = ["Quá hạn", "Trong 7 ngày", "8 đến 14 ngày", "Sau 14 ngày"] as const
const mocHan = (han: string) => {
  const con = conNgay(han)
  return con < 0 ? MOC_HAN[0] : con <= 7 ? MOC_HAN[1] : con <= 14 ? MOC_HAN[2] : MOC_HAN[3]
}

const nguoiCua = (r: DongYeuCau) => r.yc.nguoi || "Chưa giao"
const TRANG_THAI = ["Chưa làm", "Đang chờ", "Đã gửi"] as const

const MAU_NHOM: Record<string, MauNhom> = {
  [MOC_HAN[0]]: "destructive",
  [MOC_HAN[1]]: "warning",
  "Chưa làm": "destructive",
  "Đang chờ": "warning",
  "Đã gửi": "success",
}

// Quá hạn tô đỏ, trong 7 ngày tô cam (cần người xem), còn lại chữ phụ.
function ConLai({ con, className, gon }: { con: number; className?: string; /** Trong cột "Còn": bỏ chữ "còn". */ gon?: boolean }) {
  const mau = con < 0 ? "text-destructive" : con <= 7 ? "text-warning" : "text-muted-foreground"
  return <span className={cn("so block text-xs", mau, className)}>{con < 0 ? "Quá hạn" : `${gon ? "" : "còn "}${con} ngày`}</span>
}

export function TaskBoard({ rows, maGoi, toi }: { rows: DongYeuCau[]; maGoi: string; toi: Toi }) {
  // Trạng thái đã lưu nằm ở yc.trang_thai (backend ghép theo mã yêu cầu); khi đang lưu thì hiện lạc quan.
  const [tt, datLacQuan] = React.useOptimistic(
    React.useMemo(() => Object.fromEntries(rows.map((r) => [r.yc.ma, r.yc.trang_thai])), [rows]),
    (p: Record<string, string>, [k, v]: [string, string]) => ({ ...p, [k]: v }),
  )
  const [, startTransition] = useLuu()
  const doi = (r: DongYeuCau, v: string) =>
    startTransition(async () => {
      datLacQuan([r.yc.ma, v])
      const { loi } = await luuTrangThai(maGoi, r.yc.ma, v)
      if (loi) toast.error("Chưa lưu được trạng thái", { description: loi })
    })
  const [q, setQ] = React.useState("")
  const [phong, setPhong] = React.useState("")
  // Mở ra thấy việc của mình trước; không được giao việc nào thì thấy tất cả.
  const cuaToi = (r: DongYeuCau) => r.yc.nguoi_dung_id !== null && r.yc.nguoi_dung_id === toi.id
  const [nguoi, setNguoi] = React.useState(() => (rows.some(cuaToi) ? nguoiCua(rows.find(cuaToi)!) : ""))
  const duocDoi = (r: DongYeuCau) =>
    toi.quyen.includes("cap_nhat_viec") || (toi.quyen.includes("viec_phong_minh") && (r.yc.phong === toi.phong || cuaToi(r)))
  const [tab, setTab] = React.useState("")
  const [gom, setGom] = React.useState<string>(GOM[0])

  const trangThai = (r: DongYeuCau) => tt[r.yc.ma] ?? r.yc.trang_thai
  const loc = rows.filter(
    (r) => (!tab || trangThai(r) === tab) && (!phong || r.yc.phong === phong) && (!nguoi || nguoiCua(r) === nguoi) && khop(`${r.yc.giay_to} ${r.yc.nguoi} ${r.kq.ly_do}`, q),
  )
  const { sorted, sort, toggle } = useSort<DongYeuCau, "han" | "viec" | "nguoi" | "tt">(
    loc,
    {
      han: (r) => r.han,
      viec: (r) => r.yc.giay_to,
      nguoi: (r) => r.yc.nguoi,
      tt: (r) => TRANG_THAI.indexOf(trangThai(r) as (typeof TRANG_THAI)[number]),
    },
    { key: "han", dir: "asc" },
  )

  const nhom = gomNhom(
    sorted,
    (r) => (gom === "Theo hạn" ? mocHan(r.han) : gom === "Theo phòng" ? r.yc.phong : gom === "Theo trạng thái" ? trangThai(r) : ""),
    gom === "Theo hạn" ? MOC_HAN : gom === "Theo trạng thái" ? TRANG_THAI : undefined,
  )

  return (
    <div className={KHUNG_BANG}>
      <FilterBar
        trai={
          <>
            <ExportCsvButton
              filename="bidproof-viec.csv"
              headers={["Mã", "Hạn", "Việc", "Lý do", "Phụ trách", "Phòng", "Kết luận", "Trạng thái"]}
              rows={sorted.map((r) => [
                r.yc.ma,
                ngay(r.han),
                r.yc.giay_to,
                r.kq.ly_do,
                r.yc.nguoi,
                r.yc.phong,
                r.kq.ket_luan,
                trangThai(r),
              ])}
            />
            <FilterSelect label="Gom theo" value={gom} onChange={setGom} options={[...GOM]} icon={Rows3Icon} tatCa={null} />
          </>
        }
      >
        <SearchInput value={q} onChange={setQ} placeholder="Tìm việc" />
        <FilterSelect label="Trạng thái" value={tab} onChange={setTab} options={demLuaChon(rows, trangThai, TRANG_THAI)} />
        <FilterSelect label="Phụ trách" value={nguoi} onChange={setNguoi} options={demLuaChon(rows, nguoiCua)} />
        <FilterSelect label="Phòng" value={phong} onChange={setPhong} options={demLuaChon(rows, (r) => r.yc.phong)} />
      </FilterBar>

      {loc.length === 0 ? (
        <NoResults
          what="việc"
          onReset={() => {
            setQ("")
            setPhong("")
            setNguoi("")
            setTab("")
          }}
        />
      ) : (
        <GroupTables
          nhom={nhom}
          mau={(ten) => MAU_NHOM[ten] ?? "primary"}
          dau={
            <TableRow>
              <SortableHead label="Hạn" k="han" sort={sort} onSort={toggle} className="hidden w-28 sm:table-cell" />
              <TableHead className="hidden w-20 sm:table-cell">Còn</TableHead>
              <SortableHead label="Việc" k="viec" sort={sort} onSort={toggle} />
              <TableHead className="hidden xl:table-cell">Vướng</TableHead>
              <SortableHead label="Phụ trách" k="nguoi" sort={sort} onSort={toggle} className="hidden w-44 md:table-cell" />
              <TableHead className="hidden w-40 xl:table-cell">Kết luận</TableHead>
              <SortableHead label="Trạng thái" k="tt" sort={sort} onSort={toggle} className="w-36" />
            </TableRow>
          }
          dong={(r) => {
            const con = conNgay(r.han)
            return (
              <TableRow key={r.yc.ma}>
                <TableCell className="so hidden sm:table-cell">{ngay(r.han)}</TableCell>
                <TableCell className="hidden sm:table-cell">
                  <ConLai con={con} gon className="text-sm" />
                </TableCell>
                <TableCell className="whitespace-normal xl:min-w-52">
                  <div className="flex flex-wrap items-center gap-x-2 gap-y-1">
                    <Link href={`/yeu-cau?ma=${r.yc.ma}`} className="font-medium text-foreground hover:underline">
                      {r.yc.giay_to}
                    </Link>
                    <span className="xl:hidden">
                      <StatusBadge value={r.kq.ket_luan} />
                    </span>
                  </div>
                  <div className="mt-0.5 line-clamp-1 text-xs text-muted-foreground xl:hidden" title={r.kq.ly_do}>
                    {r.kq.ly_do}
                  </div>
                  <div className="mt-1 flex flex-col text-xs text-muted-foreground md:hidden">
                    <span className="flex gap-1.5 sm:hidden">
                      <span className="so text-foreground">{ngay(r.han)}</span>
                      <ConLai con={con} />
                    </span>
                    <span>{nguoiCua(r)}</span>
                  </div>
                </TableCell>
                <TableCell className="hidden whitespace-normal xl:table-cell" title={r.kq.ly_do}>
                  <span className="line-clamp-2">{r.kq.ly_do}</span>
                </TableCell>
                <TableCell className="hidden md:table-cell">
                  <Person name={nguoiCua(r)} />
                </TableCell>
                <TableCell className="hidden xl:table-cell">
                  <StatusBadge value={r.kq.ket_luan} />
                </TableCell>
                <TableCell className="py-1 align-top sm:align-middle">
                  <Select value={trangThai(r)} disabled={!duocDoi(r)} onValueChange={(v) => doi(r, v)}>
                    <SelectTrigger size="sm" aria-label={`Trạng thái của ${r.yc.giay_to}`} className="w-full">
                      <SelectValue />
                    </SelectTrigger>
                    <SelectContent>
                      <SelectGroup>
                        {TRANG_THAI.map((t) => (
                          <SelectItem key={t} value={t}>
                            {t}
                          </SelectItem>
                        ))}
                      </SelectGroup>
                    </SelectContent>
                  </Select>
                </TableCell>
              </TableRow>
            )
          }}
        />
      )}
      <SoDong hien={sorted.length} tong={rows.length} />
    </div>
  )
}
