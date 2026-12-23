"use client"

import { UserPlusIcon } from "lucide-react"

import { Avatar, AvatarFallback } from "@/components/ui/avatar"
import { Tooltip, TooltipContent, TooltipTrigger } from "@/components/ui/tooltip"
import { ngay } from "@/lib/format"

export interface NguoiTrongVaiTro {
  ho_ten: string
  het_han: string | null
}

// Tên người Việt đứng cuối họ tên: "Nguyễn Văn An" → "A".
const chuDau = (hoTen: string) => {
  const tu = hoTen.trim().split(/\s+/)
  return (tu[tu.length - 1]?.charAt(0) ?? "?").toUpperCase()
}

/** Dãy ô người cho một vai trò: mỗi vị trí cần là một ô, ô trống viền đứt nét. */
export function RoleSlots({ vaiTro, can, nguoi }: { vaiTro: string; can: number; nguoi: NguoiTrongVaiTro[] }) {
  const trong = Math.max(0, can - nguoi.length)
  return (
    <ul className="flex flex-wrap gap-1.5" aria-label={`Vị trí ${vaiTro}`}>
      {nguoi.map((n, i) => (
        <li key={`${n.ho_ten}-${i}`}>
          <Tooltip>
            <TooltipTrigger asChild>
              <button type="button" className="rounded-full focus-visible:ring-[3px] focus-visible:ring-ring/50 focus-visible:outline-none" aria-label={n.ho_ten}>
                <Avatar>
                  <AvatarFallback className="bg-primary/10 font-medium text-primary">{chuDau(n.ho_ten)}</AvatarFallback>
                </Avatar>
              </button>
            </TooltipTrigger>
            <TooltipContent>
              <div className="flex flex-col">
                <span className="font-medium">{n.ho_ten}</span>
                <span className="opacity-80">{n.het_han ? `Chứng chỉ hết hạn ${ngay(n.het_han)}` : "Chưa có chứng chỉ"}</span>
              </div>
            </TooltipContent>
          </Tooltip>
        </li>
      ))}
      {Array.from({ length: trong }, (_, i) => (
        <li key={`trong-${i}`}>
          <Tooltip>
            <TooltipTrigger asChild>
              <button
                type="button"
                className="rounded-full focus-visible:ring-[3px] focus-visible:ring-ring/50 focus-visible:outline-none"
                aria-label={`${vaiTro}: vị trí còn trống`}
              >
                <Avatar className="after:hidden">
                  <AvatarFallback className="border border-dashed border-destructive bg-destructive/5 text-destructive">
                    <UserPlusIcon className="size-3.5" aria-hidden />
                  </AvatarFallback>
                </Avatar>
              </button>
            </TooltipTrigger>
            <TooltipContent>Vị trí còn trống</TooltipContent>
          </Tooltip>
        </li>
      ))}
    </ul>
  )
}
