"use client"

import * as React from "react"
import Link from "next/link"
import { ArrowRightIcon, CopyIcon, ShuffleIcon } from "lucide-react"
import { toast } from "sonner"

import { Badge } from "@/components/ui/badge"
import { Button } from "@/components/ui/button"
import { Select, SelectContent, SelectGroup, SelectItem, SelectTrigger, SelectValue } from "@/components/ui/select"
import { Sheet, SheetContent, SheetDescription, SheetHeader, SheetTitle } from "@/components/ui/sheet"
import { TableCell, TableHead, TableRow } from "@/components/ui/table"
import { FilterBar, FilterSelect, KHUNG_BANG, SearchInput, SoDong, demLuaChon, khop } from "@/components/shared/filter-bar"
import { GroupTables, gomNhom, type MauNhom } from "@/components/shared/group-tables"
import { NoResults } from "@/components/shared/no-results"
import { Person } from "@/components/shared/person"
import { StatusBadge } from "@/components/shared/status-badge"
import { TEN_TIM_HIEU } from "@/config/nav"
import { GiaoCho } from "@/features/quy-trinh/giao-cho"
import { useLuu } from "@/hooks/use-luu"
import { luuTrangThai } from "@/lib/actions"
import type { Diem, MauDiem, NguoiDung, YeuCau } from "@/lib/types"

const TEN_MAU: Record<MauDiem, string> = { do: "Đang trượt", vang: "Đổi là hỏng", xam: "Chưa rõ" }
const THU_TU = Object.values(TEN_MAU)
const MAU_NHOM: Record<string, MauNhom> = { [TEN_MAU.do]: "destructive", [TEN_MAU.vang]: "warning", [TEN_MAU.xam]: "info" }
const TEN_LOAI: Record<string, string> = {
  bao_lanh: "Bảo lãnh",
  nhan_su: "Nhân sự",
  han: "Giấy có hạn",
  khac: "Giấy tờ",
  tim_hieu: "Tìm hiểu",
}
const HOI = ["Chưa hỏi", "Đã hỏi", "Đã rõ"] as const

const loaiCua = (x: Diem) => TEN_LOAI[x.loai] ?? "Giấy tờ"
const nguoiCua = (x: Diem) => x.nguoi || (x.hoi_ai ? "" : "Chưa giao")

async function chep(x: Diem) {
  try {
    await navigator.clipboard.writeText(`${x.ten}. ${x.ly_do}. ${x.cau_hoi}`)
    toast.success("Đã chép câu hỏi")
  } catch {
    toast.error("Không chép được")
  }
}

export function SoiBoard({
  diem,
  maGoi,
  yeuCau,
  daLuu,
  nguoi,
  duocGhi,
  mauDau,
}: {
  diem: Diem[]
  maGoi: string
  yeuCau: YeuCau[]
  daLuu: Record<string, string>
  /** Người giao việc được, rỗng khi không có quyền giao. */
  nguoi: NguoiDung[]
  /** Được đổi trạng thái câu hỏi. */
  duocGhi: boolean
  mauDau: MauDiem | ""
}) {
  const [q, setQ] = React.useState("")
  const [mau, setMau] = React.useState(mauDau ? TEN_MAU[mauDau] : "")
  const [loai, setLoai] = React.useState("")
  const [phong, setPhong] = React.useState("")
  const [ai, setAi] = React.useState("")
  // Giữ khóa thay vì cả điểm: giao việc xong dữ liệu mới về thì bảng bên phải đổi theo.
  const [mo, setMo] = React.useState<string | null>(null)

  const coPhong = diem.filter((x) => x.phong)
  const coNguoi = diem.filter((x) => nguoiCua(x))
  const loc = diem.filter(
    (x) =>
      (!mau || TEN_MAU[x.mau] === mau) &&
      (!loai || loaiCua(x) === loai) &&
      (!phong || x.phong === phong) &&
      (!ai || nguoiCua(x) === ai) &&
      khop(`${x.ten} ${x.ly_do} ${x.nguoi} ${x.ma_yc}`, q),
  )
  const dangMo = diem.find((x) => x.khoa === mo)

  return (
    <div className={KHUNG_BANG}>
      <FilterBar>
        <SearchInput value={q} onChange={setQ} placeholder="Tìm chỗ bị khoanh" />
        <FilterSelect label="Mức" value={mau} onChange={setMau} options={demLuaChon(diem, (x) => TEN_MAU[x.mau], THU_TU)} />
        <FilterSelect label="Loại" value={loai} onChange={setLoai} options={demLuaChon(diem, loaiCua)} />
        <FilterSelect label="Phòng" value={phong} onChange={setPhong} options={demLuaChon(coPhong, (x) => x.phong)} />
        <FilterSelect label="Phụ trách" value={ai} onChange={setAi} options={demLuaChon(coNguoi, nguoiCua)} />
      </FilterBar>

      {loc.length === 0 ? (
        <NoResults
          what="chỗ"
          onReset={() => {
            setQ("")
            setMau("")
            setLoai("")
            setPhong("")
            setAi("")
          }}
        />
      ) : (
        <GroupTables
          nhom={gomNhom(loc, (x) => TEN_MAU[x.mau], THU_TU)}
          mau={(ten) => MAU_NHOM[ten]}
          dau={(ten) => (
            <TableRow>
              <TableHead>Chỗ bị khoanh</TableHead>
              <TableHead className="hidden w-[36%] lg:table-cell">Căn cứ</TableHead>
              <TableHead className="hidden w-44 md:table-cell">{ten === TEN_MAU.vang ? "Lùi thêm được" : "Loại"}</TableHead>
              <TableHead className="hidden w-48 md:table-cell">Phụ trách</TableHead>
            </TableRow>
          )}
          dong={(x) => (
            <TableRow key={x.khoa} onClick={() => setMo(x.khoa)} className="cursor-pointer">
              <TableCell className="align-top whitespace-normal md:align-middle">
                <button
                  type="button"
                  onClick={(e) => {
                    e.stopPropagation()
                    setMo(x.khoa)
                  }}
                  className="py-0.5 text-left font-medium text-pretty outline-none hover:underline focus-visible:ring-2 focus-visible:ring-ring"
                >
                  {x.ten}
                </button>
                <div className="text-xs text-pretty text-muted-foreground lg:hidden">{x.ly_do}</div>
                {(x.nguoi || x.chiu_them !== null) && (
                  <div className="mt-1 text-xs text-muted-foreground md:hidden">
                    {x.nguoi}
                    {x.mau === "vang" && x.chiu_them !== null && <span className="so text-warning"> · lùi thêm được {x.chiu_them} ngày</span>}
                  </div>
                )}
              </TableCell>
              <TableCell className="hidden whitespace-normal lg:table-cell">
                <span className="line-clamp-2 text-pretty">{x.ly_do}</span>
              </TableCell>
              <TableCell className="hidden md:table-cell">
                {x.mau !== "vang" ? loaiCua(x) : x.chiu_them === null ? <span className="text-muted-foreground">Không theo ngày</span> : <span className="so">{x.chiu_them} ngày</span>}
              </TableCell>
              <TableCell className="hidden whitespace-normal md:table-cell">
                {x.nguoi ? <Person name={x.nguoi} /> : <span className="text-muted-foreground">{x.hoi_ai ? "" : "Chưa giao"}</span>}
              </TableCell>
            </TableRow>
          )}
        />
      )}
      <SoDong hien={loc.length} tong={diem.length} />

      <Sheet open={!!dangMo} onOpenChange={(o) => !o && setMo(null)}>
        <SheetContent className="w-full! gap-0 overflow-y-auto sm:w-[26rem]! sm:max-w-none!">
          {dangMo && (
            <ChiTiet x={dangMo} maGoi={maGoi} yc={yeuCau.find((y) => y.ma === dangMo.ma_yc)} nguoi={nguoi} duocGhi={duocGhi} daLuu={daLuu[dangMo.khoa]} />
          )}
        </SheetContent>
      </Sheet>
    </div>
  )
}

function Muc({ ten, children }: { ten: string; children: React.ReactNode }) {
  return (
    <section className="flex flex-col gap-1.5 border-t px-4 py-4">
      <h3 className="text-[13px] text-muted-foreground">{ten}</h3>
      {children}
    </section>
  )
}

function ChiTiet({ x, maGoi, yc, nguoi, duocGhi, daLuu }: { x: Diem; maGoi: string; yc?: YeuCau; nguoi: NguoiDung[]; duocGhi: boolean; daLuu?: string }) {
  const lienKet = x.trang_tim_hieu
    ? { href: `/tim-hieu/${x.trang_tim_hieu}`, ten: TEN_TIM_HIEU[`/tim-hieu/${x.trang_tim_hieu}`] ?? "Tìm hiểu" }
    : x.loai === "bao_lanh"
      ? { href: "/ra-soat", ten: "Thư bảo lãnh" }
      : x.loai === "nhan_su"
        ? { href: "/nhan-su", ten: "Nhân sự" }
        : { href: `/viec?ma=${encodeURIComponent(x.ma_yc)}`, ten: "Giấy tờ" }
  return (
    <>
      <SheetHeader className="gap-2 pr-12">
        <div>
          {x.mau === "vang" ? (
            <Badge variant="warning">
              <ShuffleIcon data-icon="inline-start" />
              {TEN_MAU.vang}
            </Badge>
          ) : (
            <StatusBadge value={x.ket_luan} />
          )}
        </div>
        <SheetTitle className="text-lg leading-snug text-pretty">{x.ten}</SheetTitle>
        <SheetDescription className={x.ma_yc ? "so" : "sr-only"}>
          {x.ma_yc ? `${x.ma_yc} · hồ sơ mời thầu trang ${x.trang}` : loaiCua(x)}
        </SheetDescription>
      </SheetHeader>

      <Muc ten="Vì sao">
        <p className="text-pretty">{x.ly_do}</p>
      </Muc>
      {x.hong_khi.length > 0 && (
        <Muc ten={x.mau === "do" ? "Nặng thêm khi" : "Hỏng khi"}>
          <ul className="flex flex-col gap-1">
            {x.hong_khi.map((k) => (
              <li key={k} className="so">
                {k}
              </li>
            ))}
          </ul>
        </Muc>
      )}
      {x.phuong_an && (
        <Muc ten="Phương án thay">
          <p className="font-medium text-pretty">{x.phuong_an}</p>
        </Muc>
      )}
      {x.cau_hoi && (
        <Muc ten={`Hỏi ${x.hoi_ai}`}>
          <p className="text-pretty">{x.cau_hoi}</p>
          <div className="mt-1.5 flex gap-2">
            <Button variant="outline" size="sm" onClick={() => chep(x)}>
              <CopyIcon data-icon="inline-start" />
              Chép
            </Button>
            {duocGhi ? <DaHoi maGoi={maGoi} khoa={x.khoa} daLuu={daLuu ?? HOI[0]} /> : <span className="text-sm">{daLuu ?? HOI[0]}</span>}
          </div>
        </Muc>
      )}
      {yc && <Muc ten="Phụ trách">{nguoi.length > 0 ? <GiaoCho ma={maGoi} yc={yc} nguoi={nguoi} /> : <Person name={yc.nguoi || "Chưa giao"} />}</Muc>}

      <div className="border-t p-4">
        <Button variant="outline" asChild>
          <Link href={lienKet.href}>
            {lienKet.ten}
            <ArrowRightIcon data-icon="inline-end" />
          </Link>
        </Button>
      </div>
    </>
  )
}

function DaHoi({ maGoi, khoa, daLuu }: { maGoi: string; khoa: string; daLuu: string }) {
  const [dangGui, startTransition] = useLuu()
  const [tt, datLacQuan] = React.useOptimistic(daLuu)
  return (
    <Select
      value={tt}
      disabled={dangGui}
      onValueChange={(v) =>
        startTransition(async () => {
          datLacQuan(v)
          const { loi } = await luuTrangThai(maGoi, khoa, v)
          if (loi) toast.error("Chưa lưu được trạng thái", { description: loi })
        })
      }
    >
      <SelectTrigger size="sm" aria-label="Trạng thái câu hỏi" className="w-32">
        <SelectValue />
      </SelectTrigger>
      <SelectContent>
        <SelectGroup>
          {HOI.map((h) => (
            <SelectItem key={h} value={h}>
              {h}
            </SelectItem>
          ))}
        </SelectGroup>
      </SelectContent>
    </Select>
  )
}
