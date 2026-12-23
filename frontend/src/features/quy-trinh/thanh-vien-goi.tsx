"use client"

import * as React from "react"
import { XIcon } from "lucide-react"
import { toast } from "sonner"

import { Button } from "@/components/ui/button"
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card"
import { Select, SelectContent, SelectGroup, SelectItem, SelectTrigger, SelectValue } from "@/components/ui/select"
import { useLuu } from "@/hooks/use-luu"
import { boThanhVien, themThanhVien } from "@/lib/actions/quy-trinh"
import type { NguoiDung, QuyTrinh } from "@/lib/types"

/** `nguoi` là null khi người xem không có quyền phân công. */
export function ThanhVienGoi({ ma, ds, nguoi }: { ma: string; ds: QuyTrinh["thanh_vien"]; nguoi: NguoiDung[] | null }) {
  const [dangGui, startTransition] = useLuu()
  const lam = (viec: () => Promise<{ loi: string | null }>) =>
    startTransition(async () => {
      const { loi } = await viec()
      if (loi) toast.error("Chưa lưu được", { description: loi })
    })
  const conLai = (nguoi ?? []).filter((n) => !ds.some((t) => t.id === n.id))

  return (
    <Card>
      <CardHeader>
        <CardTitle>Người trong gói</CardTitle>
        <CardDescription>Giám đốc và trưởng phòng xem được mọi gói. Người khác phải có tên ở đây.</CardDescription>
      </CardHeader>
      <CardContent className="flex flex-col gap-4">
        {ds.length > 0 && (
          <ul className="divide-y">
            {ds.map((t) => (
              <li key={t.id} className="flex items-center justify-between gap-2 py-2 first:pt-0">
                <span className="min-w-0 text-sm">
                  <span className="block font-medium">{t.ho_ten}</span>
                  <span className="block text-xs text-muted-foreground">
                    {t.ten_vai_tro}, {t.phong}
                  </span>
                </span>
                {nguoi && (
                  <Button variant="ghost" size="icon-sm" disabled={dangGui} aria-label={`Bỏ ${t.ho_ten} khỏi gói`} onClick={() => lam(() => boThanhVien(ma, t.id))}>
                    <XIcon />
                  </Button>
                )}
              </li>
            ))}
          </ul>
        )}
        {conLai.length > 0 && (
          <Select value="" disabled={dangGui} onValueChange={(v) => lam(() => themThanhVien(ma, Number(v)))}>
            <SelectTrigger className="w-full" aria-label="Thêm người vào gói">
              <SelectValue placeholder="Thêm người vào gói" />
            </SelectTrigger>
            <SelectContent>
              <SelectGroup>
                {conLai.map((n) => (
                  <SelectItem key={n.id} value={String(n.id)}>
                    {n.ho_ten}, {n.phong}
                  </SelectItem>
                ))}
              </SelectGroup>
            </SelectContent>
          </Select>
        )}
      </CardContent>
    </Card>
  )
}
