"use client"

import * as React from "react"
import { PlusIcon, Trash2Icon } from "lucide-react"
import { toast } from "sonner"

import { Button } from "@/components/ui/button"
import { Card, CardAction, CardHeader, CardTitle } from "@/components/ui/card"
import { FormDialog, OChu } from "@/components/shared/form-dialog"
import { InfoTip } from "@/components/shared/info-tip"
import { useLuu } from "@/hooks/use-luu"
import { themLienHe, xoaLienHe } from "@/lib/actions/tham-muu"
import { ngay } from "@/lib/format"
import type { LienHe } from "@/lib/types"

const VIEC = ["Làm rõ hồ sơ mời thầu", "Khảo sát hiện trường", "Hỏi thanh toán", "Giải quyết kiến nghị"]

export function LienHeBen({ ds, maGoi }: { ds: LienHe[]; maGoi: string }) {
  const goiY = React.useId()
  return (
    <Card className="gap-0 pb-0">
      <CardHeader>
        <CardTitle className="flex items-center gap-1">
          Liên hệ
          <InfoTip label="Liên hệ">Chỉ lưu đầu mối của cơ quan, có nguồn. Không lưu số di động của cá nhân.</InfoTip>
        </CardTitle>
        <CardAction>
          <FormDialog
            trigger={
              <Button size="sm" variant="outline">
                <PlusIcon data-icon="inline-start" />
                Thêm
              </Button>
            }
            title="Thêm liên hệ"
            nut="Lưu"
            action={themLienHe.bind(null, maGoi)}
          >
            <OChu label="Liên hệ để làm gì" name="viec" list={goiY} maxLength={80} required />
            <datalist id={goiY}>
              {VIEC.map((v) => (
                <option key={v} value={v} />
              ))}
            </datalist>
            <OChu label="Phòng, bộ phận" name="dau_moi" maxLength={120} required />
            <OChu label="Điện thoại cơ quan" name="dien_thoai" type="tel" className="so" />
            <OChu label="Email" name="email" type="email" maxLength={120} />
            <OChu label="Địa chỉ" name="dia_chi" maxLength={300} />
            <OChu label="Lấy từ đâu" name="nguon" maxLength={300} required />
          </FormDialog>
        </CardAction>
      </CardHeader>
      {ds.length === 0 ? (
        <p className="border-t px-4 py-6 text-[13px] text-muted-foreground">Chưa có liên hệ</p>
      ) : (
        <ul className="divide-y border-t">
          {ds.map((l) => (
            <DongLienHe key={l.id} l={l} maGoi={maGoi} />
          ))}
        </ul>
      )}
    </Card>
  )
}

function DongLienHe({ l, maGoi }: { l: LienHe; maGoi: string }) {
  const [dangGui, startTransition] = useLuu()
  const [chac, setChac] = React.useState(false)
  const xoa = () =>
    startTransition(async () => {
      const { loi } = await xoaLienHe(maGoi, l.id)
      if (loi) toast.error("Chưa xóa được", { description: loi })
      else toast.success("Đã xóa")
    })
  return (
    <li className="flex items-start gap-3 px-4 py-3 text-[13px]">
      <div className="min-w-0 flex-1">
        <div className="text-sm font-medium">{l.viec}</div>
        <div>{l.dau_moi}</div>
        <div className="so flex flex-wrap gap-x-4 gap-y-0.5">
          {l.dien_thoai && (
            <a className="text-primary hover:underline" href={`tel:${l.dien_thoai.replace(/[^\d+]/g, "")}`}>
              {l.dien_thoai}
            </a>
          )}
          {l.email && (
            <a className="break-all text-primary hover:underline" href={`mailto:${l.email}`}>
              {l.email}
            </a>
          )}
          {l.dia_chi && <span>{l.dia_chi}</span>}
        </div>
        <div className="text-xs break-words text-muted-foreground">
          {l.nguon}, <span className="so">{ngay(l.ngay)}</span>
        </div>
      </div>
      {chac ? (
        <div className="flex gap-2">
          <Button size="sm" variant="destructive" disabled={dangGui} onClick={xoa}>
            Xóa hẳn
          </Button>
          <Button size="sm" variant="outline" onClick={() => setChac(false)}>
            Hủy
          </Button>
        </div>
      ) : (
        <Button size="icon-sm" variant="ghost" aria-label={`Xóa liên hệ ${l.viec}`} title="Xóa" onClick={() => setChac(true)}>
          <Trash2Icon />
        </Button>
      )}
    </li>
  )
}
