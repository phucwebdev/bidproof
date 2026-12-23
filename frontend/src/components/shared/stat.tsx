import type { LucideIcon } from "lucide-react"
import { cn } from "cn"

import { InfoTip } from "@/components/shared/info-tip"
import { Card, CardContent } from "@/components/ui/card"

export type Tone = "primary" | "warning" | "success" | "destructive" | "info"

const TONE: Record<Tone, string> = {
  primary: "text-primary",
  warning: "text-warning",
  success: "text-success",
  destructive: "text-destructive",
  info: "text-info",
}

/** Ô số liệu: biểu tượng bên trái, nhãn và số bên phải. Chỉ số báo sai mới tô đỏ. Nhãn không tự nói đủ nghĩa thì thêm `info`. */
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
  return (
    <Card size="sm" className="gap-0">
      <CardContent className="flex items-center gap-3">
        {Icon && (
          <span
            className={cn(
              "flex size-9 shrink-0 items-center justify-center rounded-full bg-muted max-[359px]:hidden sm:size-11",
              TONE[tone],
            )}
          >
            <Icon className="size-5" />
          </span>
        )}
        <div className="flex min-w-0 flex-col">
          <span className="flex items-center gap-1 text-[13px] text-muted-foreground">
            {label}
            {info && <InfoTip label={label}>{info}</InfoTip>}
          </span>
          <span className={cn("so text-xl leading-tight font-semibold tracking-tight", tone === "destructive" && "text-destructive")}>{value}</span>
        </div>
      </CardContent>
    </Card>
  )
}

/** Hàng thẻ số liệu, 3 hoặc 4 thẻ. Ô lẻ cuối tự kéo hết hàng ở màn hẹp. */
export function StatGrid({ cot, children }: { cot: 3 | 4; children: React.ReactNode }) {
  return (
    <div className={cn("grid grid-cols-2 gap-3 lg:gap-4", cot === 3 ? "max-sm:*:last:col-span-2 sm:grid-cols-3" : "lg:grid-cols-4")}>
      {children}
    </div>
  )
}
