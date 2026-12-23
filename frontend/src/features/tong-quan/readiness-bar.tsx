import { Tooltip, TooltipContent, TooltipTrigger } from "@/components/ui/tooltip"
import { cn } from "@/lib/utils"
import { KET_LUAN, type KetLuan } from "@/lib/types"

const MAU: Record<KetLuan, string> = {
  "Đạt": "bg-success",
  "Thiếu": "bg-destructive",
  "Cần người xem": "bg-warning",
  "Chưa kiểm được": "bg-muted-foreground/40",
}

/** Thanh xếp chồng: mỗi đoạn là một kết luận, rộng theo số yêu cầu. */
export function ReadinessBar({ dem }: { dem: Record<KetLuan, number> }) {
  const tong = KET_LUAN.reduce((s, k) => s + dem[k], 0) || 1
  const thuTu: KetLuan[] = ["Đạt", "Cần người xem", "Chưa kiểm được", "Thiếu"]
  return (
    <div
      className="flex h-3 w-full gap-0.5 overflow-hidden rounded-full"
      role="img"
      aria-label={thuTu.map((k) => `${dem[k]} ${k}`).join(", ")}
    >
      {thuTu
        .filter((k) => dem[k] > 0)
        .map((k) => (
          <Tooltip key={k}>
            <TooltipTrigger asChild>
              <div className={cn("h-full", MAU[k])} style={{ width: `${(100 * dem[k]) / tong}%` }} />
            </TooltipTrigger>
            <TooltipContent>
              {dem[k]} {k}
            </TooltipContent>
          </Tooltip>
        ))}
    </div>
  )
}
