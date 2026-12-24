"use client"

import { toast } from "sonner"

import { Select, SelectContent, SelectGroup, SelectItem, SelectTrigger, SelectValue } from "@/components/ui/select"
import { useLuu } from "@/hooks/use-luu"
import { giaoViec } from "@/lib/actions/quy-trinh"
import type { NguoiDung, YeuCau } from "@/lib/types"

/** Dropdown giao một yêu cầu cho một người, chọn là lưu. */
export function GiaoCho({ ma, yc, nguoi }: { ma: string; yc: Pick<YeuCau, "ma" | "phong" | "nguoi" | "nguoi_dung_id">; nguoi: NguoiDung[] }) {
  const [dangGui, startTransition] = useLuu()
  return (
    <Select
      value={yc.nguoi_dung_id ? String(yc.nguoi_dung_id) : ""}
      disabled={dangGui}
      onValueChange={(v) =>
        startTransition(async () => {
          const { loi } = await giaoViec(ma, yc.ma, Number(v))
          if (loi) toast.error("Chưa lưu được", { description: loi })
        })
      }
    >
      <SelectTrigger size="sm" className="w-full" aria-label={`Người phụ trách ${yc.ma}`}>
        <SelectValue placeholder={yc.nguoi || "Chưa giao"} />
      </SelectTrigger>
      <SelectContent>
        <SelectGroup>
          {/* Người của phòng lo việc này đứng trước. */}
          {[...nguoi]
            .sort((a, b) => Number(b.phong === yc.phong) - Number(a.phong === yc.phong))
            .map((n) => (
              <SelectItem key={n.id} value={String(n.id)}>
                {n.ho_ten}, {n.phong}
              </SelectItem>
            ))}
        </SelectGroup>
      </SelectContent>
    </Select>
  )
}
