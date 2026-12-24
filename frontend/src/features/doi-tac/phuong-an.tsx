"use client"

import * as React from "react"
import { CheckIcon, CircleAlertIcon, PencilIcon } from "lucide-react"
import { toast } from "sonner"

import { Badge } from "@/components/ui/badge"
import { Button } from "@/components/ui/button"
import { Card, CardAction, CardContent, CardHeader, CardTitle } from "@/components/ui/card"
import { Field, FieldLabel } from "@/components/ui/field"
import { Input } from "@/components/ui/input"
import { FormDialog, OChu } from "@/components/shared/form-dialog"
import { useLuu } from "@/hooks/use-luu"
import { chonPhuongAn, luuPhuongAn } from "@/lib/actions/tham-muu"
import { ngay, pt, so, ty } from "@/lib/format"
import type { PhuongAn, ThamMuu } from "@/lib/types"
import { cn } from "@/lib/utils"

type HangMuc = { ten: string; don_vi: string }
type MucGia = NonNullable<ThamMuu["doi_tac"]>["muc_gia"]

/** Ba phương án cạnh nhau. Thiếu số nào thì nói thiếu, không ra tổng. */
export function BaPhuongAn({
  ds,
  mucGia,
  hangMuc,
  goiY,
  maGoi,
  sua,
}: {
  ds: PhuongAn[]
  mucGia: MucGia
  hangMuc: HangMuc[]
  /** Tên gợi ý cho ô đối tác. */
  goiY: string[]
  maGoi: string
  sua: boolean
}) {
  const [dangGui, startTransition] = useLuu()
  const chon = (p: PhuongAn) =>
    startTransition(async () => {
      const { loi } = await chonPhuongAn(maGoi, p.ma)
      if (loi) toast.error("Chưa lưu được", { description: loi })
      else toast.success(`Đã chọn ${p.ten.toLowerCase()}`)
    })
  return (
    <div className="grid gap-4 lg:grid-cols-3">
      {ds.map((p) => (
        <Card key={p.ma} className={cn(p.chon && "ring-2 ring-primary")}>
          <CardHeader>
            <CardTitle>{p.ten}</CardTitle>
            {p.chon && (
              <CardAction>
                <Badge>
                  <CheckIcon data-icon="inline-start" />
                  Đang chọn
                </Badge>
              </CardAction>
            )}
          </CardHeader>
          <CardContent className="flex flex-1 flex-col gap-4 text-[13px]">
            <dl className="flex flex-col gap-2">
              <Dong ten="Đối tác">{p.ma === "tu_lam" ? "Không" : p.doi_tac || "Chưa chọn"}</Dong>
              {p.ma !== "tu_lam" && <Dong ten="Giao đi">{Object.keys(p.viec).join("; ") || "Chưa chọn"}</Dong>}
              {p.ma === "lien_danh" && <Dong ten="Đối tác nhận">{p.ty_le !== null ? `${p.ty_le}%` : "Chưa rõ"}</Dong>}
              {p.ma === "thue_ngoai" && <Dong ten="Báo giá đến">{ngay(p.hieu_luc_den) || "Chưa rõ"}</Dong>}
              <Dong ten="Chi phí của mình">{p.chi_phi !== null ? ty(p.chi_phi) : "Chưa tính được"}</Dong>
            </dl>
            {p.vuong.length > 0 ? (
              <ul className="flex flex-col gap-1.5 text-destructive">
                {p.vuong.map((v) => (
                  <li key={v} className="flex items-start gap-1.5">
                    <CircleAlertIcon className="mt-0.5 size-3.5 shrink-0" aria-hidden />
                    {v}
                  </li>
                ))}
              </ul>
            ) : (
              <dl className="divide-y rounded-lg border">
                {mucGia.map((m, i) => (
                  <div key={m.ten} className="flex items-baseline justify-between gap-3 px-3 py-2">
                    <dt>
                      {m.ten}
                      {m.giam > 0 && <span className="so text-muted-foreground"> giảm {pt(m.giam)}</span>}
                    </dt>
                    <dd className={cn("so font-semibold", (p.con_lai[i] ?? 0) < 0 && "text-destructive")}>{ty(p.con_lai[i] ?? 0)}</dd>
                  </div>
                ))}
              </dl>
            )}
            {sua && (
              <div className="mt-auto flex flex-wrap gap-2">
                {!p.chon && (
                  <Button size="sm" variant="outline" disabled={dangGui} aria-label={`Chọn ${p.ten}`} onClick={() => chon(p)}>
                    Chọn
                  </Button>
                )}
                {p.ma !== "tu_lam" && hangMuc.length > 0 && <SuaPhuongAn p={p} hangMuc={hangMuc} goiY={goiY} maGoi={maGoi} />}
              </div>
            )}
          </CardContent>
        </Card>
      ))}
    </div>
  )
}

function Dong({ ten, children }: { ten: string; children: React.ReactNode }) {
  return (
    <div className="flex items-baseline justify-between gap-4">
      <dt className="shrink-0 text-muted-foreground">{ten}</dt>
      <dd className="so text-right font-medium text-pretty">{children}</dd>
    </div>
  )
}

function SuaPhuongAn({ p, hangMuc, goiY, maGoi }: { p: PhuongAn; hangMuc: HangMuc[]; goiY: string[]; maGoi: string }) {
  const id = React.useId()
  const thue = p.ma === "thue_ngoai"
  return (
    <FormDialog
      trigger={
        <Button size="sm" variant="outline" aria-label={`Sửa ${p.ten}`}>
          <PencilIcon data-icon="inline-start" />
          Sửa
        </Button>
      }
      title={p.ten}
      nut="Lưu"
      xong="Đã lưu"
      action={luuPhuongAn.bind(null, maGoi, p.ma as PhuongAn["ma"])}
    >
      <OChu label="Đối tác" name="doi_tac" list={`${id}-dt`} defaultValue={p.doi_tac} maxLength={200} required />
      <datalist id={`${id}-dt`}>
        {goiY.map((t) => (
          <option key={t} value={t} />
        ))}
      </datalist>
      {thue ? (
        <OChu label="Báo giá đến ngày" name="hieu_luc_den" type="date" className="so" defaultValue={p.hieu_luc_den ?? ""} />
      ) : (
        <OChu label="Đối tác nhận bao nhiêu phần trăm hợp đồng" name="ty_le" inputMode="numeric" className="so" defaultValue={p.ty_le ?? ""} required />
      )}
      <Field>
        <FieldLabel asChild>
          <span id={`${id}-hm`}>{thue ? "Hạng mục thuê và đơn giá đã gồm thuế" : "Hạng mục đối tác làm"}</span>
        </FieldLabel>
        <div role="group" aria-labelledby={`${id}-hm`} className="divide-y rounded-lg border">
          {hangMuc.map((h) => (
            <div key={h.ten} className="flex min-h-11 items-center gap-3 px-3 py-1.5">
              <label className="flex flex-1 items-center gap-2.5 text-sm">
                <input type="checkbox" name="viec" value={h.ten} defaultChecked={h.ten in p.viec} className="size-4 shrink-0 accent-primary" />
                {h.ten}
              </label>
              {thue && (
                <Input
                  name={`gia:${h.ten}`}
                  inputMode="numeric"
                  placeholder={`đồng/${h.don_vi}`}
                  defaultValue={p.viec[h.ten] != null ? so(p.viec[h.ten]!) : ""}
                  aria-label={`Đơn giá ${h.ten}`}
                  className="so w-32 text-right"
                />
              )}
            </div>
          ))}
        </div>
      </Field>
    </FormDialog>
  )
}
