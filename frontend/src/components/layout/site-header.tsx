"use client"

import { usePathname } from "next/navigation"
import { CalendarClockIcon } from "lucide-react"

import { Badge } from "@/components/ui/badge"
import { Breadcrumb, BreadcrumbItem, BreadcrumbList, BreadcrumbPage, BreadcrumbSeparator } from "@/components/ui/breadcrumb"
import { Separator } from "@/components/ui/separator"
import { SidebarTrigger } from "@/components/ui/sidebar"
import { Tooltip, TooltipContent, TooltipTrigger } from "@/components/ui/tooltip"
import { AmendmentSwitch } from "@/components/layout/amendment-switch"
import { CommandMenu, type SearchIndex } from "@/components/layout/command-menu"
import { TEN_TRANG } from "@/config/nav"

export function SiteHeader({
  tenGoi,
  ngayDong,
  ngayGoc,
  conLai,
  suaDoi,
  coSuaDoi,
  ngayMoi,
  index,
}: {
  tenGoi: string
  ngayDong: string
  ngayGoc: string
  conLai: number
  suaDoi: boolean
  coSuaDoi: boolean
  ngayMoi: string
  index: SearchIndex
}) {
  const pathname = usePathname()
  const trang = TEN_TRANG[pathname] ?? ""

  return (
    <header className="sticky top-0 z-10 flex h-14 shrink-0 items-center gap-2 border-b bg-background/85 px-4 backdrop-blur-md md:rounded-t-xl md:px-6">
      <SidebarTrigger className="-ml-1" />
      <Separator orientation="vertical" className="mr-1 data-[orientation=vertical]:h-4" />
      <Breadcrumb className="hidden min-w-0 sm:block">
        <BreadcrumbList className="flex-nowrap">
          <BreadcrumbItem className="hidden max-w-64 truncate text-muted-foreground 2xl:inline-flex">{tenGoi}</BreadcrumbItem>
          <BreadcrumbSeparator className="hidden 2xl:block" />
          <BreadcrumbItem>
            <BreadcrumbPage className="block truncate font-medium">{trang}</BreadcrumbPage>
          </BreadcrumbItem>
        </BreadcrumbList>
      </Breadcrumb>

      <div className="ml-auto flex shrink-0 items-center gap-1.5 sm:gap-3">
        <CommandMenu index={index} />
        <Tooltip>
          <TooltipTrigger asChild>
            <Badge variant="outline" className={`h-7 gap-1.5 rounded-full bg-card px-2.5 text-[13px] ${conLai <= 14 ? "border-destructive/30 text-destructive" : ""}`} tabIndex={0}>
              <CalendarClockIcon data-icon="inline-start" />
              <span className="so"><span className="hidden lg:inline">Đóng thầu </span>{ngayDong}</span>
              <span className="hidden text-xs text-muted-foreground xl:inline">· còn {conLai} ngày</span>
            </Badge>
          </TooltipTrigger>
          <TooltipContent>{suaDoi ? `Theo văn bản sửa đổi số 1. Ngày cũ ${ngayGoc}.` : "Theo hồ sơ mời thầu ban đầu."}</TooltipContent>
        </Tooltip>
        {coSuaDoi && (
          <>
            <Separator orientation="vertical" className="hidden data-[orientation=vertical]:h-4 lg:block" />
            <AmendmentSwitch checked={suaDoi} ngayMoi={ngayMoi} />
          </>
        )}
      </div>
    </header>
  )
}
