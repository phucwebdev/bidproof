import { Progress } from "@/components/ui/progress"
import { cn } from "@/lib/utils"

export interface BarItem {
  label: React.ReactNode
  value: number
  display: React.ReactNode
  tone?: "default" | "muted" | "highlight"
}

/** Danh sách thanh ngang: nhãn bên trái, độ dài so với giá trị lớn nhất, số bên phải. */
export function BarList({ items }: { items: BarItem[] }) {
  const max = Math.max(...items.map((i) => i.value), 0) || 1
  return (
    <ul className="flex flex-col gap-3">
      {items.map((it, i) => (
        <li key={i} className="grid grid-cols-1 items-center gap-x-4 gap-y-1.5 sm:grid-cols-[minmax(0,14rem)_1fr_9rem]">
          <span className="truncate text-sm">{it.label}</span>
          <Progress
            value={(100 * it.value) / max}
            aria-hidden
            className={cn(
              "h-2 sm:order-none",
              it.tone === "muted" && "*:data-[slot=progress-indicator]:bg-chart-2",
              it.tone === "highlight" && "*:data-[slot=progress-indicator]:bg-destructive",
            )}
          />
          <span className="so text-sm text-muted-foreground sm:text-right">{it.display}</span>
        </li>
      ))}
    </ul>
  )
}
