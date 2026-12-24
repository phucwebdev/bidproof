"use client"

import * as React from "react"
import { toast } from "sonner"

import { Button } from "@/components/ui/button"
import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card"
import { Input } from "@/components/ui/input"
import { FilterSelect } from "@/components/shared/filter-bar"
import { InfoTip } from "@/components/shared/info-tip"
import { BangDoi } from "@/features/thay-doi/bang-doi"
import { thuThayDoi } from "@/lib/actions/thu-doi"
import { ngay, so } from "@/lib/format"
import type { DongDoi, GoiThau, KichBan, SuaDoi } from "@/lib/types"
import { cn } from "@/lib/utils"

const CAN_CU: Record<KichBan["can_cu"], string> = { da_xay_ra: "Đã từng xảy ra", thu_cho_chac: "Thử cho chắc" }

type Goi = Pick<GoiThau, "ngay_dong_thau" | "bao_lanh_so_ngay" | "bao_lanh_so_tien" | "nhan_su_can">
const VAI = "vai:"

/** Giá trị đang có của mục chọn thử, dạng chữ để đưa vào ô nhập. */
const giaTriDau = (goi: Goi, muc: string) =>
  muc === "ngay_dong_thau"
    ? goi.ngay_dong_thau
    : muc === "bao_lanh_so_ngay"
      ? String(goi.bao_lanh_so_ngay)
      : muc === "bao_lanh_so_tien"
        ? so(goi.bao_lanh_so_tien)
        : String(goi.nhan_su_can[muc.slice(VAI.length)] ?? 0)

export function ThuTruoc({ maGoi, kichBan, goi }: { maGoi: string; kichBan: KichBan[]; goi: Goi }) {
  const [chon, setChon] = React.useState(kichBan[0]?.ma ?? "")
  const [tuThu, setTuThu] = React.useState<{ ten: string; doi: DongDoi[] } | null>(null)
  const [muc, setMuc] = React.useState("ngay_dong_thau")
  const [giaTri, setGiaTri] = React.useState(goi.ngay_dong_thau)
  const [dangThu, startTransition] = React.useTransition()
  // Màn hẹp thì kết quả nằm dưới danh sách, chọn xong phải cuộn tới.
  const ketQua = React.useRef<HTMLDivElement>(null)
  const cuonToi = () => {
    if (window.matchMedia("(max-width: 1023px)").matches) requestAnimationFrame(() => ketQua.current?.scrollIntoView({ block: "start" }))
  }

  const mucThu = [
    { value: "ngay_dong_thau", label: "Ngày đóng thầu" },
    { value: "bao_lanh_so_ngay", label: "Số ngày bảo lãnh" },
    { value: "bao_lanh_so_tien", label: "Số tiền bảo lãnh" },
    ...Object.keys(goi.nhan_su_can).map((v) => ({ value: VAI + v, label: `Số người: ${v}` })),
  ]
  const laNgay = muc === "ngay_dong_thau"

  const thu = (e: React.FormEvent) => {
    e.preventDefault()
    const chu = laNgay ? giaTri : giaTri.replace(/[.\s]/g, "")
    if (laNgay ? !chu : !/^\d{1,15}$/.test(chu)) {
      toast.error(laNgay ? "Chưa chọn ngày" : "Nhập một số nguyên")
      return
    }
    const sd: Partial<SuaDoi> = laNgay
      ? { ngay_dong_thau: chu }
      : muc.startsWith(VAI)
        ? { nhan_su_can: { [muc.slice(VAI.length)]: Number(chu) } }
        : { [muc]: Number(chu) }
    const ten = `${mucThu.find((m) => m.value === muc)?.label}: ${laNgay ? ngay(chu) : so(Number(chu))}`
    startTransition(async () => {
      const kq = await thuThayDoi(maGoi, sd)
      if (kq.loi !== null) toast.error("Chưa thử được", { description: kq.loi })
      else {
        setTuThu({ ten, doi: kq.du_lieu })
        cuonToi()
      }
    })
  }

  const dang = kichBan.find((k) => k.ma === chon)
  const hien = tuThu ?? (dang ? { ten: dang.ten, doi: dang.doi } : null)

  return (
    <div className="grid items-start gap-4 lg:grid-cols-[21rem_minmax(0,1fr)]">
      <Card className="gap-0 py-0">
        <CardHeader className="py-4">
          <CardTitle className="flex items-center gap-1">
            Tình huống
            <InfoTip label="Tình huống">Số bên phải là số chỗ hỏng hoặc hỏng nặng thêm. Lùi ngày đóng thầu đã gặp ở gói thầu thật; các tình huống còn lại là thử cho chắc.</InfoTip>
          </CardTitle>
        </CardHeader>
        <ul className="divide-y border-t">
          {kichBan.map((k) => {
            const dangChon = !tuThu && k.ma === chon
            const hong = k.doi.filter((d) => d.xau_di).length
            return (
              <li key={k.ma}>
                <button
                  type="button"
                  aria-pressed={dangChon}
                  onClick={() => {
                    setTuThu(null)
                    setChon(k.ma)
                    cuonToi()
                  }}
                  className={cn(
                    "flex w-full items-center gap-3 px-4 py-2.5 text-left text-sm outline-none hover:bg-muted/60 focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-inset",
                    dangChon && "bg-primary/5",
                  )}
                >
                  <span className="min-w-0 flex-1">
                    <span className={cn("so block text-pretty", dangChon && "font-medium text-primary")}>{k.ten}</span>
                    <span className="block text-xs text-muted-foreground">{CAN_CU[k.can_cu]}</span>
                  </span>
                  <span
                    aria-label={`${hong} chỗ hỏng`}
                    className={cn("so text-sm font-semibold", hong ? "text-destructive" : "text-success")}
                  >
                    {hong}
                  </span>
                </button>
              </li>
            )
          })}
        </ul>
        <CardContent className="border-t py-4">
          <form onSubmit={thu} className="flex flex-col gap-2">
            <FilterSelect
              label="Thử mục khác"
              tatCa={null}
              value={muc}
              onChange={(v) => {
                setMuc(v)
                setGiaTri(giaTriDau(goi, v))
              }}
              options={mucThu}
              className="sm:w-full"
            />
            <div className="flex gap-2">
              <Input
                aria-label="Giá trị mới"
                type={laNgay ? "date" : "text"}
                inputMode={laNgay ? undefined : "numeric"}
                value={giaTri}
                onChange={(e) => setGiaTri(e.target.value)}
                className="so min-w-0 flex-1"
              />
              <Button type="submit" disabled={dangThu}>
                Thử
              </Button>
            </div>
          </form>
        </CardContent>
      </Card>
      <div ref={ketQua} aria-live="polite" className="min-w-0 scroll-mt-20">
        {hien && <BangDoi ten={hien.ten} doi={hien.doi} />}
      </div>
    </div>
  )
}
