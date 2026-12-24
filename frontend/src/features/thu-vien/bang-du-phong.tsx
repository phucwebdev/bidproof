"use client"

import * as React from "react"
import { CheckIcon, FileTextIcon, LifeBuoyIcon, Trash2Icon } from "lucide-react"
import { toast } from "sonner"

import { Badge } from "@/components/ui/badge"
import { Button } from "@/components/ui/button"
import { Empty, EmptyHeader, EmptyMedia, EmptyTitle } from "@/components/ui/empty"
import { Sheet, SheetContent, SheetDescription, SheetHeader, SheetTitle } from "@/components/ui/sheet"
import { TableCell, TableHead, TableRow } from "@/components/ui/table"
import { FilterBar, FilterSelect, KHUNG_BANG, SearchInput, SoDong, demLuaChon, khop } from "@/components/shared/filter-bar"
import { FormDialog, OChu } from "@/components/shared/form-dialog"
import { GroupTables, gomNhom, type MauNhom } from "@/components/shared/group-tables"
import { NoResults } from "@/components/shared/no-results"
import { NutTaiTep } from "@/components/shared/nut-tai-tep"
import { Person } from "@/components/shared/person"
import { TEN_LOAI_BAN, TEN_TRANG_THAI_BAN } from "@/features/thu-vien/ten"
import { useLuu } from "@/hooks/use-luu"
import { duyetBanDuPhong, traLaiBanDuPhong, xoaBanDuPhong } from "@/lib/actions/quy-trinh"
import { ngay } from "@/lib/format"
import type { BanDuPhong, TrangThaiBan } from "@/lib/types"

const THU_TU = Object.values(TEN_TRANG_THAI_BAN)
const MAU: Record<TrangThaiBan, MauNhom> = {
  het_han: "destructive",
  bi_tra_lai: "destructive",
  can_xin: "warning",
  chua_co_tep: "warning",
  cho_duyet: "primary",
  san_sang: "success",
}
const MAU_NHOM = Object.fromEntries(Object.entries(MAU).map(([k, v]) => [TEN_TRANG_THAI_BAN[k as TrangThaiBan], v]))

function HetHan({ b }: { b: BanDuPhong }) {
  if (!b.het_han) return <span className="text-muted-foreground">Không ghi</span>
  return <span className={`so ${b.trang_thai === "het_han" ? "text-destructive" : b.sap_het_han ? "text-warning" : ""}`}>{ngay(b.het_han)}</span>
}

export function BangDuPhong({ rows }: { rows: BanDuPhong[] }) {
  const [mo, setMo] = React.useState<number | null>(null)
  const [q, setQ] = React.useState("")
  const [giay, setGiay] = React.useState("")
  const [loai, setLoai] = React.useState("")
  const [phong, setPhong] = React.useState("")

  if (!rows.length)
    return (
      <Empty className="border py-10">
        <EmptyHeader>
          <EmptyMedia variant="icon">
            <LifeBuoyIcon />
          </EmptyMedia>
          <EmptyTitle>Chưa có bản dự phòng nào</EmptyTitle>
        </EmptyHeader>
      </Empty>
    )

  const loc = rows.filter(
    (b) =>
      (!giay || b.giay_to === giay) &&
      (!loai || TEN_LOAI_BAN[b.loai] === loai) &&
      (!phong || b.phong === phong) &&
      khop(`${b.giay_to} ${b.dung_khi} ${b.nguoi} ${b.ten_tep ?? ""}`, q),
  )
  const dangMo = rows.find((b) => b.id === mo)

  return (
    <div className={KHUNG_BANG}>
      <FilterBar>
        <SearchInput value={q} onChange={setQ} placeholder="Tìm bản dự phòng" />
        <FilterSelect label="Giấy tờ" value={giay} onChange={setGiay} options={demLuaChon(rows, (b) => b.giay_to)} />
        <FilterSelect label="Loại" value={loai} onChange={setLoai} options={demLuaChon(rows, (b) => TEN_LOAI_BAN[b.loai])} />
        <FilterSelect label="Phòng" value={phong} onChange={setPhong} options={demLuaChon(rows, (b) => b.phong)} />
      </FilterBar>
      {loc.length === 0 ? (
        <NoResults
          what="bản dự phòng"
          onReset={() => {
            setQ("")
            setGiay("")
            setLoai("")
            setPhong("")
          }}
        />
      ) : (
        <GroupTables
          nhom={gomNhom(loc, (b) => TEN_TRANG_THAI_BAN[b.trang_thai], THU_TU)}
          mau={(ten) => MAU_NHOM[ten] ?? "primary"}
          dau={
            <TableRow>
              <TableHead>Dùng khi</TableHead>
              <TableHead className="hidden w-56 md:table-cell">Thay cho</TableHead>
              <TableHead className="hidden w-32 lg:table-cell">Loại</TableHead>
              <TableHead className="hidden w-32 sm:table-cell">Hết hạn</TableHead>
              <TableHead className="hidden w-44 lg:table-cell">Người lo</TableHead>
              <TableHead className="w-24">
                <span className="sr-only">Mở</span>
              </TableHead>
            </TableRow>
          }
          dong={(b) => (
            <TableRow key={b.id} onClick={() => setMo(b.id)} className="cursor-pointer">
              <TableCell className="whitespace-normal">
                <div className="font-medium text-pretty">{b.dung_khi || TEN_LOAI_BAN[b.loai]}</div>
                <div className="text-xs text-muted-foreground md:hidden">{b.giay_to}</div>
              </TableCell>
              <TableCell className="hidden whitespace-normal md:table-cell">{b.giay_to}</TableCell>
              <TableCell className="hidden lg:table-cell">{TEN_LOAI_BAN[b.loai]}</TableCell>
              <TableCell className="hidden sm:table-cell">
                <HetHan b={b} />
              </TableCell>
              <TableCell className="hidden whitespace-normal lg:table-cell">
                <Person name={b.nguoi} />
              </TableCell>
              <TableCell className="text-right">
                <Button
                  size="sm"
                  variant={b.duyet_duoc ? "default" : "outline"}
                  aria-label={`${b.duyet_duoc ? "Duyệt" : "Xem"} ${b.giay_to}, ${b.dung_khi}`}
                  onClick={(e) => {
                    e.stopPropagation()
                    setMo(b.id)
                  }}
                >
                  {b.duyet_duoc ? "Duyệt" : "Xem"}
                </Button>
              </TableCell>
            </TableRow>
          )}
        />
      )}
      <SoDong hien={loc.length} tong={rows.length} />
      <Sheet open={!!dangMo} onOpenChange={(o) => !o && setMo(null)}>
        <SheetContent className="w-full! gap-0 overflow-y-auto sm:w-[28rem]! sm:max-w-none!">{dangMo && <ChiTiet key={dangMo.id} b={dangMo} />}</SheetContent>
      </Sheet>
    </div>
  )
}

function ChiTiet({ b }: { b: BanDuPhong }) {
  const [dangGui, startTransition] = useLuu()
  const [chacXoa, setChacXoa] = React.useState(false)
  const lam = (viec: () => Promise<{ loi: string | null }>, tot: string) =>
    startTransition(async () => {
      const { loi } = await viec()
      if (loi) toast.error("Chưa lưu được", { description: loi })
      else toast.success(tot)
    })
  const mau = { destructive: "destructive", warning: "warning", primary: "default", success: "success", info: "outline" } as const
  const dong: [string, React.ReactNode][] = [
    ["Loại", TEN_LOAI_BAN[b.loai]],
    ["Hết hạn", <HetHan key="h" b={b} />],
    ["Người lo", b.nguoi],
    ["Cần xong", b.han ? <span className="so">{ngay(b.han)}</span> : "Không ghi"],
    ["Dùng cho", b.goi ? "Gói này" : "Mọi gói"],
  ]
  return (
    <>
      <SheetHeader className="gap-2 pr-12">
        <div>
          <Badge variant={mau[MAU[b.trang_thai]]}>{TEN_TRANG_THAI_BAN[b.trang_thai]}</Badge>
        </div>
        <SheetTitle className="text-lg leading-snug text-pretty">{b.dung_khi || TEN_LOAI_BAN[b.loai]}</SheetTitle>
        <SheetDescription>Thay cho {b.giay_to}</SheetDescription>
      </SheetHeader>
      <div className="flex flex-col gap-4 border-t p-4">
        {b.tra_lai && (
          <p className="border-l-2 border-destructive pl-3 text-[13px]">
            <span className="text-muted-foreground">Cần sửa: </span>
            {b.tra_lai}
          </p>
        )}
        {b.ten_tep && (
          <a
            href={`/api/thu-vien/${b.id}/tep`}
            target="_blank"
            rel="noopener"
            className="flex items-center gap-3 rounded-lg border p-3 outline-none hover:bg-muted/60 focus-visible:ring-2 focus-visible:ring-ring"
          >
            <FileTextIcon className="size-5 shrink-0 text-primary" aria-hidden />
            <span className="truncate font-medium">{b.ten_tep}</span>
          </a>
        )}
        {b.ten_nguoi_duyet && b.trang_thai === "san_sang" && (
          <p className="flex items-center gap-1.5 text-[13px] text-success">
            <CheckIcon className="size-4" aria-hidden />
            {b.ten_nguoi_duyet} đã duyệt
          </p>
        )}
        {b.cua_toi && (
          <div>
            <NutTaiTep duong={`/api/thu-vien/${b.id}/tep`} label={`Tệp dự phòng ${b.giay_to}`} nut={b.ten_tep ? "Thay tệp" : "Tải tệp lên"} chinh={!b.ten_tep} />
          </div>
        )}
        <dl className="divide-y rounded-lg border text-[13px]">
          {dong.map(([ten, v]) => (
            <div key={ten} className="grid grid-cols-[7rem_1fr]">
              <dt className="border-r bg-muted/50 px-3 py-2">{ten}</dt>
              <dd className="px-3 py-2 font-medium">{v}</dd>
            </div>
          ))}
        </dl>
      </div>
      {(b.duyet_duoc || b.cua_toi) && (
        <div className="sticky bottom-0 mt-auto flex flex-wrap gap-2 border-t bg-popover p-4">
          {b.duyet_duoc && b.ma_bam && (
            <>
              <Button disabled={dangGui} onClick={() => lam(() => duyetBanDuPhong(b.id, b.ma_bam!), "Đã duyệt")}>
                <CheckIcon data-icon="inline-start" />
                Duyệt
              </Button>
              <FormDialog trigger={<Button variant="outline">Trả lại</Button>} title="Trả lại" nut="Trả lại" action={traLaiBanDuPhong.bind(null, b.id, b.ma_bam)}>
                <OChu label="Cần sửa gì" name="ghi_chu" required maxLength={1000} />
              </FormDialog>
            </>
          )}
          {b.cua_toi &&
            (chacXoa ? (
              <>
                <Button variant="destructive" disabled={dangGui} onClick={() => lam(() => xoaBanDuPhong(b.id), "Đã xóa")}>
                  Xóa hẳn
                </Button>
                <Button variant="outline" onClick={() => setChacXoa(false)}>
                  Hủy
                </Button>
              </>
            ) : (
              <Button variant="outline" onClick={() => setChacXoa(true)}>
                <Trash2Icon data-icon="inline-start" />
                Xóa
              </Button>
            ))}
        </div>
      )}
    </>
  )
}
