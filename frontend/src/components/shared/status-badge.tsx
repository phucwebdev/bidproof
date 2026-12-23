import { CircleCheckIcon, CircleDashedIcon, CircleAlertIcon, EyeIcon } from "lucide-react"

import { Badge } from "@/components/ui/badge"
import type { KetLuan } from "@/lib/types"

// Trạng thái luôn có chữ và biểu tượng; màu không phải tín hiệu duy nhất.
const KIEU = {
  "Đạt": { variant: "success", icon: CircleCheckIcon },
  "Thiếu": { variant: "destructive", icon: CircleAlertIcon },
  "Cần người xem": { variant: "warning", icon: EyeIcon },
  "Chưa kiểm được": { variant: "outline", icon: CircleDashedIcon },
} as const

export function StatusBadge({ value }: { value: KetLuan }) {
  const { variant, icon: Icon } = KIEU[value]
  return (
    <Badge variant={variant}>
      <Icon data-icon="inline-start" />
      {value}
    </Badge>
  )
}
