import type { LucideIcon } from "lucide-react"
import { cn } from "cn"

import { Card, CardContent } from "@/components/ui/card"

export type Tone = "primary" | "warning" | "success" | "destructive" | "info"

const TONE: Record<Tone, { chip: string; dot: string }> = {
  primary: { chip: "text-primary bg-primary/8 ring-primary/15", dot: "bg-primary" },
  warning: { chip: "text-warning bg-warning/10 ring-warning/20", dot: "bg-warning" },
  success: { chip: "text-success bg-success/10 ring-success/20", dot: "bg-success" },
  destructive: { chip: "text-destructive bg-destructive/8 ring-destructive/20", dot: "bg-destructive" },
  info: { chip: "text-info bg-info/10 ring-info/20", dot: "bg-info" },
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
      <CardContent className="flex flex-col gap-3">
        <div className="flex items-center justify-between gap-2">
          <span className="text-[13px] text-muted-foreground">{label}</span>
          {Icon ? (
            <span className={cn("flex size-7 shrink-0 items-center justify-center rounded-md ring-1", t.chip)}>
              <Icon className="size-3.5" />
            </span>
          ) : (
            <span className={cn("size-1.5 rounded-full", t.dot)} />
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
