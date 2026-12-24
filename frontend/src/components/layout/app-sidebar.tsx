"use client"

import Image from "next/image"
import Link from "next/link"
import { usePathname } from "next/navigation"
import { ChevronDownIcon } from "lucide-react"

import { Collapsible, CollapsibleContent, CollapsibleTrigger } from "@/components/ui/collapsible"
import {
  Sidebar,
  SidebarContent,
  SidebarFooter,
  SidebarGroup,
  SidebarGroupContent,
  SidebarGroupLabel,
  SidebarHeader,
  SidebarMenu,
  SidebarMenuBadge,
  SidebarMenuButton,
  SidebarMenuItem,
  useSidebar,
} from "@/components/ui/sidebar"
import { GoiSwitcher, type GoiTomTat } from "@/components/layout/goi-switcher"
import { navCua, trangDau, type DemKey } from "@/config/nav"
import type { Toi } from "@/lib/types"
import { cn } from "@/lib/utils"

export function AppSidebar({
  goi,
  dem,
  dsGoi,
  toi,
  cuoi,
}: {
  goi: { ten: string; ma: string }
  dem: Record<DemKey, number>
  /** Các gói người dùng được xem (GET /api/goi). Chưa có thì hộp chọn chỉ hiện gói đang mở. */
  dsGoi?: GoiTomTat[]
  toi: Pick<Toi, "quyen" | "phong">
  /** Khối cuối thanh bên: người đang đăng nhập. */
  cuoi?: React.ReactNode
}) {
  const pathname = usePathname()
  const { setOpenMobile } = useSidebar()

  return (
    <Sidebar collapsible="icon" variant="sidebar">
      <SidebarHeader className="gap-3">
        <SidebarMenu>
          <SidebarMenuItem>
            <SidebarMenuButton size="lg" asChild tooltip="BidProof">
              <Link href={trangDau(toi)} onClick={() => setOpenMobile(false)}>
                <span className="flex size-8 shrink-0 items-center justify-center">
                  <Image src="/logo.svg" alt="" width={20} height={20} />
                </span>
                <span className="font-heading truncate text-[15px] font-semibold">BidProof</span>
              </Link>
            </SidebarMenuButton>
          </SidebarMenuItem>
        </SidebarMenu>
        <GoiSwitcher ds={dsGoi?.length ? dsGoi : [goi]} dangMo={goi} />
      </SidebarHeader>

      <SidebarContent>
        {navCua(toi).map((nhom, i) => (
          <Collapsible key={i} defaultOpen asChild>
            <SidebarGroup className="py-1">
              {nhom.label && (
                <SidebarGroupLabel asChild>
                  <CollapsibleTrigger className="group/nhom w-full justify-between tracking-wide uppercase hover:text-foreground">
                    {nhom.label}
                    <ChevronDownIcon className="transition-transform group-data-[state=closed]/nhom:-rotate-90" />
                  </CollapsibleTrigger>
                </SidebarGroupLabel>
              )}
              <CollapsibleContent asChild>
                <SidebarGroupContent>
                  <SidebarMenu>
                    {nhom.items.map((it) => {
                      const active = pathname === it.href || pathname.startsWith(`${it.href}/`)
                      const so = it.dem ? dem[it.dem] : 0
                      return (
                        <SidebarMenuItem
                          key={it.href}
                          className={cn(
                            active &&
                              "before:absolute before:top-2 before:-left-2 before:h-5 before:w-1 before:rounded-r before:bg-primary",
                          )}
                        >
                          <SidebarMenuButton
                            asChild
                            isActive={active}
                            tooltip={it.title}
                            className="h-9 border border-transparent px-2.5 text-sidebar-foreground/80 data-active:border-border data-active:text-primary"
                          >
                            <Link href={it.href} onClick={() => setOpenMobile(false)} aria-current={active ? "page" : undefined}>
                              <it.icon />
                              <span>{it.title}</span>
                            </Link>
                          </SidebarMenuButton>
                          {so > 0 && (
                            <SidebarMenuBadge className="top-2! rounded-full bg-primary/10 px-1.5 text-[11px] text-primary peer-data-active/menu-button:text-primary peer-hover/menu-button:text-primary">
                              {so}
                            </SidebarMenuBadge>
                          )}
                        </SidebarMenuItem>
                      )
                    })}
                  </SidebarMenu>
                </SidebarGroupContent>
              </CollapsibleContent>
            </SidebarGroup>
          </Collapsible>
        ))}
      </SidebarContent>

      {cuoi && (
        <SidebarFooter className="border-t">
          <SidebarMenu>{cuoi}</SidebarMenu>
        </SidebarFooter>
      )}
    </Sidebar>
  )
}
