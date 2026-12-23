"use client"

import * as React from "react"
import { toast } from "sonner"

import { Card } from "@/components/ui/card"
import { Select, SelectContent, SelectGroup, SelectItem, SelectTrigger, SelectValue } from "@/components/ui/select"
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from "@/components/ui/table"
import { ExportCsvButton } from "@/components/shared/export-csv"
import { FilterBar, FilterSelect, SearchInput, demLuaChon, khop } from "@/components/shared/filter-bar"
import { GroupRow, gomNhom, useNhomDong } from "@/components/shared/group-rows"
import { NoResults } from "@/components/shared/no-results"
import { SortableHead, useSort } from "@/components/shared/sortable"
import { StatusBadge } from "@/components/shared/status-badge"
import { useLuu } from "@/hooks/use-luu"
import { luuTrangThai } from "@/lib/actions"
import { conNgay, ngay } from "@/lib/format"
import type { DongYeuCau, Toi } from "@/lib/types"
import { cn } from "@/lib/utils"

const GOM = ["Hạn xong", "Phòng", "Trạng thái", "Không gom"] as const
const MOC_HAN = ["Quá hạn", "Trong 7 ngày", "8 đến 14 ngày", "Sau 14 ngày"] as const
const mocHan = (han: string) => {
  const con = conNgay(han)
  return con < 0 ? MOC_HAN[0] : con <= 7 ? MOC_HAN[1] : con <= 14 ? MOC_HAN[2] : MOC_HAN[3]
}

const nguoiCua = (r: DongYeuCau) => r.yc.nguoi || "Chưa giao"
const TRANG_THAI = ["Chưa làm", "Đang chờ", "Đã gửi"] as const

// Quá hạn tô đỏ, trong 7 ngày tô cam (cần người xem), còn lại chữ phụ.
function ConLai({ con, className }: { con: number; className?: string }) {
  const mau = con < 0 ? "text-destructive" : con <= 7 ? "text-warning" : "text-muted-foreground"
  return <span className={cn("so block text-xs", mau, className)}>{con < 0 ? "Quá hạn" : `còn ${con} ngày`}</span>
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
  const { dong, doi: doiNhom } = useNhomDong()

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
    (r) => (gom === "Hạn xong" ? mocHan(r.han) : gom === "Phòng" ? r.yc.phong : gom === "Trạng thái" ? trangThai(r) : ""),
    gom === "Hạn xong" ? MOC_HAN : gom === "Trạng thái" ? TRANG_THAI : undefined,
  )

  return (
    <div className="flex flex-col gap-4">
      <FilterBar>
        <SearchInput value={q} onChange={setQ} placeholder="Việc, người phụ trách" />
        <FilterSelect label="Trạng thái" value={tab} onChange={setTab} options={demLuaChon(rows, trangThai, TRANG_THAI)} />
        <FilterSelect label="Phụ trách" value={nguoi} onChange={setNguoi} options={demLuaChon(rows, nguoiCua)} />
        <FilterSelect label="Phòng" value={phong} onChange={setPhong} options={demLuaChon(rows, (r) => r.yc.phong)} />
        <FilterSelect label="Gom theo" value={gom} onChange={setGom} options={[...GOM]} tatCa={null} />
        <ExportCsvButton
          filename="bidproof-viec.csv"
          headers={["Mã", "Hạn", "Việc", "Lý do", "Phụ trách", "Phòng", "Kết luận", "Trạng thái"]}
          rows={sorted.map((r) => [r.yc.ma, ngay(r.han), r.yc.giay_to, r.kq.ly_do, r.yc.nguoi, r.yc.phong, r.kq.ket_luan, trangThai(r)])}
        />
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
        <Card className="py-0">
          <Table>
            <TableHeader className="bg-muted/50">
              <TableRow>
                <SortableHead label="Hạn" k="han" sort={sort} onSort={toggle} className="hidden w-28 pl-4 sm:table-cell" />
                <SortableHead label="Việc" k="viec" sort={sort} onSort={toggle} className="pl-4 sm:pl-2" />
                <SortableHead label="Phụ trách" k="nguoi" sort={sort} onSort={toggle} className="hidden w-40 md:table-cell" />
                <TableHead className="hidden w-40 xl:table-cell">Kết luận</TableHead>
                <SortableHead label="Trạng thái" k="tt" sort={sort} onSort={toggle} className="w-32 pr-4 sm:w-36" />
              </TableRow>
            </TableHeader>
            <TableBody>
              {nhom.map((n) => (
                <React.Fragment key={n.ten}>
                  {n.ten && <GroupRow ten={n.ten} so={n.ds.length} dong={dong.has(n.ten)} onToggle={() => doiNhom(n.ten)} />}
                  {!dong.has(n.ten) &&
                    n.ds.map((r) => {
                      const con = conNgay(r.han)
                      return (
                        <TableRow key={r.yc.ma}>
                          <TableCell className="hidden pl-4 align-top sm:table-cell">
                            <div className="so font-medium">{ngay(r.han)}</div>
                            <ConLai con={con} />
                          </TableCell>
                          <TableCell className="pl-4 align-top whitespace-normal sm:pl-2">
                            <div className="flex flex-wrap items-center gap-x-2 gap-y-1">
                              <span className="font-medium">{r.yc.giay_to}</span>
                              <span className="xl:hidden">
                                <StatusBadge value={r.kq.ket_luan} />
                              </span>
                            </div>
                            <div className="mt-0.5 line-clamp-3 text-xs text-muted-foreground" title={r.kq.ly_do}>
                              {r.kq.ly_do}
                            </div>
                            <div className="mt-1 flex flex-col text-xs text-muted-foreground md:hidden">
                              <span className="flex gap-1.5 sm:hidden">
                                <span className="so font-medium text-foreground">{ngay(r.han)}</span>
                                <ConLai con={con} />
                              </span>
                              <span>
                                {nguoiCua(r)} · {r.yc.phong}
                              </span>
                            </div>
                          </TableCell>
                          <TableCell className="hidden align-top whitespace-normal md:table-cell">
                            <div>{nguoiCua(r)}</div>
                            <div className="text-xs text-muted-foreground">{r.yc.phong}</div>
                          </TableCell>
                          <TableCell className="hidden align-top xl:table-cell">
                            <StatusBadge value={r.kq.ket_luan} />
                          </TableCell>
                          <TableCell className="pr-4 align-top">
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
                    })}
                </React.Fragment>
              ))}
            </TableBody>
          </Table>
        </Card>
      )}
      <p className="text-xs text-muted-foreground">
        Hiển thị {sorted.length}/{rows.length} việc.
      </p>
    </div>
  )
}
