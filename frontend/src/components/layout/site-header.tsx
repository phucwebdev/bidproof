"use client"

import { CalendarClockIcon } from "lucide-react"

import { Button } from "@/components/ui/button"
import { Popover, PopoverContent, PopoverTrigger } from "@/components/ui/popover"
import { SidebarTrigger } from "@/components/ui/sidebar"
import { AmendmentSwitch } from "@/components/layout/amendment-switch"
import { CommandMenu, type SearchIndex } from "@/components/layout/command-menu"
import { cn } from "@/lib/utils"

export function SiteHeader({
  ngayDong,
  ngayGoc,
  conLai,
  suaDoi,
  coSuaDoi,
  ngayMoi,
  index,
}: {
  ngayDong: string
  ngayGoc: string
  conLai: number
  suaDoi: boolean
  coSuaDoi: boolean
  ngayMoi: string
  index: SearchIndex
}) {
  const con = conLai < 0 ? "đã đóng" : `${conLai} ngày`
  return (
    <header className="sticky top-0 z-10 flex h-16 shrink-0 items-center gap-2 border-b bg-background px-4 md:px-8">
      <SidebarTrigger className="-ml-1" />
      <CommandMenu index={index} />
      <div className="ml-auto flex shrink-0 items-center gap-1.5 sm:gap-3">
        <Popover>
          <PopoverTrigger asChild>
            <Button
              variant="outline"
              aria-label={`Đóng thầu ${ngayDong}, ${conLai < 0 ? con : `còn ${con}`}`}
              className={cn("so gap-1 px-2.5 text-[13px]", conLai <= 14 && "border-destructive/30 text-destructive")}
            >
              <CalendarClockIcon data-icon="inline-start" />
              {ngayDong.slice(0, 5)}
              <span className="max-[359px]:hidden">· {con}</span>
            </Button>
          </PopoverTrigger>
          <PopoverContent align="end" className="w-auto text-sm">
            Đóng thầu {ngayDong}
            {suaDoi && <span className="text-muted-foreground">Ngày cũ {ngayGoc}</span>}
          </PopoverContent>
        </Popover>
        {coSuaDoi && <AmendmentSwitch checked={suaDoi} ngayMoi={ngayMoi} />}
      </div>
    </header>
  )
}
