import type { LucideIcon } from "lucide-react"
import { cn } from "cn"

import { InfoTip } from "@/components/shared/info-tip"
import { Card, CardContent } from "@/components/ui/card"

export type Tone = "primary" | "warning" | "success" | "destructive" | "info"

const TONE: Record<Tone, { chu: string; dot: string }> = {
  primary: { chu: "text-primary", dot: "bg-primary" },
  warning: { chu: "text-warning", dot: "bg-warning" },
  success: { chu: "text-success", dot: "bg-success" },
  destructive: { chu: "text-destructive", dot: "bg-destructive" },
  info: { chu: "text-info", dot: "bg-info" },
}

/** Ô số liệu: chỉ nhãn và số. Nhãn không tự nói đủ nghĩa thì thêm `info`. */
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
      <CardContent className="flex flex-col gap-1.5">
        <div className="flex items-center justify-between gap-2">
          <span className="flex items-center gap-1 text-[13px] text-muted-foreground">
            {label}
            {info && <InfoTip label={label}>{info}</InfoTip>}
          </span>
          {Icon ? (
            <Icon className={cn("size-4 shrink-0", t.chu)} />
          ) : (
            <span className={cn("size-1.5", t.dot)} />
          )}
        </div>
        <span className="so font-heading text-2xl leading-tight font-semibold tracking-tight">{value}</span>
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
