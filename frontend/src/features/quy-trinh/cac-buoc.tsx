"use client"

import * as React from "react"
import { CheckIcon } from "lucide-react"
import { toast } from "sonner"

import { Button } from "@/components/ui/button"
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card"
import { Dialog, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle } from "@/components/ui/dialog"
import { Field, FieldError, FieldLabel } from "@/components/ui/field"
import { Textarea } from "@/components/ui/textarea"
import { useLuu } from "@/hooks/use-luu"
import { chuyenBuoc } from "@/lib/actions/quy-trinh"
import type { ChuyenBuoc, QuyTrinh } from "@/lib/types"
import { cn } from "@/lib/utils"

export function CacBuoc({ q }: { q: QuyTrinh }) {
  const [chon, setChon] = React.useState<ChuyenBuoc | null>(null)
  const [ghiChu, setGhiChu] = React.useState("")
  const [loi, setLoi] = React.useState<string | null>(null)
  const [dangGui, startTransition] = useLuu()

  const ketThuc = q.ket_thuc.find((k) => k.ma === q.buoc)
  const viTri = q.cac_buoc.findIndex((b) => b.ma === q.buoc)
  // Trúng hay trượt thì đã đi hết các bước. Không dự thầu thì dừng giữa chừng, nhật ký ghi dừng ở đâu.
  const daQua = (i: number) => (ketThuc ? q.buoc !== "bo" : i < viTri)
  const buoc = q.cac_buoc[viTri]
  const duoc = q.chuyen.filter((c) => c.duoc)
  const cho = q.chuyen.filter((c) => !c.duoc)

  const gui = () => {
    if (!chon) return
    setLoi(null)
    startTransition(async () => {
      const kq = await chuyenBuoc(q.ma, q.buoc, chon.den, ghiChu)
      if (kq.loi !== null) setLoi(kq.loi)
      else {
        toast.success(`Đã ghi: ${chon.ten}`)
        setChon(null)
      }
    })
  }

  return (
    <Card>
      <CardHeader>
        <CardTitle>{ketThuc ? ketThuc.ten : `Bước ${viTri + 1}: ${q.ten_buoc}`}</CardTitle>
        <CardDescription>
          {ketThuc ? "Gói đã kết thúc. Diễn biến nằm trong nhật ký." : buoc?.mo_ta}
          {!ketThuc && q.tong_yeu_cau > 0 && ` Còn ${q.chua_dat}/${q.tong_yeu_cau} yêu cầu chưa đạt.`}
        </CardDescription>
      </CardHeader>
      <CardContent className="flex flex-col gap-5">
        <ol className="grid gap-px border bg-border sm:grid-cols-2 lg:grid-cols-7" aria-label="Các bước của gói thầu">
          {q.cac_buoc.map((b, i) => {
            const hien = b.ma === q.buoc
            return (
              <li
                key={b.ma}
                aria-current={hien ? "step" : undefined}
                className={cn("flex items-center gap-2 bg-card px-3 py-2.5 text-sm", hien ? "bg-primary font-medium text-primary-foreground" : !daQua(i) && "text-muted-foreground")}
              >
                <span className="so w-4 shrink-0">{daQua(i) ? <CheckIcon className="size-4 text-success" aria-label="Đã xong" /> : i + 1}</span>
                <span>{b.ten}</span>
              </li>
            )
          })}
        </ol>

        {duoc.length > 0 && (
          <div className="flex flex-wrap gap-2">
            {duoc.map((c, i) => (
              <Button
                key={c.den}
                variant={i === 0 ? "default" : "outline"}
                onClick={() => {
                  setChon(c)
                  setGhiChu("")
                  setLoi(null)
                }}
              >
                {c.ten}
              </Button>
            ))}
          </div>
        )}
        {cho.length > 0 && (
          <ul className="flex flex-col gap-1 text-sm text-muted-foreground">
            {cho.map((c) => (
              <li key={c.den}>
                <span className="text-foreground">{c.ten}.</span> {c.vi_sao}.
              </li>
            ))}
          </ul>
        )}
      </CardContent>

      <Dialog open={chon !== null} onOpenChange={(v) => !v && setChon(null)}>
        <DialogContent>
          <DialogHeader>
            <DialogTitle>{chon?.ten}</DialogTitle>
            <DialogDescription>Tên bạn, thời điểm và ghi chú được lưu vào nhật ký của gói.</DialogDescription>
          </DialogHeader>
          <Field>
            <FieldLabel htmlFor="ghi-chu-buoc">{chon?.ghi_chu ?? "Ghi chú (không bắt buộc)"}</FieldLabel>
            <Textarea id="ghi-chu-buoc" value={ghiChu} onChange={(e) => setGhiChu(e.target.value)} maxLength={900} rows={3} />
          </Field>
          {loi && <FieldError role="alert">{loi}</FieldError>}
          <DialogFooter>
            <Button variant="outline" onClick={() => setChon(null)}>
              Hủy
            </Button>
            <Button onClick={gui} disabled={dangGui || (chon?.ghi_chu != null && !ghiChu.trim())}>
              {dangGui ? "Đang ghi" : chon?.ten}
            </Button>
          </DialogFooter>
        </DialogContent>
      </Dialog>
    </Card>
  )
}
