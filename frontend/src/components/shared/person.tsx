import { Avatar, AvatarFallback } from "@/components/ui/avatar"
import { cn } from "@/lib/utils"

/** Tên người Việt đứng cuối họ tên: "Nguyễn Văn An" → "A". */
export const chuDau = (hoTen: string) => {
  const tu = hoTen.trim().split(/\s+/)
  return (tu[tu.length - 1]?.charAt(0) ?? "?").toUpperCase()
}

const MAU = [
  "bg-primary/12 text-primary",
  "bg-success/12 text-success",
  "bg-warning/12 text-warning",
  "bg-info/12 text-info",
] as const
// Cùng một người luôn cùng màu. Màu chỉ để dễ dò mắt, không mang nghĩa.
const mauCua = (hoTen: string) => MAU[[...hoTen].reduce((t, c) => t + c.charCodeAt(0), 0) % MAU.length]

/** Người phụ trách trong bảng: chữ đầu của tên và họ tên. */
export function Person({ name }: { name: string }) {
  return (
    <span className="flex items-center gap-2">
      <Avatar size="sm" aria-hidden className="after:hidden">
        <AvatarFallback className={cn("font-medium", mauCua(name))}>{chuDau(name)}</AvatarFallback>
      </Avatar>
      {name}
    </span>
  )
}
