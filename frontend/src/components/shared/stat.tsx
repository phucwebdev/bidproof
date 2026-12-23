import type { LucideIcon } from "lucide-react"
import { cn } from "cn"

import { Card, CardContent } from "@/components/ui/card"

export type Tone = "primary" | "warning" | "success" | "destructive" | "info"

const TONE: Record<Tone, { chu: string; dot: string }> = {
  primary: { chu: "text-primary", dot: "bg-primary" },
  warning: { chu: "text-warning", dot: "bg-warning" },
  success: { chu: "text-success", dot: "bg-success" },
  destructive: { chu: "text-destructive", dot: "bg-destructive" },
  info: { chu: "text-info", dot: "bg-info" },
}

/** Ô số liệu: nhãn, số lớn màu chữ thường, sắc thái chỉ nằm ở biểu tượng. */
export function Stat({
  label,
  value,
  hint,
  icon: Icon,
  tone = "primary",
}: {
  label: string
  value: React.ReactNode
  hint?: React.ReactNode
  icon?: LucideIcon
  tone?: Tone
}) {
  const t = TONE[tone]
  return (
    <Card size="sm" className="gap-0">
      <CardContent className="flex flex-col gap-1.5">
        <div className="flex items-center justify-between gap-2">
          <span className="text-[13px] text-muted-foreground">{label}</span>
          {Icon ? (
            <Icon className={cn("size-4 shrink-0", t.chu)} />
          ) : (
            <span className={cn("size-1.5", t.dot)} />
          )}
        </div>
        <div className="flex flex-col gap-0.5">
          <span className="so font-heading text-2xl leading-tight font-semibold tracking-tight">{value}</span>
          {hint && <span className="text-xs text-muted-foreground">{hint}</span>}
        </div>
      </CardContent>
    </Card>
  )
}
