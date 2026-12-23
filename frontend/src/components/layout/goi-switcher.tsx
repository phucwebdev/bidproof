"use client"

import * as React from "react"
import { useRouter } from "next/navigation"
import { CheckIcon, ChevronsUpDownIcon } from "lucide-react"

import { Command, CommandEmpty, CommandGroup, CommandInput, CommandItem, CommandList } from "@/components/ui/command"
import { Popover, PopoverContent, PopoverTrigger } from "@/components/ui/popover"
import { SidebarMenu, SidebarMenuButton, SidebarMenuItem, useSidebar } from "@/components/ui/sidebar"
import { FilterSelect } from "@/components/shared/filter-bar"
import { gomNhom } from "@/components/shared/group-rows"
import { useLuu } from "@/hooks/use-luu"
import { ngay } from "@/lib/format"
import { cn } from "@/lib/utils"

export interface GoiTomTat {
  ma: string
  ten: string
  linh_vuc?: string | null
  buoc?: string | null
  ngay_dong_thau?: string | null
  ben_moi_thau?: string | null
}

const CHUA_XEP = "Chưa xếp lĩnh vực"
const linhVucCua = (g: GoiTomTat) => g.linh_vuc || CHUA_XEP

/** Hộp chọn gói thầu đang làm. Danh sách chia theo lĩnh vực; gói đang mở nằm trong cookie "goi". */
export function GoiSwitcher({ ds, dangMo }: { ds: GoiTomTat[]; dangMo: { ma: string; ten: string } }) {
  const [mo, setMo] = React.useState(false)
  const [linhVuc, setLinhVuc] = React.useState("")
  const [, start] = useLuu()
  const router = useRouter()
  const { setOpenMobile } = useSidebar()

  const nhom = gomNhom(ds, linhVucCua)
  const hien = nhom.filter((n) => !linhVuc || n.ten === linhVuc)

  const chon = (ma: string) => {
    setMo(false)
    setOpenMobile(false)
    if (ma === dangMo.ma) return
    document.cookie = `goi=${encodeURIComponent(ma)}; path=/; max-age=31536000; samesite=lax`
    start(() => router.refresh())
  }

  return (
    <SidebarMenu>
      <SidebarMenuItem>
        <Popover open={mo} onOpenChange={setMo}>
          <PopoverTrigger asChild>
            <SidebarMenuButton size="lg" tooltip={dangMo.ten} aria-label={`Đổi gói thầu, đang mở ${dangMo.ten}`} className="border bg-background">
              <span className="flex size-6 shrink-0 items-center justify-center bg-primary text-[11px] font-semibold text-primary-foreground">GT</span>
              <span className="flex min-w-0 flex-1 flex-col leading-tight group-data-[collapsible=icon]:hidden">
                <span className="truncate text-sm font-medium">{dangMo.ten}</span>
                <span className="truncate text-xs text-muted-foreground">Mã {dangMo.ma}</span>
              </span>
              <ChevronsUpDownIcon className="text-muted-foreground group-data-[collapsible=icon]:hidden" />
            </SidebarMenuButton>
          </PopoverTrigger>
          <PopoverContent align="start" className="w-[min(24rem,calc(100vw-2rem))] gap-0 p-0">
            <Command>
              <CommandInput placeholder="Tên gói, mã, bên mời thầu" />
              {nhom.length > 1 && (
                <div className="border-b p-2">
                  <FilterSelect
                    label="Lĩnh vực"
                    value={linhVuc}
                    onChange={setLinhVuc}
                    options={nhom.map((n) => ({ value: n.ten, label: n.ten, so: n.ds.length }))}
                    className="w-full sm:w-full"
                  />
                </div>
              )}
              <CommandList>
                <CommandEmpty>Không có gói nào khớp.</CommandEmpty>
                {hien.map((n) => (
                  <CommandGroup key={n.ten} heading={n.ten}>
                    {n.ds.map((g) => (
                      <CommandItem key={g.ma} value={`${g.ten} ${g.ma} ${g.ben_moi_thau ?? ""}`} onSelect={() => chon(g.ma)}>
                        <CheckIcon className={cn("text-primary", g.ma !== dangMo.ma && "invisible")} />
                        <span className="flex min-w-0 flex-1 flex-col">
                          <span className="truncate font-medium">{g.ten}</span>
                          <span className="so truncate text-xs text-muted-foreground">
                            {[g.ma, g.ben_moi_thau, g.ngay_dong_thau && `đóng thầu ${ngay(g.ngay_dong_thau)}`].filter(Boolean).join(" · ")}
                          </span>
                        </span>
                      </CommandItem>
                    ))}
                  </CommandGroup>
                ))}
              </CommandList>
            </Command>
          </PopoverContent>
        </Popover>
      </SidebarMenuItem>
    </SidebarMenu>
  )
}
