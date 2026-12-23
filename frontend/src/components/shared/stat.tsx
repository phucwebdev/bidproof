import type { LucideIcon } from "lucide-react"
import { cn } from "cn"

import { InfoTip } from "@/components/shared/info-tip"
import { Card, CardContent } from "@/components/ui/card"

export type Tone = "primary" | "warning" | "success" | "destructive" | "info"

const TONE: Record<Tone, { chu: string; nen: string }> = {
  primary: { chu: "text-primary", nen: "bg-primary/10" },
  warning: { chu: "text-warning", nen: "bg-warning/10" },
  success: { chu: "text-success", nen: "bg-success/10" },
  destructive: { chu: "text-destructive", nen: "bg-destructive/10" },
  info: { chu: "text-info", nen: "bg-info/10" },
}

/** Ô số liệu: biểu tượng bên trái, nhãn và số cùng sắc thái. Nhãn không tự nói đủ nghĩa thì thêm `info`. */
export function Stat({
  label,
  value,
  info,
  icon: Icon,
  tone = "primary",
}: {
  label: string
  value: React.ReactNode
  info?: React.ReactNode
  icon?: LucideIcon
  tone?: Tone
}) {
  const t = TONE[tone]
  return (
    <Card size="sm" className="gap-0">
      <CardContent className="flex items-center gap-3">
        {Icon && (
          <span className={cn("flex size-9 shrink-0 items-center justify-center max-[359px]:hidden", t.nen, t.chu)}>
            <Icon className="size-5" />
          </span>
        )}
        <div className="flex min-w-0 flex-col">
          <span className="flex items-center gap-1 text-[13px]">
            {label}
            {info && <InfoTip label={label}>{info}</InfoTip>}
          </span>
          <span className={cn("so text-lg leading-tight font-semibold", t.chu)}>{value}</span>
        </div>
      </CardContent>
    </Card>
  )
}

/** Dải số liệu: một khung viền chia ô, 3 hoặc 4 ô. Ô lẻ cuối tự kéo hết hàng ở màn hẹp. */
export function StatGrid({ cot, children }: { cot: 3 | 4; children: React.ReactNode }) {
  return (
    <div
      className={cn(
        "grid grid-cols-2 gap-px border bg-border *:data-[slot=card]:border-0",
        cot === 3 ? "max-sm:*:last:col-span-2 sm:grid-cols-3" : "lg:grid-cols-4",
      )}
    >
      {children}
    </div>
  )
}
