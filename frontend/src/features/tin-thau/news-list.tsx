"use client"

import * as React from "react"
import { ArrowUpIcon, ExternalLinkIcon, InfoIcon, Loader2Icon } from "lucide-react"
import { toast } from "sonner"

import { Badge } from "@/components/ui/badge"
import { Button } from "@/components/ui/button"
import { Card } from "@/components/ui/card"
import { Tooltip, TooltipContent, TooltipTrigger } from "@/components/ui/tooltip"
import { FilterBar, FilterSelect, SearchInput } from "@/components/shared/filter-bar"
import { NoResults } from "@/components/shared/no-results"
import { so } from "@/lib/format"
import {
  LOAI_TIN,
  NHOM_LINH_VUC,
  MAU_LOAI,
  TEN_LINH_VUC,
  TEN_LOAI,
  chuoiTruyVan,
  giaTri,
  gioVN,
  ngayGioVN,
  nhanNgay,
  type BoLocTin,
  type DanhSachTin,
  type LinhVuc,
  type LoaiTin,
  type Tin,
} from "@/lib/tin-thau"
import { cn } from "@/lib/utils"

import { useTinThau } from "./tin-thau-context"

const coLoc = (l: BoLocTin) => !!(l.q.trim() || l.loai || l.linhVuc || l.tinh)

/** Ghi bộ lọc lên thanh địa chỉ để chia sẻ được, không tải lại trang. */
function ghiUrl(l: BoLocTin) {
  const p = new URLSearchParams()
  if (l.q.trim()) p.set("q", l.q.trim())
  if (l.loai) p.set("loai", l.loai)
  if (l.linhVuc) p.set("linh_vuc", l.linhVuc)
  if (l.tinh) p.set("tinh", l.tinh)
  const s = p.toString()
  window.history.replaceState(null, "", s ? `?${s}` : window.location.pathname)
}

export function NewsList({
  dau,
  locDau,
  dsTinh,
  bayGioDau,
}: {
  dau: DanhSachTin
  locDau: BoLocTin
  dsTinh: string[]
  bayGioDau: number
}) {
  const { nghe, lanLo, thongKe } = useTinThau()
  const [loc, setLoc] = React.useState(locDau)
  const [oTim, setOTim] = React.useState(locDau.q)
  const [muc, setMuc] = React.useState(dau.muc)
  const [tong, setTong] = React.useState(dau.tong)
  const [trang, setTrang] = React.useState(1)
  const [dangTai, setDangTai] = React.useState<"loc" | "them" | null>(null)
  const [cho, setCho] = React.useState<Tin[]>([])
  const [noiBat, setNoiBat] = React.useState<Set<number>>(new Set())
  const [bayGio, setBayGio] = React.useState(bayGioDau)
  const dauDanhSach = React.useRef<HTMLDivElement>(null)
  const huy = React.useRef<AbortController | null>(null)
  const locRef = React.useRef(loc)
  locRef.current = loc

  // Cập nhật nhãn "x phút trước" mỗi phút.
  React.useEffect(() => {
    setBayGio(Date.now())
    const id = setInterval(() => setBayGio(Date.now()), 60_000)
    return () => clearInterval(id)
  }, [])

  const tai = React.useCallback(async (l: BoLocTin, trangSo: number, kieu: "loc" | "them") => {
    huy.current?.abort()
    const c = new AbortController()
    huy.current = c
    setDangTai(kieu)
    try {
      const r = await fetch(`/api/tin-thau?${chuoiTruyVan(l, trangSo)}`, { signal: c.signal, cache: "no-store" })
      if (!r.ok) throw new Error(String(r.status))
      const d = (await r.json()) as DanhSachTin
      setTong(d.tong)
      setTrang(trangSo)
      setMuc((cu) => {
        if (kieu === "loc") return d.muc
        const co = new Set(cu.map((t) => t.id))
        return [...cu, ...d.muc.filter((t) => !co.has(t.id))]
      })
      if (kieu === "loc") setCho([])
    } catch (e) {
      if ((e as Error).name !== "AbortError") toast.error("Không tải được tin thầu", { description: "Kiểm tra kết nối rồi thử lại." })
    } finally {
      if (huy.current === c) setDangTai(null)
    }
  }, [])

  const doiLoc = React.useCallback(
    (l: BoLocTin) => {
      setLoc(l)
      ghiUrl(l)
      void tai(l, 1, "loc")
    },
    [tai],
  )

  // Ô tìm: chờ người dùng ngừng gõ 350 ms mới gọi máy chủ.
  React.useEffect(() => {
    if (oTim === locRef.current.q) return
    const id = setTimeout(() => doiLoc({ ...locRef.current, q: oTim }), 350)
    return () => clearTimeout(id)
  }, [oTim, doiLoc])

  // Có thể đã lỡ sự kiện (vừa nối lại hoặc máy chủ báo trễ): tải lại trang đầu.
  const lanLoDau = React.useRef(lanLo)
  React.useEffect(() => {
    if (lanLo === lanLoDau.current) return
    lanLoDau.current = lanLo
    void tai(locRef.current, 1, "loc")
  }, [lanLo, tai])

  const mucRef = React.useRef(muc)
  mucRef.current = muc

  const chen = React.useCallback((ds: Tin[]) => {
    // `link` là khóa duy nhất ở backend: cùng link thì thay mục cũ, không đếm thêm.
    const co = new Set(mucRef.current.map((t) => t.id))
    const moi = ds.filter((t) => !co.has(t.id))
    if (!moi.length) return
    const ids = moi.map((t) => t.id)
    const linkMoi = new Set(moi.map((t) => t.link))
    const giu = mucRef.current.filter((t) => !linkMoi.has(t.link))
    const them = moi.length - (mucRef.current.length - giu.length)
    mucRef.current = [...moi, ...giu].sort((a, b) => b.dang_luc.localeCompare(a.dang_luc))
    setMuc(mucRef.current)
    if (them > 0) setTong((n) => n + them)
    setNoiBat((s) => new Set([...s, ...ids]))
    setTimeout(() => setNoiBat((s) => new Set([...s].filter((id) => !ids.includes(id)))), 6000)
  }, [])

  // Tin mới qua SSE: chèn ngay khi không lọc và đầu danh sách đang trong tầm nhìn; nếu không thì gom lại.
  React.useEffect(
    () =>
      nghe((t) => {
        const top = dauDanhSach.current?.getBoundingClientRect().top ?? 0
        if (!coLoc(locRef.current) && top > -40) chen([t])
        else setCho((c) => (c.some((x) => x.id === t.id) ? c : [t, ...c]))
      }),
    [nghe, chen],
  )

  const xemTinMoi = () => {
    if (coLoc(loc)) void tai(loc, 1, "loc")
    else {
      chen(cho)
      setCho([])
    }
    dauDanhSach.current?.scrollIntoView({ block: "start" })
  }

  const xoaLoc = () => {
    setOTim("")
    doiLoc({ q: "", loai: "", linhVuc: "", tinh: "" })
  }

  const soTheoLinhVuc = new Map(thongKe.theo_linh_vuc?.map((x) => [x.linh_vuc, x.so]))
  const conNua = muc.length < tong

  return (
    <div className="flex flex-col gap-3">
      <FilterBar>
        <SearchInput value={oTim} onChange={setOTim} placeholder="Tiêu đề, nhà thầu" label="Tìm tin thầu" />
        <FilterSelect
          label="Lĩnh vực"
          tatCa="Tất cả lĩnh vực"
          value={loc.linhVuc}
          onChange={(v) => doiLoc({ ...loc, linhVuc: v as LinhVuc | "" })}
          nhom={NHOM_LINH_VUC.map((n) => ({ ten: n.ten, options: n.ma.map((ma) => ({ value: ma, label: TEN_LINH_VUC[ma], so: soTheoLinhVuc.get(ma) ?? 0 })) }))}
          className="col-span-2 sm:min-w-56"
        />
        <FilterSelect
          label="Loại"
          value={loc.loai ? TEN_LOAI[loc.loai] : ""}
          onChange={(v) => doiLoc({ ...loc, loai: (LOAI_TIN.find((k) => TEN_LOAI[k] === v) ?? "") as LoaiTin | "" })}
          options={LOAI_TIN.map((k) => TEN_LOAI[k])}
        />
        <FilterSelect label="Tỉnh" value={loc.tinh} onChange={(v) => doiLoc({ ...loc, tinh: v })} options={dsTinh} />
        {dangTai === "loc" && <Loader2Icon aria-label="Đang tải" className="size-4 animate-spin text-muted-foreground" />}
      </FilterBar>

      <div ref={dauDanhSach} className="scroll-mt-20" />

      {cho.length > 0 && (
        <div className="sticky top-16 z-[5] flex justify-center">
          <Button size="sm" onClick={xemTinMoi} className="shadow-md">
            <ArrowUpIcon data-icon="inline-start" />
            {coLoc(loc) ? `Có ${cho.length} tin mới, cập nhật danh sách` : `${cho.length} tin mới`}
          </Button>
        </div>
      )}

      {muc.length === 0 ? (
        <NoResults what="tin" onReset={coLoc(loc) ? xoaLoc : undefined} />
      ) : (
        <Card className={cn("py-0 transition-opacity", dangTai === "loc" && "opacity-60")} aria-busy={dangTai === "loc"}>
          <ul className="divide-y" aria-label="Tin thầu mới nhất">
            {muc.map((t) => (
              <MucTin key={t.id} t={t} bayGio={bayGio} moi={noiBat.has(t.id)} />
            ))}
          </ul>
        </Card>
      )}

      <div className="flex flex-wrap items-center justify-between gap-2">
        <p className="text-xs text-muted-foreground">
          Hiển thị {so(muc.length)}/{so(tong)} tin.
        </p>
        {conNua && (
          <Button variant="outline" size="sm" onClick={() => void tai(loc, trang + 1, "them")} disabled={dangTai !== null}>
            {dangTai === "them" && <Loader2Icon data-icon="inline-start" className="animate-spin" />}
            Xem thêm
          </Button>
        )}
      </div>
    </div>
  )
}

function MucTin({ t, bayGio, moi }: { t: Tin; bayGio: number; moi: boolean }) {
  const phu = [t.tinh, t.nha_thau, t.gia_tri_dong != null ? giaTri(t.gia_tri_dong) : null].filter((x): x is string => !!x)
  return (
    <li
      className={cn(
        "grid grid-cols-[3.25rem_minmax(0,1fr)] gap-x-3 px-4 py-3 transition-colors duration-1000 sm:grid-cols-[4rem_minmax(0,1fr)] sm:gap-x-4",
        moi && "animate-in bg-primary/6 duration-500 fade-in slide-in-from-top-1",
      )}
    >
      <time dateTime={t.dang_luc} title={ngayGioVN(t.dang_luc)} className="flex flex-col pt-0.5 leading-tight">
        <span className="so text-sm font-medium">{gioVN(t.dang_luc)}</span>
        <span className="text-xs text-muted-foreground">{nhanNgay(t.dang_luc, bayGio)}</span>
      </time>
      <div className="flex min-w-0 flex-col gap-1.5">
        <div className="flex flex-wrap items-center gap-2">
          <Badge variant="outline">
            <span aria-hidden className={cn("size-1.5 rounded-full", MAU_LOAI[t.loai])} />
            {TEN_LOAI[t.loai]}
          </Badge>
          {!t.linh_vuc?.startsWith("dau_gia") && <span className="text-xs text-muted-foreground">{TEN_LINH_VUC[t.linh_vuc] ?? t.chuyen_muc}</span>}
          {moi && <span className="text-xs font-medium text-primary">Mới</span>}
        </div>
        <a
          href={t.link}
          target="_blank"
          rel="noopener noreferrer"
          className="group/link text-sm leading-snug font-medium text-pretty break-words hover:text-primary hover:underline focus-visible:rounded-sm focus-visible:ring-3 focus-visible:ring-ring/50 focus-visible:outline-none"
        >
          {t.tieu_de}
          <ExternalLinkIcon aria-hidden className="ml-1 inline size-3.5 align-[-2px] text-muted-foreground group-hover/link:text-primary" />
          <span className="sr-only"> (mở trang báo trong thẻ mới)</span>
        </a>
        {phu.length > 0 && (
          <div className="flex min-w-0 items-center gap-1 text-xs text-muted-foreground">
            <span className="min-w-0 break-words">{phu.join(" · ")}</span>
            {t.tach_tu_dong && (
              <Tooltip>
                <TooltipTrigger asChild>
                  <button
                    type="button"
                    aria-label="Máy tách từ tiêu đề, chưa xác nhận"
                    className="-my-1 inline-flex size-6 shrink-0 items-center justify-center rounded-md hover:bg-muted focus-visible:ring-3 focus-visible:ring-ring/50 focus-visible:outline-none"
                  >
                    <InfoIcon className="size-3.5" />
                  </button>
                </TooltipTrigger>
                <TooltipContent>Máy tách từ tiêu đề, chưa xác nhận</TooltipContent>
              </Tooltip>
            )}
          </div>
        )}
      </div>
    </li>
  )
}
