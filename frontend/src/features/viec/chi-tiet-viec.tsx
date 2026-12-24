"use client"

import * as React from "react"
import { CheckIcon, ChevronRightIcon, CircleAlertIcon, CircleCheckIcon, CircleDashedIcon, FileTextIcon, LoaderCircleIcon, ShuffleIcon } from "lucide-react"
import { toast } from "sonner"

import { Badge } from "@/components/ui/badge"
import { Button } from "@/components/ui/button"
import { Collapsible, CollapsibleContent, CollapsibleTrigger } from "@/components/ui/collapsible"
import { SheetDescription, SheetHeader, SheetTitle } from "@/components/ui/sheet"
import { Textarea } from "@/components/ui/textarea"
import { FormDialog, OChon, OChu } from "@/components/shared/form-dialog"
import { InfoTip } from "@/components/shared/info-tip"
import { Person } from "@/components/shared/person"
import { NutTaiTep } from "@/components/shared/nut-tai-tep"
import { GiaoCho } from "@/features/quy-trinh/giao-cho"
import { OThuBaoLanh } from "@/features/ra-soat/nhap-bao-lanh"
import { TEN_LOAI_BAN, TEN_TRANG_THAI_BAN } from "@/features/thu-vien/ten"
import { TEN_TRANG_THAI, conVuong } from "@/features/viec/trang-thai"
import { useLuu } from "@/hooks/use-luu"
import { duyetGiayTo, kiemSoBaoLanh, kiemSoHan, thayBangDuPhong, traLaiGiayTo, traLoiNghiVan } from "@/lib/actions/quy-trinh"
import { ngay, so } from "@/lib/format"
import type { GiayToNop, NghiVanTep, NguoiDung, TrangThaiNop } from "@/lib/types"

const KIEU: Record<TrangThaiNop, "destructive" | "warning" | "outline" | "default" | "success"> = {
  con_nghi_van: "destructive",
  chua_nop: "warning",
  dang_doc: "outline",
  cho_duyet: "default",
  da_duyet: "success",
}
const MUC = {
  do: { icon: CircleAlertIcon, mau: "text-destructive", ten: "Đang trượt" },
  vang: { icon: ShuffleIcon, mau: "text-warning", ten: "Đổi là hỏng" },
  xam: { icon: CircleDashedIcon, mau: "text-info", ten: "Chưa rõ" },
  dat: { icon: CircleCheckIcon, mau: "text-success", ten: "Đạt" },
} as const

function Muc({ ten, phu, children }: { ten: string; phu?: React.ReactNode; children: React.ReactNode }) {
  return (
    <section className="flex flex-col gap-3 border-t px-4 py-4">
      <div className="flex min-h-7 items-center justify-between gap-2">
        <h3 className="text-[13px] text-muted-foreground">{ten}</h3>
        {phu}
      </div>
      {children}
    </section>
  )
}

export function ChiTietViec({ g, maGoi, nguoi }: { g: GiayToNop; maGoi: string; nguoi: NguoiDung[] }) {
  const dat = g.nghi_van.filter((n) => n.muc === "dat")
  const con = g.nghi_van.filter((n) => n.muc !== "dat")
  const suaDuoc = g.cua_toi && g.trang_thai !== "da_duyet"
  return (
    <>
      <SheetHeader className="gap-2 pr-12">
        <div>
          <Badge variant={KIEU[g.trang_thai]}>{TEN_TRANG_THAI[g.trang_thai]}</Badge>
        </div>
        <SheetTitle className="text-lg leading-snug text-pretty">{g.giay_to || g.noi_dung}</SheetTitle>
        <SheetDescription className="text-pretty">
          {g.noi_dung}
          <span className="so mt-1 block">
            {g.ma} · trang {g.trang} · hạn {ngay(g.han)}
          </span>
        </SheetDescription>
      </SheetHeader>

      <TepNop g={g} maGoi={maGoi} />

      {g.trang_thai === "dang_doc" ? (
        <Muc ten="Nghi vấn">
          <p role="status" className="flex items-center gap-2">
            <LoaderCircleIcon className="size-4 animate-spin text-primary" aria-hidden />
            Máy đang đọc tệp
          </p>
        </Muc>
      ) : (
        g.tep && (
          <>
            {g.so_lieu && <SoLieu g={g} suaDuoc={suaDuoc} />}
            <Muc ten="Nghi vấn">
              {con.length > 0 ? (
                <ul className="-my-3 divide-y">
                  {con.map((n) => (
                    <MotNghiVan key={n.id} n={n} suaDuoc={suaDuoc} />
                  ))}
                </ul>
              ) : (
                <p>Không có</p>
              )}
              {dat.length > 0 && (
                <Collapsible>
                  <CollapsibleTrigger className="group/dat flex items-center gap-1.5 py-1 text-[13px] text-success outline-none focus-visible:ring-2 focus-visible:ring-ring">
                    <ChevronRightIcon className="size-4 transition-transform group-data-[state=open]/dat:rotate-90" />
                    {dat.length} mục đạt
                  </CollapsibleTrigger>
                  <CollapsibleContent>
                    <ul className="flex flex-col gap-2 pt-2 pl-5.5 text-[13px]">
                      {dat.map((n) => (
                        <li key={n.id}>
                          <span className="font-medium">{n.tieu_de}</span>
                          <span className="block text-muted-foreground">{n.noi_dung}</span>
                        </li>
                      ))}
                    </ul>
                  </CollapsibleContent>
                </Collapsible>
              )}
            </Muc>
          </>
        )
      )}

      {g.du_phong.length > 0 && g.trang_thai !== "dang_doc" && (
        <Muc ten="Bản dự phòng">
          <ul className="divide-y rounded-lg border">
            {g.du_phong.map((b) => (
              <li key={b.id} className="flex items-center justify-between gap-3 p-3">
                <div className="min-w-0">
                  <div className="font-medium text-pretty">{b.dung_khi || TEN_LOAI_BAN[b.loai]}</div>
                  <div className="so text-xs text-muted-foreground">
                    {TEN_TRANG_THAI_BAN[b.trang_thai]}
                    {b.het_han ? ` · hết hạn ${ngay(b.het_han)}` : ""}
                  </div>
                </div>
                {g.cua_toi && b.dung_duoc && <NutLayRa maGoi={maGoi} yc={g.ma} id={b.id} ten={b.dung_khi || TEN_LOAI_BAN[b.loai]} />}
              </li>
            ))}
          </ul>
        </Muc>
      )}

      <Muc ten="Phụ trách">{nguoi.length > 0 ? <GiaoCho ma={maGoi} yc={g} nguoi={nguoi} /> : <Person name={g.nguoi || "Chưa giao"} />}</Muc>

      {g.duyet_duoc && g.tep && <NutDuyet maGoi={maGoi} yc={g.ma} tep={g.tep.id} />}
    </>
  )
}

function TepNop({ g, maGoi }: { g: GiayToNop; maGoi: string }) {
  if (!g.tep && !g.cua_toi) return null
  return (
    <Muc ten="Tệp">
      {g.tep && (
        <a
          href={`/api/tep/${g.tep.id}`}
          target="_blank"
          rel="noopener"
          className="flex items-center gap-3 rounded-lg border p-3 outline-none hover:bg-muted/60 focus-visible:ring-2 focus-visible:ring-ring"
        >
          <FileTextIcon className="size-5 shrink-0 text-primary" aria-hidden />
          <span className="min-w-0">
            <span className="block truncate font-medium">{g.tep.ten}</span>
            <span className="so block text-xs text-muted-foreground">
              Lần {g.tep.lan_nop} · {g.tep.ten_nguoi_nop}
              {g.tep.so_trang ? ` · ${g.tep.so_trang} trang` : ""}
            </span>
          </span>
        </a>
      )}
      {g.tep?.ten_nguoi_duyet && (
        <p className="flex items-center gap-1.5 text-[13px] text-success">
          <CheckIcon className="size-4" aria-hidden />
          {g.tep.ten_nguoi_duyet} đã duyệt
        </p>
      )}
      {g.cua_toi && (
        <>
          <div className="flex items-center gap-2">
            <NutTaiTep
              duong={`/api/nop/${encodeURIComponent(maGoi)}/${encodeURIComponent(g.ma)}`}
              label={`Tệp ${g.giay_to}`}
              nut={g.tep ? "Nộp bản khác" : "Nộp tệp"}
              chinh={!g.tep}
            />
            <span className="text-xs text-muted-foreground">PDF, DOCX, tối đa 20 MB</span>
          </div>
        </>
      )}
      {g.lan_truoc.length > 0 && (
        <ul className="flex flex-col gap-1 text-[13px] text-muted-foreground">
          {g.lan_truoc.map((t) => (
            <li key={t.id} className="truncate">
              Lần {t.lan_nop}:{" "}
              <a href={`/api/tep/${t.id}`} target="_blank" rel="noopener" className="underline underline-offset-2 hover:text-foreground">
                {t.ten}
              </a>
            </li>
          ))}
        </ul>
      )}
    </Muc>
  )
}

const coKhong = (v: boolean | null) => (v === null ? null : v ? "Có" : "Không")

/** Số máy đọc được, kèm đoạn chữ làm nguồn. Người nộp phải xem lại thì mới sang bước duyệt. */
function SoLieu({ g, suaDuoc }: { g: GiayToNop; suaDuoc: boolean }) {
  const s = g.so_lieu!
  const tep = g.tep!
  const b = s.bao_lanh
  const dong: [string, string, string | null][] = b
    ? [
        ["ben_thu_huong", "Bên thụ hưởng", b.ben_thu_huong],
        ["so_tien", "Số tiền", b.so_tien === null ? null : `${so(b.so_tien)} đồng`],
        ["so_tien_chu", "Bằng chữ", b.so_tien_chu],
        ["ngay_hieu_luc", "Hiệu lực", ngay(b.ngay_hieu_luc)],
        ["ngay_het_han", "Hết hạn", ngay(b.ngay_het_han)],
        ["ngay_ky", "Ngày ký", ngay(b.ngay_ky)],
        ["du_cam_ket", "Đủ cam kết", coKhong(b.du_cam_ket)],
        ["nguoi_ky_co_uy_quyen", "Có ủy quyền", coKhong(b.nguoi_ky_co_uy_quyen)],
      ]
    : [["het_han", "Hết hạn", s.khong_thoi_han ? "Không thời hạn" : ngay(s.het_han)]]
  const nut = <Button size="sm" variant={tep.da_kiem_so ? "outline" : "default"}>{tep.da_kiem_so ? "Sửa số" : "Kiểm số"}</Button>
  return (
    <Muc
      ten="Số máy đọc được"
      phu={
        !suaDuoc ? (
          <Badge variant={tep.da_kiem_so ? "success" : "warning"}>{tep.da_kiem_so ? "Đã kiểm" : "Chưa kiểm"}</Badge>
        ) : b ? (
          <FormDialog trigger={nut} title="Kiểm số trên thư" description="So từng ô với bản gốc. Không đọc được thì để trống." nut="Xác nhận" action={kiemSoBaoLanh.bind(null, tep.id)}>
            <OThuBaoLanh thu={b} />
          </FormDialog>
        ) : (
          <FormDialog trigger={nut} title="Kiểm hạn giấy tờ" nut="Xác nhận" action={kiemSoHan.bind(null, tep.id)}>
            <OChu label="Ngày hết hạn" name="het_han" type="date" className="so" defaultValue={s.het_han ?? ""} />
            <OChon
              label="Không thời hạn"
              name="khong_thoi_han"
              options={[
                { ma: "khong", ten: "Không" },
                { ma: "co", ten: "Có" },
              ]}
              defaultValue={s.khong_thoi_han ? "co" : "khong"}
            />
          </FormDialog>
        )
      }
    >
      <dl className="divide-y rounded-lg border text-[13px]">
        {dong.map(([k, ten, v]) => (
          <div key={k} className="grid grid-cols-[7rem_1fr]">
            <dt className="border-r bg-muted/50 px-3 py-2">{ten}</dt>
            <dd className="px-3 py-2 font-medium">
              {v || <span className="font-normal text-muted-foreground">Chưa rõ</span>}
              {s.nguon[k] && (
                <InfoTip label={`Nguồn của ${ten}`} className="ml-1">
                  Trang {s.nguon[k].trang}: “{s.nguon[k].doan}”
                </InfoTip>
              )}
            </dd>
          </div>
        ))}
      </dl>
    </Muc>
  )
}

function MotNghiVan({ n, suaDuoc }: { n: NghiVanTep; suaDuoc: boolean }) {
  const { icon: Icon, mau, ten } = MUC[n.muc]
  const [chu, setChu] = React.useState("")
  const [sua, setSua] = React.useState(false)
  const [dangGui, startTransition] = useLuu()
  const hienO = suaDuoc && n.can_tra_loi && (!n.tra_loi || sua)
  const gui = (e: React.FormEvent) => {
    e.preventDefault()
    startTransition(async () => {
      const { loi } = await traLoiNghiVan(n.id, chu)
      if (loi) toast.error("Chưa lưu được", { description: loi })
      else setSua(false)
    })
  }
  return (
    <li className="flex gap-3 py-3">
      <Icon className={`mt-0.5 size-4 shrink-0 ${mau}`} role="img" aria-label={ten} />
      <div className="flex min-w-0 flex-1 flex-col gap-1">
        <div className="flex items-center gap-1 font-medium">
          {n.tieu_de}
          {n.doan && (
            <InfoTip label={n.tieu_de}>
              {n.trang ? `Trang ${n.trang}: ` : ""}“{n.doan}”
            </InfoTip>
          )}
        </div>
        <p className="text-[13px] text-pretty text-muted-foreground">{n.noi_dung}</p>
        {n.tra_loi && !hienO && (
          <div className="mt-1 border-l-2 pl-3 text-[13px]">
            <span className="text-muted-foreground">{n.nguoi_tra_loi}: </span>
            {n.tra_loi}
            {suaDuoc && (
              <button
                type="button"
                onClick={() => {
                  setChu(n.tra_loi)
                  setSua(true)
                }}
                className="ml-2 py-1 text-primary outline-none hover:underline focus-visible:ring-2 focus-visible:ring-ring"
              >
                Sửa
              </button>
            )}
          </div>
        )}
        {hienO && (
          <form onSubmit={gui} className="mt-1.5 flex flex-col items-start gap-2">
            <Textarea aria-label={`Trả lời ${n.tieu_de}`} value={chu} onChange={(e) => setChu(e.target.value)} maxLength={1000} required className="min-h-14 text-[13px]" />
            <Button size="sm" variant="outline" type="submit" disabled={dangGui || !chu.trim()}>
              Trả lời
            </Button>
          </form>
        )}
      </div>
      {conVuong(n) && <span className="sr-only">Chưa xử lý</span>}
    </li>
  )
}

function NutDuyet({ maGoi, yc, tep }: { maGoi: string; yc: string; tep: number }) {
  const [dangGui, startTransition] = useLuu()
  return (
    <div className="sticky bottom-0 mt-auto flex gap-2 border-t bg-popover p-4">
      <Button
        disabled={dangGui}
        onClick={() =>
          startTransition(async () => {
            const { loi } = await duyetGiayTo(maGoi, yc, tep)
            if (loi) toast.error("Chưa duyệt được", { description: loi })
            else toast.success("Đã duyệt")
          })
        }
      >
        <CheckIcon data-icon="inline-start" />
        Duyệt
      </Button>
      <FormDialog trigger={<Button variant="outline">Trả lại</Button>} title="Trả lại" nut="Trả lại" action={traLaiGiayTo.bind(null, maGoi, yc, tep)}>
        <OChu label="Cần sửa gì" name="ghi_chu" required maxLength={1000} />
      </FormDialog>
    </div>
  )
}

/** Lấy bản dự phòng ra thay: bản cũ vẫn giữ ở các lần trước. */
function NutLayRa({ maGoi, yc, id, ten }: { maGoi: string; yc: string; id: number; ten: string }) {
  const [dangGui, startTransition] = useLuu()
  return (
    <Button
      size="sm"
      variant="outline"
      disabled={dangGui}
      aria-label={`Lấy ra dùng: ${ten}`}
      onClick={() =>
        startTransition(async () => {
          const { loi } = await thayBangDuPhong(maGoi, yc, id)
          if (loi) toast.error("Chưa thay được", { description: loi })
          else toast.success("Đã thay, máy đang soi lại")
        })
      }
    >
      Lấy ra dùng
    </Button>
  )
}
